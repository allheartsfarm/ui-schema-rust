//! # ui-schema-rust-form: `@ui-schema/ao-screen-host`, drawn with egui
//!
//! A UI Schema form drawn with egui and Material 3: UI Schema's widgets (ds-material), engine and dictionary, bound as UI Schema's demo binds them. `Form::new(&schema)`, then `form.show(ui)` once per frame.
//!
//! Part of ui-schema-rust, an unofficial Rust translation of UI Schema: [UI Schema](https://github.com/ui-schema/ui-schema)'s `@ui-schema/ao-screen-host`
//! translated by a pipeline (source -> BPMN step models -> Rust), not by hand, at commit `7c943fef9`.
//! It is not an official UI Schema release. Its exports keep the original's names in snake_case; see the repository's
//! README.md for how it is made and what is proven to match.
#![allow(clippy::all)]
// The egui line: Cargo features egui-0-37, egui-0-38 (with several on, the newest wins); `egui::` below names it.
#[cfg(feature = "egui-0-38")]
extern crate egui_0_38 as egui;
#[cfg(all(feature = "egui-0-37", not(any(feature = "egui-0-38"))))]
extern crate egui_0_37 as egui;
#[cfg(not(any(feature = "egui-0-38", feature = "egui-0-37")))]
compile_error!("choose an egui line: turn on one of the features egui-0-37, egui-0-38");


#[doc(hidden)]
pub use ui_schema_rust_runtime::{adapters, bridge, rt};
// the runtime's macros the translated code names through crate:: (constant text made once)
#[doc(hidden)]
pub use ui_schema_rust_runtime::{by_name, lit};
#[doc(hidden)]
pub use ui_schema_rust_runtime::slot;
#[doc(hidden)]
pub use ui_schema_rust_runtime::method_at;
#[doc(hidden)]
pub mod model;

/// The typed values and calls, the runtime's own; calls register this crate's model (and its dependencies') first.
#[doc(hidden)]
pub mod support {
    pub use ui_schema_rust_runtime::support::*;
    pub fn call(f: crate::rt::ProcFn, args: Vec<crate::rt::V>) -> Result<Value> { crate::register(); ui_schema_rust_runtime::support::call(f, args) }
    pub fn value_of(f: crate::rt::ProcFn) -> Result<Value> { crate::register(); ui_schema_rust_runtime::support::value_of(f) }
    pub fn run(f: impl FnOnce() -> crate::rt::R) -> Result<Value> { crate::register(); ui_schema_rust_runtime::support::run(f) }
}
pub use support::{Error, Key, Result, Value};

/// The translated library's raw values and calls, for the generated tests (not part of the public API).
#[doc(hidden)]
pub mod __translated {
    pub use ui_schema_rust_runtime::support::__translated::*;
    pub fn call_process(id: &str, args: &[crate::rt::V]) -> crate::rt::R { crate::register(); ui_schema_rust_runtime::support::__translated::call_process(id, args) }
    pub fn export_value(id: &str, name: &str) -> crate::rt::R { crate::register(); ui_schema_rust_runtime::support::__translated::export_value(id, name) }
    pub fn class_value(id: &str) -> crate::rt::R { crate::register(); ui_schema_rust_runtime::support::__translated::class_value(id) }
    pub fn class_new(id: &str, args: &[crate::rt::V]) -> crate::rt::R { crate::register(); ui_schema_rust_runtime::support::__translated::class_new(id, args) }
}

mod form;
pub use form::{FieldError, Form};
/// With the `fonts-as-files` feature: the Material fonts are not inside the binary; load the files `FONT_FILES` names
/// (a web app fetches and caches them) and hand them to `provide_fonts`, before or after the first frame.
#[cfg(feature = "fonts-as-files")]
pub use ui_schema_rust_runtime::adapters::material::{provide_fonts, FONT_FILES};

/// Joins this crate's model (after its dependencies') to the runtime's registry; the typed calls do it themselves.
pub fn register() {
    thread_local! { static DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    if DONE.with(|d| d.replace(true)) { return; }
    ui_schema_rust::register();
    ui_schema_rust_dictionary::register();
    #[cfg(feature = "bootstrap")] ui_schema_rust_ds_bootstrap::register();
    ui_schema_rust_ds_material::register();
    ui_schema_rust_engine::register();
    ui_schema_rust_json_pointer::register();
    ui_schema_rust_json_schema::register();
    #[cfg(feature = "drag")] ui_schema_rust_kit_dnd::register();
    #[cfg(feature = "drag")] ui_schema_rust_material_dnd::register();
    #[cfg(feature = "pickers")] ui_schema_rust_material_pickers::register();
    ui_schema_rust_pro::register();
    ui_schema_rust_runtime::model::register(ui_schema_rust_runtime::model::Model { name: "@ui-schema/ao-screen-host", process: model::process, class: model::class, library_class: model::library_class, react_error_handler: model::react_error_handler, param_keys: model::param_keys, live_objects: model::LIVE_OBJECTS, init_library: model::init_library, init_module: model::init_module });
}
#[cfg(not(feature = "drag"))]
mod off_ui_schema_rust_kit_dnd;
#[cfg(not(feature = "pickers"))]
mod off_ui_schema_rust_material_pickers;
#[cfg(not(feature = "drag"))]
mod off_ui_schema_rust_material_dnd;
#[cfg(not(feature = "bootstrap"))]
mod off_ui_schema_rust_ds_bootstrap;
