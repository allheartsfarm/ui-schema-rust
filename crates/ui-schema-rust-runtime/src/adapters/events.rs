// React's events raised in the egui shell as a browser raises them (events.json, written as events_table.rs; the
// handlers the originals hold are listed and checked by `package release`, EVENTS.md). While egui.rs draws the rendered
// tree it keeps the path of parts (elements) from the root to the one being drawn; an event raised on a part runs
// React's three phases over that path: the capture handlers (onXCapture) from the root down, then the target's and
// (when the event bubbles) its ancestors' handlers up to the root. stopPropagation ends the walk; preventDefault marks
// the event, and for keys the shell then keeps the key from the widget (a number field refusing a letter). The event
// carries its family's fields (events.json fields): type, target and currentTarget (nodeName, value, checked, name, id),
// eventPhase, key and modifiers for keys, clientX/clientY and button for the pointer, and nativeEvent.
// Inputs the widgets don't report themselves are raised here too: focus and blur, keys (before the widget reads them),
// the pointer entering, leaving and moving over a part, pressing and releasing on it, a secondary click (contextmenu),
// a double click, the wheel, a click on a part with no widget of its own (a Box with onClick), copy, cut and paste
// in a focused widget, and a form's submit (a submit button's click or Enter in a text input).
use crate::adapters::events_table::EVENTS;
use crate::rt::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

/// one part on the drawn path: its tag and props (handlers and what its event target reports)
#[derive(Clone)]
pub struct Part { tag: String, props: Rc<Vec<(String, V)>> }

#[derive(Default)]
struct Frame {
    // events already raised this frame by a part inside (post-order: the innermost raises first and bubbles to the rest)
    taken: Vec<&'static str>,
    // widgets whose focus, blur and hover were raised this frame (a container's draw answers its first widget's response too)
    seen: Vec<egui::Id>,
    // the innermost part under the pointer this frame, and the draw sequence number it was found at
    hit: Option<(Part, u64)>,
    seq: u64,
    // Enter pressed in a text input of this form (its props, this frame): the form's first submit button is clicked
    // when it is drawn, else the form is submitted when it is left (implicit submission)
    pending_submit: Option<Rc<Vec<(String, V)>>>,
}
thread_local! {
    static PATH: RefCell<Vec<Part>> = const { RefCell::new(Vec::new()) };
    static FRAME: RefCell<Frame> = RefCell::new(Frame::default());
    // per part (by its egui id where egui.rs drew it): the pointer was inside last frame; the widget id it drew (focus)
    static INSIDE: RefCell<HashMap<egui::Id, bool>> = RefCell::new(HashMap::new());
    static WIDGET: RefCell<HashMap<egui::Id, egui::Id>> = RefCell::new(HashMap::new());
    // each scroll area's offset last frame
    static SCROLLS: RefCell<HashMap<egui::Id, egui::Vec2>> = RefCell::new(HashMap::new());
    // widgets whose focus was raised and not yet their blur (egui can report a lost focus on two frames)
    static FOCUSED: RefCell<std::collections::HashSet<egui::Id>> = RefCell::new(std::collections::HashSet::new());
    // handler counts on the path, so a part knows cheaply whether any part around it listens
    static LISTENING: RefCell<HashMap<String, usize>> = RefCell::new(HashMap::new());
}

fn row(prop: &str) -> Option<(&'static str, &'static str, bool, &'static str)> { EVENTS.iter().find(|r| r.0 == prop).copied() }
fn handler(props: &[(String, V)], k: &str) -> Option<V> { props.iter().find(|(x, _)| x == k).and_then(|(_, v)| if let V::Func(_) = v { Some(v.clone()) } else { None }) }
fn is_handler(k: &str) -> bool { k.len() > 2 && k.starts_with("on") && k.as_bytes()[2].is_ascii_uppercase() }

/// called once a frame before drawing
pub fn frame_start() { FRAME.with(|f| *f.borrow_mut() = Frame::default()); PATH.with(|p| p.borrow_mut().clear()); LISTENING.with(|l| l.borrow_mut().clear()); }

/// a part's event target: what the DOM element reports (nodeName in capitals, its value, checked, name, id, type)
fn target_of(p: &Part) -> V {
    let t = obj(vec![("nodeName", s(&p.tag.to_uppercase())), ("tagName", s(&p.tag.to_uppercase()))]);
    for k in ["value", "checked", "name", "id", "type", "disabled"] { if let Some((_, v)) = p.props.iter().find(|(x, _)| x == k) { let _ = put(&t, &s(k), v.clone()); } }
    t
}

/// entering a part while drawing (egui.rs draw_node): it joins the path
pub fn enter(tag: &str, props: &[(String, V)]) {
    let handlers: Vec<(String, V)> = props.iter().filter(|(k, v)| is_handler(k) && matches!(v, V::Func(_))).cloned().collect();
    let mut kept = handlers.clone();
    for k in ["value", "checked", "name", "id", "type", "disabled"] { if let Some(x) = props.iter().find(|(x, _)| x == k) { kept.push(x.clone()); } }
    LISTENING.with(|l| { let mut l = l.borrow_mut(); for (k, _) in &handlers { *l.entry(k.trim_end_matches("Capture").to_string()).or_default() += 1; } });
    PATH.with(|p| p.borrow_mut().push(Part { tag: tag.to_string(), props: Rc::new(kept) }));
}
fn is_submit_button(p: &Part) -> bool { p.tag == "button" && !matches!(p.props.iter().find(|(k, _)| k == "type").map(|(_, v)| v), Some(V::Str(t)) if matches!(&**t, "button" | "reset")) }
/// leaving it (a form with Enter pending and no submit button drawn is submitted now)
pub fn leave() -> Result<(), V> {
    let top = PATH.with(|p| p.borrow().last().cloned());
    if let Some(top) = top.filter(|t| t.tag == "form") {
        let due = FRAME.with(|f| { let mut f = f.borrow_mut(); if f.pending_submit.as_ref().is_some_and(|x| Rc::ptr_eq(x, &top.props)) { f.pending_submit = None; true } else { false } });
        if due { submit()?; }
    }
    if let Some(p) = PATH.with(|p| p.borrow_mut().pop()) {
        LISTENING.with(|l| { let mut l = l.borrow_mut(); for (k, v) in p.props.iter() { if is_handler(k) && matches!(v, V::Func(_)) { if let Some(c) = l.get_mut(k.trim_end_matches("Capture")) { *c = c.saturating_sub(1); } } } });
    }
    Ok(())
}
/// some part on the path (the current one included) has a handler for this event (bubbling or capture)
pub fn listening(prop: &str) -> bool { LISTENING.with(|l| l.borrow().get(prop).copied().unwrap_or(0) > 0) }
// prop or prop+"Capture" holds a function; compared in place (this runs for every part and event name each frame:
// building the "Capture" text was 13% of a keystroke with a screen reader on)
fn own(props: &[(String, V)], prop: &str) -> bool { props.iter().any(|(k, v)| matches!(v, V::Func(_)) && (k == prop || (k.len() == prop.len() + 7 && k.starts_with(prop) && k.ends_with("Capture")))) }

/// raise `prop` (onClick, onKeyDown ...) on the part being drawn, with `ev` (an event object whose target the caller
/// may have filled: the control's value and checked). `props` are the target's own props: when they aren't the current
/// part's (a part drawn inside a widget, like a list item's button), the target is a part inside the current one.
/// Answers whether a handler called preventDefault.
pub fn dispatch(props: &[(String, V)], prop: &str, ev: V) -> Result<bool, V> {
    let mut path = PATH.with(|p| p.borrow().clone());
    let same = path.last().map(|p| p.props.iter().filter(|(k, _)| is_handler(k)).count() == props.iter().filter(|(k, v)| is_handler(k) && matches!(v, V::Func(_))).count()
        && props.iter().filter(|(k, _)| is_handler(k)).all(|(k, v)| match (v, handler(&p.props, k)) { (V::Func(_), Some(h)) => same_value(v, &h), (V::Func(_), None) => false, _ => true })).unwrap_or(false);
    if !same { path.push(Part { tag: String::new(), props: Rc::new(props.iter().filter(|(k, _)| is_handler(k) || ["value", "checked", "name", "id", "type"].contains(&k.as_str())).cloned().collect()) }); }
    run_phases(&path, prop, ev)
}

fn run_phases(path: &[Part], prop: &str, ev: V) -> Result<bool, V> {
    let (ty, bubbles, _) = row(prop).map(|r| (r.1, r.2, r.3)).unwrap_or((prop, true, "base"));
    let stopped = Rc::new(Cell::new(false));
    let prevented = Rc::new(Cell::new(false));
    let target = match property(&ev, &s("target")) { Ok(t @ V::Obj(_)) => t, _ => V::Undef };
    let last = path.last().map(target_of).unwrap_or(V::Undef);
    let target = if let V::Obj(_) = target { for k in ["nodeName", "tagName"] { if matches!(property(&target, &s(k)), Ok(V::Undef)) { let _ = put(&target, &s(k), property(&last, &s(k)).unwrap_or(V::Undef)); } } target } else { last };
    let (st, pr) = (stopped.clone(), prevented.clone());
    let stop = native(move |_| { st.set(true); Ok(V::Undef) });
    let prevent = native(move |_| { pr.set(true); Ok(V::Undef) });
    let (st2, pr2) = (stopped.clone(), prevented.clone());
    let native_ev = obj(vec![("type", s(ty)), ("target", target.clone()), ("preventDefault", prevent.clone()), ("stopPropagation", stop.clone())]);
    for (k, v) in fields(&ev) { if !matches!(k.as_str(), "target" | "currentTarget" | "preventDefault" | "stopPropagation" | "nativeEvent") { let _ = put(&native_ev, &s(&k), v); } }
    for (k, v) in [("type", s(ty)), ("bubbles", V::Bool(bubbles)), ("cancelable", V::Bool(true)), ("defaultPrevented", V::Bool(false)), ("isTrusted", V::Bool(true)), ("timeStamp", n(now_ms())),
        ("target", target), ("nativeEvent", native_ev.clone()), ("preventDefault", prevent), ("stopPropagation", stop),
        ("isDefaultPrevented", native(move |_| Ok(V::Bool(pr2.get())))), ("isPropagationStopped", native(move |_| Ok(V::Bool(st2.get())))), ("persist", native(|_| Ok(V::Undef)))] {
        let _ = put(&ev, &s(k), v);
    }
    // the same handler (one function handed to the root and kept on a part inside, as a design system's wrapper does)
    // runs once for one event
    let mut called: Vec<V> = vec![];
    let capture = format!("{prop}Capture");
    let k = path.len();
    // eventPhase as React reports it: React listens at the root, so a capture handler sees 1 and every other 3 (the
    // target's own included)
    let mut order: Vec<(usize, &str, f64)> = (0..k).map(|i| (i, capture.as_str(), 1.0)).collect();
    if bubbles { order.extend((0..k).rev().map(|i| (i, prop, 3.0))); } else { order.push((k - 1, prop, 3.0)); }
    for (i, name, phase) in order {
        if stopped.get() { break; }
        let Some(h) = handler(&path[i].props, name) else { continue };
        if called.iter().any(|c| same_value(c, &h)) { continue; }
        called.push(h.clone());
        // at the target, currentTarget is the target object itself (what it reports, such as a scroll position)
        let _ = put(&ev, &s("currentTarget"), if i + 1 == k { property(&ev, &s("target")).unwrap_or(V::Undef) } else { target_of(&path[i]) });
        let _ = put(&ev, &s("eventPhase"), n(phase));
        call(&h, &[ev.clone()])?;
        if prevented.get() { let _ = put(&ev, &s("defaultPrevented"), V::Bool(true)); let _ = put(&native_ev, &s("defaultPrevented"), V::Bool(true)); }
    }
    let _ = put(&ev, &s("currentTarget"), V::Null);
    let _ = put(&ev, &s("eventPhase"), n(0.0));
    Ok(prevented.get())
}

fn fields(v: &V) -> Vec<(String, V)> { if let V::Obj(o) = v { let o = o.borrow(); o.keys.iter().map(|k| k.to_string()).zip(o.vals.iter().cloned()).collect() } else { vec![] } }
pub(crate) fn now_ms() -> f64 { crate::bridge::clock_ms() }

fn mods(m: egui::Modifiers) -> Vec<(&'static str, V)> { vec![("altKey", V::Bool(m.alt)), ("ctrlKey", V::Bool(m.ctrl)), ("metaKey", V::Bool(m.mac_cmd || (m.command && !m.ctrl))), ("shiftKey", V::Bool(m.shift))] }
fn mouse_ev(ui: &egui::Ui, button: f64) -> V {
    let (pos, m, down) = ui.input(|i| (i.pointer.latest_pos().unwrap_or_default(), i.modifiers, i.pointer.primary_down() as u8 as f64 + 2.0 * i.pointer.secondary_down() as u8 as f64));
    let mut f = vec![("clientX", n(pos.x as f64)), ("clientY", n(pos.y as f64)), ("pageX", n(pos.x as f64)), ("pageY", n(pos.y as f64)), ("screenX", n(pos.x as f64)), ("screenY", n(pos.y as f64)), ("button", n(button)), ("buttons", n(down)),
        ("pointerId", n(1.0)), ("pointerType", s("mouse")), ("isPrimary", V::Bool(true)), ("relatedTarget", V::Null)];
    f.extend(mods(m));
    obj(f)
}

/// the DOM's key and code for an egui key (`text`: what the key typed, when it typed something)
pub fn dom_key(k: egui::Key, shift: bool, text: Option<&str>) -> (String, String) {
    use egui::Key as K;
    let name = k.name();
    let code = match k {
        K::ArrowUp | K::ArrowDown | K::ArrowLeft | K::ArrowRight => format!("Arrow{name}"),
        K::Num0 | K::Num1 | K::Num2 | K::Num3 | K::Num4 | K::Num5 | K::Num6 | K::Num7 | K::Num8 | K::Num9 => format!("Digit{name}"),
        _ if name.len() == 1 && name.as_bytes()[0].is_ascii_uppercase() => format!("Key{name}"),
        K::OpenBracket => "BracketLeft".into(), K::CloseBracket => "BracketRight".into(), K::Equals => "Equal".into(), K::Questionmark => "Slash".into(),
        _ => name.to_string(),
    };
    let key = if let Some(t) = text { t.to_string() } else { match k {
        K::ArrowUp | K::ArrowDown | K::ArrowLeft | K::ArrowRight => format!("Arrow{name}"),
        K::Space => " ".into(),
        _ if name.len() == 1 && name.as_bytes()[0].is_ascii_uppercase() => if shift { name.to_string() } else { name.to_lowercase() },
        _ => { let sym = k.symbol_or_name(); if sym.chars().count() == 1 { sym.to_string() } else { name.to_string() } }
    } };
    (key, code)
}

/// before a part is drawn: when it drew the focused widget last frame and some part on the path listens for keys,
/// raise keydown, keypress and keyup for this frame's keys, and take away the ones a handler prevented (with the text
/// they would type), so the widget never sees them
pub fn keys_before(ui: &egui::Ui) -> Result<(), V> {
    if !(["onKeyDown", "onKeyPress", "onKeyUp", "onCopy", "onCut", "onPaste", "onSubmit"].iter().any(|p| listening(p))) { return Ok(()); }
    let at = ui.id();
    let Some(w) = WIDGET.with(|m| m.borrow().get(&at).copied()) else { return Ok(()) };
    if !ui.memory(|m| m.has_focus(w)) { return Ok(()); }
    let events = ui.input(|i| i.events.clone());
    let current = PATH.with(|p| p.borrow().last().cloned());
    let Some(cur) = current else { return Ok(()) };
    let mut drop = vec![false; events.len()];
    let mut drop_text = false;
    for (i, e) in events.iter().enumerate() {
        match e {
            egui::Event::Key { key, pressed, modifiers, repeat, .. } => {
                let typed = events.get(i + 1).and_then(|x| if let egui::Event::Text(t) = x { Some(t.as_str()) } else { None });
                let (k, code) = dom_key(*key, modifiers.shift, typed);
                let mut f = vec![("key", s(&k)), ("code", s(&code)), ("repeat", V::Bool(*repeat)), ("location", n(0.0))];
                f.extend(mods(*modifiers));
                if *pressed {
                    let no = run_phases(&PATH.with(|p| p.borrow().clone()), "onKeyDown", obj(f.clone()))?;
                    // keypress: a key typing text (or Enter), unless keydown was prevented
                    let mut no_press = false;
                    if !no && (typed.is_some() || *key == egui::Key::Enter) && !(modifiers.ctrl || modifiers.command) && listening("onKeyPress") {
                        let mut g = f.clone(); g.push(("charCode", n(k.chars().next().map(|c| c as u32 as f64).unwrap_or(13.0))));
                        no_press = run_phases(&PATH.with(|p| p.borrow().clone()), "onKeyPress", obj(g))?;
                    }
                    if no || no_press { drop[i] = true; drop_text = typed.is_some(); continue; }
                    // Enter in a form's text input submits the form (implicit submission)
                    if *key == egui::Key::Enter && cur.tag == "input" && !matches!(cur.props.iter().find(|(k, _)| k == "type").map(|(_, v)| v), Some(V::Str(t)) if matches!(&**t, "button" | "checkbox" | "radio" | "submit" | "reset")) {
                        if let Some(form) = PATH.with(|p| p.borrow().iter().rev().find(|p| p.tag == "form").map(|p| p.props.clone())) { FRAME.with(|f| f.borrow_mut().pending_submit = Some(form)); }
                    }
                } else if listening("onKeyUp") {
                    run_phases(&PATH.with(|p| p.borrow().clone()), "onKeyUp", obj(f))?;
                }
            }
            egui::Event::Text(_) if drop_text => { drop[i] = true; drop_text = false; }
            // copy, cut and paste while the widget has focus: preventDefault keeps the widget from doing it
            egui::Event::Copy | egui::Event::Cut | egui::Event::Paste(_) => {
                let (prop, text) = match e { egui::Event::Copy => ("onCopy", String::new()), egui::Event::Cut => ("onCut", String::new()), egui::Event::Paste(t) => ("onPaste", t.clone()), _ => unreachable!() };
                drop_text = false;
                if !listening(prop) { continue; }
                if run_phases(&PATH.with(|p| p.borrow().clone()), prop, obj(vec![("clipboardData", clipboard_data(text))]))? { drop[i] = true; }
            }
            _ => { drop_text = false; }
        }
    }
    if drop.iter().any(|d| *d) {
        let mut j = 0;
        ui.ctx().input_mut(|inp| inp.events.retain(|_| { let keep = !drop[j]; j += 1; keep }));
    }
    Ok(())
}

/// whether a scroll area's offset moved since last frame (not on its first frame)
pub fn scroll_moved(id: egui::Id, offset: egui::Vec2) -> bool { SCROLLS.with(|m| m.borrow_mut().insert(id, offset)).is_some_and(|b| b != offset) }
/// a part drawn as a scroll container moved its content: onScroll on it alone (scroll doesn't bubble in React), its
/// target reporting scrollTop, scrollLeft, scrollHeight, scrollWidth, clientHeight and clientWidth
pub fn scrolled(offset: egui::Vec2, content: egui::Vec2, inner: egui::Vec2) -> Result<(), V> {
    let path = PATH.with(|p| p.borrow().clone());
    let Some(cur) = path.last() else { return Ok(()) };
    if handler(&cur.props, "onScroll").is_none() && handler(&cur.props, "onScrollCapture").is_none() { return Ok(()); }
    let t = target_of(cur);
    for (k, v) in [("scrollTop", offset.y), ("scrollLeft", offset.x), ("scrollHeight", content.y.max(inner.y)), ("scrollWidth", content.x.max(inner.x)), ("clientHeight", inner.y), ("clientWidth", inner.x)] { let _ = put(&t, &s(k), n(v as f64)); }
    run_phases(&path, "onScroll", obj(vec![("target", t)]))?;
    Ok(())
}

/// the clipboardData of a clipboard event: getData("text/plain") (or "text", "Text") gives the pasted text; what a copy
/// handler sets is kept on the object (the shell's clipboard is egui's own)
fn clipboard_data(text: String) -> V {
    let types = if text.is_empty() { arr(vec![]) } else { arr(vec![s("text/plain")]) };
    obj(vec![
        ("getData", native(move |a| { let t = to_str(&arg(a, 0))?.to_ascii_lowercase(); Ok(s(if matches!(t.as_str(), "text/plain" | "text") { &text } else { "" })) })),
        ("setData", native(|_| Ok(V::Undef))),
        ("clearData", native(|_| Ok(V::Undef))),
        ("types", types),
    ])
}

/// submits the form around the current part (a submit button's click, Enter in a text input): onSubmit on the form,
/// which is the event's target, bubbling from it
fn submit() -> Result<(), V> {
    let path = PATH.with(|p| p.borrow().clone());
    let Some(i) = path.iter().rposition(|p| p.tag == "form") else { return Ok(()) };
    if !listening("onSubmit") { return Ok(()); }
    let _ = run_phases(&path[..=i], "onSubmit", obj(vec![("submitter", V::Null)]))?;
    Ok(())
}

/// after a part is drawn, with the response of the widget it drew (if any) and its whole rectangle: raise focus and
/// blur, the pointer's events on a part that listens (innermost first), and a click on a part with no widget
pub fn after(ui: &egui::Ui, at: egui::Id, props: &[(String, V)], widget: Option<&egui::Response>, rect: Option<egui::Rect>, start_seq: u64) -> Result<(), V> {
    let cur = PATH.with(|p| p.borrow().last().cloned());
    let Some(cur) = cur else { return Ok(()) };
    if let Some(r) = widget.filter(|r| FRAME.with(|f| { let mut f = f.borrow_mut(); if f.seen.contains(&r.id) { false } else { f.seen.push(r.id); true } })) {
        WIDGET.with(|m| m.borrow_mut().insert(at, r.id));
        let gained = r.gained_focus() && FOCUSED.with(|f| f.borrow_mut().insert(r.id));
        let lost = r.lost_focus() && FOCUSED.with(|f| f.borrow_mut().remove(&r.id));
        if gained && listening("onFocus") { run_phases(&PATH.with(|p| p.borrow().clone()), "onFocus", obj(vec![("relatedTarget", V::Null)]))?; }
        if lost && listening("onBlur") { run_phases(&PATH.with(|p| p.borrow().clone()), "onBlur", obj(vec![("relatedTarget", V::Null)]))?; }
        if r.contains_pointer() { FRAME.with(|f| { let mut f = f.borrow_mut(); if f.hit.is_none() { f.hit = Some((cur.clone(), f.seq)); } }); }
        if is_submit_button(&cur) {
            if let Some(form) = FRAME.with(|f| f.borrow().pending_submit.clone()) {
                if PATH.with(|p| p.borrow().iter().any(|x| Rc::ptr_eq(&x.props, &form))) {
                    FRAME.with(|f| f.borrow_mut().pending_submit = None);
                    // a disabled default button blocks implicit submission
                    if !matches!(cur.props.iter().find(|(k, _)| k == "disabled").map(|(_, v)| v), Some(V::Bool(true))) {
                        if listening("onClick") { run_phases(&PATH.with(|p| p.borrow().clone()), "onClick", mouse_ev(ui, 0.0))?; }
                        submit()?;
                    }
                }
            }
        }
        if r.clicked() {
            take("onClick");
            // a button in a form submits it unless its type is "button" or "reset"
            if is_submit_button(&cur) { submit()?; }
        }
    }
    let rect = rect.or(widget.map(|r| r.rect));
    let Some(rect) = rect else { return Ok(()) };
    let inside = ui.rect_contains_pointer(rect);
    if inside { FRAME.with(|f| { let mut f = f.borrow_mut(); if f.hit.is_none() { f.hit = Some((cur.clone(), f.seq)); } }); }
    let was = INSIDE.with(|m| m.borrow().get(&at).copied().unwrap_or(false));
    if inside != was { INSIDE.with(|m| m.borrow_mut().insert(at, inside)); }
    let path = PATH.with(|p| p.borrow().clone());
    // enter and leave don't bubble: each part hears its own
    for (prop, now) in [("onMouseEnter", inside && !was), ("onPointerEnter", inside && !was), ("onMouseLeave", !inside && was), ("onPointerLeave", !inside && was), ("onMouseOver", inside && !was), ("onMouseOut", !inside && was), ("onPointerOver", inside && !was), ("onPointerOut", !inside && was)] {
        if now && own(props, prop) { run_phases(&path, prop, mouse_ev(ui, 0.0))?; }
    }
    if !inside { return Ok(()); }
    // the innermost part under the pointer is the target; a part holding a listener raises the event once for the frame
    let (pressed, released, moved, secondary, double, primary) = ui.input(|i| (i.pointer.any_pressed(), i.pointer.any_released(), i.pointer.delta() != egui::Vec2::ZERO, i.pointer.secondary_clicked(), i.pointer.button_double_clicked(egui::PointerButton::Primary), i.pointer.primary_clicked()));
    let button = if ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Secondary) || i.pointer.button_released(egui::PointerButton::Secondary)) { 2.0 } else { 0.0 };
    let target_path = || -> Vec<Part> {
        let mut p = path.clone();
        if let Some((hit, seq)) = FRAME.with(|f| f.borrow().hit.clone()) { if seq >= start_seq && !Rc::ptr_eq(&hit.props, &cur.props) { p.push(hit); } }
        p
    };
    // the wheel: deltaY positive scrolls down, as the DOM reports it (egui's delta is the other way), in pixels or lines
    if own(props, "onWheel") && !taken("onWheel") {
        let wheel: Vec<_> = ui.input(|i| i.events.iter().filter_map(|e| if let egui::Event::MouseWheel { unit, delta, .. } = e { Some((*unit, *delta)) } else { None }).collect());
        for (unit, d) in wheel {
            take("onWheel");
            let mode = match unit { egui::MouseWheelUnit::Point => 0.0, egui::MouseWheelUnit::Line => 1.0, egui::MouseWheelUnit::Page => 2.0 };
            let ev = mouse_ev(ui, 0.0);
            for (k, v) in [("deltaX", n(-d.x as f64)), ("deltaY", n(-d.y as f64)), ("deltaZ", n(0.0)), ("deltaMode", n(mode))] { let _ = put(&ev, &s(k), v); }
            run_phases(&target_path(), "onWheel", ev)?;
        }
    }
    for (prop, also, now, b) in [("onMouseMove", "onPointerMove", moved, 0.0), ("onMouseDown", "onPointerDown", pressed, button), ("onMouseUp", "onPointerUp", released, button), ("onContextMenu", "", secondary, 2.0), ("onDoubleClick", "", double, 0.0), ("onClick", "", primary, 0.0)] {
        if !now { continue; }
        for p in [prop, also] {
            if p.is_empty() || !own(props, p) || taken(p) { continue; }
            take(p);
            run_phases(&target_path(), p, mouse_ev(ui, b))?;
        }
    }
    Ok(())
}
/// text drawn inside the current part: when the pointer is over it, the part is the innermost one under the pointer
pub fn pointer_over(r: &egui::Response) {
    if !r.contains_pointer() { return; }
    let Some(cur) = PATH.with(|p| p.borrow().last().cloned()) else { return };
    FRAME.with(|f| { let mut f = f.borrow_mut(); if f.hit.is_none() { f.hit = Some((cur, f.seq)); } });
}
fn take(p: &str) { if let Some(r) = row(p) { FRAME.with(|f| f.borrow_mut().taken.push(r.0)); } }
fn taken(p: &str) -> bool { FRAME.with(|f| f.borrow().taken.iter().any(|t| *t == p)) }
/// the draw sequence number (a part's subtree is everything drawn after its number)
pub fn next_seq() -> u64 { FRAME.with(|f| { let mut f = f.borrow_mut(); f.seq += 1; f.seq }) }
/// a part listens for a pointer event of its own (it needs its rectangle measured)
pub fn wants_rect(props: &[(String, V)]) -> bool {
    ["onMouseEnter", "onMouseLeave", "onMouseOver", "onMouseOut", "onMouseMove", "onMouseDown", "onMouseUp", "onPointerEnter", "onPointerLeave", "onPointerOver", "onPointerOut", "onPointerMove", "onPointerDown", "onPointerUp", "onContextMenu", "onDoubleClick", "onWheel"].iter().any(|p| own(props, p))
}
/// a click a widget took (its own onClick raised through dispatch): the parts around it hear it by bubbling, not again
pub fn clicked() { take("onClick"); }
