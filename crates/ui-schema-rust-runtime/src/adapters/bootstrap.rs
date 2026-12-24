// Bootstrap's look for ds-bootstrap: UI Schema's Bootstrap binding renders plain HTML with Bootstrap class names
// (form-control, form-select, form-check, form-switch, form-label, invalid-feedback, is-invalid, btn, row, col-*), and a
// browser paints them with bootstrap.css. Here egui paints them with the same values: every size, colour, border and
// gap comes from bootstrap_table.rs, which the writer makes from Bootstrap's own CSS (read-bootstrap.mjs), so both sides
// read one table. egui.rs asks draw() first for every element; a node with no Bootstrap class it knows answers None and
// is drawn as plain egui. What a screen reader hears (names, roles, checked, invalid) and the events fired (onChange with
// target.value / target.checked, onClick) are the same as egui.rs's plain drawing.
use crate::adapters::bootstrap_table::{RULES, VARS};
use crate::adapters::egui::{check_validity, control_event, css_len, draw_node, event, fire, flag, labelled_name, number_field, prop, tag_is, text, text_of, visible_text_of};
use crate::adapters::react::Node;
use crate::rt::*;
use egui::{Color32, CornerRadius, Margin, Response, RichText, Sense, Stroke};

type Props = [(String, V)];

// ---- the table ---------------------------------------------------------------------------------------------------
fn var(name: &str) -> Option<&'static str> { VARS.iter().find(|(k, _)| *k == name).map(|(_, v)| *v) }
/// a declaration of one of Bootstrap's rules (the selector exactly as bootstrap.css lists it, parts sorted)
pub fn decl(sel: &str, property: &str) -> Option<&'static str> {
    RULES.iter().find(|(s, _)| *s == sel).and_then(|(_, d)| d.iter().find(|(k, _)| *k == property).map(|(_, v)| *v))
}
/// the root font size Bootstrap's rem and em count from here (body's font-size, 1rem = 16px)
fn root_px() -> f32 { 16.0 }
/// a length in px: px, rem, em (at the body's size), a bare number, calc(a * b) of those
pub fn len(x: &str) -> Option<f32> {
    let x = x.trim();
    if let Some(inner) = x.strip_prefix("calc(").and_then(|r| r.strip_suffix(')')) {
        let parts: Vec<&str> = inner.split('*').map(str::trim).collect();
        if parts.len() == 2 { return Some(len(parts[0])? * len(parts[1])?); }
        let sum: Vec<&str> = inner.split(" + ").map(str::trim).collect();
        if sum.len() == 2 { return Some(len(sum[0])? + len(sum[1])?); }
        return None;
    }
    if let Some(r) = x.strip_suffix("em").filter(|_| !x.ends_with("rem")) { return r.trim().parse::<f32>().ok().map(|v| v * root_px()); }
    css_len(x)
}
fn px(sel: &str, property: &str) -> f32 { decl(sel, property).and_then(len).unwrap_or(0.0) }
/// a CSS box shorthand (1-4 lengths) as top, right, bottom, left
fn sides(sel: &str, property: &str) -> [f32; 4] {
    let v: Vec<f32> = decl(sel, property).unwrap_or("0").split_whitespace().map(|p| len(p).unwrap_or(0.0)).collect();
    match v.len() { 1 => [v[0]; 4], 2 => [v[0], v[1], v[0], v[1]], 3 => [v[0], v[1], v[2], v[1]], 4 => [v[0], v[1], v[2], v[3]], _ => [0.0; 4] }
}
/// a CSS colour (#rgb, #rrggbb, rgb(), rgba()) as egui's
pub fn colour(c: &str) -> Option<Color32> {
    let c = c.trim();
    if let Some(h) = c.strip_prefix('#') {
        let h: String = if h.len() == 3 { h.chars().flat_map(|x| [x, x]).collect() } else { h.to_owned() };
        let b = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
        return Some(Color32::from_rgba_unmultiplied(b(0)?, b(2)?, b(4)?, if h.len() >= 8 { b(6)? } else { 255 }));
    }
    let inner = c.strip_prefix("rgba(").or(c.strip_prefix("rgb("))?.strip_suffix(')')?;
    let n: Vec<f32> = inner.split(|ch| ch == ',' || ch == '/' || ch == ' ').filter(|p| !p.is_empty()).filter_map(|p| p.parse().ok()).collect();
    if n.len() < 3 { return None; }
    Some(Color32::from_rgba_unmultiplied(n[0] as u8, n[1] as u8, n[2] as u8, (n.get(3).copied().unwrap_or(1.0) * 255.0).round() as u8))
}
fn col(sel: &str, property: &str) -> Option<Color32> { decl(sel, property).and_then(colour) }
/// a border shorthand ("1px solid #dee2e6") as egui's stroke
fn border(sel: &str) -> Stroke {
    let Some(b) = decl(sel, "border") else { return Stroke::NONE };
    let mut parts = b.split_whitespace();
    let w = parts.next().and_then(len).unwrap_or(0.0);
    let c = b.split_whitespace().skip(2).collect::<Vec<_>>().join(" ");
    Stroke::new(w, colour(&c).unwrap_or(Color32::GRAY))
}
fn radius(sel: &str, size: f32) -> CornerRadius {
    let r = match decl(sel, "border-radius") { Some(x) if x.ends_with('%') => size * x.trim_end_matches('%').parse::<f32>().unwrap_or(0.0) / 100.0, Some(x) => len(x).unwrap_or(0.0), None => 0.0 };
    CornerRadius::same(r.round().clamp(0.0, 255.0) as u8)
}
fn margin(m: [f32; 4]) -> Margin { let i = |x: f32| x.round().clamp(-128.0, 127.0) as i8; Margin { top: i(m[0]), right: i(m[1]), bottom: i(m[2]), left: i(m[3]) } }
fn body_size() -> f32 { px("body", "font-size") }
fn body_colour() -> Color32 { col("body", "color").unwrap_or(Color32::from_rgb(0x21, 0x25, 0x29)) }
/// the line a text of `size` takes (line-height factor x size): CSS gives a line its whole height, egui only its glyphs'
fn line(sel: &str, size: f32) -> f32 { decl(sel, "line-height").and_then(|x| x.parse::<f32>().ok()).unwrap_or(1.5) * size }
/// the box a box-shadow ring draws round a focused control ("0 0 0 0.25rem rgba(...)"): its width and colour
fn ring(sel: &str) -> Option<Stroke> {
    let v = decl(sel, "box-shadow")?;
    let at = v.find("rgb")?;
    let w = v[..at].split_whitespace().nth(3).and_then(len)?;
    Some(Stroke::new(w, colour(&v[at..])?))
}

// ---- class names -------------------------------------------------------------------------------------------------
fn classes(props: &Props) -> Vec<String> { text(props, "className").split_whitespace().map(str::to_owned).collect() }
fn has(props: &Props, c: &str) -> bool { text(props, "className").split_whitespace().any(|x| x == c) }
fn node_has(n: &Node, c: &str) -> bool { matches!(n, Node::Tag { props, .. } if has(props, c)) }
/// Bootstrap's breakpoints (--bs-breakpoint-*), widest first
fn breakpoints() -> Vec<(&'static str, f32)> {
    let mut b: Vec<(&str, f32)> = ["xxl", "xl", "lg", "md", "sm"].iter().map(|k| (*k, var(&format!("--bs-breakpoint-{k}")).and_then(len).unwrap_or(0.0))).collect();
    b.push(("", 0.0));
    b
}
/// how many of the 12 columns a col-* item takes at viewport width `vw` (col-12 when it names none)
fn span(props: &Props, vw: f32) -> f32 {
    let cs = classes(props);
    for (bp, min) in breakpoints() {
        if vw < min { continue; }
        let pre = if bp.is_empty() { "col-".to_owned() } else { format!("col-{bp}-") };
        if let Some(n) = cs.iter().find_map(|c| c.strip_prefix(pre.as_str()).and_then(|r| r.parse::<f32>().ok())) { return n.clamp(1.0, 12.0); }
    }
    12.0
}

// ---- drawing -------------------------------------------------------------------------------------------------------
/// draws a node Bootstrap's look covers; None hands it back to egui.rs's plain drawing
pub fn draw(ui: &mut egui::Ui, tag: &str, props: &Props, kids: &[Node]) -> Option<Result<Option<Response>, V>> {
    let cn = text(props, "className");
    match tag {
        "div" if has(props, "row") => Some(grid(ui, props, kids)),
        "div" if has(props, "form-check") => Some(check_line(ui, props, kids)),
        "div" if has(props, "d-flex") && has(props, "flex-column") => Some(column(ui, props, kids)),
        "div" if has(props, "d-flex") && has(props, "align-items-center") => Some(ui.horizontal(|ui| draw_kids(ui, kids)).inner),
        "div" if has(props, "invalid-feedback") => Some(feedback(ui, kids)),
        // a field: its label (form-label) over the control, invalid feedback under it
        "div" if kids.iter().any(|k| (tag_is(k, "label") || tag_is(k, "p")) && node_has(k, "form-label")) => Some(field(ui, kids)),
        "input" | "textarea" if has(props, "form-control") => Some(text_field(ui, tag, props, None)),
        "select" if has(props, "form-select") => Some(select(ui, props, kids, None)),
        "button" if has(props, "btn") => Some(button(ui, props, kids)),
        "label" | "p" if has(props, "form-label") => Some(label(ui, kids).map(|_| None)),
        _ if cn.is_empty() => None,
        _ => None,
    }
}
fn draw_kids(ui: &mut egui::Ui, kids: &[Node]) -> Result<Option<Response>, V> {
    let mut first = None;
    for (i, k) in kids.iter().enumerate() {
        if matches!(k, Node::Text(t) if t.trim().is_empty()) { continue; }
        let r = ui.push_id(i, |ui| draw_node(ui, k)).inner?;
        first = first.or(r);
    }
    Ok(first)
}
/// kids stacked with a row gap (row-gap-* utilities)
fn gap_of(props: &Props) -> f32 { classes(props).iter().find(|c| c.starts_with("row-gap-")).map(|c| px(&format!(".{c}"), "row-gap")).unwrap_or(0.0) }
fn column(ui: &mut egui::Ui, props: &Props, kids: &[Node]) -> Result<Option<Response>, V> {
    let gap = gap_of(props);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut first = None;
        let mut shown = 0;
        for (i, k) in kids.iter().enumerate() {
            if matches!(k, Node::Text(t) if t.trim().is_empty()) { continue; }
            if shown > 0 { ui.add_space(gap); }
            shown += 1;
            first = first.or(ui.push_id(i, |ui| draw_node(ui, k)).inner?);
        }
        Ok(first)
    }).inner
}
/// Bootstrap's grid: a row's col-* items in lines of 12 columns at the viewport's breakpoint; the gutter (--bs-gutter-x)
/// between items, none at the row's sides (the row's negative margin takes the outer half back); row-gap between lines
fn grid(ui: &mut egui::Ui, props: &Props, kids: &[Node]) -> Result<Option<Response>, V> {
    let vw = ui.ctx().input(|i| i.content_rect().width());
    let gutter = decl(".row", "--bs-gutter-x").and_then(len).unwrap_or(24.0);
    let gap = gap_of(props);
    let mut lines: Vec<Vec<(&Node, f32)>> = vec![];
    let mut used = 13.0;
    for k in kids.iter().filter(|k| !matches!(k, Node::Text(t) if t.trim().is_empty())) {
        let sp = match k { Node::Tag { props, .. } => span(props, vw), _ => 12.0 };
        if used + sp > 12.0 { lines.push(vec![]); used = 0.0; }
        used += sp;
        lines.last_mut().unwrap().push((k, sp));
    }
    let full = ui.available_width();
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
        let mut first = None;
        for (li, items) in lines.iter().enumerate() {
            if li > 0 { ui.add_space(gap); }
            let r = ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let mut first = None;
                let mut at = 0.0;
                for (ci, (k, sp)) in items.iter().enumerate() {
                    // each item's box is sp/12 of the row plus the gutter, padded half a gutter each side; at the row's
                    // edges that half falls in the row's negative margin
                    let cell = (full + gutter) * sp / 12.0;
                    let left = if ci == 0 { 0.0 } else { gutter / 2.0 };
                    let end = at + sp >= 12.0;
                    let w = (cell - gutter / 2.0 * (if ci == 0 { 1.0 } else { 0.0 } + if end { 1.0 } else { 0.0 })).max(0.0);
                    at += sp;
                    let r = ui.push_id(("col", li, ci), |ui| ui.allocate_ui_with_layout(egui::vec2(w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.set_width(w);
                        egui::Frame::NONE.inner_margin(Margin { left: left as i8, right: if end { 0 } else { (gutter / 2.0) as i8 }, ..Margin::ZERO }).show(ui, |ui| {
                            match k { Node::Tag { kids, .. } if node_has(k, "col-12") || classes_of(k).iter().any(|c| c.starts_with("col")) => draw_kids(ui, kids), _ => draw_node(ui, k) }
                        }).inner
                    }).inner).inner?;
                    first = first.or(r);
                }
                Ok::<_, V>(first)
            }).inner?;
            first = first.or(r);
        }
        Ok(first)
    }).inner
}
fn classes_of(n: &Node) -> Vec<String> { match n { Node::Tag { props, .. } => classes(props), _ => vec![] } }

/// the text a label shows (what aria-hidden parts add, such as the required mark, is shown but not read)
fn read_text(nodes: &[Node]) -> String {
    nodes.iter().map(|n| match n { Node::Text(t) => t.clone(), Node::Tag { props, .. } if text(props, "aria-hidden") == "true" => String::new(), Node::Tag { kids, .. } => read_text(kids) }).collect()
}
/// a form label: body text, its margin under it (.form-label margin-bottom)
fn label(ui: &mut egui::Ui, kids: &[Node]) -> Result<Response, V> {
    let size = body_size();
    // CSS centres the glyphs in the line box (line-height x size): half the leading above, half below
    let galley_h = ui.fonts_mut(|f| f.row_height(&egui::FontId::proportional(size)));
    let lead = (line("body", size) - galley_h).max(0.0) / 2.0;
    ui.add_space(lead);
    let r = ui.add(egui::Label::new(RichText::new(visible_text_of(kids)).size(size).color(body_colour())).wrap());
    ui.add_space(lead + px(".form-label", "margin-bottom"));
    Ok(r)
}
/// invalid feedback: shown under a control Bootstrap marks is-invalid, in the form's invalid colour and smaller type
fn feedback(ui: &mut egui::Ui, kids: &[Node]) -> Result<Option<Response>, V> {
    ui.add_space(px(".invalid-feedback", "margin-top"));
    let size = decl(".invalid-feedback", "font-size").and_then(len).unwrap_or(14.0);
    let r = ui.add(egui::Label::new(RichText::new(text_of(kids)).size(size).color(col(".invalid-feedback", "color").unwrap_or(Color32::RED))).wrap());
    Ok(Some(r))
}
/// a field: the label, then the control it names (the label's for= is the control's id, as a browser names it; a label
/// naming no control, such as a radio group's title, names nothing), then what follows (invalid feedback)
fn field(ui: &mut egui::Ui, kids: &[Node]) -> Result<Option<Response>, V> {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut name: Option<(String, String)> = None;
        let mut control = None;
        for (i, k) in kids.iter().enumerate() {
            let Node::Tag { tag, props, kids: inner } = k else { continue };
            let r = ui.push_id(i, |ui| -> Result<Option<Response>, V> {
                if has(props, "form-label") { label(ui, inner)?; name = Some((text(props, "htmlFor"), read_text(inner).trim().to_owned())); return Ok(None); }
                let named = name.as_ref().filter(|(f, _)| !f.is_empty() && *f == text(props, "id")).map(|(_, t)| t.clone());
                match tag.as_str() {
                    "input" | "textarea" if has(props, "form-control") => text_field(ui, tag, props, named),
                    "select" if has(props, "form-select") => select(ui, props, inner, named),
                    _ => draw_node(ui, k),
                }
            }).inner?;
            if control.is_none() { control = r; }
        }
        Ok(control)
    }).inner
}

/// the frame a form-control or form-select draws: white fill, 1px border, rounded, padded; the border turns the invalid
/// colour when is-invalid, and focus colours it and adds the focus ring (box-shadow)
fn control_frame(props: &Props, sel: &str, focused: bool) -> (egui::Frame, Option<Stroke>) {
    let invalid = has(props, "is-invalid");
    let mut stroke = border(sel);
    if invalid { if let Some(c) = col(".form-control.is-invalid, .was-validated .form-control:invalid", "border-color") { stroke.color = c; } }
    let mut halo = None;
    if focused {
        let f = format!("{sel}:focus");
        if !invalid { if let Some(c) = col(&f, "border-color") { stroke.color = c; } }
        halo = ring(&f);
        if invalid { if let (Some(h), Some(c)) = (halo.as_mut(), col(".form-control.is-invalid, .was-validated .form-control:invalid", "border-color")) { h.color = c.gamma_multiply(0.25); } }
    }
    let disabled = flag(props, "disabled");
    let fill = if disabled { var("--bs-secondary-bg").and_then(colour) } else { col(sel, "background-color") }.unwrap_or(Color32::WHITE);
    let pad = sides(sel, "padding");
    (egui::Frame { fill, stroke, corner_radius: radius(sel, 0.0), inner_margin: margin(pad), ..egui::Frame::default() }, halo)
}
fn paint_halo(ui: &egui::Ui, rect: egui::Rect, halo: Option<Stroke>, round: CornerRadius) {
    if let Some(h) = halo { ui.painter().rect_stroke(rect.expand(h.width / 2.0), round, h, egui::StrokeKind::Middle); }
}
/// a text, number or multi-line field (.form-control)
fn text_field(ui: &mut egui::Ui, tag: &str, props: &Props, name: Option<String>) -> Result<Option<Response>, V> {
    let kind = text(props, "type");
    let disabled = flag(props, "disabled");
    let size = px(".form-control", "font-size");
    let id = ui.next_auto_id().with("bs-text");
    let focused = ui.memory(|m| m.has_focus(id));
    let (frame, halo) = control_frame(props, ".form-control", focused);
    // a number input holds only a number's text: anything else shows empty, as the DOM's value sanitizing leaves it
    let mut t = text(props, "value");
    if kind == "number" && !t.is_empty() && t.trim().parse::<f64>().is_err() { t.clear(); }
    let shown = t.clone();
    let rows = prop(props, "rows").and_then(|r| to_str(r).ok()?.parse::<usize>().ok()).unwrap_or(2);
    let width = ui.available_width() - frame.inner_margin.sum().x - frame.stroke.width * 2.0;
    let inner = frame.show(ui, |ui| {
        let font = egui::FontId::proportional(size);
        let edit = if tag == "textarea" { egui::TextEdit::multiline(&mut t).desired_rows(rows) } else { egui::TextEdit::singleline(&mut t) };
        let edit = edit.id(id).frame(egui::Frame::NONE).margin(Margin::ZERO).font(font).text_color(col(".form-control", "color").unwrap_or(body_colour()))
            .desired_width(width).min_size(egui::vec2(width, line(".form-control", size) * if tag == "textarea" { rows as f32 } else { 1.0 }))
            .interactive(!flag(props, "readOnly")).password(kind == "password").hint_text(text(props, "placeholder"));
        ui.add_enabled(!disabled, edit)
    });
    let r = inner.inner;
    paint_halo(ui, inner.response.rect, halo, frame.corner_radius);
    if kind == "number" { number_field(ui, r.id, props, &shown); }
    let name = name.unwrap_or_else(|| labelled_name(props));
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let (required, invalid) = (flag(props, "required"), has(props, "is-invalid"));
    ui.ctx().accesskit_node_builder(r.id, |n| {
        if !name.is_empty() { n.set_label(name.clone()); }
        if required { n.set_required(); }
        if invalid { n.set_invalid(egui::accesskit::Invalid::True); }
    });
    if r.changed() { fire(props, "onChange", control_event(props, vec![("value", s(&t)), ("type", s(&kind))]))?; }
    Ok(Some(r))
}
/// a select (.form-select): the control frame with the chosen option's text and Bootstrap's chevron; a click lists the
/// options, a pick fires onChange with the option's value. A multiple select is a list box (.form-select[multiple]):
/// every option shown in the frame, the chosen ones highlighted, a click adds or takes one away.
fn select(ui: &mut egui::Ui, props: &Props, kids: &[Node], name: Option<String>) -> Result<Option<Response>, V> {
    let multiple = flag(props, "multiple");
    let chosen: Vec<String> = match prop(props, "value") { Some(V::Arr(a)) => a.borrow().iter().map(|v| to_str(v).unwrap_or_default()).collect(), Some(V::Undef) | Some(V::Null) | None => vec![], Some(v) => vec![to_str(v).unwrap_or_default()] };
    let options: Vec<(String, String)> = kids.iter().filter_map(|k| if let Node::Tag { tag, props, kids } = k { if tag == "option" { let t = text_of(kids); Some((prop(props, "value").map(|v| to_str(v).unwrap_or_default()).unwrap_or_else(|| t.clone()), t)) } else { None } } else { None }).collect();
    let mut shown = options.iter().filter(|(v, _)| chosen.contains(v)).map(|(_, t)| t.clone()).collect::<Vec<_>>().join(", ");
    // a single select whose value names no option shows its first option, as the DOM's select does
    if !multiple && shown.is_empty() { if let Some((_, t)) = options.first() { shown = t.clone(); } }
    let size = px(".form-select", "font-size");
    let name = name.unwrap_or_else(|| labelled_name(props));
    let (required, invalid) = (flag(props, "required"), has(props, "is-invalid"));
    let list_id = ui.next_auto_id().with("bs-select-list");
    let open = egui::Popup::is_id_open(ui.ctx(), list_id);
    let (mut frame, halo) = control_frame(props, ".form-select", open);
    let w = ui.available_width();
    let tw = w - frame.inner_margin.sum().x - frame.stroke.width * 2.0;
    let mut picked: Option<String> = None;
    if multiple {
        // the list box: Bootstrap drops the chevron's room (padding-right back to padding-left)
        frame.inner_margin.right = frame.inner_margin.left;
        let tw = w - frame.inner_margin.sum().x - frame.stroke.width * 2.0;
        let shown_rows = prop(props, "size").and_then(|v| to_num(v).ok()).filter(|x| *x >= 1.0).map(|x| x as usize).unwrap_or(4);
        let inner = frame.show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.set_min_height(shown_rows as f32 * line(".form-select", size));
            let lb = ui.vertical(|ui| {
                for (v, t) in &options {
                    let on = chosen.contains(v);
                    let (rect, r) = ui.allocate_exact_size(egui::vec2(tw, line(".form-select", size)), Sense::click());
                    if on { ui.painter().rect_filled(rect, 0.0, Color32::from_gray(0xce)); }
                    ui.painter().text(rect.left_center(), egui::Align2::LEFT_CENTER, t, egui::FontId::proportional(size), body_colour());
                    let (label, sel) = (t.clone(), on);
                    r.widget_info(|| egui::WidgetInfo::selected(egui::accesskit::Role::ListBoxOption, true, sel, &label));
                    if r.clicked() { picked = Some(v.clone()); }
                }
            });
            lb.response
        });
        let r = inner.inner;
        paint_halo(ui, inner.response.rect, halo, frame.corner_radius);
        ui.ctx().accesskit_node_builder(r.id, |n| {
            n.set_role(egui::accesskit::Role::ListBox);
            n.set_multiselectable();
            if !name.is_empty() { n.set_label(name.clone()); }
            if required { n.set_required(); }
            if invalid { n.set_invalid(egui::accesskit::Invalid::True); }
        });
        if let Some(v) = picked {
            let mut xs = chosen.clone();
            if let Some(i) = xs.iter().position(|x| *x == v) { xs.remove(i); } else { xs.push(v); }
            fire(props, "onChange", control_event(props, vec![("value", arr(xs.iter().map(|x| s(x)).collect()))]))?;
        }
        return Ok(Some(r));
    }
    let inner = frame.show(ui, |ui| {
        let (rect, r) = ui.allocate_exact_size(egui::vec2(tw, line(".form-select", size)), Sense::click());
        ui.painter().text(rect.left_center(), egui::Align2::LEFT_CENTER, &shown, egui::FontId::proportional(size), col(".form-select", "color").unwrap_or(body_colour()));
        r
    });
    let rect = inner.response.rect;
    let r = inner.inner;
    // Bootstrap's chevron (its background image: a 16 x 12 down chevron, stroke #343a40, at right 0.75rem)
    let pad = sides(".form-select", "padding")[3];
    let c = egui::pos2(rect.right() - pad - 8.0, rect.center().y);
    ui.painter().add(egui::Shape::line(vec![c + egui::vec2(-6.0, -3.0), c + egui::vec2(0.0, 3.0), c + egui::vec2(6.0, -3.0)], Stroke::new(1.5, Color32::from_rgb(0x34, 0x3a, 0x40))));
    paint_halo(ui, rect, halo, frame.corner_radius);
    egui::Popup::menu(&r).id(list_id).width(rect.width()).show(|ui| {
        for (v, t) in &options { if ui.selectable_label(chosen.contains(v), RichText::new(t).size(size)).clicked() { picked = Some(v.clone()); } }
    });
    let said = shown.clone();
    ui.ctx().accesskit_node_builder(r.id, |n| {
        n.set_role(egui::accesskit::Role::ComboBox);
        if !name.is_empty() { n.set_label(name.clone()); }
        n.set_value(said.clone());
        if required { n.set_required(); }
        if invalid { n.set_invalid(egui::accesskit::Invalid::True); }
    });
    if let Some(v) = picked { fire(props, "onChange", control_event(props, vec![("value", s(&v))]))?; }
    Ok(Some(r))
}
/// a button (.btn): Bootstrap's padding, radius, border and type; its name and click as egui.rs's buttons
fn button(ui: &mut egui::Ui, props: &Props, kids: &[Node]) -> Result<Option<Response>, V> {
    let (shown, said) = (visible_text_of(kids), text_of(kids));
    let size = decl(".btn", "--bs-btn-font-size").and_then(len).unwrap_or(16.0);
    let pad = sides(".btn", "padding");
    let fill = col(".btn", "--bs-btn-bg").unwrap_or(Color32::TRANSPARENT);
    let colr = col(".btn", "--bs-btn-color").unwrap_or(body_colour());
    let stroke = Stroke::new(px(".btn", "--bs-btn-border-width"), col(".btn", "--bs-btn-border-color").unwrap_or(Color32::TRANSPARENT));
    let disabled = flag(props, "disabled");
    let r = ui.scope(|ui| {
        ui.spacing_mut().button_padding = egui::vec2(pad[1], pad[0]);
        ui.add_enabled(!disabled, egui::Button::new(RichText::new(shown).size(size).color(colr)).fill(fill).stroke(stroke).corner_radius(radius(".btn", 0.0)).min_size(egui::vec2(0.0, line(".btn", size) + pad[0] + pad[2])))
    }).inner;
    let name = if !said.is_empty() { said } else { [text(props, "aria-label"), text(props, "title")].into_iter().find(|x| !x.is_empty()).unwrap_or_default() };
    ui.ctx().accesskit_node_builder(r.id, |n| if name.is_empty() { n.clear_label() } else { n.set_label(name.clone()) });
    if r.clicked() { fire(props, "onClick", event(vec![]))?; }
    Ok(Some(r))
}
/// a checkbox, radio or switch line (.form-check, .form-switch): Bootstrap's box (1em, rounded 0.25em; a radio round; a
/// switch a 2em pill with its knob), checked in the primary colour, the label after it at the line's padding, invalid
/// feedback under it
fn check_line(ui: &mut egui::Ui, props: &Props, kids: &[Node]) -> Result<Option<Response>, V> {
    let switch = has(props, "form-switch");
    let input = kids.iter().find(|k| tag_is(k, "input"));
    let lab = kids.iter().find(|k| tag_is(k, "label"));
    let Some(Node::Tag { props: ip, .. }) = input else { return ui.vertical(|ui| draw_kids(ui, kids)).inner };
    let label_kids: &[Node] = match lab { Some(Node::Tag { kids, .. }) => kids, _ => &[] };
    let (shown, said) = (visible_text_of(label_kids), read_text(label_kids).trim().to_owned());
    let kind = text(ip, "type");
    let enabled = !flag(ip, "disabled");
    let was = flag(ip, "checked");
    let size = body_size();
    let lh = line("body", size);
    let pad = if switch { px(".form-switch", "padding-left") } else { px(".form-check", "padding-left") };
    let bw = if switch { px(".form-switch .form-check-input", "width") } else { px(".form-check-input", "width") };
    let bh = px(".form-check-input", "height");
    let r = ui.vertical(|ui| -> Result<Response, V> {
        ui.spacing_mut().item_spacing.y = 0.0;
        let galley = egui::WidgetText::from(RichText::new(shown).size(size).color(body_colour())).into_galley(ui, Some(egui::TextWrapMode::Wrap), ui.available_width() - pad, egui::TextStyle::Body);
        let h = galley.size().y.max(lh).max(px(".form-check", "min-height"));
        let (rect, mut r) = ui.allocate_exact_size(egui::vec2(pad + galley.size().x, h), if enabled { Sense::click() } else { Sense::hover() });
        let mut on = was;
        if enabled && r.clicked() && !(kind == "radio" && was) { on = !was; r.mark_changed(); }
        let role = if text(ip, "role") == "switch" { egui::accesskit::Role::Switch } else if kind == "radio" { egui::accesskit::Role::RadioButton } else { egui::accesskit::Role::CheckBox };
        let name = said.clone();
        r.widget_info(|| egui::WidgetInfo::selected(role, enabled, on, &name));
        // the box sits at the line's start (margin-left -padding), margin-top 0.25em from the line's top
        let top = rect.top() + px(".form-check-input", "margin-top");
        let left = rect.left() + if switch { 0.0 } else { 0.0 };
        let b = egui::Rect::from_min_size(egui::pos2(left, top), egui::vec2(bw, bh));
        let invalid = has(ip, "is-invalid");
        let mut edge = border(".form-check-input");
        if invalid { if let Some(c) = col(".form-check-input.is-invalid, .was-validated .form-check-input:invalid", "border-color") { edge.color = c; } }
        let primary = col(".form-check-input:checked", "background-color").unwrap_or(Color32::from_rgb(13, 110, 253));
        if on && !invalid { edge.color = col(".form-check-input:checked", "border-color").unwrap_or(primary); }
        let fill = if on { if invalid { col(".form-check-input.is-invalid, .was-validated .form-check-input:invalid", "border-color").unwrap_or(primary) } else { primary } } else { col(".form-check-input", "background-color").unwrap_or(Color32::WHITE) };
        let painter = ui.painter();
        if switch {
            let round = CornerRadius::same((bh / 2.0) as u8);
            painter.rect(b, round, fill, edge, egui::StrokeKind::Inside);
            // the knob: Bootstrap's switch image, a circle of radius 3 in a -4..4 box (3/8 of the height), dark at 25%
            // when off, white when on
            let t = ui.ctx().animate_bool(r.id, on);
            let x = egui::lerp(b.left() + bh / 2.0..=b.right() - bh / 2.0, t);
            painter.circle_filled(egui::pos2(x, b.center().y), bh * 3.0 / 8.0, if on { Color32::WHITE } else { Color32::from_black_alpha(64) });
        } else if kind == "radio" {
            painter.circle(b.center(), bh / 2.0 - edge.width / 2.0, fill, edge);
            if on { painter.circle_filled(b.center(), bh * 2.0 / 8.0, Color32::WHITE); }
        } else {
            painter.rect(b, radius(".form-check-input[type=checkbox]", bh), fill, edge, egui::StrokeKind::Inside);
            if on { let p = |x: f32, y: f32| egui::pos2(b.left() + b.width() * x / 20.0, b.top() + b.height() * y / 20.0); painter.add(egui::Shape::line(vec![p(6.0, 10.0), p(9.0, 13.0), p(15.0, 7.0)], Stroke::new(bh / 8.0, Color32::WHITE))); }
        }
        if ui.memory(|m| m.has_focus(r.id)) { if let Some(h) = ring(".form-check-input:focus") { painter.rect_stroke(b.expand(h.width / 2.0), radius(".form-check-input[type=checkbox]", bh), h, egui::StrokeKind::Middle); } }
        let tc = if invalid { col(".form-check-input.is-invalid ~ .form-check-label, .was-validated .form-check-input:invalid ~ .form-check-label", "color").unwrap_or(body_colour()) } else if enabled { body_colour() } else { body_colour().gamma_multiply(0.5) };
        painter.galley(egui::pos2(rect.left() + pad, rect.top() + (h - galley.size().y).max(0.0) / 2.0), galley, tc);
        let checked_props: Vec<(String, V)> = ip.iter().cloned().chain(std::iter::once(("kind".to_owned(), s(&kind)))).collect();
        check_validity(ui, &r, &checked_props, on);
        if on != was { fire(ip, "onChange", control_event(ip, vec![("checked", V::Bool(on)), ("type", s(if kind == "radio" { "radio" } else { "checkbox" })), ("value", prop(ip, "value").cloned().unwrap_or(s("on")))]))?; }
        // the feedback and anything else after the label
        for (i, k) in kids.iter().enumerate() { if !tag_is(k, "input") && !tag_is(k, "label") { ui.push_id(i, |ui| draw_node(ui, k)).inner?; } }
        ui.add_space(px(".form-check", "margin-bottom"));
        Ok(r)
    }).inner?;
    Ok(Some(r))
}
