//! A UI Schema form drawn with egui: the translated React widgets (UI Schema's `react` and `ds-material` packages, with
//! the demo's binding) rendered by the Rust React runtime, Material UI's parts drawn with egui-material3.
//!
//! Hand-written (not generated): part of the release template in convert/src/steps/writers/rust-api/. It only builds
//! the root element and hands it to the egui adapter; every widget, plugin and validator under it is translated code.
use crate::adapters;
use crate::rt::{self, V};
use crate::support::{Error, Key, Result, Value};
use std::cell::RefCell;
use std::rc::Rc;

/// One form: a JSON Schema (and optional starting data), drawn each frame with [`Form::show`].
///
/// The form keeps its state (what was typed, validity) between frames, as a mounted React tree does. Several forms can
/// be shown at once, each with its own state (as several React roots); dropping a form unmounts it alone.
pub struct Form {
    root: V,
    values: Rc<RefCell<Heard>>,
    validity: Rc<RefCell<Heard>>,
    // room kept above the form for its first field's raised label, decided on its first draw (see show)
    label_room: Option<f32>,
}

/// how far an outlined field's raised label reaches above the field's box (Material's notched label: 12px text
/// centred on the outline, so half its 16px line)
const RAISED_LABEL: f32 = 8.0;

impl Form {
    /// A form for `schema` (a JSON Schema as a [`Value`], for example from [`Value::from_json`]).
    pub fn new(schema: &Value) -> Result<Form> { Form::with(schema, None, false) }
    /// A form for `schema` starting from `data`, showing validity messages from the start when `show_validity`.
    pub fn with(schema: &Value, data: Option<&Value>, show_validity: bool) -> Result<Form> {
        let mut screen = vec![("schema", schema.0.clone()), ("showValidity", V::Bool(show_validity))];
        if let Some(d) = data { screen.push(("data", d.0.clone())); }
        Form::from_screen(&Value(rt::obj(screen)))
    }
    /// A form like [`Form::with`] that also validates with `validators`, after the standard set: UI Schema's optional
    /// validators (such as `ui_schema_rust_json_schema::email_validator()?`, which checks `format: "email"`) and the
    /// app's own, each a validator value as UI Schema's `Validator([...])` takes it. Format checks are off unless one
    /// is passed here, as in the original.
    /// Each validator is a [`Value`] or a typed one, such as the `EmailValidator` that `email_validator()` gives.
    pub fn with_validators<T: crate::support::IntoJs + Clone>(schema: &Value, data: Option<&Value>, show_validity: bool, validators: &[T]) -> Result<Form> {
        let mut screen = vec![("schema", schema.0.clone()), ("showValidity", V::Bool(show_validity)), ("validators", rt::arr(validators.iter().map(|v| v.clone().into_js()).collect()))];
        if let Some(d) = data { screen.push(("data", d.0.clone())); }
        Form::from_screen(&Value(rt::obj(screen)))
    }
    /// A form from a screen value `{schema, data?, showValidity?, look?, validators?}` (the shape of the demo's screen files); `look: "bootstrap"` draws it with ds-bootstrap's binding and Bootstrap's look, Material UI's otherwise.
    pub fn from_screen(screen: &Value) -> Result<Form> {
        // the store's values and validity as the store keeps them (Immutable, shared with the store): plain JSON is made
        // from them only when asked for, once per new value, not on every render
        let values = Rc::new(RefCell::new(Heard::default()));
        let seen = values.clone();
        let on_store = rt::native(move |args: &[V]| { seen.borrow_mut().hear(rt::arg(args, 0)); Ok(V::Undef) });
        let validity = Rc::new(RefCell::new(Heard::default()));
        let heard = validity.clone();
        let on_validity = rt::native(move |args: &[V]| { heard.borrow_mut().hear(rt::arg(args, 0)); Ok(V::Undef) });
        let props = rt::obj(vec![("screen", screen.0.clone()), ("onStoreRaw", on_store), ("onValidityRaw", on_validity)]);
        let component = rt::export_value(crate::model::p_ao_screen_host_src_index_Screen, "Screen", "ao_screen_host_src_index_Screen");
        let root = crate::support::run(|| adapters::react::element(&[component, props]))?.0;
        Ok(Form { root, values, validity, label_room: None })
    }
    /// Draws the form into `ui` (call once per frame).
    ///
    /// A form drawn at the very top of something that clips (a panel, a scroll area, a window) starts as far down as
    /// its first field's raised label needs, so the label is never cut; with room above it the form starts where it
    /// is put. The room is decided on the first draw and kept, so scrolling never moves the form.
    pub fn show(&mut self, ui: &mut egui::Ui) -> Result<()> {
        let room = *self.label_room.get_or_insert_with(|| (RAISED_LABEL - (ui.cursor().min.y - ui.clip_rect().min.y).max(0.0)).max(0.0));
        if room > 0.0 { ui.add_space(room); }
        let root = self.root.clone();
        crate::support::run(move || adapters::egui::draw(ui, &root).map(|_| V::Undef)).map(|_| ())
    }
    /// The form's values now, as plain JSON values.
    pub fn values(&self) -> Value { self.values.borrow_mut().plain() }
    /// The form's validity now, as UI Schema's store keeps it: per field (by its keys) `__valid` and `errors`, plain JSON.
    pub fn validity(&self) -> Value { self.validity.borrow_mut().plain() }
    /// Whether every field is valid now: no node of [`Form::validity`] has `valid: false` (the root's own `valid`
    /// stays `true` while a child is invalid, so the whole tree is read).
    pub fn is_valid(&self) -> bool { !walk_invalid(&self.validity().0) }
    /// Every validation error now, field by field in the schema's order: where it is (`path`, and
    /// [`FieldError::pointer`] as a JSON Pointer), the validator's error name (`"min-length"`, `"required"`, ...: the
    /// keys ds-material's messages are looked up by) and its `context` (such as `{"min": 3}`).
    pub fn errors(&self) -> Vec<FieldError> {
        let mut out = Vec::new();
        collect_errors(&self.validity().0, &mut Vec::new(), &mut out);
        out
    }
    /// The errors of one field (by its path), empty when it is valid.
    pub fn errors_at<K: Into<Key>>(&self, path: impl IntoIterator<Item = K>) -> Vec<FieldError> {
        let want: Vec<Key> = path.into_iter().map(Into::into).collect();
        self.errors().into_iter().filter(|e| e.path == want).collect()
    }
}

/// a value the form's host hands over after every render (the store's values or validity, as the store keeps them) and
/// its plain JSON, made when first asked for and kept until the host hands over another value
#[derive(Default)]
struct Heard { raw: Option<V>, plain: Option<Value> }
impl Heard {
    fn hear(&mut self, v: V) {
        if self.raw.as_ref().is_some_and(|r| rt::strict_eq(r, &v)) { return; }
        self.raw = Some(v); self.plain = None;
    }
    /// as the JavaScript host reads it: `v && v.toJS ? v.toJS() : v ?? null`
    fn plain(&mut self) -> Value {
        if let Some(p) = &self.plain { return p.clone(); }
        let v = self.raw.clone().unwrap_or(V::Null);
        let p = crate::support::run(move || {
            if rt::truthy(&v) && rt::truthy(&rt::member_lit(&v, "toJS")?) { rt::method_call(&v, &rt::s("toJS"), &[], false, false, "v.toJS") }
            else if matches!(v, V::Undef) { Ok(V::Null) } else { Ok(v) }
        }).unwrap_or_else(|_| Value::null());
        self.plain = Some(p.clone());
        p
    }
}

/// One validation error of one field, read from the store's validity.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldError {
    /// the field's keys from the form's root (property names and array indexes)
    pub path: Vec<Key>,
    /// the validator's error name, such as `"min-length"`, `"required"` or `"type"`
    pub error: String,
    /// details the message is filled from, such as `{"min": 3}` (`null` when the validator gave none)
    pub context: Value,
}

impl FieldError {
    /// The field's path as a JSON Pointer (`""` for the root, `"/tags/0"` for the first tag).
    pub fn pointer(&self) -> String {
        self.path.iter().map(|k| match k { Key::Name(t) => format!("/{}", t.replace('~', "~0").replace('/', "~1")), Key::Index(i) => format!("/{i}") }).collect()
    }
}

/// the children of a validity node, keyed by property name (object) or index (array)
fn children(node: &V) -> Vec<(Key, V)> {
    match rt::property(node, &rt::s("children")).unwrap_or(V::Undef) {
        V::Obj(o) => { let o = o.borrow(); o.keys.iter().cloned().zip(o.vals.iter().cloned()).map(|(k, v)| (Key::Name(k.to_string()), v)).collect() }
        V::Arr(xs) => xs.borrow().iter().cloned().enumerate().map(|(i, v)| (Key::Index(i as f64), v)).collect(),
        _ => vec![],
    }
}

fn walk_invalid(node: &V) -> bool {
    matches!(rt::property(node, &rt::s("valid")), Ok(V::Bool(false))) || children(node).iter().any(|(_, c)| walk_invalid(c))
}

fn collect_errors(node: &V, path: &mut Vec<Key>, out: &mut Vec<FieldError>) {
    if let Ok(V::Arr(errs)) = rt::property(node, &rt::s("errors")) {
        for e in errs.borrow().iter() {
            let error = match rt::property(e, &rt::s("error")) { Ok(V::Str(t)) => t.to_string(), _ => continue };
            let context = Value(match rt::property(e, &rt::s("context")) { Ok(V::Undef) | Err(_) => V::Null, Ok(c) => c });
            out.push(FieldError { path: path.clone(), error, context });
        }
    }
    for (k, c) in children(node) { path.push(k); collect_errors(&c, path, out); path.pop(); }
}

impl Drop for Form {
    fn drop(&mut self) {
        // this form's tree alone: other forms drawn on the thread stay mounted (unmount_root resets its drag state too)
        let _ = adapters::react::unmount_root(adapters::react::root_key(&self.root)).map_err(|e| Error::from_v(e));
    }
}

#[cfg(test)]
mod interactions {
    use super::*;

    fn play(screen: &str, steps: &[&[&str]]) -> String {
        let form = Form::from_screen(&Value::from_json(screen).unwrap()).unwrap();
        let events: Vec<_> = steps.iter().map(|parts| {
            rt::arr(parts.iter().map(|part| rt::s(part)).collect())
        }).collect();
        crate::support::run(|| adapters::egui::drive(&form.root, &events)).unwrap();
        assert!(!adapters::dnd::is_dragging());
        form.values().to_json()
    }

    #[test]
    fn boolean_initial_values_and_clicks() {
        let demo = include_str!("../screens/demoSimples.schemaSimBoolean.json");
        let click: &[&str] = &["click", "switch", "widget.title"];
        assert_eq!(play(demo, &[]), "false");
        assert_eq!(play(demo, &[click]), "true");
        assert_eq!(play(demo, &[click, click]), "false");
        for initial in [true, false] {
            let screen = format!(r#"{{"schema":{{"type":"boolean","default":{}}},"data":{initial}}}"#, !initial);
            assert_eq!(play(&screen, &[]), initial.to_string());
        }
        assert_eq!(play(r#"{"schema":{"type":"boolean","default":true}}"#, &[]), "true");
    }

    #[test]
    fn radio_round_trip() {
        let demo = include_str!("../screens/demoSimples.schemaSimRadio.json");
        for label in ["Left", "Center", "Right"] {
            assert_eq!(play(demo, &[&["click", "radio", label]]), format!("{:?}", label.to_lowercase()));
        }
    }

    #[test]
    fn sortable_rows_use_the_dedicated_handle() {
        let demo = include_str!("../screens/sortableList.json");
        let drag: &[&str] = &["drag", "First"];
        let drop: &[&str] = &["drop", "Second"];
        let over: &[&str] = &["over", "Second"];
        let space: &[&str] = &["key", "First", "Space"];
        let down: &[&str] = &["key", "First", "ArrowDown"];
        let original = play(demo, &[]);
        let expected = r#"[{"_bid":"item-b","headline":"Second","content":"two"},{"_bid":"item-a","headline":"First","content":"one"}]"#;
        assert_eq!(play(demo, &[drag, drop]), expected);
        assert_eq!(play(demo, &[drag, over, drop]), expected);
        assert_eq!(play(demo, &[space, down, space]), expected);
        assert_eq!(play(demo, &[space, down, &["key", "First", "Escape"]]), original);
    }

    /// An array item's validation error is read by its path, when the binding draws arrays (UI Schema's demo binding
    /// lists them with GenericList; an add-on demo's binding may leave arrays out, so this test lives with the form).
    #[test]
    fn array_item_errors_are_read_by_path() {
        let schema = Value::from_json(r#"{"type":"object","properties":{"tags":{"type":"array","items":{"type":"string","maxLength":2}}}}"#).unwrap();
        let ctx = egui::Context::default();
        let mut read = |data: &str| {
            let mut form = Form::with(&schema, Some(&Value::from_json(data).unwrap()), true).unwrap();
            for _ in 0..3 { let mut out = ctx.run_ui(egui::RawInput::default(), |ui| { form.show(ui).unwrap(); }); out.textures_delta.clear(); }
            (form.is_valid(), form.errors().iter().map(|e| format!("{} {} {}", e.pointer(), e.error, e.context.to_json())).collect::<Vec<_>>())
        };
        assert_eq!(read(r#"{"tags":["abc","x"]}"#), (false, vec![r#"/tags/0 max-length {"max":2}"#.to_string()]));
        assert_eq!(read(r#"{"tags":["x"]}"#), (true, vec![]));
    }
    /// An app's own theme (adapters::material::set_app_theme) outlives the forms' setup on their first draw, and every
    /// colour a component names (a slider's primary, the text greys) comes from it, not from the built-in look.
    #[test]
    fn an_app_theme_outlives_the_first_draw() {
        use crate::adapters::material::{role_color, set_app_theme, ColorRole, MaterialTheme};
        let red = egui::Color32::from_rgb(200, 0, 0);
        let ctx = egui::Context::default();
        let mut theme = MaterialTheme::baseline(false);
        theme.colors.set(ColorRole::Primary, red);
        set_app_theme(&ctx, theme);
        let schema = Value::from_json(r#"{"type":"object","properties":{"count":{"type":"integer","title":"Count","minimum":1,"maximum":5,"widget":"NumberSlider"}}}"#).unwrap();
        let mut form = Form::new(&schema).unwrap();
        for _ in 0..3 { let mut out = ctx.run_ui(Default::default(), |ui| { form.show(ui).unwrap(); }); out.textures_delta.clear(); }
        assert_eq!(MaterialTheme::of(&ctx).color(ColorRole::Primary), red, "the context keeps the app's theme");
        assert_eq!(role_color("primary"), Some(red), "components' named colours come from the app's theme");
    }

    /// A filled first field at the very top of a clipping panel: its raised label is drawn whole, inside the panel
    /// (a picture check over what the frame paints); with room above, the form is not moved.
    #[test]
    fn first_field_label_is_not_cut_at_the_top() {
        let schema = Value::from_json(r#"{"type":"object","properties":{"customer":{"type":"string","title":"Customer"}}}"#).unwrap();
        let data = Value::from_json(r#"{"customer":"Sam Example"}"#).unwrap();
        let ctx = egui::Context::default();
        let run = |form: &mut Form, top: f32| {
            let mut found = None;
            for _ in 0..4 {
                let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0))), ..Default::default() };
                let mut out = ctx.run_ui(input, |ui| {
                    let panel = egui::Rect::from_min_size(egui::pos2(0.0, 40.0), egui::vec2(380.0, 240.0));
                    ui.scope_builder(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(egui::pos2(0.0, 40.0 + top), egui::vec2(380.0, 240.0 - top))).id_salt("panel"), |ui| {
                        ui.set_clip_rect(panel);
                        form.show(ui).unwrap();
                    });
                });
                found = out.shapes.iter().find_map(|c| match &c.shape {
                    egui::epaint::Shape::Text(t) if t.galley.job.text.starts_with("Customer") => Some((c.clip_rect, t.pos.y + t.galley.rect.min.y)),
                    _ => None,
                });
                out.textures_delta.clear();
            }
            found.expect("the label is painted")
        };
        // at the very top of the panel: the label's top is inside the panel
        let mut f = Form::with(&schema, Some(&data), false).unwrap();
        let (clip, label_top) = run(&mut f, 0.0);
        assert!(label_top >= clip.min.y - 0.5, "label top {label_top} above the panel's top {}", clip.min.y);
        // with 20px above it, the form stays where it is put (no extra room)
        let mut g = Form::with(&schema, Some(&data), false).unwrap();
        let (_, label_top2) = run(&mut g, 20.0);
        assert!((label_top2 - (label_top + 20.0 - RAISED_LABEL)).abs() < 1.0, "with room the form is not moved: {label_top2} vs {label_top}");
    }

    /// Several forms at once, as several React roots: each keeps its own values, errors and focus; dropping one leaves
    /// the others as they were, and they go on taking typing.
    #[test]
    fn several_forms_keep_their_own_state() {
        let schema = Value::from_json(r#"{"type":"object","properties":{"name":{"type":"string","title":"Name","minLength":3},"city":{"type":"string","title":"City"}}}"#).unwrap();
        let ctx = egui::Context::default();
        let (w, col) = (900.0f32, 300.0f32);
        // one frame: each form in its own column, with these events
        let frame = |forms: &mut [Option<Form>], events: Vec<egui::Event>| {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, 600.0))), events, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                for (i, f) in forms.iter_mut().enumerate() {
                    let Some(f) = f else { continue };
                    let rect = egui::Rect::from_min_size(egui::pos2(i as f32 * col, 0.0), egui::vec2(col - 10.0, 600.0));
                    ui.scope_builder(egui::UiBuilder::new().max_rect(rect).id_salt(("form", i)), |ui| f.show(ui).unwrap());
                }
            });
            out.textures_delta.clear();
        };
        let click = |x: f32, y: f32| { let pos = egui::pos2(x, y); vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() }, egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() }] };
        let typed = |t: &str| vec![egui::Event::Text(t.to_string())];
        let name = |f: &Option<Form>| f.as_ref().map(|f| f.values().to_json()).unwrap_or_default();
        let mut forms: Vec<Option<Form>> = (0..3).map(|i| Some(Form::with(&schema, Some(&Value::from_json(&format!(r#"{{"city":"c{i}"}}"#)).unwrap()), true).unwrap())).collect();
        for _ in 0..3 { frame(&mut forms, vec![]); }
        // each starts from its own data
        assert_eq!((name(&forms[0]), name(&forms[1]), name(&forms[2])), (r#"{"city":"c0"}"#.into(), r#"{"city":"c1"}"#.into(), r#"{"city":"c2"}"#.into()));
        // focus the first field of form 0 and type, then form 1, then form 2: each gets only its own typing
        for (i, text) in ["Ann", "Bo", "Cyd"].iter().enumerate() {
            frame(&mut forms, click(i as f32 * col + 100.0, 30.0));
            frame(&mut forms, typed(text));
            for _ in 0..3 { frame(&mut forms, vec![]); }
        }
        assert_eq!(name(&forms[0]), r#"{"city":"c0","name":"Ann"}"#);
        assert_eq!(name(&forms[1]), r#"{"city":"c1","name":"Bo"}"#);
        assert_eq!(name(&forms[2]), r#"{"city":"c2","name":"Cyd"}"#);
        // errors stay with their form: only "Bo" is too short
        let errs = |f: &Option<Form>| f.as_ref().unwrap().errors().iter().map(|e| format!("{} {}", e.pointer(), e.error)).collect::<Vec<_>>();
        assert_eq!(errs(&forms[0]), Vec::<String>::new());
        assert_eq!(errs(&forms[1]), vec!["/name min-length".to_string()]);
        assert_eq!(errs(&forms[2]), Vec::<String>::new());
        // the focused field (form 2's) keeps the keys: more typing goes there alone
        frame(&mut forms, typed("e"));
        for _ in 0..2 { frame(&mut forms, vec![]); }
        assert_eq!(name(&forms[2]), r#"{"city":"c2","name":"Cyde"}"#);
        assert_eq!(name(&forms[0]), r#"{"city":"c0","name":"Ann"}"#);
        // drop form 0: forms 1 and 2 keep their state and take typing
        forms[0] = None;
        for _ in 0..2 { frame(&mut forms, vec![]); }
        assert_eq!(name(&forms[1]), r#"{"city":"c1","name":"Bo"}"#);
        frame(&mut forms, click(col + 100.0, 30.0));
        frame(&mut forms, typed("b"));
        for _ in 0..3 { frame(&mut forms, vec![]); }
        assert_eq!(name(&forms[1]), r#"{"city":"c1","name":"Bob"}"#);
        assert_eq!(errs(&forms[1]), Vec::<String>::new());
        assert_eq!(name(&forms[2]), r#"{"city":"c2","name":"Cyde"}"#);
        // a new form after one was dropped starts fresh, not with the dropped form's state
        forms[0] = Some(Form::with(&schema, None, true).unwrap());
        for _ in 0..3 { frame(&mut forms, vec![]); }
        assert_eq!(name(&forms[0]), "{}");
        assert_eq!(name(&forms[1]), r#"{"city":"c1","name":"Bob"}"#);
    }
}
