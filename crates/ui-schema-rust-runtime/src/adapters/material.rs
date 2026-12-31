// Material Design 3 drawing of a design system's parts (crate feature "ui-egui"): a host element whose data-draw names an
// egui-material3 widget (the design system's table says which, e.g. adapters/mui.json's "draw") is drawn with that
// widget, keeping what adapters/egui.rs keeps for its plain egui drawing: the element's handlers get DOM-shaped events,
// and the AccessKit tree reads as the DOM reads (the text a person sees, required, invalid, disabled, checked).
// Where an egui-material3 widget paints text it doesn't tell AccessKit (a floating label, supporting text, list and
// table text), a label node is added where the text is painted; where it names a control by its label, the control's
// own text (its value) is put back and the label linked; where it opens only for a pointer (the select's menu), an
// assistive technology's click opens it too.
// draw() answers None for a shape the widget can't take (a multiple select, a table cell holding a control ...): egui.rs
// then draws it with plain egui. text_field() is the one place a labelled text field is drawn (the seam for an
// AoTextField wrapper over MaterialInput).
use crate::adapters::mui_facts as facts;
use crate::adapters::egui::{all, announce_field, note_counter, announce_range, check_validity, holds_control, labelled_name, number_field, slider_change, slider_thumbs, visible_text_of, control_event, draw_check, draw_node, draw_nodes, event, find, fire, flag, prop, required_mark, same_option, tag_is, text, text_of};
use crate::adapters::react::Node;
use crate::rt::*;
use ::egui::{self as eg, accesskit, Id, Rect, Response, Sense, Ui, WidgetInfo};
use egui_material3 as m3;

type Props = [(String, V)];
type Drawn = Option<Result<Option<Response>, V>>;

#[cfg(feature = "fonts-as-files")]
thread_local! { static FONTS: std::cell::RefCell<(u64, Vec<(String, Vec<u8>)>)> = std::cell::RefCell::new((0, Vec::new())); }

/// With the `fonts-as-files` feature: the font files the Material look draws with, by name (egui-material3's
/// FONT_FILES). Such a build carries none of them: the app loads them (a web app fetches and caches them) and hands them
/// to [`provide_fonts`], before or after the first frame. Text shows in egui's own fonts until they arrive.
#[cfg(feature = "fonts-as-files")]
pub const FONT_FILES: [&str; 5] = m3::fonts::FONT_FILES;

/// With the `fonts-as-files` feature: hands the Material look its font files (name, TTF bytes), as [`FONT_FILES`]
/// names them; every context drawing with it installs them on its next frame.
#[cfg(feature = "fonts-as-files")]
pub fn provide_fonts(files: Vec<(String, Vec<u8>)>) {
    FONTS.with(|f| { let mut f = f.borrow_mut(); f.0 += 1; f.1.extend(files); });
}

// egui-material3's fonts in a context: the bundled ones, or (fonts-as-files) the files the app handed over, again
// whenever more arrive
#[cfg(not(feature = "fonts-as-files"))]
fn install_fonts(ctx: &eg::Context, _first: bool) -> bool { if _first { m3::fonts::install(ctx); } _first }
#[cfg(feature = "fonts-as-files")]
fn install_fonts(ctx: &eg::Context, first: bool) -> bool {
    let fonts_key = Id::unique("ao-material3-fonts");
    let now = FONTS.with(|f| f.borrow().0);
    if !first && ctx.data(|d| d.get_temp::<u64>(fonts_key)) == Some(now) { return false; }
    ctx.data_mut(|d| d.insert_temp(fonts_key, now));
    FONTS.with(|f| m3::fonts::install_files(ctx, &f.borrow().1));
    if !first { ctx.request_repaint(); }
    true
}

/// once per context: egui-material3's fonts (Roboto and the Material Symbols the icons use) and type scale, a light
/// theme, and the one theme both sides paint with (look_theme). True when this call installed fonts: egui uses them
/// from the next pass on, so text laid out in this pass would be laid out again the next frame. draw() instead has
/// egui rerun the pass at once (egui's multi-pass layout, 2 passes by default) and draws nothing in the discarded
/// one, so a form's first frame lays out its text once, in the look's fonts (with one pass allowed it draws as before).
pub fn setup(ctx: &eg::Context) -> bool {
    let key = Id::unique("ao-material3-setup");
    if ctx.data(|d| d.get_temp::<bool>(key)).is_some() { return install_fonts(ctx, false); }
    ctx.data_mut(|d| d.insert_temp(key, true));
    install_fonts(ctx, true);
    // an app that set its own theme (set_app_theme) keeps it: its light or dark choice and its Material roles
    if ctx.data(|d| d.get_temp::<bool>(Id::new(APP_THEME))).is_some() { ctx.all_styles_mut(|s| s.spacing.item_spacing.y = 0.0); return true; }
    ctx.set_theme(eg::Theme::Light);
    // blocks follow each other with no space between, as CSS lays them: a gap is the parts' own margins and padding
    // (the grid's cells, a field's supporting text), never egui's item spacing added after every widget
    ctx.all_styles_mut(|s| s.spacing.item_spacing.y = 0.0);
    m3::MaterialTheme::set(ctx, look_theme());
    true
}
// the theme both sides paint with: Material 3's baseline (Material Web's default tokens) with every role the
// JavaScript design writes into Material Web's CSS variables set to the same value (LOOK_ROLES, from mui-table.mjs
// lookRoles), never a scheme derived from a seed
pub fn look_theme() -> m3::MaterialTheme {
    let mut theme = m3::MaterialTheme::baseline(false);
    for (name, hex) in crate::adapters::mui_table::LOOK_ROLES {
        if let (Some(role), Some(c)) = (m3::ColorRole::from_name(name), hexa(hex)) { theme.colors.set(role, c); }
    }
    // Material UI's greys over white (the Rust screens look as the originals, which are Material UI):
    // outlined fields' border rgba(0,0,0,.23), labels and secondary text rgba(0,0,0,.6), text rgba(0,0,0,.87)
    theme.colors.set(m3::ColorRole::Outline, eg::Color32::from_gray(0xc4));
    theme.colors.set(m3::ColorRole::OnSurfaceVariant, eg::Color32::from_gray(0x66));
    theme.colors.set(m3::ColorRole::OnSurface, eg::Color32::from_gray(0x21));
    theme
}
thread_local! { static LOOK: std::cell::RefCell<m3::MaterialTheme> = std::cell::RefCell::new(look_theme()); }
const APP_THEME: &str = "ao-material3-app-theme";
/// the theme types an app builds its own theme with (set_app_theme), so it needs no egui-material3 of its own
pub use egui_material3::{ColorRole, MaterialTheme};
/// The app's own theme in place of the look theme, for `ctx` and for every colour a component names (role_color: a
/// slider's or a button's primary, the text greys): setup leaves it as it is, before or after the first form draws.
pub fn set_app_theme(ctx: &eg::Context, theme: m3::MaterialTheme) {
    ctx.data_mut(|d| d.insert_temp(Id::new(APP_THEME), true));
    LOOK.with(|t| *t.borrow_mut() = theme.clone());
    m3::MaterialTheme::set(ctx, theme);
}
// a Material UI palette name as its Material 3 role in the look theme (None: no role stands for it)
pub fn role_color(name: &str) -> Option<eg::Color32> {
    use m3::ColorRole as C;
    let role = match name {
        "primary" | "primary.main" => C::Primary, "secondary" | "secondary.main" => C::Secondary, "error" | "error.main" => C::Error,
        "text.primary" | "textPrimary" => C::OnSurface, "text.secondary" | "textSecondary" => C::OnSurfaceVariant,
        "text.disabled" => return LOOK.with(|t| Some(t.borrow().color(C::OnSurface).gamma_multiply(0.38))),
        _ => return None,
    };
    LOOK.with(|t| Some(t.borrow().color(role)))
}
// the design's font at `size` in `weight` (egui-material3's Roboto of that weight; the proportional font when it has none)
pub fn weight_font(ctx: &eg::Context, size: f32, weight: u16) -> eg::FontId { eg::FontId::new(size, m3::tokens::typography::font_family(ctx, weight)) }
// every colour role `ctx` paints with, camelCase -> #rrggbbaa
pub fn theme_roles(ctx: &eg::Context) -> Vec<(&'static str, String)> {
    let theme = m3::MaterialTheme::of(ctx);
    m3::ColorRole::ALL.iter().map(|r| { let c = theme.color(*r).to_srgba_unmultiplied(); (r.name(), format!("#{:02x}{:02x}{:02x}{:02x}", c[0], c[1], c[2], c[3])) }).collect()
}
// "#rrggbbaa" as a colour (its alpha not premultiplied, as CSS gives it)
fn hexa(h: &str) -> Option<eg::Color32> {
    let h = h.strip_prefix('#')?;
    let b = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
    Some(eg::Color32::from_rgba_unmultiplied(b(0)?, b(2)?, b(4)?, if h.len() >= 8 { b(6)? } else { 255 }))
}

/// draw `tag` (with `props` and `kids`) with the egui-material3 widget `look`; None: not a shape that widget takes
pub fn draw(ui: &mut Ui, tag: &str, props: &Props, kids: &[Node], look: &str) -> Drawn {
    match (look, tag) {
        ("MaterialInput", "ao-field") => field(ui, props, kids),
        ("MaterialInput", "input" | "textarea" | "span") => bare_input(ui, tag, props, kids),
        ("MaterialSelect", "ao-select") => select(ui, props, kids, None),
        ("MaterialButton", "button") => Some(button(ui, props, kids)),
        ("MaterialIconButton", "button") => icon_button(ui, props, kids),
        ("MaterialFab", "button") => Some(fab(ui, props, kids)),
        ("MaterialCheckbox" | "MaterialRadio" | "MaterialSwitch", "ao-check") => Some(check(ui, props, kids, None)),
        (_, "ao-control-label") => control_label(ui, props, kids),
        ("MaterialSlider", "ao-slider") => Some(slider(ui, props)),
        ("MaterialChip", "ao-chip") => Some(chip(ui, props, kids)),
        ("MaterialTooltip", "ao-tooltip") => Some(tooltip(ui, kids)),
        ("MaterialDivider", "hr") => { ui.add(m3::MaterialDivider::new()); Some(Ok(None)) }
        ("MaterialDialog", "dialog") => Some(dialog(ui, props, kids)),
        ("MaterialCard2", _) => Some(card(ui, props, kids)),
        ("MaterialList", "div") => list(ui, kids),
        ("MaterialDataTable", "table") => table(ui, kids),
        ("MaterialIcon", "ao-icon") => icon(ui, props),
        _ => None,
    }
}

// ---- accessibility around a widget ------------------------------------------------------------------------------------
// a label node for text a widget paints without telling AccessKit, over the rect it is painted in
fn announce_text(ui: &mut Ui, rect: Rect, salt: impl std::hash::Hash + std::fmt::Debug, t: &str) -> Response {
    let r = ui.interact(rect, ui.scope_id().with(("ao-m3-text", salt)), Sense::hover());
    let t = t.to_owned();
    r.widget_info(move || WidgetInfo::labeled(eg::Role::Label, true, t.clone()));
    r
}
// a field's label over `rect`: shown with its required mark, named without it (the mark is drawn, not said, as Material
// UI's asterisk is aria-hidden): the label node's value is the text shown, its label the name it gives the control
fn announce_label(ui: &mut Ui, rect: Rect, label: &str, required: bool) -> Response {
    let r = announce_text(ui, rect, "label", &required_mark(label, required));
    if required { let name = label.to_owned(); ui.ctx().accesskit_node_builder(r.id, |n| n.set_label(name)); }
    r
}
// a control a widget names by its label: its own text (value) stands, the label node names it (labelled_by)
fn unname(ui: &Ui, id: Id, label: Option<&Response>) {
    let by = label.map(|l| l.id.accesskit_id());
    ui.ctx().accesskit_node_builder(id, |n| { n.clear_label(); if let Some(by) = by { n.push_labelled_by(by); } });
}
// a strip of `h` points under the cursor, the width left: where a label above a widget is painted
fn strip(ui: &Ui, h: f32) -> Rect { Rect::from_min_size(ui.cursor().min, eg::vec2(ui.available_width().max(1.0), h)) }
// where a field's small text is painted (its floated label, its supporting text): `t` in 12-point type from `at`
// (measured in the family and colour egui-material3 measures it in, so egui lays the text out once for both)
fn small_text(ui: &Ui, at: eg::Pos2, t: &str) -> Rect {
    let size = ui.painter().layout_no_wrap(t.to_owned(), weight_font(ui.ctx(), 12.0, 400), eg::Color32::WHITE).size();
    Rect::from_min_size(at, eg::vec2(size.x.max(1.0), 16.0))
}
// a field's label, floated where egui-material3 puts it: on an outlined field's top edge, inside a filled one's top
fn label_at(ui: &Ui, outlined: bool, t: &str) -> Rect { small_text(ui, ui.cursor().min + eg::vec2(16.0, if outlined { -8.0 } else { 8.0 }), t) }
// a field's supporting text, under its container
fn helper_at(ui: &Ui, container: Rect, t: &str) -> Rect { small_text(ui, container.left_bottom() + eg::vec2(16.0, 4.0), t) }

// ---- icons ------------------------------------------------------------------------------------------------------------
/// the Material Symbols name of an icon export: snake case, its style suffix dropped (ExpandMore: expand_more,
/// CheckCircleOutlined: check_circle, Looks3: looks_3); None when the font has no such symbol
fn symbol(export: &str) -> Option<String> {
    let mut base = export;
    for suffix in ["Outlined", "Rounded", "Sharp", "TwoTone", "Filled"] { if let Some(b) = base.strip_suffix(suffix) { if !b.is_empty() { base = b; break; } } }
    let mut out = String::new();
    let mut prev: Option<char> = None;
    for c in base.chars() {
        let boundary = match prev { Some(p) => (c.is_ascii_uppercase() && !p.is_ascii_uppercase()) || (c.is_ascii_digit() && !p.is_ascii_digit()), None => false };
        if boundary { out.push('_'); }
        out.push(c.to_ascii_lowercase());
        prev = Some(c);
    }
    m3::material_symbol::get_material_symbol(&out).map(|_| out)
}
// the icons among `kids` (ao-icon nodes) as Material Symbols names, or their glyphs where the font has none
fn icon_of(n: &Node) -> Option<Result<String, String>> {
    let Node::Tag { tag, props, .. } = n else { return None };
    if tag != "ao-icon" { return None; }
    Some(symbol(&text(props, "name")).ok_or_else(|| text(props, "glyph")))
}
// an icon painted as Material UI paints it: the export's own SVG shape when the table has it (adapters/mui_icons.rs),
// else the Material Symbols glyph (filled for the plain exports, outlined for the suffixed ones)
pub fn paint_mui_icon(p: &eg::Painter, rect: Rect, export: &str, symbol: &str, tint: eg::Color32) {
    if let Some(svg) = crate::adapters::mui_icons::svg(export) { m3::paint_icon(p, rect, &m3::Icon::svg(svg.as_bytes().to_vec()), &m3::icon::SymbolOptions::default(), tint); return; }
    let filled = !["Outlined", "Rounded", "Sharp", "TwoTone"].iter().any(|x| export.ends_with(x));
    m3::paint_icon(p, rect, &m3::Icon::Symbol(symbol.to_owned()), &m3::icon::SymbolOptions { filled, ..Default::default() }, tint);
}
// the fontSize of the first icon among `kids` ("" when it gives none)
// the first icon's own margin (its style's margin, points), which widens the button around it as CSS does
fn first_icon_margin(kids: &[Node]) -> f32 {
    for k in kids { if let Node::Tag { tag, props, kids } = k {
        if tag == "ao-icon" { return match prop(props, "style").map(|st| property(st, &s("margin"))) { Some(Ok(V::Num(x))) => x as f32, Some(Ok(V::Str(x))) => x.trim_end_matches("px").trim().parse().unwrap_or(0.0), _ => 0.0 }; }
        let m = first_icon_margin(kids); if m > 0.0 { return m; }
    } }
    0.0
}
fn first_icon_size(kids: &[Node]) -> String {
    for k in kids { if let Node::Tag { tag, props, kids } = k { if tag == "ao-icon" { return text(props, "fontSize"); } let n = first_icon_size(kids); if !n.is_empty() { return n; } } }
    String::new()
}
// the export name of the first icon among `kids`
fn first_icon_name(kids: &[Node]) -> Option<String> {
    for k in kids { if let Node::Tag { tag, props, kids } = k { if tag == "ao-icon" { return Some(text(props, "name")); } if let Some(n) = first_icon_name(kids) { return Some(n); } } }
    None
}
fn first_icon(kids: &[Node]) -> Option<Result<String, String>> {
    for k in kids { if let Some(i) = icon_of(k) { return Some(i); } if let Node::Tag { kids, .. } = k { if let Some(i) = first_icon(kids) { return Some(i); } } }
    None
}
fn icon(ui: &mut Ui, props: &Props) -> Drawn {
    let name = symbol(&text(props, "name"))?;
    let theme = m3::MaterialTheme::of(ui.ctx());
    let color = match text(props, "color").as_str() { "error" => m3::ColorRole::Error, "primary" => m3::ColorRole::Primary, "secondary" => m3::ColorRole::Secondary, _ => m3::ColorRole::OnSurfaceVariant };
    let export = text(props, "name");
    let side = match text(props, "fontSize").as_str() { "small" => 20.0, "large" => 35.0, _ => 24.0 };
    let (rect, _) = ui.allocate_exact_size(eg::vec2(side, side), Sense::hover());
    paint_mui_icon(ui.painter(), rect, &export, &name, theme.color(color));
    Some(Ok(None))
}

// ---- buttons ----------------------------------------------------------------------------------------------------------
// the text a button shows, the name a screen reader hears (its text, else aria-label or title), its icons
fn button_parts(props: &Props, kids: &[Node]) -> (String, String) {
    let (shown, said) = (visible_text_of(kids), text_of(kids));
    let name = if !said.is_empty() { said } else { [text(props, "aria-label"), text(props, "title")].into_iter().find(|x| !x.is_empty()).unwrap_or_default() };
    (shown, name)
}
// the variant: the element's own (Material UI's contained / outlined / text), else the table's
fn variant(props: &Props) -> String { let v = text(props, "variant"); if v.is_empty() { text(props, "data-variant") } else { v } }
// Material UI's Button: its text in capitals, 14px medium (13 small, 15 large), on a 4-cornered box; contained: the
// colour behind white text with elevation 2's shadow; outlined: a border in the colour at .5; text: the colour alone.
// Padding 6x16 (outlined 5x15 inside its border, text 6x8); small 4x10 (text 4x5); large 8x22 (text 8x11). A start or
// end icon 20 points, 8 from the text (its margin -4 / 8). Disabled: rgba(0,0,0,.26), contained behind rgba(0,0,0,.12)
fn button(ui: &mut Ui, props: &Props, kids: &[Node]) -> Result<Option<Response>, V> {
    let (shown, name) = button_parts(props, kids);
    let enabled = !flag(props, "disabled");
    let v = variant(props);
    let kind = match v.as_str() { "contained" | "filled" => 2, "outlined" => 1, _ => 0 };
    let main = match text(props, "color").as_str() {
        "secondary" => eg::Color32::from_rgb(0x9c, 0x27, 0xb0), "error" => eg::Color32::from_rgb(0xd3, 0x2f, 0x2f), "success" => eg::Color32::from_rgb(0x2e, 0x7d, 0x32),
        "info" => eg::Color32::from_rgb(0x02, 0x88, 0xd1), "warning" => eg::Color32::from_rgb(0xed, 0x6c, 0x02), "inherit" => eg::Color32::from_black_alpha(222), _ => eg::Color32::from_rgb(0x19, 0x76, 0xd2),
    };
    let size = text(props, "size");
    let (font, py, px): (f32, f32, f32) = match (size.as_str(), kind) {
        ("small", 0) => (13.0, 4.0, 5.0), ("small", _) => (13.0, 4.0, 10.0),
        ("large", 0) => (15.0, 8.0, 11.0), ("large", _) => (15.0, 8.0, 22.0),
        (_, 0) => (14.0, 6.0, 8.0), _ => (14.0, 6.0, 16.0),
    };
    let fg = if !enabled { eg::Color32::from_black_alpha(66) } else if kind == 2 { eg::Color32::WHITE } else { main };
    let face = shown.to_uppercase();
    // (named by the text as shown, in capitals, where the look's facts say so)
    let name = if facts::holds("Button", "name-in-capitals") && name == shown { face.clone() } else { name };
    let fid = weight_font(ui.ctx(), font, 500);
    let galley = ui.fonts_mut(|f| f.layout_no_wrap(face, fid, fg));
    let lead = kids.first().and_then(icon_of).and_then(|i| i.ok()).filter(|_| kids.len() > 1 || shown.is_empty());
    let trail = if kids.len() > 1 { kids.last().and_then(icon_of).and_then(|i| i.ok()) } else { None };
    let icon_w = |i: &Option<String>| -> f32 { if i.is_some() { 20.0 + if shown.is_empty() { 0.0 } else { 8.0 } } else { 0.0 } };
    let lead_w = icon_w(&lead) - if lead.is_some() { 4.0 } else { 0.0 };
    let trail_w = icon_w(&trail) - if trail.is_some() { 4.0 } else { 0.0 };
    let line = font * 1.75;
    let w = galley.size().x + 2.0 * px + lead_w.max(0.0) + trail_w.max(0.0);
    let (rect, r) = ui.allocate_exact_size(eg::vec2(w.max(64.0), line + 2.0 * py), if enabled { Sense::click() } else { Sense::hover() });
    let p = ui.painter();
    if kind == 2 {
        if enabled { p.rect_filled(rect.translate(eg::vec2(0.0, 1.0)), 4.0, eg::Color32::from_black_alpha(40)); }
        p.rect_filled(rect, 4.0, if enabled { if r.hovered() { main.gamma_multiply(0.85) } else { main } } else { eg::Color32::from_black_alpha(31) });
    } else {
        if enabled && r.hovered() { p.rect_filled(rect, 4.0, main.gamma_multiply(0.04)); }
        if kind == 1 { p.rect_stroke(rect.shrink(0.5), 4.0, eg::Stroke::new(1.0, if enabled { main.gamma_multiply(0.5) } else { eg::Color32::from_black_alpha(31) }), eg::StrokeKind::Inside); }
    }
    let content_w = galley.size().x + lead_w.max(0.0) + trail_w.max(0.0);
    let mut x = rect.center().x - content_w / 2.0;
    let cy = rect.center().y;
    if let Some(i) = &lead { m3::paint_icon(p, Rect::from_center_size(eg::pos2(x + 10.0, cy), eg::vec2(20.0, 20.0)), &m3::Icon::Symbol(i.clone()), &m3::icon::SymbolOptions { filled: true, ..Default::default() }, fg); x += lead_w.max(0.0); }
    let gw = galley.size().x;
    p.galley(eg::pos2(x, cy - galley.size().y / 2.0), galley, fg);
    x += gw;
    if let Some(i) = &trail { m3::paint_icon(p, Rect::from_center_size(eg::pos2(x + trail_w - 10.0, cy), eg::vec2(20.0, 20.0)), &m3::Icon::Symbol(i.clone()), &m3::icon::SymbolOptions { filled: true, ..Default::default() }, fg); }
    let said = name.clone();
    r.widget_info(move || WidgetInfo::labeled(eg::Role::Button, enabled, said.clone()));
    ui.ctx().accesskit_node_builder(r.id, |n| if name.is_empty() { n.clear_label() } else { n.set_label(name.clone()) });
    if r.clicked() && enabled { fire(props, "onClick", event(vec![]))?; }
    Ok(Some(r))
}
#[allow(dead_code)]
fn button_m3(ui: &mut Ui, props: &Props, kids: &[Node]) -> Result<Option<Response>, V> {
    let (shown, name) = button_parts(props, kids);
    // icons the font draws go in the icon slots; glyphs it lacks stay in the text
    let (mut leading, mut trailing, mut face) = (None, None, shown.clone());
    let at_start = kids.first().and_then(icon_of);
    let at_end = if kids.len() > 1 { kids.last().and_then(icon_of) } else { None };
    match at_start { Some(Ok(s)) => leading = Some(s), Some(Err(g)) if !g.is_empty() => face = format!("{g} {face}"), _ => {} }
    match at_end { Some(Ok(s)) => trailing = Some(s), Some(Err(g)) if !g.is_empty() => face = format!("{face} {g}"), _ => {} }
    let face = face.trim().to_owned();
    let mut b = match variant(props).as_str() {
        "contained" | "filled" => m3::MaterialButton::filled(face),
        "outlined" => m3::MaterialButton::outlined(face),
        "elevated" => m3::MaterialButton::elevated(face),
        "tonal" => m3::MaterialButton::filled_tonal(face),
        _ => m3::MaterialButton::text(face),
    };
    if let Some(i) = leading { b = b.leading_icon(i); }
    if let Some(i) = trailing { b = b.trailing_icon(i); }
    if flag(props, "selected") { b = b.selected(true); }
    let r = ui.add(b.enabled(!flag(props, "disabled")).label(name.clone()));
    ui.ctx().accesskit_node_builder(r.id, |n| if name.is_empty() { n.clear_label() } else { n.set_label(name.clone()) });
    if r.clicked() && !flag(props, "disabled") { fire(props, "onClick", event(vec![]))?; }
    Ok(Some(r))
}
// Material's 48-point touch target around a smaller control (a 40-point icon button, a 40-point check row): egui-material3
// allocates the whole target, the web lets it overhang its neighbours. Here the widget is drawn reaching `over` past the
// visible box on each side, and only the visible box takes room and is the box a screen reader is told
// (`over`: how far the target overhangs the start, top and bottom; `end`: how far it overhangs the end)
fn touch_target(ui: &mut Ui, over: eg::Vec2, end: f32, add: impl FnOnce(&mut Ui) -> Response) -> Response {
    let at = ui.cursor().min - over;
    let room = eg::vec2(ui.available_width().max(48.0) + over.x + end, 48.0 + 2.0 * over.y);
    let mut child = ui.new_child(eg::UiBuilder::new().max_rect(Rect::from_min_size(at, room)).layout(eg::Layout::left_to_right(eg::Align::Min)));
    let r = add(&mut child);
    let seen = Rect::from_min_max(r.rect.min + over, eg::pos2(r.rect.max.x - end, r.rect.max.y - over.y));
    ui.allocate_rect(seen, Sense::hover());
    let ppp = ui.ctx().pixels_per_point();
    ui.ctx().accesskit_node_builder(r.id, |n| n.set_bounds(accesskit::Rect { x0: (seen.min.x * ppp) as f64, y0: (seen.min.y * ppp) as f64, x1: (seen.max.x * ppp) as f64, y1: (seen.max.y * ppp) as f64 }));
    r
}
fn icon_button(ui: &mut Ui, props: &Props, kids: &[Node]) -> Drawn {
    // an icon the font draws, and no text beside it: else it is a text button
    let Some(Ok(sym)) = first_icon(kids) else { return Some(button(ui, props, kids)) };
    let (shown, name) = button_parts(props, kids);
    if !shown.is_empty() { return Some(button(ui, props, kids)); }
    let enabled = !flag(props, "disabled");
    // MUI's IconButton: a round button its padding (8, or its style's) around a 24-point icon, the icon in
    // rgba(0,0,0,.54) (.26 disabled), a faint circle under the pointer; @mui/icons-material's plain exports are the
    // filled faces (DeleteOutlined and the other suffixed names are not)
    let style = prop(props, "style").cloned().unwrap_or(V::Undef);
    let size = text(props, "size");
    let base = match size.as_str() { "small" => 5.0, "large" => 12.0, _ => 8.0 };
    let pad = match property(&style, &s("padding")) { Ok(V::Num(x)) => x as f32, Ok(V::Str(x)) => x.trim_end_matches("px").trim().parse().unwrap_or(base), _ => base };
    // the icon's own fontSize: small 20, large 35, inherit the button's (18 small, 28 large, 24), else 24
    let glyph = match first_icon_size(kids).as_str() { "small" => 20.0, "large" => 35.0, "inherit" => match size.as_str() { "small" => 18.0, "large" => 28.0, _ => 24.0 }, _ => 24.0 };
    let filled = first_icon_name(kids).map(|n| !["Outlined", "Rounded", "Sharp", "TwoTone"].iter().any(|x| n.ends_with(x))).unwrap_or(false);
    let side = glyph + 2.0 * (pad + first_icon_margin(kids));
    let (rect, r) = ui.allocate_exact_size(eg::vec2(side, side), if enabled { Sense::click() } else { Sense::hover() });
    if enabled && (r.hovered() || r.is_pointer_button_down_on()) { ui.painter().circle_filled(rect.center(), side / 2.0, eg::Color32::from_black_alpha(10)); }
    // its color: default the action grey, inherit the text's colour, a palette colour its main shade
    let tint = if !enabled { eg::Color32::from_black_alpha(66) } else { match text(props, "color").as_str() {
        "inherit" => eg::Color32::from_black_alpha(222), "primary" => eg::Color32::from_rgb(0x19, 0x76, 0xd2), "secondary" => eg::Color32::from_rgb(0x9c, 0x27, 0xb0),
        "error" => eg::Color32::from_rgb(0xd3, 0x2f, 0x2f), "success" => eg::Color32::from_rgb(0x2e, 0x7d, 0x32), "info" => eg::Color32::from_rgb(0x02, 0x88, 0xd1), "warning" => eg::Color32::from_rgb(0xed, 0x6c, 0x02),
        _ => eg::Color32::from_black_alpha(138) } };
    let _ = filled;
    paint_mui_icon(ui.painter(), Rect::from_center_size(rect.center(), eg::vec2(glyph, glyph)), &first_icon_name(kids).unwrap_or_default(), &sym, tint);
    r.widget_info(|| WidgetInfo::labeled(eg::WidgetType::Button, enabled, name.as_str()));
    ui.ctx().accesskit_node_builder(r.id, |n| if name.is_empty() { n.clear_label() } else { n.set_label(name.clone()) });
    if r.clicked() && enabled { if let Err(e) = fire(props, "onClick", event(vec![])) { return Some(Err(e)); } }
    Some(Ok(Some(r)))
}
fn fab(ui: &mut Ui, props: &Props, kids: &[Node]) -> Result<Option<Response>, V> {
    let (shown, name) = button_parts(props, kids);
    let enabled = !flag(props, "disabled");
    let mut f = match text(props, "color").as_str() { "secondary" => m3::MaterialFab::secondary(), "default" | "inherit" => m3::MaterialFab::surface(), _ => m3::MaterialFab::primary() };
    match first_icon(kids) { Some(Ok(s)) => f = f.icon(s.as_str()), Some(Err(g)) if !g.is_empty() => f = f.text(g), _ => {} }
    if !shown.is_empty() { f = f.text(shown); }
    let r = ui.add(f.label(name.clone()).enabled(enabled));
    ui.ctx().accesskit_node_builder(r.id, |n| if name.is_empty() { n.clear_label() } else { n.set_label(name.clone()) });
    if r.clicked() && enabled { fire(props, "onClick", event(vec![]))?; }
    Ok(Some(r))
}

// ---- checkbox, radio, switch ------------------------------------------------------------------------------------------
// one widget with its label beside it (clicking the label toggles it); `label` stands for its own text when given
fn check(ui: &mut Ui, props: &Props, kids: &[Node], label: Option<String>) -> Result<Option<Response>, V> {
    let kind = text(props, "kind");
    let label = label.unwrap_or_else(|| { let t = text_of(kids); if t.is_empty() { text(props, "aria-label") } else { t } });
    let enabled = !flag(props, "disabled");
    let was = flag(props, "checked");
    let mut on = was;
    // a row 40 high (a switch's 32-point track, a 40-point check or radio state layer), the 48-point target overhanging;
    // a check or radio's target also overhangs its start by 14 so its 18-20 point box sits at the row's start, as
    // Material Web's md-checkbox and md-radio do (their state layer spills outside the box)
    let over_x = if kind == "switch" { 0.0 } else { 14.0 };
    if kind == "switch" {
        let r = mui_switch(ui, &mut on, &label, enabled, text(props, "size") == "small");
        check_validity(ui, &r, props, was);
        if on != was { fire(props, "onChange", control_event(props, vec![("checked", V::Bool(on)), ("type", s("checkbox")), ("value", prop(props, "value").cloned().unwrap_or(s("on")))]))?; }
        return Ok(Some(r));
    }
    // Material UI's checkbox and radio rows are 42 high (a 24-point icon in 9 of padding): one point above and below
    // the 40-point row
    ui.add_space(1.0);
    let r = touch_target(ui, eg::vec2(over_x, 4.0), 0.0, |ui| match kind.as_str() {
        "radio" => { let mut sel = if on { Some(true) } else { None }; let r = ui.add(m3::MaterialRadio::new(&mut sel, true, label.as_str()).enabled(enabled)); on = sel == Some(true); r }
        "switch" => ui.add(m3::MaterialSwitch::new(&mut on).text(label.as_str()).enabled(enabled)),
        _ => ui.add(m3::MaterialCheckbox::new(&mut on, label.as_str()).indeterminate(flag(props, "indeterminate")).enabled(enabled)),
    });
    ui.add_space(1.0);
    check_validity(ui, &r, props, was);
    if on != was { fire(props, "onChange", control_event(props, vec![("checked", V::Bool(on)), ("type", s(if kind == "radio" { "radio" } else { "checkbox" })), ("value", prop(props, "value").cloned().unwrap_or(s("on")))]))?; }
    Ok(Some(r))
}
// Material UI's Switch beside its label (FormControlLabel): a 34x14 track (26x10 small) round at the ends, black at
// .38 off and the primary colour at .5 on, a 20-point thumb (16 small) white off and primary on with elevation 1's
// shadow, in a 58x38 box (40x24 small) that overhangs the label's start by 11 (FormControlLabel's margin-left -11);
// the label in body1 after it, centred on the box
fn mui_switch(ui: &mut Ui, on: &mut bool, label: &str, enabled: bool, small: bool) -> Response {
    let (bw, bh, tw, th, d): (f32, f32, f32, f32, f32) = if small { (40.0, 24.0, 26.0, 10.0, 16.0) } else { (58.0, 38.0, 34.0, 14.0, 20.0) };
    let ink = eg::Color32::from_black_alpha(222);
    let over: f32 = if label.is_empty() { 0.0 } else { 11.0 };
    // the label wraps in the room left beside the box, as FormControlLabel's text wraps in its container (a long label
    // never runs past the panel's edge), the box centred on its lines
    let room = (ui.available_width() - (bw - over)).max(bw);
    let galley = ui.fonts_mut(|f| f.layout(label.to_owned(), eg::FontId::proportional(16.0), if enabled { ink } else { eg::Color32::from_black_alpha(97) }, room));
    let size = eg::vec2(bw - over + galley.size().x, bh.max(galley.size().y));
    let (rect, mut r) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    if r.clicked() && enabled { *on = !*on; r.mark_changed(); }
    let selected = *on;
    let name = label.to_owned();
    r.widget_info(move || { let mut i = WidgetInfo::labeled(eg::Role::Switch, enabled, name.clone()); i.selected = Some(selected); i });
    let box_min = eg::pos2(rect.left() - over, rect.center().y - bh / 2.0);
    let track = Rect::from_center_size(box_min + eg::vec2(bw / 2.0, bh / 2.0), eg::vec2(tw, th));
    let primary = eg::Color32::from_rgb(0x19, 0x76, 0xd2);
    let p = ui.painter();
    let track_c = if selected { primary.gamma_multiply(0.5) } else { eg::Color32::from_black_alpha(97) };
    p.rect_filled(track, th / 2.0, if enabled { track_c } else { eg::Color32::from_black_alpha(31) });
    let t = ui.ctx().animate_bool(r.id.with("ao-switch"), selected);
    let pad = (bh - d) / 2.0;
    let cx = box_min.x + pad + d / 2.0 + t * (bw - 2.0 * pad - d);
    let c = eg::pos2(cx, box_min.y + bh / 2.0);
    if enabled && r.hovered() { p.circle_filled(c, d / 2.0 + pad, if selected { primary.gamma_multiply(0.04) } else { eg::Color32::from_black_alpha(10) }); }
    p.circle_filled(c + eg::vec2(0.0, 1.0), d / 2.0 + 0.5, eg::Color32::from_black_alpha(40));
    p.circle_filled(c, d / 2.0, if selected && enabled { primary } else if enabled { eg::Color32::WHITE } else { eg::Color32::from_gray(245) });
    p.galley(eg::pos2(box_min.x + bw, rect.center().y - galley.size().y / 2.0), galley, ink);
    r
}
// FormControlLabel: its control drawn with the label as its own text, by the control's own look
fn control_label(ui: &mut Ui, props: &Props, kids: &[Node]) -> Drawn {
    let name = kids.iter().filter(|k| find(std::slice::from_ref(*k), "ao-check").is_none()).map(|k| text_of(std::slice::from_ref(k))).collect::<String>();
    let label = required_mark(&name, flag(props, "required"));
    let Some(Node::Tag { props: cp, kids: ck, .. }) = find(kids, "ao-check") else { return None };
    let mut cp = cp.clone();
    if flag(props, "disabled") { cp.push(("disabled".into(), V::Bool(true))); }
    let place = text(props, "labelPlacement");
    let r = if text(&cp, "data-draw").starts_with("Material") && matches!(place.as_str(), "start" | "top" | "bottom") {
        // labelPlacement: the label before the control (start), above it or below it, the control drawn bare and named
        // by the label as one widget is
        // (in Body Large on the surface's text colour, as the control's own label beside it is drawn)
        let side = |ui: &mut Ui| { ui.label(eg::RichText::new(label.as_str()).size(16.0).color(m3::MaterialTheme::of(ui.ctx()).color(m3::ColorRole::OnSurface))); };
        let mut bare = |ui: &mut Ui| { let r = check(ui, &cp, ck, Some(String::new())); if let Ok(Some(r)) = &r { said_without_mark(ui, r.id, &name); } r };
        // (centred across each other, as FormControlLabel's flex row-reverse / column-reverse with align-items center:
        // beside it, the label on the control's 40-point row; above or under it, both centred on the wider one)
        let label_w = ui.fonts_mut(|f| f.layout_no_wrap(label.clone(), eg::FontId::proportional(16.0), eg::Color32::WHITE).size().x);
        let control_w = if text(&cp, "kind") == "switch" { 58.0 } else { 40.0 };
        let w = label_w.max(control_w);
        match place.as_str() {
            "start" => ui.allocate_ui_with_layout(eg::vec2(ui.available_width(), 40.0), eg::Layout::left_to_right(eg::Align::Center), |ui| { ui.set_min_height(40.0); side(ui); ui.add_space(8.0); bare(ui) }).inner,
            "top" => ui.allocate_ui_with_layout(eg::vec2(w, 0.0), eg::Layout::top_down(eg::Align::Center), |ui| { ui.set_width(w); side(ui); bare(ui) }).inner,
            _ => ui.allocate_ui_with_layout(eg::vec2(w, 0.0), eg::Layout::top_down(eg::Align::Center), |ui| { ui.set_width(w); let r = bare(ui); side(ui); r }).inner,
        }
    } else if text(&cp, "data-draw").starts_with("Material") { check(ui, &cp, ck, Some(label)) } else { draw_check(ui, &cp, ck, Some(label)) };
    Some(r.map(|r| { if flag(props, "required") { if let Some(r) = &r { said_without_mark(ui, r.id, &name); } } r }))
}
// a control shown with its label's required mark, named without it (Material UI's asterisk is aria-hidden)
fn said_without_mark(ui: &Ui, id: Id, name: &str) { let name = name.to_owned(); ui.ctx().accesskit_node_builder(id, |n| n.set_label(name)); }

// ---- text fields ------------------------------------------------------------------------------------------------------
/// what a labelled text field shows: the one shape text_field() draws
pub struct FieldSpec {
    pub label: String, pub helper: String, pub placeholder: String,
    pub required: bool, pub error: bool, pub disabled: bool, pub read_only: bool, pub password: bool,
    pub multiline: bool, pub rows: usize, pub outlined: bool, pub width: Option<f32>, pub max_length: Option<usize>,
    pub prefix: String, pub suffix: String, pub leading_icon: Option<String>, pub trailing_icon: Option<String>,
    // Material UI's size small: a 40-point box (the default is 56)
    pub small: bool,
}
/// a labelled text field over `value`: egui-material3's MaterialInput (floating label, supporting or error text).
/// The one place a text field is drawn: rust/egui-ao-material's AoTextField (MaterialInput with egui-rtl's
/// right-to-left text and the design system's metrics) slots in here, with the same spec in and response out.
pub fn text_field(ui: &mut Ui, value: &mut String, spec: &FieldSpec) -> Response {
    if spec.small && !spec.multiline && spec.outlined && spec.prefix.is_empty() && spec.suffix.is_empty() && spec.leading_icon.is_none() && spec.trailing_icon.is_none() { return small_field(ui, value, spec); }
    let mut w = if spec.outlined { m3::MaterialInput::outlined(value) } else { m3::MaterialInput::filled(value) };
    if !spec.label.is_empty() { w = w.label(required_mark(&spec.label, spec.required)); }
    if !spec.helper.is_empty() { w = if spec.error { w.error_text(spec.helper.as_str()) } else { w.helper_text(spec.helper.as_str()) }; }
    if !spec.placeholder.is_empty() { w = w.placeholder(spec.placeholder.as_str()); }
    if !spec.prefix.is_empty() { w = w.prefix(spec.prefix.as_str()); }
    if !spec.suffix.is_empty() { w = w.suffix(spec.suffix.as_str()); }
    if let Some(i) = &spec.leading_icon { w = w.leading_icon(i.as_str()); }
    if let Some(i) = &spec.trailing_icon { w = w.trailing_icon(i.as_str()); }
    if let Some(x) = spec.width { w = w.width(x.min(ui.available_width())); }
    // a field with a maximum length stops typing there and counts what it holds (Material 3's character counter)
    // (Material UI shows no counter: the length is only enforced)
    if let Some(m) = spec.max_length { w = w.max_length(m); }
    // a text area can be dragged taller or shorter by the grip at its bottom end, a line (24px) at a time, as the
    // browser's resize handle does on Material Web's text area (never below its own rows)
    let grow_key = ui.next_auto_id().with("ao-textarea-grow");
    let grown = if spec.multiline { ui.data(|d| d.get_temp::<f32>(grow_key)).unwrap_or(0.0) } else { 0.0 };
    let rows = (spec.rows.max(1) as f32 + (grown / TEXTAREA_LINE).round()).max(spec.rows.max(1) as f32) as usize;
    let r = w.is_error(spec.error).enabled(!spec.disabled).readonly(spec.read_only).password(spec.password).multiline(spec.multiline).min_lines(rows).show(ui).response;
    // MUI's text areas have no resize grip (resize: none)
    let _ = (grow_key, grown, resize_grip as fn(&mut Ui, &Response, Id, f32, usize));
    r
}
// Material UI's small outlined TextField: a 40-point box (text 16px, padding 8.5 x 14), corners 4, a 1px border
// rgba(0,0,0,.23) (.87 under the pointer, 2px primary focused, error red); its label inside as a placeholder until the
// field holds text or is focused, then 12px on the border with a gap cut for it; helper text 12px under it, 14 in
fn small_field(ui: &mut Ui, value: &mut String, spec: &FieldSpec) -> Response {
    let width = spec.width.map(|w| w.min(ui.available_width())).unwrap_or(ui.available_width());
    let (rect, _) = ui.allocate_exact_size(eg::vec2(width, 40.0), Sense::hover());
    let id = ui.next_auto_id().with("ao-small-field");
    let edit = eg::TextEdit::singleline(value).id(id).frame(eg::Frame::NONE).font(eg::FontId::proportional(16.0))
        .text_color(if spec.disabled { eg::Color32::from_black_alpha(97) } else { eg::Color32::from_black_alpha(222) })
        .desired_width(width - 28.0).interactive(!spec.disabled && !spec.read_only).password(spec.password);
    let edit = if let Some(m) = spec.max_length { edit.char_limit(m) } else { edit };
    let inner = Rect::from_min_size(eg::pos2(rect.left() + 14.0, rect.center().y - 11.5), eg::vec2(width - 28.0, 23.0));
    let r = ui.put(inner, edit);
    let focused = r.has_focus();
    let hovered = ui.rect_contains_pointer(rect);
    if hovered && !spec.disabled && ui.input(|i| i.pointer.primary_clicked()) && !focused { r.request_focus(); }
    let primary = eg::Color32::from_rgb(0x19, 0x76, 0xd2);
    let red = eg::Color32::from_rgb(0xd3, 0x2f, 0x2f);
    let (stroke_w, stroke_c) = if spec.error { (if focused { 2.0 } else { 1.0 }, red) } else if focused { (2.0, primary) } else if hovered && !spec.disabled { (1.0, eg::Color32::from_black_alpha(222)) } else { (1.0, eg::Color32::from_black_alpha(59)) };
    let p = ui.painter();
    let label = required_mark(&spec.label, spec.required);
    let up = focused || !value.is_empty() || !spec.placeholder.is_empty();
    let label_c = if spec.error { red } else if focused { primary } else { eg::Color32::from_black_alpha(153) };
    // (one row inside the outline, cut with an ellipsis, as the label's text-overflow: ellipsis keeps it in the field)
    let lg = if label.is_empty() { None } else {
        let mut job = eg::text::LayoutJob::simple_singleline(label.clone(), eg::FontId::proportional(if up { 12.0 } else { 16.0 }), label_c);
        job.wrap = eg::text::TextWrapping { max_width: (rect.width() - 28.0).max(1.0), max_rows: 1, break_anywhere: true, overflow_character: Some('\u{2026}') };
        Some(ui.fonts_mut(|f| f.layout_job(job)))
    };
    p.rect_stroke(rect.shrink(stroke_w / 2.0), 4.0, eg::Stroke::new(stroke_w, stroke_c), eg::StrokeKind::Inside);
    if let Some(g) = lg {
        if up {
            let at = eg::pos2(rect.left() + 14.0, rect.top() - g.size().y / 2.0);
            p.rect_filled(Rect::from_min_size(at - eg::vec2(4.0, 0.0), g.size() + eg::vec2(8.0, 0.0)), 0.0, eg::Color32::WHITE);
            p.galley(at, g, label_c);
        } else { p.galley(eg::pos2(rect.left() + 14.0, rect.center().y - g.size().y / 2.0), g, label_c); }
    }
    if value.is_empty() && !spec.placeholder.is_empty() && up {
        p.text(inner.left_center(), eg::Align2::LEFT_CENTER, &spec.placeholder, eg::FontId::proportional(16.0), eg::Color32::from_black_alpha(107));
    }
    if !spec.helper.is_empty() {
        let (hr, _) = ui.allocate_exact_size(eg::vec2(width, 23.0), Sense::hover());
        ui.painter().text(eg::pos2(hr.left() + 14.0, hr.top() + 3.0), eg::Align2::LEFT_TOP, &spec.helper, eg::FontId::proportional(12.0), if spec.error { red } else { eg::Color32::from_black_alpha(153) });
    }
    let name = spec.label.clone();
    if !name.is_empty() { ui.ctx().accesskit_node_builder(r.id, |n| n.set_label(name.clone())); }
    let mut out = r; out.rect = rect; out
}
// a text area's line, Body Large's line height
const TEXTAREA_LINE: f32 = 24.0;
// the resize grip in a text area's bottom end corner (two short diagonal strokes, as the browser draws it): dragging
// it moves the area's height by whole lines, kept as the drag's total under `key`
fn resize_grip(ui: &mut Ui, field: &Response, key: Id, grown: f32, rows: usize) {
    // the container's corner (its supporting text, when it has some, sits under it: the corner is the field's 56+ box)
    let box_bottom = field.rect.top() + (32.0 + (rows as f32 + (grown / TEXTAREA_LINE).round().max(0.0)) * TEXTAREA_LINE).max(56.0);
    let corner = eg::pos2(field.rect.right() - 2.0, box_bottom.min(field.rect.bottom()) - 2.0);
    let rect = Rect::from_min_max(corner - eg::vec2(12.0, 12.0), corner);
    let r = ui.interact(rect, key.with("grip"), Sense::drag()).on_hover_cursor(eg::CursorIcon::ResizeVertical);
    let c = m3::MaterialTheme::of(ui.ctx()).color(m3::ColorRole::OnSurfaceVariant);
    for k in [4.0, 8.0] { ui.painter().line_segment([corner - eg::vec2(k, 1.0), corner - eg::vec2(1.0, k)], eg::Stroke::new(1.0, c)); }
    if r.dragged() {
        let next = (grown + r.drag_delta().y).max(0.0);
        ui.data_mut(|d| d.insert_temp(key, next));
        ui.ctx().request_repaint();
    }
}

// the control of a field: an input or textarea, maybe in a span with adornments beside it (their text, or an icon)
fn input_parts<'a>(tag: &str, props: &'a Props, kids: &'a [Node]) -> Option<(&'a Props, bool, String, String, Option<String>, Option<String>)> {
    if tag == "input" || tag == "textarea" { return Some((props, tag == "textarea", String::new(), String::new(), None, None)); }
    if tag != "span" { return None; }
    let at = kids.iter().position(|k| tag_is(k, "input") || tag_is(k, "textarea"))?;
    let Node::Tag { tag: t, props: ip, .. } = &kids[at] else { return None };
    let side = |part: &[Node]| -> Option<(String, Option<String>)> {
        // a control anywhere in an adornment (an InputAdornment's IconButton): not a decoration the widget can draw
        if holds_control(part) { return None; }
        Some((text_of(part), first_icon(part).and_then(|i| i.ok())))
    };
    let (prefix, lead) = side(&kids[..at])?;
    let (suffix, trail) = side(&kids[at + 1..])?;
    Some((ip, t == "textarea", prefix, suffix, lead, trail))
}
// a field's controls after its input (an InputAdornment's IconButton, as UI Schema's info button): drawn inside the
// field's box at its end, as the DOM's adornment sits; the input part as input_parts reads it without them
fn trailing_controls<'a>(tag: &str, kids: &'a [Node]) -> Option<(usize, &'a [Node])> {
    if tag != "span" { return None; }
    let at = kids.iter().position(|k| tag_is(k, "input") || tag_is(k, "textarea"))?;
    let after = &kids[at + 1..];
    (holds_control(after) && !holds_control(&kids[..at])).then_some((at + 1, after))
}
// a select with no field around it (a table's rows per page) is at least this wide (the Material 3 design's table pages)
const COMPACT_SELECT_MIN: f32 = 96.0;
// MUI's multiline TextField with no rows starts one line tall and grows with its text (TextareaAutosize)
const TEXTAREA_ROWS: usize = 1;
fn spec_for(field: &Props, input: &Props, multiline: bool, adorn: (String, String, Option<String>, Option<String>), label: String, helper: String) -> FieldSpec {
    let v = variant(field);
    let any = |k: &str| flag(field, k) || flag(input, k);
    FieldSpec {
        label, helper, placeholder: text(input, "placeholder"),
        required: any("required"), error: flag(field, "error") || text(input, "aria-invalid") == "true", disabled: any("disabled"), read_only: flag(input, "readOnly"),
        password: text(input, "type") == "password", multiline, rows: text(input, "rows").parse().unwrap_or(if multiline { TEXTAREA_ROWS } else { 1 }),
        outlined: v != "filled" && v != "standard", width: field_width(field), max_length: text(input, "maxLength").parse().ok(),
        prefix: adorn.0, suffix: adorn.1, leading_icon: adorn.2, trailing_icon: adorn.3,
        small: text(field, "size") == "small" || text(input, "size") == "small",
    }
}
// how wide a field is: the room when it is given fullWidth, else the table's field width (none: the room)
fn field_width(field: &Props) -> Option<f32> {
    let w = crate::adapters::mui_table::LOOK_FIELD_WIDTH;
    if flag(field, "fullWidth") || w <= 0.0 { None } else { Some(w) }
}
// draw a text field over the input element's value; its onChange hears the new text
fn input_widget(ui: &mut Ui, input: &Props, spec: &FieldSpec, label_node: Option<&Response>) -> Result<Response, V> {
    let before = text(input, "value");
    let mut t = before.clone();
    let r = text_field(ui, &mut t, spec);
    // text longer than the maximum that came from outside stays as it is (a browser limits only what a person types)
    if let Some(m) = spec.max_length { if before.chars().count() > m && t == before.chars().take(m).collect::<String>() { t = before.clone(); } }
    unname(ui, r.id, label_node);
    // a field with no label of its own: named by what its aria-labelledby points at, else its aria-label
    if label_node.is_none() { let by = squash_ws(&labelled_name(input)); if !by.is_empty() { ui.ctx().accesskit_node_builder(r.id, |n| n.set_label(by.clone())); } }
    // the field's box is its container (a click anywhere in it focuses the text), not the text line inside
    let (ppp, rect) = (ui.ctx().pixels_per_point(), r.rect);
    ui.ctx().accesskit_node_builder(r.id, |n| n.set_bounds(accesskit::Rect { x0: (rect.min.x * ppp) as f64, y0: (rect.min.y * ppp) as f64, x1: (rect.max.x * ppp) as f64, y1: (rect.max.y * ppp) as f64 }));
    if text(input, "type") == "number" { number_field(ui, r.id, input, &before); }
    // the character counter is part of what the field says about itself ("3 / 5", after its supporting text)
    if let Some(m) = spec.max_length.filter(|_| !facts::holds("TextField", "no-character-counter")) { note_counter(ui, r.id, format!("{} / {}", before.encode_utf16().count(), m)); }
    if t != before { fire(input, "onChange", control_event(input, vec![("value", s(&t)), ("type", s(&text(input, "type")))]))?; }
    Ok(r)
}
// a labelled field (ao-field: label, control, helper text): the control's widget draws the label and helper text; a field
// holding anything else (several controls, a radio group ...) is drawn with plain egui
fn field(ui: &mut Ui, props: &Props, kids: &[Node]) -> Drawn {
    if text(props, "component") == "fieldset" { return None; }
    let (mut label, mut helper, mut control) = (None, None, None);
    for k in kids {
        match k {
            Node::Tag { tag, kids, .. } if tag == "ao-label" && label.is_none() => label = Some(text_of(kids)),
            Node::Tag { tag, kids, .. } if tag == "ao-helper" && helper.is_none() => helper = Some(text_of(kids)),
            Node::Text(t) if t.trim().is_empty() => {}
            Node::Tag { .. } if control.is_none() => control = Some(k),
            _ => return None,
        }
    }
    let Some(Node::Tag { tag, props: cp, kids: ck }) = control else { return None };
    let (label, helper) = (label.unwrap_or_default(), helper.unwrap_or_default());
    let required = flag(props, "required");
    if tag == "ao-select" && flag(cp, "multiple") { return Some(multi_select(ui, props, cp, ck, &label, &helper)); }
    if tag == "ao-select" {
        // one MaterialSelect can't draw (a disabled option, renderValue's own text): egui's list in the same outlined field
        let mut tried = None;
        let drew = ui.scope(|ui| { tried = select(ui, cp, ck, Some((props, label.clone(), helper.clone()))); tried.is_some() }).inner;
        return if drew { tried } else { Some(multi_select(ui, props, cp, ck, &label, &helper)) };
    }
    if !text(cp, "data-draw").starts_with("Material") && tag != "span" { return None; }
    let trailing = trailing_controls(tag, ck);
    let ck = match trailing { Some((at, _)) => &ck[..at], None => ck };
    let (input, multiline, prefix, suffix, lead, trail) = input_parts(tag, cp, ck)?;
    let spec = spec_for(props, input, multiline, (prefix, suffix, lead, trail), label.clone(), helper.clone());
    Some(ui.vertical(|ui| {
        // the label a person reads, where MaterialInput floats it; the control named by it; the helper text below
        let shown_label = required_mark(&label, required);
        let label_node = if label.is_empty() { None } else { Some(announce_label(ui, label_at(ui, spec.outlined, &shown_label), &label, required)) };
        let r = input_widget(ui, input, &spec, label_node.as_ref())?;
        if let Some((_, part)) = trailing {
            // at the box's end, centred on its first line (Material's 48px icon button with 4px to the edge)
            let line = if multiline { r.rect.top() + 28.0 } else { r.rect.center().y };
            let at = Rect::from_center_size(eg::pos2(r.rect.right() - 28.0, line), eg::vec2(48.0, 48.0));
            ui.scope_builder(eg::UiBuilder::new().max_rect(at).layout(eg::Layout::centered_and_justified(eg::Direction::LeftToRight)), |ui| draw_nodes(ui, part)).inner?;
        }
        let help = if helper.is_empty() { None } else { Some(announce_text(ui, helper_at(ui, r.rect, &helper), "helper", &helper)) };
        announce_field(ui, &r, required, if spec.error { Some(helper.as_str()) } else { None }, (!helper.is_empty()).then_some(helper.as_str()), if spec.error { help.as_ref().map(|h| h.id) } else { None });
        Ok(Some(r))
    }).inner)
}
// an input with no field around it (Input, OutlinedInput ... alone): MaterialInput with no label
fn bare_input(ui: &mut Ui, tag: &str, props: &Props, kids: &[Node]) -> Drawn {
    let (input, multiline, prefix, suffix, lead, trail) = input_parts(tag, props, kids)?;
    let spec = spec_for(props, input, multiline, (prefix, suffix, lead, trail), String::new(), String::new());
    Some(input_widget(ui, input, &spec, None).map(|r| {
        ui.ctx().accesskit_node_builder(r.id, |n| { if spec.required { n.set_required(); } if spec.error { n.set_invalid(accesskit::Invalid::True); } });
        Some(r)
    }))
}

// a multiple select (MaterialSelect picks one): egui's list of options in Material 3's outlined field, 56 high and as
// wide as the room, the label inside while nothing is chosen and on the outline once something is, the helper below
fn multi_select(ui: &mut Ui, field: &Props, cp: &Props, ck: &[Node], label: &str, helper: &str) -> Result<Option<Response>, V> {
    let required = flag(field, "required");
    // (nothing chosen: no value, an empty list, or the empty string a single select holds before a pick)
    let empty = matches!(prop(cp, "value"), None | Some(V::Undef) | Some(V::Null)) || matches!(prop(cp, "value"), Some(V::Arr(a)) if a.borrow().is_empty()) || matches!(prop(cp, "value"), Some(V::Str(x)) if x.is_empty());
    ui.vertical(|ui| {
        let outline = if flag(field, "error") { ui.visuals().error_fg_color } else { m3::MaterialTheme::of(ui.ctx()).color(m3::ColorRole::Outline) };
        let r = ui.scope(|ui| {
            let w = ui.available_width();
            ui.spacing_mut().interact_size.y = 56.0;
            ui.spacing_mut().combo_width = w;
            ui.spacing_mut().button_padding.x = 16.0;
            let ws = &mut ui.visuals_mut().widgets;
            for v in [&mut ws.inactive, &mut ws.hovered, &mut ws.active, &mut ws.open] {
                v.bg_fill = eg::Color32::TRANSPARENT; v.weak_bg_fill = eg::Color32::TRANSPARENT;
                v.bg_stroke = eg::Stroke::new(1.0, outline); v.corner_radius = eg::CornerRadius::same(4); v.expansion = 0.0;
            }
            crate::adapters::egui::draw_select(ui, cp, ck)
        }).inner?;
        let shown_label = required_mark(label, required);
        let label_node = if label.is_empty() { None } else if let Some(r) = &r {
            let font = eg::FontId::proportional(if empty { 16.0 } else { 12.0 });
            let at = if empty { eg::pos2(r.rect.left() + 16.0, r.rect.center().y) } else { eg::pos2(r.rect.left() + 12.0, r.rect.top()) };
            // the label in the field label's role colour (on-surface-variant), as MaterialSelect and Material Web draw it
            let tone = m3::MaterialTheme::of(ui.ctx()).color(if flag(field, "error") { m3::ColorRole::Error } else { m3::ColorRole::OnSurfaceVariant });
            let galley = ui.painter().layout_no_wrap(shown_label.clone(), font, tone);
            let rect = Rect::from_min_size(at - eg::vec2(0.0, galley.size().y / 2.0), galley.size()).expand2(eg::vec2(4.0, 0.0));
            if !empty { ui.painter().rect_filled(rect, 0.0, ui.visuals().panel_fill); }
            ui.painter().galley(rect.min + eg::vec2(4.0, 0.0), galley, tone);
            Some(announce_label(ui, rect, label, required))
        } else { None };
        if let Some(c) = &r {
            if let Some(l) = &label_node { c.clone().labelled_by(l.id); }
            let help = if helper.is_empty() { None } else { Some(announce_text(ui, helper_at(ui, c.rect, helper), "helper", helper)) };
            if help.is_some() { ui.add_space(20.0); }
            let error = flag(field, "error");
            announce_field(ui, c, required, if error { Some(helper) } else { None }, (!helper.is_empty()).then_some(helper), if error { help.as_ref().map(|h| h.id) } else { None });
        }
        Ok(r)
    }).inner
}
// the name the shown text of a select gives where the look's facts say a select is labelled by its label and its shown
// text (named-by-label-and-shown-text): the shown text's own aria-label, else the text itself; None where they don't
// say so, the shown text has no id, or it names nothing
fn shown_text_name(props: &Props, shown: &str) -> Option<String> {
    if !facts::holds("SelectInput", "named-by-label-and-shown-text") || text(props, "display-id").is_empty() { return None; }
    let own = text(props, "aria-label");
    let part = if own.trim().is_empty() { shown.to_owned() } else { own };
    (!part.trim().is_empty()).then_some(part)
}
fn squash_ws(t: &str) -> String { t.split_whitespace().collect::<Vec<_>>().join(" ") }
// ---- select -----------------------------------------------------------------------------------------------------------
// a select over raw values: MaterialSelect over the options' indices; a pick fires onChange with the option's own
// value. A multiple select, one showing renderValue's text or with a disabled option is drawn with plain egui (MaterialSelect
// picks one, shows the option's text and has no disabled options). `field`: the field around it (its props, label, helper)
fn select(ui: &mut Ui, props: &Props, kids: &[Node], field: Option<(&Props, String, String)>) -> Drawn {
    if flag(props, "multiple") { return None; }
    let mut opts = vec![]; all(kids, "ao-option", &mut opts);
    let options: Vec<(V, String)> = opts.iter().filter_map(|o| if let Node::Tag { props, kids, .. } = o { Some((prop(props, "value").cloned().unwrap_or(V::Undef), text_of(kids), flag(props, "disabled"))) } else { None })
        .map(|(v, t, off)| if off { None } else { Some((v, t)) }).collect::<Option<Vec<_>>>()?;
    let value = prop(props, "value").cloned().unwrap_or(V::Undef);
    // the chosen option; with no value none is, when Material UI's fact says so (adapters/mui_facts.rs)
    let none = matches!(&value, V::Undef | V::Null) || matches!(&value, V::Str(x) if x.is_empty());
    let was = if none && facts::holds("MenuItem", "selected-by-value") { None } else { options.iter().position(|(v, _)| same_option(&value, v)) };
    // renderValue's text: MaterialSelect shows the chosen option's text, so only a select showing just that (UI Schema's
    // translated option label) is drawn by it
    if let Some(Node::Tag { kids: dk, .. }) = find(kids, "ao-display") {
        let chosen = was.map(|i| options[i].1.clone()).unwrap_or_default();
        if squash_ws(&text_of(dk)) != squash_ws(&chosen) { return None; }
    }
    if field.is_none() { return Some(bare_select(ui, props, &options, was)); }
    let mut picked = was;
    let (fp, label, helper) = match &field { Some((fp, l, h)) => (Some(*fp), l.clone(), h.clone()), None => (None, String::new(), String::new()) };
    let fflag = |k: &str| fp.map(|f| flag(f, k)).unwrap_or(false);
    let (required, error, enabled) = (fflag("required"), fflag("error"), !(flag(props, "disabled") || fflag("disabled")));
    let outlined = { let v = fp.map(variant).unwrap_or_default(); let v = if v.is_empty() { variant(props) } else { v }; v != "filled" && v != "standard" };
    Some(ui.vertical(|ui| {
        let shown_label = required_mark(&label, required);
        let label_node = if label.is_empty() { None } else { Some(announce_label(ui, label_at(ui, outlined, &shown_label), &label, required)) };
        // an assistive technology's click opens the menu as a pointer's does: asked last frame, the menu opens now
        let opener = ui.make_persistent_id("ao-m3-select-open");
        if let Some(fid) = ui.data_mut(|d| { let f = d.get_temp::<Id>(opener); d.remove::<Id>(opener); f }) {
            ui.memory_mut(|m| m.request_focus(fid));
            ui.input_mut(|i| i.events.push(eg::Event::Key { key: eg::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: eg::Modifiers::NONE }));
        }
        // (the option highlighted on open is given as selected only where the look's facts don't say otherwise:
        // Material UI's highlight is focus only; read by our egui-material3 patch select-highlighted-option)
        let selects = !facts::holds("MenuItem", "highlight-not-selected");
        ui.ctx().data_mut(|d| d.insert_temp(Id::new("ao-select-highlight-selects"), selects));
        let mut w = m3::MaterialSelect::new(&mut picked);
        if let Some(x) = fp.and_then(field_width) { w = w.width(x.min(ui.available_width())); }
        // a select with no field around it (a table's rows-per-page): compact (32 high) and as wide as its longest
        // option and the arrow, as Material UI's and Material Web's compact selects are
        if fp.is_none() { let font = eg::FontId::proportional(16.0); let most = options.iter().map(|(_, t)| ui.painter().layout_no_wrap(t.clone(), font.clone(), eg::Color32::WHITE).size().x).fold(0.0, f32::max); w = w.width((most + 64.0).max(COMPACT_SELECT_MIN)).compact(true); }
        let mut w = w.variant(if outlined { m3::SelectVariant::Outlined } else { m3::SelectVariant::Filled }).enabled(enabled).required(required);
        for (i, (_, t)) in options.iter().enumerate() { w = w.option(i, t.as_str()); }
        if !label.is_empty() { w = w.label(required_mark(&label, required)); }
        if !helper.is_empty() { w = if error { w.error_text(helper.as_str()) } else { w.helper_text(helper.as_str()) }; }
        let r = ui.add(w);
        let asked = ui.input(|i| i.events.iter().any(|e| matches!(e, eg::Event::AccessKitActionRequest(q) if q.action == accesskit::Action::Click && q.target_node == r.id.accesskit_id())));
        if asked { ui.data_mut(|d| d.insert_temp(opener, r.id)); ui.ctx().request_repaint(); }
        unname(ui, r.id, label_node.as_ref());
        // a select with no field label: named by what its aria-labelledby (else aria-label) points at
        if label.is_empty() { let by = labelled_name(props); if !by.trim().is_empty() { ui.ctx().accesskit_node_builder(r.id, |n| n.set_label(squash_ws(&by))); } }
        // the open menu is the list box of the select's options, named by the select's label (its area's node)
        let menu = r.id.with("menu");
        if ui.ctx().has_accesskit_node(menu) {
            // Material UI's select menu is a modal popover: the page is hidden while it is open (adapters/overlay.rs)
            crate::adapters::overlay::modal_open();
            // (named by the label element where the look's facts say so: its text as shown, required mark included)
            let name = if facts::holds("SelectInput", "listbox-named-by-label") { shown_label.clone() } else { label.clone() };
            ui.ctx().accesskit_node_builder(menu, |n| { n.set_role(accesskit::Role::ListBox); if !name.is_empty() { n.set_label(name); } });
        }
        let shown = was.and_then(|i| options.get(i)).map(|(_, t)| t.clone()).unwrap_or_default();
        // a select whose shown text has an id is labelled by its label and that text, where the look's facts
        // say so: the name a screen reader hears is both ("Country Eu")
        if let Some(part) = shown_text_name(props, &shown).filter(|_| !label.is_empty()) {
            let both = squash_ws(&format!("{label} {part}"));
            ui.ctx().accesskit_node_builder(r.id, |n| { n.clear_labelled_by(); n.set_label(both); });
        }
        ui.ctx().accesskit_node_builder(r.id, |n| { n.set_value(shown.clone()); if error { n.set_invalid(accesskit::Invalid::True); } if !enabled { n.set_disabled(); } });
        if !helper.is_empty() { let below = Rect::from_min_size(r.rect.min, eg::vec2(r.rect.width(), 56.0)); announce_text(ui, helper_at(ui, below, &helper), "helper", &helper); }
        if picked != was { if let Some((v, _)) = picked.and_then(|i| options.get(i)) { fire(props, "onChange", control_event(props, vec![("value", v.clone())]))?; } }
        Ok(Some(r))
    }).inner)
}

// a select with no field around it (TablePagination's rows per page): Material UI's standard select with no line, the
// chosen option's text at 14px, 8 before it and 24 after it for the drop-down arrow (ArrowDropDown at 24, .54 black),
// 24 high; pressed, a menu of the options below it. A combo box named by its aria-labelledby, its value the shown text.
fn bare_select(ui: &mut Ui, props: &Props, options: &[(V, String)], was: Option<usize>) -> Result<Option<Response>, V> {
    let enabled = !flag(props, "disabled");
    let shown = was.and_then(|i| options.get(i)).map(|(_, t)| t.clone()).unwrap_or_default();
    let color = if enabled { eg::Color32::from_black_alpha(222) } else { eg::Color32::from_black_alpha(97) };
    let g = ui.fonts_mut(|f| f.layout_no_wrap(shown.clone(), eg::FontId::proportional(14.0), color));
    // Material UI's Select is outlined unless its variant says otherwise (TablePagination's is standard): 16px text,
    // 14 left and 32 right (the arrow) inside a 1px border of rgba(0,0,0,.23) with 4px corners, as wide as the chosen
    // value; 40 high when small (8.5 above and below a 23px line), 56 when medium. Standard: the text and arrow alone.
    let outlined = { let v = variant(props); v.is_empty() || v == "outlined" };
    let g = if outlined { ui.fonts_mut(|f| f.layout_no_wrap(shown.clone(), eg::FontId::proportional(16.0), if enabled { color } else { eg::Color32::from_black_alpha(97) })) } else { g };
    let size = if outlined { eg::vec2(g.size().x.max(16.0) + 14.0 + 32.0, if text(props, "size") == "small" { 40.0 } else { 56.0 }) } else { eg::vec2(g.size().x + 32.0, 24.0) };
    let (rect, r) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let p = ui.painter();
    if outlined {
        let border = if !enabled { eg::Color32::from_black_alpha(66) } else if r.hovered() { eg::Color32::from_black_alpha(222) } else { eg::Color32::from_black_alpha(59) };
        p.rect_stroke(rect.shrink(0.5), 4.0, eg::Stroke::new(1.0, border), eg::StrokeKind::Middle);
    }
    p.galley(eg::pos2(rect.left() + if outlined { 14.0 } else { 8.0 }, rect.center().y - g.size().y / 2.0), g, color);
    let arrow = Rect::from_center_size(eg::pos2(rect.right() - if outlined { 19.0 } else { 12.0 }, rect.center().y), eg::vec2(24.0, 24.0));
    paint_mui_icon(p, arrow, "ArrowDropDown", "arrow_drop_down", eg::Color32::from_black_alpha(if enabled { 138 } else { 66 }));
    let mut picked = was;
    let menu = eg::Popup::menu(&r).show(|ui| {
        ui.set_min_width(rect.width() + 16.0);
        for (i, (_, t)) in options.iter().enumerate() {
            if ui.add(eg::Button::selectable(picked == Some(i), eg::RichText::new(t).size(16.0)).min_size(eg::vec2(ui.available_width(), 36.0))).clicked() { picked = Some(i); ui.close(); }
        }
    });
    // (a modal menu, as Material UI's select menu is: the page is hidden while it is open)
    if let Some(m) = &menu { crate::adapters::overlay::modal_open(); ui.ctx().accesskit_node_builder(m.response.id, |n| n.set_role(accesskit::Role::ListBox)); }
    let by = squash_ws(&labelled_name(props));
    let by = match shown_text_name(props, &shown) { Some(part) if !by.is_empty() => squash_ws(&format!("{by} {part}")), _ => by };
    let open = menu.is_some();
    ui.ctx().accesskit_node_builder(r.id, |n| { n.set_role(accesskit::Role::ComboBox); if !by.trim().is_empty() { n.set_label(by.clone()); } n.set_value(shown.clone()); n.set_expanded(open); if !enabled { n.set_disabled(); } });
    if picked != was { if let Some((v, _)) = picked.and_then(|i| options.get(i)) { fire(props, "onChange", control_event(props, vec![("value", v.clone())]))?; } }
    Ok(Some(r))
}

// ---- slider, chip, tooltip --------------------------------------------------------------------------------------------
// Material UI's Slider: one 4-point rail across the room (the colour at .38), the track the colour between the lowest
// thumb (the start, for one thumb) and the highest, a 20-point round thumb per value (16 small) in the colour, marks as
// 2-point dots (white on the track, the colour at .38 off it) with their labels 14px under the rail, and with
// valueLabelDisplay "on" each value in a grey bubble over its thumb. 30 high (13 above and under the rail), 20 more
// when marks have labels. A thumb is dragged, or the nearest one jumps where the rail is pressed; a focused thumb moves
// by a step with the arrow keys (Home and End: the bounds). Each thumb is a slider to a screen reader, named as before.
fn slider(ui: &mut Ui, props: &Props) -> Result<Option<Response>, V> {
    let num = |k: &str, d: f64| match prop(props, k) { Some(V::Num(x)) => *x, _ => d };
    let (min, max, name, enabled) = (num("min", 0.0), num("max", 100.0), labelled_name(props), !flag(props, "disabled"));
    let (values, said, many) = slider_thumbs(props);
    let step = match prop(props, "step") { Some(V::Num(st)) if *st > 0.0 => Some(*st), _ => None };
    let small = text(props, "size") == "small";
    let main = match text(props, "color").as_str() { "secondary" => eg::Color32::from_rgb(0x9c, 0x27, 0xb0), _ => eg::Color32::from_rgb(0x19, 0x76, 0xd2) };
    let main = if enabled { main } else { eg::Color32::from_gray(0xbd) };
    // the marks: true = one per step; an array of {value, label?}
    let marks: Vec<(f64, String)> = match prop(props, "marks") {
        Some(V::Bool(true)) => match step { Some(st) if (max - min) / st <= 200.0 => { let mut v = vec![]; let mut x = min; while x <= max + 1e-9 { v.push((x, String::new())); x += st; } v } _ => vec![] },
        Some(V::Arr(xs)) => xs.borrow().iter().map(|m| (match property(m, &s("value")) { Ok(V::Num(x)) => x, _ => 0.0 }, match property(m, &s("label")) { Ok(V::Undef) | Ok(V::Null) | Err(_) => String::new(), Ok(l) => to_str(&l).unwrap_or_default() })).collect(),
        _ => vec![],
    };
    let labelled = marks.iter().any(|(_, l)| !l.is_empty());
    let width = ui.available_width();
    let (rect, rail_r) = ui.allocate_exact_size(eg::vec2(width, 30.0 + if labelled { 20.0 } else { 0.0 }), if enabled { Sense::click_and_drag() } else { Sense::hover() });
    let cy = rect.top() + 15.0;
    let (x0, x1) = (rect.left(), rect.right());
    let span = (max - min).max(f64::EPSILON);
    let to_x = |v: f64| x0 + ((v - min) / span).clamp(0.0, 1.0) as f32 * (x1 - x0);
    let snap = |v: f64| { let v = v.clamp(min, max); match step { Some(st) => (min + ((v - min) / st).round() * st).clamp(min, max), None => v } };
    let from_x = |x: f32| snap(min + ((x - x0) / (x1 - x0).max(1.0)) as f64 * span);
    let ids: Vec<Id> = (0..values.len()).map(|i| rail_r.id.with(("thumb", i))).collect();
    let d = if small { 16.0 } else { 20.0 };
    // which thumb a press on the rail moves: the nearest (the one being dragged keeps the pointer)
    let held = rail_r.id.with("held");
    let mut next = values.clone();
    let mut moved: Option<usize> = None;
    let mut thumbs = vec![];
    for (i, v) in values.iter().enumerate() {
        let c = eg::pos2(to_x(*v), cy);
        let r = ui.interact(Rect::from_center_size(c, eg::vec2(d + 8.0, d + 8.0)), ids[i], if enabled { Sense::click_and_drag() } else { Sense::hover() });
        thumbs.push(r);
    }
    if enabled {
        let pointer = ui.input(|inp| inp.pointer.interact_pos());
        let pressed_on = thumbs.iter().position(|r| r.drag_started() || r.is_pointer_button_down_on() && r.dragged());
        if let Some(i) = pressed_on { ui.data_mut(|dd| dd.insert_temp(held, i)); }
        if rail_r.drag_started() || rail_r.clicked() {
            if let Some(p) = pointer { let i = values.iter().enumerate().min_by(|a, b| (to_x(*a.1) - p.x).abs().partial_cmp(&(to_x(*b.1) - p.x).abs()).unwrap()).map(|(i, _)| i).unwrap_or(0); ui.data_mut(|dd| dd.insert_temp(held, i)); }
        }
        let down = ui.input(|inp| inp.pointer.primary_down());
        let held_i: Option<usize> = ui.data(|dd| dd.get_temp(held));
        if let (Some(i), Some(p)) = (held_i, pointer) {
            if down || rail_r.clicked() || thumbs[i].clicked() || thumbs[i].drag_stopped() || rail_r.drag_stopped() {
                let v = from_x(p.x); if (v - next[i]).abs() > 1e-12 { next[i] = v; moved = Some(i); }
                thumbs[i].request_focus();
            }
        }
        if !down { ui.data_mut(|dd| dd.remove::<usize>(held)); }
        // keys on the focused thumb
        for (i, r) in thumbs.iter().enumerate() {
            if !r.has_focus() { continue; }
            let st = step.unwrap_or(span / 100.0);
            let keys = ui.input(|inp| (inp.key_pressed(eg::Key::ArrowRight) || inp.key_pressed(eg::Key::ArrowUp), inp.key_pressed(eg::Key::ArrowLeft) || inp.key_pressed(eg::Key::ArrowDown), inp.key_pressed(eg::Key::Home), inp.key_pressed(eg::Key::End)));
            let v = if keys.0 { Some(next[i] + st) } else if keys.1 { Some(next[i] - st) } else if keys.2 { Some(min) } else if keys.3 { Some(max) } else { None };
            if let Some(v) = v { let v = snap(v); if (v - next[i]).abs() > 1e-12 { next[i] = v; moved = Some(i); } }
        }
    }
    // paint
    let p = ui.painter();
    p.rect_filled(Rect::from_min_max(eg::pos2(x0, cy - 2.0), eg::pos2(x1, cy + 2.0)), 2.0, main.gamma_multiply(0.38));
    let (lo, hi) = if values.len() > 1 { (to_x(next.iter().cloned().fold(f64::INFINITY, f64::min)), to_x(next.iter().cloned().fold(f64::NEG_INFINITY, f64::max))) } else { (x0, to_x(next[0])) };
    if text(props, "track") != "false" { p.rect_filled(Rect::from_min_max(eg::pos2(lo, cy - 2.0), eg::pos2(hi, cy + 2.0)), 2.0, main); }
    for (v, l) in &marks {
        let x = to_x(*v);
        let on = x >= lo - 0.5 && x <= hi + 0.5;
        p.circle_filled(eg::pos2(x, cy), 1.0, if on { eg::Color32::from_white_alpha(204) } else { main.gamma_multiply(0.38) });
        if !l.is_empty() { p.text(eg::pos2(x, cy + 15.0), eg::Align2::CENTER_TOP, l, eg::FontId::proportional(14.0), eg::Color32::from_black_alpha(153)); }
    }
    let on_label = text(props, "valueLabelDisplay") == "on";
    for (i, v) in next.iter().enumerate() {
        let c = eg::pos2(to_x(*v), cy);
        if enabled && (thumbs[i].hovered() || thumbs[i].has_focus() || thumbs[i].dragged()) { p.circle_filled(c, d / 2.0 + 8.0, main.gamma_multiply(0.16)); }
        p.circle_filled(c + eg::vec2(0.0, 1.0), d / 2.0 + 0.5, eg::Color32::from_black_alpha(30));
        p.circle_filled(c, d / 2.0, main);
        if on_label || (text(props, "valueLabelDisplay") == "auto" && (thumbs[i].hovered() || thumbs[i].dragged())) {
            let t = to_str(&n(*v)).unwrap_or_default();
            let g = ui.fonts_mut(|f| f.layout_no_wrap(t, eg::FontId::proportional(12.0), eg::Color32::WHITE));
            let b = Rect::from_center_size(eg::pos2(c.x, c.y - d / 2.0 - 24.0), eg::vec2(g.size().x + 16.0, 28.0));
            p.rect_filled(b, 4.0, eg::Color32::from_gray(0x75));
            p.add(eg::Shape::convex_polygon(vec![eg::pos2(c.x - 4.0, b.bottom()), eg::pos2(c.x + 4.0, b.bottom()), eg::pos2(c.x, b.bottom() + 4.0)], eg::Color32::from_gray(0x75), eg::Stroke::NONE));
            p.galley(b.center() - g.size() / 2.0, g, eg::Color32::WHITE);
        }
    }
    // the rail is not a control of its own: the thumbs are
    ui.ctx().accesskit_node_builder(rail_r.id, |nb| { nb.set_role(accesskit::Role::GenericContainer); nb.clear_label(); });
    for (i, r) in thumbs.iter().enumerate() {
        // a range's thumbs: named and bounded as Material UI's facts say (adapters/mui_facts.rs), else start/end
        // within each other
        let range = values.len() == 2 && many;
        let thumb_name = if range && !facts::holds("Slider", "thumbs-share-label") { format!("{} {}", if name.is_empty() { "Range" } else { name.as_str() }, if i == 0 { "start" } else { "end" }) } else { name.clone() };
        let bounds = if range && !facts::holds("Slider", "thumbs-whole-range") { if i == 0 { (min, values[1]) } else { (values[0], max) } } else { (min, max) };
        announce_range(ui, r.id, &thumb_name, values[i], bounds, &said[i]);
    }
    if let Some(i) = moved { slider_change(props, &values, many, i, next[i])?; }
    Ok(thumbs.into_iter().next())
}
#[allow(dead_code)]
fn slider_m3(ui: &mut Ui, props: &Props) -> Result<Option<Response>, V> {
    let num = |k: &str, d: f64| match prop(props, k) { Some(V::Num(x)) => *x, _ => d };
    let (min, max, name, enabled) = (num("min", 0.0), num("max", 100.0), labelled_name(props), !flag(props, "disabled"));
    let (values, said, many) = slider_thumbs(props);
    let step = match prop(props, "step") { Some(V::Num(st)) => Some(*st as f32), _ => None };
    let changed = |a: f32, b: f64| (a as f64 - b).abs() > f64::EPSILON * b.abs().max(1.0);
    // the widget's f32 as the number it shows (6.2, not 6.199999809265137)
    let wide = |a: f32| a.to_string().parse::<f64>().unwrap_or(a as f64);
    if values.len() == 2 && many {
        // a range: MaterialRangeSlider, its thumbs named "<label> start" and "<label> end", each moving between the
        // range's bound and the other thumb (as egui-material3 keeps them, and as Material 3's range slider says)
        let mut rv = m3::RangeValues::new(values[0] as f32, values[1] as f32);
        let mut w = m3::MaterialRangeSlider::new(&mut rv, min as f32..=max as f32).enabled(enabled);
        // (named for a screen reader below; Material's range slider shows no label or value beside its track)
        if let Some(st) = step { w = w.step(st); }
        let r = ui.add(w);
        // the track is not a control of its own: the thumbs are
        ui.ctx().accesskit_node_builder(r.id, |n| { n.set_role(accesskit::Role::GenericContainer); n.clear_label(); n.clear_numeric_value(); });
        for (i, (thumb, bounds)) in [("start_thumb", (min, values[1])), ("end_thumb", (values[0], max))].into_iter().enumerate() {
            announce_range(ui, r.id.with(thumb), &format!("{} {}", if name.is_empty() { "Range" } else { name.as_str() }, if i == 0 { "start" } else { "end" }), values[i], bounds, &said[i]);
        }
        if changed(rv.start, values[0]) { slider_change(props, &values, many, 0, wide(rv.start))?; } else if changed(rv.end, values[1]) { slider_change(props, &values, many, 1, wide(rv.end))?; }
        return Ok(Some(r));
    }
    // one MaterialSlider per thumb, each named by the slider's label and moving over the whole range
    let mut first = None;
    for (i, was) in values.iter().enumerate() {
        let mut x = *was as f32;
        let mut w = m3::MaterialSlider::new(&mut x, min as f32..=max as f32).enabled(enabled).show_value(false);
        if let Some(st) = step { w = w.step(st); }
        let r = ui.push_id(("thumb", i), |ui| ui.add(w)).inner;
        announce_range(ui, r.id, &name, *was, (min, max), &said[i]);
        if changed(x, *was) { slider_change(props, &values, many, i, wide(x))?; }
        first = first.or(Some(r));
    }
    Ok(first)
}
// Material UI's Chip: a pill 32 high (24 small), its label 13px; outlined: a 1px border and text in its colour (default:
// rgba(0,0,0,.87) text, #bdbdbd border), filled: its colour behind white text (default: rgba(0,0,0,.08) behind dark
// text); a pointer over a clickable one darkens it. A chip with a delete button is drawn by chip_m3 still.
fn chip(ui: &mut Ui, props: &Props, kids: &[Node]) -> Result<Option<Response>, V> {
    if matches!(prop(props, "onDelete"), Some(V::Func(_))) { return chip_m3(ui, props, kids); }
    let label = text_of(kids);
    let enabled = !flag(props, "disabled");
    let clickable = matches!(prop(props, "onClick"), Some(V::Func(_)));
    let small = text(props, "size") == "small";
    let outlined = text(props, "variant") == "outlined";
    let main = match text(props, "color").as_str() {
        "primary" => Some(eg::Color32::from_rgb(0x19, 0x76, 0xd2)), "secondary" => Some(eg::Color32::from_rgb(0x9c, 0x27, 0xb0)),
        "error" => Some(eg::Color32::from_rgb(0xd3, 0x2f, 0x2f)), "success" => Some(eg::Color32::from_rgb(0x2e, 0x7d, 0x32)),
        "info" => Some(eg::Color32::from_rgb(0x02, 0x88, 0xd1)), "warning" => Some(eg::Color32::from_rgb(0xed, 0x6c, 0x02)), _ => None,
    };
    let ink = eg::Color32::from_black_alpha(222);
    let (fg, bg, border) = match (outlined, main) {
        (true, Some(m)) => (m, eg::Color32::TRANSPARENT, m.gamma_multiply(0.7)),
        (true, None) => (ink, eg::Color32::TRANSPARENT, eg::Color32::from_gray(0xbd)),
        (false, Some(m)) => (eg::Color32::WHITE, m, eg::Color32::TRANSPARENT),
        (false, None) => (ink, eg::Color32::from_black_alpha(20), eg::Color32::TRANSPARENT),
    };
    let h = if small { 24.0 } else { 32.0 };
    let pad = if small { if outlined { 7.0 } else { 8.0 } } else if outlined { 11.0 } else { 12.0 };
    let galley = ui.fonts_mut(|f| f.layout_no_wrap(label.clone(), eg::FontId::proportional(13.0), fg));
    let (rect, r) = ui.allocate_exact_size(eg::vec2(galley.size().x + 2.0 * pad, h), if clickable && enabled { Sense::click() } else { Sense::hover() });
    let p = ui.painter();
    let shade = if clickable && enabled && r.hovered() { if outlined { main.unwrap_or(ink).gamma_multiply(0.04) } else { eg::Color32::from_black_alpha(20) } } else { eg::Color32::TRANSPARENT };
    p.rect_filled(rect, h / 2.0, bg);
    if shade != eg::Color32::TRANSPARENT { p.rect_filled(rect, h / 2.0, shade); }
    if border != eg::Color32::TRANSPARENT { p.rect_stroke(rect.shrink(0.5), h / 2.0, eg::Stroke::new(1.0, border), eg::StrokeKind::Inside); }
    p.galley(eg::pos2(rect.left() + pad, rect.center().y - galley.size().y / 2.0), galley, fg);
    let name = label.clone();
    if clickable { r.widget_info(move || WidgetInfo::labeled(eg::Role::Button, enabled, name.clone())); }
    else { r.widget_info(move || WidgetInfo::labeled(eg::Role::Label, enabled, name.clone())); }
    if r.clicked() { fire(props, "onClick", event(vec![]))?; }
    // chips side by side are 8 apart (UI Schema's chip rows set margin-right 8 or a gap)
    Ok(Some(r))
}
fn chip_m3(ui: &mut Ui, props: &Props, kids: &[Node]) -> Result<Option<Response>, V> {
    let label = text_of(kids);
    let enabled = !flag(props, "disabled");
    let deletable = matches!(prop(props, "onDelete"), Some(V::Func(_)));
    // a clickable chip Material UI fills (variant "filled", UI Schema's chosen option) shows Material 3's selected chip
    // look (an input chip's selected colours: secondary-container, no outline), as the JavaScript design shows it;
    // others are Material Web's flat outlined assist chip. Either stays a plain button (role set back below)
    let chosen = !deletable && matches!(prop(props, "onClick"), Some(V::Func(_))) && text(props, "variant") != "outlined";
    // (drawn as the same assist chip, so it keeps the assist chip's size, elevated with its container, text and shadow
    // roles set to the selected look while it draws, as the JavaScript design restyles Material Web's elevated chip)
    let mut c = if deletable { m3::MaterialChip::input(label.as_str()).removable(true) } else { m3::MaterialChip::assist(label.as_str()).elevated(chosen) };
    if let Some(Ok(s)) = first_icon(kids) { c = c.leading_icon(s); }
    // the outline in the outline role, as Material Web 2.5 draws its chips (--md-sys-color-outline); egui-material3
    // outlines a flat chip in outline-variant, so the chip is drawn with outline-variant set to the outline's colour
    // and the theme put back after it
    let theme = m3::MaterialTheme::of(ui.ctx());
    let mut chip_theme = (*theme).clone();
    chip_theme.colors.set(m3::ColorRole::OutlineVariant, theme.color(m3::ColorRole::Outline));
    if chosen {
        chip_theme.colors.set(m3::ColorRole::SurfaceContainerLow, theme.color(m3::ColorRole::SecondaryContainer));
        chip_theme.colors.set(m3::ColorRole::OnSurface, theme.color(m3::ColorRole::OnSecondaryContainer));
        chip_theme.colors.set(m3::ColorRole::Shadow, eg::Color32::TRANSPARENT);
    }
    m3::MaterialTheme::set(ui.ctx(), chip_theme);
    let cr = c.enabled(enabled).show(ui);
    m3::MaterialTheme::set(ui.ctx(), (*theme).clone());
    // a chip that does nothing when clicked is text, as the DOM's is (no role); the remove target shows no text (the
    // DOM's delete icon is an svg)
    if !matches!(prop(props, "onClick"), Some(V::Func(_))) && !deletable { ui.ctx().accesskit_node_builder(cr.response.id, |n| n.set_role(accesskit::Role::Label)); }
    if let Some(rm) = &cr.remove { ui.ctx().accesskit_node_builder(rm.id, |n| n.clear_label()); }
    if cr.clicked() && !cr.removed() { fire(props, "onClick", event(vec![]))?; }
    if cr.removed() { fire(props, "onDelete", event(vec![]))?; }
    Ok(Some(cr.response))
}
fn tooltip(ui: &mut Ui, kids: &[Node]) -> Result<Option<Response>, V> {
    let tip = find(kids, "ao-tip").map(|t| if let Node::Tag { kids, .. } = t { text_of(kids) } else { String::new() }).unwrap_or_default();
    let inner = ui.scope(|ui| draw_nodes(ui, kids));
    let r = inner.inner?;
    if !tip.is_empty() { m3::MaterialTooltip::new(tip).show_for(&inner.response); }
    Ok(r)
}

// ---- surfaces: dialog, card -------------------------------------------------------------------------------------------
// an open dialog: MaterialDialog with the first heading as its headline and the rest as its content; closing it
// (Escape, the scrim) calls onClose
fn dialog(ui: &mut Ui, props: &Props, kids: &[Node]) -> Result<Option<Response>, V> {
    let head = kids.iter().position(|k| tag_is(k, "h2"));
    let title = head.map(|i| text_of(std::slice::from_ref(&kids[i]))).unwrap_or_default();
    let rest: Vec<&Node> = kids.iter().enumerate().filter(|(i, _)| Some(*i) != head).map(|(_, k)| k).collect();
    let mut open = true;
    let mut out: Result<Option<Response>, V> = Ok(None);
    let id = ui.make_persistent_id("ao-m3-dialog");
    // a dialog is modal: the page is hidden while it is open (adapters/overlay.rs)
    crate::adapters::overlay::modal_open();
    m3::MaterialDialog::new(id, title.as_str(), &mut open).quick(true).content(|ui, _| {
        if !title.is_empty() { announce_text(ui, strip(ui, 1.0), "title", &title); }
        for (i, k) in rest.iter().enumerate() { if let Err(e) = ui.push_id(i, |ui| draw_node(ui, k)).inner { out = Err(e); } }
    }).show(ui.ctx());
    if !open { if let Some(f @ V::Func(_)) = prop(props, "onClose") { call(f, &[event(vec![]), s("backdropClick")])?; } }
    out
}
fn card(ui: &mut Ui, props: &Props, kids: &[Node]) -> Result<Option<Response>, V> {
    // MUI's Paper: corners 4 (theme.shape.borderRadius), white; outlined: a 1px divider border (rgba(0,0,0,.12)),
    // otherwise its elevation's shadow (1 unless given; 0: none); padding only as its style gives it
    let mut out: Result<Option<Response>, V> = Ok(None);
    let elevation = match prop(props, "elevation") { Some(V::Num(x)) => *x as f32, _ => 1.0 };
    let outlined = variant(props) == "outlined";
    let style = prop(props, "style").cloned().unwrap_or(V::Undef);
    let px = |k: &str| match property(&style, &s(k)) { Ok(V::Num(x)) => x as f32, Ok(V::Str(x)) => x.trim_end_matches("px").trim().parse().unwrap_or(0.0), _ => 0.0 };
    let pad = (px("padding").clamp(0.0, 127.0)) as i8;
    let mut frame = eg::Frame::NONE.fill(eg::Color32::WHITE).corner_radius(4).inner_margin(pad);
    if outlined { frame = frame.stroke(eg::Stroke::new(1.0, eg::Color32::from_black_alpha(31))); }
    else if elevation > 0.0 { frame = frame.shadow(eg::Shadow { offset: [0, 1], blur: (elevation * 3.0).min(24.0) as u8, spread: 0, color: eg::Color32::from_black_alpha(51) }); }
    // a Paper with display flex (and no column direction) lays its children out in a row, as the browser does
    let is = |k: &str, f: &dyn Fn(&str) -> bool| matches!(property(&style, &s(k)), Ok(V::Str(x)) if f(&x));
    let row = is("display", &|x| x == "flex") && !is("flexDirection", &|x| x.starts_with("column"));
    let r = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        out = if row { crate::adapters::egui::flex_row(ui, &[("alignItems".into(), property(&style, &s("alignItems")).unwrap_or(V::Undef))], kids) } else { ui.vertical(|ui| draw_nodes(ui, kids)).inner };
    }).response;
    // a surface, not a control: a group with no name of its own (the DOM's Paper says none)
    let g = ui.interact(r.rect, ui.id().with(("ao-paper", r.id)), Sense::hover());
    ui.ctx().accesskit_node_builder(g.id, |n| { n.set_role(accesskit::Role::Group); n.clear_label(); });
    out
}

// ---- list and table ---------------------------------------------------------------------------------------------------
// a node holding only text (spans, paragraphs, bold ...): no control, field, icon or other part
fn text_only(nodes: &[Node]) -> bool {
    nodes.iter().all(|n| match n { Node::Text(_) => true, Node::Tag { tag, kids, .. } => matches!(tag.as_str(), "span" | "p" | "strong" | "b" | "em" | "i" | "small" | "div") && text_only(kids) })
}
// the props of a list item's button (ListItemButton: role button, as the item or its one part), whose onClick is the
// item's click
fn item_button<'n>(props: &'n Props, kids: &'n [Node]) -> Option<&'n Props> {
    if text(props, "role") == "button" { return Some(props); }
    kids.iter().find_map(|k| match k { Node::Tag { props, kids, .. } if text(props, "data-draw") == "MaterialList" => item_button(props, kids), _ => None })
}
// List of text items: MaterialList, an item per ListItem or ListItemButton (its ListItemText's primary and secondary
// text); a ListItemButton's item is clickable (its onClick), selected and disabled as the button is
fn list(ui: &mut Ui, kids: &[Node]) -> Drawn {
    let items: Vec<&Node> = kids.iter().filter(|k| !matches!(k, Node::Text(t) if t.trim().is_empty())).collect();
    let mut rows = vec![];
    let mut buttons: Vec<Option<&Props>> = vec![];
    for it in &items {
        let Node::Tag { props, kids, .. } = it else { return None };
        if text(props, "data-draw") != "MaterialList" || !text_only(kids) { return None; }
        buttons.push(item_button(props, kids));
        // ListItemText renders div > span (primary) + p (secondary)
        let mut secondary = String::new();
        let mut parts = vec![]; all(kids, "span", &mut parts);
        let mut paras = vec![]; all(kids, "p", &mut paras);
        let primary = match parts.first() { Some(Node::Tag { kids, .. }) => text_of(kids), _ => text_of(kids) };
        if let Some(Node::Tag { kids, .. }) = paras.first() { secondary = text_of(kids); }
        rows.push((primary, secondary));
    }
    if rows.is_empty() { return None; }
    let list_id = ui.make_persistent_id("ao-m3-list");
    let hit: Vec<std::cell::Cell<bool>> = rows.iter().map(|_| std::cell::Cell::new(false)).collect();
    let live = |i: usize| buttons[i].filter(|b| !flag(b, "disabled"));
    let mut l = m3::MaterialList::new().id(list_id).fill_width(true);
    for (i, (p, sec)) in rows.iter().enumerate() {
        let mut item = m3::ListItem::new(p.as_str());
        if !sec.is_empty() { item = item.secondary_text(sec.as_str()); }
        if let Some(b) = buttons[i] { item = item.selected(flag(b, "selected")).enabled(!flag(b, "disabled")); }
        if live(i).is_some() { let h = &hit[i]; item = item.on_click(move || h.set(true)); }
        l = l.item(item);
    }
    let r = ui.add(l);
    // MaterialList names each item by its primary text alone and paints the secondary text: a label node per piece, in
    // the item's share of the list, reads both in order (the item, egui-material3's ListItem node, keeps its role)
    let h = r.rect.height() / rows.len() as f32;
    for (i, (p, sec)) in rows.iter().enumerate() {
        ui.ctx().accesskit_node_builder(list_id.with(("item", i)), |n| n.clear_label());
        let at = Rect::from_min_size(r.rect.left_top() + eg::vec2(0.0, h * i as f32), eg::vec2(r.rect.width(), h / 2.0));
        // a clickable item's text clicks it too (a screen reader's click lands on the text it reads)
        if !p.is_empty() { let t = announce_text(ui, at, ("p", i), p); if live(i).is_some() && t.interact(Sense::click()).clicked() { hit[i].set(true); } }
        if !sec.is_empty() { let t = announce_text(ui, at.translate(eg::vec2(0.0, h / 2.0)), ("s", i), sec); if live(i).is_some() && t.interact(Sense::click()).clicked() { hit[i].set(true); } }
    }
    for (i, h) in hit.iter().enumerate() { if h.get() { if let Some(b) = live(i) { if let Err(e) = fire(b, "onClick", event(vec![])) { return Some(Err(e)); } } } }
    Some(Ok(None))
}
// Table of text cells: MaterialDataTable, the head row as its columns and the other rows as its rows
fn table(ui: &mut Ui, kids: &[Node]) -> Drawn {
    let (mut head, mut body): (Vec<Vec<String>>, Vec<Vec<String>>) = (vec![], vec![]);
    let mut rows_of = |n: &Node, into_head: bool| -> Option<()> {
        let mut trs = vec![]; all(std::slice::from_ref(n), "tr", &mut trs);
        for tr in trs {
            let Node::Tag { kids, .. } = tr else { continue };
            let mut row = vec![];
            for c in kids { match c { Node::Tag { tag, kids, .. } if tag == "td" || tag == "th" => { if !text_only(kids) { return None; } row.push(text_of(kids)); } Node::Text(t) if t.trim().is_empty() => {} _ => return None } }
            if into_head { head.push(row); } else { body.push(row); }
        }
        Some(())
    };
    for k in kids { match k { Node::Tag { tag, .. } if tag == "thead" => rows_of(k, true)?, Node::Tag { tag, .. } if tag == "tbody" || tag == "tfoot" || tag == "tr" => rows_of(k, false)?, Node::Text(t) if t.trim().is_empty() => {}, _ => return None } }
    if head.len() > 1 { return None; }
    let columns = head.first().cloned().unwrap_or_default();
    let width = body.iter().map(|r| r.len()).chain([columns.len()]).max().unwrap_or(0);
    if width == 0 { return None; }
    // each column as wide as its widest text with the data table's 16 + 16 padding and its 24-point sort mark, the
    // columns widened in proportion to fill the width (as a table at 100% does)
    let font = eg::FontId::proportional(14.0);
    let measure = |t: &str| ui.painter().layout_no_wrap(t.to_owned(), font.clone(), eg::Color32::WHITE).size().x;
    let mut widths: Vec<f32> = (0..width).map(|c| columns.get(c).map(|t| measure(t)).into_iter().chain(body.iter().filter_map(|r| r.get(c).map(|t| measure(t)))).fold(0.0, f32::max) + 56.0).collect();
    let (sum, room) = (widths.iter().sum::<f32>(), ui.available_width());
    if sum > 0.0 && sum < room { for w in &mut widths { *w *= room / sum; } }
    let mut t = m3::MaterialDataTable::new().id(ui.make_persistent_id("ao-m3-table"));
    for c in 0..width { t = t.column(columns.get(c).cloned().unwrap_or_default(), widths[c], false); }
    for r in &body { let r = r.clone(); t = t.row(move |mut row| { for c in 0..width { row = row.cell(r.get(c).cloned().unwrap_or_default()); } row }); }
    let resp = ui.add(t);
    // MaterialDataTable paints its text: a label node per cell, head first, where its 56-point head and 52-point rows put it
    let x0 = resp.rect.left();
    let mut y = resp.rect.top();
    let cell = |ui: &mut Ui, row: &[String], y: f32, h: f32, r: usize| {
        let mut x = x0;
        for (c, w) in widths.iter().enumerate() { if let Some(t) = row.get(c).filter(|t| !t.is_empty()) { announce_text(ui, Rect::from_min_size(eg::pos2(x, y), eg::vec2(*w, h)), (r, c), t); } x += w; }
    };
    if !columns.is_empty() { cell(ui, &columns, y, 56.0, 0); y += 56.0; }
    for (i, r) in body.iter().enumerate() { cell(ui, r, y, 52.0, i + 1); y += 52.0; }
    Some(Ok(None))
}
