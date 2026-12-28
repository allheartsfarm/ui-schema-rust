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
/// The form keeps its state (what was typed, validity) between frames, as a mounted React tree does. Only one form is
/// mounted at a time on a thread; dropping a form unmounts it.
pub struct Form {
    root: V,
    values: Rc<RefCell<Value>>,
    validity: Rc<RefCell<Value>>,
}

impl Form {
    /// A form for `schema` (a JSON Schema as a [`Value`], for example from [`Value::from_json`]).
    pub fn new(schema: &Value) -> Result<Form> { Form::with(schema, None, false) }
    /// A form for `schema` starting from `data`, showing validity messages from the start when `show_validity`.
    pub fn with(schema: &Value, data: Option<&Value>, show_validity: bool) -> Result<Form> {
        let mut screen = vec![("schema", schema.0.clone()), ("showValidity", V::Bool(show_validity))];
        if let Some(d) = data { screen.push(("data", d.0.clone())); }
        Form::from_screen(&Value(rt::obj(screen)))
    }
    /// A form from a screen value `{schema, data?, showValidity?, look?}` (the shape of the demo's screen files); `look: "bootstrap"` draws it with ds-bootstrap's binding and Bootstrap's look, Material UI's otherwise.
    pub fn from_screen(screen: &Value) -> Result<Form> {
        let values = Rc::new(RefCell::new(Value::null()));
        let seen = values.clone();
        let on_store = rt::native(move |args: &[V]| { *seen.borrow_mut() = Value(rt::arg(args, 0)); Ok(V::Undef) });
        let validity = Rc::new(RefCell::new(Value::null()));
        let heard = validity.clone();
        let on_validity = rt::native(move |args: &[V]| { *heard.borrow_mut() = Value(rt::arg(args, 0)); Ok(V::Undef) });
        let props = rt::obj(vec![("screen", screen.0.clone()), ("onStore", on_store), ("onValidity", on_validity)]);
        let component = rt::export_value(crate::model::p_ao_screen_host_src_index_Screen, "Screen", "ao_screen_host_src_index_Screen");
        let root = crate::support::run(|| adapters::react::element(&[component, props]))?.0;
        Ok(Form { root, values, validity })
    }
    /// Draws the form into `ui` (call once per frame).
    pub fn show(&mut self, ui: &mut egui::Ui) -> Result<()> {
        let root = self.root.clone();
        crate::support::run(move || adapters::egui::draw(ui, &root).map(|_| V::Undef)).map(|_| ())
    }
    /// The form's values now, as plain JSON values.
    pub fn values(&self) -> Value { self.values.borrow().clone() }
    /// The form's validity now, as UI Schema's store keeps it: per field (by its keys) `__valid` and `errors`, plain JSON.
    pub fn validity(&self) -> Value { self.validity.borrow().clone() }
    /// Whether every field is valid now: no node of [`Form::validity`] has `valid: false` (the root's own `valid`
    /// stays `true` while a child is invalid, so the whole tree is read).
    pub fn is_valid(&self) -> bool { !walk_invalid(&self.validity.borrow().0) }
    /// Every validation error now, field by field in the schema's order: where it is (`path`, and
    /// [`FieldError::pointer`] as a JSON Pointer), the validator's error name (`"min-length"`, `"required"`, ...: the
    /// keys ds-material's messages are looked up by) and its `context` (such as `{"min": 3}`).
    pub fn errors(&self) -> Vec<FieldError> {
        let mut out = Vec::new();
        collect_errors(&self.validity.borrow().0, &mut Vec::new(), &mut out);
        out
    }
    /// The errors of one field (by its path), empty when it is valid.
    pub fn errors_at<K: Into<Key>>(&self, path: impl IntoIterator<Item = K>) -> Vec<FieldError> {
        let want: Vec<Key> = path.into_iter().map(Into::into).collect();
        self.errors().into_iter().filter(|e| e.path == want).collect()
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
        let _ = adapters::react::unmount().map_err(|e| Error::from_v(e));
        adapters::dnd::reset();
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
}
