//! The demo: UI Schema's own demo schemas (packages/demo-web) as forms, drawn with egui and Material 3.
//! Pick a schema on the left, fill the form in the middle, watch its values on the right.
//!
//!     cargo run --release --example demo
//!
//! Hand-written (not generated): part of the release template in convert/src/steps/writers/rust-api/; the list of
//! schemas (`screens.rs`) is generated from the screen files.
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

mod screens;

// the allocator recommended for apps (README, "Recommended app settings"): an app's choice, not a dependency of the crates
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

struct Demo { picked: usize, form: Option<Form>, error: Option<String> }

impl Demo {
    fn open(&mut self, i: usize) {
        self.picked = i;
        self.form = None; // unmount the last form before mounting the next
        self.error = None;
        match Value::from_json(screens::SCREENS[i].1).and_then(|s| Form::from_screen(&s)) {
            Ok(f) => self.form = Some(f),
            Err(e) => self.error = Some(e.to_string()),
        }
    }
}

impl eframe::App for Demo {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let mut pick = None;
        egui::Panel::left("schemas").resizable(true).show(ui, |ui| {
            ui.heading("Schemas");
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, (name, _)) in screens::SCREENS.iter().enumerate() {
                    if ui.selectable_label(i == self.picked, *name).clicked() { pick = Some(i); }
                }
            });
        });
        egui::Panel::right("values").resizable(true).show(ui, |ui| {
            ui.heading("Values");
            let text = self.form.as_ref().map(|f| f.values().to_json()).unwrap_or_default();
            egui::ScrollArea::vertical().show(ui, |ui| { ui.monospace(text); });
        });
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                if let Some(e) = &self.error { ui.colored_label(egui::Color32::RED, e); }
                if let Some(f) = &mut self.form { if let Err(e) = f.show(ui) { self.error = Some(e.to_string()); } }
            });
        });
        if let Some(i) = pick { self.open(i); }
    }
}

fn main() -> eframe::Result {
    let mut demo = Demo { picked: 0, form: None, error: None };
    demo.open(0);
    eframe::run_native("ui-schema-rust: UI Schema forms in egui", eframe::NativeOptions::default(), Box::new(|_| Ok(Box::new(demo))))
}
