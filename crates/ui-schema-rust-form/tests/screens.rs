//! Draws every demo screen headlessly for a few frames: each must draw without an error and put shapes on screen.
//! Hand-written template (the same for every translated form library); the screen list is generated.
// The egui line: Cargo features egui-0-37, egui-0-38 (with several on, the newest wins); `egui::` below names it.
#[cfg(feature = "egui-0-38")]
extern crate egui_0_38 as egui;
#[cfg(all(feature = "egui-0-37", not(any(feature = "egui-0-38"))))]
extern crate egui_0_37 as egui;
#[cfg(feature = "egui-0-38")]
extern crate eframe_0_38 as eframe;
#[cfg(all(feature = "egui-0-37", not(any(feature = "egui-0-38"))))]
extern crate eframe_0_37 as eframe;


#[path = "../examples/demo/screens.rs"]
mod screens;

use ui_schema_rust_form::{Form, Value};

#[test]
fn every_demo_screen_draws() {
    let ctx = egui::Context::default();
    let mut failures = Vec::new();
    'screens: for (name, text) in screens::SCREENS {
        let mut form = match Value::from_json(text).and_then(|s| Form::from_screen(&s)) {
            Ok(f) => f,
            Err(e) => { failures.push(format!("{name}: {e}")); continue; }
        };
        let mut shapes = 0;
        for _ in 0..3 {
            let mut drawn = Ok(());
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| { drawn = form.show(ui); });
            out.textures_delta.clear();
            if let Err(e) = drawn { failures.push(format!("{name}: {e}")); continue 'screens; }
            shapes = out.shapes.len();
        }
        if shapes == 0 { failures.push(format!("{name}: drew nothing")); }
    }
    assert!(failures.is_empty(), "{} of {} screens failed:\n{}", failures.len(), screens::SCREENS.len(), failures.join("\n"));
}

/// Reading validation errors: each invalid field by its path, with the validator's error name and context, as UI
/// Schema's store holds them (the same names and contexts as the JavaScript validators give).
#[test]
fn errors_are_read_by_field() {
    let schema = Value::from_json(r#"{"type":"object","properties":{"name":{"type":"string","minLength":3},"age":{"type":"number","minimum":18}}}"#).unwrap();
    let ctx = egui::Context::default();
    let mut read = |data: &str| {
        let mut form = Form::with(&schema, Some(&Value::from_json(data).unwrap()), true).unwrap();
        for _ in 0..3 { let mut out = ctx.run_ui(egui::RawInput::default(), |ui| { form.show(ui).unwrap(); }); out.textures_delta.clear(); }
        (form.is_valid(), form.errors().iter().map(|e| format!("{} {} {}", e.pointer(), e.error, e.context.to_json())).collect::<Vec<_>>(), form.errors_at(["name"]).len())
    };
    assert_eq!(read(r#"{"name":"a","age":3}"#), (false, vec![r#"/name min-length {"min":3}"#.to_string(), r#"/age min-length {"min":18}"#.to_string()], 1));
    assert_eq!(read(r#"{"name":"abc","age":30}"#), (true, vec![], 0));
}
