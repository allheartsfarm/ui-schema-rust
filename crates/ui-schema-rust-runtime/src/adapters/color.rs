// Colour pickers answered in Rust (crate feature "ui-native"; --ui native|egui): react-color 2.19's pickers (Twitter,
// Circle, Compact, Block, Swatches, Material, Sketch, Chrome, Slider, Hue, Alpha) and react-colorful 5.6's
// (Hex, HexAlpha, Rgb, Rgba, Hsl, Hsla, Hsv, Hsva and their String forms, HexColorInput). Each picker renders one host
// element, ao-color, listing its parts in the original's order (swatches named as the original titles them, text,
// fields with their labels, the saturation area, hue and alpha bars); egui draws them (adapters/widgets_egui.rs) and
// hands each touch back here, where the picker turns it into what the original hands its onChange: react-color's
// colour state from its own helpers module and tinycolor, translated by the pipeline (helper() below), react-colorful's value in its
// colour model. Written from the libraries' sources and the behaviour recorded from them
// (convert/test/rust-ui-color.test.mjs).
use crate::adapters::react;
use crate::rt::*;
use std::cell::RefCell;
use std::collections::HashMap;

pub const LIBRARIES: [&str; 4] = ["react-color", "react-colorful", "reactcss", "@icons/material"];

thread_local! {
    static MADE: RefCell<HashMap<String, V>> = RefCell::new(HashMap::new());
}
fn made(key: &str, make: impl FnOnce() -> V) -> V {
    if let Some(v) = MADE.with(|m| m.borrow().get(key).cloned()) { return v; }
    let v = make(); MADE.with(|m| m.borrow_mut().insert(key.to_string(), v.clone())); v
}
fn hook(name: &str, args: &[V]) -> R { react::port(name, args).unwrap_or_else(|| Err(type_error(name))) }
fn get(v: &V, k: &str) -> V { property(v, &s(k)).unwrap_or(V::Undef) }
fn el(tag: &str, props: Vec<(&str, V)>) -> R { react::element(&[s(tag), obj(props.into_iter().filter(|(_, v)| !matches!(v, V::Undef)).collect())]) }
fn strs(v: &V) -> Vec<V> { match v { V::Arr(xs) => xs.borrow().clone(), _ => vec![] } }

// ---- JavaScript's number rules the libraries lean on ----------------------------------------------------------------
/// Math.round
pub fn js_round(x: f64) -> f64 { if !x.is_finite() { return x; } let f = x.floor(); if x - f >= 0.5 { f + 1.0 } else { f } }
/// parseFloat(text)
pub fn parse_float(t: &str) -> f64 {
    let t = t.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    let b = t.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') { i += 1; }
    if t[i..].starts_with("Infinity") { return if b.first() == Some(&b'-') { f64::NEG_INFINITY } else { f64::INFINITY }; }
    let start_digits = i;
    while i < b.len() && b[i].is_ascii_digit() { i += 1; }
    let mut digits = i - start_digits;
    if i < b.len() && b[i] == b'.' { let j = i + 1; let mut k = j; while k < b.len() && b[k].is_ascii_digit() { k += 1; } if k > j || digits > 0 { digits += k - j; i = k; } }
    if digits == 0 { return f64::NAN; }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') { let mut k = i + 1; if k < b.len() && (b[k] == b'+' || b[k] == b'-') { k += 1; } let ds = k; while k < b.len() && b[k].is_ascii_digit() { k += 1; } if k > ds { i = k; } }
    t[..i].parse::<f64>().unwrap_or(f64::NAN)
}

// ---- react-color's colour logic: its helpers module translated by the pipeline -------------------------------------
// The module (and tinycolor2 and lodash-es, which it calls) is a logic module of a drawn library, so the package's
// crate holds its translation (package/library-ports.mjs logicModules): these call it by "<package>/<module>.<export>".
const HELPERS: &str = "react-color/es/helpers/color";
pub fn helper(name: &str, args: &[V]) -> R {
    let id = format!("{HELPERS}.{name}");
    match crate::model::process(&id) { Some((f, _)) => f(&[], args), None => Err(type_error(&format!("{id} is not translated into this crate (react-color's logic modules join it when the screens are drawn)"))) }
}
fn simple_check(data: &V) -> Result<bool, V> { Ok(truthy(&helper("simpleCheckForValidColor", &[data.clone()])?)) }
/// toState(data, oldHue): the colour as every react-color picker holds it
pub fn to_state(data: &V, old_hue: &V) -> R { helper("toState", &[data.clone(), old_hue.clone()]) }
pub fn is_valid_hex(hex: &V) -> Result<bool, V> { Ok(truthy(&helper("isValidHex", &[hex.clone()])?)) }

// ---- react-color's pickers ----------------------------------------------------------------------------------------------
const TWITTER: [&str; 10] = ["#FF6900", "#FCB900", "#7BDCB5", "#00D084", "#8ED1FC", "#0693E3", "#ABB8C3", "#EB144C", "#F78DA7", "#9900EF"];
const CIRCLE: [&str; 18] = ["#f44336", "#e91e63", "#9c27b0", "#673ab7", "#3f51b5", "#2196f3", "#03a9f4", "#00bcd4", "#009688", "#4caf50", "#8bc34a", "#cddc39", "#ffeb3b", "#ffc107", "#ff9800", "#ff5722", "#795548", "#607d8b"];
const COMPACT: [&str; 36] = ["#4D4D4D", "#999999", "#FFFFFF", "#F44E3B", "#FE9200", "#FCDC00", "#DBDF00", "#A4DD00", "#68CCCA", "#73D8FF", "#AEA1FF", "#FDA1FF", "#333333", "#808080", "#cccccc", "#D33115", "#E27300", "#FCC400", "#B0BC00", "#68BC00", "#16A5A5", "#009CE0", "#7B64FF", "#FA28FF", "#000000", "#666666", "#B3B3B3", "#9F0500", "#C45100", "#FB9E00", "#808900", "#194D33", "#0C797D", "#0062B1", "#653294", "#AB149E"];
const BLOCK: [&str; 9] = ["#D9E3F0", "#F47373", "#697689", "#37D67A", "#2CCCE4", "#555555", "#dce775", "#ff8a65", "#ba68c8"];
const SKETCH: [&str; 15] = ["#D0021B", "#F5A623", "#F8E71C", "#8B572A", "#7ED321", "#417505", "#BD10E0", "#9013FE", "#4A90E2", "#50E3C2", "#B8E986", "#000000", "#4A4A4A", "#9B9B9B", "#FFFFFF"];
// material-colors' 900, 700, 500, 300 and 100 of each hue (the last group: black and white shades), as SwatchesPicker has them
const SWATCHES: [[&str; 5]; 19] = [
    ["#b71c1c", "#d32f2f", "#f44336", "#e57373", "#ffcdd2"], ["#880e4f", "#c2185b", "#e91e63", "#f06292", "#f8bbd0"], ["#4a148c", "#7b1fa2", "#9c27b0", "#ba68c8", "#e1bee7"],
    ["#311b92", "#512da8", "#673ab7", "#9575cd", "#d1c4e9"], ["#1a237e", "#303f9f", "#3f51b5", "#7986cb", "#c5cae9"], ["#0d47a1", "#1976d2", "#2196f3", "#64b5f6", "#bbdefb"],
    ["#01579b", "#0288d1", "#03a9f4", "#4fc3f7", "#b3e5fc"], ["#006064", "#0097a7", "#00bcd4", "#4dd0e1", "#b2ebf2"], ["#004d40", "#00796b", "#009688", "#4db6ac", "#b2dfdb"],
    ["#194D33", "#388e3c", "#4caf50", "#81c784", "#c8e6c9"], ["#33691e", "#689f38", "#8bc34a", "#aed581", "#dcedc8"], ["#827717", "#afb42b", "#cddc39", "#dce775", "#f0f4c3"],
    ["#f57f17", "#fbc02d", "#ffeb3b", "#fff176", "#fff9c4"], ["#ff6f00", "#ffa000", "#ffc107", "#ffd54f", "#ffecb3"], ["#e65100", "#f57c00", "#ff9800", "#ffb74d", "#ffe0b2"],
    ["#bf360c", "#e64a19", "#ff5722", "#ff8a65", "#ffccbc"], ["#3e2723", "#5d4037", "#795548", "#a1887f", "#d7ccc8"], ["#263238", "#455a64", "#607d8b", "#90a4ae", "#cfd8dc"],
    ["#000000", "#525252", "#969696", "#D9D9D9", "#FFFFFF"],
];
const SLIDER_OFFSETS: [&str; 5] = [".80", ".65", ".50", ".35", ".20"];

fn list_or(props: &V, key: &str, default: &[&str]) -> Vec<V> { match get(props, key) { V::Arr(xs) => xs.borrow().clone(), _ => default.iter().map(|c| s(c)).collect() } }
fn part(kind: &str, kv: Vec<(&str, V)>) -> V { let mut all = vec![("part", s(kind))]; all.extend(kv); obj(all) }
fn swatch(c: &V, title: Option<&V>) -> V { part("swatch", vec![("color", c.clone()), ("title", title.cloned().unwrap_or_else(|| c.clone()))]) }
fn field(key: &str, label: Option<&str>, value: V) -> V { part("field", vec![("key", s(key)), ("label", label.map(s).unwrap_or(V::Null)), ("value", s(&to_str(&value).unwrap_or_default().to_uppercase())), ("raw", value)]) }
/// react-color's EditableInput: a change hands {label: text} (the text alone without a label); an arrow key adds or
/// takes away the arrow offset (1) from the number in the field
fn input_value(label: &str, ev: &V) -> Option<V> {
    let text = get(ev, "text");
    let value = match to_str(&get(ev, "kind")).unwrap_or_default().as_str() {
        "change" => text,
        "key" => { let x = str_to_num(&to_str(&text).unwrap_or_default().replace('%', "")); if x.is_nan() { return None; } n(if truthy(&get(ev, "up")) { x + 1.0 } else { x - 1.0 }) }
        _ => return None,
    };
    Some(if label.is_empty() { value } else { obj(vec![(label, value)]) })
}

/// the pickers' ports (None: not react-color or react-colorful)
pub fn port(id: &str, args: &[V]) -> Option<R> {
    let lib = LIBRARIES.iter().find(|l| id.starts_with(*l) && matches!(id.as_bytes().get(l.len()), Some(b'/') | Some(b'.')))?;
    let (path, local, value) = match id.find(".value.") { Some(i) => (&id[..i], &id[i + 7..], true), None => match id.rfind('.') { Some(j) => (&id[..j], &id[j + 1..], false), None => (id, "", false) } };
    let name = if local == "default" { path.rsplit('/').next().unwrap_or(local) } else { local };
    let thing = match (*lib, name) {
        ("react-color", k) if picker_kind(k).is_some() => { let k = picker_kind(k).unwrap(); made(&format!("rc.{k}"), || native(move |a| react_color(k, &arg(a, 0)))) }
        ("react-colorful", "HexColorInput") => made("cf.HexColorInput", || native(|a| hex_input(&arg(a, 0)))),
        ("react-colorful", "setNonce") => made("cf.setNonce", || native(|_| Ok(V::Undef))),
        ("react-colorful", k) if model(k).is_some() => { let m = model(k).unwrap(); made(&format!("cf.{k}"), || native(move |a| colorful(m, &arg(a, 0)))) }
        _ => return Some(Err(type_error(&format!("{} has no Rust adapter yet (adapters/color.rs)", id)))),
    };
    Some(if value || !matches!(thing, V::Func(_)) { Ok(thing) } else { call(&thing, args) })
}
fn picker_kind(name: &str) -> Option<&'static str> {
    Some(match name.trim_end_matches("Picker") {
        "Twitter" => "twitter", "Circle" => "circle", "Compact" => "compact", "Block" => "block", "Swatches" => "swatches", "Material" => "material",
        "Sketch" => "sketch", "Chrome" => "chrome", "Slider" => "slider", "Hue" => "hue", "Alpha" => "alpha", _ => return None,
    })
}

/// ColorWrap: the colour state from props.color (kept old hue), handleChange's checks, onChange then onChangeComplete
fn react_color(kind: &'static str, props: &V) -> R {
    let old = hook("react.useRef", &[n(0.0)])?;
    let st = hook("react.useState", &[n(0.0)])?;
    let bump = property(&st, &n(1.0))?;
    let view = hook("react.useState", &[V::Undef])?;
    let color = match get(props, "color") { V::Undef => obj(vec![("h", n(250.0)), ("s", n(0.5)), ("l", n(0.2)), ("a", n(1.0))]), c => c };
    let state = to_state(&color, &get(&old, "current"))?;
    put(&old, &s("current"), get(&state, "oldHue"))?;
    let (p2, o2) = (props.clone(), old.clone());
    let handle = native(move |a| {
        let (data, ev) = (arg(a, 0), arg(a, 1));
        if !simple_check(&data)? { return Ok(V::Undef); }
        let dh = get(&data, "h");
        let colors = to_state(&data, &if truthy(&dh) { dh } else { get(&o2, "current") })?;
        put(&o2, &s("current"), get(&colors, "oldHue"))?;
        call(&bump, &[native(|a| Ok(n(to_num(&arg(a, 0)).unwrap_or(0.0) + 1.0)))])?;
        if let f @ V::Func(_) = get(&p2, "onChange") { call(&f, &[colors.clone(), ev.clone()])?; }
        if let f @ V::Func(_) = get(&p2, "onChangeComplete") { call(&f, &[colors, ev])?; }
        Ok(V::Undef)
    });
    let (hsl, rgb, hex) = (get(&state, "hsl"), get(&state, "rgb"), to_str(&get(&state, "hex"))?);
    let disable_alpha = truthy(&get(props, "disableAlpha"));
    let mut parts: Vec<V> = vec![];
    // each part's touch, turned into the data the picker hands handleChange
    let hex_or = |data: &V| -> Result<Option<V>, V> { Ok(if truthy(&get(data, "hex")) { if is_valid_hex(&get(data, "hex"))? { Some(obj(vec![("hex", get(data, "hex")), ("source", s("hex"))])) } else { None } } else { None }) };
    let rgb_c = rgb.clone();
    let rgb_fields = move |data: &V, with_a: bool| -> V {
        let rgb = &rgb_c;
        let pick = |k: &str| { let x = get(data, k); if truthy(&x) { x } else { get(rgb, k) } };
        let mut kv = vec![("r", pick("r")), ("g", pick("g")), ("b", pick("b"))];
        if with_a { kv.push(("a", get(rgb, "a"))); }
        kv.push(("source", s("rgb"))); obj(kv)
    };
    let hsl_c = hsl.clone();
    let hsl_with = move |a: V, source: &str| obj(vec![("h", get(&hsl_c, "h")), ("s", get(&hsl_c, "s")), ("l", get(&hsl_c, "l")), ("a", a), ("source", s(source))]);
    let areas = |parts: &mut Vec<V>, alpha: bool| {
        parts.push(part("saturation", vec![("h", get(&hsl, "h")), ("s", get(&get(&state, "hsv"), "s")), ("v", get(&get(&state, "hsv"), "v"))]));
        parts.push(part("hue", vec![("h", get(&hsl, "h"))]));
        if alpha { parts.push(part("alpha", vec![("a", get(&rgb, "a")), ("hex", s(&hex))])); }
    };
    match kind {
        "twitter" => {
            for c in list_or(props, "colors", &TWITTER) { parts.push(swatch(&c, None)); }
            parts.push(part("text", vec![("text", s("#"))]));
            parts.push(field("hex", None, s(&hex.replace('#', ""))));
        }
        "circle" => for c in list_or(props, "colors", &CIRCLE) { parts.push(swatch(&c, None)); },
        "compact" => {
            for c in list_or(props, "colors", &COMPACT) { parts.push(swatch(&c, None)); }
            // CompactFields' hex label is styled away (display: none): it still names the change, but shows nothing
            let hex_field = field("hex", Some("hex"), s(&hex));
            put(&hex_field, &s("hideLabel"), V::Bool(true))?;
            parts.push(hex_field);
            for k in ["r", "g", "b"] { parts.push(field(k, Some(k), get(&rgb, k))); }
        }
        "block" => {
            parts.push(part("text", vec![("text", s(&hex))]));
            for c in list_or(props, "colors", &BLOCK) { parts.push(swatch(&c, None)); }
            parts.push(field("hex", None, s(&hex)));
        }
        "swatches" => {
            let groups: Vec<Vec<V>> = match get(props, "colors") { V::Arr(gs) => gs.borrow().iter().map(strs).collect(), _ => SWATCHES.iter().map(|g| g.iter().map(|c| s(c)).collect()).collect() };
            for g in groups { for c in g { parts.push(swatch(&c, None)); } }
        }
        "material" => {
            parts.push(field("hex", Some("hex"), s(&hex)));
            for k in ["r", "g", "b"] { parts.push(field(k, Some(k), get(&rgb, k))); }
        }
        "sketch" => {
            areas(&mut parts, !disable_alpha);
            parts.push(field("hex", Some("hex"), s(&hex.replace('#', ""))));
            for k in ["r", "g", "b"] { parts.push(field(k, Some(k), get(&rgb, k))); }
            if !disable_alpha { parts.push(field("a", Some("a"), n(js_round(to_num(&get(&rgb, "a"))? * 100.0)))); }
            for c in list_or(props, "presetColors", &SKETCH) {
                if let V::Obj(_) = c { parts.push(swatch(&get(&c, "color"), Some(&{ let t = get(&c, "title"); if truthy(&t) { t } else { get(&c, "color") } }))); } else { parts.push(swatch(&c, None)); }
            }
        }
        "chrome" => {
            areas(&mut parts, !disable_alpha);
            // ChromeFields' view: hex, rgb or hsl (a colour with alpha starts on rgb), toggled in that order
            let mut v = match get(&view, "0") { V::Str(t) => t.to_string(), _ => to_str(&get(props, "defaultView")).ok().filter(|t| ["hex", "rgb", "hsl"].contains(&t.as_str())).unwrap_or("hex".into()) };
            if v == "hex" && to_num(&get(&hsl, "a"))? != 1.0 && !matches!(get(&view, "0"), V::Str(_)) { v = "rgb".into(); }
            match v.as_str() {
                "hex" => parts.push(field("hex", Some("hex"), s(&hex))),
                "rgb" => { for k in ["r", "g", "b"] { parts.push(field(k, Some(k), get(&rgb, k))); } if !disable_alpha { parts.push(field("a", Some("a"), get(&rgb, "a"))); } }
                _ => {
                    parts.push(field("h", Some("h"), n(js_round(to_num(&get(&hsl, "h"))?))));
                    parts.push(field("s", Some("s"), s(&format!("{}%", num_text(js_round(to_num(&get(&hsl, "s"))? * 100.0))))));
                    parts.push(field("l", Some("l"), s(&format!("{}%", num_text(js_round(to_num(&get(&hsl, "l"))? * 100.0))))));
                    if !disable_alpha { parts.push(field("a", Some("a"), get(&hsl, "a"))); }
                }
            }
            parts.push(part("toggle", vec![("view", s(&v))]));
        }
        "slider" => {
            parts.push(part("hue", vec![("h", get(&hsl, "h"))]));
            let (hs, hl) = (to_num(&get(&hsl, "s"))?, to_num(&get(&hsl, "l"))?);
            for o in SLIDER_OFFSETS { let active = (hl - str_to_num(o)).abs() < 0.1 && (hs - 0.5).abs() < 0.1; parts.push(part("slider-swatch", vec![("offset", s(o)), ("active", V::Bool(active))])); }
        }
        "hue" => parts.push(part("hue", vec![("h", get(&hsl, "h")), ("direction", get(props, "direction"))])),
        _ => parts.push(part("alpha", vec![("a", get(&rgb, "a")), ("hex", s(&hex)), ("direction", get(props, "direction"))])),
    }
    let (parts2, hsl2, rgb2, props2, view_set) = (parts.clone(), hsl.clone(), rgb.clone(), props.clone(), property(&view, &n(1.0))?);
    let v_now = parts.iter().find(|p| to_str(&get(p, "part")).unwrap_or_default() == "toggle").map(|p| get(p, "view"));
    let on_part = native(move |a| {
        let (i, ev) = (to_num(&arg(a, 0))? as usize, arg(a, 1));
        let Some(p) = parts2.get(i) else { return Ok(V::Undef) };
        let what = to_str(&get(p, "part"))?;
        let evk = to_str(&get(&ev, "kind"))?;
        let event = obj(vec![("type", s(match evk.as_str() { "change" => "change", "key" => "keydown", "move" => "mousedown", _ => "click" }))]);
        let data: Option<V> = match what.as_str() {
            "swatch" => {
                let c = get(p, "color");
                match kind {
                    "twitter" | "block" => if is_valid_hex(&c)? { Some(obj(vec![("hex", c), ("source", s("hex"))])) } else { None },
                    "compact" => Some(c),
                    _ => Some(obj(vec![("hex", c), ("source", s("hex"))])),
                }
            }
            "field" => {
                let key = to_str(&get(p, "key"))?;
                let label = match get(p, "label") { V::Str(t) => t.to_string(), _ => String::new() };
                match input_value(&label, &ev) {
                    None => None,
                    Some(d) => match kind {
                        "twitter" | "block" => if is_valid_hex(&d)? { Some(obj(vec![("hex", d), ("source", s("hex"))])) } else { None },
                        "compact" => if truthy(&get(&d, "r")) || truthy(&get(&d, "g")) || truthy(&get(&d, "b")) { Some(rgb_fields(&d, false)) } else { Some(obj(vec![("hex", get(&d, "hex")), ("source", s("hex"))])) },
                        "material" => hex_or(&d)?.or_else(|| if truthy(&get(&d, "r")) || truthy(&get(&d, "g")) || truthy(&get(&d, "b")) { Some(rgb_fields(&d, false)) } else { None }),
                        "sketch" => if truthy(&get(&d, "hex")) { hex_or(&d)? } else if truthy(&get(&d, "r")) || truthy(&get(&d, "g")) || truthy(&get(&d, "b")) { Some(rgb_fields(&d, true)) } else if truthy(&get(&d, "a")) {
                            let x = to_num(&get(&d, "a"))?; let x = if x < 0.0 { 0.0 } else if x > 100.0 { 100.0 } else { x }; Some(hsl_with(n(x / 100.0), "rgb"))
                        } else { None },
                        _ => chrome_change(&key, &d, &hsl2, &rgb2)?,
                    },
                }
            }
            "hue" => {
                let (x, y, w, h) = (num(&ev, "x"), num(&ev, "y"), num(&ev, "w"), num(&ev, "h"));
                let vertical = to_str(&get(&props2, "direction")).unwrap_or_default() == "vertical" && kind == "hue";
                let hh = if vertical { if y < 0.0 { 359.0 } else if y > h { 0.0 } else { 360.0 * (-(y * 100.0 / h) + 100.0) / 100.0 } } else if x < 0.0 { 0.0 } else if x > w { 359.0 } else { 360.0 * (x * 100.0 / w) / 100.0 };
                if strict_eq(&get(&hsl2, "h"), &n(hh)) { None }
                // HuePicker hands on the hue alone, at full saturation and half lightness
                else if kind == "hue" { Some(obj(vec![("a", n(1.0)), ("h", n(hh)), ("l", n(0.5)), ("s", n(1.0))])) }
                else { Some(obj(vec![("h", n(hh)), ("s", get(&hsl2, "s")), ("l", get(&hsl2, "l")), ("a", get(&hsl2, "a")), ("source", s("hsl"))])) }
            }
            "alpha" => {
                let (x, y, w, h) = (num(&ev, "x"), num(&ev, "y"), num(&ev, "w"), num(&ev, "h"));
                let vertical = to_str(&get(&props2, "direction")).unwrap_or_default() == "vertical" && kind == "alpha";
                let aa = if vertical { if y < 0.0 { 0.0 } else if y > h { 1.0 } else { js_round(y * 100.0 / h) / 100.0 } } else if x < 0.0 { 0.0 } else if x > w { 1.0 } else { js_round(x * 100.0 / w) / 100.0 };
                let initial = if vertical { get(&hsl2, "a") } else { get(&rgb2, "a") };
                if !strict_eq(&initial, &n(aa)) { Some(hsl_with(n(aa), "rgb")) } else { None }
            }
            "saturation" => {
                let (w, h) = (num(&ev, "w"), num(&ev, "h"));
                let x = num(&ev, "x").clamp(0.0, w); let y = num(&ev, "y").clamp(0.0, h);
                Some(obj(vec![("h", get(&hsl2, "h")), ("s", n(x / w)), ("v", n(1.0 - y / h)), ("a", get(&hsl2, "a")), ("source", s("hsv"))]))
            }
            "slider-swatch" => Some(obj(vec![("h", get(&hsl2, "h")), ("s", n(0.5)), ("l", get(p, "offset")), ("source", s("hsl"))])),
            "toggle" => {
                let now = v_now.clone().map(|v| to_str(&v).unwrap_or_default()).unwrap_or_default();
                let a1 = to_num(&get(&hsl2, "a"))? == 1.0;
                let next = match now.as_str() { "hex" => "rgb", "rgb" => "hsl", _ => if a1 { "hex" } else { "rgb" } };
                call(&view_set, &[s(next)])?;
                None
            }
            _ => None,
        };
        if let Some(d) = data { call(&handle, &[d, event])?; }
        Ok(V::Undef)
    });
    el("ao-color", vec![("kind", s(kind)), ("parts", arr(parts)), ("onPart", on_part)])
}
fn num(v: &V, k: &str) -> f64 { to_num(&get(v, k)).unwrap_or(f64::NAN) }
// ChromeFields' handleChange
fn chrome_change(_key: &str, d: &V, hsl: &V, rgb: &V) -> Result<Option<V>, V> {
    if truthy(&get(d, "hex")) { return Ok(if is_valid_hex(&get(d, "hex"))? { Some(obj(vec![("hex", get(d, "hex")), ("source", s("hex"))])) } else { None }); }
    if truthy(&get(d, "r")) || truthy(&get(d, "g")) || truthy(&get(d, "b")) {
        let pick = |k: &str| { let x = get(d, k); if truthy(&x) { x } else { get(rgb, k) } };
        return Ok(Some(obj(vec![("r", pick("r")), ("g", pick("g")), ("b", pick("b")), ("source", s("rgb"))])));
    }
    if truthy(&get(d, "a")) {
        let x = to_num(&get(d, "a"))?; let x = if x < 0.0 { 0.0 } else if x > 1.0 { 1.0 } else { x };
        return Ok(Some(obj(vec![("h", get(hsl, "h")), ("s", get(hsl, "s")), ("l", get(hsl, "l")), ("a", n(js_round(x * 100.0) / 100.0)), ("source", s("rgb"))])));
    }
    if truthy(&get(d, "h")) || truthy(&get(d, "s")) || truthy(&get(d, "l")) {
        let strip = |k: &str| match get(d, k) { V::Str(t) if t.contains('%') => s(&t.replacen('%', "", 1)), x => x };
        let (mut ds, mut dl) = (strip("s"), strip("l"));
        if loose_one(&ds) { ds = n(0.01); } else if loose_one(&dl) { dl = n(0.01); }
        let dh = get(d, "h");
        return Ok(Some(obj(vec![
            ("h", if truthy(&dh) { dh } else { get(hsl, "h") }),
            ("s", n(to_num(&if matches!(ds, V::Undef) { get(hsl, "s") } else { ds })?)),
            ("l", n(to_num(&if matches!(dl, V::Undef) { get(hsl, "l") } else { dl })?)),
            ("source", s("hsl")),
        ])));
    }
    Ok(None)
}
// x == 1 (loosely)
fn loose_one(x: &V) -> bool { match x { V::Undef | V::Null => false, _ => to_num(x).map(|f| f == 1.0).unwrap_or(false) } }

// ---- react-colorful 5.6 ---------------------------------------------------------------------------------------------------
// Its colour logic (src/utils: convert, compare, round, clamp, validate) is translated by the pipeline (the package's
// source map holds its sources, package/fetch.mjs unbundled) and joins the crate as react-colorful's logic modules:
// called here by "react-colorful/src/utils/<module>.<export>".
fn rc(module: &str, name: &str, args: &[V]) -> R {
    let id = format!("react-colorful/src/utils/{module}.{name}");
    match crate::model::process(&id) { Some((f, _)) => f(&[], args), None => Err(type_error(&format!("{id} is not translated into this crate (react-colorful's logic modules join it when the screens are drawn)"))) }
}
fn round(x: f64, digits: f64) -> Result<f64, V> { to_num(&rc("round", "round", &[n(x), n(digits)])?) }
fn clamp(x: f64, lo: f64, hi: f64) -> Result<f64, V> { to_num(&rc("clamp", "clamp", &[n(x), n(lo), n(hi)])?) }
/// a react-colorful colour model, as each picker module declares it (src/components/<Name>ColorPicker.tsx colorModel):
/// its default colour, toHsva (after keeping only the model's keys with a: 1 when it has no alpha), fromHsva (a chain
/// of convert's functions, after a: 1 when the model drops alpha), and equal
#[derive(Clone, Copy)]
struct Model { name: &'static str, alpha: bool, default: &'static str, keys: &'static [&'static str], to: &'static str, from_a1: bool, from: &'static [&'static str], equal: (&'static str, &'static str) }
const OBJ: (&str, &str) = ("compare", "equalColorObjects");
const STR: (&str, &str) = ("compare", "equalColorString");
const HEX: (&str, &str) = ("compare", "equalHex");
const MODELS: [Model; 14] = [
    Model { name: "Hex", alpha: false, default: "000", keys: &[], to: "hexToHsva", from_a1: true, from: &["hsvaToHex"], equal: HEX },
    Model { name: "HexAlpha", alpha: true, default: "0001", keys: &[], to: "hexToHsva", from_a1: false, from: &["hsvaToHex"], equal: HEX },
    Model { name: "Hsl", alpha: false, default: "{h:0,s:0,l:0}", keys: &["h", "s", "l"], to: "hslaToHsva", from_a1: false, from: &["hsvaToHsla", "hslaToHsl"], equal: OBJ },
    Model { name: "HslString", alpha: false, default: "hsl(0, 0%, 0%)", keys: &[], to: "hslaStringToHsva", from_a1: false, from: &["hsvaToHslString"], equal: STR },
    Model { name: "Hsla", alpha: true, default: "{h:0,s:0,l:0,a:1}", keys: &[], to: "hslaToHsva", from_a1: false, from: &["hsvaToHsla"], equal: OBJ },
    Model { name: "HslaString", alpha: true, default: "hsla(0, 0%, 0%, 1)", keys: &[], to: "hslaStringToHsva", from_a1: false, from: &["hsvaToHslaString"], equal: STR },
    Model { name: "Hsv", alpha: false, default: "{h:0,s:0,v:0}", keys: &["h", "s", "v"], to: "", from_a1: false, from: &["hsvaToHsv"], equal: OBJ },
    Model { name: "HsvString", alpha: false, default: "hsv(0, 0%, 0%)", keys: &[], to: "hsvaStringToHsva", from_a1: false, from: &["hsvaToHsvString"], equal: STR },
    Model { name: "Hsva", alpha: true, default: "{h:0,s:0,v:0,a:1}", keys: &[], to: "", from_a1: false, from: &["roundHsva"], equal: OBJ },
    Model { name: "HsvaString", alpha: true, default: "hsva(0, 0%, 0%, 1)", keys: &[], to: "hsvaStringToHsva", from_a1: false, from: &["hsvaToHsvaString"], equal: STR },
    Model { name: "Rgb", alpha: false, default: "{r:0,g:0,b:0}", keys: &["r", "g", "b"], to: "rgbaToHsva", from_a1: false, from: &["hsvaToRgba", "rgbaToRgb"], equal: OBJ },
    Model { name: "RgbString", alpha: false, default: "rgb(0, 0, 0)", keys: &[], to: "rgbaStringToHsva", from_a1: false, from: &["hsvaToRgbString"], equal: STR },
    Model { name: "Rgba", alpha: true, default: "{r:0,g:0,b:0,a:1}", keys: &[], to: "rgbaToHsva", from_a1: false, from: &["hsvaToRgba"], equal: OBJ },
    Model { name: "RgbaString", alpha: true, default: "rgba(0, 0, 0, 1)", keys: &[], to: "rgbaStringToHsva", from_a1: false, from: &["hsvaToRgbaString"], equal: STR },
];
fn model(name: &str) -> Option<Model> { let base = name.strip_suffix("ColorPicker")?; MODELS.iter().find(|m| m.name == base).copied() }
// {h:0,s:0,l:0} (numbers only) as an object, anything else as text
fn default_color(m: Model) -> V {
    match m.default.strip_prefix('{').and_then(|x| x.strip_suffix('}')) {
        Some(body) => obj(body.split(',').map(|kv| { let (k, x) = kv.split_once(':').unwrap_or((kv, "0")); (match k { "h" => "h", "s" => "s", "l" => "l", "v" => "v", "r" => "r", "g" => "g", "b" => "b", _ => "a" }, n(str_to_num(x))) }).collect()),
        None => s(m.default),
    }
}
// the object's own keys named, then a: 1
fn with_a1(c: &V, keys: &[&str]) -> V { let mut kv: Vec<(&str, V)> = keys.iter().map(|k| (*k, get(c, k))).collect(); kv.push(("a", n(1.0))); obj(kv) }
fn to_hsva(m: Model, c: &V) -> R {
    let c = if m.keys.is_empty() { c.clone() } else { with_a1(c, m.keys) };
    if m.to.is_empty() { Ok(c) } else { rc("convert", m.to, &[c]) }
}
fn from_hsva(m: Model, c: &V) -> R {
    let mut v = if m.from_a1 { with_a1(c, &["h", "s", "v"]) } else { c.clone() };
    for f in m.from { v = rc("convert", f, &[v])?; }
    Ok(v)
}
fn equal(m: Model, a: &V, b: &V) -> Result<bool, V> { Ok(truthy(&rc(m.equal.0, m.equal.1, &[a.clone(), b.clone()])?)) }
fn same_obj(a: &V, b: &V) -> Result<bool, V> { Ok(truthy(&rc("compare", "equalColorObjects", &[a.clone(), b.clone()])?)) }
/// react-colorful's picker: the hsva state, kept in step with the colour prop, handing back colours in its model
fn colorful(m: Model, props: &V) -> R {
    let color = match get(props, "color") { V::Undef => default_color(m), c => c };
    let on_change = get(props, "onChange");
    let st = hook("react.useState", &[to_hsva(m, &color)?])?;
    let (hsva, set) = (property(&st, &n(0.0))?, property(&st, &n(1.0))?);
    let cache = hook("react.useRef", &[obj(vec![("color", color.clone()), ("hsva", hsva.clone())])])?;
    let (c1, cache1, set1) = (color.clone(), cache.clone(), set.clone());
    hook("react.useEffect", &[native(move |_| {
        let cur = get(&cache1, "current");
        if !equal(m, &c1, &get(&cur, "color"))? { let h = to_hsva(m, &c1)?; put(&cache1, &s("current"), obj(vec![("hsva", h.clone()), ("color", c1.clone())]))?; call(&set1, &[h])?; }
        Ok(V::Undef)
    }), arr(vec![color.clone(), s(m.name)])])?;
    let (h2, cache2, cb) = (hsva.clone(), cache.clone(), on_change.clone());
    hook("react.useEffect", &[native(move |_| {
        let cur = get(&cache2, "current");
        if !same_obj(&h2, &get(&cur, "hsva"))? {
            let e = from_hsva(m, &h2)?;
            if !equal(m, &e, &get(&cur, "color"))? { put(&cache2, &s("current"), obj(vec![("hsva", h2.clone()), ("color", e.clone())]))?; if let V::Func(_) = cb { call(&cb, &[e])?; } }
        }
        Ok(V::Undef)
    }), arr(vec![hsva.clone(), s(m.name), on_change.clone()])])?;
    let (ch, cs, cv, ca) = (num(&hsva, "h"), num(&hsva, "s"), num(&hsva, "v"), num(&hsva, "a"));
    let mut parts = vec![
        part("cf-saturation", vec![("label", s(&format!("Color Saturation {}%, Brightness {}%", num_text(round(cs, 0.0)?), num_text(round(cv, 0.0)?)))), ("h", n(ch)), ("s", n(cs)), ("v", n(cv))]),
        part("cf-hue", vec![("label", s(&format!("Hue {}", num_text(round(ch, 0.0)?)))), ("h", n(ch))]),
    ];
    if m.alpha { parts.push(part("cf-alpha", vec![("label", s(&format!("Alpha {}%", num_text(round(100.0 * ca, 0.0)?)))), ("a", n(ca))])); }
    let parts2 = parts.clone();
    let on_part = native(move |a| {
        let (i, ev) = (to_num(&arg(a, 0))? as usize, arg(a, 1));
        let Some(p) = parts2.get(i) else { return Ok(V::Undef) };
        let key = to_str(&get(&ev, "kind"))? == "key";
        // Interactive's move: the pointer as fractions of the area, clamped; a key: 5% a press
        let (left, top) = if key { (num(&ev, "left"), num(&ev, "top")) } else { (clamp(num(&ev, "x") / num(&ev, "w"), 0.0, 1.0)?, clamp(num(&ev, "y") / num(&ev, "h"), 0.0, 1.0)?) };
        let patch = match to_str(&get(p, "part"))?.as_str() {
            "cf-saturation" => if key { vec![("s", clamp(cs + 100.0 * left, 0.0, 100.0)?), ("v", clamp(cv - 100.0 * top, 0.0, 100.0)?)] } else { vec![("s", 100.0 * left), ("v", 100.0 - 100.0 * top)] },
            "cf-hue" => vec![("h", if key { clamp(ch + 360.0 * left, 0.0, 360.0)? } else { 360.0 * left })],
            _ => vec![("a", if key { clamp(ca + left, 0.0, 1.0)? } else { left })],
        };
        // updateHsva((current) => Object.assign({}, current, params))
        let params = obj(patch.into_iter().map(|(k, x)| (k, n(x))).collect());
        call(&set, &[native(move |a| crate::adapters::port("js.Object.assign", &[obj(vec![]), arg(a, 0), params.clone()], ""))])?;
        Ok(V::Undef)
    });
    el("ao-color", vec![("kind", s("colorful")), ("parts", arr(parts)), ("onPart", on_part)])
}
/// HexColorInput: the text kept escaped (hex digits only, 6 or 8 long), handed on once it is a whole hex colour
fn hex_input(props: &V) -> R {
    let alpha = truthy(&get(props, "alpha"));
    let prefixed = truthy(&get(props, "prefixed"));
    let color = match get(props, "color") { V::Undef => s(""), c => c };
    let escape = move |t: &str| -> String { t.chars().filter(|c| c.is_ascii_hexdigit()).take(if alpha { 8 } else { 6 }).collect() };
    let validate = move |t: &str| -> Result<bool, V> { Ok(truthy(&rc("validate", "validHex", &[s(t), V::Bool(alpha)])?)) };
    let st = hook("react.useState", &[s(&escape(&to_str(&color)?))])?;
    let (value, set) = (to_str(&property(&st, &n(0.0))?)?, property(&st, &n(1.0))?);
    let (c1, set1) = (color.clone(), set.clone());
    hook("react.useEffect", &[native(move |_| { call(&set1, &[s(&escape(&to_str(&c1)?))])?; Ok(V::Undef) }), arr(vec![color.clone(), V::Bool(alpha)])])?;
    let (cb, blur, c2) = (get(props, "onChange"), get(props, "onBlur"), color.clone());
    let on_part = native(move |a| {
        let ev = arg(a, 1);
        let text = to_str(&get(&ev, "text")).unwrap_or_default();
        match to_str(&get(&ev, "kind"))?.as_str() {
            "change" => { let r = escape(&text); call(&set, &[s(&r)])?; if validate(&r)? { if let V::Func(_) = cb { call(&cb, &[s(&format!("#{r}"))])?; } } }
            "blur" => { if !validate(&text)? { call(&set, &[s(&escape(&to_str(&c2)?))])?; } if let V::Func(_) = blur { call(&blur, &[obj(vec![("type", s("blur"))])])?; } }
            _ => {}
        }
        Ok(V::Undef)
    });
    let shown = if prefixed { format!("#{value}") } else { value };
    el("ao-color", vec![("kind", s("hex-input")), ("parts", arr(vec![part("field", vec![("key", s("hex")), ("label", V::Null), ("value", s(&shown)), ("placeholder", get(props, "placeholder"))])])), ("onPart", on_part)])
}

