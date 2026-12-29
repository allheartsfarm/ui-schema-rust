// The page layer shown in egui: any page a translated library builds (adapters/page.rs + page_dom.rs) is painted into
// an egui Ui from its laid-out boxes, in the browser's paint order, and egui's input is raised on it as the browser
// raises it (adapters/page_input.rs). Nothing here knows a library: it answers the concepts element.* and box.* (what is
// drawn where) and pointer.*, key.* (input) for an egui target.
// What is painted: backgrounds, borders (each side its own width and colour), rounded corners, opacity (multiplied down
// the tree), overflow clipping, text in the element's colour and size (wrapped as laid out, centred in its line
// height), ::before/::after content, and SVG shapes (path, rect, circle, ellipse, line, polyline, polygon) filled and
// stroked, rasterised with the non-zero or even-odd rule into a texture per svg. Fonts: text is measured with egui's
// own fonts (EguiFonts), so the layout matches what is painted. One CSS px is one egui point.
use crate::adapters::page::{other, Boxes, Fonts, Kind, Page};
use crate::adapters::page_dom::{self as dom, with_page};
use crate::adapters::page_input;
use crate::adapters::style::{Computed, Len, Rgba};
use egui::{Color32, CornerRadius, Pos2, Rect, Stroke, StrokeKind, Vec2};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

// ---- fonts ----------------------------------------------------------------------------------------------------------
/// text measured with the egui context's fonts (proportional, or monospace when the font family names a monospace one)
pub struct EguiFonts { pub ctx: egui::Context }
fn font_of(c: &Computed) -> egui::FontId {
    let fam = other(c, "font-family").unwrap_or_default().to_ascii_lowercase();
    let family = if fam.contains("mono") || fam.contains("courier") || fam.contains("consolas") { egui::FontFamily::Monospace } else { egui::FontFamily::Proportional };
    egui::FontId::new(c.font_size as f32, family)
}
fn job(text: &str, c: &Computed, max_width: Option<f64>, colour: Color32) -> egui::text::LayoutJob {
    let mut j = egui::text::LayoutJob::single_section(text.to_string(), egui::TextFormat { font_id: font_of(c), color: colour, line_height: c.line_height_px().map(|x| x as f32), extra_letter_spacing: c.letter_spacing.px().unwrap_or(0.0) as f32, ..Default::default() });
    j.wrap.max_width = match max_width { Some(w) if !nowrap(c) => w as f32 + 0.5, _ => f32::INFINITY };
    j
}
fn nowrap(c: &Computed) -> bool { matches!(c.white_space.as_str(), "nowrap" | "pre") }
impl Fonts for EguiFonts {
    fn measure(&self, text: &str, c: &Computed, max_width: Option<f64>) -> (f64, f64) {
        let g = self.ctx.fonts_mut(|f| f.layout_job(job(text, c, max_width, Color32::BLACK)));
        let lines = g.rows.iter().filter(|r| r.ends_with_newline || !r.glyphs.is_empty()).count().max(1) as f64;
        let h = c.line_height_px().or_else(|| normal_line_height(&self.ctx, c)).map(|lh| lh * lines).unwrap_or(g.size().y as f64);
        (g.size().x as f64, h)
    }
    fn content_height(&self, c: &Computed) -> f64 { self.ctx.fonts_mut(|f| f.row_height(&font_of(c))) as f64 }
}
/// measure the page's text with this context's fonts from now on (pages lay out again)
/// egui's fonts with no window yet (a script measuring text before the first frame): a context that has run one
/// empty pass, which is when egui builds its fonts
pub fn headless_fonts() -> Rc<dyn Fonts> {
    let ctx = egui::Context::default();
    // the font atlas it made goes nowhere (no painter): dropped on purpose
    ctx.run_ui(egui::RawInput::default(), |_| {}).textures_delta.clear();
    Rc::new(EguiFonts { ctx })
}
/// glyph coverage to alpha as fits the page's canvas: egui's light-mode curve (coverage as it is, as browsers blend
/// grey-scale text) on a light canvas, its dark-mode curve on a dark one. egui keeps one curve per context, set by its
/// visuals, which follow egui's own theme otherwise (dark by default, which thickens dark text on a light page)
fn text_coverage_for(ctx: &egui::Context, p: usize) {
    let light = with_page(p, |pg| {
        let bg = [pg.document_element(), pg.body()].into_iter().flatten().filter_map(|n| pg.computed_now(n)).map(|c| c.background).find(|b| b.a > 0.0);
        bg.map_or(true, |b| 0.2126 * b.r + 0.7152 * b.g + 0.0722 * b.b >= 128.0)
    });
    let want = if light { egui::epaint::FontColorTransferFunction::LIGHT_MODE_DEFAULT } else { egui::epaint::FontColorTransferFunction::DARK_MODE_DEFAULT };
    if ctx.global_style().visuals.text_options.color_transfer_function != want {
        ctx.global_style_mut(|st| st.visuals.text_options.color_transfer_function = want);
    }
}
/// line-height: normal as browsers compute it from the font's own metrics: its ascent, descent and line gap at the
/// font size, each rounded to whole px and added (Blink's rule; egui's own row height keeps fractions)
fn normal_line_height(ctx: &egui::Context, c: &Computed) -> Option<f64> {
    let family = font_of(c).family;
    let size = c.font_size as f32;
    let key = egui::Id::new(("ao-normal-line-height", format!("{family:?}"), size.to_bits()));
    if let Some(h) = ctx.data(|d| d.get_temp::<f64>(key)) { return Some(h); }
    let h = ctx.fonts_mut(|f| {
        let defs = f.definitions();
        let name = defs.families.get(&family)?.first()?;
        let data = defs.font_data.get(name)?;
        let font = skrifa::FontRef::from_index((*data.font).as_ref(), data.index).ok()?;
        use skrifa::MetadataProvider;
        let m = font.metrics(skrifa::instance::Size::new(size), skrifa::instance::LocationRef::default());
        Some((m.ascent.round() + (-m.descent).round() + m.leading.round()) as f64)
    })?;
    ctx.data_mut(|d| d.insert_temp(key, h));
    Some(h)
}
pub fn use_fonts(ctx: &egui::Context) { dom::set_fonts(Rc::new(EguiFonts { ctx: ctx.clone() })); }

// ---- painting -------------------------------------------------------------------------------------------------------
fn colour(c: Rgba, opacity: f64) -> Color32 {
    let [r, g, b, a] = c.bytes();
    Color32::from_rgba_unmultiplied(r, g, b, (a as f64 * opacity).round().clamp(0.0, 255.0) as u8)
}
fn len_px(l: &Len, basis: f64) -> f64 { match l { Len::Px(x) => *x, Len::Pct(p) => p / 100.0 * basis, _ => 0.0 } }
fn rect_of(o: Pos2, r: [f64; 4]) -> Rect { Rect::from_min_size(o + Vec2::new(r[0] as f32, r[1] as f32), Vec2::new(r[2] as f32, r[3] as f32)) }
/// an element's opacity times its ancestors'
fn opacity(pg: &Page, n: usize) -> f64 {
    let mut o = 1.0; let mut x = Some(n);
    while let Some(k) = x { if let Some(c) = pg.computed_now(k) { o *= c.opacity; } x = pg.nodes[k].parent; }
    o
}
fn radius_of(c: &Computed, b: &Boxes) -> CornerRadius {
    let m = b.border[2].min(b.border[3]) / 2.0;
    let r = |i: usize| len_px(&c.radius[i], b.border[2]).min(m).max(0.0).round().min(255.0) as u8;
    CornerRadius { nw: r(0), ne: r(1), se: r(2), sw: r(3) }
}
/// a list split at its top-level commas (not those inside rgba(...))
fn split_top(t: &str) -> Vec<String> {
    let (mut out, mut cur, mut depth) = (vec![], String::new(), 0i32);
    for ch in t.chars() { match ch { '(' => { depth += 1; cur.push(ch) } ')' => { depth -= 1; cur.push(ch) } ',' if depth == 0 => out.push(std::mem::take(&mut cur)), _ => cur.push(ch) } }
    out.push(cur);
    out.into_iter().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
}
/// one box-shadow (x y [blur [spread]] colour, either order) as egui's shadow
fn shadow_of(t: &str, current: crate::adapters::style::Rgba, op: f64) -> Option<egui::epaint::Shadow> {
    let mut lens = vec![];
    let mut col = None;
    let mut rest = t.trim();
    while !rest.is_empty() {
        let end = if let Some(i) = rest.find('(').filter(|i| rest[..*i].chars().all(|c| c.is_ascii_alphabetic())) { rest[i..].find(')').map(|j| i + j + 1).unwrap_or(rest.len()) } else { rest.find(char::is_whitespace).unwrap_or(rest.len()) };
        let tok = &rest[..end];
        if tok == "inset" { return None; }
        if let Some(v) = tok.strip_suffix("px").and_then(|x| x.parse::<f64>().ok()).or_else(|| (tok == "0").then_some(0.0)) { lens.push(v); }
        else if let Some(c) = crate::adapters::style::colour(tok, current) { col = Some(c); }
        rest = rest[end..].trim_start();
    }
    if lens.len() < 2 { return None; }
    let c = col.unwrap_or(current);
    let clamp8 = |x: f64| x.round().clamp(-128.0, 127.0) as i8;
    Some(egui::epaint::Shadow { offset: [clamp8(lens[0]), clamp8(lens[1])], blur: lens.get(2).copied().unwrap_or(0.0).round().clamp(0.0, 255.0) as u8, spread: lens.get(3).copied().unwrap_or(0.0).max(0.0).round().min(255.0) as u8, color: colour(c, op) })
}
fn paint_box(painter: &egui::Painter, o: Pos2, c: &Computed, b: &Boxes, op: f64) {
    let rect = rect_of(o, b.border);
    let cr = radius_of(c, b);
    // box-shadow: the first listed is on top, so they are painted last to first (inset ones are not drawn yet)
    if let Some(sh) = crate::adapters::page::other(c, "box-shadow").filter(|x| x != "none") {
        for one in split_top(&sh).into_iter().rev() {
            if let Some(shadow) = shadow_of(&one, c.color, op) { painter.add(shadow.as_shape(rect, cr)); }
        }
    }
    if c.background.a > 0.0 { painter.rect_filled(rect, cr, colour(c.background, op)); }
    let w = c.used_border();
    if w.iter().all(|x| *x <= 0.0) { return; }
    let same = (0..4).all(|i| w[i] == w[0] && c.border_colour(i) == c.border_colour(0));
    if same { painter.rect_stroke(rect, cr, Stroke::new(w[0] as f32, colour(c.border_colour(0), op)), StrokeKind::Inside); return; }
    // sides of their own: filled bands (corners belong to the top and bottom bands)
    let (x, y, bw, bh) = (rect.min.x, rect.min.y, rect.width(), rect.height());
    let bands = [Rect::from_min_size(Pos2::new(x, y), Vec2::new(bw, w[0] as f32)), Rect::from_min_size(Pos2::new(x + bw - w[1] as f32, y + w[0] as f32), Vec2::new(w[1] as f32, bh - (w[0] + w[2]) as f32)),
        Rect::from_min_size(Pos2::new(x, y + bh - w[2] as f32), Vec2::new(bw, w[2] as f32)), Rect::from_min_size(Pos2::new(x, y + w[0] as f32), Vec2::new(w[3] as f32, bh - (w[0] + w[2]) as f32))];
    for i in 0..4 { if w[i] > 0.0 { painter.rect_filled(bands[i], 0, colour(c.border_colour(i), op)); } }
}
fn shown_text(t: &str, c: &Computed) -> String {
    let t = if matches!(c.white_space.as_str(), "pre" | "pre-wrap" | "break-spaces") { t.to_string() } else { t.split_ascii_whitespace().collect::<Vec<_>>().join(" ") };
    match c.text_transform.as_str() { "uppercase" => t.to_uppercase(), "lowercase" => t.to_lowercase(), _ => t }
}
fn paint_text(painter: &egui::Painter, o: Pos2, text: &str, c: &Computed, r: [f64; 4], op: f64) {
    if text.is_empty() || c.visibility == "hidden" { return; }
    let g = painter.ctx().fonts_mut(|f| f.layout_job(job(text, c, Some(r[2]), colour(c.color, op))));
    // a line box centres the glyphs' row in its line height
    let row = g.rows.first().map(|r| r.rect().height() as f64).unwrap_or(0.0);
    let lh = c.line_height_px().unwrap_or(row);
    let dy = if c.line_height.ne(&crate::adapters::style::LineHeight::Normal) && g.rows.len() <= 1 { (lh - row) / 2.0 } else { 0.0 };
    painter.galley(o + Vec2::new(r[0] as f32, (r[1] + dy.max(0.0)) as f32), g, colour(c.color, op));
}

/// paint page `p` at `origin` (its viewport's top left) with this painter, clipped to its clip rect
pub fn paint(painter: &egui::Painter, p: usize, origin: Pos2) { paint_layers(painter, None, p, origin) }
/// the same, with the elements another UI draws into (portal containers) known: what paints after such a container and
/// outside it (a floating group, an overlay) goes to `over`, the layer above the drawn-in content, so it still covers it
fn paint_layers(painter: &egui::Painter, over: Option<&egui::Painter>, p: usize, origin: Pos2) {
    dom::layout(p);
    let hosts: Vec<usize> = if over.is_some() { PORTALS.with(|ps| ps.borrow().iter().filter(|x| x.0 == p).map(|x| x.1).collect()) } else { vec![] };
    with_page(p, |pg| {
        // the canvas: the root's background, else the body's (CSS propagates it), else white
        let bg = [pg.document_element(), pg.body()].into_iter().flatten().filter_map(|n| pg.computed_now(n)).map(|c| c.background).find(|b| b.a > 0.0).unwrap_or(Rgba { r: 255.0, g: 255.0, b: 255.0, a: 1.0 });
        painter.rect_filled(painter.clip_rect(), 0, colour(bg, 1.0));
        // positioned ::before/::after boxes paint after their element's descendants (they are positioned children of
        // it); they wait here until painting leaves the element's subtree
        let mut later: Vec<(usize, usize, egui::Rect, f64)> = vec![];
        let mut seen_host = false;
        let paint_generated = |painter: &egui::Painter, i: usize, clip: egui::Rect, op: f64| {
            let (_, _, gb, gc, text) = &pg.generated[i];
            let pt = painter.with_clip_rect(clip);
            if gc.visibility != "hidden" { paint_box(&pt, origin, gc, gb, op * gc.opacity); }
            let inner = [gb.border[0] + gb.borders[3] + gb.padding[3], gb.border[1] + gb.borders[0] + gb.padding[0], gb.border[2], gb.border[3]];
            paint_text(&pt, origin, &shown_text(text, gc), gc, inner, op * gc.opacity);
        };
        for n in pg.paint_order() {
            // after a drawn-in container, what lies outside every such container paints above the drawn-in content
            let inside_host = hosts.iter().any(|h| pg.contains(*h, n));
            let painter = match over { Some(o) if seen_host && !inside_host => o, _ => painter };
            if hosts.contains(&n) { seen_host = true; }
            while let Some(&(owner, i, clip, op)) = later.last() { if pg.contains(owner, n) { break; } later.pop(); paint_generated(painter, i, clip, op); }
            let (Some(c), Some(b)) = (pg.computed_now(n), pg.boxes_now(n)) else { continue };
            if pg.nodes[n].svg && pg.nodes[n].tag != "svg" { continue; }
            let op = opacity(pg, n);
            if op <= 0.0 { continue; }
            let clip = b.clip.map(|r| rect_of(origin, r).intersect(painter.clip_rect())).unwrap_or(painter.clip_rect());
            let pt = painter.with_clip_rect(clip);
            if c.visibility != "hidden" { paint_box(&pt, origin, c, &b, op); }
            if pg.nodes[n].svg { if c.visibility != "hidden" { paint_svg(&pt, pg, n, &b, origin, op); } continue; }
            for (i, g) in pg.generated.iter().enumerate() {
                if g.0 != n { continue; }
                if g.3.position == "static" { paint_generated(painter, i, clip, op); } else { later.push((n, i, clip, op)); }
            }
            // this element's own text runs (their clip is the element's content clip when it scrolls or hides overflow)
            let own_clip = if c.overflow_x != "visible" || c.overflow_y != "visible" { clip.intersect(rect_of(origin, [b.border[0] + b.borders[3], b.border[1] + b.borders[0], b.border[2] - b.borders[1] - b.borders[3], b.border[3] - b.borders[0] - b.borders[2]])) } else { clip };
            let tp = painter.with_clip_rect(own_clip);
            for (t, r) in &pg.text_boxes {
                if pg.nodes[*t].parent != Some(n) || pg.nodes[*t].kind != Kind::Text { continue; }
                paint_text(&tp, origin, &shown_text(&pg.nodes[*t].text, c), c, *r, op);
            }
        }
        let last = match over { Some(o) if seen_host => o, _ => painter };
        while let Some((_, i, clip, op)) = later.pop() { paint_generated(last, i, clip, op); }
    });
}

// ---- portals: another UI drawing into a page element ----------------------------------------------------------------
thread_local! {
    /// where each page was last shown: (page, its viewport's top left, its portal layer, its rect)
    static SHOWN: RefCell<Vec<(usize, Pos2, egui::LayerId, Rect)>> = const { RefCell::new(Vec::new()) };
    /// the page elements another UI has drawn into: (page, node)
    static PORTALS: RefCell<Vec<(usize, usize)>> = const { RefCell::new(Vec::new()) };
}
/// draw another UI's content (a portal's children: React's createPortal, Vue's Teleport ...) into a page element: in
/// the element's content box, clipped as the element's own content is, above the page and below whatever the page
/// paints over that element afterwards. None when `container` is not a shown page's element (the caller draws in place).
pub fn draw_portal<T>(ui: &mut egui::Ui, container: &crate::rt::V, draw: impl FnOnce(&mut egui::Ui) -> T) -> Option<T> {
    let (p, n) = dom::node_of(container)?;
    let (origin, layer, page_rect) = SHOWN.with(|sh| sh.borrow().iter().find(|x| x.0 == p).map(|x| (x.1, x.2, x.3)))?;
    dom::layout(p);
    let (b, clip, hides) = with_page(p, |pg| { let b = pg.boxes_now(n)?; let c = pg.computed_now(n)?; Some((b, b.clip, c.overflow_x != "visible" || c.overflow_y != "visible")) })?;
    PORTALS.with(|ps| { let mut ps = ps.borrow_mut(); if !ps.contains(&(p, n)) { ps.push((p, n)); } });
    let content = rect_of(origin, [b.border[0] + b.borders[3] + b.padding[3], b.border[1] + b.borders[0] + b.padding[0],
        b.border[2] - b.borders[1] - b.borders[3] - b.padding[1] - b.padding[3], b.border[3] - b.borders[0] - b.borders[2] - b.padding[0] - b.padding[2]]);
    let padding_box = rect_of(origin, [b.border[0] + b.borders[3], b.border[1] + b.borders[0], b.border[2] - b.borders[1] - b.borders[3], b.border[3] - b.borders[0] - b.borders[2]]);
    let clip = clip.map(|r| rect_of(origin, r)).unwrap_or(page_rect).intersect(page_rect);
    let clip = if hides { clip.intersect(padding_box) } else { clip };
    let r = ui.scope_builder(egui::UiBuilder::new().layer_id(layer).max_rect(content).id_salt(("ao-portal", p, n)), |ui| { ui.set_clip_rect(clip); draw(ui) });
    Some(r.inner)
}
/// the portal host for the React-to-egui drawing (adapters/egui.rs node.portal): a portal into a page element draws there
fn page_portal(ui: &mut egui::Ui, c: &crate::rt::V, kids: &[crate::adapters::react::Node]) -> Option<Result<Option<egui::Response>, crate::rt::V>> {
    draw_portal(ui, c, |ui| crate::adapters::egui::draw_nodes(ui, kids))
}
/// forget the drawn-in elements of a page (it was reset, or its window closed)
pub fn forget_portals(p: Option<usize>) { PORTALS.with(|ps| ps.borrow_mut().retain(|x| p.is_some_and(|p| x.0 != p))); SHOWN.with(|sh| sh.borrow_mut().retain(|x| p.is_some_and(|p| x.0 != p))); }

// ---- SVG ------------------------------------------------------------------------------------------------------------
/// the SVG rasters one egui context has loaded, by their shapes' hash
#[derive(Clone, Default)]
struct SvgTextures(HashMap<u64, egui::TextureHandle>);

/// one shape to fill: polygons in device px, its colour and rule
struct Fill { polys: Vec<Vec<(f64, f64)>>, colour: [u8; 4], even_odd: bool }

fn paint_svg(painter: &egui::Painter, pg: &Page, root: usize, b: &Boxes, origin: Pos2, op: f64) {
    let ppp = painter.ctx().pixels_per_point() as f64;
    let (w, h) = ((b.border[2] * ppp).ceil() as usize, (b.border[3] * ppp).ceil() as usize);
    if w == 0 || h == 0 || w * h > 4_000_000 { return; }
    let fills = svg_fills(pg, root, b, ppp);
    if fills.is_empty() { return; }
    let key = { use std::hash::{Hash, Hasher}; let mut s = std::collections::hash_map::DefaultHasher::new(); (w, h).hash(&mut s); for f in &fills { f.colour.hash(&mut s); f.even_odd.hash(&mut s); for poly in &f.polys { for (x, y) in poly { x.to_bits().hash(&mut s); y.to_bits().hash(&mut s); } } } s.finish() };
    // textures belong to one egui context (each window, each picture has its own), so the cache lives in its memory
    let ctx = painter.ctx().clone();
    let cache_id = egui::Id::new("ao-page-svg-textures");
    let cached = ctx.data(|d| d.get_temp::<SvgTextures>(cache_id)).and_then(|c| c.0.get(&key).cloned());
    let tex = cached.unwrap_or_else(|| {
        let img = raster(w, h, &fills);
        let handle = ctx.load_texture(format!("page-svg-{key:x}"), img, egui::TextureOptions::LINEAR);
        ctx.data_mut(|d| { let c = d.get_temp_mut_or_default::<SvgTextures>(cache_id); if c.0.len() > 512 { c.0.clear(); } c.0.insert(key, handle.clone()); });
        handle
    });
    let rect = Rect::from_min_size(origin + Vec2::new(b.border[0] as f32, b.border[1] as f32), Vec2::new(w as f32 / ppp as f32, h as f32 / ppp as f32));
    painter.image(tex.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::from_white_alpha((op * 255.0).round() as u8));
}

/// an svg's shapes as fills in its own device pixels (viewBox scaled to its box, as page.rs places their boxes)
fn svg_fills(pg: &Page, root: usize, b: &Boxes, ppp: f64) -> Vec<Fill> {
    let attr = |n: usize, k: &str| pg.nodes[n].attrs.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    let vb: Vec<f64> = attr(root, "viewBox").map(|v| v.split(|c: char| c == ',' || c.is_whitespace()).filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    let bw = b.border;
    let (ox, oy, k) = if vb.len() == 4 && vb[2] > 0.0 && vb[3] > 0.0 { let k = (bw[2] / vb[2]).min(bw[3] / vb[3]); ((bw[2] - vb[2] * k) / 2.0 - vb[0] * k, (bw[3] - vb[3] * k) / 2.0 - vb[1] * k, k) } else { (0.0, 0.0, 1.0) };
    let to_px = |(x, y): (f64, f64)| ((ox + x * k) * ppp, (oy + y * k) * ppp);
    let mut out = vec![];
    let mut stack = vec![root];
    let mut order = vec![];
    while let Some(n) = stack.pop() { order.push(n); for c in pg.nodes[n].children.iter().rev() { if pg.nodes[*c].kind == Kind::Element { stack.push(*c); } } }
    for n in order {
        let Some(c) = pg.computed_now(n) else { continue };
        if c.display == "none" || c.visibility == "hidden" { continue; }
        // presentation attribute, then the cascade (fill and stroke inherit)
        let prop = |name: &str| -> Option<String> { let mut x = Some(n); while let Some(e) = x { if let Some(v) = pg.computed_now(e).and_then(|c| other(c, name)) { return Some(v); } if let Some(v) = attr(e, name) { return Some(v); } if e == root { break; } x = pg.nodes[e].parent; } None };
        let paint_of = |v: Option<String>, default: Option<Rgba>| -> Option<Rgba> { match v.as_deref().map(str::trim) { None => default, Some("none") | Some("transparent") => None, Some("currentColor") | Some("currentcolor") => Some(c.color), Some(x) => crate::adapters::style::colour(x, c.color).or(default) } };
        let polys = shape_polys(pg, n, &attr);
        if polys.is_empty() { continue; }
        let num = |v: Option<String>, d: f64| v.and_then(|x| x.trim().trim_end_matches("px").parse::<f64>().ok()).unwrap_or(d);
        let alpha = num(prop("fill-opacity"), 1.0) * num(attr(n, "opacity"), 1.0);
        if let Some(f) = paint_of(prop("fill"), Some(Rgba::BLACK)) {
            let mut bytes = f.bytes(); bytes[3] = (bytes[3] as f64 * alpha).round() as u8;
            out.push(Fill { polys: polys.iter().map(|p| p.iter().map(|q| to_px(*q)).collect()).collect(), colour: bytes, even_odd: prop("fill-rule").as_deref() == Some("evenodd") });
        }
        if let Some(s) = paint_of(prop("stroke"), None) {
            let half = num(prop("stroke-width"), 1.0) * k * ppp / 2.0;
            let mut bytes = s.bytes(); bytes[3] = (bytes[3] as f64 * num(prop("stroke-opacity"), 1.0) * num(attr(n, "opacity"), 1.0)).round() as u8;
            let closed_shape = !matches!(pg.nodes[n].tag.as_str(), "line" | "polyline");
            let mut quads = vec![];
            for poly in &polys {
                let pts: Vec<(f64, f64)> = poly.iter().map(|q| to_px(*q)).collect();
                let segs = if closed_shape && pts.len() > 2 { pts.len() } else { pts.len().saturating_sub(1) };
                for i in 0..segs { quads.push(segment_quad(pts[i], pts[(i + 1) % pts.len()], half)); }
                for q in &pts { quads.push(disc(*q, half)); }
            }
            out.push(Fill { polys: quads, colour: bytes, even_odd: false });
        }
    }
    out
}
fn segment_quad(a: (f64, f64), b: (f64, f64), half: f64) -> Vec<(f64, f64)> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1); let l = (dx * dx + dy * dy).sqrt().max(1e-9);
    let (nx, ny) = (-dy / l * half, dx / l * half);
    vec![(a.0 + nx, a.1 + ny), (b.0 + nx, b.1 + ny), (b.0 - nx, b.1 - ny), (a.0 - nx, a.1 - ny)]
}
fn disc(c: (f64, f64), r: f64) -> Vec<(f64, f64)> { (0..12).map(|i| { let t = i as f64 * std::f64::consts::TAU / 12.0; (c.0 + r * t.cos(), c.1 + r * t.sin()) }).collect() }

/// a shape's outline as polygons in user units
fn shape_polys(pg: &Page, n: usize, attr: &dyn Fn(usize, &str) -> Option<String>) -> Vec<Vec<(f64, f64)>> {
    let a = |k: &str| attr(n, k).and_then(|v| v.trim().trim_end_matches("px").parse::<f64>().ok());
    let ellipse = |cx: f64, cy: f64, rx: f64, ry: f64| (0..48).map(|i| { let t = i as f64 * std::f64::consts::TAU / 48.0; (cx + rx * t.cos(), cy + ry * t.sin()) }).collect::<Vec<_>>();
    match pg.nodes[n].tag.as_str() {
        "path" => attr(n, "d").map(|d| path_polys(&d)).unwrap_or_default(),
        "rect" => { let (x, y) = (a("x").unwrap_or(0.0), a("y").unwrap_or(0.0)); let (Some(w), Some(h)) = (a("width"), a("height")) else { return vec![] }; vec![vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]] }
        "circle" => a("r").map(|r| vec![ellipse(a("cx").unwrap_or(0.0), a("cy").unwrap_or(0.0), r, r)]).unwrap_or_default(),
        "ellipse" => match (a("rx"), a("ry")) { (Some(rx), Some(ry)) => vec![ellipse(a("cx").unwrap_or(0.0), a("cy").unwrap_or(0.0), rx, ry)], _ => vec![] },
        "line" => vec![vec![(a("x1").unwrap_or(0.0), a("y1").unwrap_or(0.0)), (a("x2").unwrap_or(0.0), a("y2").unwrap_or(0.0))]],
        "polyline" | "polygon" => { let v: Vec<f64> = attr(n, "points").unwrap_or_default().split(|c: char| c == ',' || c.is_whitespace()).filter_map(|x| x.parse().ok()).collect(); vec![v.chunks(2).filter(|c| c.len() == 2).map(|c| (c[0], c[1])).collect()] }
        _ => vec![],
    }
}

/// SVG path data flattened into one polygon per subpath (curves and arcs in short straight steps)
pub fn path_polys(d: &str) -> Vec<Vec<(f64, f64)>> {
    let mut toks: Vec<String> = vec![];
    let mut cur = String::new();
    for ch in d.chars() {
        if ch.is_ascii_alphabetic() && ch != 'e' && ch != 'E' { if !cur.is_empty() { toks.push(std::mem::take(&mut cur)); } toks.push(ch.to_string()); }
        else if ch == ',' || ch.is_whitespace() { if !cur.is_empty() { toks.push(std::mem::take(&mut cur)); } }
        else if ch == '-' && !cur.is_empty() && !cur.ends_with(['e', 'E']) { toks.push(std::mem::take(&mut cur)); cur.push(ch); }
        else if ch == '.' && cur.contains('.') && !cur.contains(['e', 'E']) { toks.push(std::mem::take(&mut cur)); cur.push(ch); }
        else { cur.push(ch); }
    }
    if !cur.is_empty() { toks.push(cur); }
    let mut out: Vec<Vec<(f64, f64)>> = vec![];
    let mut poly: Vec<(f64, f64)> = vec![];
    let (mut x, mut y, mut sx, mut sy) = (0.0, 0.0, 0.0, 0.0);
    let mut last_ctrl: Option<(char, f64, f64)> = None;
    let mut i = 0; let mut cmd = 'M';
    let num = |i: &mut usize| -> Option<f64> { let v = toks.get(*i)?.parse::<f64>().ok()?; *i += 1; Some(v) };
    const STEPS: usize = 16;
    while i < toks.len() {
        if let Some(c) = toks[i].chars().next().filter(|c| c.is_ascii_alphabetic() && toks[i].len() == 1) { cmd = c; i += 1; if c == 'z' || c == 'Z' { if !poly.is_empty() { out.push(std::mem::take(&mut poly)); } x = sx; y = sy; last_ctrl = None; continue; } }
        let rel = cmd.is_ascii_lowercase();
        let (bx, by) = if rel { (x, y) } else { (0.0, 0.0) };
        let start = i;
        match cmd.to_ascii_uppercase() {
            'M' => { let (Some(a), Some(b)) = (num(&mut i), num(&mut i)) else { break }; if poly.len() > 1 { out.push(std::mem::take(&mut poly)); } poly.clear(); x = bx + a; y = by + b; sx = x; sy = y; poly.push((x, y)); cmd = if rel { 'l' } else { 'L' }; last_ctrl = None; }
            'L' => { let (Some(a), Some(b)) = (num(&mut i), num(&mut i)) else { break }; x = bx + a; y = by + b; poly.push((x, y)); last_ctrl = None; }
            'H' => { let Some(a) = num(&mut i) else { break }; x = if rel { x + a } else { a }; poly.push((x, y)); last_ctrl = None; }
            'V' => { let Some(a) = num(&mut i) else { break }; y = if rel { y + a } else { a }; poly.push((x, y)); last_ctrl = None; }
            'C' | 'S' => {
                let smooth = cmd.to_ascii_uppercase() == 'S';
                let (c1x, c1y) = if smooth { match last_ctrl { Some(('C', cx, cy)) => (2.0 * x - cx, 2.0 * y - cy), _ => (x, y) } } else { let (Some(a), Some(b)) = (num(&mut i), num(&mut i)) else { break }; (bx + a, by + b) };
                let (Some(a), Some(b), Some(c), Some(d)) = (num(&mut i), num(&mut i), num(&mut i), num(&mut i)) else { break };
                let (c2x, c2y, ex, ey) = (bx + a, by + b, bx + c, by + d);
                for s in 1..=STEPS { let t = s as f64 / STEPS as f64; let u = 1.0 - t; poly.push((u * u * u * x + 3.0 * u * u * t * c1x + 3.0 * u * t * t * c2x + t * t * t * ex, u * u * u * y + 3.0 * u * u * t * c1y + 3.0 * u * t * t * c2y + t * t * t * ey)); }
                last_ctrl = Some(('C', c2x, c2y)); x = ex; y = ey;
            }
            'Q' | 'T' => {
                let smooth = cmd.to_ascii_uppercase() == 'T';
                let (cx, cy) = if smooth { match last_ctrl { Some(('Q', qx, qy)) => (2.0 * x - qx, 2.0 * y - qy), _ => (x, y) } } else { let (Some(a), Some(b)) = (num(&mut i), num(&mut i)) else { break }; (bx + a, by + b) };
                let (Some(a), Some(b)) = (num(&mut i), num(&mut i)) else { break };
                let (ex, ey) = (bx + a, by + b);
                for s in 1..=STEPS { let t = s as f64 / STEPS as f64; let u = 1.0 - t; poly.push((u * u * x + 2.0 * u * t * cx + t * t * ex, u * u * y + 2.0 * u * t * cy + t * t * ey)); }
                last_ctrl = Some(('Q', cx, cy)); x = ex; y = ey;
            }
            'A' => {
                let (Some(rx), Some(ry), Some(rot), Some(large), Some(sweep), Some(a), Some(b)) = (num(&mut i), num(&mut i), num(&mut i), num(&mut i), num(&mut i), num(&mut i), num(&mut i)) else { break };
                let (ex, ey) = (bx + a, by + b);
                poly.extend(arc_points((x, y), (ex, ey), rx, ry, rot, large != 0.0, sweep != 0.0));
                x = ex; y = ey; last_ctrl = None;
            }
            _ => { i += 1; }
        }
        if i == start { i += 1; }
    }
    if poly.len() > 1 { out.push(poly); }
    out
}
/// an elliptical arc (SVG endpoint form) as points after the start
fn arc_points(p0: (f64, f64), p1: (f64, f64), rx: f64, ry: f64, rot_deg: f64, large: bool, sweep: bool) -> Vec<(f64, f64)> {
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    if rx == 0.0 || ry == 0.0 || p0 == p1 { return vec![p1]; }
    let phi = rot_deg.to_radians(); let (cs, sn) = (phi.cos(), phi.sin());
    let (dx, dy) = ((p0.0 - p1.0) / 2.0, (p0.1 - p1.1) / 2.0);
    let (x1, y1) = (cs * dx + sn * dy, -sn * dx + cs * dy);
    let l = x1 * x1 / (rx * rx) + y1 * y1 / (ry * ry);
    if l > 1.0 { rx *= l.sqrt(); ry *= l.sqrt(); }
    let num = (rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1).max(0.0);
    let mut co = (num / (rx * rx * y1 * y1 + ry * ry * x1 * x1)).sqrt();
    if large == sweep { co = -co; }
    let (cx1, cy1) = (co * rx * y1 / ry, -co * ry * x1 / rx);
    let (cx, cy) = (cs * cx1 - sn * cy1 + (p0.0 + p1.0) / 2.0, sn * cx1 + cs * cy1 + (p0.1 + p1.1) / 2.0);
    let ang = |ux: f64, uy: f64, vx: f64, vy: f64| { let a = (ux * vy - uy * vx).atan2(ux * vx + uy * vy); a };
    let t0 = ang(1.0, 0.0, (x1 - cx1) / rx, (y1 - cy1) / ry);
    let mut dt = ang((x1 - cx1) / rx, (y1 - cy1) / ry, (-x1 - cx1) / rx, (-y1 - cy1) / ry);
    if !sweep && dt > 0.0 { dt -= std::f64::consts::TAU; } else if sweep && dt < 0.0 { dt += std::f64::consts::TAU; }
    let steps = ((dt.abs() / (std::f64::consts::PI / 16.0)).ceil() as usize).max(2);
    (1..=steps).map(|s| { let t = t0 + dt * s as f64 / steps as f64; (cx + rx * t.cos() * cs - ry * t.sin() * sn, cy + rx * t.cos() * sn + ry * t.sin() * cs) }).collect()
}

/// fill polygons into an image: 4 x 4 samples a pixel, non-zero or even-odd winding
fn raster(w: usize, h: usize, fills: &[Fill]) -> egui::ColorImage {
    let mut px = vec![[0f32; 4]; w * h]; // premultiplied rgba 0-1
    const S: usize = 4;
    for f in fills {
        let mut cover = vec![0u8; w * h];
        let edges: Vec<((f64, f64), (f64, f64))> = f.polys.iter().flat_map(|p| (0..p.len()).map(move |i| (p[i], p[(i + 1) % p.len()]))).filter(|(a, b)| a.1 != b.1).collect();
        if edges.is_empty() { continue; }
        let mut xs: Vec<(f64, i32)> = vec![];
        for row in 0..h * S {
            let sy = (row as f64 + 0.5) / S as f64;
            xs.clear();
            for (a, b) in &edges { let (lo, hi) = if a.1 < b.1 { (a, b) } else { (b, a) }; if sy >= lo.1 && sy < hi.1 { let t = (sy - a.1) / (b.1 - a.1); xs.push((a.0 + t * (b.0 - a.0), if b.1 > a.1 { 1 } else { -1 })); } }
            if xs.is_empty() { continue; }
            xs.sort_by(|p, q| p.0.partial_cmp(&q.0).unwrap_or(std::cmp::Ordering::Equal));
            let mut wind = 0; let y = row / S;
            for k in 0..xs.len() {
                wind += xs[k].1;
                let inside = if f.even_odd { (k + 1) % 2 == 1 } else { wind != 0 };
                if !inside || k + 1 >= xs.len() { continue; }
                let (x0, x1) = (xs[k].0 * S as f64, xs[k + 1].0 * S as f64);
                let (s0, s1) = ((x0 - 0.5).ceil().max(0.0) as usize, ((x1 - 0.5).ceil().max(0.0) as usize).min(w * S));
                for sx in s0..s1 { let i = y * w + sx / S; cover[i] = cover[i].saturating_add(1); }
            }
        }
        let [r, g, b, a] = f.colour.map(|c| c as f32 / 255.0);
        for (i, c) in cover.iter().enumerate() {
            if *c == 0 { continue; }
            let k = a * (*c as f32 / (S * S) as f32).min(1.0);
            let d = &mut px[i];
            *d = [r * k + d[0] * (1.0 - k), g * k + d[1] * (1.0 - k), b * k + d[2] * (1.0 - k), k + d[3] * (1.0 - k)];
        }
    }
    let pixels = px.iter().map(|p| Color32::from_rgba_premultiplied((p[0] * 255.0).round() as u8, (p[1] * 255.0).round() as u8, (p[2] * 255.0).round() as u8, (p[3] * 255.0).round() as u8)).collect();
    egui::ColorImage { size: [w, h], source_size: Vec2::new(w as f32, h as f32), pixels }
}

// ---- input ----------------------------------------------------------------------------------------------------------
/// egui's key name as KeyboardEvent.key names it
fn key_name(k: egui::Key, shift: bool) -> String {
    let n = k.name();
    match n { "Space" => " ".into(), _ if n.len() == 1 => if shift { n.to_string() } else { n.to_lowercase() }, _ => n.to_string() }
}
/// raise this frame's egui input on page `p`, whose viewport's top left is at `origin`: pointer moves, presses and
/// releases and the wheel while `pointer` (the pointer is over this page and nothing above it, or the page holds it: a
/// press or drag began here), and keys while `keys` (the page has keyboard focus)
pub fn input(ctx: &egui::Context, p: usize, origin: Pos2, pointer: bool, keys: bool) -> Result<(), crate::rt::V> {
    let events = ctx.input(|i| i.events.clone());
    let at = |pos: Pos2| ((pos.x - origin.x) as f64, (pos.y - origin.y) as f64);
    if !pointer { page_input::pointer_leave(p)?; }
    for e in events {
        let is_pointer = matches!(e, egui::Event::PointerMoved(_) | egui::Event::PointerButton { .. } | egui::Event::MouseWheel { .. } | egui::Event::PointerGone);
        if is_pointer && !pointer { continue; }
        match e {
            egui::Event::PointerMoved(pos) => { let (x, y) = at(pos); page_input::pointer_move(p, x, y)?; }
            egui::Event::PointerButton { pos, button, pressed, modifiers } => {
                page_input::set_modifiers(p, [modifiers.ctrl, modifiers.shift, modifiers.alt, modifiers.mac_cmd]);
                let b = match button { egui::PointerButton::Primary => 0, egui::PointerButton::Middle => 1, egui::PointerButton::Secondary => 2, egui::PointerButton::Extra1 => 3, egui::PointerButton::Extra2 => 4 };
                let (x, y) = at(pos);
                if pressed { page_input::pointer_down(p, x, y, b)?; } else { page_input::pointer_up(p, x, y, b)?; }
            }
            egui::Event::MouseWheel { delta, unit, .. } => {
                let k = match unit { egui::MouseWheelUnit::Line => 40.0, egui::MouseWheelUnit::Page => 400.0, _ => 1.0 };
                if let Some(pos) = ctx.input(|i| i.pointer.latest_pos()) { let (x, y) = at(pos); page_input::wheel(p, x, y, -delta.x as f64 * k, -delta.y as f64 * k)?; }
            }
            egui::Event::Key { key, pressed: true, modifiers, .. } if keys => { page_input::key(p, &key_name(key, modifiers.shift), [modifiers.ctrl, modifiers.shift, modifiers.alt, modifiers.mac_cmd])?; }
            egui::Event::PointerGone => { page_input::pointer_cancel(p)?; }
            _ => {}
        }
    }
    Ok(())
}
/// the egui cursor for the CSS cursor of what the pointer is over
pub fn cursor(c: &str) -> egui::CursorIcon {
    use egui::CursorIcon as C;
    match c.trim() {
        "pointer" => C::PointingHand, "text" => C::Text, "move" => C::Move, "grab" => C::Grab, "grabbing" => C::Grabbing, "not-allowed" | "no-drop" => C::NotAllowed,
        "ew-resize" | "col-resize" => C::ResizeHorizontal, "ns-resize" | "row-resize" => C::ResizeVertical, "e-resize" => C::ResizeEast, "w-resize" => C::ResizeWest,
        "n-resize" => C::ResizeNorth, "s-resize" => C::ResizeSouth, "ne-resize" => C::ResizeNorthEast, "nw-resize" => C::ResizeNorthWest, "se-resize" => C::ResizeSouthEast, "sw-resize" => C::ResizeSouthWest,
        "nesw-resize" => C::ResizeNeSw, "nwse-resize" => C::ResizeNwSe, "crosshair" => C::Crosshair, "wait" => C::Wait, "progress" => C::Progress, "help" => C::Help, "copy" => C::Copy, "alias" => C::Alias, "cell" => C::Cell, "context-menu" => C::ContextMenu, "zoom-in" => C::ZoomIn, "zoom-out" => C::ZoomOut, "none" => C::None, _ => C::Default,
    }
}

/// show page `p` filling the space `ui` has: its viewport follows the space, egui input reaches it as DOM events,
/// queued work and layout run, then it is painted and the cursor set from what the pointer is over
pub fn show(ui: &mut egui::Ui, p: usize) -> egui::Response {
    let rect = ui.available_rect_before_wrap();
    let resp = ui.interact(rect, ui.id().with(("ao-page", p)), egui::Sense::click_and_drag());
    ui.advance_cursor_after_rect(rect);
    // CSS px are egui points; the device pixel ratio is egui's pixels per point (zoom included)
    dom::set_viewport(p, rect.width() as f64, rect.height() as f64, ui.ctx().pixels_per_point() as f64);
    let ctx = ui.ctx().clone();
    text_coverage_for(&ctx, p);
    let pointer = resp.contains_pointer() || page_input::holds_pointer(p);
    if resp.clicked() || resp.drag_started() { resp.request_focus(); }
    if let Err(e) = input(&ctx, p, rect.min, pointer, resp.has_focus() || resp.contains_pointer()).and_then(|_| page_input::frame(p)) {
        dom::report_error(&e);
    }
    // the layers another UI draws into this page through (portals) and the one above them, stacked on the page's
    crate::adapters::egui::set_portal_host(Some(page_portal));
    let base = ui.layer_id();
    let (portal, over) = (egui::LayerId::new(base.order, base.id.with(("ao-page-portal", p))), egui::LayerId::new(base.order, base.id.with(("ao-page-over", p))));
    ctx.set_sublayer(base, portal);
    ctx.set_sublayer(portal, over);
    SHOWN.with(|sh| { let mut sh = sh.borrow_mut(); sh.retain(|x| x.0 != p); sh.push((p, rect.min, portal, rect)); });
    let clip = ui.clip_rect().intersect(rect);
    paint_layers(&ui.painter_at(rect), Some(&egui::Painter::new(ctx.clone(), over, clip)), p, rect.min);
    if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()).filter(|q| rect.contains(*q)) {
        let (x, y) = ((pos.x - rect.min.x) as f64, (pos.y - rect.min.y) as f64);
        let c = with_page(p, |pg| { let f = dom::fonts(); pg.element_from_point(x, y, &*f).and_then(|n| pg.computed_now(n).and_then(|c| other(c, "cursor"))) });
        if let Some(c) = c { ctx.set_cursor_icon(cursor(&c)); }
    }
    if dom::has_pending() { ctx.request_repaint(); }
    resp
}

/// a picture of page 0 and the windows it opened (w x h points) painted by egui, as egui.rs answers pictures (meshes + textures a host paints)
pub fn picture(w: f32, h: f32, only: Option<usize>) -> Result<crate::rt::V, crate::rt::V> {
    let mut first = true;
    crate::adapters::egui::picture_of(w, h, 2, |ui| {
        if std::mem::take(&mut first) { use_fonts(ui.ctx()); }
        // the whole screen, not the root Ui's inset
        let screen = ui.ctx().content_rect();
        ui.scope_builder(egui::UiBuilder::new().max_rect(screen), |ui| match only {
            // one page alone, filling the picture: what a pop-out's own OS window shows
            Some(p) => { show(ui, p); }
            None => crate::adapters::page_windows::show_all(ui, 0),
        });
    })
}

#[cfg(test)]
mod portal_tests {
    use super::*;
    // a page element another UI draws into: its content lands in the element's content box, clipped to it when the
    // element hides overflow, on the page's portal layer (the red box painted after it goes on the layer above)
    #[test]
    fn portal_content_draws_in_its_page_element_under_what_paints_over_it() {
        dom::reset();
        let (panel, _cover) = with_page(0, |pg| {
            let body = pg.body().unwrap();
            pg.set_style_text(body, "margin:0");
            let panel = pg.create_element("div", false); pg.set_style_text(panel, "position:absolute;left:40px;top:30px;width:200px;height:100px;padding:5px;border:1px solid black;overflow:hidden");
            let cover = pg.create_element("div", false); pg.set_style_text(cover, "position:absolute;left:0;top:0;width:60px;height:60px;background:red");
            pg.append(body, panel); pg.append(body, cover);
            (panel, cover)
        });
        let ctx = egui::Context::default();
        let mut drawn = None;
        let input = || egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0))), ..Default::default() };
        for _ in 0..2 {
            let out = ctx.run_ui(input(), |ui| {
                show(ui, 0);
                drawn = draw_portal(ui, &dom::node_value(0, panel), |ui| (ui.max_rect(), ui.clip_rect(), ui.layer_id()));
            });
            let mut out = out; out.textures_delta.clear();
        }
        let (rect, clip, layer) = drawn.expect("drawn into the page element");
        assert_eq!((rect.min.x, rect.min.y, rect.width(), rect.height()), (46.0, 36.0, 200.0, 100.0), "the content box");
        assert_eq!((clip.min.x, clip.min.y, clip.max.x, clip.max.y), (41.0, 31.0, 251.0, 141.0), "clipped to the padding box");
        assert_ne!(layer, egui::LayerId::background(), "on the page's portal layer");
        assert!(PORTALS.with(|ps| ps.borrow().contains(&(0, panel))));
        assert!(draw_portal(&mut egui::Ui::new(ctx.clone(), egui::Id::new("x"), egui::UiBuilder::new()), &crate::rt::V::Null, |_| ()).is_none(), "not a page element: drawn in place");
        dom::reset();
    }
}
