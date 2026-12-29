// The library widgets egui draws for the date-time and color-picker adapter types (crate feature "ui-egui"): the
// ao-date element adapters/pickers.rs renders for every Material UI date picker, and the ao-color element
// adapters/color.rs renders for react-color's and react-colorful's pickers.
// - ao-date: its label, a text field showing the value in the field format (hinted with Material UI's placeholder,
//   MM/DD/YYYY ...), and a button named as Material UI names its own ("Choose date, selected date is Jun 15, 2026")
//   that opens a calendar (month, previous and next month, the days as buttons) and, for times, the hours, minutes
//   (every 5) and AM/PM as buttons. A whole value typed or pasted in the field, a picked day or time, or an emptied
//   field goes to the element's onCommit; text typed key by key is given once it reads as a whole valid value. Static
//   pickers show the calendar (or clock) without the button.
// - ao-color: its parts in the original's order: swatches as buttons named as react-color titles them, text, fields
//   (react-color's EditableInput, react-colorful's HexColorInput) followed by their labels, the saturation area and
//   the hue and alpha bars (react-colorful's as named sliders that also take the arrow keys). Each touch (a click, a
//   change, a key, a press or move at a place in an area) goes to onPart(index, touch); color.rs answers it.
use crate::adapters::react::Node;
use crate::rt::*;
use egui::Response;

fn prop<'a>(props: &'a [(String, V)], k: &str) -> Option<&'a V> { props.iter().find(|(x, _)| x == k).map(|(_, v)| v) }
fn flag(props: &[(String, V)], k: &str) -> bool { prop(props, k).map(truthy).unwrap_or(false) }
fn text(props: &[(String, V)], k: &str) -> String { match prop(props, k) { None | Some(V::Undef) | Some(V::Null) => String::new(), Some(v) => to_str(v).unwrap_or_default() } }
fn num(props: &[(String, V)], k: &str) -> Option<i64> { match prop(props, k) { Some(V::Num(x)) => Some(*x as i64), _ => None } }
fn text_of(nodes: &[Node]) -> String { nodes.iter().map(|n| match n { Node::Text(t) => t.clone(), Node::Tag { kids, .. } => text_of(kids) }).collect() }
fn fire(props: &[(String, V)], name: &str, arg: V) -> Result<(), V> { if let Some(f @ V::Func(_)) = prop(props, name) { call(f, &[arg])?; } Ok(()) }
// a date of the field's day (and time) written in its language by a format of the pickers' adapter (fullDate "DD",
// fullTime "t", "LLLL yyyy"): the picker's `write` (adapters/pickers.rs) asks the adapter
fn written(props: &[(String, V)], y: i64, m: i64, d: i64, h: i64, mi: i64, fmt: &str) -> String {
    match prop(props, "write") { Some(f @ V::Func(_)) => call(f, &[n(y as f64), n(m as f64), n(d as f64), n(h as f64), n(mi as f64), s(fmt)]).and_then(|v| to_str(&v)).unwrap_or_default(), _ => String::new() }
}
// the days of a month (1..12), and the weekday its first day falls on (0 Sunday), by the language's calendar arithmetic
fn days_in_month(y: i64, m: i64) -> i64 { use crate::adapters::intl::days_from_civil as d; let (ny, nm) = if m >= 12 { (y + 1, 1) } else { (y, m + 1) }; d(ny, nm, 1) - d(y, m, 1) }

// ---- dates ---------------------------------------------------------------------------------------------------------
#[derive(Clone, Default)]
struct DateState { open: bool, buffer: Option<String>, shown: Option<(i64, i64)>, years: bool }

/// draw an ao-date element (adapters/pickers.rs)
pub fn draw_date(ui: &mut egui::Ui, props: &[(String, V)], kids: &[Node]) -> Result<Option<Response>, V> {
    let kind = text(props, "kind");
    let variant = text(props, "variant");
    let fmt = text(props, "format");
    let shown_text = text(props, "text");
    let enabled = !flag(props, "disabled");
    let read_only = flag(props, "readOnly");
    let label = text_of(kids);
    let id = ui.id().with("ao-date");
    let mut st: DateState = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    let mut commit: Option<V> = None;
    let r = ui.vertical(|ui| -> Result<Option<Response>, V> {
        let label_r = if label.is_empty() { None } else { Some(ui.label(if flag(props, "required") { format!("{label}\u{2009}*") } else { label.clone() })) };
        let mut control = None;
        if variant != "static" {
            let r = ui.horizontal(|ui| {
                let mut t = st.buffer.clone().unwrap_or_else(|| shown_text.clone());
                let edit = egui::TextEdit::singleline(&mut t).hint_text(text(props, "placeholder")).interactive(!read_only);
                let r = ui.add_enabled(enabled, edit);
                if let Some(l) = &label_r { r.clone().labelled_by(l.id); }
                if r.changed() {
                    // a whole text at once (typed over a selection, pasted): given as it is; key by key: once it reads
                    // as a whole valid value, or is empty
                    let whole = ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Paste(_)) || matches!(e, egui::Event::Text(x) if x.chars().count() > 1)));
                    let valid = match prop(props, "check") { Some(f @ V::Func(_)) => call(f, &[s(&t)]).map(|v| truthy(&v)).unwrap_or(false), _ => t.is_empty() };
                    if whole || valid { commit = Some(obj(vec![("text", s(&t))])); st.buffer = None; } else { st.buffer = Some(t.clone()); }
                }
                if r.lost_focus() { st.buffer = None; }
                // the button Material UI puts beside the field, named as it names it
                let what = if kind == "time" { "time" } else { "date" };
                let selected = match (kind.as_str(), num(props, "year")) {
                    (_, None) => String::new(),
                    ("time", Some(_)) => format!(", selected time is {}", time_name(props)),
                    _ => format!(", selected date is {}", date_name(props)),
                };
                // Material UI's own icon on it (x-date-pickers' CalendarIcon or ClockIcon), painted as a shape: a
                // text glyph would need a font that has it, and the bundled fonts have no calendar character
                let b = ui.add_enabled(enabled && !read_only, egui::Button::new("").min_size(egui::vec2(28.0, 28.0)));
                let tint = if enabled && !read_only { ui.visuals().text_color() } else { ui.visuals().weak_text_color() };
                picker_icon(ui.painter(), egui::Rect::from_center_size(b.rect.center(), egui::vec2(20.0, 20.0)), kind == "time", tint);
                let name = format!("Choose {what}{selected}");
                ui.ctx().accesskit_node_builder(b.id, |n| n.set_label(name.clone()));
                if b.clicked() { st.open = !st.open; }
                r
            }).inner;
            control = Some(r);
        }
        // the views: inline for a static picker, else in a popup over the page (as Material UI's popper is)
        let views = |ui: &mut egui::Ui, st: &mut DateState, commit: &mut Option<V>| {
            if kind != "time" { if let Some(c) = calendar(ui, props, st) { *commit = Some(c); if variant != "static" && kind == "date" { st.open = false; } } }
            if kind != "date" && !st.years { if let Some(c) = clock(ui, props) { *commit = Some(c); if variant != "static" && kind == "time" && variant != "desktop" { st.open = false; } } }
            // a desktop time or date-time popup ends with Material UI's accept action
            if variant == "desktop" && kind != "date" && ui.button("OK").clicked() { st.open = false; }
        };
        if enabled && !read_only {
            if variant == "static" { views(ui, &mut st, &mut commit); }
            else if st.open {
                // below the field, by the overlay rules every popup shares (adapters/overlay.rs): Escape or a press
                // outside closes it, focus goes back to the field; a mobile picker's dialog is modal
                use crate::adapters::overlay;
                let anchor = control.as_ref().map(|r: &Response| r.rect).unwrap_or(egui::Rect::from_min_size(ui.cursor().min, egui::Vec2::ZERO));
                let spec = overlay::Spec::below(anchor, variant == "mobile");
                let (_, closed) = overlay::show(ui.ctx(), id.with("popup"), &spec, |ui| { egui::Frame::popup(ui.style()).show(ui, |ui| views(ui, &mut st, &mut commit)); });
                if closed.is_some() { st.open = false; } else if !st.open { overlay::close(ui.ctx(), id.with("popup")); }
            }
        }
        if let Some(h) = prop(props, "helperText").filter(|h| !matches!(h, V::Undef | V::Null)) { ui.label(egui::RichText::new(to_str(h)?).small()); }
        Ok(control)
    }).inner?;
    ui.data_mut(|d| d.insert_temp(id, st));
    if let Some(c) = commit { fire(props, "onCommit", c)?; }
    Ok(r)
}
fn date_name(props: &[(String, V)]) -> String {
    let (y, m, d) = (num(props, "year").unwrap_or(0), num(props, "month").unwrap_or(1), num(props, "day").unwrap_or(1));
    written(props, y, m.clamp(1, 12), d, 0, 0, "DD")
}
fn time_name(props: &[(String, V)]) -> String {
    let (h, m) = (num(props, "hour").unwrap_or(0), num(props, "minute").unwrap_or(0));
    // Material UI names it with the adapter's fullTime (Luxon's "t": the locale's clock, 12-hour in en-US) whatever `ampm` says
    written(props, 2000, 1, 1, h, m, "t")
}
// a month's days as buttons, with the previous and next month; answers the picked day
fn calendar(ui: &mut egui::Ui, props: &[(String, V)], st: &mut DateState) -> Option<V> {
    let today = num(props, "todayYear").zip(num(props, "todayMonth"));
    let (y, m) = st.shown.unwrap_or_else(|| match (num(props, "year"), num(props, "month")) { (Some(y), Some(m)) => (y, m), _ => today.unwrap_or((1970, 1)) });
    let mut picked = None;
    // Material UI's header: the month, the switch to the year view, then the month arrows
    let mut switch = false;
    ui.horizontal(|ui| {
        ui.label(written(props, y, m, 1, 0, 0, "LLLL yyyy"));
        let view = ui.button(if st.years { "▴" } else { "▾" });
        let name = if st.years { "year view is open, switch to calendar view" } else { "calendar view is open, switch to year view" };
        ui.ctx().accesskit_node_builder(view.id, |n| n.set_label(name));
        switch = view.clicked();
        if !st.years {
            let prev = ui.button("‹"); ui.ctx().accesskit_node_builder(prev.id, |n| n.set_label("Previous month"));
            let next = ui.button("›"); ui.ctx().accesskit_node_builder(next.id, |n| n.set_label("Next month"));
            if prev.clicked() { st.shown = Some(if m == 1 { (y - 1, 12) } else { (y, m - 1) }); }
            if next.clicked() { st.shown = Some(if m == 12 { (y + 1, 1) } else { (y, m + 1) }); }
        }
    });
    if switch { st.years = !st.years; return None; }
    if st.years {
        // the year view (Material UI's 1900 to 2099): a year keeps the month and day (the day clamped to the month)
        let mut picked = None;
        egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| ui.horizontal_wrapped(|ui| {
            for yy in 1900..=2099 { if ui.selectable_label(yy == y, yy.to_string()).clicked() { picked = Some(yy); } }
        }));
        if let Some(yy) = picked {
            st.years = false; st.shown = Some((yy, m));
            let d = num(props, "day").unwrap_or(1).min(days_in_month(yy, m));
            return Some(obj(vec![("day", arr(vec![n(yy as f64), n(m as f64), n(d as f64)]))]));
        }
        return None;
    }
    let first = (crate::adapters::intl::days_from_civil(y, m, 1) + 4).rem_euclid(7); // 0 Sunday
    let days = days_in_month(y, m);
    let chosen = (num(props, "year"), num(props, "month"), num(props, "day"));
    egui::Grid::new("ao-calendar").show(ui, |ui| {
        for w in ["S", "M", "T", "W", "T", "F", "S"] { ui.weak(w); }
        ui.end_row();
        for _ in 0..first { ui.label(""); }
        for d in 1..=days {
            let on = chosen == (Some(y), Some(m), Some(d));
            if ui.selectable_label(on, d.to_string()).clicked() { picked = Some(obj(vec![("day", arr(vec![n(y as f64), n(m as f64), n(d as f64)]))])); }
            if (first + d) % 7 == 0 { ui.end_row(); }
        }
    });
    picked
}
// hours, minutes (every 5) and AM/PM as buttons; answers the picked time
fn clock(ui: &mut egui::Ui, props: &[(String, V)]) -> Option<V> {
    let ampm = flag(props, "ampm");
    let (h, m) = (num(props, "hour").unwrap_or(0), num(props, "minute").unwrap_or(0));
    let mut picked = None;
    let at = |hh: i64, mm: i64| obj(vec![("time", arr(vec![n(hh as f64), n(mm as f64)]))]);
    ui.horizontal_wrapped(|ui| {
        let hours: Vec<i64> = if ampm { (0..12).map(|i| if i == 0 { 12 } else { i }).collect() } else { (0..24).collect() };
        for hh in hours {
            let real = if ampm { (hh % 12) + if h >= 12 { 12 } else { 0 } } else { hh };
            let label = format!("{} hours", hh);
            let r = ui.selectable_label(real == h, format!("{:02}", hh));
            ui.ctx().accesskit_node_builder(r.id, |n| n.set_label(label.clone()));
            if r.clicked() { picked = Some(at(real, m)); }
        }
    });
    ui.horizontal_wrapped(|ui| {
        for mm in (0..60).step_by(5) {
            let r = ui.selectable_label(mm == m, format!("{:02}", mm));
            let label = format!("{} minutes", mm);
            ui.ctx().accesskit_node_builder(r.id, |n| n.set_label(label.clone()));
            if r.clicked() { picked = Some(at(h, mm)); }
        }
    });
    if ampm {
        ui.horizontal(|ui| {
            if ui.selectable_label(h < 12, "AM").clicked() && h >= 12 { picked = Some(at(h - 12, m)); }
            if ui.selectable_label(h >= 12, "PM").clicked() && h < 12 { picked = Some(at(h + 12, m)); }
        });
    }
    picked
}

// ---- colours -------------------------------------------------------------------------------------------------------
#[derive(Clone, Default)]
struct FieldState { buffer: Option<String> }
// the colour a part shows: its CSS colour text, read as the page reads it (adapters/style.rs)
fn fill_of(c: &V) -> egui::Color32 {
    match crate::adapters::style::colour(&to_str(c).unwrap_or_default(), crate::adapters::style::Rgba::CLEAR) {
        Some(x) => egui::Color32::from_rgba_unmultiplied(x.r.round() as u8, x.g.round() as u8, x.b.round() as u8, (x.a * 255.0).round() as u8),
        None => egui::Color32::GRAY,
    }
}
fn hue_fill(h: f64) -> egui::Color32 { fill_of(&s(&format!("hsl({h}, 100%, 50%)"))) }
/// draw an ao-color element (adapters/color.rs): its parts in order, each touch handed to onPart(index, touch)
pub fn draw_color(ui: &mut egui::Ui, props: &[(String, V)]) -> Result<Option<Response>, V> {
    let parts: Vec<V> = match prop(props, "parts") { Some(V::Arr(xs)) => xs.borrow().clone(), _ => vec![] };
    let get = |p: &V, k: &str| property(p, &s(k)).unwrap_or(V::Undef);
    let kind_of = |p: &V| to_str(&get(p, "part")).unwrap_or_default();
    let base = ui.id().with("ao-color");
    let mut touches: Vec<(usize, V)> = vec![];
    let mut first: Option<Response> = None;
    ui.vertical(|ui| {
        let mut i = 0;
        while i < parts.len() {
            let p = &parts[i];
            let kind = kind_of(p);
            if kind == "swatch" {
                // a run of swatches wraps as a row of colour buttons, each named as the original titles it
                let start = i;
                while i < parts.len() && kind_of(&parts[i]) == "swatch" { i += 1; }
                ui.horizontal_wrapped(|ui| {
                    for (j, p) in parts[start..i].iter().enumerate() {
                        let (rect, r) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
                        ui.painter().rect_filled(rect, 3.0, fill_of(&get(p, "color")));
                        let name = to_str(&get(p, "title")).unwrap_or_default();
                        r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
                        if r.clicked() { touches.push((start + j, obj(vec![("kind", s("click"))]))); }
                    }
                });
                continue;
            }
            let id = base.with(i);
            match kind.as_str() {
                "text" => { ui.label(to_str(&get(p, "text")).unwrap_or_default()); }
                "field" => {
                    ui.horizontal(|ui| {
                        let mut st: FieldState = ui.data(|d| d.get_temp(id)).unwrap_or_default();
                        let value = to_str(&get(p, "value")).unwrap_or_default();
                        let mut t = st.buffer.clone().unwrap_or_else(|| value.clone());
                        let hint = match get(p, "placeholder") { V::Str(h) => h.to_string(), _ => String::new() };
                        let r = ui.add(egui::TextEdit::singleline(&mut t).desired_width(80.0).hint_text(hint).id(id.with("edit")));
                        if r.changed() {
                            // a whole text at once (typed over the field, pasted) is a change then leaving the field;
                            // key by key, the field keeps what is typed until it loses focus
                            let whole = ui.input(|inp| inp.events.iter().any(|e| matches!(e, egui::Event::Paste(_)) || matches!(e, egui::Event::Text(x) if x.chars().count() > 1)));
                            touches.push((i, obj(vec![("kind", s("change")), ("text", s(&t))])));
                            if whole { touches.push((i, obj(vec![("kind", s("blur")), ("text", s(&t))]))); st.buffer = None; } else { st.buffer = Some(t.clone()); }
                        }
                        if r.has_focus() {
                            for (key, up) in [(egui::Key::ArrowUp, true), (egui::Key::ArrowDown, false)] {
                                if ui.input(|inp| inp.key_pressed(key)) { touches.push((i, obj(vec![("kind", s("key")), ("up", V::Bool(up)), ("text", s(&t))]))); st.buffer = None; }
                            }
                        }
                        if r.lost_focus() { if st.buffer.take().is_some() { touches.push((i, obj(vec![("kind", s("blur")), ("text", s(&t))]))); } }
                        ui.data_mut(|d| d.insert_temp(id, st));
                        if let (V::Str(l), false) = (get(p, "label"), truthy(&get(p, "hideLabel"))) { ui.label(l.to_string()); }
                        if first.is_none() { first = Some(r); }
                    });
                }
                "toggle" => {
                    // ChromeFields' unnamed toggle between hex, rgb and hsl fields
                    let (rect, r) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "⇅", egui::FontId::proportional(14.0), ui.visuals().text_color());
                    ui.ctx().accesskit_node_builder(r.id, |nd| { nd.set_role(egui::accesskit::Role::Button); nd.set_author_id("toggle".to_string()); });
                    if r.clicked() { touches.push((i, obj(vec![("kind", s("click"))]))); }
                }
                "slider-swatch" => {
                    let offset = to_str(&get(p, "offset")).unwrap_or_default();
                    if i == 0 || kind_of(&parts[i - 1]) != "slider-swatch" { ui.add_space(4.0); }
                    let (rect, r) = ui.allocate_exact_size(egui::vec2(40.0, if truthy(&get(p, "active")) { 16.0 } else { 10.0 }), egui::Sense::click());
                    ui.painter().rect_filled(rect, 2.0, fill_of(&s(&format!("hsl(180, 50%, {}%)", to_num(&s(&offset)).unwrap_or(f64::NAN) * 100.0))));
                    ui.ctx().accesskit_node_builder(r.id, |nd| { nd.set_role(egui::accesskit::Role::Button); nd.set_author_id(format!("slider swatch {offset}")); });
                    if r.clicked() { touches.push((i, obj(vec![("kind", s("click"))]))); }
                }
                area => {
                    // the saturation area and the hue and alpha bars: a press, then each move while held, at its place in
                    // the area (react-color's calculateChange and react-colorful's Interactive work from it)
                    let vertical = to_str(&get(p, "direction")).unwrap_or_default() == "vertical";
                    let size = match area { "saturation" | "cf-saturation" => egui::vec2(200.0, 100.0), "cf-hue" | "cf-alpha" => egui::vec2(200.0, 24.0), _ => if vertical { egui::vec2(12.0, 100.0) } else { egui::vec2(200.0, 12.0) } };
                    let colorful = area.starts_with("cf-");
                    let (rect, r) = ui.allocate_exact_size(size, if colorful { egui::Sense::click_and_drag() | egui::Sense::focusable_noninteractive() } else { egui::Sense::click_and_drag() });
                    let painter = ui.painter();
                    let num = |k: &str| to_num(&get(p, k)).unwrap_or(0.0);
                    match area {
                        "saturation" | "cf-saturation" => { painter.rect_filled(rect, 4.0, hue_fill(num("h"))); }
                        "hue" | "cf-hue" => { for k in 0..12 { let f = k as f32 / 12.0; let seg = if vertical { egui::Rect::from_min_size(rect.min + egui::vec2(0.0, f * size.y), egui::vec2(size.x, size.y / 12.0)) } else { egui::Rect::from_min_size(rect.min + egui::vec2(f * size.x, 0.0), egui::vec2(size.x / 12.0, size.y)) }; painter.rect_filled(seg, 0.0, hue_fill(f as f64 * 360.0)); } }
                        _ => { painter.rect_filled(rect, 2.0, egui::Color32::from_gray(200)); }
                    }
                    let author = area.to_string();
                    let label = match get(p, "label") { V::Str(l) => Some(l.to_string()), _ => None };
                    ui.ctx().accesskit_node_builder(r.id, |nd| { nd.set_role(egui::accesskit::Role::Slider); nd.set_author_id(author.clone()); if let Some(l) = &label { nd.set_label(l.clone()); } });
                    let pressed = r.is_pointer_button_down_on() && ui.input(|inp| inp.pointer.any_pressed());
                    // held since a press on it (on or off the area, as pointer capture keeps a browser's moves coming)
                    let moved = (r.dragged() || r.is_pointer_button_down_on()) && ui.input(|inp| inp.pointer.delta() != egui::Vec2::ZERO);
                    if pressed || moved {
                        if let Some(pos) = ui.input(|inp| inp.pointer.interact_pos()) {
                            let (x, y) = ((pos.x - rect.min.x) as f64, (pos.y - rect.min.y) as f64);
                            touches.push((i, obj(vec![("kind", s("move")), ("x", n(x)), ("y", n(y)), ("w", n(size.x as f64)), ("h", n(size.y as f64))])));
                        }
                        if colorful { r.request_focus(); }
                    }
                    if colorful && r.has_focus() {
                        for (key, l, t) in [(egui::Key::ArrowLeft, -0.05, 0.0), (egui::Key::ArrowRight, 0.05, 0.0), (egui::Key::ArrowUp, 0.0, -0.05), (egui::Key::ArrowDown, 0.0, 0.05)] {
                            if ui.input(|inp| inp.key_pressed(key)) { touches.push((i, obj(vec![("kind", s("key")), ("left", n(l)), ("top", n(t))]))); }
                        }
                    }
                    if first.is_none() { first = Some(r); }
                }
            }
            i += 1;
        }
    });
    if let Some(f @ V::Func(_)) = prop(props, "onPart") { for (i, t) in touches { call(f, &[n(i as f64), t])?; } }
    Ok(first)
}

// the picker button's icon: Material UI's own shape (adapters/mui_icons.rs) with Material on; else a plain drawing of
// the same thing (a calendar page, a clock face), so no build depends on a font having the character
fn picker_icon(p: &egui::Painter, rect: egui::Rect, time: bool, tint: egui::Color32) {
    #[cfg(feature = "material3")]
    { crate::adapters::material::paint_mui_icon(p, rect, if time { "ClockIcon" } else { "CalendarIcon" }, if time { "schedule" } else { "calendar_today" }, tint); }
    #[cfg(not(feature = "material3"))]
    {
        let stroke = egui::Stroke::new(1.5, tint);
        if time {
            p.circle_stroke(rect.center(), rect.width() * 0.42, stroke);
            p.line_segment([rect.center(), rect.center() - egui::vec2(0.0, rect.height() * 0.28)], stroke);
            p.line_segment([rect.center(), rect.center() + egui::vec2(rect.width() * 0.22, 0.0)], stroke);
        } else {
            let page = rect.shrink2(egui::vec2(rect.width() * 0.1, rect.height() * 0.08));
            p.rect_stroke(page, 1.5, stroke, egui::StrokeKind::Inside);
            p.line_segment([egui::pos2(page.left(), page.top() + page.height() * 0.3), egui::pos2(page.right(), page.top() + page.height() * 0.3)], stroke);
        }
    }
}
