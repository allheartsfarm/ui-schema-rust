//! The smallest complete app: one JSON Schema drawn as a form with egui and Material 3, its values read back each frame.
//! Run: cargo run --example quickstart
//! Hand-written template (convert/src/steps/writers/rust-api/ui-quickstart.rs), copied into the release unchanged.
// The egui line: Cargo features egui-0-37, egui-0-38 (with several on, the newest wins); `egui::` below names it.
#[cfg(feature = "egui-0-38")]
extern crate egui_0_38 as egui;
#[cfg(all(feature = "egui-0-37", not(any(feature = "egui-0-38"))))]
extern crate egui_0_37 as egui;
#[cfg(feature = "egui-0-38")]
extern crate eframe_0_38 as eframe;
#[cfg(all(feature = "egui-0-37", not(any(feature = "egui-0-38"))))]
extern crate eframe_0_37 as eframe;

use ui_schema_rust_form::{Form, Value};

const SCHEMA: &str = r#"{
  "type": "object",
  "properties": {
    "name": { "type": "string", "title": "Name", "minLength": 2 },
    "email": { "type": "string", "title": "Email", "format": "email" },
    "age": { "type": "integer", "title": "Age", "minimum": 0 },
    "newsletter": { "type": "boolean", "title": "Newsletter" },
    "size": { "type": "string", "title": "Size", "enum": ["small", "medium", "large"], "widget": "Select" }
  },
  "required": ["name", "email"]
}"#;

struct App { form: Form }

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::right("values").show(ui, |ui| {
            ui.heading("Values");
            ui.monospace(self.form.values().to_json());
            ui.heading(if self.form.is_valid() { "Valid" } else { "Not valid yet" });
            ui.monospace(self.form.validity().to_json());
        });
        egui::CentralPanel::default().show(ui, |ui| {
            if let Err(e) = self.form.show(ui) { ui.colored_label(egui::Color32::RED, e.to_string()); }
        });
    }
}

fn main() -> eframe::Result<()> {
    let schema = Value::from_json(SCHEMA).expect("the schema is JSON");
    // Form::with(&schema, Some(&data), true) starts from data and shows validity messages from the start
    let form = Form::with(&schema, None, true).expect("the form is made");
    eframe::run_native("UI Schema form", eframe::NativeOptions::default(), Box::new(|_| Ok(Box::new(App { form }))))
}
