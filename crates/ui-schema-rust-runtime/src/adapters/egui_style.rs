// What egui draws with, from the styling, popup and transition cores: a computed style (./style.rs) as egui's frame,
// colours, stroke, corner radius, margins and text format; a popup's place (./popper.rs) as a screen position; a
// transition's shown amount (./transition.rs) as an opacity. egui.rs (the drawing of react.rs's tree) calls these for an
// element's style, sx and class names (the rules Emotion inserted, ./styling.rs `sheet()`), its popups and its
// transitions, so Material UI's look comes from Material UI's own CSS rather than a table of our guesses.
// Only built with the ui-egui feature; the cores it reads have no egui in them and are held to the original libraries.
use crate::adapters::{popper, sheet, style, styling};
use egui::{Color32, CornerRadius, FontId, Margin, Pos2, Rect, Stroke, Vec2};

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
}
