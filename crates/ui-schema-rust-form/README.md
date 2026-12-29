# ui-schema-rust-form

**Early version (0.4.1).** UI Schema forms drawn with egui and Material 3, translated to Rust by a pipeline from [UI Schema](https://github.com/ui-schema/ui-schema) at commit `7c943fef9`.
This is **not** an official UI Schema release and is not endorsed by its author.

## Use

```toml
[dependencies]
ui-schema-rust-form = "0.4.1"
egui = "0.37"
eframe = "0.37"
```

Any egui 0.37.x works as it is. For egui 0.38, turn on the feature `egui-0-38`: `ui-schema-rust-form = { version = "...", features = ["egui-0-38"] }` with `egui = "0.38"` and `eframe = "0.38"`. The crates under the form follow the form's choice, and with more than one of these features on (from any crate in the app), the newest wins.

```rust,ignore
//! The smallest complete app: one JSON Schema drawn as a form with egui and Material 3, its values read back each frame.
//! Run: cargo run --example quickstart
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
```

This is `examples/quickstart.rs` (`cargo run --example quickstart`); `--example demo` shows all of UI Schema's demo schemas. `Form::values()` gives the form's data as JSON after every frame, `Form::validity()` each field's validity and errors as UI Schema's store keeps them, `Form::is_valid()` whether the whole form is valid, and `Form::errors()` each error with its field path, error name and context.

### More validators

As in the original, the standard validators run and format checks are off. To add validators, UI Schema's optional ones or your own, pass them to `Form::with_validators`. A JavaScript app does the same with `Validator([...standardValidators, emailValidator])`. To check `format: "email"` (add `ui-schema-rust-json-schema = "0.4.1"` to your dependencies):

```rust,ignore
let email = ui_schema_rust_json_schema::email_validator()?;
let mut form = ui_schema_rust_form::Form::with_validators(&schema, None, true, &[email])?;
```

A field with `"format": "email"` then shows UI Schema's `email-invalid` error.

Part of [ui-schema-rust](https://github.com/allheartsfarm/ui-schema-rust): its README says how the crates are made, what is proven to match the original and what is still missing.

Licence: MIT. UI Schema's own MIT notice is in `NOTICE.md`.
