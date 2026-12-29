// Input as a browser turns it into DOM events, for any shell (egui, a test's gestures): a pointer moving, pressing and
// releasing becomes pointer and mouse events at the element under it (or the one holding pointer capture), hover
// states, focus moving to what was pressed, clicks, double clicks and context menus; pressing a draggable element and
// moving past a few pixels starts HTML drag and drop (dragstart with a data transfer, drag/dragenter/dragover/
// dragleave as it moves, drop where the last dragover allowed it, dragend); the wheel scrolls the nearest scrollable
// box unless a listener prevents it; keys go to the focused element, and Tab moves focus.
// The concepts pointer.*, drag.*, focus.* and key.* (dom@living) are answered here once, so every shell gets the
// browser's order of events. A shell passes coordinates in CSS px of the page.
use crate::adapters::page::Kind;
use crate::adapters::page_dom::{self as dom, with_page};
use crate::rt::*;
use std::cell::RefCell;

/// how far (CSS px) a pressed draggable element must move before a drag starts (Chromium's threshold)
pub const DRAG_THRESHOLD: f64 = 4.0;
/// how close in time (ms) and place (px) two clicks are a double click
pub const DOUBLE_CLICK: (f64, f64) = (500.0, 4.0);

#[derive(Default, Clone)]
struct Pointer {
    x: f64, y: f64, buttons: u32,
    hover: Option<usize>,
    down_at: Option<(f64, f64, usize, u32)>, // where, on what, which button
    down_prevented: bool,
    drag: Option<Drag>,
    last_click: Option<(f64, f64, f64, usize)>, // time, x, y, target
    clicks: u32,
    modifiers: [bool; 4], // ctrl, shift, alt, meta
    origin: (f64, f64), // the page's viewport on the screen, for screenX/screenY
}
#[derive(Clone)]
struct Drag { source: usize, data: V, over: Option<(usize, usize)>, allowed: bool, started: bool }

thread_local! {
    static POINTERS: RefCell<Vec<(usize, Pointer)>> = const { RefCell::new(Vec::new()) };
    /// where each shown page's viewport is on the screen (x, y, w, h in screen px), the topmost last
    static SCREENS: RefCell<Vec<(usize, [f64; 4])>> = const { RefCell::new(Vec::new()) };
}
/// the shell says where page `p`'s viewport is on the screen this frame (pages set later are on top). A drag that
/// leaves its page's window goes on over whichever page is under it, in another OS window or an in-page one.
pub fn set_screen_rect(p: usize, r: [f64; 4]) { SCREENS.with(|sc| { let mut sc = sc.borrow_mut(); sc.retain(|x| x.0 != p); sc.push((p, r)); }) }
/// a page no longer shown (its window closed)
pub fn forget_screen(p: usize) { SCREENS.with(|sc| sc.borrow_mut().retain(|x| x.0 != p)); }
fn screen_origin(p: usize) -> (f64, f64) { SCREENS.with(|sc| sc.borrow().iter().find(|x| x.0 == p).map(|x| (x.1[0], x.1[1])).unwrap_or((0.0, 0.0))) }
/// the page under a point of page `p` (in its coordinates) and the point in that page's coordinates: `p` itself unless
/// the point is outside it and over another shown page
fn page_at(p: usize, x: f64, y: f64) -> (usize, f64, f64) {
    let (ox, oy) = screen_origin(p);
    let (sx, sy) = (ox + x, oy + y);
    SCREENS.with(|sc| {
        let sc = sc.borrow();
        let inside = |r: &[f64; 4]| sx >= r[0] && sy >= r[1] && sx < r[0] + r[2] && sy < r[1] + r[3];
        match sc.iter().rev().find(|(_, r)| inside(r)) { Some((q, r)) => (*q, sx - r[0], sy - r[1]), None => (p, x, y) }
    })
}
/// whether page `p` holds the pointer (a button is down or a drag started there): it gets input outside its box
pub fn holds_pointer(p: usize) -> bool { let s = ptr(p); s.buttons != 0 || s.drag.is_some() || s.down_at.is_some() }
/// the pointer left page `p` (went over another window or off the screen): out and leave for what it was over
pub fn pointer_leave(p: usize) -> Result<(), V> {
    let mut s = ptr(p);
    let Some(old) = s.hover.take() else { return Ok(()) };
    let (x, y) = (s.x, s.y);
    save(p, s.clone());
    hover_change(p, &s, Some(old), None, x, y)
}
fn ptr(p: usize) -> Pointer { let mut s = POINTERS.with(|ps| ps.borrow().iter().find(|x| x.0 == p).map(|x| x.1.clone()).unwrap_or_default()); s.origin = screen_origin(p); s }
fn save(p: usize, s: Pointer) { POINTERS.with(|ps| { let mut ps = ps.borrow_mut(); ps.retain(|x| x.0 != p); ps.push((p, s)); }) }

/// the element under a point (the root element when none)
pub fn hit(p: usize, x: f64, y: f64) -> usize {
    let f = dom::fonts();
    with_page(p, |pg| pg.element_from_point(x, y, &*f).or_else(|| pg.document_element()).unwrap_or(0))
}
fn mouse_fields(s: &Pointer, x: f64, y: f64, button: i32, extra: Vec<(&'static str, V)>) -> Vec<(&'static str, V)> {
    let (sx, sy) = (s.origin.0 + x, s.origin.1 + y);
    let mut f = vec![("clientX", n(x)), ("clientY", n(y)), ("pageX", n(x)), ("pageY", n(y)), ("screenX", n(sx)), ("screenY", n(sy)), ("button", n(button as f64)), ("buttons", n(s.buttons as f64)),
        ("ctrlKey", V::Bool(s.modifiers[0])), ("shiftKey", V::Bool(s.modifiers[1])), ("altKey", V::Bool(s.modifiers[2])), ("metaKey", V::Bool(s.modifiers[3])), ("bubbles", V::Bool(true)), ("cancelable", V::Bool(true)), ("composed", V::Bool(true)), ("detail", n(0.0))];
    f.extend(extra);
    f
}
fn pointer_fields(s: &Pointer, x: f64, y: f64, button: i32) -> Vec<(&'static str, V)> {
    mouse_fields(s, x, y, button, vec![("pointerId", n(1.0)), ("pointerType", s_("mouse")), ("isPrimary", V::Bool(true)), ("width", n(1.0)), ("height", n(1.0)), ("pressure", n(if s.buttons != 0 { 0.5 } else { 0.0 }))])
}
fn s_(t: &str) -> V { s(t) }

/// set the held modifier keys (ctrl, shift, alt, meta) the next pointer events carry
pub fn set_modifiers(p: usize, m: [bool; 4]) { let mut s = ptr(p); s.modifiers = m; save(p, s); }

/// the pointer moved to (x, y)
pub fn pointer_move(p: usize, x: f64, y: f64) -> Result<(), V> {
    let mut s = ptr(p);
    s.x = x; s.y = y;
    // a press on a draggable element that moved far enough starts a drag
    if let (Some((dx, dy, on, _)), None) = (s.down_at, &s.drag) {
        if !s.down_prevented && ((x - dx).powi(2) + (y - dy).powi(2)).sqrt() >= DRAG_THRESHOLD {
            if let Some(src) = draggable_at(p, on) { save(p, s.clone()); return start_drag(p, src, x, y); }
        }
    }
    if s.drag.is_some() { save(p, s); return drag_move(p, x, y); }
    let target = dom::captured(p, 1).unwrap_or_else(|| hit(p, x, y));
    let under = hit(p, x, y);
    if s.hover != Some(under) {
        let old = s.hover;
        hover_change(p, &s, old, Some(under), x, y)?;
        s.hover = Some(under);
    }
    save(p, s.clone());
    dom::fire(p, target, "PointerEvent", "pointermove", pointer_fields(&s, x, y, -1))?;
    dom::fire(p, target, "MouseEvent", "mousemove", mouse_fields(&s, x, y, 0, vec![]))?;
    Ok(())
}
fn ancestors(p: usize, n0: Option<usize>) -> Vec<usize> { let mut out = vec![]; let mut x = n0; while let Some(k) = x { if with_page(p, |pg| pg.nodes[k].kind) != Kind::Element { break; } out.push(k); x = with_page(p, |pg| pg.nodes[k].parent); } out }
fn hover_change(p: usize, s: &Pointer, old: Option<usize>, new: Option<usize>, x: f64, y: f64) -> Result<(), V> {
    let (a, b) = (ancestors(p, old), ancestors(p, new));
    let rel = |n0: Option<usize>| n0.map(|k| dom::node_value(p, k)).unwrap_or(V::Null);
    if let Some(o) = old {
        let mut f = pointer_fields(s, x, y, -1); f.push(("relatedTarget", rel(new)));
        dom::fire(p, o, "PointerEvent", "pointerout", f.clone())?;
        for k in a.iter().filter(|k| !b.contains(k)) { let mut g = f.clone(); g.retain(|(k2, _)| *k2 != "bubbles"); g.push(("bubbles", V::Bool(false))); dom::fire(p, *k, "PointerEvent", "pointerleave", g)?; }
        let mut m = mouse_fields(s, x, y, 0, vec![("relatedTarget", rel(new))]); dom::fire(p, o, "MouseEvent", "mouseout", m.clone())?;
        for k in a.iter().filter(|k| !b.contains(k)) { m.retain(|(k2, _)| *k2 != "bubbles"); m.push(("bubbles", V::Bool(false))); dom::fire(p, *k, "MouseEvent", "mouseleave", m.clone())?; }
    }
    with_page(p, |pg| { for k in &a { pg.set_state(*k, "hover", false); } if let Some(nw) = new { pg.set_state(nw, "hover", true); } });
    if let Some(nw) = new {
        let mut f = pointer_fields(s, x, y, -1); f.push(("relatedTarget", rel(old)));
        dom::fire(p, nw, "PointerEvent", "pointerover", f.clone())?;
        for k in b.iter().rev().filter(|k| !a.contains(k)) { let mut g = f.clone(); g.retain(|(k2, _)| *k2 != "bubbles"); g.push(("bubbles", V::Bool(false))); dom::fire(p, *k, "PointerEvent", "pointerenter", g)?; }
        let mut m = mouse_fields(s, x, y, 0, vec![("relatedTarget", rel(old))]); dom::fire(p, nw, "MouseEvent", "mouseover", m.clone())?;
        for k in b.iter().rev().filter(|k| !a.contains(k)) { m.retain(|(k2, _)| *k2 != "bubbles"); m.push(("bubbles", V::Bool(false))); dom::fire(p, *k, "MouseEvent", "mouseenter", m.clone())?; }
    }
    Ok(())
}

/// a button pressed at (x, y): 0 main, 1 middle, 2 secondary
pub fn pointer_down(p: usize, x: f64, y: f64, button: u32) -> Result<(), V> {
    pointer_move(p, x, y)?;
    let mut s = ptr(p);
    s.buttons |= 1 << match button { 1 => 2, 2 => 1, b => b };
    let target = hit(p, x, y);
    s.down_at = Some((x, y, target, button));
    save(p, s.clone());
    let go = dom::fire(p, target, "PointerEvent", "pointerdown", pointer_fields(&s, x, y, button as i32))?;
    // a prevented pointerdown suppresses the compatibility mouse events (and with them focus and drag)
    let mouse_go = if go { dom::fire(p, target, "MouseEvent", "mousedown", mouse_fields(&s, x, y, button as i32, vec![("detail", n(1.0))]))? } else { false };
    let mut s = ptr(p);
    s.down_prevented = !mouse_go;
    save(p, s);
    with_page(p, |pg| for k in ancestors_in(pg, target) { pg.set_state(k, "active", true); });
    if mouse_go && button == 0 { dom::focus(p, focusable_at(p, target))?; dom::set_focus_visible(p, false); }
    Ok(())
}
fn ancestors_in(pg: &crate::adapters::page::Page, n0: usize) -> Vec<usize> { let mut out = vec![]; let mut x = Some(n0); while let Some(k) = x { if pg.nodes[k].kind != Kind::Element { break; } out.push(k); x = pg.nodes[k].parent; } out }

/// the button released at (x, y)
pub fn pointer_up(p: usize, x: f64, y: f64, button: u32) -> Result<(), V> {
    let mut s = ptr(p);
    s.x = x; s.y = y;
    if s.drag.is_some() { save(p, s); return end_drag(p, x, y); }
    s.buttons &= !(1 << match button { 1 => 2, 2 => 1, b => b });
    let target = dom::captured(p, 1).unwrap_or_else(|| hit(p, x, y));
    let down = s.down_at.take();
    save(p, s.clone());
    dom::fire(p, target, "PointerEvent", "pointerup", pointer_fields(&s, x, y, button as i32))?;
    with_page(p, |pg| { let act: Vec<usize> = pg.states.iter().filter(|(_, st)| st == "active").map(|(k, _)| *k).collect(); for k in act { pg.set_state(k, "active", false); } });
    if s.down_prevented { return Ok(()); }
    dom::fire(p, target, "MouseEvent", "mouseup", mouse_fields(&s, x, y, button as i32, vec![("detail", n(1.0))]))?;
    // a click goes to the nearest element holding both the press and the release
    if let Some((_, _, on, b)) = down {
        if b == button {
            let common = with_page(p, |pg| { let a = ancestors_in(pg, on); ancestors_in(pg, target).into_iter().find(|k| a.contains(k)) });
            if let Some(c) = common {
                let now = crate::bridge::clock_ms();
                let mut s = ptr(p);
                let double = s.last_click.map_or(false, |(t, lx, ly, _)| now - t <= DOUBLE_CLICK.0 && (lx - x).abs() <= DOUBLE_CLICK.1 && (ly - y).abs() <= DOUBLE_CLICK.1);
                s.clicks = if double { s.clicks + 1 } else { 1 };
                s.last_click = Some((now, x, y, c));
                save(p, s.clone());
                if button == 0 {
                    dom::fire(p, c, "PointerEvent", "click", pointer_fields(&s, x, y, 0).into_iter().map(|(k, v)| if k == "detail" { (k, n(s.clicks as f64)) } else { (k, v) }).collect())?;
                    if s.clicks == 2 { dom::fire(p, c, "MouseEvent", "dblclick", mouse_fields(&s, x, y, 0, vec![("detail", n(2.0))]))?; }
                } else if button == 1 {
                    dom::fire(p, c, "PointerEvent", "auxclick", pointer_fields(&s, x, y, 1))?;
                }
            }
        }
    }
    if button == 2 { let s = ptr(p); dom::fire(p, target, "PointerEvent", "contextmenu", pointer_fields(&s, x, y, 2))?; }
    Ok(())
}

/// the pointer was lost (the window lost it): pointercancel at the captured element or the one under it
pub fn pointer_cancel(p: usize) -> Result<(), V> {
    let mut s = ptr(p);
    let target = dom::captured(p, 1).unwrap_or_else(|| hit(p, s.x, s.y));
    s.buttons = 0; s.down_at = None;
    save(p, s.clone());
    dom::fire(p, target, "PointerEvent", "pointercancel", pointer_fields(&s, s.x, s.y, -1))?;
    Ok(())
}

fn draggable_at(p: usize, n0: usize) -> Option<usize> {
    with_page(p, |pg| ancestors_in(pg, n0).into_iter().find(|k| match crate::adapters::page_css::Tree::attr(pg, *k, "draggable") { Some("true") => true, Some("false") => false, _ => pg.nodes[*k].tag == "img" || (pg.nodes[*k].tag == "a" && crate::adapters::page_css::Tree::attr(pg, *k, "href").is_some()) }))
}
fn focusable_at(p: usize, n0: usize) -> Option<usize> {
    with_page(p, |pg| ancestors_in(pg, n0).into_iter().find(|k| crate::adapters::page_css::Tree::attr(pg, *k, "tabindex").is_some() || (matches!(pg.nodes[*k].tag.as_str(), "input" | "button" | "select" | "textarea") && crate::adapters::page_css::Tree::attr(pg, *k, "disabled").is_none()) || (pg.nodes[*k].tag == "a" && crate::adapters::page_css::Tree::attr(pg, *k, "href").is_some())))
}

fn drag_fields(s: &Pointer, x: f64, y: f64, data: &V) -> Vec<(&'static str, V)> { mouse_fields(s, x, y, 0, vec![("dataTransfer", data.clone())]) }
fn start_drag(p: usize, src: usize, x: f64, y: f64) -> Result<(), V> {
    let mut s = ptr(p);
    let data = dom::data_transfer();
    let (dx, dy) = s.down_at.map(|d| (d.0, d.1)).unwrap_or((x, y));
    // the drag starts where the press was; the pointer stream ends with pointercancel, as a browser hands it to drag
    // and drop
    let go = dom::fire(p, src, "DragEvent", "dragstart", drag_fields(&s, dx, dy, &data))?;
    if !go { s.down_at = None; save(p, s); return Ok(()); }
    dom::fire(p, src, "PointerEvent", "pointercancel", pointer_fields(&s, x, y, -1))?;
    with_page(p, |pg| { let act: Vec<usize> = pg.states.iter().filter(|(_, st)| st == "active" || st == "hover").map(|(k, _)| *k).collect(); for k in act { pg.set_state(k, "active", false); } });
    s.drag = Some(Drag { source: src, data, over: None, allowed: false, started: true });
    save(p, s);
    drag_move(p, x, y)
}
fn drag_move(p: usize, x: f64, y: f64) -> Result<(), V> {
    let mut s = ptr(p);
    let Some(mut d) = s.drag.clone() else { return Ok(()) };
    dom::fire(p, d.source, "DragEvent", "drag", drag_fields(&s, x, y, &d.data))?;
    // the page under the pointer: this one, or another window's when the drag left this one
    let (q, qx, qy) = page_at(p, x, y);
    let qs = if q == p { s.clone() } else { Pointer { origin: screen_origin(q), ..s.clone() } };
    let under = hit(q, qx, qy);
    if d.over != Some((q, under)) {
        let prev = d.over;
        // dragenter on the new one (a listener that cancels it accepts the drag there), dragleave on the old
        dom::fire(q, under, "DragEvent", "dragenter", drag_fields(&qs, qx, qy, &d.data))?;
        if let Some((op, o)) = prev { let mut f = drag_fields(&qs, qx, qy, &d.data); if op == q { f.push(("relatedTarget", dom::node_value(q, under))); } dom::fire(op, o, "DragEvent", "dragleave", f)?; }
        d.over = Some((q, under));
    }
    // dragover: a listener that prevents its default allows the drop here
    d.allowed = !dom::fire(q, under, "DragEvent", "dragover", drag_fields(&qs, qx, qy, &d.data))?;
    s.drag = Some(d);
    save(p, s);
    Ok(())
}
fn end_drag(p: usize, x: f64, y: f64) -> Result<(), V> {
    let mut s = ptr(p);
    let Some(d) = s.drag.take() else { return Ok(()) };
    s.buttons = 0; s.down_at = None;
    save(p, s.clone());
    if let Some((q, o)) = d.over {
        let (_, qx, qy) = page_at(p, x, y);
        let qs = Pointer { origin: screen_origin(q), ..s.clone() };
        let (qx, qy) = if q == p { (x, y) } else { (qx, qy) };
        if d.allowed { dom::fire(q, o, "DragEvent", "drop", drag_fields(&qs, qx, qy, &d.data))?; } else { dom::fire(q, o, "DragEvent", "dragleave", drag_fields(&qs, qx, qy, &d.data))?; }
    }
    let _ = d.started;
    dom::fire(p, d.source, "DragEvent", "dragend", drag_fields(&s, x, y, &d.data))?;
    Ok(())
}
/// whether a drag (HTML drag and drop) is under way, and the node it is over
pub fn dragging(p: usize) -> Option<(usize, Option<(usize, usize)>)> { ptr(p).drag.map(|d| (d.source, d.over)) }

/// the wheel turned over (x, y) by (dx, dy) CSS px: a wheel event, then (unless prevented) the nearest box that can
/// scroll that way scrolls
pub fn wheel(p: usize, x: f64, y: f64, dx: f64, dy: f64) -> Result<(), V> {
    let s = ptr(p);
    let target = hit(p, x, y);
    let go = dom::fire(p, target, "WheelEvent", "wheel", mouse_fields(&s, x, y, 0, vec![("deltaX", n(dx)), ("deltaY", n(dy)), ("deltaMode", n(0.0))]))?;
    if !go { return Ok(()); }
    dom::layout(p);
    let mut at = Some(target);
    while let Some(k) = at {
        let can = with_page(p, |pg| { let (Some(c), Some(b)) = (pg.computed_now(k), pg.boxes_now(k)) else { return false }; let scrolls = |o: &str| o == "auto" || o == "scroll";
            let (cw, ch) = (b.border[2] - b.borders[1] - b.borders[3], b.border[3] - b.borders[0] - b.borders[2]); let (sx, sy) = pg.nodes[k].scroll;
            (dy != 0.0 && scrolls(&c.overflow_y) && ((dy > 0.0 && sy + ch < b.scroll_size[1] - 0.5) || (dy < 0.0 && sy > 0.0))) || (dx != 0.0 && scrolls(&c.overflow_x) && ((dx > 0.0 && sx + cw < b.scroll_size[0] - 0.5) || (dx < 0.0 && sx > 0.0))) });
        if can {
            let el = dom::node_value(p, k);
            let (sx, sy) = with_page(p, |pg| pg.nodes[k].scroll);
            put(&el, &s_("scrollLeft"), n(sx + dx))?; put(&el, &s_("scrollTop"), n(sy + dy))?;
            dom::fire_simple(p, k, "scroll", false)?;
            return Ok(());
        }
        at = with_page(p, |pg| pg.nodes[k].parent.filter(|x| pg.nodes[*x].kind == Kind::Element));
    }
    Ok(())
}

/// a key pressed and released (KeyboardEvent.key names: "a", "Enter", "Tab", "Escape", "ArrowLeft" ...): keydown and
/// keyup at the focused element (the body when none); Tab moves focus through the focusable elements unless keydown
/// was prevented
pub fn key(p: usize, k: &str, modifiers: [bool; 4]) -> Result<(), V> {
    let target = with_page(p, |pg| pg.holder("focus").or_else(|| pg.body()).unwrap_or(0));
    let fields = |t: &str| vec![("key", s(t)), ("code", s(&code_of(t))), ("ctrlKey", V::Bool(modifiers[0])), ("shiftKey", V::Bool(modifiers[1])), ("altKey", V::Bool(modifiers[2])), ("metaKey", V::Bool(modifiers[3])), ("bubbles", V::Bool(true)), ("cancelable", V::Bool(true)), ("composed", V::Bool(true))];
    let go = dom::fire(p, target, "KeyboardEvent", "keydown", fields(k))?;
    if go && k == "Tab" { tab_focus(p, modifiers[1])?; dom::set_focus_visible(p, true); }
    let target = with_page(p, |pg| pg.holder("focus").or_else(|| pg.body()).unwrap_or(0));
    dom::fire(p, target, "KeyboardEvent", "keyup", fields(k))?;
    Ok(())
}
fn code_of(k: &str) -> String { match k { " " => "Space".into(), x if x.len() == 1 && x.chars().all(|c| c.is_ascii_alphabetic()) => format!("Key{}", x.to_ascii_uppercase()), x if x.len() == 1 && x.chars().all(|c| c.is_ascii_digit()) => format!("Digit{x}"), x => x.to_string() } }
/// Tab order: elements with a positive tabindex in its order, then the rest focusable in tree order (tabindex -1 skipped)
fn tab_focus(p: usize, back: bool) -> Result<(), V> {
    let order = with_page(p, |pg| {
        let mut list: Vec<(i64, usize)> = vec![];
        let mut stack = pg.document_element().into_iter().collect::<Vec<_>>();
        while let Some(k) = stack.pop() {
            if pg.nodes[k].kind == Kind::Element && pg.computed_now(k).map_or(true, |c| c.display != "none" && c.visibility != "hidden") {
                let ti = crate::adapters::page_css::Tree::attr(pg, k, "tabindex").and_then(|t| t.trim().parse::<i64>().ok());
                let natural = matches!(pg.nodes[k].tag.as_str(), "input" | "button" | "select" | "textarea") || (pg.nodes[k].tag == "a" && crate::adapters::page_css::Tree::attr(pg, k, "href").is_some());
                match ti { Some(t) if t >= 0 => list.push((t, k)), None if natural => list.push((0, k)), _ => {} }
                stack.extend(pg.nodes[k].children.iter().rev().copied());
            }
        }
        let (mut pos, zero): (Vec<(i64, usize)>, Vec<(i64, usize)>) = list.into_iter().partition(|(t, _)| *t > 0);
        pos.sort_by_key(|(t, _)| *t);
        pos.into_iter().chain(zero).map(|(_, k)| k).collect::<Vec<_>>()
    });
    if order.is_empty() { return Ok(()); }
    let cur = with_page(p, |pg| pg.holder("focus"));
    let i = cur.and_then(|c| order.iter().position(|k| *k == c));
    let next = match (i, back) { (None, false) => 0, (None, true) => order.len() - 1, (Some(i), false) => (i + 1) % order.len(), (Some(i), true) => (i + order.len() - 1) % order.len() };
    dom::focus(p, Some(order[next]))
}

/// a test's or recorder's gestures: [["move", x, y], ["down", x, y, button?], ["up", x, y, button?], ["wheel", x, y,
/// dx, dy], ["key", name, "ctrl+shift"?], ["cancel"], ["frame"] (a frame alone), ["resize", w, h], ["zoom", f]] on page 0, each followed by a layout and observer delivery as
/// a frame would
pub fn run_steps(steps: &[V]) -> R {
    for st in steps {
        let a = spread(st);
        let num = |i: usize| a.get(i).map(|v| to_num(v).unwrap_or(0.0)).unwrap_or(0.0);
        let kind = a.first().map(|v| to_str(v).unwrap_or_default()).unwrap_or_default();
        match kind.as_str() {
            "move" => pointer_move(0, num(1), num(2))?,
            "down" => pointer_down(0, num(1), num(2), num(3) as u32)?,
            "up" => pointer_up(0, num(1), num(2), num(3) as u32)?,
            "wheel" => wheel(0, num(1), num(2), num(3), num(4))?,
            "cancel" => pointer_cancel(0)?,
            // nothing but the frame that follows every step (queued events, layout, observers)
            "frame" => {}
            // the window resized to w x h device px at its zoom; ["zoom", f]: zoomed to f, the window's device px kept
            "resize" => { let d = dom::dpr_of(0); dom::set_viewport(0, num(1) / d, num(2) / d, d); }
            "zoom" => { let d = dom::dpr_of(0); let (w, h) = with_page(0, |pg| (pg.media.width * d, pg.media.height * d)); dom::set_viewport(0, w / num(1), h / num(1), num(1)); }
            "key" => { let m = a.get(2).map(|v| to_str(v).unwrap_or_default()).unwrap_or_default(); key(0, &to_str(&a[1])?, [m.contains("ctrl"), m.contains("shift"), m.contains("alt"), m.contains("meta")])?; }
            _ => return Err(type_error(&format!("unknown page step {kind}"))),
        }
        frame(0)?;
    }
    Ok(V::Undef)
}
/// what a shell does between input and paint: queued events, layout, ResizeObserver deliveries (again while they
/// change sizes, a few rounds as a browser allows)
pub fn frame(p: usize) -> Result<(), V> {
    dom::run_later()?;
    dom::run_animation_frames();
    for _ in 0..4 { dom::layout(p); if !dom::deliver_observations()? { break; } }
    dom::end_transitions(p)?;
    Ok(())
}
