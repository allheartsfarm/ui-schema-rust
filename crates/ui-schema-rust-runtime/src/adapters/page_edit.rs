// Editing text in form controls as a browser does, for any shell: what is typed, pasted, cut, deleted or composed by
// an input method goes into the focused text control (an input of a text type, or a textarea) with the browser's
// events in the browser's order (keydown, keypress, beforeinput, the change, input, keyup; paste/copy/cut as
// ClipboardEvents; compositionstart/update/end), each cancelable where the browser's is; the caret and selection move
// with arrows, Home/End, words (ctrl or alt), clicks, double and triple clicks and drags; undo and redo step through the
// user's edits (typing runs grouped); Enter breaks a textarea's line or submits an input's form implicitly.
// The value model is HTML's (page.rs Field: the dirty value, else the default). Where a caret falls under the pointer
// is the shell's to say (it lays the text out as it paints it: `set_caret_at`); without one, the page's Fonts measure.
use crate::adapters::page::{u16_len, u16_to_byte, Kind};
use crate::adapters::page_dom::{self as dom, with_page};
use crate::rt::*;
use std::cell::{Cell, RefCell};

thread_local! {
    /// the shell's caret finder: (page, control, x, y in page px) to a UTF-16 offset in the control's value
    static CARET_AT: Cell<Option<fn(usize, usize, f64, f64) -> Option<usize>>> = const { Cell::new(None) };
    /// a keydown whose default was prevented: the text its key would type is not typed (cleared by the next key)
    static SUPPRESS: Cell<bool> = const { Cell::new(false) };
    /// a press selecting with the pointer: (page, control, anchor offset, unit: 1 chars, 2 words, 3 all)
    static SELECTING: RefCell<Option<(usize, usize, usize, u32)>> = const { RefCell::new(None) };
}
/// the shell tells where the caret falls under a point in a control (it lays the control's text out as it paints it)
pub fn set_caret_at(f: fn(usize, usize, f64, f64) -> Option<usize>) { CARET_AT.with(|c| c.set(Some(f))); }

/// the focused element of page p, if it is a text control
pub fn focused_field(p: usize) -> Option<usize> { with_page(p, |pg| pg.holder("focus").filter(|&n| pg.nodes[n].kind == Kind::Element && crate::adapters::page::types_text(&pg.nodes[n]))) }
/// a control the user can change (not disabled, not read-only, not inside a disabled fieldset)
pub fn editable(p: usize, n: usize) -> bool {
    with_page(p, |pg| {
        if !crate::adapters::page::types_text(&pg.nodes[n]) || pg.attr(n, "readonly").is_some() || pg.attr(n, "disabled").is_some() { return false; }
        let mut x = pg.nodes[n].parent;
        while let Some(a) = x { if pg.nodes[a].kind == Kind::Element && pg.nodes[a].tag == "fieldset" && pg.attr(a, "disabled").is_some() { return false; } x = pg.nodes[a].parent; }
        true
    })
}
fn value(p: usize, n: usize) -> String { with_page(p, |pg| pg.field_value(n)) }
fn selection(p: usize, n: usize) -> (usize, usize, bool) { with_page(p, |pg| pg.field_selection(n)) }
fn select(p: usize, n: usize, a: usize, b: usize) { with_page(p, |pg| if b < a { pg.set_field_selection(n, b, a, true) } else { pg.set_field_selection(n, a, b, false) }); }
fn multi_line(p: usize, n: usize) -> bool { with_page(p, |pg| pg.nodes[n].tag == "textarea") }
fn bool_v(b: bool) -> V { V::Bool(b) }

/// beforeinput (cancelable unless `cancelable` is false, as for composition text), the change, then input: answers
/// whether the change was made
fn edit(p: usize, n: usize, input_type: &str, data: Option<&str>, cancelable: bool, change: impl FnOnce()) -> Result<bool, V> {
    let composing = with_page(p, |pg| pg.fields.get(&n).is_some_and(|f| f.composing.is_some()));
    let fields = |c: bool| vec![("bubbles", bool_v(true)), ("cancelable", bool_v(c)), ("inputType", s(input_type)), ("data", data.map(s).unwrap_or(V::Null)), ("isComposing", bool_v(composing)), ("dataTransfer", V::Null)];
    if !dom::fire(p, n, "InputEvent", "beforeinput", fields(cancelable))? && cancelable { return Ok(false); }
    change();
    dom::fire(p, n, "InputEvent", "input", fields(false))?;
    Ok(true)
}
/// replace [a, b) of the control's value with `text` (as the user's edit: kept for undo), caret after it
fn splice(p: usize, n: usize, a: usize, b: usize, text: &str, kind: &str) {
    with_page(p, |pg| {
        let v = pg.field_value(n);
        let (ba, bb) = (u16_to_byte(&v, a), u16_to_byte(&v, b));
        let new = format!("{}{}{}", &v[..ba], text, &v[bb..]);
        let sel = pg.field_selection(n);
        let f = pg.fields.entry(n).or_default();
        // a run of typing is one undo step (a new step after anything else, or after a line break)
        let group = kind == "insertText" && f.last_edit == "insertText" && !text.contains('\n');
        if !group { f.undo.push((v.clone(), (sel.0, sel.1))); if f.undo.len() > 100 { f.undo.remove(0); } }
        f.redo.clear();
        f.last_edit = kind.to_string();
        pg.set_field_value(n, &new);
        let at = a + u16_len(text);
        pg.set_field_selection(n, at, at, false);
    });
}

// ---- positions in a value (UTF-16 offsets) ----------------------------------------------------------------------
fn chars_u16(v: &str) -> Vec<(usize, char)> { let mut u = 0; v.chars().map(|c| { let at = u; u += c.len_utf16(); (at, c) }).collect() }
fn prev_char(v: &str, at: usize) -> usize { chars_u16(v).into_iter().map(|x| x.0).filter(|&x| x < at).last().unwrap_or(0) }
fn next_char(v: &str, at: usize) -> usize { let len = u16_len(v); chars_u16(v).into_iter().map(|(x, c)| x + c.len_utf16()).find(|&x| x > at).unwrap_or(len) }
fn word_char(c: char) -> bool { c.is_alphanumeric() || c == '_' }
/// the start of the word before `at` (spaces and punctuation skipped first), as ctrl+Left goes
fn word_back(v: &str, at: usize) -> usize {
    let cs: Vec<_> = chars_u16(v).into_iter().filter(|x| x.0 < at).collect();
    let mut i = cs.len();
    while i > 0 && !word_char(cs[i - 1].1) { i -= 1; }
    while i > 0 && word_char(cs[i - 1].1) { i -= 1; }
    cs.get(i).map(|x| x.0).unwrap_or(if i == 0 { 0 } else { at })
}
/// the end of the word after `at`, as ctrl+Right goes
fn word_forward(v: &str, at: usize) -> usize {
    let cs: Vec<_> = chars_u16(v).into_iter().filter(|x| x.0 >= at).collect();
    let mut i = 0;
    while i < cs.len() && !word_char(cs[i].1) { i += 1; }
    while i < cs.len() && word_char(cs[i].1) { i += 1; }
    cs.get(i).map(|x| x.0).unwrap_or(u16_len(v))
}
/// the word (or run of other characters) around `at`, as a double click selects it
fn word_around(v: &str, at: usize) -> (usize, usize) {
    let cs = chars_u16(v);
    let Some(i) = cs.iter().position(|x| x.0 + x.1.len_utf16() > at).or(cs.len().checked_sub(1)) else { return (0, 0) };
    let kind = |c: char| if word_char(c) { 0 } else if c.is_whitespace() { 1 } else { 2 };
    let k = kind(cs[i].1);
    let (mut a, mut b) = (i, i);
    while a > 0 && kind(cs[a - 1].1) == k { a -= 1; }
    while b + 1 < cs.len() && kind(cs[b + 1].1) == k { b += 1; }
    (cs[a].0, cs[b].0 + cs[b].1.len_utf16())
}
/// the logical line holding `at`: (start, end) offsets, the end before its line break
fn line_of(v: &str, at: usize) -> (usize, usize) {
    let b = u16_to_byte(v, at);
    let start = v[..b].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let end = v[b..].find('\n').map(|i| b + i).unwrap_or(v.len());
    (u16_len(&v[..start]), u16_len(&v[..end]))
}
/// the same column on the line above (-1) or below (+1), or the value's start/end past the first/last line
fn line_step(v: &str, at: usize, dir: i32) -> usize {
    let (s0, e0) = line_of(v, at);
    let col = at - s0;
    if dir < 0 { if s0 == 0 { return 0; } let (s1, e1) = line_of(v, s0 - 1); (s1 + col).min(e1) }
    else { if e0 >= u16_len(v) { return u16_len(v); } let (s1, e1) = line_of(v, e0 + 1); (s1 + col).min(e1) }
}

// ---- keys -------------------------------------------------------------------------------------------------------
/// a key's default action in the focused text control, after a keydown nothing prevented: answers whether the key
/// was the control's (so the shell does nothing more with it). `mods` is [ctrl, shift, alt, meta]
pub fn key_default(p: usize, key: &str, mods: [bool; 4]) -> Result<bool, V> {
    let Some(n) = focused_field(p) else { return Ok(false) };
    let (ctrl, shift, alt, meta) = (mods[0], mods[1], mods[2], mods[3]);
    let word = ctrl || alt;
    let cmd = ctrl || meta;
    let v = value(p, n);
    let (a, b, backward) = selection(p, n);
    let (anchor, focus) = if backward { (b, a) } else { (a, b) };
    let len = u16_len(&v);
    let multi = multi_line(p, n);
    let can = editable(p, n);
    // moving the caret (shift: the selection's focus end, the anchor stays)
    let to = match key {
        "ArrowLeft" => Some(if a != b && !shift { a } else if word { word_back(&v, focus) } else { prev_char(&v, focus) }),
        "ArrowRight" => Some(if a != b && !shift { b } else if word { word_forward(&v, focus) } else { next_char(&v, focus) }),
        "Home" => Some(if ctrl || !multi { 0 } else { line_of(&v, focus).0 }),
        "End" => Some(if ctrl || !multi { len } else { line_of(&v, focus).1 }),
        "ArrowUp" => Some(if multi { line_step(&v, focus, -1) } else { 0 }),
        "ArrowDown" => Some(if multi { line_step(&v, focus, 1) } else { len }),
        "PageUp" if multi => Some(0),
        "PageDown" if multi => Some(len),
        _ => None,
    };
    if let Some(to) = to {
        if shift { select(p, n, anchor, to); } else { select(p, n, to, to); }
        with_page(p, |pg| if let Some(f) = pg.fields.get_mut(&n) { f.last_edit.clear(); });
        dom::fire(p, n, "Event", "selectionchange", vec![("bubbles", bool_v(true))])?;
        return Ok(true);
    }
    match key {
        "a" | "A" if cmd => { select(p, n, 0, len); dom::fire(p, n, "Event", "selectionchange", vec![("bubbles", bool_v(true))])?; Ok(true) }
        "z" | "Z" if cmd && !shift => { if can { undo(p, n, false)?; } Ok(true) }
        "y" | "Y" if cmd => { if can { undo(p, n, true)?; } Ok(true) }
        "z" | "Z" if cmd && shift => { if can { undo(p, n, true)?; } Ok(true) }
        "Backspace" | "Delete" if can => {
            let back = key == "Backspace";
            let (x, y) = if a != b { (a, b) } else if back { (if word { word_back(&v, a) } else if cmd && meta { line_of(&v, a).0 } else { prev_char(&v, a) }, a) }
                else { (a, if word { word_forward(&v, a) } else { next_char(&v, a) }) };
            if x == y { return Ok(true); }
            let kind = match (back, word && a == b) { (true, false) => "deleteContentBackward", (false, false) => "deleteContentForward", (true, true) => "deleteWordBackward", (false, true) => "deleteWordForward" };
            edit(p, n, kind, None, true, || splice(p, n, x, y, "", kind))?;
            Ok(true)
        }
        "Enter" if multi && can => { insert(p, n, "\n", "insertLineBreak")?; Ok(true) }
        "Enter" if !multi => { implicit_submit(p, n)?; Ok(true) }
        _ => Ok(false),
    }
}
fn undo(p: usize, n: usize, redo: bool) -> Result<(), V> {
    let have = with_page(p, |pg| pg.fields.get(&n).is_some_and(|f| if redo { !f.redo.is_empty() } else { !f.undo.is_empty() }));
    if !have { return Ok(()); }
    edit(p, n, if redo { "historyRedo" } else { "historyUndo" }, None, true, || with_page(p, |pg| {
        let cur = (pg.field_value(n), { let s = pg.field_selection(n); (s.0, s.1) });
        let f = pg.fields.entry(n).or_default();
        let step = if redo { f.redo.pop() } else { f.undo.pop() };
        if let Some((v, sel)) = step {
            if redo { f.undo.push(cur); } else { f.redo.push(cur); }
            f.last_edit.clear();
            pg.set_field_value(n, &v);
            pg.set_field_selection(n, sel.0, sel.1, false);
        }
    }))?;
    Ok(())
}
/// insert text at the selection of control n as the user's edit (a single-line control drops line breaks; maxlength
/// cuts what would pass it)
fn insert(p: usize, n: usize, text: &str, kind: &str) -> Result<bool, V> {
    let (a, b, _) = selection(p, n);
    let text = if multi_line(p, n) { text.replace("\r\n", "\n").replace('\r', "\n") } else { text.chars().filter(|c| *c != '\n' && *c != '\r').collect() };
    let room = with_page(p, |pg| pg.attr(n, "maxlength").and_then(|m| m.trim().parse::<usize>().ok())).map(|m| m.saturating_sub(u16_len(&value(p, n)) - (b - a)));
    let text = match room { Some(r) => { let mut out = String::new(); for c in text.chars() { if u16_len(&out) + c.len_utf16() > r { break; } out.push(c); } out } None => text };
    if text.is_empty() && a == b { return Ok(false); }
    let data = if kind == "insertLineBreak" { None } else { Some(text.as_str()) };
    edit(p, n, kind, data, true, || splice(p, n, a, b, &text, kind))
}
/// Enter in a single-line field: its form's default button is clicked, or (with no button and one field) the form is
/// submitted (HTML's implicit submission)
fn implicit_submit(p: usize, n: usize) -> Result<(), V> {
    let form = with_page(p, |pg| { let mut x = pg.nodes[n].parent; while let Some(a) = x { if pg.nodes[a].kind == Kind::Element && pg.nodes[a].tag == "form" { return Some(a); } x = pg.nodes[a].parent; } None });
    let Some(form) = form else { return Ok(()) };
    let (button, fields) = with_page(p, |pg| {
        let (mut button, mut fields) = (None, 0);
        let mut st = vec![form];
        while let Some(k) = st.pop() {
            let nd = &pg.nodes[k];
            if nd.kind == Kind::Element {
                let ty = pg.attr(k, "type").map(|t| t.trim().to_ascii_lowercase()).unwrap_or_default();
                let submits = (nd.tag == "button" && (ty.is_empty() || ty == "submit")) || (nd.tag == "input" && (ty == "submit" || ty == "image"));
                if submits && button.is_none() { button = Some(k); }
                if crate::adapters::page::types_text(nd) && nd.tag == "input" { fields += 1; }
            }
            st.extend(nd.children.iter().rev().copied());
        }
        (button, fields)
    });
    match button {
        Some(b) => {
            if with_page(p, |pg| pg.attr(b, "disabled").is_some()) { return Ok(()); }
            let go = dom::fire(p, b, "MouseEvent", "click", vec![("bubbles", bool_v(true)), ("cancelable", bool_v(true)), ("detail", n_v(0.0))])?;
            if go { submit(p, form, Some(b))?; }
        }
        None if fields == 1 => submit(p, form, None)?,
        None => {}
    }
    Ok(())
}
fn n_v(x: f64) -> V { V::Num(x) }
/// a form's submit event (no navigation follows: a page here has nowhere to go)
pub fn submit(p: usize, form: usize, submitter: Option<usize>) -> Result<(), V> {
    dom::fire(p, form, "SubmitEvent", "submit", vec![("bubbles", bool_v(true)), ("cancelable", bool_v(true)), ("submitter", submitter.map(|b| dom::node_value(p, b)).unwrap_or(V::Null))])?;
    Ok(())
}

/// text a key typed (after its keydown): keypress, then the text goes into the focused control unless prevented
pub fn type_text(p: usize, text: &str) -> Result<(), V> {
    if SUPPRESS.with(|s| s.replace(false)) || text.is_empty() { return Ok(()); }
    let target = with_page(p, |pg| pg.holder("focus").or_else(|| pg.body()).unwrap_or(0));
    for ch in text.chars().filter(|c| !c.is_control() || *c == '\n') {
        let k = ch.to_string();
        let go = dom::fire(p, target, "KeyboardEvent", "keypress", vec![("bubbles", bool_v(true)), ("cancelable", bool_v(true)), ("key", s(&k)), ("charCode", n_v(ch as u32 as f64)), ("keyCode", n_v(ch as u32 as f64)), ("which", n_v(ch as u32 as f64))])?;
        if !go { continue; }
        if let Some(n) = focused_field(p).filter(|&n| editable(p, n)) { insert(p, n, &k, "insertText")?; }
    }
    Ok(())
}
/// a keydown's default was prevented: the key types nothing
pub fn suppress_text(on: bool) { SUPPRESS.with(|s| s.set(on)); }

// ---- clipboard --------------------------------------------------------------------------------------------------
/// paste `text`: a paste ClipboardEvent at the focused element (its clipboardData holds the text); unless prevented,
/// the text goes into the focused control
pub fn paste(p: usize, text: &str) -> Result<(), V> {
    let target = with_page(p, |pg| pg.holder("focus").or_else(|| pg.body()).unwrap_or(0));
    let data = dom::clipboard_data(&[("text/plain", text)]);
    let go = dom::fire(p, target, "ClipboardEvent", "paste", vec![("bubbles", bool_v(true)), ("cancelable", bool_v(true)), ("clipboardData", data)])?;
    if go { if let Some(n) = focused_field(p).filter(|&n| editable(p, n)) { insert(p, n, text, "insertFromPaste")?; } }
    Ok(())
}
/// copy or cut: a ClipboardEvent at the focused element; answers the text for the system clipboard (what a listener
/// put in clipboardData when it prevented the default, else the control's selected text), cutting it from an editable
/// control unless prevented
pub fn copy(p: usize, cut: bool) -> Result<Option<String>, V> {
    let target = with_page(p, |pg| pg.holder("focus").or_else(|| pg.body()).unwrap_or(0));
    let data = dom::clipboard_data(&[]);
    let go = dom::fire(p, target, "ClipboardEvent", if cut { "cut" } else { "copy" }, vec![("bubbles", bool_v(true)), ("cancelable", bool_v(true)), ("clipboardData", data.clone())])?;
    if !go { return Ok(dom::clipboard_text(&data)); }
    let Some(n) = focused_field(p) else { return Ok(None) };
    // a password's text never leaves it
    if with_page(p, |pg| pg.attr(n, "type").is_some_and(|t| t.eq_ignore_ascii_case("password"))) { return Ok(None); }
    let (a, b, _) = selection(p, n);
    if a == b { return Ok(None); }
    let v = value(p, n);
    let text = v[u16_to_byte(&v, a)..u16_to_byte(&v, b)].to_string();
    if cut && editable(p, n) { edit(p, n, "deleteByCut", None, true, || splice(p, n, a, b, "", "deleteByCut"))?; }
    Ok(Some(text))
}

// ---- input methods ----------------------------------------------------------------------------------------------
/// an input method's text being composed (shown in place of the selection, or of the last composed text):
/// compositionstart the first time, compositionupdate, then the change as insertCompositionText (not cancelable)
pub fn compose(p: usize, text: &str) -> Result<(), V> {
    let Some(n) = focused_field(p).filter(|&n| editable(p, n)) else { return Ok(()) };
    let range = with_page(p, |pg| pg.fields.get(&n).and_then(|f| f.composing));
    let (a, b) = match range { Some(r) => r, None => {
        let (a, b, _) = selection(p, n);
        let v = value(p, n);
        let was = v[u16_to_byte(&v, a)..u16_to_byte(&v, b)].to_string();
        with_page(p, |pg| pg.fields.entry(n).or_default().composing = Some((a, b)));
        dom::fire(p, n, "CompositionEvent", "compositionstart", vec![("bubbles", bool_v(true)), ("cancelable", bool_v(true)), ("data", s(&was))])?;
        (a, b)
    } };
    dom::fire(p, n, "CompositionEvent", "compositionupdate", vec![("bubbles", bool_v(true)), ("data", s(text))])?;
    edit(p, n, "insertCompositionText", Some(text), false, || {
        splice(p, n, a, b, text, "insertCompositionText");
        with_page(p, |pg| { let f = pg.fields.entry(n).or_default(); f.composing = Some((a, a + u16_len(text))); });
    })?;
    Ok(())
}
/// the input method commits `text`: it replaces what was being composed (or the selection), then compositionend
pub fn commit(p: usize, text: &str) -> Result<(), V> {
    let Some(n) = focused_field(p).filter(|&n| editable(p, n)) else { return Ok(()) };
    if with_page(p, |pg| pg.fields.get(&n).and_then(|f| f.composing)).is_none() {
        // a commit with no composition before it (a dictation, an emoji picker): typed as text
        return insert(p, n, text, "insertText").map(|_| ());
    }
    compose(p, text)?;
    with_page(p, |pg| if let Some(f) = pg.fields.get_mut(&n) { f.composing = None; f.last_edit.clear(); });
    dom::fire(p, n, "CompositionEvent", "compositionend", vec![("bubbles", bool_v(true)), ("data", s(text))])?;
    Ok(())
}
/// the input method gave up: what it composed stays as typed, compositionend with it
pub fn end_composition(p: usize) -> Result<(), V> {
    let Some(n) = focused_field(p) else { return Ok(()) };
    let Some((a, b)) = with_page(p, |pg| pg.fields.get_mut(&n).and_then(|f| f.composing.take())) else { return Ok(()) };
    let v = value(p, n);
    let text = v[u16_to_byte(&v, a)..u16_to_byte(&v, b)].to_string();
    dom::fire(p, n, "CompositionEvent", "compositionend", vec![("bubbles", bool_v(true)), ("data", s(&text))])?;
    Ok(())
}

// ---- the pointer ------------------------------------------------------------------------------------------------
/// where the caret falls at (x, y) in control n: the shell's answer, else measured with the page's fonts along the
/// control's one line (a textarea: its logical lines, one line height apart)
pub fn caret_at(p: usize, n: usize, x: f64, y: f64) -> usize {
    if let Some(f) = CARET_AT.with(|c| c.get()) { if let Some(at) = f(p, n, x, y) { return at; } }
    let fonts = dom::fonts();
    with_page(p, |pg| {
        let v = pg.field_value(n);
        let (Some(b), Some(c)) = (pg.boxes_now(n), pg.computed_now(n)) else { return 0 };
        let left = b.border[0] + b.borders[3] + b.padding[3];
        let top = b.border[1] + b.borders[0] + b.padding[0];
        let lh = c.line_height_px().unwrap_or(c.font_size * 1.15);
        let lines: Vec<&str> = v.split('\n').collect();
        let row = if pg.nodes[n].tag == "textarea" { (((y - top) / lh).floor().max(0.0) as usize).min(lines.len() - 1) } else { 0 };
        let before: usize = lines[..row].iter().map(|l| u16_len(l) + 1).sum();
        let line = lines[row];
        let mut best = (f64::MAX, 0);
        let mut u = 0;
        let mut ends = vec![0usize];
        for ch in line.chars() { u += ch.len_utf16(); ends.push(u); }
        for &e in &ends {
            let w = fonts.measure(&line[..u16_to_byte(line, e)], c, None).0;
            let d = (left + w - x).abs();
            if d < best.0 { best = (d, e); }
        }
        before + best.1
    })
}
/// a primary press on a text control (after its mousedown, not prevented): the caret goes where it was pressed
/// (shift: the selection extends to there); a second or third press selects the word or everything
pub fn press(p: usize, n: usize, x: f64, y: f64, clicks: u32, shift: bool) -> Result<(), V> {
    let at = caret_at(p, n, x, y);
    let v = value(p, n);
    let (a, b, backward) = selection(p, n);
    let anchor = if backward { b } else { a };
    match clicks {
        2 => { let (wa, wb) = word_around(&v, at); select(p, n, wa, wb); SELECTING.with(|s| *s.borrow_mut() = Some((p, n, wa, 2))); }
        c if c >= 3 => { let (la, lb) = if multi_line(p, n) { line_of(&v, at) } else { (0, u16_len(&v)) }; select(p, n, la, lb); SELECTING.with(|s| *s.borrow_mut() = Some((p, n, la, 3))); }
        _ => {
            if shift { select(p, n, anchor, at); } else { select(p, n, at, at); }
            SELECTING.with(|s| *s.borrow_mut() = Some((p, n, if shift { anchor } else { at }, 1)));
        }
    }
    with_page(p, |pg| if let Some(f) = pg.fields.get_mut(&n) { f.last_edit.clear(); });
    dom::fire(p, n, "Event", "selectionchange", vec![("bubbles", bool_v(true))])?;
    Ok(())
}
/// the pointer moves with the press held: the selection runs from where it began to here (by words after a double press)
pub fn drag_to(p: usize, x: f64, y: f64) -> Result<bool, V> {
    let Some((pp, n, anchor, unit)) = SELECTING.with(|s| *s.borrow()) else { return Ok(false) };
    if pp != p { return Ok(false); }
    let at = caret_at(p, n, x, y);
    let v = value(p, n);
    match unit {
        2 => { let (wa, wb) = word_around(&v, at); let (aa, ab) = word_around(&v, anchor); if at < anchor { select(p, n, ab, wa); } else { select(p, n, aa, wb); } }
        3 => {}
        _ => select(p, n, anchor, at),
    }
    Ok(true)
}
/// the press ends: selecting with the pointer stops
pub fn release() { SELECTING.with(|s| *s.borrow_mut() = None); }

// ---- script's side ----------------------------------------------------------------------------------------------
/// setRangeText(text, start?, end?, mode?): replace a range (the selection by default); mode select/start/end/preserve
/// says where the selection goes after (preserve: as it was, moved by the change)
pub fn set_range_text(p: usize, n: usize, text: &str, range: Option<(usize, usize)>, mode: &str) {
    let (sa, sb, _) = selection(p, n);
    let (a, b) = range.unwrap_or((sa, sb));
    with_page(p, |pg| {
        let v = pg.field_value(n);
        let len = u16_len(&v);
        let (a, b) = (a.min(len), b.min(len).max(a.min(len)));
        let new = format!("{}{}{}", &v[..u16_to_byte(&v, a)], text, &v[u16_to_byte(&v, b)..]);
        let tl = u16_len(text);
        let new_end = a + tl;
        let (s0, s1) = match mode {
            "select" => (a, new_end),
            "start" => (a, a),
            "end" => (new_end, new_end),
            _ => {
                let delta = tl as i64 - (b - a) as i64;
                let fix = |o: usize| -> usize { if o > b { (o as i64 + delta) as usize } else if o > a { a } else { o } };
                (fix(sa), if sb > b { (sb as i64 + delta) as usize } else if sb > a { new_end } else { sb })
            }
        };
        pg.set_field_value(n, &new);
        pg.set_field_selection(n, s0, s1.max(s0), false);
    });
}

// ---- activation: what a click does to the element it reaches ------------------------------------------------------
/// what a click on n activates: n or its nearest ancestor with an activation behaviour (a checkbox, radio button, submit
/// or reset button, label, or a details element's summary)
fn activation_target(p: usize, n: usize) -> Option<usize> {
    with_page(p, |pg| {
        let mut x = Some(n);
        while let Some(k) = x {
            let nd = &pg.nodes[k];
            if nd.kind == Kind::Element {
                let ty = pg.attr(k, "type").map(|t| t.trim().to_ascii_lowercase()).unwrap_or_default();
                let acts = match nd.tag.as_str() {
                    "input" => matches!(ty.as_str(), "checkbox" | "radio" | "submit" | "reset" | "image"),
                    "button" => true, "label" => true,
                    "summary" => nd.parent.is_some_and(|d| pg.nodes[d].tag == "details" && pg.nodes[d].children.iter().copied().find(|c| pg.nodes[*c].tag == "summary") == Some(k)),
                    _ => false,
                };
                if acts { return Some(k); }
            }
            x = nd.parent;
        }
        None
    })
}
fn form_of(p: usize, n: usize) -> Option<usize> {
    with_page(p, |pg| {
        if let Some(id) = pg.attr(n, "form").map(str::to_string) { return pg.query(0, &format!("[id=\"{}\"]", id.replace('"', "\\\"")), true).ok().and_then(|l| l.first().copied()).filter(|f| pg.nodes[*f].tag == "form"); }
        let mut x = pg.nodes[n].parent;
        while let Some(a) = x { if pg.nodes[a].tag == "form" { return Some(a); } x = pg.nodes[a].parent; }
        None
    })
}
/// a label's control: the element its for attribute names, else the first labelable element inside it
fn labelled(p: usize, label: usize) -> Option<usize> {
    with_page(p, |pg| {
        let labelable = |k: usize| matches!(pg.nodes[k].tag.as_str(), "input" | "button" | "select" | "textarea" | "meter" | "output" | "progress") && !(pg.nodes[k].tag == "input" && pg.attr(k, "type").is_some_and(|t| t.eq_ignore_ascii_case("hidden")));
        if let Some(id) = pg.attr(label, "for").map(str::to_string) {
            let root = pg.tree_root(label);
            return pg.query(root, &format!("[id=\"{}\"]", id.replace('"', "\\\"")), true).ok().and_then(|l| l.first().copied()).filter(|k| labelable(*k));
        }
        let mut st: Vec<usize> = pg.nodes[label].children.iter().rev().copied().collect();
        while let Some(k) = st.pop() { if pg.nodes[k].kind == Kind::Element && labelable(k) { return Some(k); } st.extend(pg.nodes[k].children.iter().rev().copied()); }
        None
    })
}
fn disabled(p: usize, n: usize) -> bool { with_page(p, |pg| matches!(pg.nodes[n].tag.as_str(), "input" | "button" | "select" | "textarea") && crate::adapters::page_css::Tree::state(pg, n, "disabled")) }
/// a click on `target`, dispatched by `fire` (answers whether it was not canceled), with HTML's activation behaviour
/// around it: a checkbox flips (a radio button checks) before the click and goes back if a listener cancels it, then
/// input and change; a submit button submits its form, a reset button resets it; a label clicks its control; a
/// summary opens or closes its details. A disabled control gets no click
pub fn click<'a>(p: usize, target: usize, fire: Box<dyn FnOnce() -> Result<bool, V> + 'a>) -> Result<(), V> {
    let act = activation_target(p, target);
    if act.is_some_and(|a| disabled(p, a)) { return Ok(()); }
    let kind = act.map(|a| with_page(p, |pg| (pg.nodes[a].tag.clone(), pg.attr(a, "type").map(|t| t.trim().to_ascii_lowercase()).unwrap_or_default())));
    // pre-activation: the checkedness changes before listeners see the click
    let before: Option<Vec<(usize, bool)>> = match (&act, &kind) {
        (Some(a), Some((tag, ty))) if tag == "input" && (ty == "checkbox" || ty == "radio") => {
            let a = *a;
            let was = with_page(p, |pg| { let group = if ty == "radio" { pg.radio_group(a) } else { vec![a] }; group.into_iter().map(|k| (k, pg.field_checked(k))).collect::<Vec<_>>() });
            with_page(p, |pg| if ty == "checkbox" { let on = !pg.field_checked(a); pg.set_field_checked(a, on) } else { pg.set_field_checked(a, true) });
            Some(was)
        }
        _ => None,
    };
    let go = fire()?;
    let Some(a) = act else { return Ok(()) };
    let (tag, ty) = kind.unwrap_or_default();
    if let Some(was) = before {
        if !go { with_page(p, |pg| for (k, on) in &was { pg.fields.entry(*k).or_default().checked = Some(*on); pg.mark_restyle(*k); }); return Ok(()); }
        let changed = with_page(p, |pg| was.iter().any(|(k, on)| *k == a && pg.field_checked(*k) != *on));
        if changed {
            dom::fire(p, a, "Event", "input", vec![("bubbles", bool_v(true)), ("composed", bool_v(true))])?;
            dom::fire(p, a, "Event", "change", vec![("bubbles", bool_v(true))])?;
        }
        return Ok(());
    }
    if !go { return Ok(()); }
    match (tag.as_str(), ty.as_str()) {
        ("input", "submit" | "image") | ("button", "submit" | "") => { if let Some(f) = form_of(p, a) { submit(p, f, Some(a))?; } }
        ("input", "reset") | ("button", "reset") => { if let Some(f) = form_of(p, a) { reset(p, f)?; } }
        ("label", _) => {
            // a click on the control itself (inside the label) is the control's own
            if let Some(c) = labelled(p, a) {
                let inside = with_page(p, |pg| pg.contains(c, target));
                if !inside && !disabled(p, c) {
                    let interactive = with_page(p, |pg| matches!(pg.nodes[c].tag.as_str(), "input" | "textarea" | "select") && crate::adapters::page::types_text(&pg.nodes[c]));
                    if interactive { dom::focus(p, Some(c))?; }
                    else { click(p, c, Box::new(move || dom::fire(p, c, "MouseEvent", "click", vec![("bubbles", bool_v(true)), ("cancelable", bool_v(true)), ("detail", n_v(1.0))])))?; }
                }
            }
        }
        ("summary", _) => {
            let d = with_page(p, |pg| pg.nodes[a].parent).unwrap();
            let open = with_page(p, |pg| pg.attr(d, "open").is_some());
            with_page(p, |pg| if open { pg.remove_attr(d, "open") } else { pg.set_attr(d, "open", "") });
            dom::fire(p, d, "ToggleEvent", "toggle", vec![("oldState", s(if open { "open" } else { "closed" })), ("newState", s(if open { "closed" } else { "open" }))])?;
        }
        _ => {}
    }
    Ok(())
}
/// a form's reset: unless a listener cancels it, every control under it goes back to its default value and checkedness
pub fn reset(p: usize, form: usize) -> Result<(), V> {
    let go = dom::fire(p, form, "Event", "reset", vec![("bubbles", bool_v(true)), ("cancelable", bool_v(true))])?;
    if go { with_page(p, |pg| { let mut st = vec![form]; while let Some(k) = st.pop() { if pg.fields.remove(&k).is_some() { pg.mark_restyle(k); } st.extend(pg.nodes[k].children.iter().copied()); } }); }
    Ok(())
}
/// an input method deletes text around the caret (`before` and `after` characters): one deleteContent edit
pub fn delete_surrounding(p: usize, before: usize, after: usize) -> Result<(), V> {
    let Some(n) = focused_field(p).filter(|&n| editable(p, n)) else { return Ok(()) };
    let v = value(p, n);
    let (a, b, _) = selection(p, n);
    let (mut x, mut y) = (a, b);
    for _ in 0..before { x = prev_char(&v, x); }
    for _ in 0..after { y = next_char(&v, y); }
    if (x, y) == (a, b) { return Ok(()); }
    let kind = if before > 0 { "deleteContentBackward" } else { "deleteContentForward" };
    edit(p, n, kind, None, true, || splice(p, n, x, y, "", kind))?;
    Ok(())
}

#[cfg(test)]
mod edit_tests {
    use super::*;
    use crate::adapters::page_input as input;
    use std::rc::Rc;

    /// a page with a form of controls; answers the nodes by name and a log of (event type, inputType/data) as listeners saw them
    fn page(html: &str) -> (Vec<usize>, Rc<RefCell<Vec<String>>>) {
        dom::reset();
        let ids = with_page(0, |pg| {
            let body = pg.body().unwrap(); pg.set_style_text(body, "margin:0");
            for x in pg.parse_fragment(html, false) { pg.append(body, x); }
            let mut out = vec![];
            for id in ["a", "b", "c", "d", "e", "f"] { if let Some(n) = pg.query(0, &format!("#{id}"), true).ok().and_then(|l| l.first().copied()) { out.push(n); } }
            out
        });
        dom::layout(0);
        let log = Rc::new(RefCell::new(vec![]));
        for kind in ["keydown", "keypress", "beforeinput", "input", "keyup", "change", "submit", "paste", "copy", "cut", "compositionstart", "compositionupdate", "compositionend", "click", "select", "reset"] {
            let l2 = log.clone(); let k = kind.to_string();
            let f = crate::rt::native(move |a| {
                let ev = a.first().cloned().unwrap_or(V::Undef);
                let it = to_str(&property(&ev, &s("inputType")).unwrap_or(V::Undef)).unwrap_or_default();
                let data = property(&ev, &s("data")).unwrap_or(V::Undef);
                let d = match data { V::Str(_) => format!(":{}", to_str(&data).unwrap_or_default()), _ => String::new() };
                l2.borrow_mut().push(if it.is_empty() || it == "undefined" { k.clone() } else { format!("{k}/{it}{d}") });
                Ok(V::Undef)
            });
            dom::method(&dom::node_value(0, 0), "addEventListener", &[s(kind), f]).unwrap().ok().unwrap();
        }
        (ids, log)
    }
    fn get(n: usize, k: &str) -> V { property(&dom::node_value(0, n), &s(k)).unwrap_or(V::Undef) }
    fn on(n: usize) -> bool { matches!(get(n, "checked"), V::Bool(true)) }
    fn text(n: usize, k: &str) -> String { to_str(&get(n, k)).unwrap_or_default() }
    fn num(n: usize, k: &str) -> f64 { to_num(&get(n, k)).unwrap_or(-1.0) }
    fn key(k: &str, m: &str) { assert!(input::key(0, k, [m.contains("ctrl"), m.contains("shift"), m.contains("alt"), m.contains("meta")]).is_ok()); }
    fn click_on(n: usize) { let b = with_page(0, |pg| pg.boxes_now(n).unwrap().border); let (x, y) = (b[0] + b[2] - 2.0, b[1] + b[3] / 2.0); assert!(input::pointer_down(0, x, y, 0).is_ok()); assert!(input::pointer_up(0, x, y, 0).is_ok()); }

    /// typing into a focused input changes its value (not its attribute) with the browser's events in order;
    /// a canceled keydown or beforeinput types nothing
    #[test]
    fn typing_into_a_field_fires_the_browsers_events_and_changes_its_value() {
        let (ids, log) = page(r#"<input id="a" value="ab" style="width:200px;height:20px">"#);
        let a = ids[0];
        click_on(a);
        assert_eq!(num(a, "selectionStart"), 2.0, "a press past the text puts the caret at its end");
        log.borrow_mut().clear();
        key("c", "");
        assert_eq!(text(a, "value"), "abc");
        assert_eq!(with_page(0, |pg| pg.attr(a, "value").map(str::to_string)), Some("ab".into()), "typing leaves the value attribute");
        assert_eq!(*log.borrow(), vec!["keydown", "keypress", "beforeinput/insertText:c", "input/insertText:c", "keyup"]);
        assert_eq!((num(a, "selectionStart"), num(a, "selectionEnd")), (3.0, 3.0));
        // a listener canceling beforeinput keeps the value
        let stop = crate::rt::native(|a| { let ev = a.first().cloned().unwrap(); if let Some(Ok(_)) = dom::method(&ev, "preventDefault", &[]) {} Ok(V::Undef) });
        dom::method(&dom::node_value(0, a), "addEventListener", &[s("beforeinput"), stop.clone()]).unwrap().ok().unwrap();
        key("d", "");
        assert_eq!(text(a, "value"), "abc");
        dom::method(&dom::node_value(0, a), "removeEventListener", &[s("beforeinput"), stop.clone()]).unwrap().ok().unwrap();
        dom::method(&dom::node_value(0, a), "addEventListener", &[s("keydown"), stop.clone()]).unwrap().ok().unwrap();
        log.borrow_mut().clear();
        key("e", "");
        assert_eq!(text(a, "value"), "abc", "a canceled keydown types nothing");
        assert_eq!(*log.borrow(), vec!["keydown", "keyup"]);
        // the value setter makes it dirty: the attribute no longer shows
        dom::method(&dom::node_value(0, a), "removeEventListener", &[s("keydown"), stop]).unwrap().ok().unwrap();
        assert!(put(&dom::node_value(0, a), &s("value"), s("xyz")).is_ok());
        with_page(0, |pg| pg.set_attr(a, "value", "other"));
        assert_eq!(text(a, "value"), "xyz");
        assert_eq!(text(a, "defaultValue"), "other");
    }

    /// the editing keys: Backspace, words with ctrl, shift-selection, select all, typing over a selection, undo/redo
    #[test]
    fn editing_keys_move_select_delete_and_undo_as_a_browser() {
        let (ids, log) = page(r#"<input id="a" value="one two three" style="width:300px;height:20px">"#);
        let a = ids[0];
        click_on(a);
        key("Backspace", "");
        assert_eq!(text(a, "value"), "one two thre");
        key("Backspace", "ctrl");
        assert_eq!(text(a, "value"), "one two ");
        assert!(log.borrow().iter().any(|e| e == "input/deleteWordBackward"));
        key("ArrowLeft", "ctrl"); key("ArrowLeft", "ctrl+shift");
        assert_eq!((num(a, "selectionStart"), num(a, "selectionEnd"), text(a, "selectionDirection")), (0.0, 4.0, "backward".into()));
        for ch in "ONE".chars() { key(&ch.to_string(), ""); }
        assert_eq!(text(a, "value"), "ONEtwo ");
        key("z", "ctrl");
        assert_eq!(text(a, "value"), "one two ", "a run of typing undoes as one step");
        key("z", "ctrl+shift");
        assert_eq!(text(a, "value"), "ONEtwo ");
        key("a", "ctrl"); key("Delete", "");
        assert_eq!(text(a, "value"), "");
        key("Home", ""); for ch in "a😀b".chars() { assert!(type_text(0, &ch.to_string()).is_ok()); }
        assert_eq!(num(a, "selectionStart"), 4.0, "offsets count UTF-16 units");
        key("ArrowLeft", ""); key("ArrowLeft", "");
        assert_eq!(num(a, "selectionStart"), 1.0, "a surrogate pair is one step");
    }

    /// paste, copy and cut are ClipboardEvents; a password's text is never copied; maxlength holds
    #[test]
    fn clipboard_events_paste_copy_and_cut() {
        let (ids, log) = page(r#"<input id="a" value="hello" maxlength="8" style="width:200px;height:20px"><input id="b" type="password" value="secret" style="width:200px;height:20px">"#);
        let (a, b) = (ids[0], ids[1]);
        click_on(a);
        assert!(paste(0, "world!").is_ok());
        assert_eq!(text(a, "value"), "hellowor", "maxlength cuts what would pass it");
        assert!(log.borrow().iter().any(|e| e == "input/insertFromPaste:wor"));
        key("a", "ctrl");
        assert_eq!(copy(0, false).ok().flatten(), Some("hellowor".into()));
        assert_eq!(text(a, "value"), "hellowor");
        assert_eq!(copy(0, true).ok().flatten(), Some("hellowor".into()));
        assert_eq!(text(a, "value"), "");
        assert!(log.borrow().iter().any(|e| e == "input/deleteByCut"));
        click_on(b); key("a", "ctrl");
        assert_eq!(copy(0, false).ok().flatten(), None);
    }

    /// Enter: a textarea's line break; an input's form submits (by its default button's click)
    #[test]
    fn enter_breaks_a_textarea_line_and_submits_an_inputs_form() {
        let (ids, log) = page(r#"<form id="a"><input id="b" style="width:200px;height:20px"><button id="c">Go</button></form><textarea id="d" style="width:200px;height:60px">x</textarea>"#);
        let (b, d) = (ids[1], ids[3]);
        click_on(b);
        log.borrow_mut().clear();
        key("Enter", "");
        assert!(log.borrow().iter().position(|e| e == "click") < log.borrow().iter().position(|e| e == "submit"), "{:?}", log.borrow());
        assert!(log.borrow().contains(&"submit".to_string()));
        click_on(d); key("End", "ctrl");
        key("Enter", ""); key("y", "");
        assert_eq!(text(d, "value"), "x\ny");
        assert!(log.borrow().iter().any(|e| e == "input/insertLineBreak"));
        key("ArrowUp", "");
        assert_eq!(num(d, "selectionStart"), 1.0, "up keeps the column on the line above");
    }

    /// a checkbox flips before its click's listeners and back if one cancels it; a label clicks its control; radio
    /// buttons of a group uncheck each other; :checked follows checkedness, not the attribute
    #[test]
    fn checkboxes_radios_and_labels_act_on_click() {
        let (ids, log) = page(r#"<input id="a" type="checkbox" style="width:20px;height:20px"><label id="b" style="display:block;width:100px;height:20px">L <input id="c" type="radio" name="r" checked style="width:20px;height:20px"></label><input id="d" type="radio" name="r" style="width:20px;height:20px">"#);
        let (a, b, c, d) = (ids[0], ids[1], ids[2], ids[3]);
        click_on(a);
        assert!(on(a));
        assert!(with_page(0, |pg| crate::adapters::page_css::Tree::state(pg, a, "checked")));
        let l = log.borrow().clone();
        assert!(l.iter().position(|e| e == "click").unwrap() < l.iter().position(|e| e == "input").unwrap() && l.contains(&"change".to_string()), "{l:?}");
        let stop = crate::rt::native(|a| { let ev = a.first().cloned().unwrap(); let _ = dom::method(&ev, "preventDefault", &[]); Ok(V::Undef) });
        dom::method(&dom::node_value(0, a), "addEventListener", &[s("click"), stop]).unwrap().ok().unwrap();
        click_on(a);
        assert!(on(a), "a canceled click puts it back");
        click_on(d);
        assert_eq!((on(c), on(d)), (false, true));
        // the label's own text: its radio checks
        let lb = with_page(0, |pg| pg.boxes_now(b).unwrap().border);
        assert!(input::pointer_down(0, lb[0] + 2.0, lb[1] + 5.0, 0).is_ok()); assert!(input::pointer_up(0, lb[0] + 2.0, lb[1] + 5.0, 0).is_ok());
        assert_eq!((on(c), on(d)), (true, false));
    }

    /// an input method's composition: start, updates, the committed text, end
    #[test]
    fn an_input_method_composes_then_commits() {
        let (ids, log) = page(r#"<input id="a" style="width:200px;height:20px">"#);
        let a = ids[0];
        click_on(a);
        log.borrow_mut().clear();
        assert!(compose(0, "k").is_ok()); assert!(compose(0, "ka").is_ok());
        assert_eq!(text(a, "value"), "ka");
        assert!(commit(0, "\u{304b}").is_ok());
        assert_eq!(text(a, "value"), "\u{304b}");
        let l = log.borrow().clone();
        assert_eq!(l.first().map(String::as_str), Some("compositionstart"));
        assert_eq!(l.last().map(String::as_str), Some("compositionend"));
        assert!(l.iter().any(|e| e == "input/insertCompositionText:ka"));
    }

    /// script's selection and range calls
    #[test]
    fn script_selects_and_replaces_ranges() {
        let (ids, _log) = page(r#"<textarea id="a">hello world</textarea>"#);
        let a = ids[0];
        let el = dom::node_value(0, a);
        assert_eq!(text(a, "value"), "hello world");
        dom::method(&el, "setSelectionRange", &[V::Num(6.0), V::Num(11.0)]).unwrap().ok().unwrap();
        dom::method(&el, "setRangeText", &[s("there")]).unwrap().ok().unwrap();
        assert_eq!((text(a, "value"), num(a, "selectionStart"), num(a, "selectionEnd")), ("hello there".into(), 6.0, 11.0));
        dom::method(&el, "setRangeText", &[s("HELLO"), V::Num(0.0), V::Num(5.0), s("select")]).unwrap().ok().unwrap();
        assert_eq!((text(a, "value"), num(a, "selectionStart"), num(a, "selectionEnd")), ("HELLO there".into(), 0.0, 5.0));
        dom::method(&el, "select", &[]).unwrap().ok().unwrap();
        assert_eq!((num(a, "selectionStart"), num(a, "selectionEnd")), (0.0, 11.0));
        assert_eq!(num(a, "textLength"), 11.0);
    }

    /// a keyboard-focused element shows the browser's focus ring (:focus-visible's outline: auto), and getComputedStyle
    /// answers outlines and properties nothing set with their resolved values
    #[test]
    fn focus_rings_and_initial_values_read_as_a_browser() {
        let (ids, _log) = page(r#"<button id="a" style="width:50px;height:20px">A</button><div id="b" style="outline:2px dashed red;outline-offset:3px">x</div>"#);
        let (a, b) = (ids[0], ids[1]);
        let cs = |n: usize, k: &str| { let w = crate::adapters::page_dom::window_value(0); let st = crate::rt::call(&property(&w, &s("getComputedStyle")).unwrap_or(V::Undef), &[dom::node_value(0, n)]).unwrap_or(V::Undef); to_str(&property(&st, &s(k)).unwrap_or(V::Undef)).unwrap_or_default() };
        assert_eq!(cs(a, "outline-style"), "none");
        assert_eq!(cs(a, "outline-width"), "0px");
        assert_eq!(cs(a, "writing-mode"), "horizontal-tb");
        assert_eq!(cs(a, "order"), "0");
        assert_eq!(cs(b, "outline"), "rgb(255, 0, 0) dashed 2px");
        assert_eq!(cs(b, "outline-offset"), "3px");
        key("Tab", "");
        dom::layout(0);
        assert_eq!(with_page(0, |pg| pg.holder("focus")), Some(a));
        assert_eq!(cs(a, "outline-style"), "auto");
        assert_eq!(cs(a, "outline-color"), "rgb(16, 16, 16)");
    }

    /// the window's other globals a library reads: IntersectionObserver (delivered after layout), Range, CSS.escape,
    /// performance.now, document.fonts
    #[test]
    fn window_globals_answer_as_a_browser() {
        let (ids, _log) = page(r#"<div id="a" style="height:50px">hello <b id="b">world</b></div><div id="c" style="position:absolute;top:2000px;height:10px">far</div>"#);
        let (a, b, c) = (ids[0], ids[1], ids[2]);
        let w = dom::window_value(0);
        let g = |k: &str| property(&w, &s(k)).unwrap_or(V::Undef);
        // IntersectionObserver: one entry per target on its first delivery
        let seen: Rc<RefCell<Vec<(bool, f64)>>> = Rc::new(RefCell::new(vec![]));
        let s2 = seen.clone();
        let cb = crate::rt::native(move |x| { let es = x.first().cloned().unwrap_or(V::Undef); let len = to_num(&property(&es, &s("length")).unwrap_or(V::Undef)).unwrap_or(0.0) as usize; for i in 0..len { let e = property(&es, &V::Num(i as f64)).unwrap_or(V::Undef); s2.borrow_mut().push((matches!(property(&e, &s("isIntersecting")).unwrap_or(V::Undef), V::Bool(true)), to_num(&property(&e, &s("intersectionRatio")).unwrap_or(V::Undef)).unwrap_or(-1.0))); } Ok(V::Undef) });
        let io = crate::rt::call(&g("IntersectionObserver"), &[cb]).unwrap_or(V::Undef);
        for n0 in [a, c] { let _ = crate::rt::call(&property(&io, &s("observe")).unwrap_or(V::Undef), &[dom::node_value(0, n0)]); }
        assert!(input::frame(0).is_ok());
        assert_eq!(*seen.borrow(), vec![(true, 1.0), (false, 0.0)]);
        assert!(input::frame(0).is_ok());
        assert_eq!(seen.borrow().len(), 2, "nothing crossed a threshold: nothing delivered");
        // a Range over a text node and an element
        let doc = dom::node_value(0, 0);
        let r = dom::method(&doc, "createRange", &[]).and_then(|x| x.ok()).unwrap_or(V::Undef);
        let t0 = with_page(0, |pg| pg.nodes[a].children[0]);
        let cm = |o: &V, k: &str, a: &[V]| crate::rt::call(&property(o, &s(k)).unwrap_or(V::Undef), a).unwrap_or(V::Undef);
        cm(&r, "setStart", &[dom::node_value(0, t0), V::Num(2.0)]);
        cm(&r, "setEnd", &[dom::node_value(0, with_page(0, |pg| pg.nodes[b].children[0])), V::Num(3.0)]);
        assert_eq!(to_str(&cm(&r, "toString", &[])).unwrap_or_default(), "llo wor");
        let rect = cm(&r, "getBoundingClientRect", &[]);
        assert!(to_num(&property(&rect, &s("width")).unwrap_or(V::Undef)).unwrap_or(0.0) > 0.0);
        let css = g("CSS");
        assert_eq!(to_str(&crate::rt::call(&property(&css, &s("escape")).unwrap_or(V::Undef), &[s("1a.b c")]).unwrap_or(V::Undef)).unwrap_or_default(), "\\31 a\\.b\\ c");
        assert!(matches!(crate::rt::call(&property(&css, &s("supports")).unwrap_or(V::Undef), &[s("display"), s("flex")]).unwrap_or(V::Undef), V::Bool(true)));
        let perf = g("performance");
        assert!(to_num(&crate::rt::call(&property(&perf, &s("now")).unwrap_or(V::Undef), &[]).unwrap_or(V::Undef)).unwrap_or(-1.0) >= 0.0);
        let fonts = property(&doc, &s("fonts")).unwrap_or(V::Undef);
        assert_eq!(to_str(&property(&fonts, &s("status")).unwrap_or(V::Undef)).unwrap_or_default(), "loaded");
    }

    /// scrollIntoView reaches the scroller past ancestors that clip without needing to move, with its options, and
    /// the scroller gets a scroll event on the next frame
    #[test]
    fn scroll_into_view_scrolls_every_ancestor_that_must_move() {
        let (ids, _log) = page(r#"<div id="a" style="width:400px;height:35px;overflow:hidden"><div id="b" style="display:flex;overflow-x:auto;width:355px;height:35px"></div></div>"#);
        let (a, b) = (ids[0], ids[1]);
        let tabs: Vec<usize> = with_page(0, |pg| (0..25).map(|_| { let d = pg.create_element("div", false); pg.set_style_text(d, "flex-shrink:0;width:120px;height:30px"); pg.append(b, d); d }).collect());
        dom::layout(0);
        let seen = Rc::new(Cell::new(0));
        let s2 = seen.clone();
        dom::method(&dom::node_value(0, b), "addEventListener", &[s("scroll"), crate::rt::native(move |_| { s2.set(s2.get() + 1); Ok(V::Undef) })]).unwrap().ok().unwrap();
        let opts = crate::rt::obj(vec![("block", s("nearest")), ("inline", s("nearest"))]);
        dom::method(&dom::node_value(0, tabs[22]), "scrollIntoView", &[opts]).unwrap().ok().unwrap();
        // tab 22 ends at 23 * 120 = 2760: the strip shows its last 355 px there
        assert_eq!(num(b, "scrollLeft"), 2760.0 - 355.0);
        assert_eq!(num(a, "scrollTop"), 0.0, "block nearest: the outer box doesn't move");
        assert_eq!(seen.get(), 0, "the scroll event waits for the frame");
        assert!(input::frame(0).is_ok());
        assert_eq!(seen.get(), 1);
        let opts = crate::rt::obj(vec![("inline", s("start"))]);
        dom::method(&dom::node_value(0, tabs[3]), "scrollIntoView", &[opts]).unwrap().ok().unwrap();
        assert_eq!(num(b, "scrollLeft"), 360.0);
    }

    /// MutationObserver gets childList, attribute and text records for what its observe() covers, all of one task's
    /// together (takeRecords empties them), with old values only when asked
    #[test]
    fn mutation_observers_get_their_records() {
        let (ids, _log) = page(r#"<div id="a"><p id="b">x</p></div><div id="c"></div>"#);
        let (a, b, c) = (ids[0], ids[1], ids[2]);
        let got: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(vec![]));
        let g2 = got.clone();
        let ctor = dom::global("MutationObserver", &[]).unwrap().unwrap_or(V::Undef);
        let mo = crate::rt::call(&ctor, &[crate::rt::native(move |a| {
            let recs = a.first().cloned().unwrap_or(V::Undef);
            let len = to_num(&property(&recs, &s("length")).unwrap_or(V::Undef)).unwrap_or(0.0) as usize;
            for i in 0..len { let r = property(&recs, &n(i as f64)).unwrap_or(V::Undef);
                let k = |x: &str| to_str(&property(&r, &s(x)).unwrap_or(V::Undef)).unwrap_or_default();
                let l = |x: &str| to_num(&property(&property(&r, &s(x)).unwrap_or(V::Undef), &s("length")).unwrap_or(V::Undef)).unwrap_or(-1.0);
                g2.borrow_mut().push(format!("{} +{} -{} {} {}", k("type"), l("addedNodes"), l("removedNodes"), k("attributeName"), k("oldValue"))); }
            Ok(V::Undef)
        })]).unwrap_or(V::Undef);
        let opts = crate::rt::obj(vec![("childList", V::Bool(true)), ("subtree", V::Bool(true)), ("attributeOldValue", V::Bool(true))]);
        let observe = property(&mo, &s("observe")).unwrap_or(V::Undef);
        assert!(crate::rt::call(&observe, &[dom::node_value(0, a), opts]).is_ok());
        // outside what it watches: nothing
        with_page(0, |pg| { let x = pg.create_element("i", false); pg.append(c, x); });
        dom::method(&dom::node_value(0, b), "setAttribute", &[s("title"), s("one")]).unwrap().ok().unwrap();
        dom::method(&dom::node_value(0, b), "setAttribute", &[s("title"), s("two")]).unwrap().ok().unwrap();
        dom::method(&dom::node_value(0, a), "appendChild", &[dom::node_value(0, c)]).unwrap().ok().unwrap();
        dom::method(&dom::node_value(0, c), "remove", &[]).unwrap().ok().unwrap();
        assert!(got.borrow().is_empty(), "records wait for the end of the task");
        assert!(input::frame(0).is_ok());
        assert_eq!(*got.borrow(), vec!["attributes +0 -0 title null", "attributes +0 -0 title one", "childList +1 -0 null null", "childList +0 -1 null null"], "c leaving the body is outside what it watches");
        // takeRecords empties the queue; disconnect stops records
        got.borrow_mut().clear();
        dom::method(&dom::node_value(0, b), "remove", &[]).unwrap().ok().unwrap();
        let taken = crate::rt::call(&property(&mo, &s("takeRecords")).unwrap_or(V::Undef), &[]).unwrap_or(V::Undef);
        assert_eq!(num_of(&taken), 1.0);
        assert!(crate::rt::call(&property(&mo, &s("disconnect")).unwrap_or(V::Undef), &[]).is_ok());
        dom::method(&dom::node_value(0, a), "appendChild", &[dom::node_value(0, b)]).unwrap().ok().unwrap();
        assert!(input::frame(0).is_ok());
        assert!(got.borrow().is_empty());
    }
    fn num_of(v: &V) -> f64 { to_num(&property(v, &s("length")).unwrap_or(V::Undef)).unwrap_or(-1.0) }

    /// new Event / PointerEvent / KeyboardEvent with no JavaScript host: the page's own classes answer
    #[test]
    fn page_event_classes_construct_without_a_host() {
        let _ = page("<div></div>");
        let ev = dom::port("js.new.PointerEvent", &[s("pointerdown"), crate::rt::obj(vec![("clientX", n(5.0)), ("bubbles", V::Bool(true))])]).expect("answered").unwrap_or(V::Undef);
        assert_eq!(to_str(&property(&ev, &s("type")).unwrap_or(V::Undef)).unwrap_or_default(), "pointerdown");
        assert_eq!(to_num(&property(&ev, &s("clientX")).unwrap_or(V::Undef)).unwrap_or(-1.0), 5.0);
        assert!(crate::rt::truthy(&property(&ev, &s("bubbles")).unwrap_or(V::Undef)));
        let k = dom::port("js.new.KeyboardEvent", &[s("keydown"), crate::rt::obj(vec![("key", s("Escape"))])]).expect("answered").unwrap_or(V::Undef);
        assert_eq!(to_str(&property(&k, &s("key")).unwrap_or(V::Undef)).unwrap_or_default(), "Escape");
        let e = dom::port("js.new.Event", &[s("scroll")]).expect("answered").unwrap_or(V::Undef);
        assert!(!crate::rt::truthy(&property(&e, &s("bubbles")).unwrap_or(V::Undef)));
    }

    /// script focus after a key shows the focus ring (:focus-visible), after a pointer press it doesn't
    #[test]
    fn script_focus_after_a_key_shows_the_ring() {
        let (ids, _log) = page(r#"<div id="a" tabindex="0" style="width:50px;height:20px">A</div><div id="b" tabindex="0" style="width:50px;height:20px">B</div>"#);
        let (a, b) = (ids[0], ids[1]);
        let vis = |n: usize| with_page(0, |pg| crate::adapters::page_css::Tree::state(pg, n, "focus-visible"));
        click_on(a);
        assert!(!vis(a));
        key("ArrowRight", "");
        dom::method(&dom::node_value(0, b), "focus", &[]).unwrap().ok().unwrap();
        assert!(vis(b), "focus moved by script after a key shows its ring");
        assert!(input::frame(0).is_ok());
        assert!(with_page(0, |pg| pg.computed_now(b).and_then(|c| crate::adapters::page::other(c, "outline-style")).is_some() || crate::adapters::style::outline(pg.computed_now(b).unwrap()).width > 0.0));
        click_on(a);
        assert!(!vis(a) && !vis(b));
    }

    /// offsetLeft doesn't move when a box between the element and its offset parent scrolls
    #[test]
    fn offset_left_ignores_scrolling() {
        let (ids, _log) = page(r#"<div id="a" style="position:relative;width:200px"><div id="b" style="display:flex;overflow:auto;width:100px"><div style="flex-shrink:0;width:150px;height:10px"></div><div id="c" style="flex-shrink:0;width:50px;height:10px"></div></div></div>"#);
        let (b, c) = (ids[1], ids[2]);
        assert_eq!(num(c, "offsetLeft"), 150.0);
        let _ = crate::rt::put(&dom::node_value(0, b), &s("scrollLeft"), n(100.0));
        assert_eq!(num(b, "scrollLeft"), 100.0);
        assert_eq!(num(c, "offsetLeft"), 150.0);
    }

    /// an outline written with spaced colours and a calc() offset reads as a browser reads it
    #[test]
    fn outlines_read_functions_and_calc() {
        let (ids, _log) = page(r#"<div id="a" style="outline: 2px solid rgb(1, 2, 3); outline-offset: calc(-1 * 2px)">A</div>"#);
        let o = with_page(0, |pg| crate::adapters::style::outline(pg.computed_now(ids[0]).unwrap()));
        assert_eq!((o.style.as_str(), o.width, o.offset, o.color.b), ("solid", 2.0, -2.0, 3.0));
    }

    /// a ring drawn by `:focus-visible::after` (Dockview's tab ring) appears after keyboard focus and goes on a press
    #[test]
    fn a_focus_visible_after_box_carries_its_outline() {
        let (ids, _log) = page(r#"<style>.t{position:relative;width:60px;height:20px} .t:focus-visible::after{position:absolute;content:"";inset:0;outline:1px solid red !important;outline-offset:-1px;z-index:5}</style><div id="a" class="t" tabindex="0">A</div><div id="b" class="t" tabindex="0">B</div>"#);
        let (a, b) = (ids[0], ids[1]);
        let ring = |n: usize| with_page(0, |pg| pg.generated.iter().filter(|g| g.0 == n).map(|g| crate::adapters::style::outline(&g.3)).find(|o| o.width > 0.0).map(|o| (o.width, o.offset)));
        click_on(a);
        assert!(input::frame(0).is_ok());
        assert_eq!(ring(a), None);
        key("ArrowRight", "");
        dom::method(&dom::node_value(0, b), "focus", &[]).unwrap().ok().unwrap();
        assert!(input::frame(0).is_ok());
        assert_eq!(ring(b), Some((1.0, -1.0)));
    }

    /// getComputedStyle gives the transition longhands one entry per property, and a positioned box's inset percentages
    /// in px
    #[test]
    fn computed_transitions_and_insets_read_as_a_browser() {
        let (ids, _log) = page(r#"<div style="position:relative;width:400px;height:100px"><div id="a" style="position:absolute;left:50%;top:0px;transition:top 1s ease-out, left 1s ease-out, opacity 70ms ease-in"></div></div>"#);
        let cs = crate::rt::call(&dom::global("getComputedStyle", &[]).unwrap().unwrap_or(V::Undef), &[dom::node_value(0, ids[0])]).unwrap_or(V::Undef);
        let g = |k: &str| to_str(&property(&cs, &s(k)).unwrap_or(V::Undef)).unwrap_or_default();
        assert_eq!(g("transitionProperty"), "top, left, opacity");
        assert_eq!(g("transitionDuration"), "1s, 1s, 0.07s");
        assert_eq!(g("transitionTimingFunction"), "ease-out, ease-out, ease-in");
        assert_eq!(g("left"), "200px");
    }
}
