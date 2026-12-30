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
// ---- font families as a browser picks them ----------------------------------------------------------------------------
// CSS names a list of families; the first one the page has a face for wins (@font-face, or a face the shell added by
// name), at the face whose weight and style are nearest; a generic name (serif, sans-serif, system-ui ...) is egui's
// proportional fonts and monospace its monospace ones. A face is registered as its own egui family (with egui's fonts
// behind it for glyphs it lacks), so the text never depends on what else the app put first in egui's lists.
/// the faces one egui context has: (family lower case, weight, italic, egui family name)
#[derive(Clone, Default)]
struct Faces(Vec<(String, f64, bool, String)>);
thread_local! {
    /// font files by source (an @font-face url, "local:<name>", or a family name a shell gave): their bytes
    static FONT_FILES: RefCell<Vec<(String, Rc<Vec<u8>>)>> = const { RefCell::new(Vec::new()) };
    /// where the bytes of a source the shell didn't give come from (native: a file path or file:// url)
    static FONT_SOURCE: std::cell::Cell<fn(&str) -> Option<Vec<u8>>> = const { std::cell::Cell::new(read_font_file) };
    /// faces a shell added by family name (system fonts, a theme's bundled files): (family, weight, italic, bytes)
    static SHELL_FACES: RefCell<Vec<(String, f64, bool, Rc<Vec<u8>>)>> = const { RefCell::new(Vec::new()) };
}
fn read_font_file(src: &str) -> Option<Vec<u8>> {
    #[cfg(not(target_arch = "wasm32"))]
    { let path = src.strip_prefix("file://").unwrap_or(src); if src.contains("://") && !src.starts_with("file://") { return None; } return std::fs::read(path).ok(); }
    #[allow(unreachable_code)]
    { let _ = src; None }
}
/// the bytes for an @font-face source (a url as the page's CSS wrote it): a shell that fetches fonts sets this
pub fn set_font_source(f: fn(&str) -> Option<Vec<u8>>) { FONT_SOURCE.with(|x| x.set(f)); }
/// give a font file's bytes for a source an @font-face names (its url as written)
pub fn add_font_file(src: &str, bytes: Vec<u8>) { FONT_FILES.with(|f| { let mut f = f.borrow_mut(); f.retain(|x| x.0 != src); f.push((src.into(), Rc::new(bytes))); }); }
/// a face the shell has under a family name, as an installed font is to a browser (local() and plain family names)
pub fn add_font_face(family: &str, weight: f64, italic: bool, bytes: Vec<u8>) { SHELL_FACES.with(|f| f.borrow_mut().push((family.into(), weight, italic, Rc::new(bytes)))); }
fn face_bytes(src: &str) -> Option<Rc<Vec<u8>>> {
    if let Some(b) = FONT_FILES.with(|f| f.borrow().iter().find(|x| x.0 == src).map(|x| x.1.clone())) { return Some(b); }
    if let Some(name) = src.strip_prefix("local:") { return SHELL_FACES.with(|f| f.borrow().iter().find(|x| x.0.eq_ignore_ascii_case(name)).map(|x| x.3.clone())); }
    let b = Rc::new(FONT_SOURCE.with(|x| x.get())(src)?);
    FONT_FILES.with(|f| f.borrow_mut().push((src.into(), b.clone())));
    Some(b)
}
/// register page p's @font-face faces and the shell's faces in this context (each once); true when any was added
fn install_faces(ctx: &egui::Context, p: usize) -> bool {
    let faces = with_page(p, |pg| pg.font_faces());
    let mut want: Vec<(String, f64, bool, Rc<Vec<u8>>)> = SHELL_FACES.with(|f| f.borrow().clone());
    for f in faces { if let Some(b) = f.srcs.iter().find_map(|s| face_bytes(s)) { want.push((f.family.clone(), f.weight.0, f.italic, b)); } }
    let mut have = ctx.data(|d| d.get_temp::<Faces>(egui::Id::new("ao-page-faces"))).unwrap_or_default();
    have.0.extend(ctx.data(|d| d.get_temp::<Faces>(egui::Id::new("ao-page-faces-pending"))).unwrap_or_default().0);
    let new: Vec<_> = want.into_iter().filter(|(fam, w, it, _)| !have.0.iter().any(|h| h.0 == fam.to_ascii_lowercase() && h.1 == *w && h.2 == *it)).collect();
    if new.is_empty() { return false; }
    let mut defs = ctx.fonts(|f| f.definitions().clone());
    let behind = defs.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default();
    let mut pending = ctx.data(|d| d.get_temp::<Faces>(egui::Id::new("ao-page-faces-pending"))).unwrap_or_default();
    for (fam, w, it, bytes) in new {
        let key = format!("ao-face:{}:{}:{}", fam.to_ascii_lowercase(), w, it);
        // egui draws a thin space as half a space; a browser draws the font's own thin space
        let mut tweak = egui::FontTweak::default();
        if let Some(k) = thin_space_ratio(&bytes) { tweak.thin_space_width = k; }
        // glyphs as headless Chromium draws them: outlines unhinted, positioned to the subpixel horizontally (measured:
        // with egui's hinting, light or normal, 0.42% of the parts gallery differs; unhinted, 0.16%)
        tweak.hinting = Some(false);
        tweak.subpixel_binning = Some(true);
        defs.font_data.insert(key.clone(), std::sync::Arc::new(egui::FontData::from_owned((*bytes).clone()).tweak(tweak)));
        let mut list = vec![key.clone()]; list.extend(behind.iter().cloned());
        defs.families.insert(egui::FontFamily::Name(key.clone().into()), list);
        pending.0.push((fam.to_ascii_lowercase(), w, it, key));
    }
    // egui takes new fonts at its next pass: the faces are used from then on (promote_faces), never before
    ctx.set_fonts(defs);
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("ao-page-faces-pending"), pending));
    true
}
/// faces egui has taken since they were added become usable; true when any did (the pages lay out again)
fn promote_faces(ctx: &egui::Context) -> bool {
    let pending = ctx.data(|d| d.get_temp::<Faces>(egui::Id::new("ao-page-faces-pending"))).unwrap_or_default();
    if pending.0.is_empty() { return false; }
    let families = ctx.fonts(|f| f.definitions().families.keys().cloned().collect::<Vec<_>>());
    let (ready, wait): (Vec<_>, Vec<_>) = pending.0.into_iter().partition(|f| families.contains(&egui::FontFamily::Name(f.3.clone().into())));
    if ready.is_empty() { return false; }
    ctx.data_mut(|d| { let mut have = d.get_temp::<Faces>(egui::Id::new("ao-page-faces")).unwrap_or_default(); have.0.extend(ready); d.insert_temp(egui::Id::new("ao-page-faces"), have); d.insert_temp(egui::Id::new("ao-page-faces-pending"), Faces(wait)); });
    true
}
thread_local! { static MEASURING: RefCell<Option<egui::Context>> = const { RefCell::new(None) }; }
/// page p's faces in the context that paints it and the one that measures it (a headless one takes them at once)
fn faces_for(ctx: &egui::Context, p: usize) {
    let mut changed = promote_faces(ctx);
    install_faces(ctx, p);
    if let Some(m) = MEASURING.with(|m| m.borrow().clone()).filter(|m| m != ctx) {
        if install_faces(&m, p) { m.run_ui(egui::RawInput::default(), |_| {}).textures_delta.clear(); }
        changed |= promote_faces(&m);
    }
    if changed { with_page(p, |pg| pg.fonts_changed()); ctx.request_repaint(); }
}
/// generic and platform font names and the family each resolves to: shared/generic-fonts.json "names", in its order
/// (held to that file by shared/test/design-normalize.test.mjs)
pub const GENERIC_FONTS: &[(&str, &str)] = &[("sans-serif", "Roboto"), ("system-ui", "Roboto"), ("ui-sans-serif", "Roboto"), ("-apple-system", "Roboto"), ("blinkmacsystemfont", "Roboto"), ("segoe ui", "Roboto"), ("helvetica", "Roboto"), ("helvetica neue", "Roboto"), ("arial", "Roboto"), ("serif", "Roboto Serif"), ("ui-serif", "Roboto Serif"), ("times", "Roboto Serif"), ("times new roman", "Roboto Serif"), ("georgia", "Roboto Serif"), ("monospace", "Roboto Mono"), ("ui-monospace", "Roboto Mono"), ("courier", "Roboto Mono"), ("courier new", "Roboto Mono"), ("menlo", "Roboto Mono"), ("monaco", "Roboto Mono"), ("consolas", "Roboto Mono"), ("sfmono-regular", "Roboto Mono")];
/// the egui family a computed style's font-family list resolves to in this context
fn family_of(ctx: &egui::Context, c: &Computed) -> egui::FontFamily {
    let list = crate::adapters::page_css::family_list(&other(c, "font-family").unwrap_or_default());
    let faces = ctx.data(|d| d.get_temp::<Faces>(egui::Id::new("ao-page-faces"))).unwrap_or_default();
    let italic = c.font_style != "normal";
    for name in &list {
        let lower = name.to_ascii_lowercase();
        // a generic or platform name goes to the family the shared table maps it to, when the theme gave its faces
        // (shared/generic-fonts.json; the web side puts that family first in the list, design-normalize.js)
        let key = match GENERIC_FONTS.iter().find(|(n, _)| *n == lower) {
            Some((_, f)) if faces.0.iter().any(|x| x.0 == f.to_ascii_lowercase()) => f.to_ascii_lowercase(),
            _ => lower.clone(),
        };
        // CSS font matching: the style first, then the nearest weight (lighter below 400 and heavier above 500 first)
        let mut cands: Vec<&(String, f64, bool, String)> = faces.0.iter().filter(|f| f.0 == key).collect();
        if !cands.is_empty() {
            if cands.iter().any(|f| f.2 == italic) { cands.retain(|f| f.2 == italic); }
            let w = c.font_weight;
            let dist = |x: f64| if x == w { 0.0 } else if (w < 400.0 && x < w) || (w > 500.0 && x > w) { (x - w).abs() } else { 1000.0 + (x - w).abs() };
            let best = cands.into_iter().min_by(|a, b| dist(a.1).total_cmp(&dist(b.1))).unwrap();
            return egui::FontFamily::Name(best.3.clone().into());
        }
        match lower.as_str() {
            "monospace" | "ui-monospace" => return egui::FontFamily::Monospace,
            "serif" | "sans-serif" | "system-ui" | "ui-sans-serif" | "ui-serif" | "-apple-system" | "blinkmacsystemfont" | "cursive" | "fantasy" | "math" | "emoji" => return egui::FontFamily::Proportional,
            _ if lower.contains("mono") || lower.contains("courier") || lower.contains("consolas") || lower.contains("menlo") => return egui::FontFamily::Monospace,
            _ => {}
        }
    }
    egui::FontFamily::Proportional
}
fn font_of(ctx: &egui::Context, c: &Computed) -> egui::FontId { egui::FontId::new(c.font_size as f32, family_of(ctx, c)) }
/// the font's thin space (U+2009) as a share of its space
fn thin_space_ratio(bytes: &[u8]) -> Option<f32> {
    use skrifa::MetadataProvider;
    let font = skrifa::FontRef::new(bytes).ok()?;
    let (map, m) = (font.charmap(), font.glyph_metrics(skrifa::instance::Size::unscaled(), skrifa::instance::LocationRef::default()));
    let (thin, space) = (m.advance_width(map.map('\u{2009}')?)?, m.advance_width(map.map(' ')?)?);
    (space > 0.0).then(|| thin / space)
}
/// bytes from base64 (standard or URL alphabet, padding ignored)
pub fn from_base64(t: &str) -> Vec<u8> {
    let val = |c: u8| -> Option<u32> { Some(match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' | b'-' => 62, b'/' | b'_' => 63, _ => return None } as u32) };
    let (mut out, mut acc, mut bits) = (vec![], 0u32, 0);
    for v in t.bytes().filter_map(val) { acc = (acc << 6) | v; bits += 6; if bits >= 8 { bits -= 8; out.push((acc >> bits) as u8); acc &= (1 << bits) - 1; } }
    out
}
fn job(ctx: &egui::Context, text: &str, c: &Computed, max_width: Option<f64>, colour: Color32) -> egui::text::LayoutJob {
    let mut j = egui::text::LayoutJob::single_section(text.to_string(), egui::TextFormat { font_id: font_of(ctx, c), color: colour, line_height: c.line_height_px().or_else(|| normal_line_height(ctx, c)).map(|x| x as f32), extra_letter_spacing: c.letter_spacing.px().unwrap_or(0.0) as f32, ..Default::default() });
    // word-spacing (CSS Text 3): added after each space. egui has no such setting, so the text after each space starts a
    // section of its own whose leading space is the word spacing (plus the letter spacing a section's first glyph misses)
    let ws = word_spacing(c);
    if ws.abs() > 1e-3 && text.contains(' ') {
        let fmt = j.sections[0].format.clone();
        let ls = fmt.extra_letter_spacing;
        j.sections.clear();
        let mut start = 0;
        for (i, ch) in text.char_indices() {
            if ch == ' ' {
                let end = i + 1;
                j.sections.push(egui::text::LayoutSection { leading_space: if start == 0 { 0.0 } else { ws + ls }, byte_range: egui::text::ByteIndex(start)..egui::text::ByteIndex(end), format: fmt.clone() });
                start = end;
            }
        }
        if start < text.len() { j.sections.push(egui::text::LayoutSection { leading_space: if start == 0 { 0.0 } else { ws + ls }, byte_range: egui::text::ByteIndex(start)..egui::text::ByteIndex(text.len()), format: fmt }); }
    }
    // tabs in preserved white space go to the next tab stop (tab-size 8 spaces, counted from the line's start), as a
    // browser sets them; egui gives a tab a fixed width, so the tab becomes the leading space of the text after it
    if text.contains('\t') && j.sections.len() == 1 && matches!(c.white_space.as_str(), "pre" | "pre-wrap" | "break-spaces") {
        let fmt = j.sections[0].format.clone();
        let wid = |t: &str| { let lj = egui::text::LayoutJob::single_section(t.to_string(), fmt.clone()); ctx.fonts_mut(|f| f.layout_job(lj)).size().x };
        let stop = 8.0 * (wid("  ") - wid(" ") + fmt.extra_letter_spacing).max(0.1);
        let (mut out, mut secs, mut line) = (String::new(), Vec::new(), String::new());
        let (mut start, mut lead, mut pad) = (0usize, 0.0f32, 0.0f32);
        for ch in text.chars() {
            if ch == '\t' {
                secs.push(egui::text::LayoutSection { leading_space: lead, byte_range: egui::text::ByteIndex(start)..egui::text::ByteIndex(out.len()), format: fmt.clone() });
                let x = pad + wid(&line) + if line.is_empty() { 0.0 } else { fmt.extra_letter_spacing };
                let next = ((x / stop).floor() + 1.0) * stop;
                lead = next - x; pad = next; line.clear(); start = out.len();
                // the section after a tab starts at the stop; its first glyph gets no letter spacing from egui
                continue;
            }
            out.push(ch);
            if ch == '\n' { line.clear(); pad = 0.0; } else { line.push(ch); }
        }
        secs.push(egui::text::LayoutSection { leading_space: lead, byte_range: egui::text::ByteIndex(start)..egui::text::ByteIndex(out.len()), format: fmt });
        j.text = out;
        j.sections = secs.into_iter().filter(|x| !x.byte_range.is_empty() || x.leading_space > 0.0).collect();
    }
    j.wrap.max_width = match max_width { Some(w) if !nowrap(c) => w as f32 + 0.5, _ => f32::INFINITY };
    j
}
/// word-spacing in px (a length, or em of the font size)
fn word_spacing(c: &Computed) -> f32 {
    let Some(v) = other(c, "word-spacing") else { return 0.0 };
    let v = v.trim();
    if let Some(n) = v.strip_suffix("px") { return n.trim().parse().unwrap_or(0.0); }
    if let Some(n) = v.strip_suffix("em") { return n.trim().parse::<f32>().map(|x| x * c.font_size as f32).unwrap_or(0.0); }
    0.0
}
fn nowrap(c: &Computed) -> bool { matches!(c.white_space.as_str(), "nowrap" | "pre") }
impl Fonts for EguiFonts {
    fn measure(&self, text: &str, c: &Computed, max_width: Option<f64>) -> (f64, f64) {
        // lines break between words only (egui would break inside a word that doesn't fit; a browser lets it overflow,
        // so min-content is the longest word)
        let max_width = match max_width {
            Some(m) if !nowrap(c) && !matches!(other(c, "overflow-wrap").as_deref(), Some("anywhere")) && !matches!(other(c, "word-break").as_deref(), Some("break-all")) => {
                let longest = text.split_ascii_whitespace().map(|w| { let j = job(&self.ctx, w, c, None, Color32::BLACK); self.ctx.fonts_mut(|f| f.layout_job(j)).size().x as f64 }).fold(0.0, f64::max);
                Some(m.max(longest))
            }
            m => m,
        };
        let j = job(&self.ctx, text, c, max_width, Color32::BLACK);
        let g = self.ctx.fonts_mut(|f| f.layout_job(j));
        let lines = g.rows.iter().filter(|r| r.ends_with_newline || !r.glyphs.is_empty()).count().max(1) as f64;
        let h = c.line_height_px().or_else(|| normal_line_height(&self.ctx, c)).map(|lh| lh * lines).unwrap_or(g.size().y as f64);
        // a browser puts the letter spacing after every letter, the last one too (egui only between letters)
        let ls = if text.is_empty() { 0.0 } else { c.letter_spacing.px().unwrap_or(0.0) };
        (g.size().x as f64 + ls, h)
    }
    fn content_height(&self, c: &Computed) -> f64 { let id = font_of(&self.ctx, c); self.ctx.fonts_mut(|f| f.row_height(&id)) as f64 }
    fn ascent_descent(&self, c: &Computed) -> (f64, f64) {
        let family = font_of(&self.ctx, c).family;
        let read = self.ctx.fonts_mut(|f| {
            let defs = f.definitions();
            let name = defs.families.get(&family)?.first()?;
            let data = defs.font_data.get(name)?;
            let font = skrifa::FontRef::from_index((*data.font).as_ref(), data.index).ok()?;
            use skrifa::raw::TableProvider;
            // as Blink on Linux: hhea's ascender and descender, each rounded to whole pixels
            let k = c.font_size / font.head().ok()?.units_per_em() as f64;
            let hhea = font.hhea().ok()?;
            Some(((hhea.ascender().to_i16() as f64 * k).round(), (-(hhea.descender().to_i16() as f64) * k).round()))
        });
        read.unwrap_or_else(|| { let h = self.content_height(c); (h * 0.8, h * 0.2) })
    }
    fn x_height(&self, c: &Computed) -> f64 {
        let family = font_of(&self.ctx, c).family;
        self.ctx.fonts_mut(|f| {
            let defs = f.definitions();
            let name = defs.families.get(&family)?.first()?;
            let data = defs.font_data.get(name)?;
            let font = skrifa::FontRef::from_index((*data.font).as_ref(), data.index).ok()?;
            use skrifa::raw::TableProvider;
            let x = font.os2().ok()?.sx_height()? as f64;
            let upem = font.head().ok()?.units_per_em() as f64;
            (x > 0.0).then(|| x * c.font_size / upem)
        }).unwrap_or(c.font_size * 0.5)
    }
    fn char_widths(&self, c: &Computed) -> Option<(f64, f64)> {
        let family = font_of(&self.ctx, c).family;
        self.ctx.fonts_mut(|f| {
            let defs = f.definitions();
            let name = defs.families.get(&family)?.first()?;
            let data = defs.font_data.get(name)?;
            let font = skrifa::FontRef::from_index((*data.font).as_ref(), data.index).ok()?;
            use skrifa::raw::TableProvider;
            // as Skia gives Blink: the average from OS/2, the widest as the font's bounding box width (head xMax - xMin)
            let head = font.head().ok()?;
            let upem = head.units_per_em() as f64;
            let avg = font.os2().ok()?.x_avg_char_width() as f64;
            let max = (head.x_max() as f64 - head.x_min() as f64).max(0.0);
            let k = c.font_size / upem;
            Some((avg * k, max * k))
        })
    }
}
/// measure the page's text with this context's fonts from now on (pages lay out again)
/// egui's fonts with no window yet (a script measuring text before the first frame): a context that has run one
/// empty pass, which is when egui builds its fonts
pub fn headless_fonts() -> Rc<dyn Fonts> {
    let ctx = egui::Context::default();
    // the font atlas it made goes nowhere (no painter): dropped on purpose
    ctx.run_ui(egui::RawInput::default(), |_| {}).textures_delta.clear();
    MEASURING.with(|m| *m.borrow_mut() = Some(ctx.clone()));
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
    let family = font_of(ctx, c).family;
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
pub fn use_fonts(ctx: &egui::Context) { MEASURING.with(|m| *m.borrow_mut() = Some(ctx.clone())); dom::set_fonts(Rc::new(EguiFonts { ctx: ctx.clone() })); }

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
/// one outer box-shadow's offsets, blur radius, spread and colour (CSS lengths in px), or None for an inset one
fn shadow_parts(t: &str, current: crate::adapters::style::Rgba, op: f64) -> Option<(f32, f32, f32, f32, Color32)> {
    let mut lens = vec![];
    let mut col = None;
    let mut rest = t.trim();
    while !rest.is_empty() {
        let end = if let Some(i) = rest.find('(').filter(|i| rest[..*i].chars().all(|c| c.is_ascii_alphabetic())) { rest[i..].find(')').map(|j| i + j + 1).unwrap_or(rest.len()) } else { rest.find(char::is_whitespace).unwrap_or(rest.len()) };
        let tok = &rest[..end];
        if tok == "inset" { return None; }
        if let Some(v) = tok.strip_suffix("px").and_then(|x| x.parse::<f64>().ok()).or_else(|| (tok == "0").then_some(0.0)) { lens.push(v as f32); }
        else if let Some(c) = crate::adapters::style::colour(tok, current) { col = Some(c); }
        rest = rest[end..].trim_start();
    }
    if lens.len() < 2 { return None; }
    Some((lens[0], lens[1], lens.get(2).copied().unwrap_or(0.0).max(0.0), lens.get(3).copied().unwrap_or(0.0), colour(col.unwrap_or(current), op)))
}
/// signed distance from p to a rounded rectangle (negative inside), each corner its own radius
fn rounded_distance(p: Pos2, r: Rect, k: [f32; 4]) -> f32 {
    let c = r.center();
    let (qx, qy) = (p.x - c.x, p.y - c.y);
    let rad = match (qx >= 0.0, qy >= 0.0) { (false, false) => k[0], (true, false) => k[1], (true, true) => k[2], (false, true) => k[3] };
    let (hx, hy) = (r.width() / 2.0 - rad, r.height() / 2.0 - rad);
    let (ax, ay) = (qx.abs() - hx, qy.abs() - hy);
    let outside = (ax.max(0.0).powi(2) + ay.max(0.0).powi(2)).sqrt();
    outside + ax.max(ay).min(0.0) - rad
}
/// erf (Abramowitz and Stegun 7.1.26, error below 1.5e-7)
fn erf(x: f32) -> f32 {
    let t = 1.0 / (1.0 + 0.3275911 * x.abs());
    let y = 1.0 - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t - 0.284496736) * t + 0.254829592) * t * (-x * x).exp();
    if x >= 0.0 { y } else { -y }
}
/// an outer box-shadow as CSS draws it: the box's rounded shape moved and grown, blurred by a Gaussian of sigma half
/// the blur radius, and shown only outside the box's own rounded border box (CSS Backgrounds 3, 7.1); painted as a mesh
/// of one-pixel cells, so the cut follows the corners and the blur its true curve
fn paint_shadow(painter: &egui::Painter, rect: Rect, cr: CornerRadius, dx: f32, dy: f32, blur: f32, spread: f32, col: Color32) {
    let k = [cr.nw as f32, cr.ne as f32, cr.se as f32, cr.sw as f32];
    let sr = rect.translate(Vec2::new(dx, dy)).expand(spread);
    if sr.width() <= 0.0 || sr.height() <= 0.0 || col.a() == 0 { return; }
    // spread grows the radii with the box (and a sharp corner stays sharp)
    let sk = k.map(|x| if x > 0.0 { (x + spread).max(0.0).min(sr.width().min(sr.height()) / 2.0) } else { 0.0 });
    let sigma = blur / 2.0;
    let reach = if sigma > 0.0 { 3.0 * sigma } else { 1.0 };
    let area = sr.expand(reach + 1.0).intersect(painter.clip_rect());
    if !area.is_positive() { return; }
    let (x0, y0) = (area.min.x.floor(), area.min.y.floor());
    let (nx, ny) = ((area.max.x.ceil() - x0) as usize, (area.max.y.ceil() - y0) as usize);
    if nx * ny > 400_000 { return; }
    let unmul = col.to_srgba_unmultiplied();
    let alpha = |p: Pos2| -> f32 {
        let d = rounded_distance(p, sr, sk);
        let shadow = if sigma > 0.0 { 0.5 * (1.0 - erf(d / (sigma * std::f32::consts::SQRT_2))) } else { (0.5 - d).clamp(0.0, 1.0) };
        let outside = (rounded_distance(p, rect, k) + 0.5).clamp(0.0, 1.0);
        shadow * outside
    };
    let mut mesh = egui::Mesh::default();
    for j in 0..ny {
        for i in 0..nx {
            let (x, y) = (x0 + i as f32, y0 + j as f32);
            // a cell's colour is its centre's (one value per pixel, as a rasteriser samples it)
            let a = alpha(Pos2::new(x + 0.5, y + 0.5));
            if a < 1.0 / 512.0 { continue; }
            let c = Color32::from_rgba_unmultiplied(unmul[0], unmul[1], unmul[2], (unmul[3] as f32 * a).round() as u8);
            mesh.add_colored_rect(Rect::from_min_size(Pos2::new(x, y), Vec2::splat(1.0)), c);
        }
    }
    if !mesh.is_empty() { painter.add(egui::Shape::mesh(mesh)); }
}
/// a rotated or skewed box: its background and border as the turned rectangle (corner radii and shadows are not
/// turned yet)
fn paint_turned(painter: &egui::Painter, o: Pos2, c: &Computed, q: [[f64; 2]; 4], op: f64) {
    let pts: Vec<Pos2> = q.iter().map(|p| Pos2::new(o.x + p[0] as f32, o.y + p[1] as f32)).collect();
    let fill = if c.background.a > 0.0 { colour(c.background, op) } else { Color32::TRANSPARENT };
    let w = c.used_border()[0] as f32;
    let stroke = if w > 0.0 && c.border_colour(0).a > 0.0 { egui::Stroke::new(w, colour(c.border_colour(0), op)) } else { egui::Stroke::NONE };
    if fill != Color32::TRANSPARENT || stroke != egui::Stroke::NONE { painter.add(egui::Shape::convex_polygon(pts, fill, stroke)); }
}
fn paint_box(painter: &egui::Painter, o: Pos2, c: &Computed, b: &Boxes, op: f64) {
    let rect = rect_of(o, b.border);
    let cr = radius_of(c, b);
    // box-shadow: the first listed is on top, so they are painted last to first (inset ones are not drawn yet)
    if let Some(sh) = crate::adapters::page::other(c, "box-shadow").filter(|x| x != "none") {
        for one in split_top(&sh).into_iter().rev() {
            if let Some((dx, dy, blur, spread, col)) = shadow_parts(&one, c.color, op) { paint_shadow(painter, rect, cr, dx, dy, blur, spread, col); }
        }
    }
    if c.background.a > 0.0 { painter.rect_filled(rect, cr, colour(c.background, op)); }
    let w = c.used_border();
    if w.iter().all(|x| *x <= 0.0) { return; }
    let broken = |i: usize| matches!(c.border_style[i].as_str(), "dashed" | "dotted");
    let square = cr.nw == 0 && cr.ne == 0 && cr.sw == 0 && cr.se == 0;
    if square && (0..4).any(|i| w[i] > 0.0 && broken(i)) {
        // dashed and dotted sides as Blink strokes them: each side its whole length, starting and ending on a dash;
        // dashes 3 widths long with 2-width gaps under 3 px (2 and 1 from 3 px), dots a width long and apart, the gap
        // stretched or shrunk to the nearer of the two whole counts (Skia's SelectBestDashGap)
        let (x, y, bw, bh) = (rect.min.x, rect.min.y, rect.width(), rect.height());
        for i in 0..4 {
            if w[i] <= 0.0 { continue; }
            let t = w[i] as f32;
            let col = colour(c.border_colour(i), op);
            let band = match i { 0 => Rect::from_min_size(Pos2::new(x, y), Vec2::new(bw, t)), 1 => Rect::from_min_size(Pos2::new(x + bw - t, y), Vec2::new(t, bh)),
                2 => Rect::from_min_size(Pos2::new(x, y + bh - t), Vec2::new(bw, t)), _ => Rect::from_min_size(Pos2::new(x, y), Vec2::new(t, bh)) };
            if !broken(i) {
                // a solid side between broken ones: its band less the corners the neighbours own
                let b2 = match i { 1 | 3 => Rect::from_min_max(Pos2::new(band.min.x, band.min.y + w[0] as f32), Pos2::new(band.max.x, band.max.y - w[2] as f32)), _ => band };
                painter.rect_filled(b2, 0, col);
                continue;
            }
            let dotted = c.border_style[i] == "dotted";
            let (dash, gap) = if dotted { (t, t) } else if t >= 3.0 { (2.0 * t, t) } else { (3.0 * t, 2.0 * t) };
            let len = if i % 2 == 0 { bw } else { bh };
            let avail = len + gap;
            let n_min = (avail / (dash + gap)).floor().max(1.0);
            let n_max = n_min + 1.0;
            let g_min = if n_min > 1.0 { (len - n_min * dash) / (n_min - 1.0) } else { 0.0 };
            let g_max = (len - n_max * dash) / (n_max - 1.0);
            let (n, g) = if g_max <= 0.0 || (g_min - gap).abs() < (g_max - gap).abs() { (n_min, g_min) } else { (n_max, g_max) };
            for k in 0..n as usize {
                let s0 = k as f32 * (dash + g);
                let s1 = (s0 + dash).min(len);
                let r = if i % 2 == 0 { Rect::from_min_max(Pos2::new(band.min.x + s0, band.min.y), Pos2::new(band.min.x + s1, band.max.y)) } else { Rect::from_min_max(Pos2::new(band.min.x, band.min.y + s0), Pos2::new(band.max.x, band.min.y + s1)) };
                if dotted && t >= 3.0 { painter.circle_filled(r.center(), t / 2.0, col); } else { painter.rect_filled(r, 0, col); }
            }
        }
        return;
    }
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
    crate::adapters::page::transformed(&t, &c.text_transform)
}
/// a style with its text sizes times a transform's scale (a scaled label's glyphs are smaller)
fn scaled(c: &Computed, s: f64) -> std::borrow::Cow<'_, Computed> {
    if (s - 1.0).abs() < 1e-6 { return std::borrow::Cow::Borrowed(c); }
    let mut k = c.clone();
    k.font_size *= s;
    if let crate::adapters::style::LineHeight::Px(p) = k.line_height { k.line_height = crate::adapters::style::LineHeight::Px(p * s); }
    std::borrow::Cow::Owned(k)
}
/// a fieldset's border with its rendered legend (HTML rendering 15.3.13): the top side runs through the legend's
/// middle and stops where the legend is (the notch), whether the legend is seen or not
fn paint_fieldset(painter: &egui::Painter, o: Pos2, c: &Computed, b: &Boxes, legend: &Boxes, op: f64) {
    let w = c.used_border();
    if w[0] <= 0.0 { return; }
    let shift = ((legend.border[3] - w[0]) / 2.0).max(0.0);
    let mut moved = *b; moved.border[1] += shift; moved.border[3] -= shift;
    let rect = rect_of(o, moved.border);
    let cr = radius_of(c, &moved);
    let stroke = Stroke::new(w[0] as f32, colour(c.border_colour(0), op));
    let band = rect.min.y + (w[0] as f32).max(cr.nw.max(cr.ne) as f32);
    let (gx0, gx1) = (o.x + legend.border[0] as f32, o.x + (legend.border[0] + legend.border[2]) as f32);
    let clip = painter.clip_rect();
    for part in [Rect::from_min_max(Pos2::new(clip.min.x, band), clip.max), Rect::from_min_max(clip.min, Pos2::new(gx0, band)), Rect::from_min_max(Pos2::new(gx1, clip.min.y), Pos2::new(clip.max.x, band))] {
        let part = part.intersect(clip);
        if part.is_positive() { painter.with_clip_rect(part).rect_stroke(rect, cr, stroke, StrokeKind::Inside); }
    }
}
fn paint_text(painter: &egui::Painter, o: Pos2, text: &str, c: &Computed, r: [f64; 4], op: f64, deco: &[(String, Color32)]) -> Option<(Pos2, std::sync::Arc<egui::Galley>)> {
    if text.is_empty() || c.visibility == "hidden" { return None; }
    if crate::adapters::page::vmode(c) != 0 {
        // vertical writing (text-orientation: mixed, as Latin text sets): the line laid out along the box's height and
        // turned a quarter clockwise, its top toward the box's right (vertical-rl) or the line start's block edge
        let j = job(painter.ctx(), text, c, Some(r[3]), colour(c.color, op));
        let g = painter.ctx().fonts_mut(|f| f.layout_job(j));
        let at = text_origin(painter.ctx(), &g, c, Pos2::ZERO, [0.0, 0.0, r[3], r[2]]);
        let pos = o + Vec2::new((r[0] + r[2]) as f32 - at.y, r[1] as f32 + at.x);
        painter.add(egui::epaint::TextShape::new(pos, g.clone(), colour(c.color, op)).with_angle(std::f32::consts::FRAC_PI_2));
        return Some((pos, g));
    }
    let mut j = job(painter.ctx(), text, c, Some(r[2]), colour(c.color, op));
    // the box's left edge to the subpixel: the part below the pixel grid goes in as leading space, so the first line's
    // glyphs are rasterised at their own subpixel offsets as a browser does (later lines are shifted whole, subpixel())
    let ppp = painter.ctx().pixels_per_point();
    let x = o.x + r[0] as f32;
    let dx = x - (x * ppp).floor() / ppp;
    if dx > 1e-3 { if let Some(sec) = j.sections.first_mut() { sec.leading_space += dx; j.wrap.max_width += dx; } }
    // text-overflow: ellipsis on a line that can't wrap: cut at the box, ending in "…" (CSS Overflow 3)
    if nowrap(c) && other(c, "text-overflow").as_deref() == Some("ellipsis") && c.overflow_x != "visible" {
        j.wrap.max_width = r[2] as f32 + 0.5; j.wrap.max_rows = 1; j.wrap.break_anywhere = true; j.wrap.overflow_character = Some('…');
    }
    let g = painter.ctx().fonts_mut(|f| f.layout_job(j));
    let mut at = text_origin(painter.ctx(), &g, c, o, r);
    at.x -= dx;
    // later lines: egui picks each glyph's subpixel raster from its place in the whole paragraph, then moves a wrapped
    // row back to x 0, so rows after the first are drawn at the wrong subpixel phase. A browser starts each line box at
    // the box's edge: so each later row is laid out again on its own (with the same leading space) and drawn with its
    // baseline exactly a line height below the one before, as line boxes stack
    if g.rows.len() > 1 && j_left(c) {
        let lh = c.line_height_px().or_else(|| normal_line_height(painter.ctx(), c)).map(|x| x as f32);
        let base = |row: &egui::epaint::text::PlacedRow| row.glyphs.first().map(|gl| row.pos.y + gl.pos.y);
        let b0 = g.rows.first().and_then(|r| base(r));
        let mut first = (*g).clone();
        first.rows.truncate(1);
        let first = std::sync::Arc::new(first);
        paint_decorations(painter, at, &first, c, deco);
        painter.galley(at, first, colour(c.color, op));
        let chars: Vec<char> = g.job.text.chars().collect();
        let mut from = g.rows[0].char_count_including_newline().0;
        for (i, row) in g.rows.iter().enumerate().skip(1) {
            let n = row.char_count_including_newline().0;
            let t: String = chars[from.min(chars.len())..(from + n).min(chars.len())].iter().filter(|ch| **ch != '\n').collect();
            from += n;
            if t.is_empty() { continue; }
            let mut rj = job(painter.ctx(), &t, c, None, colour(c.color, op));
            rj.wrap.max_width = f32::INFINITY;
            if dx > 1e-3 { if let Some(sec) = rj.sections.first_mut() { sec.leading_space += dx; } }
            let rg = painter.ctx().fonts_mut(|f| f.layout_job(rj));
            let want = match (lh, b0) { (Some(lh), Some(b0)) => b0 + i as f32 * lh, _ => base(row).unwrap_or(0.0) };
            let own = rg.rows.first().and_then(|r| base(r)).unwrap_or(0.0);
            let rp = Pos2::new(at.x, at.y + want - own);
            paint_decorations(painter, rp, &rg, c, deco);
            painter.galley(rp, rg, colour(c.color, op));
        }
        return Some((at, g));
    }
    paint_decorations(painter, at, &g, c, deco);
    painter.galley(at, g.clone(), colour(c.color, op));
    Some((at, g))
}
/// the text decorations a text run of element n draws (CSS Text Decoration 3): its own and those propagated from its
/// ancestors, each in the colour of the box that sets it; propagation stops at an atomic inline or an out-of-flow box
fn decorations(pg: &Page, n: usize, op: f64) -> Vec<(String, Color32)> {
    let mut out = vec![];
    let mut at = Some(n);
    while let Some(e) = at {
        let Some(c) = pg.computed_now(e) else { break };
        if c.text_decoration_line.as_str() != "none" {
            for w in c.text_decoration_line.split_whitespace() { if !out.iter().any(|(x, _): &(String, Color32)| x == w) { out.push((w.to_string(), colour(c.color, op))); } }
        }
        if c.display.starts_with("inline-") || matches!(c.position.as_str(), "absolute" | "fixed") || other(c, "float").is_some_and(|f| f != "none") { break; }
        at = pg.nodes[e].parent;
    }
    out
}
/// underline, overline and line-through under one galley drawn at `at`, placed and sized from the font's own metrics
/// as Blink takes them (post underline position and thickness, OS/2 strikeout, hhea ascent; each rounded to whole
/// pixels, at least 1 thick), the underline broken where glyph ink crosses it (text-decoration-skip-ink: auto), with
/// the thickness as the gap on each side
fn paint_decorations(painter: &egui::Painter, at: Pos2, g: &egui::Galley, c: &Computed, deco: &[(String, Color32)]) {
    if deco.is_empty() { return; }
    struct Seg(Vec<[f32; 4]>, [f32; 2]);
    impl skrifa::outline::OutlinePen for Seg {
        fn move_to(&mut self, x: f32, y: f32) { self.1 = [x, y]; }
        fn line_to(&mut self, x: f32, y: f32) { self.0.push([self.1[0], self.1[1], x, y]); self.1 = [x, y]; }
        fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
            let p = self.1;
            for i in 1..=8 { let t = i as f32 / 8.0; let u = 1.0 - t; self.line_to(u * u * p[0] + 2.0 * u * t * cx + t * t * x, u * u * p[1] + 2.0 * u * t * cy + t * t * y); }
        }
        fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
            let p = self.1;
            for i in 1..=12 { let t = i as f32 / 12.0; let u = 1.0 - t; self.line_to(u * u * u * p[0] + 3.0 * u * u * t * ax + 3.0 * u * t * t * bx + t * t * t * x, u * u * u * p[1] + 3.0 * u * u * t * ay + 3.0 * u * t * t * by + t * t * t * y); }
        }
        fn close(&mut self) {}
    }
    let family = font_of(painter.ctx(), c).family;
    let size = c.font_size as f32;
    for row in &g.rows {
        let glyphs: Vec<&egui::epaint::text::Glyph> = row.glyphs.iter().collect();
        let end = glyphs.iter().rposition(|gl| !gl.chr.is_whitespace()).map_or(0, |i| i + 1);
        if end == 0 { continue; }
        let x0 = at.x + row.pos.x + glyphs[0].pos.x;
        let x1 = at.x + row.pos.x + glyphs[end - 1].pos.x + glyphs[end - 1].advance_width;
        let base = at.y + row.pos.y + glyphs[0].pos.y;
        // the metrics and, for the underline, the x ranges where ink crosses its band
        let chars: Vec<(char, f32)> = glyphs[..end].iter().map(|gl| (gl.chr, at.x + row.pos.x + gl.pos.x)).collect();
        let got = painter.ctx().fonts_mut(|f| {
            let defs = f.definitions();
            let name = defs.families.get(&family)?.first()?;
            let data = defs.font_data.get(name)?;
            let font = skrifa::FontRef::from_index((*data.font).as_ref(), data.index).ok()?;
            use skrifa::raw::TableProvider;
            use skrifa::MetadataProvider;
            let k = size / font.head().ok()?.units_per_em() as f32;
            let post = font.post().ok();
            let ul_pos = post.as_ref().map_or(-0.1 * size, |p| p.underline_position().to_i16() as f32 * k);
            let ul_th = post.as_ref().map_or(size / 16.0, |p| p.underline_thickness().to_i16() as f32 * k);
            let os2 = font.os2().ok();
            let st_pos = os2.as_ref().map_or(size * 0.3, |o| o.y_strikeout_position() as f32 * k);
            let st_th = os2.as_ref().map_or(ul_th, |o| o.y_strikeout_size() as f32 * k);
            let asc = font.hhea().ok().map_or(size * 0.9, |h| h.ascender().to_i16() as f32 * k);
            let th = ul_th.round().max(1.0);
            let off = (-ul_pos).round().max(1.0);
            // ink in the underline band, y up from the baseline: [-(off + th), -off]
            let (lo, hi) = (-(off + th), -off);
            let mut gaps: Vec<(f32, f32)> = vec![];
            let cmap = font.charmap();
            let outlines = font.outline_glyphs();
            for (ch, gx) in &chars {
                let Some(gid) = cmap.map(*ch) else { continue };
                let Some(o) = outlines.get(gid) else { continue };
                let mut pen = Seg(vec![], [0.0, 0.0]);
                if o.draw(skrifa::outline::DrawSettings::unhinted(skrifa::instance::Size::new(size), skrifa::instance::LocationRef::default()), &mut pen).is_err() { continue; }
                let (mut a, mut b) = (f32::INFINITY, f32::NEG_INFINITY);
                for [ax, ay, bx, by] in pen.0 {
                    // the part of the segment inside the band
                    let (ylo, yhi) = (ay.min(by), ay.max(by));
                    if yhi < lo || ylo > hi { continue; }
                    let at_y = |y: f32| if (by - ay).abs() < 1e-6 { ax } else { ax + (bx - ax) * (y - ay) / (by - ay) };
                    let (y0, y1) = (ylo.max(lo), yhi.min(hi));
                    for x in [at_y(y0), at_y(y1)] { a = a.min(x); b = b.max(x); }
                }
                if a <= b { gaps.push((gx + a - th, gx + b + th)); }
            }
            Some((off, th, st_pos, st_th, asc, gaps))
        });
        let Some((off, th, st_pos, st_th, asc, mut gaps)) = got else { continue };
        gaps.sort_by(|p, q| p.0.total_cmp(&q.0));
        for (line, col) in deco {
            match line.as_str() {
                "underline" => {
                    let y = (base + off).round();
                    let mut x = x0;
                    for &(a, b) in &gaps {
                        if b <= x { continue; }
                        if a > x { painter.rect_filled(Rect::from_min_max(Pos2::new(x, y), Pos2::new(a.min(x1), y + th)), 0.0, *col); }
                        x = x.max(b);
                        if x >= x1 { break; }
                    }
                    if x < x1 { painter.rect_filled(Rect::from_min_max(Pos2::new(x, y), Pos2::new(x1, y + th)), 0.0, *col); }
                }
                "overline" => { let y = (base - asc.round()).round(); painter.rect_filled(Rect::from_min_max(Pos2::new(x0, y), Pos2::new(x1, y + th)), 0.0, *col); }
                "line-through" => { let t = st_th.round().max(1.0); let y = (base - st_pos.round()).round(); painter.rect_filled(Rect::from_min_max(Pos2::new(x0, y), Pos2::new(x1, y + t)), 0.0, *col); }
                _ => {}
            }
        }
    }
}
/// text laid out from the left edge (start, left or justify-less): rows can be drawn one by one from the box's edge
fn j_left(c: &Computed) -> bool { matches!(c.text_align.as_str(), "left" | "start" | "-webkit-left") && other(c, "direction").as_deref() != Some("rtl") }
/// a galley placed at `at` to the subpixel, as a browser places text horizontally: egui puts a galley on the pixel grid
/// (its tessellator rounds the position), so the part it rounds away goes into the rows' own offsets; vertically the
/// baseline is on a whole pixel already (text_origin)
fn subpixel(ctx: &egui::Context, at: Pos2, g: &std::sync::Arc<egui::Galley>) -> std::sync::Arc<egui::Galley> {
    let ppp = ctx.pixels_per_point();
    let dx = at.x - (at.x * ppp).round() / ppp;
    if dx.abs() < 1e-3 { return g.clone(); }
    let mut g2 = (**g).clone();
    for row in &mut g2.rows { row.pos.x += dx; }
    std::sync::Arc::new(g2)
}
/// where a galley of text goes in the box r (page px, origin o): its first baseline where a browser puts it
fn text_origin(ctx: &egui::Context, g: &egui::Galley, c: &Computed, o: Pos2, r: [f64; 4]) -> Pos2 {
    // the first line's baseline where a browser puts it: the line's top, half the leading (line height less the
    // font's ascent and descent, each rounded to whole pixels as Skia gives them; Blink floors the half), the ascent, on a
    // whole pixel
    let fonts = EguiFonts { ctx: ctx.clone() };
    let (asc, desc) = fonts.ascent_descent(c);
    let lh = c.line_height_px().or_else(|| normal_line_height(ctx, c)).unwrap_or(asc + desc);
    let target = (o.y as f64 + r[1] + ((lh - (asc + desc)) / 2.0).floor() + asc).round();
    let base = g.rows.first().and_then(|row| row.glyphs.first().map(|gl| (row.rect().min.y + gl.pos.y) as f64));
    let dy = match base { Some(b) => target - o.y as f64 - r[1] - b, None => 0.0 };
    o + Vec2::new(r[0] as f32, (r[1] + dy) as f32)
}

thread_local! {
    /// each text control's horizontal scroll (its inner editor keeps the caret in view), by (page, node)
    static FIELD_SCROLL: RefCell<HashMap<(usize, usize), f32>> = RefCell::new(HashMap::new());
    /// the last painted text of each text control: where its galley lies (page px) and the galley, for the caret finder
    static FIELD_TEXT: RefCell<HashMap<(usize, usize), (Pos2, std::sync::Arc<egui::Galley>, String)>> = RefCell::new(HashMap::new());
    /// the focused control's caret as last painted: (page, screen rect of the control, screen rect of the caret, password)
    static CARET: RefCell<Option<(usize, Rect, Rect, bool)>> = const { RefCell::new(None) };
    /// when the caret last moved (its blink starts over), with what it was: (page, node, value, selection)
    static BLINK: RefCell<(f64, usize, usize, String, (usize, usize))> = RefCell::new((0.0, 0, 0, String::new(), (0, 0)));
}
/// the char index (egui's cursor) of a UTF-16 offset in `v`, and back
fn char_of(v: &str, u: usize) -> usize { v[..crate::adapters::page::u16_to_byte(v, u)].chars().count() }
fn u16_of(v: &str, ci: usize) -> usize { v.chars().take(ci).map(char::len_utf16).sum() }
/// a text control's inside: its value (a password's as bullets) or, empty, its placeholder in the placeholder grey;
/// the selection behind the text; the caret (1 px, caret-color, blinking each 500 ms as Blink's) when focused.
/// A single line scrolls sideways to keep the caret in view
fn paint_field(pt: &egui::Painter, pg: &Page, p: usize, n: usize, c: &Computed, origin: Pos2, inner: [f64; 4], v: String, focused: bool, textarea: bool, op: f64) {
    let password = pg.attr(n, "type").is_some_and(|t| t.eq_ignore_ascii_case("password"));
    let shown: String = if password { v.chars().map(|_| '\u{2022}').collect() } else { v.clone() };
    let line = c.line_height_px().unwrap_or(c.font_size * 1.15);
    let top = if textarea { inner[1] } else { inner[1] + (inner[3] - line) / 2.0 };
    let clip = pt.clip_rect().intersect(rect_of(origin, inner));
    let tp = pt.with_clip_rect(clip);
    // one line: no wrapping (Blink's inner editor is white-space: pre)
    let mut one: Computed = c.clone();
    if !textarea { one.white_space = "pre".into(); }
    let scroll = if textarea { 0.0 } else { FIELD_SCROLL.with(|s| s.borrow().get(&(p, n)).copied().unwrap_or(0.0)) };
    if shown.is_empty() {
        FIELD_TEXT.with(|f| f.borrow_mut().remove(&(p, n)));
        if let Some(ph) = pg.attr(n, "placeholder").filter(|x| !x.is_empty()) {
            let mut grey = one.clone();
            // the browser's ::placeholder colour on a light page (darkGray on a dark one)
            grey.color = Rgba { r: 117.0, g: 117.0, b: 117.0, a: 1.0 };
            let _ = paint_text(&tp, origin, &ph.replace('\n', " "), &grey, [inner[0], top, inner[2], line], op, &[]);
        }
    }
    let (s0, s1, _) = pg.field_selection(n);
    let (ca, cb) = (char_of(&v, s0), char_of(&v, s1));
    // lay the text out first (selection rects go under it)
    let j = job(pt.ctx(), if shown.is_empty() { " " } else { &shown }, &one, Some(if textarea { inner[2] } else { 1e9 }), colour(c.color, op));
    let g = pt.ctx().fonts_mut(|f| f.layout_job(j));
    let caret_x = g.pos_from_cursor(egui::text::CCursor::new(cb)).min.x;
    // keep the caret inside a single line's box
    let mut scroll = scroll;
    if !textarea {
        let w = inner[2] as f32;
        if focused { if caret_x - scroll > w - 1.0 { scroll = caret_x - w + 1.0; } if caret_x - scroll < 0.0 { scroll = caret_x; } }
        scroll = scroll.clamp(0.0, (g.size().x - w + 1.0).max(0.0));
        FIELD_SCROLL.with(|s| { s.borrow_mut().insert((p, n), scroll); });
    }
    // where the text goes: as paint_text puts it (the baseline rule), shifted by the scroll
    let at = text_origin(pt.ctx(), &g, &one, origin, [inner[0] - scroll as f64, top, inner[2], line]);
    if !shown.is_empty() {
        // the selection's highlight under the text
        if focused && ca != cb {
            let mut ci = 0;
            for row in &g.rows {
                for gl in &row.glyphs {
                    if ci >= ca && ci < cb { tp.rect_filled(Rect::from_min_max(at + Vec2::new(gl.pos.x, row.rect().min.y), at + Vec2::new(gl.pos.x + gl.advance_width, row.rect().max.y)), 0, Color32::from_rgb(179, 215, 255)); }
                    ci += 1;
                }
                if row.ends_with_newline { ci += 1; }
            }
        }
        tp.galley(at, subpixel(pt.ctx(), at, &g), colour(c.color, op));
    }
    FIELD_TEXT.with(|f| { f.borrow_mut().insert((p, n), (Pos2::new(at.x - origin.x, at.y - origin.y), g.clone(), shown.clone())); });
    if !focused { return; }
    // the caret: caret-color (auto: the text colour), blinking from its last move
    let now = pt.ctx().input(|i| i.time);
    let start = BLINK.with(|b| { let mut b = b.borrow_mut(); if b.1 != p || b.2 != n || b.3 != v || b.4 != (s0, s1) { *b = (now, p, n, v.clone(), (s0, s1)); } b.0 });
    let cr = g.pos_from_cursor(egui::text::CCursor::new(cb));
    let caret = Rect::from_min_size(at + Vec2::new(cr.min.x, cr.min.y), Vec2::new(1.0, cr.height().max(line as f32)));
    CARET.with(|k| *k.borrow_mut() = Some((p, rect_of(origin, inner), caret, password)));
    let on = (((now - start) / 0.5).floor() as i64) % 2 == 0;
    let col = other(c, "caret-color").and_then(|x| crate::adapters::style::colour(&x, c.color)).unwrap_or(c.color);
    if on && ca == cb { tp.rect_filled(caret, 0, colour(col, op)); }
    pt.ctx().request_repaint_after(std::time::Duration::from_millis(500));
}
/// where the caret falls at page point (x, y) in control n, from its text as last painted
fn caret_in_painted(p: usize, n: usize, x: f64, y: f64) -> Option<usize> {
    FIELD_TEXT.with(|f| {
        let f = f.borrow();
        let (at, g, shown) = f.get(&(p, n))?;
        let ci = g.cursor_from_pos(Vec2::new(x as f32 - at.x, y as f32 - at.y)).index.0;
        // the shown text has as many chars as the value (a password's bullets too)
        let v = with_page(p, |pg| pg.field_value(n));
        let _ = shown;
        Some(u16_of(&v, ci))
    })
}

/// paint page `p` at `origin` (its viewport's top left) with this painter, clipped to its clip rect
pub fn paint(painter: &egui::Painter, p: usize, origin: Pos2) { paint_layers(painter, None, p, origin) }
/// the same, with the elements another UI draws into (portal containers) known: what paints after such a container and
/// outside it (a floating group, an overlay) goes to `over`, the layer above the drawn-in content, so it still covers it
/// `over` holds one painter per drawn-in container, in paint order: what paints after the k-th container (and outside
/// every container) goes to over[k-1], which lies above the k-th container's content and below the next one's
fn paint_layers(painter: &egui::Painter, over: Option<&[(usize, egui::Painter)]>, p: usize, origin: Pos2) {
    dom::layout(p);
    let hosts: Vec<usize> = over.map(|o| o.iter().map(|x| x.0).collect()).unwrap_or_default();
    with_page(p, |pg| {
        // the canvas: the root's background, else the body's (CSS propagates it), else white
        let bg = [pg.document_element(), pg.body()].into_iter().flatten().filter_map(|n| pg.computed_now(n)).map(|c| c.background).find(|b| b.a > 0.0).unwrap_or(Rgba { r: 255.0, g: 255.0, b: 255.0, a: 1.0 });
        painter.rect_filled(painter.clip_rect(), 0, colour(bg, 1.0));
        // positioned ::before/::after boxes paint after their element's descendants (they are positioned children of
        // it); they wait here until painting leaves the element's subtree
        let mut later: Vec<(usize, usize, egui::Rect, f64)> = vec![];
        // outlines paint after their element's descendants (CSS's outline phase), each with its element's clip
        let mut outlines: Vec<(usize, Rect, CornerRadius, crate::adapters::style::Outline, Rect, f64)> = vec![];
        let mut seen_host = 0usize;
        let paint_generated = |painter: &egui::Painter, i: usize, clip: egui::Rect, op: f64| {
            let (_, _, gb, gc, text) = &pg.generated[i];
            let pt = painter.with_clip_rect(clip);
            if gc.visibility != "hidden" {
                match pg.quads.get(pg.nodes.len() + i).copied().flatten() { Some(q) => paint_turned(&pt, origin, gc, q, op * gc.opacity), None => paint_box(&pt, origin, gc, gb, op * gc.opacity) }
            }
            let inner = [gb.border[0] + gb.borders[3] + gb.padding[3], gb.border[1] + gb.borders[0] + gb.padding[0], gb.border[2], gb.border[3]];
            let _ = paint_text(&pt, origin, &shown_text(text, gc), gc, inner, op * gc.opacity, &[]);
            // its outline: a ::before/::after has no descendants, so it paints right after the box
            let ol = crate::adapters::style::outline(gc);
            if ol.width > 0.0 && gc.visibility != "hidden" { paint_outline(painter, rect_of(origin, gb.border), radius_of(gc, gb), &ol, clip, op * gc.opacity); }
        };
        // looked up once per frame, not once per element: the drawn-in container each element is inside (the first in
        // paint order holding it), and each element's own text runs
        let mut host_at: Vec<Option<usize>> = vec![None; pg.nodes.len()];
        for (k, h) in hosts.iter().enumerate() {
            let mut st = vec![*h];
            while let Some(x) = st.pop() { if host_at[x].is_some() { continue; } host_at[x] = Some(k); st.extend(pg.nodes[x].children.iter().copied()); }
        }
        let mut texts_of: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
        for (i, (t, _)) in pg.text_boxes.iter().enumerate() { if pg.nodes[*t].kind == Kind::Text { if let Some(par) = pg.nodes[*t].parent { texts_of.entry(par).or_default().push(i); } } }
        for n in pg.paint_order() {
            // after a drawn-in container, what lies outside every such container paints above the drawn-in content
            // inside a container: on the layer its container paints on (below the container's drawn-in content)
            let host_of = host_at[n];
            let inside_host = host_of.is_some();
            let stage = match host_of { Some(k) if inside_host => k, _ => seen_host };
            let painter = match over { Some(o) if stage > 0 => &o[stage - 1].1, _ => painter };
            if let Some(k) = hosts.iter().position(|h| *h == n) { seen_host = seen_host.max(k + 1); }
            while let Some(&(owner, i, clip, op)) = later.last() { if pg.contains(owner, n) { break; } later.pop(); paint_generated(painter, i, clip, op); }
            while let Some(o) = outlines.last() { if pg.contains(o.0, n) { break; } let o = outlines.pop().unwrap(); paint_outline(painter, o.1, o.2, &o.3, o.4, o.5); }
            // a display: contents element has no box of its own; its text runs paint in its style
            if let (Some(c), None) = (pg.computed_now(n), pg.boxes_now(n)) {
                if c.display == "contents" && c.visibility != "hidden" {
                    let op = opacity(pg, n);
                    for (t, r) in &pg.text_boxes { if pg.nodes[*t].parent == Some(n) && pg.nodes[*t].kind == Kind::Text { let _ = paint_text(painter, origin, &shown_text(&pg.nodes[*t].text, &c), &c, *r, op, &[]); } }
                }
                continue;
            }
            let (Some(c), Some(b)) = (pg.computed_now(n), pg.boxes_now(n)) else { continue };
            if pg.nodes[n].svg && pg.nodes[n].tag != "svg" { continue; }
            let op = opacity(pg, n);
            if op <= 0.0 { continue; }
            let clip = b.clip.map(|r| rect_of(origin, r).intersect(painter.clip_rect())).unwrap_or(painter.clip_rect());
            let pt = painter.with_clip_rect(clip);
            let ol = crate::adapters::style::outline(c);
            if ol.width > 0.0 && c.visibility != "hidden" { outlines.push((n, rect_of(origin, b.border), radius_of(c, &b), ol, clip, op)); }
            // a fieldset's rendered legend notches its top border
            let legend = if pg.nodes[n].tag == "fieldset" { pg.nodes[n].children.iter().copied().find(|k| pg.nodes[*k].kind == Kind::Element && pg.nodes[*k].tag == "legend").and_then(|k| pg.boxes_now(k)) } else { None };
            if c.visibility != "hidden" {
                match legend {
                    Some(lb) => { let mut plain = c.clone(); plain.border_width = [0.0; 4]; paint_box(&pt, origin, &plain, &b, op); paint_fieldset(&pt, origin, c, &b, &lb, op); }
                    None => match pg.quads.get(n).copied().flatten() { Some(q) => paint_turned(&pt, origin, c, q, op), None => paint_box(&pt, origin, c, &b, op) },
                }
            }
            // a text field's value, in its content box, one line centred (the browser's inner editor)
            let textarea = pg.nodes[n].tag == "textarea";
            if (textarea || matches!(pg.nodes[n].tag.as_str(), "input" | "select")) && c.visibility != "hidden" && !matches!(pg.attr(n, "type").unwrap_or("text"), "checkbox" | "radio" | "hidden" | "range" | "color" | "file" | "image" | "submit" | "button" | "reset") {
                let types = crate::adapters::page::types_text(&pg.nodes[n]);
                let value = if types { Some(pg.field_value(n)) }
                    else if pg.nodes[n].tag == "select" { crate::adapters::page::option_texts(&pg.nodes, n).into_iter().next() }
                    else { pg.attr(n, "value").map(str::to_string) };
                let focused = types && pg.holder("focus") == Some(n);
                if types {
                    // a text control: its value (bullets for a password), its selection, its caret when focused
                    let inner = [b.border[0] + b.borders[3] + b.padding[3], b.border[1] + b.borders[0] + b.padding[0], b.border[2] - b.borders[1] - b.borders[3] - b.padding[1] - b.padding[3], b.border[3] - b.borders[0] - b.borders[2] - b.padding[0] - b.padding[2]];
                    paint_field(&pt, pg, p, n, c, origin, inner, value.unwrap_or_default(), focused, textarea, op);
                } else if let Some(v) = value.filter(|v| !v.is_empty()) {
                    let v = v.as_str();
                    let inner = [b.border[0] + b.borders[3] + b.padding[3], b.border[1] + b.borders[0] + b.padding[0], b.border[2] - b.borders[1] - b.borders[3] - b.padding[1] - b.padding[3], b.border[3] - b.borders[0] - b.borders[2] - b.padding[0] - b.padding[2]];
                    let line = c.line_height_px().unwrap_or(c.font_size * 1.15);
                    let top = if textarea { inner[1] } else { inner[1] + (inner[3] - line) / 2.0 };
                    paint_text(&pt, origin, &shown_text(v, c), c, [inner[0], top, inner[2], line], op, &[]);
                }
            }
            if pg.nodes[n].svg { if c.visibility != "hidden" { paint_svg(&pt, pg, n, &b, origin, op); } continue; }
            let from = pg.generated.partition_point(|g| g.0 < n);
            for (i, g) in pg.generated.iter().enumerate().skip(from) {
                if g.0 != n { break; }
                if g.3.position == "static" { paint_generated(painter, i, clip, op); } else { later.push((n, i, clip, op)); }
            }
            // this element's own text runs (their clip is the element's content clip when it scrolls or hides overflow)
            let own_clip = if c.overflow_x != "visible" || c.overflow_y != "visible" { clip.intersect(rect_of(origin, [b.border[0] + b.borders[3], b.border[1] + b.borders[0], b.border[2] - b.borders[1] - b.borders[3], b.border[3] - b.borders[0] - b.borders[2]])) } else { clip };
            let tp = painter.with_clip_rect(own_clip);
            let deco = if texts_of.get(&n).is_some_and(|v| !v.is_empty()) { decorations(pg, n, op) } else { vec![] };
            for &i in texts_of.get(&n).map(|v| v.as_slice()).unwrap_or(&[]) {
                let (t, r) = &pg.text_boxes[i];
                let sc = pg.scales.get(n).copied().unwrap_or(1.0);
                // an ellipsis cuts the run at the element's content box
                let mut rr = *r;
                if other(c, "text-overflow").as_deref() == Some("ellipsis") { rr[2] = rr[2].min(b.border[0] + b.border[2] - b.borders[1] - b.padding[1] - rr[0]).max(0.0); }
                let _ = paint_text(&tp, origin, &crate::adapters::page::transformed(&crate::adapters::page::collapse_marked(&pg.nodes[*t].text, &c.white_space, pg.space_marks.get(*t).copied().unwrap_or(0)), &c.text_transform), &scaled(c, sc), rr, op, &deco);
            }
        }
        let last = match over { Some(o) if seen_host > 0 => &o[seen_host - 1].1, _ => painter };
        while let Some((_, i, clip, op)) = later.pop() { paint_generated(last, i, clip, op); }
        while let Some(o) = outlines.pop() { paint_outline(last, o.1, o.2, &o.3, o.4, o.5); }
    });
}
/// an outline around a border box, outside it by its offset: solid, dashed, dotted and double as borders draw them;
/// auto as Blink's focus ring (its colour 2 px, a 1 px white ring inside it, the corners following the box's radius)
fn paint_outline(painter: &egui::Painter, rect: Rect, cr: CornerRadius, o: &crate::adapters::style::Outline, clip: Rect, op: f64) {
    let pt = painter.with_clip_rect(clip);
    let out = o.offset as f32;
    let grow = |r: Rect, k: f32| r.expand(k);
    let round = |k: f32| { let f = |x: u8| ((x as f32 + k).max(0.0)).round().min(255.0) as u8; CornerRadius { nw: f(cr.nw), ne: f(cr.ne), sw: f(cr.sw), se: f(cr.se) } };
    let col = colour(o.color, op);
    match o.style.as_str() {
        "auto" => {
            // Blink: the ring's colour, 2 px wide, just outside the offset box, a 1 px white ring inside it
            let w = o.width.max(2.0) as f32;
            pt.rect_stroke(grow(rect, out), round(out), Stroke::new(1.0, colour(Rgba { r: 255.0, g: 255.0, b: 255.0, a: 1.0 }, op)), StrokeKind::Outside);
            pt.rect_stroke(grow(rect, out + 1.0), round(out + 1.0), Stroke::new(w, col), StrokeKind::Outside);
        }
        "double" if o.width >= 3.0 => {
            let third = (o.width / 3.0) as f32;
            pt.rect_stroke(grow(rect, out), round(out), Stroke::new(third, col), StrokeKind::Outside);
            pt.rect_stroke(grow(rect, out + o.width as f32 - third), round(out + o.width as f32 - third), Stroke::new(third, col), StrokeKind::Outside);
        }
        "dashed" | "dotted" => {
            let w = o.width as f32;
            let r = grow(rect, out + w / 2.0);
            let (dash, gap) = if o.style == "dotted" { (w, w) } else { (3.0 * w, 3.0 * w) };
            let corners = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
            for k in 0..4 { pt.extend(egui::Shape::dashed_line(&[corners[k], corners[k + 1]], Stroke::new(w, col), dash, gap)); }
        }
        "none" | "hidden" => {}
        _ => { pt.rect_stroke(grow(rect, out), round(out), Stroke::new(o.width as f32, col), StrokeKind::Outside); }
    }
}

// ---- portals: another UI drawing into a page element ----------------------------------------------------------------
thread_local! {
    /// where each page was last shown: (page, its viewport's top left, its portal layer, its rect)
    static SHOWN: RefCell<Vec<(usize, Pos2, egui::LayerId, Rect)>> = const { RefCell::new(Vec::new()) };
    /// the page elements another UI has drawn into: (page, node)
    static PORTALS: RefCell<Vec<(usize, usize)>> = const { RefCell::new(Vec::new()) };
    /// each drawn-in element's own layer, as the page last stacked them: (page, node, layer)
    static PORTAL_LAYERS: RefCell<Vec<(usize, usize, egui::LayerId)>> = const { RefCell::new(Vec::new()) };
}
/// whether another UI draws into node n of page p (a portal host): the node is not freed while it does
pub fn points_at(p: usize, n: usize) -> bool { PORTALS.with(|ps| ps.borrow().iter().any(|x| *x == (p, n))) || PORTAL_LAYERS.with(|ls| ls.borrow().iter().any(|x| x.0 == p && x.1 == n)) }
/// draw another UI's content (a portal's children: React's createPortal, Vue's Teleport ...) into a page element: in
/// the element's content box, clipped as the element's own content is, above the page and below whatever the page
/// paints over that element afterwards. None when `container` is not a shown page's element (the caller draws in place).
pub fn draw_portal<T>(ui: &mut egui::Ui, container: &crate::rt::V, draw: impl FnOnce(&mut egui::Ui) -> T) -> Option<T> {
    let (p, n) = dom::node_of(container)?;
    let (origin, layer, page_rect) = SHOWN.with(|sh| sh.borrow().iter().find(|x| x.0 == p).map(|x| (x.1, x.2, x.3)))?;
    // this element's own layer when the page has stacked it (one per drawn-in element, in paint order), else the first
    let layer = PORTAL_LAYERS.with(|ls| ls.borrow().iter().find(|x| x.0 == p && x.1 == n).map(|x| x.2)).unwrap_or(layer);
    dom::layout(p);
    let (b, clip, hides) = with_page(p, |pg| { let b = pg.boxes_now(n)?; let c = pg.computed_now(n)?; Some((b, b.clip, c.overflow_x != "visible" || c.overflow_y != "visible")) })?;
    PORTALS.with(|ps| { let mut ps = ps.borrow_mut(); if !ps.contains(&(p, n)) { ps.push((p, n)); } });
    let content = rect_of(origin, [b.border[0] + b.borders[3] + b.padding[3], b.border[1] + b.borders[0] + b.padding[0],
        b.border[2] - b.borders[1] - b.borders[3] - b.padding[1] - b.padding[3], b.border[3] - b.borders[0] - b.borders[2] - b.padding[0] - b.padding[2]]);
    let padding_box = rect_of(origin, [b.border[0] + b.borders[3], b.border[1] + b.borders[0], b.border[2] - b.borders[1] - b.borders[3], b.border[3] - b.borders[0] - b.borders[2]]);
    let clip = clip.map(|r| rect_of(origin, r)).unwrap_or(page_rect).intersect(page_rect);
    let clip = if hides { clip.intersect(padding_box) } else { clip };
    // the layer is an area egui knows (where it shows, that it takes input), so the pointer over it is over this layer:
    // what is drawn in it hovers, scrolls and drags (egui finds a widget's layer under the pointer before it lets it)
    // ... but only where the page shows this element on top: where another element paints over it (a floating group's
    // header over a docked panel), the pointer belongs to the page there, as a browser's hit-test gives it
    let on_top = match ui.ctx().input(|i| i.pointer.latest_pos()) {
        Some(pos) if clip.contains(pos) => { page_input::target_at(p, (pos.x - origin.x) as f64, (pos.y - origin.y) as f64).is_none_or(|e| with_page(p, |pg| pg.composed_contains(n, e))) }
        _ => true,
    };
    if layer != ui.layer_id() { ui.ctx().memory_mut(|m| m.areas_mut().set_state(layer, egui::AreaState { pivot_pos: Some(clip.min), pivot: egui::Align2::LEFT_TOP, size: Some(clip.size()), interactable: on_top, last_became_visible_at: None })); }
    let r = ui.scope_builder(egui::UiBuilder::new().layer_id(layer).max_rect(content).id_salt(("ao-portal", p, n)), |ui| { ui.set_clip_rect(clip); draw(ui) });
    Some(r.inner)
}
/// the portal host for the React-to-egui drawing (adapters/egui.rs node.portal): a portal into a page element draws there
fn page_portal(ui: &mut egui::Ui, c: &crate::rt::V, kids: &[crate::adapters::react::Node]) -> Option<Result<Option<egui::Response>, crate::rt::V>> {
    draw_portal(ui, c, |ui| crate::adapters::egui::draw_nodes(ui, kids))
}
/// forget the drawn-in elements of a page (it was reset, or its window closed)
pub fn forget_portals(p: Option<usize>) { PORTALS.with(|ps| ps.borrow_mut().retain(|x| p.is_some_and(|p| x.0 != p))); PORTAL_LAYERS.with(|ls| ls.borrow_mut().retain(|x| p.is_some_and(|p| x.0 != p))); SHOWN.with(|sh| sh.borrow_mut().retain(|x| p.is_some_and(|p| x.0 != p))); }

// ---- SVG ------------------------------------------------------------------------------------------------------------
/// the SVG rasters one egui context has loaded, by their shapes' hash
#[derive(Clone, Default)]
struct SvgTextures(HashMap<u64, egui::TextureHandle>);

/// one shape to fill: polygons in device px, its colour and rule
struct Fill { polys: Vec<Vec<(f64, f64)>>, colour: [u8; 4], even_odd: bool }

fn paint_svg(painter: &egui::Painter, pg: &Page, root: usize, b: &Boxes, origin: Pos2, op: f64) {
    // a turned svg (transform: rotate ...): its picture is drawn at its own size and mapped onto its turned corners
    let quad = pg.quads.get(root).copied().flatten();
    let own;
    let b = match quad { Some(q) => { let d = |a: [f64; 2], c: [f64; 2]| ((c[0] - a[0]).powi(2) + (c[1] - a[1]).powi(2)).sqrt(); own = Boxes { border: [0.0, 0.0, d(q[0], q[1]), d(q[0], q[3])], ..*b }; &own } None => b };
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
    let tint = Color32::from_white_alpha((op * 255.0).round() as u8);
    if let Some(q) = quad {
        let mut mesh = egui::Mesh::with_texture(tex.id());
        let uv = [Pos2::new(0.0, 0.0), Pos2::new(1.0, 0.0), Pos2::new(1.0, 1.0), Pos2::new(0.0, 1.0)];
        for i in 0..4 { mesh.vertices.push(egui::epaint::Vertex { pos: origin + Vec2::new(q[i][0] as f32, q[i][1] as f32), uv: uv[i], color: tint }); }
        mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
        painter.add(egui::Shape::mesh(mesh));
        return;
    }
    let rect = Rect::from_min_size(origin + Vec2::new(b.border[0] as f32, b.border[1] as f32), Vec2::new(w as f32 / ppp as f32, h as f32 / ppp as f32));
    painter.image(tex.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), tint);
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
thread_local! {
    /// pointer events held back one frame, by page: a press that came with no touch events and what followed it
    static HELD: RefCell<HashMap<usize, Vec<egui::Event>>> = RefCell::new(HashMap::new());
    /// whether a press with no touch events waits a frame (a browser shell: see `input`)
    static HOLD_PRESSES: std::cell::Cell<bool> = const { std::cell::Cell::new(cfg!(target_arch = "wasm32")) };
}
/// tests: hold untouched presses a frame as the web shell does
#[cfg(test)]
pub fn hold_presses(on: bool) { HOLD_PRESSES.with(|h| h.set(on)); HELD.with(|h| h.borrow_mut().clear()); }
pub fn input(ctx: &egui::Context, p: usize, origin: Pos2, pointer: bool, keys: bool) -> Result<(), crate::rt::V> {
    let mut events = ctx.input(|i| i.events.clone());
    // In a browser a finger's press reaches egui twice: the pointerdown handler runs a frame at once with only the
    // press (no touch yet: the page would see a mouse), then touchstart brings the press again with egui's Touch
    // event; the release comes from pointerup, then again from touchend with PointerGone. So a press in a frame with
    // no touch events waits for the next frame, which says whether it was a finger's, and a press of a button already
    // down or a release of one already up is the same gesture's echo (a browser sends one pointerdown and one
    // pointerup per press).
    let held = HELD.with(|h| h.borrow_mut().remove(&p));
    let replay = held.is_some();
    if let Some(mut held) = held { held.extend(events); events = held; }
    let has_touch = events.iter().any(|e| matches!(e, egui::Event::Touch { .. }));
    if HOLD_PRESSES.with(|h| h.get()) && !has_touch && !replay {
        if let Some(i) = events.iter().position(|e| matches!(e, egui::Event::PointerButton { pressed: true, .. })) {
            let later: Vec<egui::Event> = events.drain(i..).collect();
            let (wait, rest): (Vec<egui::Event>, Vec<egui::Event>) = later.into_iter().partition(|e| matches!(e, egui::Event::PointerMoved(_) | egui::Event::PointerButton { .. } | egui::Event::PointerGone));
            HELD.with(|h| h.borrow_mut().insert(p, wait));
            events.extend(rest);
        }
    }
    let at = |pos: Pos2| ((pos.x - origin.x) as f64, (pos.y - origin.y) as f64);
    if !pointer { page_input::pointer_leave(p)?; }
    // a finger or a mouse: touch input comes with egui's Touch events beside the pointer ones
    if events.iter().any(|e| matches!(e, egui::Event::Touch { .. })) { page_input::set_touch(p, true); }
    // back to a mouse only on a hover move (no button down, no touch): a finger can't hover, so a moving finger's
    // synthesized pointer events never flip it back
    else if !ctx.input(|i| i.pointer.any_down()) && events.iter().any(|e| matches!(e, egui::Event::PointerMoved(_))) { page_input::set_touch(p, false); }
    for e in events {
        let is_pointer = matches!(e, egui::Event::PointerMoved(_) | egui::Event::PointerButton { .. } | egui::Event::MouseWheel { .. } | egui::Event::PointerGone);
        if is_pointer && !pointer { continue; }
        match e {
            egui::Event::PointerMoved(pos) => { let (x, y) = at(pos); page_input::pointer_move(p, x, y)?; }
            egui::Event::PointerButton { pos, button, pressed, modifiers } => {
                page_input::set_modifiers(p, [modifiers.ctrl, modifiers.shift, modifiers.alt, modifiers.mac_cmd]);
                let b = match button { egui::PointerButton::Primary => 0, egui::PointerButton::Middle => 1, egui::PointerButton::Secondary => 2, egui::PointerButton::Extra1 => 3, egui::PointerButton::Extra2 => 4 };
                let (x, y) = at(pos);
                // (the same press or release again: see above)
                if pressed == page_input::is_down(p, b) { continue; }
                if pressed { page_input::pointer_down(p, x, y, b)?; } else { page_input::pointer_up(p, x, y, b)?; }
            }
            egui::Event::MouseWheel { delta, unit, .. } => {
                let k = match unit { egui::MouseWheelUnit::Line => 40.0, egui::MouseWheelUnit::Page => 400.0, _ => 1.0 };
                if let Some(pos) = ctx.input(|i| i.pointer.latest_pos()) { let (x, y) = at(pos); page_input::wheel(p, x, y, -delta.x as f64 * k, -delta.y as f64 * k)?; }
            }
            egui::Event::Key { key, pressed, repeat, modifiers, .. } if keys => {
                let m = [modifiers.ctrl, modifiers.shift, modifiers.alt, modifiers.mac_cmd];
                if pressed { page_input::key_down(p, &key_name(key, modifiers.shift), m, repeat)?; } else { page_input::key_up(p, &key_name(key, modifiers.shift), m)?; }
            }
            // the text a key typed, what the clipboard gives, and an input method's composition
            egui::Event::Text(t) if keys => { crate::adapters::page_edit::type_text(p, &t)?; }
            egui::Event::Paste(t) if keys => { crate::adapters::page_edit::paste(p, &t)?; }
            egui::Event::Copy if keys => { if let Some(t) = crate::adapters::page_edit::copy(p, false)? { ctx.copy_text(t); } }
            egui::Event::Cut if keys => { if let Some(t) = crate::adapters::page_edit::copy(p, true)? { ctx.copy_text(t); } }
            egui::Event::Ime(ime) if keys => match ime {
                egui::ImeEvent::Preedit { text, .. } if text.is_empty() => crate::adapters::page_edit::end_composition(p)?,
                egui::ImeEvent::Preedit { text, .. } => crate::adapters::page_edit::compose(p, &text)?,
                egui::ImeEvent::Commit(t) => crate::adapters::page_edit::commit(p, &t)?,
                egui::ImeEvent::DeleteSurrounding { before_chars, after_chars } => crate::adapters::page_edit::delete_surrounding(p, before_chars, after_chars)?,
                _ => {}
            },
            egui::Event::PointerGone => { page_input::pointer_cancel(p)?; }
            egui::Event::AccessKitActionRequest(req) => accesskit_action(&req)?,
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
    faces_for(&ctx, p);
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
    // one drawn-in layer per container, in paint order, each followed by the layer for what paints after it:
    // base, portal 1, over 1, portal 2, over 2 ... so a later container's own boxes stay under its content
    dom::layout(p);
    let hosts: Vec<usize> = with_page(p, |pg| { let order = pg.paint_order(); let at: std::collections::HashMap<usize, usize> = order.iter().enumerate().map(|(i, n)| (*n, i)).collect();
        // a container that left the page is no longer drawn into (one that comes back is drawn into again)
        PORTALS.with(|ps| ps.borrow_mut().retain(|x| x.0 != p || pg.is_connected(x.1)));
        let mut hs: Vec<usize> = PORTALS.with(|ps| ps.borrow().iter().filter(|x| x.0 == p).map(|x| x.1).collect()); hs.retain(|h| at.contains_key(h)); hs.sort_by_key(|h| at[h]); hs });
    let (mut below, mut overs) = (portal, vec![]);
    PORTAL_LAYERS.with(|ls| ls.borrow_mut().retain(|x| x.0 != p));
    for (k, h) in hosts.iter().enumerate() {
        let host_layer = if k == 0 { portal } else { let l = egui::LayerId::new(base.order, base.id.with(("ao-page-portal", p, k))); ctx.set_sublayer(below, l); l };
        let over_k = if k == 0 { over } else { let l = egui::LayerId::new(base.order, base.id.with(("ao-page-over", p, k))); ctx.set_sublayer(host_layer, l); l };
        PORTAL_LAYERS.with(|ls| ls.borrow_mut().push((p, *h, host_layer)));
        overs.push((*h, egui::Painter::new(ctx.clone(), over_k, clip)));
        below = over_k;
    }
    // the caret finder for presses in text controls: the text as painted
    crate::adapters::page_edit::set_caret_at(caret_in_painted);
    CARET.with(|k| { let mut k = k.borrow_mut(); if k.is_some_and(|x| x.0 == p) { *k = None; } });
    paint_layers(&ui.painter_at(rect), Some(&overs), p, rect.min);
    // a focused text control asks the platform for text input there (the on-screen keyboard, an input method's window)
    if resp.has_focus() || page_input::holds_pointer(p) || crate::adapters::page_edit::focused_field(p).is_some() {
        if let Some((_, r, caret, password)) = CARET.with(|k| *k.borrow()).filter(|x| x.0 == p) {
            ctx.output_mut(|o| o.ime = Some(egui::output::IMEOutput { purpose: if password { egui::IMEPurpose::Password } else { egui::IMEPurpose::Normal }, rect: r, cursor_rect: caret, should_interrupt_composition: false }));
        }
    }
    if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()).filter(|q| rect.contains(*q)) {
        let (x, y) = ((pos.x - rect.min.x) as f64, (pos.y - rect.min.y) as f64);
        let c = with_page(p, |pg| { let f = dom::fonts(); pg.element_from_point(x, y, &*f).and_then(|n| pg.computed_now(n).and_then(|c| other(c, "cursor"))) });
        if let Some(c) = c { ctx.set_cursor_icon(cursor(&c)); }
    }
    accesskit_tree(&ctx, p, resp.id, rect.min);
    if dom::has_pending() { ctx.request_repaint(); }
    resp
}

thread_local! {
    /// the AccessKit node of each page element written this frame: (page, node) by node id
    static AX_IDS: RefCell<std::collections::HashMap<egui::accesskit::NodeId, (usize, usize)>> = RefCell::new(Default::default());
}
/// the page's accessibility tree (page_ax) written into egui's AccessKit tree under the page's own node, when a screen
/// reader (or a test) has AccessKit on: roles, names, values, states and bounds; buttons and links take Click, what
/// takes focus takes Focus
fn accesskit_tree(ctx: &egui::Context, p: usize, page_id: egui::Id, o: Pos2) {
    use egui::accesskit::{Action, Role, Toggled};
    if ctx.accesskit_node_builder(page_id, |_| ()).is_none() { return; }
    let nodes = with_page(p, |pg| crate::adapters::page_ax::tree(pg));
    let id_of = |i: usize| if i == 0 { page_id } else { page_id.with(("ax", nodes[i].node, nodes[i].role)) };
    let ids: Vec<egui::Id> = (0..nodes.len()).map(id_of).collect();
    let ours: std::collections::HashSet<egui::accesskit::NodeId> = ids.iter().skip(1).map(|i| i.accesskit_id()).collect();
    AX_IDS.with(|m| { let mut m = m.borrow_mut(); m.retain(|_, v| v.0 != p); for (i, n) in nodes.iter().enumerate().skip(1) { m.insert(ids[i].accesskit_id(), (p, n.node)); } });
    for (i, x) in nodes.iter().enumerate() {
        let role = match x.role {
            "document" => Role::Document, "StaticText" => Role::Label, "button" => Role::Button, "link" => Role::Link, "checkbox" => Role::CheckBox,
            "radio" => Role::RadioButton, "switch" => Role::Switch, "tab" => Role::Tab, "tablist" => Role::TabList, "tabpanel" => Role::TabPanel,
            "textbox" => if with_page(p, |pg| pg.nodes[x.node].tag == "textarea") { Role::MultilineTextInput } else { Role::TextInput }, "searchbox" => Role::SearchInput,
            "combobox" => Role::ComboBox, "listbox" => Role::ListBox, "option" => Role::ListBoxOption, "list" => Role::List, "listitem" => Role::ListItem,
            "heading" => Role::Heading, "img" => Role::Image, "dialog" => Role::Dialog, "alertdialog" => Role::AlertDialog, "menu" => Role::Menu, "menubar" => Role::MenuBar,
            "menuitem" => Role::MenuItem, "menuitemcheckbox" => Role::MenuItemCheckBox, "menuitemradio" => Role::MenuItemRadio, "slider" => Role::Slider,
            "spinbutton" => Role::SpinButton, "progressbar" => Role::ProgressIndicator, "meter" => Role::Meter, "separator" => Role::Splitter, "toolbar" => Role::Toolbar,
            "tooltip" => Role::Tooltip, "tree" => Role::Tree, "treeitem" => Role::TreeItem, "grid" | "treegrid" => Role::Grid, "table" => Role::Table, "row" => Role::Row,
            "cell" | "gridcell" => Role::Cell, "columnheader" => Role::ColumnHeader, "rowheader" => Role::RowHeader, "rowgroup" => Role::RowGroup, "group" | "radiogroup" => Role::Group,
            "navigation" => Role::Navigation, "main" => Role::Main, "banner" => Role::Banner, "contentinfo" => Role::ContentInfo, "complementary" => Role::Complementary,
            "region" => Role::Region, "form" => Role::Form, "article" => Role::Article, "paragraph" => Role::Paragraph, "figure" => Role::Figure, "status" => Role::Status,
            "alert" => Role::Alert, "log" => Role::Log, "timer" => Role::Timer, "scrollbar" => Role::ScrollBar, "search" => Role::Search, "note" => Role::Note,
            "term" => Role::Term, "definition" => Role::Definition, "application" => Role::Application, "feed" => Role::Feed, "math" => Role::Math, "marquee" => Role::Marquee,
            _ => Role::GenericContainer,
        };
        let kids: Vec<egui::accesskit::NodeId> = x.children.iter().map(|k| ids[*k].accesskit_id()).collect();
        let b = x.bounds;
        ctx.accesskit_node_builder(ids[i], |nd| {
            if i > 0 { nd.set_role(role); } else { nd.set_role(Role::Document); }
            if !x.name.is_empty() { nd.set_label(x.name.clone()); }
            if let Some(v) = &x.value { nd.set_value(v.clone()); }
            if let Some(l) = x.level { nd.set_level(l); }
            if let Some(c) = x.checked { nd.set_toggled(if c { Toggled::True } else { Toggled::False }); }
            if let Some(s) = x.selected { nd.set_selected(s); }
            if let Some(e) = x.expanded { nd.set_expanded(e); }
            if x.disabled { nd.set_disabled(); }
            if i > 0 { nd.set_bounds(egui::accesskit::Rect { x0: o.x as f64 + b[0], y0: o.y as f64 + b[1], x1: o.x as f64 + b[0] + b[2], y1: o.y as f64 + b[1] + b[3] }); }
            if x.focusable && !x.disabled { nd.add_action(Action::Focus); }
            if !x.disabled && matches!(x.role, "button" | "link" | "checkbox" | "radio" | "switch" | "tab" | "menuitem" | "menuitemcheckbox" | "menuitemradio" | "option" | "treeitem") { nd.add_action(Action::Click); }
            nd.set_children(kids);
        });
    }
    // each node above was first put under the tree's root (it had no parent yet): it belongs under its page node
    ctx.accesskit_node_builder(egui::accesskit_root_id(), |r| { let keep: Vec<_> = r.children().iter().copied().filter(|c| !ours.contains(c)).collect(); r.set_children(keep); });
}
/// a screen reader's action on a page element: Click clicks it as Element.click() does, Focus focuses it
fn accesskit_action(req: &egui::accesskit::ActionRequest) -> Result<(), crate::rt::V> {
    let Some((p, n)) = AX_IDS.with(|m| m.borrow().get(&req.target_node).copied()) else { return Ok(()) };
    match req.action {
        egui::accesskit::Action::Click => { if let Some(r) = dom::method(&dom::node_value(p, n), "click", &[]) { r?; } }
        egui::accesskit::Action::Focus => dom::focus(p, Some(n))?,
        _ => {}
    }
    Ok(())
}

/// a picture of page 0 and the windows it opened (w x h points) painted by egui, as egui.rs answers pictures (meshes + textures a host paints)
pub fn picture(w: f32, h: f32, only: Option<usize>) -> Result<crate::rt::V, crate::rt::V> {
    let mut frame = 0;
    crate::adapters::egui::picture_of(w, h, 2, |ui| {
        // fonts given as faces take effect a pass after they are set: the second pass measures again with them
        if frame < 2 { use_fonts(ui.ctx()); }
        frame += 1;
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
    /// a browser shell hands egui a finger's press twice (pointerdown, then touchstart with the touch) and its release
    /// twice (pointerup, then touchend with PointerGone): the page sees one pointerdown and one pointerup, both a
    /// finger's, and no pointercancel; a mouse press (no touch next frame) stays a mouse's
    #[test]
    fn a_browser_finger_press_reaches_the_page_once_as_a_finger() {
        let run = |finger: bool| -> Vec<String> {
            dom::reset();
            page_input::set_touch(0, false);
            hold_presses(true);
            let bar = with_page(0, |pg| {
                let body = pg.body().unwrap(); pg.set_style_text(body, "margin:0");
                let bar = pg.create_element("div", false); pg.set_style_text(bar, "position:absolute;left:0;top:0;width:300px;height:40px");
                pg.append(body, bar); bar
            });
            let seen = std::rc::Rc::new(RefCell::new(vec![]));
            for kind in ["pointerdown", "pointerup", "pointercancel", "dragstart"] {
                let s2 = seen.clone(); let k = kind.to_string();
                let f = crate::rt::native(move |a| { let ty = a.first().map(|e| crate::rt::to_str(&crate::rt::property(e, &crate::rt::s("pointerType")).unwrap_or(crate::rt::V::Undef)).unwrap_or_default()).unwrap_or_default(); s2.borrow_mut().push(format!("{k}:{ty}")); Ok(crate::rt::V::Undef) });
                dom::method(&dom::node_value(0, bar), "addEventListener", &[crate::rt::s(kind), f]).unwrap().ok().unwrap();
            }
            let at = |x: f32| Pos2::new(x, 20.0);
            let touch = |phase: egui::TouchPhase, x: f32| egui::Event::Touch { device_id: egui::TouchDeviceId(1), id: egui::TouchId(1), phase, pos: at(x), force: None };
            let press = |x: f32, down: bool| egui::Event::PointerButton { pos: at(x), button: egui::PointerButton::Primary, pressed: down, modifiers: Default::default() };
            let mut frames: Vec<Vec<egui::Event>> = vec![vec![egui::Event::PointerMoved(at(20.0)), press(20.0, true)]];
            if finger { frames.push(vec![press(20.0, true), touch(egui::TouchPhase::Start, 20.0)]); } else { frames.push(vec![]); }
            for k in 1..=5 { let x = 20.0 + 30.0 * k as f32; let mut f = vec![egui::Event::PointerMoved(at(x))]; if finger { f.push(touch(egui::TouchPhase::Move, x)); } frames.push(f); }
            frames.push(vec![press(170.0, false)]);
            if finger { frames.push(vec![press(170.0, false), egui::Event::PointerGone, touch(egui::TouchPhase::End, 170.0)]); }
            frames.push(vec![]);
            let ctx = egui::Context::default();
            for (i, events) in frames.into_iter().enumerate() {
                let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0))), events, time: Some(i as f64 / 60.0), ..Default::default() };
                let mut out = ctx.run_ui(input, |ui| { show(ui, 0); });
                out.textures_delta.clear();
            }
            hold_presses(false);
            let v = seen.borrow().clone();
            dom::reset();
            v
        };
        assert_eq!(run(true), ["pointerdown:touch", "pointerup:touch"]);
        assert_eq!(run(false).first().map(String::as_str), Some("pointerdown:mouse"));
    }
    /// the page's elements reach egui's AccessKit tree under the page's node (roles, names, states), and a screen
    /// reader's Click clicks the element
    #[test]
    fn page_elements_reach_the_accesskit_tree_and_take_its_actions() {
        dom::reset();
        let btn = with_page(0, |pg| {
            let body = pg.body().unwrap();
            for x in pg.parse_fragment(r#"<div role="tablist"><div role="tab" aria-selected="true">One</div></div><button id="b">Save</button>"#, false) { pg.append(body, x); }
            pg.query(0, "#b", true).unwrap()[0]
        });
        let clicks = std::rc::Rc::new(std::cell::Cell::new(0));
        let c2 = clicks.clone();
        dom::method(&dom::node_value(0, btn), "addEventListener", &[crate::rt::s("click"), crate::rt::native(move |_| { c2.set(c2.get() + 1); Ok(crate::rt::V::Undef) })]).unwrap().ok().unwrap();
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let input = |events: Vec<egui::Event>| egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0))), events, ..Default::default() };
        let mut out = ctx.run_ui(input(vec![]), |ui| { show(ui, 0); });
        out.textures_delta.clear();
        let up = out.platform_output.accesskit_update.take().expect("an AccessKit update");
        let find = |role: egui::accesskit::Role, label: &str| up.nodes.iter().find(|(_, n)| n.role() == role && n.label().as_deref() == Some(label)).map(|x| x.0);
        let tab = find(egui::accesskit::Role::Tab, "One").expect("the tab");
        let list = up.nodes.iter().find(|(_, n)| n.role() == egui::accesskit::Role::TabList).expect("the tab list");
        assert!(list.1.children().contains(&tab));
        let save = find(egui::accesskit::Role::Button, "Save").expect("the button");
        // one parent each: nothing of the page is left under the tree's root
        let root = up.nodes.iter().find(|(id, _)| *id == egui::accesskit_root_id().accesskit_id()).unwrap();
        assert!(!root.1.children().contains(&tab) && !root.1.children().contains(&save));
        let doc = up.nodes.iter().find(|(_, n)| n.role() == egui::accesskit::Role::Document).unwrap();
        assert!(doc.1.children().contains(&list.0));
        let click = egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest { action: egui::accesskit::Action::Click, target_tree: up.tree_id, target_node: save, data: None });
        ctx.run_ui(input(vec![click]), |ui| { show(ui, 0); }).textures_delta.clear();
        assert_eq!(clicks.get(), 1);
        dom::reset();
    }
    /// frame cost on a real page (AO_PAGE_BENCH dir with body.html and sheet.css, as page.rs's page_bench): an idle
    /// frame, and a frame after a tab's class changes, with each .dv-content-container drawn into (as a dock's panels are)
    #[test]
    #[ignore]
    fn frame_bench() {
        let Ok(dir) = std::env::var("AO_PAGE_BENCH") else { return };
        dom::reset();
        let body_html = std::fs::read_to_string(format!("{dir}/body.html")).unwrap();
        let css = std::fs::read_to_string(format!("{dir}/sheet.css")).unwrap();
        let (tabs, hosts) = with_page(0, |pg| {
            let st = pg.create_element("style", false); let t = pg.create_text(&format!("html,body{{margin:0;height:100%}} #root{{height:100%}} {css}")); pg.append(st, t); let head = pg.head().unwrap(); pg.append(head, st);
            let body = pg.body().unwrap(); pg.set_inner_html(body, &body_html);
            let has = |pg: &Page, n: usize, c: &str| pg.attr(n, "class").is_some_and(|x| x.split_ascii_whitespace().any(|w| w == c));
            ((0..pg.nodes.len()).filter(|&n| has(pg, n, "dv-tab")).collect::<Vec<_>>(), (0..pg.nodes.len()).filter(|&n| has(pg, n, "dv-content-container")).collect::<Vec<_>>())
        });
        let ctx = egui::Context::default();
        let input = || egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 800.0))), ..Default::default() };
        let mut frame = |ctx: &egui::Context| { let mut out = ctx.run_ui(input(), |ui| { show(ui, 0); for h in &hosts { draw_portal(ui, &dom::node_value(0, *h), |ui| { ui.label("panel"); }); } }); out.textures_delta.clear(); };
        for _ in 0..3 { frame(&ctx); }
        let n = 100;
        let t0 = std::time::Instant::now(); for _ in 0..n { frame(&ctx); } let idle = t0.elapsed() / n;
        let t1 = std::time::Instant::now();
        for i in 0..n as usize { with_page(0, |pg| { pg.class_op(tabs[i % tabs.len()], "toggle", "dv-active-tab", None); }); frame(&ctx); }
        let switch = t1.elapsed() / n;
        eprintln!("elements {} hosts {} idle frame {idle:?}, frame after a tab class change {switch:?}", with_page(0, |pg| pg.nodes.len()), hosts.len());
        dom::reset();
    }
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
    // a CSS font-family list resolves to the first family the page has a face for (@font-face, its file given by the
    // shell), at the nearest weight; generic names are egui's own fonts
    #[test]
    fn font_family_lists_resolve_to_the_page_faces_as_a_browser_picks_them() {
        dom::reset();
        let ctx = egui::Context::default();
        let input = || egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0))), ..Default::default() };
        let mut out = ctx.run_ui(input(), |_| {}); out.textures_delta.clear();
        let hack = ctx.fonts(|f| { let d = f.definitions(); let name = d.families.get(&egui::FontFamily::Monospace).and_then(|l| l.first()).cloned().unwrap(); (*d.font_data.get(&name).unwrap().font).as_ref().to_vec() });
        add_font_file("fonts/my-mono.ttf", hack);
        use_fonts(&ctx);
        let (a, b) = with_page(0, |pg| {
            let head = pg.head().unwrap(); let body = pg.body().unwrap();
            let st = pg.create_element("style", false); let css = pg.create_text("@font-face { font-family: 'My Mono'; font-weight: 400; src: local(Nothing), url(\"fonts/my-mono.ttf\") format('truetype') } .a { font-family: Missing, 'My Mono', serif } .b { font-family: Missing, serif }");
            pg.append(st, css); pg.append(head, st);
            let a = pg.create_element("span", false); pg.set_attr(a, "class", "a"); let t = pg.create_text("iiii"); pg.append(a, t);
            let b = pg.create_element("span", false); pg.set_attr(b, "class", "b"); let t = pg.create_text("iiii"); pg.append(b, t);
            pg.append(body, a); pg.append(body, b);
            (a, b)
        });
        assert_eq!(with_page(0, |pg| pg.font_faces()), vec![crate::adapters::page_css::FontFace { family: "My Mono".into(), weight: (400.0, 400.0), italic: false, srcs: vec!["local:Nothing".into(), "fonts/my-mono.ttf".into()] }]);
        for _ in 0..3 { let mut out = ctx.run_ui(input(), |ui| { show(ui, 0); }); out.textures_delta.clear(); }
        let f = dom::fonts();
        let (ca, cb) = with_page(0, |pg| (pg.computed(a, &*f).unwrap(), pg.computed(b, &*f).unwrap()));
        assert!(matches!(family_of(&ctx, &ca), egui::FontFamily::Name(ref n) if n.contains("my mono")), "the first family with a face");
        assert_eq!(family_of(&ctx, &cb), egui::FontFamily::Proportional, "a generic name: egui's own");
        let (wa, wb) = (f.measure("iiii", &ca, None).0, f.measure("iiii", &cb, None).0);
        assert!(wa > wb + 4.0, "measured in the monospace face: {wa} vs {wb}");
        dom::reset();
    }
    // two drawn-in elements: each has its own layer, stacked in paint order (base, portal 1, over 1, portal 2, over 2),
    // so the second panel's own background is under the second panel's content, not over it
    #[test]
    fn each_drawn_in_element_has_its_own_layer_in_paint_order() {
        dom::reset();
        let (a, b) = with_page(0, |pg| {
            let body = pg.body().unwrap();
            pg.set_style_text(body, "margin:0");
            let a = pg.create_element("div", false); pg.set_style_text(a, "position:absolute;left:0;top:0;width:100px;height:100px;background:white");
            let b = pg.create_element("div", false); pg.set_style_text(b, "position:absolute;left:120px;top:0;width:100px;height:100px;background:white");
            pg.append(body, a); pg.append(body, b);
            (a, b)
        });
        let ctx = egui::Context::default();
        let input = || egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0))), ..Default::default() };
        let mut layers = (None, None);
        for _ in 0..2 {
            let mut out = ctx.run_ui(input(), |ui| {
                show(ui, 0);
                layers = (draw_portal(ui, &dom::node_value(0, a), |ui| ui.layer_id()), draw_portal(ui, &dom::node_value(0, b), |ui| ui.layer_id()));
            });
            out.textures_delta.clear();
        }
        let (la, lb) = (layers.0.unwrap(), layers.1.unwrap());
        assert_ne!(la, lb, "one layer per drawn-in element");
        let stacked: Vec<(usize, egui::LayerId)> = PORTAL_LAYERS.with(|ls| ls.borrow().iter().map(|x| (x.1, x.2)).collect());
        assert_eq!(stacked, vec![(a, la), (b, lb)], "in paint order");
        dom::reset();
    }
    /// where another element paints over the drawn-in element (a floating window's header over a docked panel), the
    /// pointer is the page's: the scroll area under it doesn't take the wheel there, and does where it shows
    #[test]
    fn an_element_painted_over_a_drawn_in_one_takes_the_pointer_there() {
        let run = |at: Pos2| -> f32 {
            dom::reset();
            let a = with_page(0, |pg| {
                let body = pg.body().unwrap();
                pg.set_style_text(body, "margin:0");
                let a = pg.create_element("div", false); pg.set_style_text(a, "position:absolute;left:0;top:0;width:200px;height:100px");
                let over = pg.create_element("div", false); pg.set_style_text(over, "position:absolute;left:0;top:0;width:200px;height:30px;z-index:5;background:red");
                pg.append(body, a); pg.append(body, over);
                a
            });
            let ctx = egui::Context::default();
            let mut offset = 0.0;
            for frame in 0..30 {
                let mut events = vec![egui::Event::PointerMoved(at)];
                if frame == 3 { events.push(egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: Vec2::new(0.0, -40.0), modifiers: Default::default(), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel }); }
                let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0))), events, time: Some(frame as f64 / 60.0), ..Default::default() };
                let mut out = ctx.run_ui(input, |ui| {
                    show(ui, 0);
                    if let Some(o) = draw_portal(ui, &dom::node_value(0, a), |ui| egui::ScrollArea::vertical().animated(false).auto_shrink(false).show(ui, |ui| { for i in 0..40 { ui.label(format!("row {i}")); } }).state.clamped_offset().y) { offset = o; }
                });
                out.textures_delta.clear();
            }
            dom::reset();
            offset
        };
        assert_eq!(run(Pos2::new(50.0, 10.0)), 0.0, "the wheel over the element painted on top is not the scroll area's");
        assert!(run(Pos2::new(50.0, 60.0)) > 0.0, "the wheel where the drawn-in element shows scrolls it");
    }
    #[test]
    fn a_scroll_area_drawn_in_an_element_scrolls_under_the_wheel() {
        dom::reset();
        let a = with_page(0, |pg| {
            let body = pg.body().unwrap();
            pg.set_style_text(body, "margin:0");
            let a = pg.create_element("div", false); pg.set_style_text(a, "position:absolute;left:0;top:0;width:200px;height:100px");
            pg.append(body, a);
            a
        });
        let ctx = egui::Context::default();
        let mut offset = 0.0;
        for frame in 0..30 {
            let mut events = vec![egui::Event::PointerMoved(Pos2::new(50.0, 50.0))];
            if frame == 3 { events.push(egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: Vec2::new(0.0, -40.0), modifiers: Default::default(), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel }); }
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0))), events, time: Some(frame as f64 / 60.0), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                show(ui, 0);
                if let Some(o) = draw_portal(ui, &dom::node_value(0, a), |ui| egui::ScrollArea::vertical().animated(false).auto_shrink(false).show(ui, |ui| { for i in 0..40 { ui.label(format!("row {i}")); } }).state.clamped_offset().y) { offset = o; }
            });
            out.textures_delta.clear();
        }
        assert!(offset > 0.0, "the wheel over the element scrolls what is drawn in it (offset {offset})");
        dom::reset();
    }
}
