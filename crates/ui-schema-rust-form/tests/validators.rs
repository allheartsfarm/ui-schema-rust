//! An app's own validators after the standard set (Form::with_validators): UI Schema's optional email validator
//! gives `email-invalid` on a `format: "email"` field, and without it formats are not checked, as in the original.
//! Hand-written template for the form crate (convert/src/steps/writers/rust-api/).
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

fn errors(form: &mut Form) -> Vec<String> {
    let ctx = egui::Context::default();
    for _ in 0..3 { let mut out = ctx.run_ui(egui::RawInput::default(), |ui| { form.show(ui).unwrap(); }); out.textures_delta.clear(); }
    form.errors().iter().map(|e| format!("{} {}", e.pointer(), e.error)).collect()
}

#[test]
fn email_validator_is_opt_in() {
    let schema = Value::from_json(r#"{"type":"object","properties":{"email":{"type":"string","format":"email"}}}"#).unwrap();
    let bad = Value::from_json(r#"{"email":"not-an-email"}"#).unwrap();
    let good = Value::from_json(r#"{"email":"a@example.com"}"#).unwrap();
    assert_eq!(errors(&mut Form::with(&schema, Some(&bad), true).unwrap()), Vec::<String>::new());
    let email = ui_schema_rust_json_schema::email_validator().unwrap();
    assert_eq!(errors(&mut Form::with_validators(&schema, Some(&bad), true, &[email.clone()]).unwrap()), vec!["/email email-invalid".to_string()]);
    assert_eq!(errors(&mut Form::with_validators(&schema, Some(&good), true, &[email]).unwrap()), Vec::<String>::new());
}
