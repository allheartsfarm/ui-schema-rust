//! The demo editor's keys and typing (react-codemirror's CustomCodeMirror): the commands of @codemirror/commands
//! 6.8.1's defaultKeymap (standardKeymap included) and historyKeymap, @codemirror/autocomplete 6.18.6's closeBrackets
//! and closeBracketsKeymap, indentWithTab, @codemirror/language's indentOnInput, and @codemirror/lang-html's
//! autoCloseTags, for the one selection range this editor keeps. Each command returns the transaction CodeMirror's
//! would dispatch (same changes, selection and userEvent), or None when CodeMirror's returns false. Keys are looked up
//! the way @codemirror/view's runScopeHandlers does (modifier order, Mod = Ctrl, shifted letters by their base key).
//! Moves that need the browser's layout use the text's columns (a monospace font): vertical moves keep a goal column,
//! and line boundaries are the document's lines. Held to CodeMirror in Chromium by tests/keys.rs.
//! Not bound (and why): the search, fold, completion and lint keys open panels this editor does not draw;
//! PageUp/PageDown move by the editor's height on screen; the syntax moves (Alt-ArrowLeft/Right, Mod-i) and
//! toggleTabFocusMode are left for later.
//!
//! @node package-translation.bpmn pt_ports

use crate::history;
use crate::indent::{count_column, get_indentation, indent_string, IndentContext, Options, INDENT_UNIT};
use crate::lezer::Lang;
use crate::state::{Change, EditorState, TransactionSpec};
use crate::syntax::Syntax;
use crate::text::{byte_at16, len16};
use std::collections::HashMap;

/// A command: the transaction to dispatch, or None (CodeMirror's `false`).
pub type Command = fn(&EditorState) -> Option<TransactionSpec>;

/// `{key, run, shift}`
#[derive(Clone)]
pub struct KeyBinding {
    pub key: &'static str,
    pub run: Command,
    pub shift: Option<Command>,
}

const fn kb(key: &'static str, run: Command, shift: Option<Command>) -> KeyBinding {
    KeyBinding { key, run, shift }
}

// ---- the document as lines -------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
struct Line<'a> {
    from: usize,
    to: usize,
    number: usize,
    text: &'a str,
}

fn line_at(doc: &str, pos: usize) -> Line<'_> {
    let b = byte_at16(doc, pos);
    let start = doc[..b].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let end = doc[b..].find('\n').map(|i| b + i).unwrap_or(doc.len());
    let from = len16(&doc[..start]);
    Line { from, to: from + len16(&doc[start..end]), number: doc[..start].matches('\n').count() + 1, text: &doc[start..end] }
}

fn line_n(doc: &str, n: usize) -> Line<'_> {
    let mut from = 0;
    for (i, t) in doc.split('\n').enumerate() {
        if i + 1 == n {
            return Line { from, to: from + len16(t), number: n, text: t };
        }
        from += len16(t) + 1;
    }
    line_at(doc, len16(doc))
}

fn slice(doc: &str, from: usize, to: usize) -> &str {
    let n = len16(doc);
    let (a, b) = (byte_at16(doc, from.min(n)), byte_at16(doc, to.min(n)));
    &doc[a..b.max(a)]
}

fn lines(doc: &str) -> usize {
    doc.matches('\n').count() + 1
}

fn leading(s: &str) -> &str {
    &s[..s.len() - s.trim_start().len()]
}

fn spec(changes: Vec<Change>, sel: (usize, usize), user_event: Option<&str>) -> TransactionSpec {
    TransactionSpec { changes, selection: Some((sel.0, Some(sel.1))), user_event: user_event.map(String::from), ..Default::default() }
}

fn select(anchor: usize, head: usize) -> TransactionSpec {
    spec(vec![], (anchor, head), Some("select"))
}

fn tab_size(state: &EditorState) -> usize {
    state.resolved().tab_size.first().copied().unwrap_or(4)
}

fn lang(state: &EditorState) -> Option<Lang> {
    state.resolved().languages.first().copied()
}

fn syntax(state: &EditorState) -> Option<Syntax> {
    lang(state).map(|l| Syntax::parse(l, state.doc.as_str()))
}

/// The language at a position (languageDataAt), the top one without a tree
fn lang_at(state: &EditorState, pos: usize, side: i8) -> Option<Lang> {
    syntax(state).map(|s| s.lang_at(pos, side))
}

/// ChangeSet.mapPos for changes in positions of the old document (CodeMirror's rules: a position at the start of a
/// replaced range stays before it; an insertion at the position goes before it only with assoc < 0)
fn map_pos(changes: &[Change], pos: usize, assoc: i8) -> usize {
    let mut cs: Vec<&Change> = changes.iter().collect();
    cs.sort_by_key(|c| c.from);
    let (mut pos_a, mut pos_b) = (0usize, 0usize);
    for c in cs {
        let to = c.to.unwrap_or(c.from);
        if c.from > pos_a {
            if c.from > pos {
                return pos_b + (pos - pos_a);
            }
            pos_b += c.from - pos_a;
            pos_a = c.from;
        }
        let ins = len16(&c.insert);
        if to > pos || (to == pos && assoc < 0 && to == c.from) {
            return if pos == pos_a || assoc < 0 { pos_b } else { pos_b + ins };
        }
        pos_b += ins;
        pos_a = to;
    }
    pos_b + (pos - pos_a)
}

/// A command that ran but has nothing to dispatch (CodeMirror's `return true` without a transaction)
pub const HANDLED: &str = "(handled)";

pub fn is_handled_only(t: &TransactionSpec) -> bool {
    t.user_event.as_deref() == Some(HANDLED)
}

// ---- character categories (charCategorizer) ------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cat {
    Word,
    Space,
    Other,
}

fn word_chars(lang: Option<Lang>) -> &'static str {
    match lang {
        Some(Lang::JavaScript { .. }) => "$",
        Some(Lang::Css) => "-",
        Some(Lang::Html) => "-._",
        _ => "",
    }
}

fn categorize(s: &str, wc: &str) -> Cat {
    for c in s.chars() {
        if c.is_whitespace() {
            continue;
        }
        if c.is_ascii_alphanumeric() || c == '_' || wc.contains(c) {
            return Cat::Word;
        }
        if (c as u32) > 0x80 && (c.to_uppercase().ne(c.to_lowercase()) || ('\u{3040}'..='\u{9fff}').contains(&c) || ('\u{ac00}'..='\u{d7af}').contains(&c)) {
            return Cat::Word;
        }
    }
    if s.chars().all(|c| c.is_whitespace()) && !s.is_empty() {
        return Cat::Space;
    }
    if s.is_empty() {
        return Cat::Space;
    }
    Cat::Other
}

/// The next cluster break in a line (a code point; joined emoji sequences count as one in CodeMirror, not here)
fn cluster_break(text: &str, pos: usize, forward: bool) -> usize {
    let mut at = 0;
    let mut prev = 0;
    for c in text.chars() {
        let next = at + c.len_utf16();
        if forward && at >= pos {
            return next;
        }
        if !forward && next >= pos {
            return if next == pos { at } else { prev };
        }
        prev = at;
        at = next;
    }
    if forward {
        len16(text)
    } else {
        prev.min(pos)
    }
}

/// A character test made from the first character moved over (byGroup)
type Check = Box<dyn Fn(&str) -> bool>;
/// byGroup's maker
type By<'a> = &'a dyn Fn(&str) -> Check;
/// (start token, partner token, matched)
type BracketMatch = ((usize, usize), Option<(usize, usize)>, bool);

// ---- moving -----------------------------------------------------------------------------------------------------

/// `view.moveByChar(range, forward, by)` for a cursor at pos
fn move_by_char(state: &EditorState, pos: usize, forward: bool, by: Option<By>) -> usize {
    let doc = state.doc.as_str();
    let mut line = line_at(doc, pos);
    let mut cur = pos;
    let mut check: Option<Check> = None;
    loop {
        let (next, ch) = {
            let rel = cur - line.from;
            let at_end = if forward { rel >= len16(line.text) } else { rel == 0 };
            if at_end {
                if line.number == if forward { lines(doc) } else { 1 } {
                    return cur;
                }
                line = line_n(doc, if forward { line.number + 1 } else { line.number - 1 });
                (if forward { line.from } else { line.to }, "\n".to_string())
            } else {
                let b = cluster_break(line.text, rel, forward);
                let ch = slice(line.text, rel.min(b), rel.max(b)).to_string();
                (line.from + b, ch)
            }
        };
        match &check {
            None => match by {
                None => return next,
                Some(f) => check = Some(f(&ch)),
            },
            Some(c) => {
                if !c(&ch) {
                    return cur;
                }
            }
        }
        cur = next;
    }
}

fn by_group(state: &EditorState, pos: usize) -> impl Fn(&str) -> Check {
    let wc = word_chars(lang_at(state, pos, -1));
    move |start: &str| {
        let cat = std::cell::Cell::new(categorize(start, wc));
        Box::new(move |next: &str| {
            let n = categorize(next, wc);
            if cat.get() == Cat::Space {
                cat.set(n);
            }
            cat.get() == n
        })
    }
}

fn move_sel(state: &EditorState, anchor: usize, head: usize, goal: Option<usize>) -> Option<TransactionSpec> {
    let s = state.selection;
    if s.anchor == anchor && s.head == head && (goal.is_none() || goal == state.goal_column) {
        return None;
    }
    let mut t = select(anchor, head);
    t.goal_column = goal;
    Some(t)
}

fn cursor_char(state: &EditorState, forward: bool) -> Option<TransactionSpec> {
    let s = state.selection;
    let p = if s.empty() { move_by_char(state, s.head, forward, None) } else if forward { s.to() } else { s.from() };
    move_sel(state, p, p, None)
}
fn select_char(state: &EditorState, forward: bool) -> Option<TransactionSpec> {
    let s = state.selection;
    move_sel(state, s.anchor, move_by_char(state, s.head, forward, None), None)
}
fn cursor_group(state: &EditorState, forward: bool) -> Option<TransactionSpec> {
    let s = state.selection;
    let g = by_group(state, s.head);
    let p = if s.empty() { move_by_char(state, s.head, forward, Some(&g)) } else if forward { s.to() } else { s.from() };
    move_sel(state, p, p, None)
}
fn select_group(state: &EditorState, forward: bool) -> Option<TransactionSpec> {
    let s = state.selection;
    let g = by_group(state, s.head);
    move_sel(state, s.anchor, move_by_char(state, s.head, forward, Some(&g)), None)
}
fn line_boundary(state: &EditorState, head: usize, forward: bool) -> usize {
    let doc = state.doc.as_str();
    let line = line_at(doc, head);
    if forward {
        return line.to;
    }
    let space = len16(leading(slice(line.text, 0, 100)));
    if space > 0 && head != line.from + space {
        line.from + space
    } else {
        line.from
    }
}
/// `view.moveVertically(range, forward)` with a goal column
fn move_vertically(state: &EditorState, head: usize, forward: bool) -> (usize, usize) {
    let doc = state.doc.as_str();
    let line = line_at(doc, head);
    let ts = tab_size(state);
    let goal = state.goal_column.unwrap_or_else(|| count_column(line.text, ts, Some(head - line.from)));
    let target = if forward { line.number + 1 } else { line.number.wrapping_sub(1) };
    if target == 0 {
        return (0, goal);
    }
    if target > lines(doc) {
        return (len16(doc), goal);
    }
    let l = line_n(doc, target);
    let mut at = 0;
    let mut col = 0;
    for c in l.text.chars() {
        let w = if c == '\t' { ts - col % ts } else { 1 };
        if col + w > goal {
            // nearer side of the character
            if goal - col > w / 2 && w > 1 {
                at += c.len_utf16();
            }
            break;
        }
        col += w;
        at += c.len_utf16();
    }
    (l.from + at, goal)
}
fn cursor_line(state: &EditorState, forward: bool) -> Option<TransactionSpec> {
    let s = state.selection;
    if !s.empty() && state.goal_column.is_none() {
        // a selection collapses toward the move, then moves (CodeMirror moves the range's head)
    }
    let (p, goal) = move_vertically(state, s.head, forward);
    move_sel(state, p, p, Some(goal))
}
fn select_line_move(state: &EditorState, forward: bool) -> Option<TransactionSpec> {
    let s = state.selection;
    let (p, goal) = move_vertically(state, s.head, forward);
    move_sel(state, s.anchor, p, Some(goal))
}

fn cursor_char_left(s: &EditorState) -> Option<TransactionSpec> { cursor_char(s, false) }
fn cursor_char_right(s: &EditorState) -> Option<TransactionSpec> { cursor_char(s, true) }
fn select_char_left(s: &EditorState) -> Option<TransactionSpec> { select_char(s, false) }
fn select_char_right(s: &EditorState) -> Option<TransactionSpec> { select_char(s, true) }
fn cursor_group_left(s: &EditorState) -> Option<TransactionSpec> { cursor_group(s, false) }
fn cursor_group_right(s: &EditorState) -> Option<TransactionSpec> { cursor_group(s, true) }
fn select_group_left(s: &EditorState) -> Option<TransactionSpec> { select_group(s, false) }
fn select_group_right(s: &EditorState) -> Option<TransactionSpec> { select_group(s, true) }
fn cursor_line_up(s: &EditorState) -> Option<TransactionSpec> { cursor_line(s, false) }
fn cursor_line_down(s: &EditorState) -> Option<TransactionSpec> { cursor_line(s, true) }
fn select_line_up(s: &EditorState) -> Option<TransactionSpec> { select_line_move(s, false) }
fn select_line_down(s: &EditorState) -> Option<TransactionSpec> { select_line_move(s, true) }
fn cursor_line_boundary_backward(s: &EditorState) -> Option<TransactionSpec> {
    let p = line_boundary(s, s.selection.head, false);
    move_sel(s, p, p, None)
}
fn cursor_line_boundary_forward(s: &EditorState) -> Option<TransactionSpec> {
    let p = line_boundary(s, s.selection.head, true);
    move_sel(s, p, p, None)
}
fn select_line_boundary_backward(s: &EditorState) -> Option<TransactionSpec> {
    move_sel(s, s.selection.anchor, line_boundary(s, s.selection.head, false), None)
}
fn select_line_boundary_forward(s: &EditorState) -> Option<TransactionSpec> {
    move_sel(s, s.selection.anchor, line_boundary(s, s.selection.head, true), None)
}
fn cursor_doc_start(_s: &EditorState) -> Option<TransactionSpec> {
    Some(select(0, 0))
}
fn cursor_doc_end(s: &EditorState) -> Option<TransactionSpec> {
    let n = s.doc.len();
    Some(select(n, n))
}
fn select_doc_start(s: &EditorState) -> Option<TransactionSpec> {
    Some(select(s.selection.anchor, 0))
}
fn select_doc_end(s: &EditorState) -> Option<TransactionSpec> {
    Some(select(s.selection.anchor, s.doc.len()))
}
fn select_all(s: &EditorState) -> Option<TransactionSpec> {
    Some(spec(vec![], (0, s.doc.len()), Some("select")))
}
fn select_line(s: &EditorState) -> Option<TransactionSpec> {
    let doc = s.doc.as_str();
    let l = line_at(doc, s.selection.from());
    Some(select(l.from, (l.to + 1).min(len16(doc))))
}
fn simplify_selection(s: &EditorState) -> Option<TransactionSpec> {
    let sel = s.selection;
    if sel.empty() {
        return None;
    }
    Some(select(sel.head, sel.head))
}

// ---- deleting ---------------------------------------------------------------------------------------------------

fn delete_by(state: &EditorState, by: impl Fn(usize) -> usize) -> Option<TransactionSpec> {
    if !state.editable() {
        return None;
    }
    let s = state.selection;
    let (mut from, mut to) = (s.from(), s.to());
    let mut event = "delete.selection";
    if from == to {
        let towards = by(from);
        if towards < from {
            event = "delete.backward";
        } else if towards > from {
            event = "delete.forward";
        }
        from = from.min(towards);
        to = to.max(towards);
    }
    if from == to {
        return None;
    }
    Some(spec(vec![Change::new(from, to, "")], (from, from), Some(event)))
}

fn delete_by_char(state: &EditorState, forward: bool, by_indent_unit: bool) -> Option<TransactionSpec> {
    let doc = state.doc.as_str();
    delete_by(state, |pos| {
        let line = line_at(doc, pos);
        let before = slice(line.text, 0, pos - line.from);
        if by_indent_unit && !forward && pos > line.from && pos < line.from + 200 && before.chars().all(|c| c == ' ' || c == '\t') {
            if before.ends_with('\t') {
                return pos - 1;
            }
            let col = count_column(before, tab_size(state), None);
            let drop = if col.is_multiple_of(INDENT_UNIT) { INDENT_UNIT } else { col % INDENT_UNIT };
            let mut p = pos;
            let b: Vec<char> = before.chars().collect();
            for i in 0..drop {
                if b.len() > i && b[b.len() - 1 - i] == ' ' {
                    p -= 1;
                } else {
                    break;
                }
            }
            return p;
        }
        let mut target = cluster_break(line.text, pos - line.from, forward) + line.from;
        if target == pos && line.number != if forward { lines(doc) } else { 1 } {
            target = if forward { target + 1 } else { target - 1 };
        }
        target
    })
}

fn delete_by_group(state: &EditorState, forward: bool) -> Option<TransactionSpec> {
    let doc = state.doc.as_str();
    let head = state.selection.head;
    let wc = word_chars(lang_at(state, head, -1));
    delete_by(state, |start| {
        let line = line_at(doc, start);
        let mut pos = start;
        let mut cat: Option<Cat> = None;
        loop {
            if pos == if forward { line.to } else { line.from } {
                if pos == start && line.number != if forward { lines(doc) } else { 1 } {
                    pos = if forward { pos + 1 } else { pos - 1 };
                }
                break;
            }
            let next = cluster_break(line.text, pos - line.from, forward) + line.from;
            let ch = slice(line.text, pos.min(next) - line.from, pos.max(next) - line.from);
            let n = categorize(ch, wc);
            if cat.is_some() && Some(n) != cat {
                break;
            }
            if ch != " " || pos != start {
                cat = Some(n);
            }
            pos = next;
        }
        pos
    })
}

fn delete_char_backward(s: &EditorState) -> Option<TransactionSpec> { delete_by_char(s, false, true) }
fn delete_char_forward(s: &EditorState) -> Option<TransactionSpec> { delete_by_char(s, true, false) }
fn delete_group_backward(s: &EditorState) -> Option<TransactionSpec> { delete_by_group(s, false) }
fn delete_group_forward(s: &EditorState) -> Option<TransactionSpec> { delete_by_group(s, true) }

// ---- lines ------------------------------------------------------------------------------------------------------

/// selectedLineBlocks for the one range: (from, to) of the lines it touches
fn line_block(state: &EditorState) -> (usize, usize) {
    let doc = state.doc.as_str();
    let s = state.selection;
    let start = line_at(doc, s.from());
    let mut end = line_at(doc, s.to());
    if !s.empty() && s.to() == end.from && end.number > start.number {
        end = line_at(doc, s.to() - 1);
    }
    (start.from, end.to)
}

fn move_line(state: &EditorState, forward: bool) -> Option<TransactionSpec> {
    if !state.editable() {
        return None;
    }
    let doc = state.doc.as_str();
    let (from, to) = line_block(state);
    let len = len16(doc);
    if if forward { to == len } else { from == 0 } {
        return None;
    }
    let next = line_at(doc, if forward { to + 1 } else { from - 1 });
    let size = len16(next.text) + 1;
    let s = state.selection;
    if forward {
        Some(spec(
            vec![Change::new(from, from, &format!("{}\n", next.text)), Change::new(to, next.to, "")],
            ((s.anchor + size).min(len), (s.head + size).min(len)),
            Some("move.line"),
        ))
    } else {
        Some(spec(vec![Change::new(next.from, from, ""), Change::new(to, to, &format!("\n{}", next.text))], (s.anchor - size, s.head - size), Some("move.line")))
    }
}

fn copy_line(state: &EditorState, forward: bool) -> Option<TransactionSpec> {
    if !state.editable() {
        return None;
    }
    let doc = state.doc.as_str();
    let (from, to) = line_block(state);
    let text = slice(doc, from, to);
    let change = if forward { Change::new(from, from, &format!("{text}\n")) } else { Change::new(to, to, &format!("\n{text}")) };
    let s = state.selection;
    let m = |p: usize, assoc: i8| map_pos(std::slice::from_ref(&change), p, assoc);
    let sel = if s.empty() { (m(s.head, -1), m(s.head, -1)) } else if s.anchor < s.head { (m(s.anchor, 1), m(s.head, -1)) } else { (m(s.anchor, -1), m(s.head, 1)) };
    Some(spec(vec![change], sel, Some("input.copyline")))
}

fn delete_line(state: &EditorState) -> Option<TransactionSpec> {
    if !state.editable() {
        return None;
    }
    let doc = state.doc.as_str();
    let (mut from, mut to) = line_block(state);
    if from > 0 {
        from -= 1;
    } else if to < len16(doc) {
        to += 1;
    }
    let change = Change::new(from, to, "");
    let (p, _) = move_vertically(state, state.selection.head, true);
    let m = map_pos(std::slice::from_ref(&change), p, -1);
    Some(spec(vec![change], (m, m), Some("delete.line")))
}

fn insert_blank_line(state: &EditorState) -> Option<TransactionSpec> {
    if !state.editable() {
        return None;
    }
    let l = line_at(state.doc.as_str(), state.selection.head);
    Some(spec(vec![Change::new(l.to, l.to, "\n")], (l.to + 1, l.to + 1), Some("input")))
}

/// changeBySelectedLine: each touched line's change from f, the range mapped with assoc 1
fn change_by_selected_line(state: &EditorState, mut f: impl FnMut(Line, &mut Vec<Change>)) -> (Vec<Change>, (usize, usize)) {
    let doc = state.doc.as_str();
    let s = state.selection;
    let mut changes = vec![];
    let mut pos = s.from();
    while pos <= s.to() {
        let line = line_at(doc, pos);
        if s.empty() || s.to() > line.from {
            f(line, &mut changes);
        }
        pos = line.to + 1;
    }
    let sel = (map_pos(&changes, s.anchor, 1), map_pos(&changes, s.head, 1));
    (changes, sel)
}

fn indent_more(state: &EditorState) -> Option<TransactionSpec> {
    if !state.editable() {
        return None;
    }
    let unit = indent_string(INDENT_UNIT);
    let (changes, sel) = change_by_selected_line(state, |l, c| c.push(Change::new(l.from, l.from, &unit)));
    Some(spec(changes, sel, Some("input.indent")))
}

fn indent_less(state: &EditorState) -> Option<TransactionSpec> {
    if !state.editable() {
        return None;
    }
    let ts = tab_size(state);
    let (changes, sel) = change_by_selected_line(state, |l, c| {
        let space = leading(l.text);
        if space.is_empty() {
            return;
        }
        let col = count_column(space, ts, None);
        let insert = indent_string(col.saturating_sub(INDENT_UNIT));
        let keep = space.chars().zip(insert.chars()).take_while(|(a, b)| a == b).count();
        c.push(Change::new(l.from + keep, l.from + len16(space), &insert[keep..]));
    });
    Some(spec(changes, sel, Some("delete.dedent")))
}

fn indent_selection(state: &EditorState) -> Option<TransactionSpec> {
    if !state.editable() {
        return None;
    }
    let syn = syntax(state)?;
    let doc = state.doc.as_str();
    let mut updated: HashMap<usize, usize> = HashMap::new();
    let s = state.selection;
    let mut changes = vec![];
    let mut pos = s.from();
    while pos <= s.to() {
        let line = line_at(doc, pos);
        if s.empty() || s.to() > line.from {
            let cx = IndentContext { doc, tab_size: tab_size(state), options: Options { override_indentation: Some(updated.clone()), ..Default::default() } };
            if let Some(mut indent) = get_indentation(&cx, &syn, line.from) {
                if line.text.trim().is_empty() {
                    indent = 0;
                }
                let cur = leading(line.text);
                let norm = indent_string(indent);
                if cur != norm || s.from() < line.from + len16(cur) {
                    updated.insert(line.from, indent);
                    changes.push(Change::new(line.from, line.from + len16(cur), &norm));
                }
            }
        }
        pos = line.to + 1;
    }
    if changes.is_empty() {
        return Some(TransactionSpec { user_event: Some(HANDLED.into()), ..Default::default() });
    }
    let sel = (map_pos(&changes, s.anchor, 1), map_pos(&changes, s.head, 1));
    Some(spec(changes, sel, Some("indent")))
}

// ---- newlines ---------------------------------------------------------------------------------------------------

/// isBetweenBrackets: Some((from, to)) of the whitespace between an opening and closing bracket around pos
fn is_between_brackets(state: &EditorState, syn: Option<&Syntax>, pos: usize) -> Option<(usize, usize)> {
    let doc = state.doc.as_str();
    let before = slice(doc, pos.saturating_sub(1), pos);
    let after = slice(doc, pos, pos + 1);
    if (before == "(" && after == ")") || (before == "[" && after == "]") || (before == "{" && after == "}") {
        return Some((pos, pos));
    }
    let syn = syn?;
    let context = syn.resolve_inner(pos, 0);
    let before = syn.child_before(context, pos);
    let after = syn.child_after(context, pos);
    if let (Some(b), Some(a)) = (before, after) {
        let (bn, an) = (&syn.nodes[b], &syn.nodes[a]);
        if bn.to <= pos && an.from >= pos && bn.ty.closed_by.contains(&an.ty.name) {
            let lb = line_at(doc, bn.to);
            let la = line_at(doc, an.from);
            if la.from > lb.to && !slice(doc, bn.to, an.from).trim().is_empty() {
                return None;
            }
            if la.from > lb.to {
                return None;
            }
            return Some((bn.to, an.from));
        }
    }
    None
}

fn insert_newline_and_indent(state: &EditorState) -> Option<TransactionSpec> {
    if !state.editable() {
        return None;
    }
    let doc = state.doc.as_str();
    let syn = syntax(state);
    let s = state.selection;
    let (mut from, mut to) = (s.from(), s.to());
    let line = line_at(doc, from);
    let explode = if from == to { is_between_brackets(state, syn.as_ref(), from) } else { None };
    let cx = IndentContext { doc, tab_size: tab_size(state), options: Options { simulate_break: Some(from), simulate_double_break: explode.is_some(), ..Default::default() } };
    let indent = syn
        .as_ref()
        .and_then(|sy| get_indentation(&cx, sy, from))
        .unwrap_or_else(|| count_column(leading(line_at(doc, from).text), tab_size(state), None));
    while to < line.to && slice(line.text, to - line.from, to - line.from + 1).chars().all(char::is_whitespace) {
        to += 1;
    }
    if let Some((f, t)) = explode {
        from = f;
        to = t;
    } else if from > line.from && from < line.from + 100 && slice(line.text, 0, from - line.from).trim().is_empty() {
        from = line.from;
    }
    let ind = indent_string(indent);
    let mut insert = format!("\n{ind}");
    if explode.is_some() {
        insert.push('\n');
        insert.push_str(&indent_string(cx.line_indent(line.from, -1)));
    }
    let head = from + 1 + len16(&ind);
    Some(spec(vec![Change::new(from, to, &insert)], (head, head), Some("input")))
}

// ---- comments ---------------------------------------------------------------------------------------------------

struct CommentTokens {
    line: Option<&'static str>,
    block: Option<(&'static str, &'static str)>,
}

fn comment_tokens(lang: Option<Lang>) -> CommentTokens {
    match lang {
        Some(Lang::JavaScript { .. }) => CommentTokens { line: Some("//"), block: Some(("/*", "*/")) },
        Some(Lang::Css) => CommentTokens { line: None, block: Some(("/*", "*/")) },
        Some(Lang::Html) => CommentTokens { line: None, block: Some(("<!--", "-->")) },
        _ => CommentTokens { line: None, block: None },
    }
}

fn comment_config(state: &EditorState, pos: usize) -> CommentTokens {
    comment_tokens(lang_at(state, pos, 1))
}

/// findBlockComment
fn find_block_comment(doc: &str, (open, close): (&str, &str), from: usize, to: usize) -> Option<((usize, usize), (usize, usize))> {
    const M: usize = 50;
    let text_before = slice(doc, from.saturating_sub(M), from);
    let text_after = slice(doc, to, to + M);
    let space_before = len16(&text_before[text_before.trim_end().len()..]);
    let space_after = len16(leading(text_after));
    let before_off = len16(text_before) - space_before;
    if before_off >= len16(open) && slice(text_before, before_off - len16(open), before_off) == open && slice(text_after, space_after, space_after + len16(close)) == close {
        return Some(((from - space_before, (space_before > 0) as usize), (to + space_after, (space_after > 0) as usize)));
    }
    let (start_text, end_text) = if to - from <= 2 * M { (slice(doc, from, to), slice(doc, from, to)) } else { (slice(doc, from, from + M), slice(doc, to - M, to)) };
    let start_space = len16(leading(start_text));
    let end_space = len16(&end_text[end_text.trim_end().len()..]);
    let end_off = len16(end_text) as isize - end_space as isize - len16(close) as isize;
    if end_off >= 0 && slice(start_text, start_space, start_space + len16(open)) == open && slice(end_text, end_off as usize, end_off as usize + len16(close)) == close {
        let ws = |s: &str| s.chars().next().map(char::is_whitespace).unwrap_or(false);
        let e = end_off as usize;
        return Some((
            (from + start_space + len16(open), ws(slice(start_text, start_space + len16(open), start_space + len16(open) + 1)) as usize),
            (to - end_space - len16(close), (e > 0 && ws(slice(end_text, e - 1, e))) as usize),
        ));
    }
    None
}

fn change_block_comment(state: &EditorState, from: usize, to: usize) -> Option<Vec<Change>> {
    let doc = state.doc.as_str();
    let tok = comment_config(state, from).block?;
    match find_block_comment(doc, tok, from, to) {
        None => Some(vec![Change::new(from, from, &format!("{} ", tok.0)), Change::new(to, to, &format!(" {}", tok.1))]),
        Some(((open, om), (close, cm))) => Some(vec![Change::new(open - len16(tok.0), open + om, ""), Change::new(close - cm, close + len16(tok.1), "")]),
    }
}

/// the default selection mapping of a transaction without one (cursor assoc -1, a range's ends inward)
fn mapped_sel(state: &EditorState, changes: &[Change]) -> (usize, usize) {
    let s = state.selection;
    if s.empty() {
        let p = map_pos(changes, s.head, -1);
        return (p, p);
    }
    let (f, t) = (map_pos(changes, s.from(), 1), map_pos(changes, s.to(), -1));
    if s.anchor <= s.head { (f, t) } else { (t, f) }
}

fn toggle_block_comment(state: &EditorState) -> Option<TransactionSpec> {
    if !state.editable() {
        return None;
    }
    let s = state.selection;
    let changes = change_block_comment(state, s.from(), s.to())?;
    let sel = mapped_sel(state, &changes);
    Some(spec(changes, sel, None))
}

fn toggle_line_comment(state: &EditorState, token: &str) -> Option<TransactionSpec> {
    let doc = state.doc.as_str();
    let s = state.selection;
    struct L<'a> {
        line: Line<'a>,
        comment: isize,
        indent: usize,
        empty: bool,
    }
    let mut ls: Vec<L> = vec![];
    let mut min_indent = usize::MAX;
    let mut pos = s.from();
    while pos <= s.to() {
        let line = line_at(doc, pos);
        if s.empty() || s.to() > line.from {
            let indent = len16(leading(line.text));
            let empty = indent == len16(line.text);
            let comment = if slice(line.text, indent, indent + len16(token)) == token { indent as isize } else { -1 };
            if indent < len16(line.text) && indent < min_indent {
                min_indent = indent;
            }
            ls.push(L { line, comment, indent, empty });
        }
        pos = line.to + 1;
    }
    if min_indent < usize::MAX {
        for l in ls.iter_mut() {
            if l.indent < len16(l.line.text) {
                l.indent = min_indent;
            }
        }
    }
    let single = ls.len() == 1;
    if ls.iter().any(|l| l.comment < 0 && (!l.empty || single)) {
        let changes: Vec<Change> = ls.iter().filter(|l| single || !l.empty).map(|l| Change::new(l.line.from + l.indent, l.line.from + l.indent, &format!("{token} "))).collect();
        let sel = (map_pos(&changes, s.anchor, 1), map_pos(&changes, s.head, 1));
        return Some(spec(changes, sel, None));
    }
    if ls.iter().any(|l| l.comment >= 0) {
        let mut changes = vec![];
        for l in &ls {
            if l.comment >= 0 {
                let from = l.line.from + l.comment as usize;
                let mut to = from + len16(token);
                if slice(l.line.text, to - l.line.from, to - l.line.from + 1) == " " {
                    to += 1;
                }
                changes.push(Change::new(from, to, ""));
            }
        }
        let sel = mapped_sel(state, &changes);
        return Some(spec(changes, sel, None));
    }
    None
}

fn toggle_comment(state: &EditorState) -> Option<TransactionSpec> {
    if !state.editable() {
        return None;
    }
    let doc = state.doc.as_str();
    let line = line_at(doc, state.selection.from());
    let cfg = comment_config(state, line.from);
    if let Some(t) = cfg.line {
        return toggle_line_comment(state, t);
    }
    cfg.block?;
    // toggleBlockCommentByLine: the selected lines, from their indentation
    let s = state.selection;
    let from_line = line_at(doc, s.from());
    let mut to_line = if s.to() <= from_line.to { from_line } else { line_at(doc, s.to()) };
    if to_line.from > from_line.from && to_line.from == s.to() {
        to_line = if s.to() == from_line.to + 1 { from_line } else { line_at(doc, s.to() - 1) };
    }
    let changes = change_block_comment(state, from_line.from + len16(leading(from_line.text)), to_line.to)?;
    let sel = mapped_sel(state, &changes);
    Some(spec(changes, sel, None))
}

// ---- brackets ---------------------------------------------------------------------------------------------------

fn matching_nodes(ty: &crate::lezer::lr::NodeTypeData, dir: i8) -> Option<Vec<&'static str>> {
    let by: &[&'static str] = if dir < 0 { ty.opened_by } else { ty.closed_by };
    if !by.is_empty() {
        return Some(by.to_vec());
    }
    const B: &str = "()[]{}";
    if ty.name.len() == 1 {
        if let Some(i) = B.find(ty.name) {
            if i % 2 == if dir < 0 { 1 } else { 0 } {
                return Some(vec![&B[(i as isize + dir as isize) as usize..(i as isize + dir as isize) as usize + 1]]);
            }
        }
    }
    None
}

/// matchBrackets through the tree (matchMarkedBrackets): (start, end of the partner, matched)
fn match_brackets(syn: &Syntax, pos: usize, dir: i8) -> Option<BracketMatch> {
    let mut cur = Some(syn.resolve_inner(pos, dir));
    while let Some(c) = cur {
        let n = &syn.nodes[c];
        if let Some(matching) = matching_nodes(n.ty, dir).filter(|_| n.from < n.to) {
            let inside = if dir > 0 { pos >= n.from && pos < n.to } else { pos > n.from && pos <= n.to };
            if inside {
                let start = (n.from, n.to);
                let Some(parent) = n.parent else { return Some((start, None, false)) };
                let kids = &syn.nodes[parent].children;
                let idx = kids.iter().position(|&k| k == c)?;
                let seq: Vec<usize> = if dir < 0 { kids[..idx].iter().rev().copied().collect() } else { kids[idx + 1..].to_vec() };
                let mut depth = 0;
                for k in seq {
                    let kn = &syn.nodes[k];
                    if depth == 0 && matching.contains(&kn.ty.name) && kn.from < kn.to {
                        return Some((start, Some((kn.from, kn.to)), true));
                    } else if matching_nodes(kn.ty, dir).is_some() {
                        depth += 1;
                    } else if matching_nodes(kn.ty, -dir).is_some() {
                        if depth == 0 {
                            return Some((start, (kn.from < kn.to).then_some((kn.from, kn.to)), false));
                        }
                        depth -= 1;
                    }
                }
                return Some((start, None, false));
            }
        }
        cur = n.parent;
    }
    // matchPlainBrackets (brackets the tree does not mark) is not ported: the four grammars mark theirs
    None
}

fn cursor_matching_bracket(state: &EditorState) -> Option<TransactionSpec> {
    let syn = syntax(state)?;
    let head = state.selection.head;
    let len = state.doc.len();
    let m = match_brackets(&syn, head, -1)
        .or_else(|| match_brackets(&syn, head, 1))
        .or_else(|| if head > 0 { match_brackets(&syn, head - 1, 1) } else { None })
        .or_else(|| if head < len { match_brackets(&syn, head + 1, -1) } else { None })?;
    let (start, end, _) = m;
    let end = end?;
    let p = if start.0 == head { end.1 } else { end.0 };
    Some(select(p, p))
}

// ---- typing -----------------------------------------------------------------------------------------------------

fn close_bracket_tokens(lang: Option<Lang>) -> &'static [&'static str] {
    match lang {
        Some(Lang::Json) => &["[", "{", "\""],
        Some(Lang::JavaScript { .. }) => &["(", "[", "{", "'", "\"", "`"],
        _ => &["(", "[", "{", "'", "\""],
    }
}

fn closing(tok: &str) -> String {
    const DEF: &[(char, char)] = &[('(', ')'), ('[', ']'), ('{', '}'), ('<', '>'), ('«', '»'), ('»', '«'), ('［', '］'), ('｛', '｝')];
    let c = tok.chars().next().unwrap();
    DEF.iter().find(|(o, _)| *o == c).map(|(_, x)| x.to_string()).unwrap_or_else(|| if (c as u32) < 128 { c.to_string() } else { char::from_u32(c as u32 + 1).unwrap_or(c).to_string() })
}

fn next_char(doc: &str, pos: usize) -> String {
    slice(doc, pos, pos + 2).chars().next().map(|c| c.to_string()).unwrap_or_default()
}
fn prev_char(doc: &str, pos: usize) -> String {
    slice(doc, pos.saturating_sub(2), pos).chars().last().map(|c| c.to_string()).unwrap_or_default()
}

fn delete_bracket_pair(state: &EditorState) -> Option<TransactionSpec> {
    if !state.editable() {
        return None;
    }
    let doc = state.doc.as_str();
    let s = state.selection;
    if !s.empty() {
        return None;
    }
    let before = prev_char(doc, s.head);
    for tok in close_bracket_tokens(lang_at(state, s.head, -1)) {
        if *tok == before && next_char(doc, s.head) == closing(tok) {
            let l = len16(tok);
            return Some(spec(vec![Change::new(s.head - l, s.head + l, "")], (s.head - l, s.head - l), Some("delete.backward")));
        }
    }
    None
}

/// closeBrackets' insertBracket for typed text
fn insert_bracket(state: &EditorState, text: &str) -> Option<TransactionSpec> {
    let doc = state.doc.as_str();
    let s = state.selection;
    let l = lang_at(state, s.head, -1);
    let toks = close_bracket_tokens(l);
    for tok in toks {
        let closed = closing(tok);
        if text == *tok {
            let tl = len16(tok);
            if closed == *tok {
                // handleSame (no triple quotes in these languages)
                if !s.empty() {
                    let mut t = spec(vec![Change::new(s.from(), s.from(), tok), Change::new(s.to(), s.to(), tok)], (s.anchor + tl, s.head + tl), Some("input.type"));
                    t.close_bracket_at = Some(s.to() + tl);
                    return Some(t);
                }
                let pos = s.head;
                let next = next_char(doc, pos);
                if next == *tok {
                    if node_start(state, pos) {
                        let mut t = spec(vec![Change::new(pos, pos, &format!("{tok}{tok}"))], (pos + tl, pos + tl), Some("input.type"));
                        t.close_bracket_at = Some(pos + tl);
                        return Some(t);
                    } else if state.closed_brackets.contains(&pos) {
                        return Some(spec(vec![Change::new(pos, pos + tl, tok)], (pos + tl, pos + tl), Some("input.type")));
                    }
                } else if categorize(&next, word_chars(l)) != Cat::Word {
                    let prev = slice(doc, pos.saturating_sub(1), pos);
                    let can_start = categorize(prev, word_chars(l)) != Cat::Word || prev.is_empty();
                    if can_start && !probably_in_string(state, pos, tok) {
                        let mut t = spec(vec![Change::new(pos, pos, &format!("{tok}{tok}"))], (pos + tl, pos + tl), Some("input.type"));
                        t.close_bracket_at = Some(pos + tl);
                        return Some(t);
                    }
                }
                return None;
            }
            // handleOpen
            let cl = len16(&closed);
            if !s.empty() {
                let mut t = spec(vec![Change::new(s.from(), s.from(), tok), Change::new(s.to(), s.to(), &closed)], (s.anchor + tl, s.head + tl), Some("input.type"));
                t.close_bracket_at = Some(s.to() + tl);
                return Some(t);
            }
            let next = next_char(doc, s.head);
            if next.is_empty() || next.chars().all(char::is_whitespace) || ")]}:;>".contains(next.as_str()) {
                let mut t = spec(vec![Change::new(s.head, s.head, &format!("{tok}{closed}"))], (s.head + tl, s.head + tl), Some("input.type"));
                t.close_bracket_at = Some(s.head + tl);
                let _ = cl;
                return Some(t);
            }
            return None;
        }
        if text == closed && state.closed_brackets.contains(&s.from()) {
            // handleClose
            if s.empty() && next_char(doc, s.head) == closed {
                let cl = len16(&closed);
                return Some(spec(vec![Change::new(s.head, s.head + cl, &closed)], (s.head + cl, s.head + cl), Some("input.type")));
            }
            return None;
        }
    }
    None
}

fn node_start(state: &EditorState, pos: usize) -> bool {
    let Some(syn) = syntax(state) else { return false };
    let n = syn.resolve_inner(pos + 1, 0);
    syn.nodes[n].parent.is_some() && syn.nodes[n].from == pos
}

fn probably_in_string(state: &EditorState, pos: usize, quote: &str) -> bool {
    let Some(syn) = syntax(state) else { return false };
    let doc = state.doc.as_str();
    let mut node = syn.resolve_inner(pos, -1);
    for _ in 0..5 {
        let n = &syn.nodes[node];
        let start = slice(doc, n.from, n.to.min(n.from + len16(quote)));
        let quote_pos = start.find(quote);
        if quote_pos == Some(0) {
            let mut first = syn.first_child(node);
            while let Some(f) = first.filter(|&f| syn.nodes[f].from == n.from && syn.nodes[f].to - syn.nodes[f].from > len16(quote)) {
                if slice(doc, syn.nodes[f].to - len16(quote), syn.nodes[f].to) == quote {
                    return false;
                }
                first = syn.first_child(f);
            }
            return true;
        }
        let parent = if n.to == pos { n.parent } else { None };
        match parent {
            Some(p) => node = p,
            None => break,
        }
    }
    false
}

const SELF_CLOSERS: &[&str] = &["area", "base", "br", "col", "command", "embed", "frame", "hr", "img", "input", "keygen", "link", "meta", "param", "source", "track", "wbr", "menuitem"];

/// lang-html's autoCloseTags, after the typed transaction: the completing transaction, if any
fn auto_close_tags(state: &EditorState, text: &str) -> Option<TransactionSpec> {
    let syn = syntax(state)?;
    let doc = state.doc.as_str();
    let head = state.selection.head;
    if syn.lang_at(head, -1) != Lang::Html {
        return None;
    }
    let did_type = slice(doc, head.saturating_sub(1), head) == text;
    let after = syn.resolve_inner(head, -1);
    let element_name = |tree: Option<usize>| -> String {
        let Some(t) = tree else { return String::new() };
        let Some(tag) = syn.first_child(t) else { return String::new() };
        syn.nodes[tag].children.iter().find(|&&c| syn.name(c) == "TagName").map(|&c| slice(doc, syn.nodes[c].from, syn.nodes[c].to.min(head)).to_string()).unwrap_or_default()
    };
    let to = head + if slice(doc, head, head + 1) == ">" { 1 } else { 0 };
    if did_type && text == ">" && syn.name(after) == "EndTag" {
        let tag = syn.nodes[after].parent?;
        let el = syn.nodes[tag].parent;
        let last_close = el.and_then(|e| syn.last_child(e)).map(|l| syn.name(l) == "CloseTag").unwrap_or(false);
        let name = element_name(el);
        if !last_close && !name.is_empty() && !SELF_CLOSERS.contains(&name.as_str()) {
            return Some(spec(vec![Change::new(head, to, &format!("</{name}>"))], (head, head), Some("input.complete")));
        }
    } else if did_type && text == "/" && syn.name(after) == "IncompleteCloseTag" {
        let tag = syn.nodes[after].parent?;
        let last_close = syn.last_child(tag).map(|l| syn.name(l) == "CloseTag").unwrap_or(false);
        let name = element_name(Some(tag));
        if syn.nodes[after].from + 2 == head && !last_close && !name.is_empty() && !SELF_CLOSERS.contains(&name.as_str()) {
            let insert = format!("{name}>");
            let h = head + len16(&insert);
            return Some(spec(vec![Change::new(head, to, &insert)], (h, h), Some("input.complete")));
        }
    }
    None
}

/// indentOnInput's rules per language
fn indent_on_input_matches(lang: Option<Lang>, line_start: &str) -> bool {
    let t = line_start.trim_start();
    match lang {
        Some(Lang::Json) => t == "}" || t == "]",
        Some(Lang::JavaScript { .. }) => t == "case " || t == "default:" || t == "{" || t == "}" || t == "</",
        Some(Lang::Css) => t == "}",
        Some(Lang::Html) => {
            let b = t.as_bytes();
            t.starts_with("</") && b.len() > 3 && t[2..t.len() - 1].chars().all(|c| c.is_alphanumeric() || c == '_') && !t[2..t.len() - 1].is_empty() && {
                let last = t.chars().last().unwrap();
                !(last.is_alphanumeric() || last == '_')
            }
        }
        None => false,
    }
}

/// indentOnInput's transaction filter: the typed transaction with the line reindented, as one transaction
fn indent_on_input(state: &EditorState, mut tr: TransactionSpec) -> TransactionSpec {
    if !state.resolved().indent_on_input || tr.changes.is_empty() || !matches!(tr.user_event.as_deref(), Some(u) if u.starts_with("input.type") || u.starts_with("input.complete")) {
        return tr;
    }
    let rules_lang = lang_at(state, state.selection.head, -1);
    let Ok((next, _)) = state.apply(&tr) else { return tr };
    let doc = next.doc.as_str();
    let head = next.selection.head;
    let line = line_at(doc, head);
    if head > line.from + 200 || !indent_on_input_matches(rules_lang, slice(doc, line.from, head)) {
        return tr;
    }
    let Some(syn) = syntax(&next) else { return tr };
    let cx = IndentContext { doc, tab_size: tab_size(&next), options: Options::default() };
    let Some(indent) = get_indentation(&cx, &syn, line.from) else { return tr };
    let cur = leading(line.text);
    let norm = indent_string(indent);
    if cur == norm {
        return tr;
    }
    // the reindented whitespace lies before the typed text, so its positions are the same in the old document
    let first = tr.changes.iter().map(|c| c.from).min().unwrap_or(0);
    if line.from + len16(cur) > first {
        return tr;
    }
    let delta = len16(&norm) as isize - len16(cur) as isize;
    tr.changes.insert(0, Change::new(line.from, line.from + len16(cur), &norm));
    if let Some((a, h)) = tr.selection {
        let m = |p: usize| if p >= line.from + len16(cur) { (p as isize + delta) as usize } else { p };
        tr.selection = Some((m(a), h.map(m)));
    }
    if let Some(p) = tr.close_bracket_at {
        tr.close_bracket_at = Some((p as isize + delta) as usize);
    }
    tr
}

/// What typing `text` does: the input handlers (closeBrackets, then autoCloseTags), else the browser's insert;
/// indentOnInput's filter on each. One or two transactions, in order.
pub fn input(state: &EditorState, text: &str) -> Vec<TransactionSpec> {
    if !state.editable() {
        return vec![];
    }
    let s = state.selection;
    let n = text.chars().count();
    if state.resolved().close_brackets && (n == 1 || (n == 2 && len16(text) == 2 && text.chars().count() == 1)) {
        if let Some(t) = insert_bracket(state, text) {
            return vec![indent_on_input(state, t)];
        }
    }
    let insert = spec(vec![Change::new(s.from(), s.to(), text)], (s.from() + len16(text), s.from() + len16(text)), Some("input.type"));
    if (text == ">" || text == "/") && s.empty() && lang(state) == Some(Lang::Html) {
        if let Ok((next, _)) = state.apply(&insert) {
            if let Some(t2) = auto_close_tags(&next, text) {
                return vec![insert, t2];
            }
        }
    }
    vec![indent_on_input(state, insert)]
}

// ---- keymaps ----------------------------------------------------------------------------------------------------

fn undo(s: &EditorState) -> Option<TransactionSpec> { history::undo(s) }
fn redo(s: &EditorState) -> Option<TransactionSpec> { history::redo(s) }
fn undo_selection(s: &EditorState) -> Option<TransactionSpec> { history::undo_selection(s) }
fn redo_selection(s: &EditorState) -> Option<TransactionSpec> { history::redo_selection(s) }
fn move_line_up(s: &EditorState) -> Option<TransactionSpec> { move_line(s, false) }
fn move_line_down(s: &EditorState) -> Option<TransactionSpec> { move_line(s, true) }
fn copy_line_up(s: &EditorState) -> Option<TransactionSpec> { copy_line(s, false) }
fn copy_line_down(s: &EditorState) -> Option<TransactionSpec> { copy_line(s, true) }

/// closeBracketsKeymap
pub fn close_brackets_keymap() -> Vec<KeyBinding> {
    vec![kb("Backspace", delete_bracket_pair, None)]
}

/// defaultKeymap (standardKeymap included), Linux and Windows bindings
pub fn default_keymap() -> Vec<KeyBinding> {
    vec![
        kb("Alt-ArrowUp", move_line_up, None),
        kb("Shift-Alt-ArrowUp", copy_line_up, None),
        kb("Alt-ArrowDown", move_line_down, None),
        kb("Shift-Alt-ArrowDown", copy_line_down, None),
        kb("Escape", simplify_selection, None),
        kb("Mod-Enter", insert_blank_line, None),
        kb("Alt-l", select_line, None),
        kb("Mod-[", indent_less, None),
        kb("Mod-]", indent_more, None),
        kb("Mod-Alt-\\", indent_selection, None),
        kb("Shift-Mod-k", delete_line, None),
        kb("Shift-Mod-\\", cursor_matching_bracket, None),
        kb("Mod-/", toggle_comment, None),
        kb("Alt-A", toggle_block_comment, None),
        kb("ArrowLeft", cursor_char_left, Some(select_char_left)),
        kb("Mod-ArrowLeft", cursor_group_left, Some(select_group_left)),
        kb("ArrowRight", cursor_char_right, Some(select_char_right)),
        kb("Mod-ArrowRight", cursor_group_right, Some(select_group_right)),
        kb("ArrowUp", cursor_line_up, Some(select_line_up)),
        kb("ArrowDown", cursor_line_down, Some(select_line_down)),
        kb("Home", cursor_line_boundary_backward, Some(select_line_boundary_backward)),
        kb("Mod-Home", cursor_doc_start, Some(select_doc_start)),
        kb("End", cursor_line_boundary_forward, Some(select_line_boundary_forward)),
        kb("Mod-End", cursor_doc_end, Some(select_doc_end)),
        kb("Enter", insert_newline_and_indent, Some(insert_newline_and_indent)),
        kb("Mod-a", select_all, None),
        kb("Backspace", delete_char_backward, Some(delete_char_backward)),
        kb("Delete", delete_char_forward, None),
        kb("Mod-Backspace", delete_group_backward, None),
        kb("Mod-Delete", delete_group_forward, None),
    ]
}

/// historyKeymap
pub fn history_keymap() -> Vec<KeyBinding> {
    vec![
        kb("Mod-z", undo, None),
        kb("Mod-y", redo, None),
        kb("Ctrl-Shift-z", redo, None),
        kb("Mod-u", undo_selection, None),
        kb("Alt-u", redo_selection, None),
    ]
}

/// indentWithTab
pub fn indent_with_tab() -> KeyBinding {
    kb("Tab", indent_more, Some(indent_less))
}

/// The demo's keymap, in its order (the search, fold, completion and lint keymaps bind nothing here)
pub fn demo_keymap() -> Vec<KeyBinding> {
    let mut v = close_brackets_keymap();
    v.extend(default_keymap());
    v.extend(history_keymap());
    v.push(indent_with_tab());
    v
}

/// normalizeKeyName: Alt-Ctrl-Meta-Shift-name, Mod as Ctrl
pub fn normalize(name: &str) -> String {
    let mut parts: Vec<&str> = name.split('-').collect();
    let mut key = parts.pop().unwrap_or("").to_string();
    if key.is_empty() {
        key = "-".into();
    }
    let (mut alt, mut ctrl, mut shift, mut meta) = (false, false, false, false);
    for p in parts {
        match p {
            "Alt" | "a" => alt = true,
            "Ctrl" | "c" | "Control" | "Mod" => ctrl = true,
            "Shift" | "s" => shift = true,
            "Meta" | "m" | "Cmd" => meta = true,
            _ => {}
        }
    }
    format!("{}{}{}{}{}", if alt { "Alt-" } else { "" }, if ctrl { "Ctrl-" } else { "" }, if meta { "Meta-" } else { "" }, if shift { "Shift-" } else { "" }, key)
}

/// A key press: the key's name as the browser gives it (`k`, `K`, `ArrowLeft`, `Enter`, `/`) and the modifiers.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyPress {
    pub key: String,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
}

fn with_mods(name: &str, p: &KeyPress, shift: bool) -> String {
    format!("{}{}{}{}{}", if p.alt { "Alt-" } else { "" }, if p.ctrl { "Ctrl-" } else { "" }, if p.meta { "Meta-" } else { "" }, if shift && p.shift { "Shift-" } else { "" }, name)
}

/// runScopeHandlers for a key press: the first binding of the state's keymaps whose command runs.
pub fn run_key(state: &EditorState, press: &KeyPress) -> Option<TransactionSpec> {
    let is_char = press.key.chars().count() == 1 && press.key != " ";
    let mut names = vec![with_mods(&press.key, press, !is_char)];
    if is_char && (press.shift || press.alt || press.meta) {
        let base = press.key.to_lowercase();
        if base != press.key || press.shift {
            names.push(with_mods(&base, press, true));
        }
    }
    let keymaps = state.resolved().keymaps.clone();
    for name in names {
        for km in &keymaps {
            for b in km.iter() {
                let mut cands: Vec<(String, Command)> = vec![(normalize(b.key), b.run)];
                if let Some(sh) = b.shift {
                    cands.push((normalize(&format!("Shift-{}", b.key)), sh));
                }
                for (k, cmd) in cands {
                    if k == name {
                        if let Some(t) = cmd(state) {
                            return Some(t);
                        }
                    }
                }
            }
        }
    }
    None
}
