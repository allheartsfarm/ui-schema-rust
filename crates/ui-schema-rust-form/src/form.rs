//! A UI Schema form drawn with egui: the translated React widgets (UI Schema's `react` and `ds-material` packages, with
//! the demo's binding) rendered by the Rust React runtime, Material UI's parts drawn with egui-material3.
//!
//! Hand-written (not generated): part of the release template in convert/src/steps/writers/rust-api/. It only builds
//! the root element and hands it to the egui adapter; every widget, plugin and validator under it is translated code.
use crate::adapters;
use crate::rt::{self, V};
use crate::support::{Error, Result, Value};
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
    /// Whether every field is valid now (no `"__valid": false` anywhere in [`Form::validity`]).
    pub fn is_valid(&self) -> bool { !self.validity.borrow().to_json().replace(' ', "").contains("\"__valid\":false") }
}

impl Drop for Form {
    fn drop(&mut self) { let _ = adapters::react::unmount().map_err(|e| Error::from_v(e)); }
}
