// Colour pickers answered in Rust (crate feature "ui-native"; --ui native|egui): react-color 2.19's pickers (Twitter,
// Circle, Compact, Block, Swatches, Material, Sketch, Chrome, Slider, Hue, Alpha) and react-colorful 5.6's
// (Hex, HexAlpha, Rgb, Rgba, Hsl, Hsla, Hsv, Hsva and their String forms, HexColorInput). Each picker renders one host
// element, ao-color, listing its parts in the original's order (swatches named as the original titles them, text,
// fields with their labels, the saturation area, hue and alpha bars); egui draws them (adapters/widgets_egui.rs) and
// hands each touch back here, where the picker turns it into what the original hands its onChange: react-color's
// colour state from tinycolor 1.6 (its conversions and rounding copied exactly, below), react-colorful's value in its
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
fn own_has(v: &V, k: &str) -> bool { match v { V::Obj(o) => o.borrow().keys.iter().any(|x| &**x == k), _ => false } }
fn strs(v: &V) -> Vec<V> { match v { V::Arr(xs) => xs.borrow().clone(), _ => vec![] } }

// ---- JavaScript's number rules the libraries lean on ----------------------------------------------------------------
/// Math.round
pub fn js_round(x: f64) -> f64 { if !x.is_finite() { return x; } let f = x.floor(); if x - f >= 0.5 { f + 1.0 } else { f } }
/// Math.max / Math.min of two (NaN wins)
fn js_max(a: f64, b: f64) -> f64 { if a.is_nan() || b.is_nan() { f64::NAN } else { a.max(b) } }
fn js_min(a: f64, b: f64) -> f64 { if a.is_nan() || b.is_nan() { f64::NAN } else { a.min(b) } }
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
/// parseInt(String(x), 10) of a number: the leading integer of how JavaScript writes it (9e-7 reads as 9)
fn parse_int_num(x: f64) -> f64 {
    let t = num_text(x);
    let b = t.as_bytes();
    let mut i = 0; if i < b.len() && (b[i] == b'-' || b[i] == b'+') { i += 1; }
    let ds = i; while i < b.len() && b[i].is_ascii_digit() { i += 1; }
    if i == ds { return f64::NAN; }
    t[..i].parse::<f64>().unwrap_or(f64::NAN)
}
/// Number(v).toString(16) of a whole number 0..255 (NaN as "NaN")
fn hex2(x: f64) -> String { if x.is_nan() { return "NaN".into(); } let t = format!("{:x}", x as i64); if t.len() == 1 { format!("0{t}") } else { t } }

// ---- tinycolor 1.6 ------------------------------------------------------------------------------------------------------
/// a value tinycolor reads: a number, or text as given (its percent and "1.0" rules look at the text)
#[derive(Clone, Debug)]
enum U { N(f64), S(String) }
impl U {
    fn of(v: &V) -> U { match v { V::Num(x) => U::N(*x), V::Str(t) => U::S(t.to_string()), other => U::S(to_str(other).unwrap_or_default()) } }
    fn text(&self) -> String { match self { U::N(x) => num_text(*x), U::S(t) => t.clone() } }
    fn pf(&self) -> f64 { match self { U::N(x) => parse_float(&num_text(*x)), U::S(t) => parse_float(t) } }
    fn number(&self) -> f64 { match self { U::N(x) => *x, U::S(t) => str_to_num(t) } }
}
// CSS_UNIT is unanchored: any digit in the text matches
fn is_css_unit(u: &U) -> bool { u.text().bytes().any(|c| c.is_ascii_digit()) }
fn bound01(n: &U, max: f64) -> f64 {
    let mut n = n.clone();
    if let U::S(t) = &n { if t.contains('.') && parse_float(t) == 1.0 { n = U::S("100%".into()); } }
    let pct = matches!(&n, U::S(t) if t.contains('%'));
    let mut x = js_min(max, js_max(0.0, n.pf()));
    if pct { x = parse_int_num(x * max) / 100.0; }
    if (x - max).abs() < 0.000001 { return 1.0; }
    x % max / max
}
fn convert_to_percentage(n: &U) -> U { let x = n.number(); if x <= 1.0 { U::S(format!("{}%", num_text(x * 100.0))) } else { n.clone() } }
fn rgb_to_hsl(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let (r, g, b) = (bound01(&U::N(r), 255.0), bound01(&U::N(g), 255.0), bound01(&U::N(b), 255.0));
    let (max, min) = (js_max(js_max(r, g), b), js_min(js_min(r, g), b));
    let l = (max + min) / 2.0;
    if max == min { return (0.0, 0.0, l); }
    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let h = if max == r { (g - b) / d + if g < b { 6.0 } else { 0.0 } } else if max == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    (h / 6.0, s, l)
}
fn rgb_to_hsv(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let (r, g, b) = (bound01(&U::N(r), 255.0), bound01(&U::N(g), 255.0), bound01(&U::N(b), 255.0));
    let (max, min) = (js_max(js_max(r, g), b), js_min(js_min(r, g), b));
    let d = max - min;
    let s = if max == 0.0 { 0.0 } else { d / max };
    if max == min { return (0.0, s, max); }
    let h = if max == r { (g - b) / d + if g < b { 6.0 } else { 0.0 } } else if max == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    (h / 6.0, s, max)
}
fn hsl_to_rgb(h: &U, s: &U, l: &U) -> (f64, f64, f64) {
    let (h, s, l) = (bound01(h, 360.0), bound01(s, 100.0), bound01(l, 100.0));
    fn hue2rgb(p: f64, q: f64, mut t: f64) -> f64 {
        if t < 0.0 { t += 1.0; } if t > 1.0 { t -= 1.0; }
        if t < 1.0 / 6.0 { return p + (q - p) * 6.0 * t; }
        if t < 1.0 / 2.0 { return q; }
        if t < 2.0 / 3.0 { return p + (q - p) * (2.0 / 3.0 - t) * 6.0; }
        p
    }
    let (r, g, b) = if s == 0.0 { (l, l, l) } else {
        let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
        let p = 2.0 * l - q;
        (hue2rgb(p, q, h + 1.0 / 3.0), hue2rgb(p, q, h), hue2rgb(p, q, h - 1.0 / 3.0))
    };
    (r * 255.0, g * 255.0, b * 255.0)
}
fn hsv_to_rgb(h: &U, s: &U, v: &U) -> (f64, f64, f64) {
    let h = bound01(h, 360.0) * 6.0;
    let (s, v) = (bound01(s, 100.0), bound01(v, 100.0));
    let i = h.floor();
    if !i.is_finite() || !s.is_finite() || !v.is_finite() { return (f64::NAN, f64::NAN, f64::NAN); }
    let f = h - i;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - f * s), v * (1.0 - (1.0 - f) * s));
    let m = (i as i64).rem_euclid(6) as usize;
    ([v, q, p, p, t, v][m] * 255.0, [t, v, v, q, p, p][m] * 255.0, [p, p, t, v, v, q][m] * 255.0)
}
struct Fields { f: Vec<(&'static str, U)> }
impl Fields { fn get(&self, k: &str) -> U { self.f.iter().find(|(x, _)| *x == k).map(|(_, u)| u.clone()).unwrap_or(U::S("undefined".into())) } fn has(&self, k: &str) -> bool { self.f.iter().any(|(x, _)| *x == k) } }
fn matcher(name: &str) -> regress::Regex {
    const UNIT: &str = r"(?:[-\+]?\d*\.\d+%?)|(?:[-\+]?\d+%?)";
    let m3 = format!(r"[\s|\(]+({UNIT})[,|\s]+({UNIT})[,|\s]+({UNIT})\s*\)?");
    let m4 = format!(r"[\s|\(]+({UNIT})[,|\s]+({UNIT})[,|\s]+({UNIT})[,|\s]+({UNIT})\s*\)?");
    let p = match name { "rgb" | "hsl" | "hsv" => format!("{name}{m3}"), "rgba" | "hsla" | "hsva" => format!("{name}{m4}"),
        "hex3" => r"^#?([0-9a-fA-F]{1})([0-9a-fA-F]{1})([0-9a-fA-F]{1})$".into(), "hex6" => r"^#?([0-9a-fA-F]{2})([0-9a-fA-F]{2})([0-9a-fA-F]{2})$".into(),
        "hex4" => r"^#?([0-9a-fA-F]{1})([0-9a-fA-F]{1})([0-9a-fA-F]{1})([0-9a-fA-F]{1})$".into(), _ => r"^#?([0-9a-fA-F]{2})([0-9a-fA-F]{2})([0-9a-fA-F]{2})([0-9a-fA-F]{2})$".into() };
    regress::Regex::new(&p).expect("tinycolor matcher")
}
fn string_input(color: &str) -> Option<Fields> {
    let mut c = color.trim().to_lowercase();
    if let Some((_, hex)) = NAMES.iter().find(|(k, _)| *k == c) { c = hex.to_string(); }
    else if c == "transparent" { return Some(Fields { f: vec![("r", U::N(0.0)), ("g", U::N(0.0)), ("b", U::N(0.0)), ("a", U::N(0.0))] }); }
    let caps = |name: &str| -> Option<Vec<String>> { let m = matcher(name).find(&c)?; Some(m.groups().skip(1).map(|g| g.map(|r| c[r].to_string()).unwrap_or_default()).collect()) };
    let hx = |t: &str| i64::from_str_radix(t, 16).map(|x| x as f64).unwrap_or(f64::NAN);
    for (name, keys) in [("rgb", &["r", "g", "b"][..]), ("rgba", &["r", "g", "b", "a"][..]), ("hsl", &["h", "s", "l"][..]), ("hsla", &["h", "s", "l", "a"][..]), ("hsv", &["h", "s", "v"][..]), ("hsva", &["h", "s", "v", "a"][..])] {
        if let Some(g) = caps(name) { return Some(Fields { f: keys.iter().zip(g).map(|(k, v)| (*k, U::S(v))).collect() }); }
    }
    if let Some(g) = caps("hex8") { return Some(Fields { f: vec![("r", U::N(hx(&g[0]))), ("g", U::N(hx(&g[1]))), ("b", U::N(hx(&g[2]))), ("a", U::N(hx(&g[3]) / 255.0))] }); }
    if let Some(g) = caps("hex6") { return Some(Fields { f: vec![("r", U::N(hx(&g[0]))), ("g", U::N(hx(&g[1]))), ("b", U::N(hx(&g[2])))] }); }
    if let Some(g) = caps("hex4") { let d = |x: &String| format!("{x}{x}"); return Some(Fields { f: vec![("r", U::N(hx(&d(&g[0])))), ("g", U::N(hx(&d(&g[1])))), ("b", U::N(hx(&d(&g[2])))), ("a", U::N(hx(&d(&g[3])) / 255.0))] }); }
    if let Some(g) = caps("hex3") { let d = |x: &String| format!("{x}{x}"); return Some(Fields { f: vec![("r", U::N(hx(&d(&g[0])))), ("g", U::N(hx(&d(&g[1])))), ("b", U::N(hx(&d(&g[2]))))] }); }
    None
}
/// a tinycolor: r, g, b in 0..255 (unrounded), alpha, and whether the input read as a colour
#[derive(Clone, Copy, Debug)]
pub struct Tc { pub r: f64, pub g: f64, pub b: f64, pub a: f64, pub ok: bool }
pub fn tiny(color: &V) -> Tc {
    let fields = match color {
        V::Str(t) => string_input(t),
        V::Undef | V::Null => string_input(""),
        V::Bool(false) => string_input(""),
        V::Num(x) if *x == 0.0 || x.is_nan() => string_input(""),
        V::Obj(_) | V::Arr(_) => {
            let keys = ["r", "g", "b", "h", "s", "v", "l"];
            let mut f: Vec<(&'static str, U)> = keys.iter().map(|k| (*k, U::of(&get(color, k)))).collect();
            if own_has(color, "a") { f.push(("a", U::of(&get(color, "a")))); }
            Some(Fields { f })
        }
        _ => None,
    };
    let (mut rgb, mut a, mut ok) = ((0.0, 0.0, 0.0), U::N(1.0), false);
    if let Some(f) = &fields {
        if is_css_unit(&f.get("r")) && is_css_unit(&f.get("g")) && is_css_unit(&f.get("b")) {
            rgb = (bound01(&f.get("r"), 255.0) * 255.0, bound01(&f.get("g"), 255.0) * 255.0, bound01(&f.get("b"), 255.0) * 255.0); ok = true;
        } else if is_css_unit(&f.get("h")) && is_css_unit(&f.get("s")) && is_css_unit(&f.get("v")) {
            rgb = hsv_to_rgb(&f.get("h"), &convert_to_percentage(&f.get("s")), &convert_to_percentage(&f.get("v"))); ok = true;
        } else if is_css_unit(&f.get("h")) && is_css_unit(&f.get("s")) && is_css_unit(&f.get("l")) {
            rgb = hsl_to_rgb(&f.get("h"), &convert_to_percentage(&f.get("s")), &convert_to_percentage(&f.get("l"))); ok = true;
        }
        if f.has("a") { a = f.get("a"); }
    }
    let mut a = a.pf(); if a.is_nan() || !(0.0..=1.0).contains(&a) { a = 1.0; }
    let clamp = |x: f64| js_min(255.0, js_max(x, 0.0));
    let (mut r, mut g, mut b) = (clamp(rgb.0), clamp(rgb.1), clamp(rgb.2));
    if r < 1.0 { r = js_round(r); } if g < 1.0 { g = js_round(g); } if b < 1.0 { b = js_round(b); }
    Tc { r, g, b, a, ok }
}
impl Tc {
    pub fn hsl(&self) -> (f64, f64, f64, f64) { let (h, s, l) = rgb_to_hsl(self.r, self.g, self.b); (h * 360.0, s, l, self.a) }
    pub fn hsv(&self) -> (f64, f64, f64, f64) { let (h, s, v) = rgb_to_hsv(self.r, self.g, self.b); (h * 360.0, s, v, self.a) }
    pub fn rgb(&self) -> (f64, f64, f64, f64) { (js_round(self.r), js_round(self.g), js_round(self.b), self.a) }
    pub fn hex(&self) -> String { format!("{}{}{}", hex2(js_round(self.r)), hex2(js_round(self.g)), hex2(js_round(self.b))) }
}

// ---- react-color's helpers (lib/helpers/color.js) ---------------------------------------------------------------------
fn simple_check(data: &V) -> bool {
    let (mut checked, mut passed) = (0, 0);
    for k in ["r", "g", "b", "a", "h", "s", "l", "v"] {
        let x = get(data, k);
        if truthy(&x) {
            checked += 1;
            if !to_num(&x).map(|f| f.is_nan()).unwrap_or(true) { passed += 1; }
            if (k == "s" || k == "l") && matches!(&x, V::Str(t) if t.len() > 1 && t.ends_with('%') && t[..t.len() - 1].bytes().all(|c| c.is_ascii_digit())) { passed += 1; }
        }
    }
    checked == passed
}
/// toState(data, oldHue): the colour as every react-color picker holds it
pub fn to_state(data: &V, old_hue: &V) -> V {
    let hexv = get(data, "hex");
    let c = if truthy(&hexv) { tiny(&hexv) } else { tiny(data) };
    let (hh, hs, hl, ha) = c.hsl();
    let (vh, vs, vv, va) = c.hsv();
    let (r, g, b, a) = c.rgb();
    let hex = c.hex();
    let (mut hsl_h, mut hsv_h) = (n(hh), n(vh));
    if hs == 0.0 { let o = if truthy(old_hue) { old_hue.clone() } else { n(0.0) }; hsl_h = o.clone(); hsv_h = o; }
    let transparent = hex == "000000" && a == 0.0;
    let dh = get(data, "h");
    let old = if truthy(&dh) { dh } else if truthy(old_hue) { old_hue.clone() } else { hsl_h.clone() };
    obj(vec![
        ("hsl", obj(vec![("h", hsl_h), ("s", n(hs)), ("l", n(hl)), ("a", n(ha))])),
        ("hex", s(&if transparent { "transparent".to_string() } else { format!("#{hex}") })),
        ("rgb", obj(vec![("r", n(r)), ("g", n(g)), ("b", n(b)), ("a", n(a))])),
        ("hsv", obj(vec![("h", hsv_h), ("s", n(vs)), ("v", n(vv)), ("a", n(va))])),
        ("oldHue", old),
        ("source", get(data, "source")),
    ])
}
pub fn is_valid_hex(hex: &V) -> bool {
    let V::Str(t) = hex else { return false };
    if &**t == "transparent" { return true; }
    let lh = if t.starts_with('#') { 1 } else { 0 };
    let len = t.encode_utf16().count();
    len != 4 + lh && len < 7 + lh && tiny(hex).ok
}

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
    let state = to_state(&color, &get(&old, "current"));
    put(&old, &s("current"), get(&state, "oldHue"))?;
    let (p2, o2) = (props.clone(), old.clone());
    let handle = native(move |a| {
        let (data, ev) = (arg(a, 0), arg(a, 1));
        if !simple_check(&data) { return Ok(V::Undef); }
        let dh = get(&data, "h");
        let colors = to_state(&data, &if truthy(&dh) { dh } else { get(&o2, "current") });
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
    let hex_or = |data: &V| -> Option<V> { if truthy(&get(data, "hex")) { if is_valid_hex(&get(data, "hex")) { Some(obj(vec![("hex", get(data, "hex")), ("source", s("hex"))])) } else { None } } else { None } };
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
                    "twitter" | "block" => if is_valid_hex(&c) { Some(obj(vec![("hex", c), ("source", s("hex"))])) } else { None },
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
                        "twitter" | "block" => if is_valid_hex(&d) { Some(obj(vec![("hex", d), ("source", s("hex"))])) } else { None },
                        "compact" => if truthy(&get(&d, "r")) || truthy(&get(&d, "g")) || truthy(&get(&d, "b")) { Some(rgb_fields(&d, false)) } else { Some(obj(vec![("hex", get(&d, "hex")), ("source", s("hex"))])) },
                        "material" => hex_or(&d).or_else(|| if truthy(&get(&d, "r")) || truthy(&get(&d, "g")) || truthy(&get(&d, "b")) { Some(rgb_fields(&d, false)) } else { None }),
                        "sketch" => if truthy(&get(&d, "hex")) { hex_or(&d) } else if truthy(&get(&d, "r")) || truthy(&get(&d, "g")) || truthy(&get(&d, "b")) { Some(rgb_fields(&d, true)) } else if truthy(&get(&d, "a")) {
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
    if truthy(&get(d, "hex")) { return Ok(if is_valid_hex(&get(d, "hex")) { Some(obj(vec![("hex", get(d, "hex")), ("source", s("hex"))])) } else { None }); }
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
/// react-colorful's round(number, digits): Math.round(10^digits * x) / 10^digits
fn rr(x: f64, d: i32) -> f64 { let t = 10f64.powi(d); js_round(t * x) / t }
fn clamp01(x: f64, lo: f64, hi: f64) -> f64 { if x > hi { hi } else if x < lo { lo } else { x } }
#[derive(Clone, Copy)]
struct Hsva { h: f64, s: f64, v: f64, a: f64 }
fn hsva_v(c: Hsva) -> V { obj(vec![("h", n(c.h)), ("s", n(c.s)), ("v", n(c.v)), ("a", n(c.a))]) }
fn hsva_of(v: &V) -> Hsva { Hsva { h: num(v, "h"), s: num(v, "s"), v: num(v, "v"), a: num(v, "a") } }
fn hex_to_rgba(hex: &str) -> (f64, f64, f64, f64) {
    let e = hex.strip_prefix('#').unwrap_or(hex);
    let ch: Vec<char> = e.chars().collect();
    let p = |t: String| i64::from_str_radix(&t, 16).map(|x| x as f64).unwrap_or(f64::NAN);
    let at = |i: usize| ch.get(i).copied().map(String::from).unwrap_or_default();
    let sub = |a: usize, b: usize| ch.iter().skip(a).take(b - a).collect::<String>();
    if ch.len() < 6 {
        (p(at(0).repeat(2)), p(at(1).repeat(2)), p(at(2).repeat(2)), if ch.len() == 4 { rr(p(at(3).repeat(2)) / 255.0, 2) } else { 1.0 })
    } else {
        (p(sub(0, 2)), p(sub(2, 4)), p(sub(4, 6)), if ch.len() == 8 { rr(p(sub(6, 8)) / 255.0, 2) } else { 1.0 })
    }
}
fn rgba_to_hsva(r: f64, g: f64, b: f64, a: f64) -> Hsva {
    let max = js_max(js_max(r, g), b); let l = max - js_min(js_min(r, g), b);
    let u = if l != 0.0 && !l.is_nan() { if max == r { (g - b) / l } else if max == g { 2.0 + (b - r) / l } else { 4.0 + (r - g) / l } } else { 0.0 };
    Hsva { h: rr(60.0 * if u < 0.0 { u + 6.0 } else { u }, 0), s: rr(if max != 0.0 && !max.is_nan() { l / max * 100.0 } else { 0.0 }, 0), v: rr(max / 255.0 * 100.0, 0), a }
}
fn hsva_to_rgba(c: Hsva) -> (f64, f64, f64, f64) {
    let r = c.h / 360.0 * 6.0; let t = c.s / 100.0; let o = c.v / 100.0;
    let a = r.floor(); let l = o * (1.0 - t); let u = o * (1.0 - (r - a) * t); let cc = o * (1.0 - (1.0 - r + a) * t);
    if !a.is_finite() { return (f64::NAN, f64::NAN, f64::NAN, rr(c.a, 2)); }
    let m = (a as i64).rem_euclid(6) as usize;
    (rr(255.0 * [o, u, l, l, cc, o][m], 0), rr(255.0 * [cc, o, o, u, l, l][m], 0), rr(255.0 * [l, l, cc, o, o, u][m], 0), rr(c.a, 2))
}
fn hsla_to_hsva(h: f64, s: f64, l: f64, a: f64) -> Hsva { let r = s * (if l < 50.0 { l } else { 100.0 - l }) / 100.0; Hsva { h, s: if r > 0.0 { 2.0 * r / (l + r) * 100.0 } else { 0.0 }, v: l + r, a } }
fn hsva_to_hsla(c: Hsva) -> (f64, f64, f64, f64) {
    let nn = (200.0 - c.s) * c.v / 100.0;
    (rr(c.h, 0), rr(if nn > 0.0 && nn < 200.0 { c.s * c.v / 100.0 / (if nn <= 100.0 { nn } else { 200.0 - nn }) * 100.0 } else { 0.0 }, 0), rr(nn / 2.0, 0), rr(c.a, 2))
}
fn hex_of(x: f64) -> String { if x.is_nan() { return "NaN".into(); } let t = format!("{:x}", x as i64); if t.len() < 2 { format!("0{t}") } else { t } }
fn rgba_to_hex(r: f64, g: f64, b: f64, a: f64) -> String { format!("#{}{}{}{}", hex_of(r), hex_of(g), hex_of(b), if a < 1.0 { hex_of(rr(255.0 * a, 0)) } else { String::new() }) }
fn angle(v: &str, unit: Option<&str>) -> f64 { str_to_num(v) * match unit { Some("grad") => 0.9, Some("turn") => 360.0, Some("rad") => 360.0 / (2.0 * std::f64::consts::PI), _ => 1.0 } }
fn caps(re: &str, t: &str) -> Option<Vec<Option<String>>> { let r = regress::Regex::with_flags(re, "i").ok()?; let m = r.find(t)?; Some(m.groups().skip(1).map(|g| g.map(|x| t[x].to_string())).collect()) }
fn str_to_hsva(t: &str, kind: &str) -> Hsva {
    let zero = Hsva { h: 0.0, s: 0.0, v: 0.0, a: 1.0 };
    let alpha = |m: &[Option<String>], i: usize| match &m[i] { None => 1.0, Some(x) => str_to_num(x) / if m[i + 1].is_some() { 100.0 } else { 1.0 } };
    match kind {
        "hsl" | "hsv" => {
            let re = format!(r"{kind}a?\(?\s*(-?\d*\.?\d+)(deg|rad|grad|turn)?[,\s]+(-?\d*\.?\d+)%?[,\s]+(-?\d*\.?\d+)%?,?\s*[/\s]*(-?\d*\.?\d+)?(%)?\s*\)?");
            let Some(m) = caps(&re, t) else { return zero };
            let (h, s1, s2, a) = (angle(m[0].as_deref().unwrap_or(""), m[1].as_deref()), str_to_num(m[2].as_deref().unwrap_or("")), str_to_num(m[3].as_deref().unwrap_or("")), alpha(&m, 4));
            if kind == "hsl" { hsla_to_hsva(h, s1, s2, a) } else { Hsva { h: rr(h, 0), s: rr(s1, 0), v: rr(s2, 0), a: rr(a, 2) } }
        }
        _ => {
            let re = r"rgba?\(?\s*(-?\d*\.?\d+)(%)?[,\s]+(-?\d*\.?\d+)(%)?[,\s]+(-?\d*\.?\d+)(%)?,?\s*[/\s]*(-?\d*\.?\d+)?(%)?\s*\)?";
            let Some(m) = caps(re, t) else { return zero };
            let ch = |i: usize| str_to_num(m[i].as_deref().unwrap_or("")) / if m[i + 1].is_some() { 100.0 / 255.0 } else { 1.0 };
            rgba_to_hsva(ch(0), ch(2), ch(4), alpha(&m, 6))
        }
    }
}
/// a react-colorful colour model: its default colour, toHsva, fromHsva, and how two of its values compare
#[derive(Clone, Copy)]
struct Model { name: &'static str, alpha: bool }
fn model(name: &str) -> Option<Model> {
    let base = name.strip_suffix("ColorPicker")?;
    let known = ["Hex", "HexAlpha", "Rgb", "Rgba", "RgbString", "RgbaString", "Hsl", "Hsla", "HslString", "HslaString", "Hsv", "Hsva", "HsvString", "HsvaString"];
    let n = known.iter().find(|k| **k == base)?;
    Some(Model { name: n, alpha: ["HexAlpha", "Rgba", "RgbaString", "Hsla", "HslaString", "Hsva", "HsvaString"].contains(n) })
}
fn default_color(m: Model) -> V {
    match m.name {
        "Hex" => s("000"), "HexAlpha" => s("0001"),
        "Hsla" => obj(vec![("h", n(0.0)), ("s", n(0.0)), ("l", n(0.0)), ("a", n(1.0))]), "HslaString" => s("hsla(0, 0%, 0%, 1)"),
        "Hsl" => obj(vec![("h", n(0.0)), ("s", n(0.0)), ("l", n(0.0))]), "HslString" => s("hsl(0, 0%, 0%)"),
        "Hsva" => obj(vec![("h", n(0.0)), ("s", n(0.0)), ("v", n(0.0)), ("a", n(1.0))]), "HsvaString" => s("hsva(0, 0%, 0%, 1)"),
        "Hsv" => obj(vec![("h", n(0.0)), ("s", n(0.0)), ("v", n(0.0))]), "HsvString" => s("hsv(0, 0%, 0%)"),
        "Rgba" => obj(vec![("r", n(0.0)), ("g", n(0.0)), ("b", n(0.0)), ("a", n(1.0))]), "RgbaString" => s("rgba(0, 0, 0, 1)"),
        "Rgb" => obj(vec![("r", n(0.0)), ("g", n(0.0)), ("b", n(0.0))]), _ => s("rgb(0, 0, 0)"),
    }
}
fn to_hsva(m: Model, c: &V) -> Hsva {
    let text = || to_str(c).unwrap_or_default();
    match m.name {
        "Hex" | "HexAlpha" => { let (r, g, b, a) = hex_to_rgba(&text()); rgba_to_hsva(r, g, b, a) }
        "Hsla" => hsla_to_hsva(num(c, "h"), num(c, "s"), num(c, "l"), num(c, "a")),
        "Hsl" => hsla_to_hsva(num(c, "h"), num(c, "s"), num(c, "l"), 1.0),
        "HslString" | "HslaString" => str_to_hsva(&text(), "hsl"),
        "Hsva" => hsva_of(c),
        "Hsv" => Hsva { h: num(c, "h"), s: num(c, "s"), v: num(c, "v"), a: 1.0 },
        "HsvString" | "HsvaString" => str_to_hsva(&text(), "hsv"),
        "Rgba" => rgba_to_hsva(num(c, "r"), num(c, "g"), num(c, "b"), num(c, "a")),
        "Rgb" => rgba_to_hsva(num(c, "r"), num(c, "g"), num(c, "b"), 1.0),
        _ => str_to_hsva(&text(), "rgb"),
    }
}
fn from_hsva(m: Model, c: Hsva) -> V {
    let o = Hsva { h: rr(c.h, 0), s: rr(c.s, 0), v: rr(c.v, 0), a: rr(c.a, 2) };
    match m.name {
        "Hex" => { let (r, g, b, a) = hsva_to_rgba(Hsva { a: 1.0, ..c }); s(&rgba_to_hex(r, g, b, a)) }
        "HexAlpha" => { let (r, g, b, a) = hsva_to_rgba(c); s(&rgba_to_hex(r, g, b, a)) }
        "Hsla" => { let (h, s1, l, a) = hsva_to_hsla(c); obj(vec![("h", n(h)), ("s", n(s1)), ("l", n(l)), ("a", n(a))]) }
        "Hsl" => { let (h, s1, l, _) = hsva_to_hsla(c); obj(vec![("h", n(h)), ("s", n(s1)), ("l", n(l))]) }
        "HslString" => { let (h, s1, l, _) = hsva_to_hsla(c); s(&format!("hsl({}, {}%, {}%)", num_text(h), num_text(s1), num_text(l))) }
        "HslaString" => { let (h, s1, l, a) = hsva_to_hsla(c); s(&format!("hsla({}, {}%, {}%, {})", num_text(h), num_text(s1), num_text(l), num_text(a))) }
        "Hsva" => hsva_v(o),
        "Hsv" => obj(vec![("h", n(o.h)), ("s", n(o.s)), ("v", n(o.v))]),
        "HsvString" => s(&format!("hsv({}, {}%, {}%)", num_text(o.h), num_text(o.s), num_text(o.v))),
        "HsvaString" => s(&format!("hsva({}, {}%, {}%, {})", num_text(o.h), num_text(o.s), num_text(o.v), num_text(o.a))),
        "Rgba" => { let (r, g, b, a) = hsva_to_rgba(c); obj(vec![("r", n(r)), ("g", n(g)), ("b", n(b)), ("a", n(a))]) }
        "Rgb" => { let (r, g, b, _) = hsva_to_rgba(c); obj(vec![("r", n(r)), ("g", n(g)), ("b", n(b))]) }
        "RgbaString" => { let (r, g, b, a) = hsva_to_rgba(c); s(&format!("rgba({}, {}, {}, {})", num_text(r), num_text(g), num_text(b), num_text(a))) }
        _ => { let (r, g, b, _) = hsva_to_rgba(c); s(&format!("rgb({}, {}, {})", num_text(r), num_text(g), num_text(b))) }
    }
}
// equalColorObjects: every key of the first is === in the second
fn same_obj(a: &V, b: &V) -> bool {
    if strict_eq(a, b) { return true; }
    let keys: Vec<String> = match a { V::Obj(o) => o.borrow().keys.iter().map(|k| k.to_string()).collect(), _ => return false };
    keys.iter().all(|k| strict_eq(&get(a, k), &get(b, k)))
}
fn equal(m: Model, a: &V, b: &V) -> bool {
    match m.name {
        "Hex" | "HexAlpha" => {
            let (x, y) = (to_str(a).unwrap_or_default(), to_str(b).unwrap_or_default());
            if x.to_lowercase() == y.to_lowercase() { return true; }
            let (p, q) = (hex_to_rgba(&x), hex_to_rgba(&y));
            // the parsed objects compared key by key with ===: NaN never equals
            p.0 == q.0 && p.1 == q.1 && p.2 == q.2 && p.3 == q.3
        }
        n if n.ends_with("String") => { let strip = |v: &V| to_str(v).unwrap_or_default().chars().filter(|c| !c.is_whitespace()).collect::<String>(); strip(a) == strip(b) }
        _ => same_obj(a, b),
    }
}
/// react-colorful's picker: the hsva state, kept in step with the colour prop, handing back colours in its model
fn colorful(m: Model, props: &V) -> R {
    let color = match get(props, "color") { V::Undef => default_color(m), c => c };
    let on_change = get(props, "onChange");
    let st = hook("react.useState", &[hsva_v(to_hsva(m, &color))])?;
    let (hsva, set) = (property(&st, &n(0.0))?, property(&st, &n(1.0))?);
    let cache = hook("react.useRef", &[obj(vec![("color", color.clone()), ("hsva", hsva.clone())])])?;
    let (c1, cache1, set1) = (color.clone(), cache.clone(), set.clone());
    hook("react.useEffect", &[native(move |_| {
        let cur = get(&cache1, "current");
        if !equal(m, &c1, &get(&cur, "color")) { let h = hsva_v(to_hsva(m, &c1)); put(&cache1, &s("current"), obj(vec![("hsva", h.clone()), ("color", c1.clone())]))?; call(&set1, &[h])?; }
        Ok(V::Undef)
    }), arr(vec![color.clone(), s(m.name)])])?;
    let (h2, cache2, cb) = (hsva.clone(), cache.clone(), on_change.clone());
    hook("react.useEffect", &[native(move |_| {
        let cur = get(&cache2, "current");
        if !same_obj(&h2, &get(&cur, "hsva")) {
            let e = from_hsva(m, hsva_of(&h2));
            if !equal(m, &e, &get(&cur, "color")) { put(&cache2, &s("current"), obj(vec![("hsva", h2.clone()), ("color", e.clone())]))?; if let V::Func(_) = cb { call(&cb, &[e])?; } }
        }
        Ok(V::Undef)
    }), arr(vec![hsva.clone(), s(m.name), on_change.clone()])])?;
    let c = hsva_of(&hsva);
    let mut parts = vec![
        part("cf-saturation", vec![("label", s(&format!("Color Saturation {}%, Brightness {}%", num_text(rr(c.s, 0)), num_text(rr(c.v, 0))))), ("h", n(c.h)), ("s", n(c.s)), ("v", n(c.v))]),
        part("cf-hue", vec![("label", s(&format!("Hue {}", num_text(rr(c.h, 0))))), ("h", n(c.h))]),
    ];
    if m.alpha { parts.push(part("cf-alpha", vec![("label", s(&format!("Alpha {}%", num_text(rr(100.0 * c.a, 0))))), ("a", n(c.a))])); }
    let parts2 = parts.clone();
    let on_part = native(move |a| {
        let (i, ev) = (to_num(&arg(a, 0))? as usize, arg(a, 1));
        let Some(p) = parts2.get(i) else { return Ok(V::Undef) };
        let key = to_str(&get(&ev, "kind"))? == "key";
        // Interactive's move: the pointer as fractions of the area, clamped; a key: 5% a press
        let (left, top) = if key { (num(&ev, "left"), num(&ev, "top")) } else { (clamp01(num(&ev, "x") / num(&ev, "w"), 0.0, 1.0), clamp01(num(&ev, "y") / num(&ev, "h"), 0.0, 1.0)) };
        let patch = match to_str(&get(p, "part"))?.as_str() {
            "cf-saturation" => if key { vec![("s", clamp01(c.s + 100.0 * left, 0.0, 100.0)), ("v", clamp01(c.v - 100.0 * top, 0.0, 100.0))] } else { vec![("s", 100.0 * left), ("v", 100.0 - 100.0 * top)] },
            "cf-hue" => vec![("h", if key { clamp01(c.h + 360.0 * left, 0.0, 360.0) } else { 360.0 * left })],
            _ => vec![("a", if key { clamp01(c.a + left, 0.0, 1.0) } else { left })],
        };
        let patch = patch.clone();
        call(&set, &[native(move |a| { let prev = hsva_of(&arg(a, 0)); let mut c = prev; for (k, x) in &patch { match *k { "h" => c.h = *x, "s" => c.s = *x, "v" => c.v = *x, _ => c.a = *x } } Ok(hsva_v(c)) })])?;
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
    let validate = move |t: &str| -> bool { let body = t.strip_prefix('#').unwrap_or(t); let ok = !body.is_empty() && body.chars().all(|c| c.is_ascii_hexdigit()) && (3..=8).contains(&body.len()); let l = if ok { body.len() } else { 0 }; l == 3 || l == 6 || (alpha && (l == 4 || l == 8)) };
    let st = hook("react.useState", &[s(&escape(&to_str(&color)?))])?;
    let (value, set) = (to_str(&property(&st, &n(0.0))?)?, property(&st, &n(1.0))?);
    let (c1, set1) = (color.clone(), set.clone());
    hook("react.useEffect", &[native(move |_| { call(&set1, &[s(&escape(&to_str(&c1)?))])?; Ok(V::Undef) }), arr(vec![color.clone(), V::Bool(alpha)])])?;
    let (cb, blur, c2) = (get(props, "onChange"), get(props, "onBlur"), color.clone());
    let on_part = native(move |a| {
        let ev = arg(a, 1);
        let text = to_str(&get(&ev, "text")).unwrap_or_default();
        match to_str(&get(&ev, "kind"))?.as_str() {
            "change" => { let r = escape(&text); call(&set, &[s(&r)])?; if validate(&r) { if let V::Func(_) = cb { call(&cb, &[s(&format!("#{r}"))])?; } } }
            "blur" => { if !validate(&text) { call(&set, &[s(&escape(&to_str(&c2)?))])?; } if let V::Func(_) = blur { call(&blur, &[obj(vec![("type", s("blur"))])])?; } }
            _ => {}
        }
        Ok(V::Undef)
    });
    let shown = if prefixed { format!("#{value}") } else { value };
    el("ao-color", vec![("kind", s("hex-input")), ("parts", arr(vec![part("field", vec![("key", s("hex")), ("label", V::Null), ("value", s(&shown)), ("placeholder", get(props, "placeholder"))])])), ("onPart", on_part)])
}

// tinycolor's colour names (tinycolor.names)
pub const NAMES: [(&str, &str); 149] = [
    ("aliceblue", "f0f8ff"), ("antiquewhite", "faebd7"), ("aqua", "0ff"), ("aquamarine", "7fffd4"), ("azure", "f0ffff"), ("beige", "f5f5dc"), ("bisque", "ffe4c4"), ("black", "000"),
    ("blanchedalmond", "ffebcd"), ("blue", "00f"), ("blueviolet", "8a2be2"), ("brown", "a52a2a"), ("burlywood", "deb887"), ("burntsienna", "ea7e5d"), ("cadetblue", "5f9ea0"), ("chartreuse", "7fff00"),
    ("chocolate", "d2691e"), ("coral", "ff7f50"), ("cornflowerblue", "6495ed"), ("cornsilk", "fff8dc"), ("crimson", "dc143c"), ("cyan", "0ff"), ("darkblue", "00008b"), ("darkcyan", "008b8b"),
    ("darkgoldenrod", "b8860b"), ("darkgray", "a9a9a9"), ("darkgreen", "006400"), ("darkgrey", "a9a9a9"), ("darkkhaki", "bdb76b"), ("darkmagenta", "8b008b"), ("darkolivegreen", "556b2f"), ("darkorange", "ff8c00"),
    ("darkorchid", "9932cc"), ("darkred", "8b0000"), ("darksalmon", "e9967a"), ("darkseagreen", "8fbc8f"), ("darkslateblue", "483d8b"), ("darkslategray", "2f4f4f"), ("darkslategrey", "2f4f4f"), ("darkturquoise", "00ced1"),
    ("darkviolet", "9400d3"), ("deeppink", "ff1493"), ("deepskyblue", "00bfff"), ("dimgray", "696969"), ("dimgrey", "696969"), ("dodgerblue", "1e90ff"), ("firebrick", "b22222"), ("floralwhite", "fffaf0"),
    ("forestgreen", "228b22"), ("fuchsia", "f0f"), ("gainsboro", "dcdcdc"), ("ghostwhite", "f8f8ff"), ("gold", "ffd700"), ("goldenrod", "daa520"), ("gray", "808080"), ("green", "008000"),
    ("greenyellow", "adff2f"), ("grey", "808080"), ("honeydew", "f0fff0"), ("hotpink", "ff69b4"), ("indianred", "cd5c5c"), ("indigo", "4b0082"), ("ivory", "fffff0"), ("khaki", "f0e68c"),
    ("lavender", "e6e6fa"), ("lavenderblush", "fff0f5"), ("lawngreen", "7cfc00"), ("lemonchiffon", "fffacd"), ("lightblue", "add8e6"), ("lightcoral", "f08080"), ("lightcyan", "e0ffff"), ("lightgoldenrodyellow", "fafad2"),
    ("lightgray", "d3d3d3"), ("lightgreen", "90ee90"), ("lightgrey", "d3d3d3"), ("lightpink", "ffb6c1"), ("lightsalmon", "ffa07a"), ("lightseagreen", "20b2aa"), ("lightskyblue", "87cefa"), ("lightslategray", "789"),
    ("lightslategrey", "789"), ("lightsteelblue", "b0c4de"), ("lightyellow", "ffffe0"), ("lime", "0f0"), ("limegreen", "32cd32"), ("linen", "faf0e6"), ("magenta", "f0f"), ("maroon", "800000"),
    ("mediumaquamarine", "66cdaa"), ("mediumblue", "0000cd"), ("mediumorchid", "ba55d3"), ("mediumpurple", "9370db"), ("mediumseagreen", "3cb371"), ("mediumslateblue", "7b68ee"), ("mediumspringgreen", "00fa9a"), ("mediumturquoise", "48d1cc"),
    ("mediumvioletred", "c71585"), ("midnightblue", "191970"), ("mintcream", "f5fffa"), ("mistyrose", "ffe4e1"), ("moccasin", "ffe4b5"), ("navajowhite", "ffdead"), ("navy", "000080"), ("oldlace", "fdf5e6"),
    ("olive", "808000"), ("olivedrab", "6b8e23"), ("orange", "ffa500"), ("orangered", "ff4500"), ("orchid", "da70d6"), ("palegoldenrod", "eee8aa"), ("palegreen", "98fb98"), ("paleturquoise", "afeeee"),
    ("palevioletred", "db7093"), ("papayawhip", "ffefd5"), ("peachpuff", "ffdab9"), ("peru", "cd853f"), ("pink", "ffc0cb"), ("plum", "dda0dd"), ("powderblue", "b0e0e6"), ("purple", "800080"),
    ("rebeccapurple", "663399"), ("red", "f00"), ("rosybrown", "bc8f8f"), ("royalblue", "4169e1"), ("saddlebrown", "8b4513"), ("salmon", "fa8072"), ("sandybrown", "f4a460"), ("seagreen", "2e8b57"),
    ("seashell", "fff5ee"), ("sienna", "a0522d"), ("silver", "c0c0c0"), ("skyblue", "87ceeb"), ("slateblue", "6a5acd"), ("slategray", "708090"), ("slategrey", "708090"), ("snow", "fffafa"),
    ("springgreen", "00ff7f"), ("steelblue", "4682b4"), ("tan", "d2b48c"), ("teal", "008080"), ("thistle", "d8bfd8"), ("tomato", "ff6347"), ("turquoise", "40e0d0"), ("violet", "ee82ee"),
    ("wheat", "f5deb3"), ("white", "fff"), ("whitesmoke", "f5f5f5"), ("yellow", "ff0"), ("yellowgreen", "9acd32"),
];
