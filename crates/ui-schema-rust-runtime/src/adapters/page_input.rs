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

thread_local! {
    /// what the last ["copy"] or ["cut"] step put on the clipboard (a test reads it with page:clipboard)
    pub static CLIP: RefCell<String> = const { RefCell::new(String::new()) };
}
/// how far (CSS px) a pressed draggable element must move before a drag starts (Chromium's threshold)
pub const DRAG_THRESHOLD: f64 = 4.0;
/// how close in time (ms) and place (px) two clicks are a double click
pub const DOUBLE_CLICK: (f64, f64) = (500.0, 4.0);
/// how long (ms) a finger holds still on a draggable element before moving it starts a drag (a long press, as touch
/// browsers start drag and drop); a finger that moves sooner sends pointer events only
pub const TOUCH_DRAG_HOLD: f64 = 500.0;

#[derive(Default, Clone)]
struct Pointer {
    x: f64, y: f64, buttons: u32,
    /// a finger, not a mouse (the shell saw touch input): pointerType "touch", a finger's contact size, wider small targets
    touch: bool,
    hover: Option<usize>,
    down_at: Option<(f64, f64, usize, u32)>, // where, on what, which button
    down_prevented: bool,
    /// when the button went down (ms), and whether this press can no longer start a drag (a finger that moved before
    /// holding still long enough pans or drags by pointer events, as in a browser)
    down_time: f64,
    no_drag: bool,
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
/// whether the pointer still points at node n of page p (hovered, pressed, clicked last, dragged or dragged over): the
/// node is not freed while it does
pub fn points_at(p: usize, n: usize) -> bool {
    POINTERS.with(|ps| ps.borrow().iter().any(|(q, s)| (*q == p && (s.hover == Some(n) || s.down_at.is_some_and(|d| d.2 == n) || s.last_click.is_some_and(|c| c.3 == n) || s.drag.as_ref().is_some_and(|d| d.source == n))) || s.drag.as_ref().is_some_and(|d| d.over == Some((p, n)))))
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
    target_at(p, x, y).or_else(|| with_page(p, |pg| pg.document_element())).unwrap_or(0)
}
/// a finger's contact size in CSS px, and the least size a target takes on a coarse pointer (WCAG 2.5.8's 24 px)
pub const TOUCH_SIZE: f64 = 24.0;
/// the element a press at (x, y) is for: the topmost element there; with a finger, a small target that something
/// listens on (a splitter's sash, a close button) answers within TOUCH_SIZE of its box, as touch target adjustment
/// does, unless the element under the finger is itself such a target
pub fn target_at(p: usize, x: f64, y: f64) -> Option<usize> {
    let f = dom::fonts();
    let plain = with_page(p, |pg| pg.element_from_point(x, y, &*f));
    if !ptr(p).touch { return plain; }
    let acting = dom::listening(p, &["pointerdown", "mousedown", "touchstart", "click"]);
    let hit_box = |pg: &crate::adapters::page::Page, n0: usize| pg.boxes_now(n0).map(|b| b.border);
    with_page(p, |pg| {
        // the element under the finger is a target itself (or inside one smaller than a finger): keep it
        if let Some(e) = plain { let mut x0 = Some(e); while let Some(k) = x0 { if acting.contains(&k) { if hit_box(pg, k).is_some_and(|r| r[2] < TOUCH_SIZE || r[3] < TOUCH_SIZE) || k == e { return plain; } break; } x0 = pg.nodes[k].parent; } }
        let mut best: Option<(f64, usize)> = None;
        for &k in &acting {
            if !pg.is_connected(k) { continue; }
            let Some(r) = hit_box(pg, k) else { continue };
            if r[2] >= TOUCH_SIZE && r[3] >= TOUCH_SIZE || r[2] <= 0.0 && r[3] <= 0.0 { continue; }
            // its box grown to TOUCH_SIZE about its centre
            let (gw, gh) = (r[2].max(TOUCH_SIZE), r[3].max(TOUCH_SIZE));
            let (cx, cy) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
            if (x - cx).abs() > gw / 2.0 || (y - cy).abs() > gh / 2.0 { continue; }
            // shown there: the topmost element at its own centre is it or inside it
            if !pg.element_from_point(cx, cy, &*f).is_some_and(|t| pg.composed_contains(k, t)) { continue; }
            let d = (x - cx).abs().max(0.0).hypot((y - cy).abs());
            if best.is_none_or(|b| d < b.0) { best = Some((d, k)); }
        }
        best.map(|b| b.1).or(plain)
    })
}
/// the shell saw touch input on page p (or mouse input again): what pointer events say and how wide targets are
pub fn set_touch(p: usize, on: bool) { let mut s = ptr(p); if s.touch != on { s.touch = on; save(p, s); with_page(p, |pg| pg.set_coarse(on)); } }
fn mouse_fields(s: &Pointer, x: f64, y: f64, button: i32, extra: Vec<(&'static str, V)>) -> Vec<(&'static str, V)> {
    let (sx, sy) = (s.origin.0 + x, s.origin.1 + y);
    let mut f = vec![("clientX", n(x)), ("clientY", n(y)), ("pageX", n(x)), ("pageY", n(y)), ("screenX", n(sx)), ("screenY", n(sy)), ("button", n(button as f64)), ("buttons", n(s.buttons as f64)),
        ("ctrlKey", V::Bool(s.modifiers[0])), ("shiftKey", V::Bool(s.modifiers[1])), ("altKey", V::Bool(s.modifiers[2])), ("metaKey", V::Bool(s.modifiers[3])), ("bubbles", V::Bool(true)), ("cancelable", V::Bool(true)), ("composed", V::Bool(true)), ("detail", n(0.0))];
    f.extend(extra);
    f
}
fn pointer_fields(s: &Pointer, x: f64, y: f64, button: i32) -> Vec<(&'static str, V)> {
    let size = if s.touch { TOUCH_SIZE } else { 1.0 };
    mouse_fields(s, x, y, button, vec![("pointerId", n(if s.touch { 2.0 } else { 1.0 })), ("pointerType", s_(if s.touch { "touch" } else { "mouse" })), ("isPrimary", V::Bool(true)), ("width", n(size)), ("height", n(size)), ("pressure", n(if s.buttons != 0 { 0.5 } else { 0.0 }))])
}
fn s_(t: &str) -> V { s(t) }

/// set the held modifier keys (ctrl, shift, alt, meta) the next pointer events carry
pub fn set_modifiers(p: usize, m: [bool; 4]) { let mut s = ptr(p); s.modifiers = m; save(p, s); }

/// the pointer's pointerId: a mouse 1, a finger 2
fn pointer_id(s: &Pointer) -> i64 { if s.touch { 2 } else { 1 } }
/// the pointer moved to (x, y)
pub fn pointer_move(p: usize, x: f64, y: f64) -> Result<(), V> {
    let mut s = ptr(p);
    s.x = x; s.y = y;
    // a press on a draggable element that moved far enough starts a drag
    if let (Some((dx, dy, on, _)), None) = (s.down_at, &s.drag) {
        if !s.down_prevented && !s.no_drag && ((x - dx).powi(2) + (y - dy).powi(2)).sqrt() >= DRAG_THRESHOLD {
            if s.touch && crate::bridge::clock_ms() - s.down_time < TOUCH_DRAG_HOLD { s.no_drag = true; }
            else if let Some(src) = draggable_at(p, on) { save(p, s.clone()); return start_drag(p, src, x, y); }
        }
    }
    if s.drag.is_some() { save(p, s); return drag_move(p, x, y); }
    // a press that began in a text control selects as it moves
    if s.buttons & 1 != 0 { crate::adapters::page_edit::drag_to(p, x, y)?; }
    let target = dom::captured(p, pointer_id(&s)).unwrap_or_else(|| hit(p, x, y));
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
    dom::set_keyboard_last(p, false);
    pointer_move(p, x, y)?;
    let mut s = ptr(p);
    s.buttons |= 1 << match button { 1 => 2, 2 => 1, b => b };
    let target = hit(p, x, y);
    s.down_at = Some((x, y, target, button));
    s.down_time = crate::bridge::clock_ms(); s.no_drag = false;
    save(p, s.clone());
    let go = dom::fire(p, target, "PointerEvent", "pointerdown", pointer_fields(&s, x, y, button as i32))?;
    // the press's click count (mousedown's detail): one more than the last click's when close in time and place
    let now = crate::bridge::clock_ms();
    let presses = if button == 0 && s.last_click.is_some_and(|(t, lx, ly, _)| now - t <= DOUBLE_CLICK.0 && (lx - x).abs() <= DOUBLE_CLICK.1 && (ly - y).abs() <= DOUBLE_CLICK.1) { s.clicks + 1 } else { 1 };
    // a prevented pointerdown suppresses the compatibility mouse events (and with them focus and drag)
    let mouse_go = if go { dom::fire(p, target, "MouseEvent", "mousedown", mouse_fields(&s, x, y, button as i32, vec![("detail", n(presses as f64))]))? } else { false };
    let mut s = ptr(p);
    s.down_prevented = !mouse_go;
    save(p, s);
    with_page(p, |pg| for k in ancestors_in(pg, target) { pg.set_state(k, "active", true); });
    if mouse_go && button == 0 {
        dom::focus(p, focusable_at(p, target))?; dom::set_focus_visible(p, false);
        // a press in a text control puts its caret there (or selects a word, or all, on a second or third press)
        if let Some(f) = crate::adapters::page_edit::focused_field(p).filter(|f| with_page(p, |pg| pg.composed_contains(*f, target))) {
            let shift = ptr(p).modifiers[1];
            crate::adapters::page_edit::press(p, f, x, y, presses, shift)?;
        }
    }
    Ok(())
}
fn ancestors_in(pg: &crate::adapters::page::Page, n0: usize) -> Vec<usize> { let mut out = vec![]; let mut x = Some(n0); while let Some(k) = x { if pg.nodes[k].kind != Kind::Element { break; } out.push(k); x = pg.nodes[k].parent; } out }

/// the button released at (x, y)
pub fn pointer_up(p: usize, x: f64, y: f64, button: u32) -> Result<(), V> {
    let mut s = ptr(p);
    s.x = x; s.y = y;
    if s.drag.is_some() { save(p, s); return end_drag(p, x, y); }
    if button == 0 { crate::adapters::page_edit::release(); }
    s.buttons &= !(1 << match button { 1 => 2, 2 => 1, b => b });
    let target = dom::captured(p, pointer_id(&s)).unwrap_or_else(|| hit(p, x, y));
    let down = s.down_at.take();
    save(p, s.clone());
    dom::fire(p, target, "PointerEvent", "pointerup", pointer_fields(&s, x, y, button as i32))?;
    with_page(p, |pg| { let act: Vec<usize> = pg.states.iter().filter(|(_, st)| st == "active").map(|(k, _)| *k).collect(); for k in act { pg.set_state(k, "active", false); } });
    // a prevented pointerdown suppresses only the compatibility mouse events: click still comes (Pointer Events, 11.1)
    if !s.down_prevented { dom::fire(p, target, "MouseEvent", "mouseup", mouse_fields(&s, x, y, button as i32, vec![("detail", n(1.0))]))?; }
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
                    let fields: Vec<(&str, V)> = pointer_fields(&s, x, y, 0).into_iter().map(|(k, v)| if k == "detail" { (k, n(s.clicks as f64)) } else { (k, v) }).collect();
                    crate::adapters::page_edit::click(p, c, Box::new(move || dom::fire(p, c, "PointerEvent", "click", fields)))?;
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

/// whether `button` (0 main, 1 middle, 2 secondary) is down on page p's pointer
pub fn is_down(p: usize, button: u32) -> bool { ptr(p).buttons & (1 << match button { 1 => 2, 2 => 1, b => b }) != 0 }
/// the pointer was lost (the window lost it): pointercancel at the captured element or the one under it while a
/// button is down or a drag runs; with nothing down it only left (a finger lifted, a mouse left the window): the
/// browser sends no pointercancel then, only the leave events
pub fn pointer_cancel(p: usize) -> Result<(), V> {
    if ptr(p).buttons == 0 && ptr(p).drag.is_none() { return pointer_leave(p); }
    let mut s = ptr(p);
    let target = dom::captured(p, pointer_id(&s)).unwrap_or_else(|| hit(p, s.x, s.y));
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
    key_down(p, k, modifiers, false)?;
    // a test's or recorder's key that types a character types it (as a keyboard's text follows its keydown)
    if k.chars().count() == 1 && !modifiers[0] && !modifiers[3] { crate::adapters::page_edit::type_text(p, k)?; }
    key_up(p, k, modifiers)
}
/// a key pressed (held keys repeat): keydown at the focused element, then its default (Tab moves focus; in a text
/// control, editing and caret keys); a prevented keydown also stops the text the key would type
pub fn key_down(p: usize, k: &str, modifiers: [bool; 4], repeat: bool) -> Result<(), V> {
    dom::set_keyboard_last(p, true);
    let target = with_page(p, |pg| pg.holder("focus").or_else(|| pg.body()).unwrap_or(0));
    let fields = |t: &str| vec![("bubbles", V::Bool(true)), ("cancelable", V::Bool(true)), ("repeat", V::Bool(repeat)), ("key", s(t)), ("code", s(&code_of(t))), ("ctrlKey", V::Bool(modifiers[0])), ("shiftKey", V::Bool(modifiers[1])), ("altKey", V::Bool(modifiers[2])), ("metaKey", V::Bool(modifiers[3])), ("bubbles", V::Bool(true)), ("cancelable", V::Bool(true)), ("composed", V::Bool(true))];
    let go = dom::fire(p, target, "KeyboardEvent", "keydown", fields(k))?;
    crate::adapters::page_edit::suppress_text(!go);
    if go && k == "Tab" { tab_focus(p, modifiers[1])?; dom::set_focus_visible(p, true); }
    else if go { crate::adapters::page_edit::key_default(p, k, modifiers)?; }
    Ok(())
}
/// a key released: keyup at the focused element
pub fn key_up(p: usize, k: &str, modifiers: [bool; 4]) -> Result<(), V> {
    let target = with_page(p, |pg| pg.holder("focus").or_else(|| pg.body()).unwrap_or(0));
    let fields = vec![("bubbles", V::Bool(true)), ("cancelable", V::Bool(true)), ("key", s(k)), ("code", s(&code_of(k))), ("ctrlKey", V::Bool(modifiers[0])), ("shiftKey", V::Bool(modifiers[1])), ("altKey", V::Bool(modifiers[2])), ("metaKey", V::Bool(modifiers[3]))];
    dom::fire(p, target, "KeyboardEvent", "keyup", fields)?;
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
/// dx, dy], ["key", name, "ctrl+shift"?], ["cancel"], ["touch", 0|1], ["frame"] (a frame alone), ["resize", w, h], ["zoom", f]] on page 0, each followed by a layout and observer delivery as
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
            // ["touch", 1]: the next gestures are a finger's (pointerType touch, wider targets); ["touch", 0]: a mouse's
            "touch" => set_touch(0, num(1) != 0.0),
            // ["type", text]: each character's keydown, text and keyup, as typing it does
            "type" => { let t = a.get(1).map(|v| to_str(v).unwrap_or_default()).unwrap_or_default(); for ch in t.chars() { key(0, &ch.to_string(), [false; 4])?; frame(0)?; } }
            // ["paste", text], ["copy"], ["cut"]: the clipboard's events (a copy's text is kept as the test clipboard)
            "paste" => { let t = a.get(1).map(|v| to_str(v).unwrap_or_default()).unwrap_or_default(); crate::adapters::page_edit::paste(0, &t)?; }
            "copy" | "cut" => { let got = crate::adapters::page_edit::copy(0, kind == "cut")?; CLIP.with(|c| if let Some(g) = got { *c.borrow_mut() = g; }); }
            // ["compose", text] and ["commit", text]: an input method's composition and what it commits
            "compose" => { let t = a.get(1).map(|v| to_str(v).unwrap_or_default()).unwrap_or_default(); crate::adapters::page_edit::compose(0, &t)?; }
            "commit" => { let t = a.get(1).map(|v| to_str(v).unwrap_or_default()).unwrap_or_default(); crate::adapters::page_edit::commit(0, &t)?; }
            // nothing but the frame that follows every step (queued events, layout, observers)
            "frame" => {}
            // the window resized to w x h device px at its zoom; ["zoom", f]: zoomed to f, the window's device px kept
            "resize" => { let d = dom::dpr_of(0); dom::set_viewport(0, num(1) / d, num(2) / d, d); }
            "zoom" => { let d = dom::dpr_of(0); let (w, h) = with_page(0, |pg| (pg.media.width * d, pg.media.height * d)); dom::set_viewport(0, w / num(1), h / num(1), num(1)); }
            "key" => { let m = a.get(2).map(|v| to_str(v).unwrap_or_default()).unwrap_or_default(); key(0, &to_str(&a[1])?, [m.contains("ctrl"), m.contains("shift"), m.contains("alt"), m.contains("meta")])?; }
            _ => return Err(type_error(&format!("unknown page step {kind}"))),
        }
        dom::frame_step();
        frame(0)?;
    }
    Ok(V::Undef)
}
/// what a shell does between input and paint: queued events, layout, ResizeObserver deliveries (again while they
/// change sizes, a few rounds as a browser allows)
thread_local! { static LAST_FRAME_END: std::cell::Cell<u64> = const { std::cell::Cell::new(u64::MAX) }; }
pub fn frame(p: usize) -> Result<(), V> {
    let noted = crate::rt::gc_noted_len();
    // the shell's frame order: timers and microtasks the code queued (with no host, Rust holds them), later events,
    // animation frames, then layout and what it tells observers
    // AO_PAGE_STATS=1 (native shells): each frame's stage times and what the page holds, on stderr
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::var_os("AO_PAGE_STATS").is_some() {
        let t = std::time::Instant::now(); let mut marks = vec![];
        crate::bridge::run_due_timers()?; marks.push(("timers", t.elapsed()));
        dom::run_later()?; marks.push(("events", t.elapsed()));
        dom::advance_clock(p); dom::run_animation_frames(); marks.push(("animation frames", t.elapsed()));
        if dom::mutations_pending() { dom::deliver_mutations()?; } for _ in 0..4 { dom::layout(p); let resized = dom::deliver_observations()?; let crossed = dom::deliver_intersections()?; if !resized && !crossed { break; } } marks.push(("layout+observers", t.elapsed()));
        let freed = dom::sweep(p); marks.push(("free", t.elapsed())); if freed > 0 { eprintln!("[page frame] freed {freed} nodes"); }
        dom::end_transitions(p)?; marks.push(("transitions", t.elapsed()));
        eprintln!("[page frame] {} | {}", marks.iter().map(|(k, d)| format!("{k} {d:?}")).collect::<Vec<_>>().join(", "), dom::stats(p));
        return Ok(());
    }
    crate::bridge::run_due_timers()?;
    dom::run_later()?;
    dom::advance_clock(p);
    dom::run_animation_frames();
    if dom::mutations_pending() { dom::deliver_mutations()?; } for _ in 0..4 { dom::layout(p); let resized = dom::deliver_observations()?; let crossed = dom::deliver_intersections()?; if !resized && !crossed { break; } }
    // right after a layout: removed trees' layout parts are gone already
    dom::sweep(p);
    dom::end_transitions(p)?;
    // a frame in which no script ran is idle: a full cycle collection that fell due runs here, not inside a click
    // (idle: no write that could close a cycle since the end of the last frame, this one included)
    let now = crate::rt::gc_noted_len();
    if now == noted && LAST_FRAME_END.with(|c| c.replace(now)) == noted { crate::rt::collect_when_idle(); } else { LAST_FRAME_END.with(|c| c.set(now)); }
    Ok(())
}

#[cfg(test)]
mod touch_tests {
    use super::*;
    /// a library that builds a dock, removes it and builds another, again and again: the removed trees nothing reaches
    /// are freed with their listeners and their slots reused; a removed element a script still holds stays whole
    #[test]
    fn removed_trees_nothing_reaches_are_freed() {
        dom::reset();
        let doc = dom::node_value(0, 0);
        let body = dom::node_value(0, with_page(0, |pg| pg.body().unwrap()));
        let make = |tag: &str| dom::method(&doc, "createElement", &[crate::rt::s(tag)]).unwrap().ok().unwrap();
        let call = |v: &V, m: &str, a: &[V]| { dom::method(v, m, a).unwrap().ok().unwrap(); };
        let mut kept: Option<V> = None;
        let mut sizes = vec![];
        for round in 0..30 {
            let root = make("div");
            for i in 0..40 {
                let el = make("div");
                call(&el, "setAttribute", &[crate::rt::s("class"), crate::rt::s(&format!("tab t{i}"))]);
                let tx = dom::method(&doc, "createTextNode", &[crate::rt::s("title")]).unwrap().ok().unwrap();
                call(&el, "appendChild", &[tx]);
                call(&el, "addEventListener", &[crate::rt::s("pointerdown"), crate::rt::native(|_| Ok(V::Undef))]);
                call(&root, "appendChild", &[el]);
            }
            call(&body, "appendChild", &[root.clone()]);
            if round == 3 { kept = Some(root.clone()); }
            drop(root);
            assert!(frame(0).is_ok());
            assert!(crate::rt::put(&body, &crate::rt::s("textContent"), crate::rt::s("")).is_ok());
            assert!(frame(0).is_ok());
            sizes.push((with_page(0, |pg| pg.nodes.len()), dom::listener_count()));
        }
        let (n10, l10) = sizes[9]; let (n29, l29) = sizes[29];
        assert!(n29 <= n10 + 200, "the arena stays bounded: {sizes:?}");
        assert!(l29 <= l10 + 80, "listeners of freed trees go: {sizes:?}");
        // the tree a script kept is whole: its 40 children, their text
        let k = kept.unwrap();
        let kids = crate::rt::property(&k, &crate::rt::s("children")).ok().unwrap();
        assert_eq!(crate::rt::to_num(&crate::rt::property(&kids, &crate::rt::s("length")).ok().unwrap()).ok(), Some(40.0));
        let first = crate::rt::property(&k, &crate::rt::s("firstChild")).ok().unwrap();
        assert_eq!(crate::rt::to_str(&crate::rt::property(&first, &crate::rt::s("textContent")).ok().unwrap()).ok().as_deref(), Some("title"));
    }
    /// a finger dragging a draggable element at once moves it by pointer events (a floating window's title bar); only
    /// a long press first starts drag and drop, as touch browsers do. A mouse starts drag and drop on moving.
    #[test]
    fn a_finger_drags_by_pointer_events_unless_it_held_still_first() {
        dom::reset();
        let bar = with_page(0, |pg| {
            let body = pg.body().unwrap(); pg.set_style_text(body, "margin:0");
            let bar = pg.create_element("div", false); pg.set_style_text(bar, "position:absolute;left:0;top:0;width:200px;height:30px");
            pg.set_attr(bar, "draggable", "true"); pg.append(body, bar); bar
        });
        let seen = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
        for kind in ["dragstart", "pointermove"] {
            let s2 = seen.clone(); let k = kind.to_string();
            let f = crate::rt::native(move |_| { s2.borrow_mut().push(k.clone()); Ok(V::Undef) });
            dom::method(&dom::node_value(0, bar), "addEventListener", &[crate::rt::s(kind), f]).unwrap().ok().unwrap();
        }
        let drag = |x0: f64| { assert!(pointer_down(0, x0, 15.0, 0).is_ok()); for k in 1..=5 { assert!(pointer_move(0, x0 + 10.0 * k as f64, 15.0).is_ok()); } assert!(pointer_up(0, x0 + 50.0, 15.0, 0).is_ok()); };
        set_touch(0, true);
        drag(20.0);
        assert!(!seen.borrow().contains(&"dragstart".to_string()), "a finger moving at once sends pointer events: {:?}", seen.borrow());
        assert!(seen.borrow().iter().filter(|k| *k == "pointermove").count() >= 5);
        seen.borrow_mut().clear();
        assert!(pointer_down(0, 20.0, 15.0, 0).is_ok());
        std::thread::sleep(std::time::Duration::from_millis(TOUCH_DRAG_HOLD as u64 + 20));
        for k in 1..=5 { assert!(pointer_move(0, 20.0 + 10.0 * k as f64, 15.0).is_ok()); }
        assert!(pointer_up(0, 70.0, 15.0, 0).is_ok());
        assert!(seen.borrow().contains(&"dragstart".to_string()), "a long press then a move starts drag and drop");
        seen.borrow_mut().clear();
        set_touch(0, false);
        drag(20.0);
        assert!(seen.borrow().contains(&"dragstart".to_string()), "a mouse starts drag and drop on moving");
    }
    /// a removed tree held only by a cycle (a listener's closure holding what holds the element) shows the runtime's
    /// cycle collector every reference the page's tables hold, once each; clearing it frees the tree and its listener
    #[test]
    fn a_removed_tree_held_in_a_cycle_is_traced_and_cleared() {
        dom::reset();
        let doc = dom::node_value(0, 0);
        let el = dom::method(&doc, "createElement", &[crate::rt::s("div")]).unwrap().ok().unwrap();
        let kid = dom::method(&doc, "createElement", &[crate::rt::s("span")]).unwrap().ok().unwrap();
        dom::method(&el, "appendChild", &[kid.clone()]).unwrap().ok().unwrap();
        // the library's object holds the element; the listener's closure holds the object
        let owner = crate::rt::obj(vec![("element", el.clone())]);
        let o2 = owner.clone();
        let f = crate::rt::native(move |_| { let _ = &o2; Ok(V::Undef) });
        dom::method(&el, "addEventListener", &[crate::rt::s("click"), f]).unwrap().ok().unwrap();
        let n_el = with_page(0, |pg| pg.nodes.len() - 2);
        drop(kid);
        // enough loose nodes for a sweep, which gives the held tree its hold
        for _ in 0..70 { let _ = dom::method(&doc, "createElement", &[crate::rt::s("i")]); }
        assert!(frame(0).is_ok());
        let edges = |v: &V| { let mut out = vec![]; if let V::Host(h) = v { h.trace(&mut |x| out.push(x.clone())); } out };
        let from_el = edges(&el);
        assert_eq!(from_el.len(), 2, "the element gives its hold and its listener's closure");
        let hold = from_el[0].clone();
        let from_hold = edges(&hold);
        assert_eq!(from_hold.len(), 2, "the hold gives the table's handle of each node with one (the div and its span)");
        assert!(from_hold.iter().any(|v| crate::rt::strict_eq(v, &el)));
        // put back in the document: it gives nothing (held from outside)
        let body = dom::node_value(0, with_page(0, |pg| pg.body().unwrap()));
        dom::method(&body, "appendChild", &[el.clone()]).unwrap().ok().unwrap();
        assert!(edges(&el).is_empty() && edges(&hold).is_empty());
        dom::method(&body, "removeChild", &[el.clone()]).unwrap().ok().unwrap();
        for _ in 0..140 { let _ = dom::method(&doc, "createElement", &[crate::rt::s("i")]); }
        assert!(frame(0).is_ok());
        let from_el = edges(&el); assert_eq!(from_el.len(), 2, "a later sweep gives it a hold again");
        // what the collector does with garbage: clear each value
        let hold = from_el[0].clone();
        if let V::Host(h) = &hold { h.clear(); }
        if let V::Host(h) = &el { h.clear(); }
        assert!(with_page(0, |pg| pg.is_free(n_el)), "the tree's slots are free");
        assert_eq!(dom::listener_count(), 0, "its listener went");
        drop(owner);
    }
    /// Object.defineProperty on a page element: an own value shadows the built-in member (jsdom and browsers do this)
    #[test]
    fn define_property_puts_an_own_value_on_an_element() {
        dom::reset();
        let el = with_page(0, |pg| pg.create_element("div", false));
        let v = dom::node_value(0, el);
        assert!(matches!(crate::rt::property(&v, &crate::rt::s("ownerDocument")).ok().unwrap(), V::Host(_)));
        let d = crate::rt::obj(vec![("value", V::Null)]);
        assert!(crate::rt::define_property(&v, &crate::rt::s("ownerDocument"), &d).is_ok());
        assert!(matches!(crate::rt::property(&v, &crate::rt::s("ownerDocument")).ok().unwrap(), V::Null));
    }
    /// a finger beside a thin splitter's sash presses the sash (its target grows to a finger's size); a mouse there
    /// presses what is under it, and pointer events say which it was
    #[test]
    fn a_finger_beside_a_small_target_presses_it() {
        dom::reset();
        let (panel, sash) = with_page(0, |pg| {
            let body = pg.body().unwrap();
            pg.set_style_text(body, "margin:0");
            let panel = pg.create_element("div", false); pg.set_style_text(panel, "position:absolute;left:0;top:0;width:100px;height:100px");
            let sash = pg.create_element("div", false); pg.set_style_text(sash, "position:absolute;left:100px;top:0;width:4px;height:100px");
            pg.append(body, panel); pg.append(body, sash);
            (panel, sash)
        });
        let seen = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
        let s2 = seen.clone();
        let f = crate::rt::native(move |a| { let t = crate::rt::to_str(&crate::rt::property(&a[0], &crate::rt::s("pointerType")).unwrap_or(V::Undef)).unwrap_or_default(); s2.borrow_mut().push(t); Ok(V::Undef) });
        dom::method(&dom::node_value(0, sash), "addEventListener", &[crate::rt::s("pointerdown"), f]).unwrap().ok().unwrap();
        // a mouse 6 px off the sash: the panel
        assert_eq!(target_at(0, 96.0, 50.0), Some(panel));
        set_touch(0, true);
        assert_eq!(target_at(0, 96.0, 50.0), Some(sash), "a finger 6 px from the sash's centre presses it");
        assert_eq!(target_at(0, 40.0, 50.0), Some(panel), "far from it, the finger presses what is under it");
        assert!(pointer_down(0, 96.0, 50.0, 0).is_ok());
        assert!(pointer_up(0, 96.0, 50.0, 0).is_ok());
        assert_eq!(seen.borrow().as_slice(), ["touch"]);
        set_touch(0, false);
        dom::reset();
    }
}
