// What egui draws with, from the styling, popup and transition cores: a computed style (./style.rs) as egui's frame,
// colours, stroke, corner radius, margins and text format; a popup's place (./popper.rs) as a screen position; a
// transition's shown amount (./transition.rs) as an opacity. egui.rs (the drawing of react.rs's tree) calls these for an
// element's style, sx and class names (the rules Emotion inserted, ./styling.rs `sheet()`), its popups and its
// transitions, so Material UI's look comes from Material UI's own CSS rather than a table of our guesses.
// Only built with the ui-egui feature; the cores it reads have no egui in them and are held to the original libraries.
use crate::adapters::{popper, sheet, style, styling, transition};
use crate::rt::{to_str, V};
use egui::{Color32, CornerRadius, FontId, Margin, Pos2, Rect, Stroke, Vec2};
use std::cell::RefCell;
use std::collections::HashMap;

/// a computed colour as egui's (premultiplied by egui itself)
pub fn colour(c: &style::Rgba) -> Color32 {
    let b = |x: f64| x.round().clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(b(c.r), b(c.g), b(c.b), b(c.a * 255.0))
}
fn px(l: &style::Len) -> f32 { l.px().unwrap_or(0.0) as f32 }
fn small(x: f32) -> i8 { x.round().clamp(i8::MIN as f32, i8::MAX as f32) as i8 }
/// padding (top, right, bottom, left) as egui's margin
pub fn padding(c: &style::Computed) -> Margin {
    Margin { top: small(px(&c.padding[0])), right: small(px(&c.padding[1])), bottom: small(px(&c.padding[2])), left: small(px(&c.padding[3])) }
}
pub fn margin(c: &style::Computed) -> Margin {
    Margin { top: small(px(&c.margin[0])), right: small(px(&c.margin[1])), bottom: small(px(&c.margin[2])), left: small(px(&c.margin[3])) }
}
/// border-radius corners (egui keeps one u8 per corner; percentages need the box, so `size` resolves them)
pub fn radius(c: &style::Computed, size: Vec2) -> CornerRadius {
    let r = |l: &style::Len| -> u8 { let v = match l { style::Len::Pct(p) => (p / 100.0) as f32 * size.x.min(size.y), _ => px(l) }; v.round().clamp(0.0, 255.0) as u8 };
    CornerRadius { nw: r(&c.radius[0]), ne: r(&c.radius[1]), se: r(&c.radius[2]), sw: r(&c.radius[3]) }
}
/// egui draws one stroke round a frame: the widest visible side's width and colour (Material's borders are uniform)
pub fn stroke(c: &style::Computed) -> Stroke {
    let side = (0..4).filter(|&i| c.border_width[i] > 0.0 && c.border_style[i] != "none" && c.border_style[i] != "hidden").max_by(|&a, &b| c.border_width[a].total_cmp(&c.border_width[b]));
    match side { Some(i) => Stroke::new(c.border_width[i] as f32, colour(c.border_color[i].as_ref().unwrap_or(&c.color))), None => Stroke::NONE }
}
/// the element's box as an egui frame: fill, stroke, corners, inner and outer margins, opacity applied to the fill
pub fn frame(c: &style::Computed, size: Vec2) -> egui::Frame {
    let mut fill = c.background.clone();
    fill.a *= c.opacity;
    egui::Frame { inner_margin: padding(c), outer_margin: margin(c), fill: colour(&fill), stroke: stroke(c), corner_radius: radius(c, size), ..egui::Frame::default() }
}
/// font size (egui has one proportional family; weight and style go to the caller's RichText)
pub fn font(c: &style::Computed) -> FontId { FontId::proportional(c.font_size as f32) }
/// the line height in pixels (normal = 1.2 x font size, Chromium's usual for Roboto-like faces)
pub fn line_height(c: &style::Computed) -> f32 {
    (match c.line_height { style::LineHeight::Normal => c.font_size * 1.2, style::LineHeight::Factor(f) => c.font_size * f, style::LineHeight::Px(p) => p }) as f32
}
pub fn hidden(c: &style::Computed) -> bool { c.display == "none" || c.visibility == "hidden" || c.opacity == 0.0 }

/// an element's computed style from the rules Emotion inserted (styling.rs's sheet) plus its own inline declarations,
/// under its parent's computed style, at a viewport `width`
pub fn computed(el: &sheet::Element, ancestors: &[sheet::Element], inline: &str, parent: &style::Computed, width: f64) -> style::Computed {
    let from_rules = styling::sheet().declarations_for(el, ancestors, width);
    style::style_of(&format!("{from_rules};{inline}"), parent)
}

/// where a popup of `size` goes next to `anchor` inside `screen`, as Popper places it with these options
pub fn popup_place(anchor: Rect, size: Vec2, screen: Rect, opts: &popper::Options) -> (Pos2, String) {
    let r = |x: Rect| popper::Rect { x: x.min.x as f64, y: x.min.y as f64, width: x.width() as f64, height: x.height() as f64 };
    let placed = popper::place(r(anchor), size.x as f64, size.y as f64, r(screen), opts);
    (Pos2::new(placed.x as f32, placed.y as f32), placed.placement)
}
/// a fade's opacity from a transition's shown amount (0 hidden .. 1 shown)
pub fn fade(shown: f64) -> f32 { shown.clamp(0.0, 1.0) as f32 }


// ---- the hooks egui.rs calls ----------------------------------------------------------------------------------------
fn prop<'a>(props: &'a [(String, V)], k: &str) -> Option<&'a V> { props.iter().find(|(x, _)| x == k).map(|(_, v)| v) }
fn prop_text(props: &[(String, V)], k: &str) -> String { prop(props, k).and_then(|v| to_str(v).ok()).unwrap_or_default() }

/// an element's computed style when its class names match rules Emotion inserted or it has a style prop; None leaves
/// the element drawn as before. Rules are matched without ancestors (egui.rs draws without them), so descendant
/// selectors don't apply yet.
pub fn style_for(tag: &str, props: &[(String, V)]) -> Option<style::Computed> {
    let classes: Vec<String> = prop_text(props, "className").split_whitespace().map(String::from).collect();
    let mut states = vec![];
    if matches!(prop(props, "disabled"), Some(V::Bool(true))) { states.push("disabled".to_string()); }
    let id = Some(prop_text(props, "id")).filter(|x| !x.is_empty());
    let el = sheet::Element { tag: tag.to_string(), id, classes, states };
    let width = VIEWPORT_WIDTH.with(|w| *w.borrow());
    let from_rules = styling::sheet().declarations_for(&el, &[], width);
    let inline = prop(props, "style").map(styling::declarations_of).unwrap_or_default();
    if from_rules.trim().is_empty() && inline.trim().is_empty() { return None; }
    Some(style::style_of(&format!("{from_rules};{inline}"), &style::Computed::root(16.0)))
}
thread_local! { static VIEWPORT_WIDTH: RefCell<f64> = const { RefCell::new(1280.0) }; }
/// the width @media rules are matched at (egui.rs sets it from the screen each frame)
pub fn set_viewport_width(w: f64) { VIEWPORT_WIDTH.with(|v| *v.borrow_mut() = w) }

/// a plain layout part (Box, Stack, Grid: a div) drawn inside the frame its computed style gives, or as before
pub fn styled<R>(ui: &mut egui::Ui, tag: &str, props: &[(String, V)], add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    match style_for(tag, props) {
        Some(c) => frame(&c, ui.available_size()).show(ui, |ui| { if c.color.a > 0.0 { ui.visuals_mut().override_text_color = Some(colour(&c.color)); } add(ui) }).inner,
        None => add(ui),
    }
}

/// a tooltip placed where Popper places Material UI's (placement prop, default bottom; 14px from the anchor),
/// drawn while the anchor is hovered
pub fn tooltip(ui: &egui::Ui, anchor: &egui::Response, tip: &str, placement: &str) {
    if tip.is_empty() || !anchor.hovered() { return; }
    let font = FontId::proportional(11.0);
    let size = ui.ctx().fonts_mut(|f| f.layout_no_wrap(tip.to_string(), font.clone(), Color32::WHITE).size()) + Vec2::new(16.0, 8.0);
    let opts = popper::Options { placement: if placement.is_empty() { "bottom".into() } else { placement.into() }, offset: [0.0, 14.0], ..popper::Options::default() };
    let (at, _) = popup_place(anchor.rect, size, ui.ctx().content_rect(), &opts);
    egui::Area::new(anchor.id.with("ao-tooltip")).order(egui::Order::Tooltip).fixed_pos(at).interactable(false).show(ui.ctx(), |ui| {
        egui::Frame { fill: Color32::from_rgba_unmultiplied(97, 97, 97, 235), corner_radius: CornerRadius::same(4), inner_margin: Margin::symmetric(8, 4), ..egui::Frame::default() }
            .show(ui, |ui| ui.label(egui::RichText::new(tip).font(font).color(Color32::WHITE)));
    });
}

thread_local! { static TRANSITIONS: RefCell<HashMap<egui::Id, transition::Transition>> = RefCell::new(HashMap::new()); }
/// a transition (Collapse, Fade, a Dialog's fade) run by react-transition-group's machine on egui's clock: answers how
/// shown the content is while it is entering or entered, None while it is exiting or gone (so the accessible tree
/// changes at once, as now; only the paint fades in). Repaints while a phase runs.
pub fn shown(ui: &egui::Ui, id: egui::Id, shown_now: bool, ms: f64) -> Option<f64> {
    let now = ui.input(|i| i.time) * 1000.0;
    TRANSITIONS.with(|m| {
        let mut m = m.borrow_mut();
        let t = m.entry(id).or_insert_with(|| { let mut t = transition::Transition::new(transition::Props { shown: shown_now, timeout: transition::Timeouts::all(ms), ..transition::Props::default() }); t.mount(now); t });
        if t.props.shown != shown_now { t.set_in(shown_now, now); }
        t.tick(now);
        if matches!(t.status, transition::Status::Entering | transition::Status::Exiting) { ui.ctx().request_repaint(); }
        match t.status { transition::Status::Entering | transition::Status::Entered => Some(t.shown_amount(now)), _ => None }
    })
}
/// a fade's opacity, never quite 0 so a part fading in stays in egui's accessible tree
pub fn fade_in(amount: f64) -> f32 { (amount as f32).clamp(0.02, 1.0) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_material_button_box_becomes_an_egui_frame() {
        let c = style::style_of("padding:6px 16px;border-radius:4px;background-color:#1976d2;color:#fff;border:1px solid rgba(25, 118, 210, 0.5);font-size:0.875rem;line-height:1.75", &style::Computed::root(16.0));
        let f = frame(&c, Vec2::new(80.0, 36.0));
        assert_eq!(f.inner_margin, Margin { top: 6, right: 16, bottom: 6, left: 16 });
        assert_eq!(f.fill, Color32::from_rgb(25, 118, 210));
        assert_eq!(f.corner_radius, CornerRadius::same(4));
        assert_eq!(f.stroke.width, 1.0);
        assert_eq!(font(&c).size, 14.0);
        assert!((line_height(&c) - 24.5).abs() < 1e-4);
        let (at, placement) = popup_place(Rect::from_min_size(Pos2::new(360.0, 280.0), Vec2::new(80.0, 40.0)), Vec2::new(160.0, 120.0), Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0)), &popper::Options { placement: "top".into(), ..popper::Options::default() });
        assert_eq!((at, placement.as_str()), (Pos2::new(320.0, 160.0), "top"));
    }

    #[test]
    fn class_rules_and_style_props_frame_a_plain_box() {
        styling::clear_sheet();
        styling::insert_rule(".css-abc{padding:8px;background-color:#eee;border-radius:4px;}");
        let props = vec![("className".to_string(), crate::rt::s("MuiBox-root css-abc")), ("style".to_string(), crate::rt::obj(vec![("paddingTop", crate::rt::n(2.0))]))];
        let c = style_for("div", &props).expect("styled");
        assert_eq!(padding(&c), Margin { top: 2, right: 8, bottom: 8, left: 8 });
        assert_eq!(colour(&c.background), Color32::from_rgb(0xee, 0xee, 0xee));
        assert!(style_for("div", &[("className".to_string(), crate::rt::s("other"))]).is_none(), "unstyled parts draw as before");
        styling::clear_sheet();
    }
    #[test]
    fn a_collapse_fades_in_on_the_clock_and_goes_at_once() {
        let ctx = egui::Context::default();
        let id = egui::Id::unique("collapse");
        let at = |t: f64, on: bool| { let mut got = None; let raw = egui::RawInput { time: Some(t), ..Default::default() }; let mut out = ctx.run_ui(raw, |ui| { got = Some(shown(ui, id, on, 300.0)); }); out.textures_delta.clear(); got.unwrap() };
        assert_eq!(at(0.0, true), Some(1.0), "shown from the start: no appear");
        assert_eq!(at(1.0, false), None, "gone at once");
        assert_eq!(at(2.0, true), Some(0.0));
        assert!((at(2.15, true).unwrap() - 0.5).abs() < 1e-6);
        assert_eq!(at(2.4, true), Some(1.0));
    }
}
