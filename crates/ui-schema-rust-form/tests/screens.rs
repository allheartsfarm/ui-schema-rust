//! Draws every demo screen headlessly for a few frames: each must draw without an error and put shapes on screen.
//! Hand-written template (the same for every translated form library); the screen list is generated.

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
