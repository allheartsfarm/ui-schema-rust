// UI Schema's form (ui-schema-rust-form, published API): bench <screen.json> draw|draw_type [runs]
// draw: Form::from_screen + egui frames until egui stops asking for one (at most 8); draw_type: then focus the textbox
// "Field 0" (AccessKit), select all, type "changed", frames until settled. Checks Form::values().f0.
use ui_schema_rust_form::{Form, Value};
use egui::accesskit as ak;
use std::time::Instant;
fn frame(ctx: &egui::Context, form: &mut Form, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput { events, screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1024.0, 768.0))), ..Default::default() };
    ctx.run_ui(input, |ui| { egui::ScrollArea::vertical().show(ui, |ui| { form.show(ui).unwrap(); }); })
}
fn settle(ctx: &egui::Context, form: &mut Form, events: Vec<egui::Event>) -> (egui::FullOutput, usize) {
    let mut out = frame(ctx, form, events); let mut n = 1;
    while n < 8 && out.viewport_output.values().any(|v| v.repaint_delay.is_zero()) { out = frame(ctx, form, vec![]); n += 1; }
    (out, n)
}
fn find(out: &egui::FullOutput, label: &str) -> Option<ak::NodeId> {
    let nodes: std::collections::HashMap<ak::NodeId, &ak::Node> = out.platform_output.accesskit_update.as_ref()?.nodes.iter().map(|(i, n)| (*i, n)).collect();
    fn text(nodes: &std::collections::HashMap<ak::NodeId, &ak::Node>, id: ak::NodeId) -> String {
        let Some(n) = nodes.get(&id) else { return String::new() };
        if let Some(l) = n.label() { return l.to_string(); }
        if let Some(v) = n.value() { return v.to_string(); }
        n.children().iter().map(|c| text(nodes, *c)).collect::<Vec<_>>().join("")
    }
    nodes.iter().find(|(_, n)| n.role() == ak::Role::TextInput && (n.label().as_deref() == Some(label) || n.labelled_by().iter().any(|l| text(&nodes, *l).trim_end_matches([' ', '*']).trim() == label))).map(|(i, _)| *i)
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (file, case, runs) = (a[1].clone(), a[2].clone(), a.get(3).and_then(|x| x.parse().ok()).unwrap_or(15usize));
    let screen = Value::from_json(&std::fs::read_to_string(&file).unwrap()).unwrap();
    let mut frames = 0;
    let mut one = || -> (f64, f64, String) {
        let ctx = egui::Context::default(); ctx.enable_accesskit();
        let t = Instant::now();
        let mut form = Form::from_screen(&screen).unwrap();
        let (out, n) = settle(&ctx, &mut form, vec![]); frames = n;
        let draw = t.elapsed().as_secs_f64() * 1000.0;
        if case == "draw" { return (draw, 0.0, String::new()); }
        if case == "idle" { let t = Instant::now(); for _ in 0..10 { frame(&ctx, &mut form, vec![]); } return (draw, t.elapsed().as_secs_f64() * 100.0, String::new()); }
        let id = match find(&out, "Field 0") { Some(i) => i, None => { for (i, n) in out.platform_output.accesskit_update.as_ref().unwrap().nodes.iter().take(40) { eprintln!("{:?} {:?} {:?} {:?}", i, n.role(), n.label(), n.labelled_by()); } panic!("Field 0 textbox") } };
        let t = Instant::now();
        let act = |a| egui::Event::AccessKitActionRequest(ak::ActionRequest { action: a, target_tree: ak::TreeId::ROOT, target_node: id, data: None });
        settle(&ctx, &mut form, vec![act(ak::Action::Focus)]);
        let k = |key| vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::COMMAND }, egui::Event::Key { key, physical_key: None, pressed: false, repeat: false, modifiers: egui::Modifiers::COMMAND }];
        settle(&ctx, &mut form, k(egui::Key::A));
        settle(&ctx, &mut form, vec![egui::Event::Text("changed".into())]);
        let mut typed = t.elapsed().as_secs_f64() * 1000.0;
        // AO_CHECK=1: edit two more fields after the first and check every edit shows in the values and on screen
        if std::env::var_os("AO_CHECK").is_some() {
            for (label, key, text) in [("Field 5", "f5", "five"), ("Field 13", "f13", "thirteen"), ("Field 0", "f0", "zero"), ("Field 5", "f5", "x"), ("Field 0", "f0", "z")] {
                let (out, _) = settle(&ctx, &mut form, vec![]);
                let Some(id) = find(&out, label) else { panic!("no {label}") };
                let act = |a| egui::Event::AccessKitActionRequest(ak::ActionRequest { action: a, target_tree: ak::TreeId::ROOT, target_node: id, data: None });
                settle(&ctx, &mut form, vec![act(ak::Action::Focus)]);
                settle(&ctx, &mut form, k(egui::Key::A));
                let (out, _) = settle(&ctx, &mut form, vec![egui::Event::Text(text.into())]);
                let got = form.values().get(key).as_str().unwrap_or_default();
                let want = if key == "f0" { text.to_string() } else { text.to_string() };
                let shown = out.platform_output.accesskit_update.as_ref().unwrap().nodes.iter().find(|(i, _)| *i == id).and_then(|(_, n)| n.value().map(|v| v.to_string())).unwrap_or_default();
                eprintln!("check {label}: value {got:?} shown {shown:?}");
                assert_eq!(got, want, "{label} value"); assert_eq!(shown, want, "{label} shown");
            }
            if let Ok(path) = std::env::var("AO_DUMP") {
                let (out, _) = settle(&ctx, &mut form, vec![]);
                let mut lines: Vec<String> = out.platform_output.accesskit_update.as_ref().unwrap().nodes.iter().map(|(_, n)| format!("{:?} {:?} {:?}", n.role(), n.label(), n.value())).collect();
                lines.sort(); std::fs::write(path, lines.join("\n")).unwrap();
            }
            eprintln!("check ok: f0 {:?} f5 {:?} f13 {:?} f3 {:?}", form.values().get("f0").as_str(), form.values().get("f5").as_str(), form.values().get("f13").as_str(), form.values().get("f3").as_str());
        }
        // per keystroke after the first edit: AO_KEYS=n more single characters, each settled
        if let Some(n) = std::env::var("AO_KEYS").ok().and_then(|x| x.parse::<usize>().ok()) {
            let t = Instant::now(); let mut fr = 0;
            for i in 0..n { let (_, f) = settle(&ctx, &mut form, vec![egui::Event::Text(((b'a' + (i % 26) as u8) as char).to_string())]); fr += f; }
            typed = t.elapsed().as_secs_f64() * 1000.0 / n as f64; eprintln!("per key {:.2} ms, frames per key {:.1}", typed, fr as f64 / n as f64);
            return (draw, typed, form.values().get("f0").as_str().unwrap_or_default());
        }
        (draw, typed, form.values().get("f0").as_str().unwrap_or_default())
    };
    let mut last = one(); one();
    let mut d = vec![]; let mut ty = vec![];
    for _ in 0..runs { last = one(); d.push(last.0); ty.push(last.1); }
    let q = |xs: &mut Vec<f64>, p: f64| { xs.sort_by(|a, b| a.partial_cmp(b).unwrap()); xs[((p * (xs.len() - 1) as f64).round() as usize).min(xs.len() - 1)] };
    let hwm = std::fs::read_to_string("/proc/self/status").unwrap().lines().find(|l| l.starts_with("VmHWM")).map(|l| l.split_whitespace().nth(1).unwrap().parse::<f64>().unwrap() / 1024.0).unwrap_or(0.0);
    println!("{{\"case\":\"{case}\",\"runs\":{runs},\"draw_ms_median\":{:.1},\"draw_ms_p10\":{:.1},\"draw_ms_p90\":{:.1},\"type_ms_median\":{:.1},\"type_ms_p10\":{:.1},\"type_ms_p90\":{:.1},\"frames\":{frames},\"peak_rss_mb\":{hwm:.1},\"f0\":{:?}}}", q(&mut d, 0.5), q(&mut d, 0.1), q(&mut d, 0.9), q(&mut ty, 0.5), q(&mut ty, 0.1), q(&mut ty, 0.9), last.2);
}
