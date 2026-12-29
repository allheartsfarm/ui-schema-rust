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
// Each element's drawn rectangle is kept as its ref's getBoundingClientRect().
use crate::adapters::dnd::{self, Role};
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
    // the keyboard's place: the target it hovers (index into the frame's targets), and whether keys run this drag
    keys: Option<Option<usize>>,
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

/// after a frame is drawn: what the pointer and keys did this frame, given to the manager
pub fn frame_end(ui: &egui::Ui) -> Result<bool, V> {
    let drawn: Vec<Drawn> = STATE.with(|s| s.borrow().drawn.iter().flatten().cloned().collect());
    let (pressed, released, down, pos, delta, origin) = ui.input(|i| (i.pointer.primary_pressed(), i.pointer.primary_released(), i.pointer.primary_down(), i.pointer.interact_pos(), i.pointer.delta(), i.pointer.press_origin()));
    let mut changed = false;
    // keyboard sorting
    let focused = ui.memory(|m| m.focused());
    let keys: Vec<egui::Key> = ui.input(|i| i.events.iter().filter_map(|e| if let egui::Event::Key { key, pressed: true, .. } = e { Some(*key) } else { None }).collect());
    let targets: Vec<&Drawn> = drawn.iter().filter(|d| d.ids.iter().any(|(_, r)| *r == Role::Target)).collect();
    for key in keys {
        let by_keys = STATE.with(|s| s.borrow().keys);
        match (key, by_keys) {
            (egui::Key::Space | egui::Key::Enter, None) => {
                let Some(src) = drawn.iter().find(|d| Some(d.container) == focused) else { continue };
                let sources: Vec<String> = src.ids.iter().filter(|(_, r)| *r == Role::Source).map(|(i, _)| i.clone()).collect();
                let c = src.rect.center();
                if dnd::begin_drag(&sources, xy(c), xy(src.rect.min))? {
                    // the row the source is (or is the handle of)
                    let at = targets.iter().position(|t| t.rect == src.rect).or_else(|| targets.iter().position(|t| t.rect.contains_rect(src.rect)));
                    STATE.with(|s| s.borrow_mut().keys = Some(at));
                    changed = true;
                }
            }
            (egui::Key::ArrowDown | egui::Key::ArrowRight | egui::Key::ArrowUp | egui::Key::ArrowLeft, Some(at)) if !targets.is_empty() => {
                let forward = matches!(key, egui::Key::ArrowDown | egui::Key::ArrowRight);
                let next = match at { None => if forward { 0 } else { targets.len() - 1 }, Some(i) => if forward { (i + 1).min(targets.len() - 1) } else { i.saturating_sub(1) } };
                STATE.with(|s| s.borrow_mut().keys = Some(Some(next)));
                if !dnd::is_public() { dnd::publish(); changed = true; }
                // past the last row (or before the first) nothing moves, so no target is hovered again
                if at != Some(next) {
                    let c = targets[next].rect.center();
                    dnd::hover(&under(&drawn, c, Role::Target), xy(c))?;
                    changed = true;
                }
            }
            (egui::Key::Space | egui::Key::Enter, Some(at)) => {
                if let Some(t) = at.and_then(|i| targets.get(i)) { let c = t.rect.center(); let over = under(&drawn, c, Role::Target); finish(&over, c)?; } else { dnd::end_drag()?; }
                STATE.with(|s| s.borrow_mut().keys = None);
                changed = true;
            }
            (egui::Key::Escape, Some(_)) => { dnd::end_drag()?; STATE.with(|s| s.borrow_mut().keys = None); changed = true; }
            _ => {}
        }
    }
    if STATE.with(|s| s.borrow().keys.is_some()) { return Ok(changed); }
    // the pointer
    if pressed { STATE.with(|s| { let mut s = s.borrow_mut(); s.press = pos; s.tried = false; }); }
    let press = STATE.with(|s| s.borrow().press).or(origin);
    let mut started = false;
    if down && !dnd::is_dragging() && !STATE.with(|s| s.borrow().tried) {
        if let (Some(p0), Some(p)) = (press, pos) {
            if p0.distance(p) > ui.style().interaction.interact_radius.max(6.0) {
                STATE.with(|s| s.borrow_mut().tried = true);
                let sources = under(&drawn, p0, Role::Source);
                let at = drawn.iter().rev().find(|d| d.rect.contains(p0)).map(|d| d.rect.min);
                if !sources.is_empty() && dnd::begin_drag(&sources, xy(p0), at.and_then(xy))? { started = true; changed = true; }
            }
        }
    }
    if dnd::is_dragging() && !started {
        if let Some(p) = pos {
            if released {
                let over = under(&drawn, p, Role::Target);
                finish(&over, p)?;
                changed = true;
            } else if delta != egui::Vec2::ZERO {
                if !dnd::is_public() { dnd::publish(); }
                dnd::hover(&under(&drawn, p, Role::Target), xy(p))?;
                changed = true;
            }
        }
    }
    if released { STATE.with(|s| { let mut s = s.borrow_mut(); s.press = None; s.tried = false; }); }
    Ok(changed)
}
// a release (or a keyboard drop) over these targets: hover and drop when one can take it, then end
fn finish(over: &[String], p: egui::Pos2) -> Result<(), V> {
    // a browser fires dragover on a target before the drop there: a drop on targets the drag wasn't over yet (a fast
    // release) is over them first, so canDrop and the hover before the drop see isOver()
    if !dnd::is_public() { dnd::publish(); }
    if dnd::dragged().map_or(false, |(_, now)| now.as_slice() != over) { dnd::preview(over, xy(p))?; }
    let mut takes = false;
    for t in over { if dnd::can_drop_on_target(t)? { takes = true; } }
    if takes { dnd::hover(over, xy(p))?; dnd::drop()?; }
    dnd::end_drag()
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

