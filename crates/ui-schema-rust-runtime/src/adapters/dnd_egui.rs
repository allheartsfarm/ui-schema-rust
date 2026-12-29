// Drag and drop drawn with egui (crate feature "ui-egui"): the host elements a react-dnd connector was given (their ref
// is connected in adapters/dnd.rs) become drag sources and drop targets, and a person's pointer, or keys, become the
// manager's begin, hover, drop and end, in the HTML5 backend's order:
// - pointer: pressing on a source and moving past egui's drag distance begins the drag on the innermost source under
//   the press that can drag; the next pointer move publishes it; every move over targets hovers them (outermost
//   first); releasing over a target that can take it hovers, drops and ends; releasing anywhere else only ends.
// - keys (keyboard sorting, which a browser's HTML5 drag doesn't have): each source is focusable (no text of its own,
//   so a screen reader reads its content as before); Space or Enter on it begins the drag, the arrow keys publish it
//   and hover the next or previous target (in drawing order, from the source's own), Space or Enter drops there,
//   Escape ends without a drop. Space, Down, Down, Space does what drag, over, over, drop does with the pointer.
// Each element's drawn rectangle is kept as its ref's getBoundingClientRect(). The phase, hovering, keyboard place and
// which targets take a drop are the shared drag engine's (adapters/tree_drag.rs, tree-drag.bpmn): this file feeds it
// egui's pointer and keys, each drawn element one engine target, and turns its notices into the manager's calls.
use crate::adapters::dnd::{self, Role};
use crate::adapters::tree_drag::{Target, TreeDrag};
use crate::rt::*;
use std::cell::RefCell;

#[derive(Clone)]
struct Drawn { ids: Vec<(String, Role)>, rect: egui::Rect, container: egui::Id }

#[derive(Default)]
struct State {
    // this frame's connected elements, in the order they began drawing (outer before inner)
    drawn: Vec<Option<Drawn>>,
    press: Option<egui::Pos2>,
    tried: bool,
    // whether keys run this drag
    keys: bool,
    // the shared drag engine (tree-drag.bpmn): phase, hover, keyboard place and which targets take the drop
    engine: TreeDrag,
}
thread_local! { static STATE: RefCell<State> = RefCell::new(State::default()); }
/// forget a drag in progress (a new drive or an unmount)
pub fn reset() { STATE.with(|s| *s.borrow_mut() = State::default()); }
/// one tree's drag state, parked while another tree is drawn (react::enter_root)
#[derive(Default)]
pub(crate) struct MountPart(State);
pub(crate) fn exchange_mount(m: &mut MountPart) { STATE.with(|s| std::mem::swap(&mut *s.borrow_mut(), &mut m.0)); }

/// whether a host element's props carry a ref a connector was given
pub fn connected(props: &[(String, V)]) -> bool { props.iter().any(|(k, v)| k == "ref" && !dnd::connected_to(v).is_empty()) }

/// draw a connected element: its content in a scope whose rectangle is kept, focusable for keyboard sorting
pub fn wrap(ui: &mut egui::Ui, props: &[(String, V)], draw: impl FnOnce(&mut egui::Ui) -> Result<Option<egui::Response>, V>) -> Result<Option<egui::Response>, V> {
    let rf = props.iter().find(|(k, _)| k == "ref").map(|(_, v)| v.clone()).unwrap_or(V::Undef);
    let place = props.iter().find(|(k, _)| k == "$$aoPlace").and_then(|(_, v)| to_str(v).ok()).unwrap_or_default();
    let ids: Vec<(String, Role)> = dnd::connected_to(&rf).into_iter().filter(|(_, _, k)| *k != "preview").map(|(i, r, _)| (i, r)).collect();
    let slot = STATE.with(|s| { let mut s = s.borrow_mut(); s.drawn.push(None); s.drawn.len() - 1 });
    let inner = ui.scope(|ui| { ui.style_mut().interaction.selectable_labels = false; draw(ui) });
    let rect = inner.response.rect;
    let container = ui.id().with(("ao-dnd", &place));
    if ids.iter().any(|(_, r)| *r == Role::Source) {
        // focusable, with no text of its own: its content is what a screen reader reads
        let r = ui.interact(rect, container, egui::Sense::focusable_noninteractive());
        ui.ctx().accesskit_node_builder(r.id, |n| { n.set_role(egui::accesskit::Role::Group); n.clear_label(); });
    }
    dnd::set_rect(&place, (rect.min.x as f64, rect.min.y as f64, rect.width() as f64, rect.height() as f64));
    STATE.with(|s| s.borrow_mut().drawn[slot] = Some(Drawn { ids, rect, container }));
    inner.inner
}

/// before a frame is drawn
pub fn frame_start() { STATE.with(|s| s.borrow_mut().drawn.clear()); }

fn under(drawn: &[Drawn], p: egui::Pos2, role: Role) -> Vec<String> {
    drawn.iter().filter(|d| d.rect.contains(p)).flat_map(|d| d.ids.iter().filter(|(_, r)| *r == role).map(|(i, _)| i.clone())).collect()
}
fn xy(p: egui::Pos2) -> Option<(f64, f64)> { Some((p.x as f64, p.y as f64)) }

/// after a frame is drawn: what the pointer and keys did this frame, given to the shared drag engine
/// (adapters/tree_drag.rs, tree-drag.bpmn), whose notices drive the manager: begin, publish, hover, drop, end
pub fn frame_end(ui: &egui::Ui) -> Result<bool, V> {
    let drawn: Vec<Drawn> = STATE.with(|s| s.borrow().drawn.iter().flatten().cloned().collect());
    let (pressed, released, down, pos, delta, origin) = ui.input(|i| (i.pointer.primary_pressed(), i.pointer.primary_released(), i.pointer.primary_down(), i.pointer.interact_pos(), i.pointer.delta(), i.pointer.press_origin()));
    let mut changed = false;
    // the engine's targets: the drawn elements holding drop targets, in drawing order (an element is one target however
    // many react-dnd targets it connects)
    let targets: Vec<&Drawn> = drawn.iter().filter(|d| d.ids.iter().any(|(_, r)| *r == Role::Target)).collect();
    let all: Vec<Target> = targets.iter().map(|d| target(d)).collect();
    let stack = |p: egui::Pos2| -> Vec<Target> { targets.iter().filter(|d| d.rect.contains(p)).map(|d| target(d)).collect() };
    // keyboard sorting
    let focused = ui.memory(|m| m.focused());
    let keys: Vec<egui::Key> = ui.input(|i| i.events.iter().filter_map(|e| if let egui::Event::Key { key, pressed: true, .. } = e { Some(*key) } else { None }).collect());
    for key in keys {
        let name = match key { egui::Key::Space => " ", egui::Key::Enter => "Enter", egui::Key::ArrowDown => "ArrowDown", egui::Key::ArrowUp => "ArrowUp", egui::Key::ArrowRight => "ArrowRight", egui::Key::ArrowLeft => "ArrowLeft", egui::Key::Escape => "Escape", _ => continue };
        let by_keys = STATE.with(|s| s.borrow().keys);
        // Space or Enter begins only on a focused source; the engine counts the arrows from the row the source is (or
        // is the handle of)
        let src = if by_keys { None } else { drawn.iter().find(|d| Some(d.container) == focused && d.ids.iter().any(|(_, r)| *r == Role::Source)) };
        if !by_keys && src.is_none() { continue; }
        let row = src.and_then(|src| targets.iter().find(|t| t.rect == src.rect).or_else(|| targets.iter().find(|t| t.rect.contains_rect(src.rect))).copied().or(Some(src)));
        let row_id = row.map(element_id);
        let (before, began) = STATE.with(|s| { let mut s = s.borrow_mut(); let n = s.engine.notices.len();
            s.engine.key(name, row_id.as_deref().map(|r| (r, &[][..])), &all, |_| true, |_, t, _| takes(&drawn, t));
            (n, s.engine.notices[n..].contains(&"begin")) });
        if began {
            let src = src.expect("a begin has a source");
            let sources: Vec<String> = src.ids.iter().filter(|(_, r)| *r == Role::Source).map(|(i, _)| i.clone()).collect();
            if !dnd::begin_drag(&sources, xy(src.rect.center()), xy(src.rect.min))? { STATE.with(|s| s.borrow_mut().engine = engine()); continue; }
            STATE.with(|s| s.borrow_mut().keys = true);
            changed = true;
            continue;
        }
        // a hover lands where the target is drawn: every target under its centre
        let at = |id: &str| targets.iter().find(|t| element_id(t) == id).map(|t| t.rect.center());
        changed |= notices(&drawn, before, at, true)?;
        if !STATE.with(|s| s.borrow().engine.dragging()) { STATE.with(|s| s.borrow_mut().keys = false); }
    }
    if STATE.with(|s| s.borrow().keys) { return Ok(changed); }
    // the pointer
    if pressed { STATE.with(|s| { let mut s = s.borrow_mut(); s.press = pos; s.tried = false; }); }
    let press = STATE.with(|s| s.borrow().press).or(origin);
    if down && !dnd::is_dragging() && !STATE.with(|s| s.borrow().tried) {
        // egui's own drag distance (the engine's 4 px is Chromium's): the press is handed to the engine once past it
        if let (Some(p0), Some(p)) = (press, pos) {
            if p0.distance(p) > ui.style().interaction.interact_radius.max(6.0) {
                STATE.with(|s| s.borrow_mut().tried = true);
                // every element under the press holding a source, innermost first; the manager picks the one that can drag
                let under_press: Vec<&Drawn> = drawn.iter().rev().filter(|d| d.rect.contains(p0) && d.ids.iter().any(|(_, r)| *r == Role::Source)).collect();
                let ids: Vec<String> = under_press.iter().map(|d| element_id(d)).collect();
                let parts: Vec<(&str, &[String])> = ids.iter().map(|i| (i.as_str(), &[][..])).collect();
                let began = STATE.with(|s| { let mut s = s.borrow_mut(); s.engine = engine(); let n = s.engine.notices.len();
                    s.engine.press_from(&parts, p0.x as f64, p0.y as f64, 0, |_| true);
                    s.engine.moved_in(p.x as f64, p.y as f64, &[]);
                    s.engine.notices[n..].contains(&"begin") });
                let sources = under(&drawn, p0, Role::Source);
                let at = drawn.iter().rev().find(|d| d.rect.contains(p0)).map(|d| d.rect.min);
                if began && dnd::begin_drag(&sources, xy(p0), at.and_then(xy))? { changed = true; } else { STATE.with(|s| s.borrow_mut().engine = engine()); }
                if released { STATE.with(|s| { let mut s = s.borrow_mut(); s.press = None; s.tried = false; }); }
                return Ok(changed);
            }
        }
    }
    if dnd::is_dragging() && STATE.with(|s| s.borrow().engine.dragging()) {
        if let Some(p) = pos {
            let under_p = stack(p);
            if released {
                // a browser fires dragover on a target before the drop there: a drop on targets the drag wasn't over yet
                // (a fast release) is over them first, so canDrop and the hover before the drop see isOver()
                let over = under(&drawn, p, Role::Target);
                if !dnd::is_public() { dnd::publish(); }
                if dnd::dragged().map_or(false, |(_, now)| now.as_slice() != over) { dnd::preview(&over, xy(p))?; }
                let before = STATE.with(|s| { let mut s = s.borrow_mut(); let n = s.engine.notices.len(); s.engine.release_at(p.x as f64, p.y as f64, &under_p, |_, t, _| takes(&drawn, t)); n });
                notices(&drawn, before, |_| Some(p), false)?;
                changed = true;
            } else if delta != egui::Vec2::ZERO {
                let before = STATE.with(|s| { let mut s = s.borrow_mut(); let n = s.engine.notices.len(); s.engine.moved_in(p.x as f64, p.y as f64, &under_p); n });
                changed |= notices(&drawn, before, |_| Some(p), true)?;
                // over no target, the manager still hears where the pointer is (dragover on the page)
                if under_p.is_empty() { dnd::hover(&[], xy(p))?; changed = true; }
            }
        }
    }
    if released { STATE.with(|s| { let mut s = s.borrow_mut(); s.press = None; s.tried = false; }); }
    Ok(changed)
}
fn engine() -> TreeDrag { let mut e = TreeDrag::new(); e.hover_each = true; e }
fn element_id(d: &Drawn) -> String { format!("{}", d.container.value()) }
fn target(d: &Drawn) -> Target { Target { id: element_id(d), kind: String::new(), path: vec![], rect: Some((d.rect.min.x as f64, d.rect.min.y as f64, d.rect.width() as f64, d.rect.height() as f64)) } }
// whether an element's react-dnd targets take the drag (canDrop of each, as the manager asks it)
fn takes(drawn: &[Drawn], element: &str) -> bool {
    let Some(d) = drawn.iter().find(|d| element_id(d) == element) else { return false };
    d.ids.iter().filter(|(_, r)| *r == Role::Target).any(|(t, _)| dnd::can_drop_on_target(t).unwrap_or(false))
}
// the engine's notices since `before`, given to the manager; `at` says where a hovered target is pointed at (the pointer,
// or a keyboard's target's centre); `hover` false skips a release's hover (the drop hovers there itself)
fn notices(drawn: &[Drawn], before: usize, at: impl Fn(&str) -> Option<egui::Pos2>, hover: bool) -> Result<bool, V> {
    let (said, over): (Vec<&'static str>, Option<String>) = STATE.with(|s| { let s = s.borrow(); (s.engine.notices[before..].to_vec(), s.engine.hovered.last().cloned().or_else(|| s.engine.result.as_ref().map(|r| r.target.clone()))) });
    let mut changed = false;
    for n in said {
        match n {
            "publish" => { if !dnd::is_public() { dnd::publish(); } changed = true; }
            "hover" if hover => { if let Some(p) = over.as_deref().and_then(&at) { dnd::hover(&under(drawn, p, Role::Target), xy(p))?; changed = true; } }
            "drop" => { let p = over.as_deref().and_then(&at); if let Some(p) = p { dnd::hover(&under(drawn, p, Role::Target), xy(p))?; } dnd::drop()?; changed = true; }
            "end" => { dnd::end_drag()?; changed = true; }
            _ => {}
        }
    }
    Ok(changed)
}
/// the drag source at `c` (its centre and egui id): the source drawn there, else the one inside the drop target drawn
/// there (a sortable row whose handle is a separate button: a drive step names the row by its label)
pub fn source_for(c: egui::Pos2) -> Option<(egui::Pos2, egui::accesskit::NodeId)> {
    STATE.with(|s| {
        let state = s.borrow();
        let drawn = state.drawn.iter().rev().flatten();
        let has = |d: &Drawn, role| d.ids.iter().any(|(_, r)| *r == role);
        let row = drawn.clone().find(|d| has(d, Role::Target) && d.rect.contains(c));
        let mut sources = drawn.filter(|d| has(d, Role::Source));
        let src = sources.clone().find(|d| d.rect.contains(c)).or_else(|| sources.find(|d| row.is_some_and(|r| r.rect.contains_rect(d.rect))))?;
        Some((src.rect.center(), src.container.accesskit_id()))
    })
}
/// the egui id of the focusable source whose content shows the accesskit node `inside` (keyboard steps in a drive)
pub fn source_containing(nodes: &std::collections::HashMap<egui::accesskit::NodeId, egui::accesskit::Node>, inside: egui::accesskit::NodeId) -> Option<egui::accesskit::NodeId> {
    let rect = nodes.get(&inside)?.bounds()?;
    let c = egui::pos2(((rect.x0 + rect.x1) / 2.0) as f32, ((rect.y0 + rect.y1) / 2.0) as f32);
    source_for(c).map(|(_, id)| id)
}

