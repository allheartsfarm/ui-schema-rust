// Overlays: what any UI library draws over the page (a menu, a select's list, a date picker's popup, a dialog, a
// tooltip), with the rules they share, whatever the library or its look:
// - placed by its anchor (the control that opened it) as @popperjs/core places it (adapters/popper.rs: placement,
//   offset, flip, keep inside the screen), from the size it took last frame; with no anchor, centred on the screen;
// - closed by Escape or by a press outside it and its anchor, the reason handed back (a library maps it to its own
//   words: Material UI's "escapeKeyDown" / "backdropClick", Bootstrap's hide ...);
// - focus moves back to what had it before the overlay opened once it closes, by any means;
// - a modal one hides the page from assistive technology while it is open (WAI-ARIA's modal dialog; the DOM
//   libraries set aria-hidden on everything else) and takes the presses outside it: the page's node is hidden on
//   the frames after a modal overlay drew (egui draws the page first, so it learns of the overlay from the last frame).
// The look (its surface, shadow, backdrop colour) is the caller's: content draws inside.
use crate::adapters::popper;
use egui::{Context, Id, Pos2, Rect, Ui};
use std::cell::Cell;

/// why an overlay closed itself
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Closed { Escape, Outside }

thread_local! {
    static MODAL_NOW: Cell<bool> = const { Cell::new(false) };
    static MODAL_LAST: Cell<bool> = const { Cell::new(false) };
}
/// a new frame starts: whether a modal overlay drew last frame decides whether the page is hidden in this one
pub fn begin_frame() { MODAL_LAST.with(|l| l.set(MODAL_NOW.with(|n| n.replace(false)))); }
/// whether the page is hidden from assistive technology this frame (a modal overlay is open)
pub fn page_hidden() -> bool { MODAL_LAST.with(|l| l.get()) }
/// a modal overlay drawn by a widget of its own (a library's select menu or dialog) is open this frame
pub fn modal_open() { MODAL_NOW.with(|n| n.set(true)); }
/// hide the page's node (the Ui the page is drawn in) while a modal overlay is open
pub fn hide_page(ui: &Ui) { if page_hidden() { ui.ctx().accesskit_node_builder(ui.unique_id(), |n| n.set_hidden()); } }

/// how an overlay opens: modal or not, the anchor's rect (None: centred), where it goes around the anchor
pub struct Spec { pub modal: bool, pub anchor: Option<Rect>, pub place: popper::Options }
impl Spec {
    /// a popup below its anchor, starting at its left edge (a menu, a select's list, a picker's popper)
    pub fn below(anchor: Rect, modal: bool) -> Spec { Spec { modal, anchor: Some(anchor), place: popper::Options { placement: "bottom-start".into(), ..Default::default() } } }
    /// a dialog: centred, modal
    pub fn dialog() -> Spec { Spec { modal: true, anchor: None, place: popper::Options::default() } }
}

fn to_popper(r: Rect) -> popper::Rect { popper::Rect { x: r.min.x as f64, y: r.min.y as f64, width: r.width() as f64, height: r.height() as f64 } }

/// draw an open overlay: `content` inside it; answers what content answered and why the overlay closed itself (None:
/// still open). The caller keeps whether it is open; when it closes it another way (an item chosen), it calls close.
pub fn show<R>(ctx: &Context, id: Id, spec: &Spec, content: impl FnOnce(&mut Ui) -> R) -> (R, Option<Closed>) {
    // what had focus when it opened, to give it back
    let back = id.with("ao-overlay-back");
    if ctx.data(|d| d.get_temp::<Option<Id>>(back)).is_none() { let was = ctx.memory(|m| m.focused()); ctx.data_mut(|d| d.insert_temp(back, was)); }
    let size_key = id.with("ao-overlay-size");
    let size: egui::Vec2 = ctx.data(|d| d.get_temp(size_key)).unwrap_or(egui::Vec2::ZERO);
    let screen = ctx.content_rect();
    let pos = match spec.anchor {
        Some(a) => { let p = popper::place(to_popper(a), size.x as f64, size.y as f64, to_popper(screen), &spec.place); Pos2::new(p.x as f32, p.y as f32) }
        None => screen.center() - size / 2.0,
    };
    if spec.modal { modal_open(); }
    let shown = egui::Area::new(id).order(egui::Order::Foreground).fixed_pos(pos).show(ctx, content);
    let rect = shown.response.rect;
    if (rect.size() - size).length() > 0.5 { ctx.data_mut(|d| d.insert_temp(size_key, rect.size())); ctx.request_repaint(); }
    // dismissed: Escape, or a press outside it and its anchor
    let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let outside = ctx.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !rect.contains(p) && !spec.anchor.is_some_and(|a| a.contains(p))));
    let closed = if escape { Some(Closed::Escape) } else if outside { Some(Closed::Outside) } else { None };
    if closed.is_some() { close(ctx, id); }
    (shown.inner, closed)
}
/// the overlay closed (by show's reasons or the caller's): focus goes back to what had it when it opened
pub fn close(ctx: &Context, id: Id) {
    let back = id.with("ao-overlay-back");
    if let Some(was) = ctx.data_mut(|d| { let w = d.get_temp::<Option<Id>>(back); d.remove::<Option<Id>>(back); w }) {
        match was { Some(w) => ctx.memory_mut(|m| m.request_focus(w)), None => ctx.memory_mut(|m| if let Some(f) = m.focused() { m.surrender_focus(f) }) }
    }
}
