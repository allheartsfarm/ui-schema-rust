//! The egui drawing of an `EditorView`: egui's multi-line text field with CodeMirror's behaviour around it.
//! - The text is the view's document; each edit the user makes becomes one transaction (`userEvent: "input.type"`,
//!   the change found by comparing the text before and after, the selection from egui's cursor), so update listeners
//!   see what CodeMirror's would.
//! - A change from outside (replaceWholeDoc) moves egui's cursor to the view's mapped selection.
//! - `EditorView.editable` false shows the text selectable but not editable (CodeMirror's contenteditable=false),
//!   and AccessKit marks the field read-only.
//! - The look comes from the view's themes resolved for its state (crate::theme): background, outline drawn outside
//!   the box (CSS outline), corner radius, content and line padding, text and caret colour, selection colour, line
//!   height; tokens take their highlight style from the view's languages and highlight styles.
//! - Focus and hover set `cm-focused` and `:hover` for the next frame, as the browser's focus does for CodeMirror.

use crate::css::Rgba;
use crate::highlight::{HighlightStyle, TextStyle};
use crate::lezer::tree::{highlight_tree, Highlighter, Span};
use crate::lezer::Lang;
use crate::highlight::Tag;
use std::cell::RefCell;
use crate::state::{Change, TransactionSpec};
use crate::text::{char_of_pos16, len16, pos16_of_char};
use crate::theme::{EditorLookState, GutterLook, Look};
use crate::view::EditorView;
use egui::text::{CCursor, CCursorRange, LayoutJob, TextFormat};
use egui::{Color32, FontId, IdSalt, Margin, Response, Sense, Stroke, StrokeKind, TextBuffer, Ui};

pub struct CodeEditor<'a> {
    view: &'a mut EditorView,
    id_salt: IdSalt,
    font_size: f32,
    desired_rows: usize,
}

impl<'a> CodeEditor<'a> {
    pub fn new(view: &'a mut EditorView, id_salt: impl egui::AsIdSalt) -> Self {
        CodeEditor { view, id_salt: IdSalt::new(id_salt), font_size: crate::tokens::token("inherited-font-size"), desired_rows: 1 }
    }
    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = size;
        self
    }
    pub fn desired_rows(mut self, rows: usize) -> Self {
        self.desired_rows = rows;
        self
    }

    /// The look for the view's current state.
    pub fn look(view: &EditorView, ui_dark: bool) -> Look {
        let themes: Vec<_> = view.state.resolved().themes.iter().map(|t| t.as_ref()).collect();
        let dark = themes.iter().any(|t| t.dark) || (themes.is_empty() && ui_dark);
        Look::resolve(&themes, dark, &EditorLookState { classes: view.class_attribute(), hovered: view.hovered })
    }

    /// Runs this frame's key presses, typed text, paste and cut through the view's keymaps and input handlers while
    /// the field has focus; the events a command handled are taken out of egui's input. True when any ran.
    fn run_commands(view: &mut EditorView, ui: &mut Ui, edit_id: egui::Id) -> bool {
        let r = view.state.resolved();
        if r.keymaps.is_empty() || !view.state.editable() || !ui.memory(|m| m.has_focus(edit_id)) {
            return false;
        }
        let time = ui.input(|i| i.time) * 1000.0;
        let mut ran = false;
        let mut copy: Option<String> = None;
        ui.input_mut(|i| {
            i.events.retain(|e| {
                let txs: Vec<TransactionSpec> = match e {
                    egui::Event::Key { key, pressed: true, modifiers, .. } => match key_press(*key, *modifiers) {
                        Some(p) => crate::commands::run_key(&view.state, &p).into_iter().collect(),
                        None => vec![],
                    },
                    egui::Event::Text(t) => {
                        let mut v = vec![];
                        let mut st = view.state.clone();
                        for ch in t.chars() {
                            for tx in crate::commands::input(&st, &ch.to_string()) {
                                if let Ok((n, _)) = st.apply(&tx) {
                                    st = n;
                                }
                                v.push(tx);
                            }
                        }
                        // each typed character is its own transaction; apply them in order below
                        if v.is_empty() {
                            return true;
                        }
                        for mut tx in v {
                            tx.time = Some(time);
                            let _ = view.dispatch(tx);
                        }
                        ran = true;
                        return false;
                    }
                    egui::Event::Paste(t) => {
                        let s = view.state.selection;
                        let n = len16(t);
                        vec![TransactionSpec {
                            changes: vec![Change::new(s.from(), s.to(), t)],
                            selection: Some((s.from() + n, None)),
                            user_event: Some("input.paste".into()),
                            ..Default::default()
                        }]
                    }
                    egui::Event::Cut => {
                        let s = view.state.selection;
                        if s.empty() {
                            return true;
                        }
                        copy = Some(view.state.doc.slice(s.from(), s.to()).to_string());
                        vec![TransactionSpec { changes: vec![Change::new(s.from(), s.to(), "")], selection: Some((s.from(), None)), user_event: Some("delete.cut".into()), ..Default::default() }]
                    }
                    _ => vec![],
                };
                if txs.is_empty() {
                    return true;
                }
                for mut tx in txs {
                    if crate::commands::is_handled_only(&tx) {
                        continue;
                    }
                    tx.time = Some(time);
                    let _ = view.dispatch(tx);
                }
                ran = true;
                false
            });
        });
        if let Some(t) = copy {
            ui.ctx().copy_text(t);
        }
        if ran {
            ui.ctx().request_repaint();
        }
        ran
    }

    /// The line-number gutter's look for the view's current state.
    pub fn gutter_look(view: &EditorView, ui_dark: bool) -> GutterLook {
        let themes: Vec<_> = view.state.resolved().themes.iter().map(|t| t.as_ref()).collect();
        let dark = themes.iter().any(|t| t.dark) || (themes.is_empty() && ui_dark);
        GutterLook::resolve(&themes, dark, &EditorLookState { classes: view.class_attribute(), hovered: view.hovered })
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let CodeEditor { view, id_salt, font_size, desired_rows } = self;
        let id = ui.make_persistent_id(id_salt);
        // the keymaps, typing and paste go through CodeMirror's commands (crate::commands) before egui's field sees
        // them, when the view has keymaps (the demo's editor); a bare view keeps egui's own editing
        let commanded = Self::run_commands(view, ui, id.with("text"));
        // with keymaps, Tab indents (indentWithTab) instead of moving focus
        let has_keymaps = !view.state.resolved().keymaps.is_empty();
        let look = Self::look(view, ui.visuals().dark_mode);
        let editable = view.state.editable();
        let text_color = look.color.map(Rgba::to_color32).unwrap_or(ui.visuals().text_color());
        let row_height = look.line_height.map(|l| l.points(font_size)).unwrap_or(font_size * crate::tokens::token("default-line-height"));
        let highlighters: Vec<_> = view.state.resolved().highlighters.iter().map(|h| (**h).clone()).collect();
        let language = view.state.resolved().languages.first().copied();
        // identifies the highlight styles while the state holds them (for the highlight cache)
        let hl_key = view.state.resolved().highlighters.iter().fold(0usize, |a, h| a.wrapping_mul(31) ^ (std::rc::Rc::as_ptr(h) as usize));

        // a change from outside since the last frame: put egui's cursor where the view's selection is
        let shown_key = id.with("shown");
        let doc = view.state.doc.as_str().to_string();
        let shown: Option<String> = ui.data(|d| d.get_temp(shown_key));
        let edit_id = id.with("text");
        if shown.as_deref() != Some(doc.as_str()) || commanded {
            if let Some(mut st) = egui::text_edit::TextEditState::load(ui.ctx(), edit_id) {
                let sel = view.state.selection;
                st.cursor.set_char_range(Some(CCursorRange::two(
                    CCursor::new(char_of_pos16(&doc, sel.anchor)),
                    CCursor::new(char_of_pos16(&doc, sel.head)),
                )));
                st.store(ui.ctx(), edit_id);
            }
        }

        let base = TextFormat { font_id: FontId::monospace(font_size), color: text_color, line_height: Some(row_height), ..Default::default() };
        let mut last_job: Option<(String, f32)> = None;
        let mut layouter = |ui: &Ui, buf: &dyn TextBuffer, wrap_width: f32| {
            let text = buf.as_str();
            last_job = Some((text.to_string(), wrap_width));
            let job = layout_job(text, wrap_width, &base, language, &highlighters, hl_key, false);
            ui.fonts_mut(|f| f.layout_job(job))
        };

        // the line-number gutter (lineNumbers()): as wide as its spacer (9, 99, ...) with the element's padding, at
        // least its min-width (box-sizing: border-box), plus the right border
        let gutter = crate::gutter::line_gutter(&view.state);
        let glook = gutter.as_ref().map(|_| Self::gutter_look(view, ui.visuals().dark_mode));
        let font = FontId::monospace(font_size);
        let gutter_w = match (&gutter, &glook) {
            (Some(g), Some(gl)) => {
                let spacer_w = ui.fonts_mut(|f| f.layout_no_wrap(g.spacer.clone(), font.clone(), text_color)).size().x;
                (spacer_w + gl.number_padding[1] + gl.number_padding[3]).max(gl.min_width) + gl.border_right.as_ref().map(|b| b.0).unwrap_or(0.0)
            }
            _ => 0.0,
        };
        let active_gutter = crate::gutter::active_gutter_lines(&view.state);
        let active_line = crate::gutter::active_lines(&view.state);
        let line_bg = if active_line.is_empty() { None } else { glook.as_ref().map(|g| g.active_line).unwrap_or_else(|| Self::gutter_look(view, ui.visuals().dark_mode).active_line) };

        let [ct, cr, cb, cl] = look.content_padding;
        let [lt, lr, lb, ll] = look.line_padding;
        let margin = Margin {
            left: (gutter_w + cl + ll).round() as i8,
            right: (cr + lr).round() as i8,
            top: (ct + lt).round() as i8,
            bottom: (cb + lb).round() as i8,
        };
        let bg = look.background.map(Rgba::to_color32).unwrap_or(Color32::TRANSPARENT);
        let radius = look.radius;
        let mut text = doc.clone();
        let mut read_only: &str = doc.as_str();
        let inner = egui::Frame::new().fill(bg).corner_radius(radius).inner_margin(margin).show(ui, |ui| {
            let v = ui.visuals_mut();
            if let Some(c) = look.caret {
                v.text_cursor.stroke.color = c.to_color32();
            }
            if let Some(c) = look.selection {
                v.selection.bg_fill = c.to_color32();
            }
            // behind the text: the active line's background, filled in once the text is laid out
            let behind = ui.painter().add(egui::Shape::Noop);
            let field = if editable {
                egui::TextEdit::multiline(&mut text)
            } else {
                egui::TextEdit::multiline(&mut read_only)
            };
            let field = field
                .id(edit_id)
                .frame(egui::Frame::NONE)
                .desired_width(f32::INFINITY)
                .desired_rows(desired_rows)
                .layouter(&mut layouter)
                .lock_focus(has_keymaps)
                .show(ui);
            let field = field;
            (field, behind)
        });
        let (out, behind) = inner.inner;
        let frame_rect = inner.response.rect;
        // the rows of each document line (wrapped lines take several), in screen coordinates
        let line_rows = {
            let mut v: Vec<(f32, f32)> = vec![];
            let mut start = true;
            for row in &out.galley.rows {
                let r = row.rect().translate(out.galley_pos.to_vec2());
                if start {
                    v.push((r.min.y, r.max.y));
                } else if let Some(last) = v.last_mut() {
                    last.1 = r.max.y;
                }
                start = row.ends_with_newline;
            }
            v
        };
        let content_left = frame_rect.left() + gutter_w;
        if let Some(bg) = line_bg {
            let shapes: Vec<egui::Shape> = active_line
                .iter()
                .filter_map(|n| line_rows.get(n - 1))
                .map(|(y0, y1)| egui::Shape::rect_filled(egui::Rect::from_x_y_ranges(content_left + cl..=frame_rect.right() - cr, *y0 - lt..=*y1 + lb), 0.0, bg.to_color32()))
                .collect();
            ui.painter().set(behind, egui::Shape::Vec(shapes));
        }
        if let (Some(g), Some(gl)) = (&gutter, &glook) {
            let painter = ui.painter_at(frame_rect);
            let border = gl.border_right.as_ref().map(|b| b.0).unwrap_or(0.0);
            let rect = egui::Rect::from_x_y_ranges(frame_rect.left()..=content_left, frame_rect.y_range());
            if let Some(bg) = gl.background {
                let r = radius as u8;
                painter.rect_filled(rect, egui::CornerRadius { nw: r, sw: r, ne: 0, se: 0 }, bg.to_color32());
            }
            if let Some((w, _, c)) = &gl.border_right {
                let x = content_left - w / 2.0;
                painter.line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())], Stroke::new(*w, c.map(Rgba::to_color32).unwrap_or(text_color)));
            }
            let color = gl.color.map(Rgba::to_color32).unwrap_or(text_color);
            let [_, pr, _, pl] = gl.number_padding;
            for (i, (y0, y1)) in line_rows.iter().enumerate() {
                let n = i + 1;
                if active_gutter.contains(&n) {
                    if let Some(bg) = gl.active_gutter {
                        painter.rect_filled(egui::Rect::from_x_y_ranges(rect.left()..=content_left - border, *y0 - lt..=*y1 + lb), 0.0, bg.to_color32());
                    }
                }
                let Some(label) = g.numbers.get(i) else { continue };
                let galley = ui.fonts_mut(|f| f.layout_no_wrap(label.clone(), font.clone(), color));
                let x = match gl.align.as_str() {
                    "left" | "start" => rect.left() + pl,
                    "center" => (rect.left() + pl + content_left - border - pr - galley.size().x) / 2.0,
                    _ => content_left - border - pr - galley.size().x,
                };
                let y = *y0 + (row_height.min(y1 - y0) - galley.size().y) / 2.0;
                painter.galley(egui::pos2(x, y), galley, color);
            }
        }
        if let Some(label) = view.content_attribute("aria-label") {
            ui.ctx().accesskit_node_builder(edit_id, |b| b.set_label(label));
        }
        // bold: egui's default fonts have no bold face, so bold ranges are drawn a second time half a point to the
        // right (the same advance as the regular face, so nothing moves)
        if let Some((laid, wrap)) = &last_job {
            let bold = layout_job(laid, *wrap, &base, language, &highlighters, hl_key, true);
            if !bold.sections.is_empty() {
                let galley = ui.fonts_mut(|f| f.layout_job(bold));
                let offset = egui::vec2((font_size / 28.0).max(0.4), 0.0);
                ui.painter_at(frame_rect).galley(out.galley_pos + offset, galley, text_color);
            }
        }
        let rect = inner.response.rect;
        if let Some(o) = look.outline {
            ui.painter().rect_stroke(rect, radius, Stroke::new(o.width, o.color.to_color32()), StrokeKind::Outside);
        }

        // the user's edit, as one transaction
        if editable && text != doc {
            let (from, to, insert) = one_change(&doc, &text);
            let selection = out.cursor_range.map(|r| (pos16_of_char(&text, r.secondary.index.0), Some(pos16_of_char(&text, r.primary.index.0))));
            let _ = view.dispatch(TransactionSpec {
                changes: vec![Change::new(from, to, &insert)],
                selection: selection.or(Some((from + len16(&insert), None))),
                user_event: Some("input.type".into()),
                ..Default::default()
            });
        } else if let Some(r) = out.cursor_range.filter(|_| out.response.response.has_focus()) {
            // the cursor moved (keys or pointer): CodeMirror dispatches a selection transaction (`userEvent: "select"`)
            let (anchor, head) = (pos16_of_char(&doc, r.secondary.index.0), pos16_of_char(&doc, r.primary.index.0));
            let sel = view.state.selection;
            if (sel.anchor, sel.head) != (anchor, head) {
                let _ = view.dispatch(TransactionSpec { selection: Some((anchor, Some(head))), user_event: Some("select".into()), ..Default::default() });
                ui.ctx().request_repaint();
            }
        }
        ui.data_mut(|d| d.insert_temp(shown_key, view.state.doc.as_str().to_string()));

        let response = out.response.response.union(inner.response.interact(Sense::hover()));
        let (focused, hovered) = (out.response.response.has_focus(), response.hovered());
        if focused != view.focused || hovered != view.hovered {
            view.focused = focused;
            view.hovered = hovered;
            ui.ctx().request_repaint();
        }
        response
    }
}

/// Several highlight styles at once (`highlightTags`): class ids are numbered across them in order.
struct Many<'a>(&'a [HighlightStyle]);

impl Highlighter for Many<'_> {
    fn classes(&self, tags: &[Tag]) -> Vec<usize> {
        let mut out = vec![];
        let mut offset = 0;
        for h in self.0 {
            out.extend(h.classes_for(tags).into_iter().map(|c| c + offset));
            offset += h.len();
        }
        out
    }
}

fn style_of(highlighters: &[HighlightStyle], classes: &[usize]) -> Option<TextStyle> {
    let mut out: Option<TextStyle> = None;
    for c in classes {
        let mut offset = 0;
        for h in highlighters {
            if *c < offset + h.len() {
                if let Some(s) = h.style_of_classes(&[*c - offset]) {
                    out.get_or_insert_with(TextStyle::default).merge(&s);
                }
                break;
            }
            offset += h.len();
        }
    }
    out
}

type Cached = (Lang, String, usize, Vec<(Span, TextStyle)>);

/// The highlighted ranges of a text, parsed as CodeMirror parses it (the last result is kept: layout runs often).
pub fn highlight_spans(lang: Lang, highlighters: &[HighlightStyle], key: usize, text: &str) -> Vec<(Span, TextStyle)> {
    thread_local! {
        static LAST: RefCell<Option<Cached>> = const { RefCell::new(None) };
    }
    if let Some(hit) = LAST.with(|l| {
        l.borrow().as_ref().filter(|(lg, t, k, _)| *lg == lang && t == text && *k == key).map(|(_, _, _, s)| s.clone())
    }) {
        return hit;
    }
    let units: Vec<u16> = text.encode_utf16().collect();
    let tree = lang.parse(&units);
    let spans: Vec<(Span, TextStyle)> = highlight_tree(&tree, &Many(highlighters), 0, units.len())
        .into_iter()
        .filter_map(|sp| style_of(highlighters, &sp.classes).map(|st| (sp, st)))
        .collect();
    LAST.with(|l| *l.borrow_mut() = Some((lang, text.to_string(), key, spans.clone())));
    spans
}

/// The text laid out with its highlight styles; with `bold_only`, only bold ranges are visible (the rest is
/// transparent but laid out the same, so the two galleys line up).
fn layout_job(text: &str, wrap_width: f32, base: &TextFormat, lang: Option<Lang>, highlighters: &[HighlightStyle], key: usize, bold_only: bool) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;
    let hidden = TextFormat { color: Color32::TRANSPARENT, ..base.clone() };
    let plain = if bold_only { hidden.clone() } else { base.clone() };
    let mut at = 0usize; // byte offset
    let mut any_bold = false;
    if let Some(lang) = lang {
        for (sp, style) in highlight_spans(lang, highlighters, key, text) {
            let (a, b) = (crate::text::byte_at16(text, sp.from), crate::text::byte_at16(text, sp.to));
            if a > at {
                job.append(&text[at..a], 0.0, plain.clone());
            }
            let mut f = base.clone();
            if let Some(c) = style.color {
                f.color = c.to_color32();
            }
            f.italics = style.italic;
            if style.underline {
                f.underline = Stroke::new(1.0, f.color);
            }
            if style.strikethrough {
                f.strikethrough = Stroke::new(1.0, f.color);
            }
            if bold_only && !style.bold {
                f = TextFormat { italics: f.italics, ..hidden.clone() };
            }
            any_bold |= style.bold;
            job.append(&text[a..b], 0.0, f);
            at = b;
        }
    }
    if at < text.len() {
        job.append(&text[at..], 0.0, plain);
    } else if job.sections.is_empty() && !bold_only {
        // an empty document still has its line at the line height (CodeMirror's empty .cm-line): epaint sizes an empty
        // paragraph from its section, and with none it takes the font's own height, drawing line 1 high
        job.append("", 0.0, plain);
    }
    if bold_only && !any_bold {
        job.sections.clear();
    }
    job
}

/// The single change turning `old` into `new`: common prefix and suffix kept, in UTF-16 positions of `old`.
pub fn one_change(old: &str, new: &str) -> (usize, usize, String) {
    let (o, n): (Vec<char>, Vec<char>) = (old.chars().collect(), new.chars().collect());
    let mut p = 0;
    while p < o.len() && p < n.len() && o[p] == n[p] {
        p += 1;
    }
    let mut s = 0;
    while s < o.len() - p && s < n.len() - p && o[o.len() - 1 - s] == n[n.len() - 1 - s] {
        s += 1;
    }
    let from = o[..p].iter().map(|c| c.len_utf16()).sum();
    let to = from + o[p..o.len() - s].iter().map(|c| c.len_utf16()).sum::<usize>();
    (from, to, n[p..n.len() - s].iter().collect())
}

impl egui::Widget for CodeEditor<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui)
    }
}

/// An egui key press as the browser names it for CodeMirror's keymaps (Mod is egui's command: Ctrl, or Cmd on a Mac).
pub fn key_press(key: egui::Key, m: egui::Modifiers) -> Option<crate::commands::KeyPress> {
    use egui::Key as K;
    let name = match key {
        K::ArrowLeft => "ArrowLeft".to_string(),
        K::ArrowRight => "ArrowRight".to_string(),
        K::ArrowUp => "ArrowUp".to_string(),
        K::ArrowDown => "ArrowDown".to_string(),
        K::Home => "Home".to_string(),
        K::End => "End".to_string(),
        K::PageUp => "PageUp".to_string(),
        K::PageDown => "PageDown".to_string(),
        K::Enter => "Enter".to_string(),
        K::Tab => "Tab".to_string(),
        K::Backspace => "Backspace".to_string(),
        K::Delete => "Delete".to_string(),
        K::Escape => "Escape".to_string(),
        K::OpenBracket => "[".to_string(),
        K::CloseBracket => "]".to_string(),
        K::Backslash => "\\".to_string(),
        K::Slash => "/".to_string(),
        _ => {
            let n = key.name();
            if n.len() == 1 && n.chars().all(|c| c.is_ascii_alphanumeric()) {
                if m.shift { n.to_uppercase() } else { n.to_lowercase() }
            } else {
                return None;
            }
        }
    };
    Some(crate::commands::KeyPress { key: name, ctrl: m.command || m.ctrl, shift: m.shift, alt: m.alt, meta: m.mac_cmd && !m.command })
}


#[cfg(test)]
mod tests {
    use super::one_change;
    #[test]
    fn single_change() {
        assert_eq!(one_change("abc", "abXc"), (2, 2, "X".into()));
        assert_eq!(one_change("a😀b", "ab"), (1, 3, "".into()));
        assert_eq!(one_change("aaa", "aaaa"), (3, 3, "a".into()));
    }
}
