// CSS declarations -> the computed values a shell draws with: what a browser's getComputedStyle answers for a rule's
// declarations, typed (lengths in px or %, colours as RGBA), so egui (./egui.rs) draws Emotion's rules (./css.rs) without
// a browser. Held to Chromium's own computed values by adapters/test/fixtures/ports/style.ndjson (recorded by
// adapters/styling/record-style.mjs; replayed by rust/ao-ui-adapters/tests/cases.rs). Sizes are the component's own
// CSS; the one fixed number is CSS's medium font size (16px), which a shell's root font size replaces (Computed::root).
// No egui types here: egui.rs turns a Computed into frames, strokes and text.
#![allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba { pub r: f64, pub g: f64, pub b: f64, pub a: f64 }
impl Rgba {
    pub const BLACK: Rgba = Rgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
    pub const CLEAR: Rgba = Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };
    /// 0-255 channels and 0-1 alpha, rounded as a browser stores them (8 bits a channel)
    pub fn bytes(&self) -> [u8; 4] { [self.r.round().clamp(0.0, 255.0) as u8, self.g.round().clamp(0.0, 255.0) as u8, self.b.round().clamp(0.0, 255.0) as u8, (self.a * 255.0).round().clamp(0.0, 255.0) as u8] }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Len { Px(f64), Pct(f64), Auto, None, Normal, Calc(String) }
impl Len { pub fn px(&self) -> Option<f64> { if let Len::Px(x) = self { Some(*x) } else { None } } }

#[derive(Clone, Debug, PartialEq)]
pub struct Computed {
    pub display: String, pub visibility: String, pub position: String,
    pub flex_direction: String, pub flex_wrap: String, pub justify_content: String, pub align_items: String, pub align_self: String,
    pub flex_grow: f64, pub flex_shrink: f64, pub flex_basis: Len, pub row_gap: Len, pub column_gap: Len,
    /// top, right, bottom, left
    pub padding: [Len; 4], pub margin: [Len; 4], pub inset: [Len; 4],
    pub width: Len, pub height: Len, pub min_width: Len, pub min_height: Len, pub max_width: Len, pub max_height: Len,
    pub z_index: Option<i64>,
    pub color: Rgba, pub background: Rgba, pub opacity: f64,
    pub border_width: [f64; 4], pub border_style: [String; 4], pub border_color: [Option<Rgba>; 4],
    /// top-left, top-right, bottom-right, bottom-left
    pub radius: [Len; 4],
    pub font_size: f64, pub font_weight: f64, pub font_style: String, pub line_height: LineHeight, pub letter_spacing: Len,
    pub text_align: String, pub text_transform: String, pub text_decoration_line: String, pub white_space: String,
    pub overflow_x: String, pub overflow_y: String,
    pub root_font_size: f64,
    /// custom properties (--name: value), inherited, in declaration order
    pub vars: Vec<(String, String)>,
    /// the properties read as text only (box-sizing, transform, pointer-events, cursor, content, user-select ...), in
    /// declaration order; the inherited ones (`INHERITED_OTHER`) pass to children
    pub other: Vec<(String, String)>,
}
/// the text-only properties a child inherits
pub const INHERITED_OTHER: &[&str] = &["cursor", "pointer-events", "user-select", "-webkit-user-select", "writing-mode", "direction", "font-family", "word-break", "overflow-wrap", "text-overflow", "list-style-type"];
#[derive(Clone, Debug, PartialEq)]
pub enum LineHeight { Normal, Factor(f64), Px(f64) }

impl Computed {
    /// CSS's initial values under a root of `root` px (16 in a browser)
    pub fn root(root: f64) -> Computed {
        let s = |t: &str| t.to_string();
        Computed {
            display: s("block"), visibility: s("visible"), position: s("static"),
            flex_direction: s("row"), flex_wrap: s("nowrap"), justify_content: s("normal"), align_items: s("normal"), align_self: s("auto"),
            flex_grow: 0.0, flex_shrink: 1.0, flex_basis: Len::Auto, row_gap: Len::Normal, column_gap: Len::Normal,
            padding: [Len::Px(0.0), Len::Px(0.0), Len::Px(0.0), Len::Px(0.0)], margin: [Len::Px(0.0), Len::Px(0.0), Len::Px(0.0), Len::Px(0.0)], inset: [Len::Auto, Len::Auto, Len::Auto, Len::Auto],
            width: Len::Auto, height: Len::Auto, min_width: Len::Px(0.0), min_height: Len::Px(0.0), max_width: Len::None, max_height: Len::None,
            z_index: None, color: Rgba::BLACK, background: Rgba::CLEAR, opacity: 1.0,
            border_width: [3.0; 4], border_style: [s("none"), s("none"), s("none"), s("none")], border_color: [None; 4],
            radius: [Len::Px(0.0), Len::Px(0.0), Len::Px(0.0), Len::Px(0.0)],
            font_size: root, font_weight: 400.0, font_style: s("normal"), line_height: LineHeight::Normal, letter_spacing: Len::Normal,
            text_align: s("start"), text_transform: s("none"), text_decoration_line: s("none"), white_space: s("normal"), overflow_x: s("visible"), overflow_y: s("visible"),
            root_font_size: root, vars: vec![], other: vec![],
        }
    }
    /// a child's starting values: the inherited properties from this one, the rest initial
    pub fn child(&self) -> Computed {
        let mut c = Computed::root(self.root_font_size);
        c.visibility = self.visibility.clone(); c.color = self.color; c.font_size = self.font_size; c.font_weight = self.font_weight; c.font_style = self.font_style.clone();
        c.vars = self.vars.clone();
        c.other = self.other.iter().filter(|(k, _)| INHERITED_OTHER.contains(&k.as_str())).cloned().collect();
        c.line_height = self.line_height.clone(); c.letter_spacing = self.letter_spacing.clone(); c.text_align = self.text_align.clone(); c.text_transform = self.text_transform.clone(); c.white_space = self.white_space.clone();
        c
    }
    /// the border widths a box draws: 0 where the side's style is none or hidden
    pub fn used_border(&self) -> [f64; 4] { let mut w = self.border_width; for i in 0..4 { if self.border_style[i] == "none" || self.border_style[i] == "hidden" { w[i] = 0.0; } } w }
    pub fn border_colour(&self, i: usize) -> Rgba { self.border_color[i].unwrap_or(self.color) }
    pub fn line_height_px(&self) -> Option<f64> { match self.line_height { LineHeight::Normal => None, LineHeight::Factor(f) => Some(f * self.font_size), LineHeight::Px(p) => Some(p) } }
}

// ---- reading values ----------------------------------------------------------------------------------------------------
/// a declaration list split at top-level semicolons into (property, value, important)
pub fn declarations(text: &str) -> Vec<(String, String, bool)> {
    let mut out = vec![];
    let (mut depth, mut quote, mut cur) = (0i32, None::<char>, String::new());
    let mut flush = |cur: &mut String| {
        if let Some((p, v)) = cur.split_once(':') {
            let mut v = v.trim().to_string();
            let important = v.to_ascii_lowercase().ends_with("!important");
            if important { v = v[..v.len() - 10].trim().to_string(); }
            let p = p.trim();
            let p = if p.starts_with("--") { p.to_string() } else { p.to_ascii_lowercase() };
            if !p.is_empty() && !v.is_empty() { out.push((p, v, important)); }
        }
        cur.clear();
    };
    for c in text.chars() {
        match (quote, c) {
            (Some(q), _) if c == q => { quote = None; cur.push(c); }
            (Some(_), _) => cur.push(c),
            (None, '"' | '\'') => { quote = Some(c); cur.push(c); }
            (None, '(') => { depth += 1; cur.push(c); }
            (None, ')') => { depth -= 1; cur.push(c); }
            (None, ';') if depth == 0 => flush(&mut cur),
            _ => cur.push(c),
        }
    }
    flush(&mut cur);
    out
}
/// split a value at top-level whitespace (functions and quotes kept whole)
pub fn words(v: &str) -> Vec<String> {
    let mut out = vec![];
    let (mut depth, mut quote, mut cur) = (0i32, None::<char>, String::new());
    for c in v.chars() {
        match (quote, c) {
            (Some(q), _) if c == q => { quote = None; cur.push(c); }
            (Some(_), _) => cur.push(c),
            (None, '"' | '\'') => { quote = Some(c); cur.push(c); }
            (None, '(') => { depth += 1; cur.push(c); }
            (None, ')') => { depth -= 1; cur.push(c); }
            (None, c) if c.is_whitespace() && depth == 0 => { if !cur.is_empty() { out.push(std::mem::take(&mut cur)); } }
            _ => cur.push(c),
        }
    }
    if !cur.is_empty() { out.push(cur); }
    out
}
fn top_level_commas(v: &str) -> Vec<String> {
    let (mut depth, mut out, mut cur) = (0i32, vec![], String::new());
    for c in v.chars() { match c { '(' => { depth += 1; cur.push(c); } ')' => { depth -= 1; cur.push(c); } ',' if depth == 0 => out.push(std::mem::take(&mut cur)), _ => cur.push(c) } }
    out.push(cur);
    out
}
/// a unitless calc() (z-index: calc(var(--layer) - 2) once its var() is in): + - * / and brackets, the usual precedence
pub fn calc_number(t: &str) -> Option<f64> {
    let t = t.trim();
    let inner = t.strip_prefix("calc(")?.strip_suffix(')')?;
    let toks: Vec<char> = inner.chars().filter(|c| !c.is_whitespace()).collect();
    fn sum(t: &[char], i: &mut usize) -> Option<f64> { let mut v = prod(t, i)?; while *i < t.len() && (t[*i] == '+' || t[*i] == '-') { let op = t[*i]; *i += 1; let r = prod(t, i)?; v = if op == '+' { v + r } else { v - r }; } Some(v) }
    fn prod(t: &[char], i: &mut usize) -> Option<f64> { let mut v = atom(t, i)?; while *i < t.len() && (t[*i] == '*' || t[*i] == '/') { let op = t[*i]; *i += 1; let r = atom(t, i)?; v = if op == '*' { v * r } else { v / r }; } Some(v) }
    fn atom(t: &[char], i: &mut usize) -> Option<f64> {
        if *i < t.len() && t[*i] == '(' { *i += 1; let v = sum(t, i)?; if *i < t.len() && t[*i] == ')' { *i += 1; } return Some(v); }
        if t[*i..].starts_with(&['c', 'a', 'l', 'c', '(']) { *i += 4; return atom(t, i); }
        let st = *i; if *i < t.len() && t[*i] == '-' { *i += 1; }
        while *i < t.len() && (t[*i].is_ascii_digit() || t[*i] == '.') { *i += 1; }
        t[st..*i].iter().collect::<String>().parse().ok()
    }
    let mut i = 0; let v = sum(&toks, &mut i)?;
    (i == toks.len() && v.is_finite()).then_some(v)
}
fn num(t: &str) -> Option<f64> { let t = t.trim(); if t.is_empty() { return None; } t.parse::<f64>().ok().filter(|x| x.is_finite()) }
fn split_unit(t: &str) -> Option<(f64, String)> {
    let t = t.trim();
    let end = t.char_indices().find(|(i, c)| !(c.is_ascii_digit() || *c == '.' || ((*c == '-' || *c == '+') && *i == 0) || ((*c == 'e' || *c == 'E') && *i > 0 && t[i + 1..].starts_with(|d: char| d.is_ascii_digit() || d == '-' || d == '+')))).map(|(i, _)| i).unwrap_or(t.len());
    let n = num(&t[..end])?;
    Some((n, t[end..].to_ascii_lowercase()))
}
/// a length: px from absolute units, em from `em` (the font size it is relative to), rem from the root, % kept
pub fn length(t: &str, em: f64, rem: f64) -> Option<Len> {
    let l = t.trim().to_ascii_lowercase();
    match l.as_str() { "auto" => return Some(Len::Auto), "none" => return Some(Len::None), "normal" => return Some(Len::Normal), _ => {} }
    if l.starts_with("calc(") || l.starts_with("min(") || l.starts_with("max(") || l.starts_with("clamp(") || l.starts_with("var(") { return Some(calc(t.trim(), em, rem)); }
    let (n, unit) = split_unit(&l)?;
    Some(match unit.as_str() {
        "" if n == 0.0 => Len::Px(0.0),
        "px" => Len::Px(n), "em" => Len::Px(n * em), "rem" => Len::Px(n * rem), "%" => Len::Pct(n),
        "pt" => Len::Px(n * 4.0 / 3.0), "pc" => Len::Px(n * 16.0), "in" => Len::Px(n * 96.0), "cm" => Len::Px(n * 96.0 / 2.54), "mm" => Len::Px(n * 96.0 / 25.4), "q" => Len::Px(n * 96.0 / 101.6),
        _ => return None,
    })
}

/// a calc() as a browser computes it: relative and absolute units become px; a calc of px alone is its value
fn calc(t: &str, em: f64, rem: f64) -> Len {
    let mut out = String::new();
    let cs: Vec<char> = t.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let starts_num = (cs[i].is_ascii_digit() || (cs[i] == '.' && cs.get(i + 1).is_some_and(|c| c.is_ascii_digit()))) && (i == 0 || !(cs[i - 1].is_alphanumeric() || cs[i - 1] == '-'));
        if starts_num {
            let mut j = i;
            while j < cs.len() && (cs[j].is_ascii_digit() || cs[j] == '.') { j += 1; }
            let mut k = j;
            while k < cs.len() && (cs[k].is_ascii_alphabetic() || cs[k] == '%') { k += 1; }
            let tok: String = cs[i..k].iter().collect();
            match length(&tok, em, rem) { Some(Len::Px(x)) if k > j => out.push_str(&format!("{}px", num_text(x))), _ => out.push_str(&tok) }
            i = k;
            continue;
        }
        out.push(cs[i]);
        i += 1;
    }
    Len::Calc(out)
}

pub fn colour(t: &str, current: Rgba) -> Option<Rgba> {
    let l = t.trim().to_ascii_lowercase();
    if l == "currentcolor" { return Some(current); }
    if l == "transparent" { return Some(Rgba::CLEAR); }
    if let Some(h) = l.strip_prefix('#') {
        let hex = |s: &str| u8::from_str_radix(s, 16).ok().map(|x| x as f64);
        let d = |c: char| hex(&format!("{c}{c}"));
        let cs: Vec<char> = h.chars().collect();
        return match cs.len() {
            3 | 4 => Some(Rgba { r: d(cs[0])?, g: d(cs[1])?, b: d(cs[2])?, a: if cs.len() == 4 { d(cs[3])? / 255.0 } else { 1.0 } }),
            6 | 8 => Some(Rgba { r: hex(&h[0..2])?, g: hex(&h[2..4])?, b: hex(&h[4..6])?, a: if cs.len() == 8 { hex(&h[6..8])? / 255.0 } else { 1.0 } }),
            _ => None,
        };
    }
    if let Some(open) = l.find('(') {
        let f = &l[..open];
        let body = l[open + 1..].trim_end_matches(')');
        let (main, alpha) = match body.split_once('/') { Some((m, a)) => (m.to_string(), Some(a.trim().to_string())), None => (body.to_string(), None) };
        let mut parts: Vec<String> = if main.contains(',') { main.split(',').map(|p| p.trim().to_string()).collect() } else { words(&main) };
        let alpha = alpha.or_else(|| if parts.len() == 4 { parts.pop() } else { None });
        let a = match alpha { Some(a) => { let a = a.trim(); if let Some(p) = a.strip_suffix('%') { num(p)? / 100.0 } else { num(a)? } } None => 1.0 }.clamp(0.0, 1.0);
        if parts.len() != 3 { return None; }
        let a8 = (a * 255.0).round() / 255.0;
        return match f {
            "rgb" | "rgba" => {
                let ch = |p: &str| -> Option<f64> { Some(if let Some(x) = p.strip_suffix('%') { num(x)? * 2.55 } else { num(p)? }.clamp(0.0, 255.0)) };
                Some(Rgba { r: ch(&parts[0])?, g: ch(&parts[1])?, b: ch(&parts[2])?, a: if alpha_exact(a) { a } else { a8 } })
            }
            "hsl" | "hsla" => {
                let h = num(parts[0].trim_end_matches("deg"))?;
                let s = num(parts[1].trim_end_matches('%'))? / 100.0;
                let li = num(parts[2].trim_end_matches('%'))? / 100.0;
                let (r, g, b) = hsl(h, s.clamp(0.0, 1.0), li.clamp(0.0, 1.0));
                Some(Rgba { r: r * 255.0, g: g * 255.0, b: b * 255.0, a })
            }
            _ => None,
        };
    }
    named(&l).map(|(r, g, b)| Rgba { r: r as f64, g: g as f64, b: b as f64, a: 1.0 })
}
fn alpha_exact(a: f64) -> bool { (a * 1000.0).fract().abs() < 1e-9 }
fn hsl(h: f64, s: f64, l: f64) -> (f64, f64, f64) {
    let h = ((h % 360.0) + 360.0) % 360.0 / 360.0;
    let t2 = if l <= 0.5 { l * (s + 1.0) } else { l + s - l * s };
    let t1 = l * 2.0 - t2;
    let f = |mut x: f64| { if x < 0.0 { x += 1.0; } if x > 1.0 { x -= 1.0; } if x * 6.0 < 1.0 { t1 + (t2 - t1) * x * 6.0 } else if x * 2.0 < 1.0 { t2 } else if x * 3.0 < 2.0 { t1 + (t2 - t1) * (2.0 / 3.0 - x) * 6.0 } else { t1 } };
    (f(h + 1.0 / 3.0), f(h), f(h - 1.0 / 3.0))
}
/// CSS's named colours
fn named(n: &str) -> Option<(u8, u8, u8)> {
    const C: &[(&str, u32)] = &[("aliceblue", 0xf0f8ff), ("antiquewhite", 0xfaebd7), ("aqua", 0x00ffff), ("aquamarine", 0x7fffd4), ("azure", 0xf0ffff), ("beige", 0xf5f5dc), ("bisque", 0xffe4c4), ("black", 0x000000), ("blanchedalmond", 0xffebcd), ("blue", 0x0000ff), ("blueviolet", 0x8a2be2), ("brown", 0xa52a2a), ("burlywood", 0xdeb887), ("cadetblue", 0x5f9ea0), ("chartreuse", 0x7fff00), ("chocolate", 0xd2691e), ("coral", 0xff7f50), ("cornflowerblue", 0x6495ed), ("cornsilk", 0xfff8dc), ("crimson", 0xdc143c), ("cyan", 0x00ffff), ("darkblue", 0x00008b), ("darkcyan", 0x008b8b), ("darkgoldenrod", 0xb8860b), ("darkgray", 0xa9a9a9), ("darkgreen", 0x006400), ("darkgrey", 0xa9a9a9), ("darkkhaki", 0xbdb76b), ("darkmagenta", 0x8b008b), ("darkolivegreen", 0x556b2f), ("darkorange", 0xff8c00), ("darkorchid", 0x9932cc), ("darkred", 0x8b0000), ("darksalmon", 0xe9967a), ("darkseagreen", 0x8fbc8f), ("darkslateblue", 0x483d8b), ("darkslategray", 0x2f4f4f), ("darkslategrey", 0x2f4f4f), ("darkturquoise", 0x00ced1), ("darkviolet", 0x9400d3), ("deeppink", 0xff1493), ("deepskyblue", 0x00bfff), ("dimgray", 0x696969), ("dimgrey", 0x696969), ("dodgerblue", 0x1e90ff), ("firebrick", 0xb22222), ("floralwhite", 0xfffaf0), ("forestgreen", 0x228b22), ("fuchsia", 0xff00ff), ("gainsboro", 0xdcdcdc), ("ghostwhite", 0xf8f8ff), ("gold", 0xffd700), ("goldenrod", 0xdaa520), ("gray", 0x808080), ("green", 0x008000), ("greenyellow", 0xadff2f), ("grey", 0x808080), ("honeydew", 0xf0fff0), ("hotpink", 0xff69b4), ("indianred", 0xcd5c5c), ("indigo", 0x4b0082), ("ivory", 0xfffff0), ("khaki", 0xf0e68c), ("lavender", 0xe6e6fa), ("lavenderblush", 0xfff0f5), ("lawngreen", 0x7cfc00), ("lemonchiffon", 0xfffacd), ("lightblue", 0xadd8e6), ("lightcoral", 0xf08080), ("lightcyan", 0xe0ffff), ("lightgoldenrodyellow", 0xfafad2), ("lightgray", 0xd3d3d3), ("lightgreen", 0x90ee90), ("lightgrey", 0xd3d3d3), ("lightpink", 0xffb6c1), ("lightsalmon", 0xffa07a), ("lightseagreen", 0x20b2aa), ("lightskyblue", 0x87cefa), ("lightslategray", 0x778899), ("lightslategrey", 0x778899), ("lightsteelblue", 0xb0c4de), ("lightyellow", 0xffffe0), ("lime", 0x00ff00), ("limegreen", 0x32cd32), ("linen", 0xfaf0e6), ("magenta", 0xff00ff), ("maroon", 0x800000), ("mediumaquamarine", 0x66cdaa), ("mediumblue", 0x0000cd), ("mediumorchid", 0xba55d3), ("mediumpurple", 0x9370db), ("mediumseagreen", 0x3cb371), ("mediumslateblue", 0x7b68ee), ("mediumspringgreen", 0x00fa9a), ("mediumturquoise", 0x48d1cc), ("mediumvioletred", 0xc71585), ("midnightblue", 0x191970), ("mintcream", 0xf5fffa), ("mistyrose", 0xffe4e1), ("moccasin", 0xffe4b5), ("navajowhite", 0xffdead), ("navy", 0x000080), ("oldlace", 0xfdf5e6), ("olive", 0x808000), ("olivedrab", 0x6b8e23), ("orange", 0xffa500), ("orangered", 0xff4500), ("orchid", 0xda70d6), ("palegoldenrod", 0xeee8aa), ("palegreen", 0x98fb98), ("paleturquoise", 0xafeeee), ("palevioletred", 0xdb7093), ("papayawhip", 0xffefd5), ("peachpuff", 0xffdab9), ("peru", 0xcd853f), ("pink", 0xffc0cb), ("plum", 0xdda0dd), ("powderblue", 0xb0e0e6), ("purple", 0x800080), ("rebeccapurple", 0x663399), ("red", 0xff0000), ("rosybrown", 0xbc8f8f), ("royalblue", 0x4169e1), ("saddlebrown", 0x8b4513), ("salmon", 0xfa8072), ("sandybrown", 0xf4a460), ("seagreen", 0x2e8b57), ("seashell", 0xfff5ee), ("sienna", 0xa0522d), ("silver", 0xc0c0c0), ("skyblue", 0x87ceeb), ("slateblue", 0x6a5acd), ("slategray", 0x708090), ("slategrey", 0x708090), ("snow", 0xfffafa), ("springgreen", 0x00ff7f), ("steelblue", 0x4682b4), ("tan", 0xd2b48c), ("teal", 0x008080), ("thistle", 0xd8bfd8), ("tomato", 0xff6347), ("turquoise", 0x40e0d0), ("violet", 0xee82ee), ("wheat", 0xf5deb3), ("white", 0xffffff), ("whitesmoke", 0xf5f5f5), ("yellow", 0xffff00), ("yellowgreen", 0x9acd32)];
    C.iter().find(|(k, _)| *k == n).map(|(_, v)| ((v >> 16) as u8, (v >> 8 & 0xff) as u8, (v & 0xff) as u8))
}

fn four<T: Clone>(vals: &[T]) -> Option<[T; 4]> {
    Some(match vals.len() { 1 => [vals[0].clone(), vals[0].clone(), vals[0].clone(), vals[0].clone()], 2 => [vals[0].clone(), vals[1].clone(), vals[0].clone(), vals[1].clone()], 3 => [vals[0].clone(), vals[1].clone(), vals[2].clone(), vals[1].clone()], 4 => [vals[0].clone(), vals[1].clone(), vals[2].clone(), vals[3].clone()], _ => return None })
}
const BORDER_STYLES: &[&str] = &["none", "hidden", "dotted", "dashed", "solid", "double", "groove", "ridge", "inset", "outset"];
fn border_width(t: &str, em: f64, rem: f64) -> Option<f64> { match t.to_ascii_lowercase().as_str() { "thin" => Some(1.0), "medium" => Some(3.0), "thick" => Some(5.0), _ => length(t, em, rem)?.px() } }
/// a browser stores a border width at whole device pixels (at 1x: floor, at least 1 when above 0)
fn snap_border(w: f64) -> f64 { if w > 0.0 && w < 1.0 { 1.0 } else { w.floor() } }

// ---- applying declarations -----------------------------------------------------------------------------------------------
/// The computed values of an element holding `decls` (later wins, !important over normal), under `parent`
pub fn style_of(decls: &str, parent: &Computed) -> Computed {
    let mut c = parent.child();
    let list = declarations(decls);
    // font-size first: em lengths in the other properties are relative to it
    let ordered: Vec<&(String, String, bool)> = list.iter().filter(|d| !d.2).chain(list.iter().filter(|d| d.2)).collect();
    for (p, v, _) in &ordered { if p.starts_with("--") { c.vars.retain(|(k, _)| k != p); c.vars.push((p.clone(), v.clone())); } }
    // var() is replaced before a value is read; a var() with no value and no fallback makes the declaration unset
    let resolved: Vec<(String, String)> = ordered.iter().filter(|(p, _, _)| !p.starts_with("--"))
        .map(|(p, v, _)| (p.clone(), substitute(v, &c.vars, 0).unwrap_or_else(|| "unset".into()))).collect();
    for (p, v) in &resolved { if p == "font-size" || p == "font" || p == "all" { apply(&mut c, parent, p, v); } }
    for (p, v) in &resolved { if p != "font-size" && p != "font" && p != "all" { apply(&mut c, parent, p, v); } }
    // an absolutely positioned box is block-level: its inline display becomes the block one
    if c.position == "absolute" || c.position == "fixed" {
        let d = match c.display.as_str() { "inline" | "inline-block" | "run-in" => "block", "inline-flex" => "flex", "inline-grid" => "grid", "inline-table" => "table", _ => "" };
        if !d.is_empty() { c.display = d.to_string(); }
    }
    c
}

/// a value with each var(--name[, fallback]) replaced; None when one has no value and no fallback
pub fn substitute(v: &str, vars: &[(String, String)], depth: usize) -> Option<String> {
    if depth > 16 { return None; }
    let Some(at) = v.find("var(") else { return Some(v.to_string()) };
    let body_start = at + 4;
    let mut d = 1; let mut end = body_start;
    for (i, ch) in v[body_start..].char_indices() { match ch { '(' => d += 1, ')' => { d -= 1; if d == 0 { end = body_start + i; break; } } _ => {} } }
    if d != 0 { return None; }
    let body = &v[body_start..end];
    let (name, fallback) = match body.find(',') { Some(i) => (body[..i].trim(), Some(body[i + 1..].trim())), None => (body.trim(), None) };
    let value = match vars.iter().rev().find(|(k, _)| k == name) { Some((_, x)) => substitute(x, vars, depth + 1)?, None => substitute(fallback?, vars, depth + 1)? };
    substitute(&format!("{}{}{}", &v[..at], value, &v[end + 1..]), vars, depth + 1)
}

/// a flow-relative property as its physical one in horizontal left-to-right writing (margin-inline-end -> margin-right);
/// the two-value logical shorthands (margin-inline: a b) are split by `apply`
fn physical(p: &str) -> String {
    for (logical, a, b) in [("-inline-start", "-left", ""), ("-inline-end", "-right", ""), ("-block-start", "-top", ""), ("-block-end", "-bottom", "")] {
        let _ = b;
        if let Some(head) = p.strip_suffix(logical) { return format!("{head}{a}"); }
        // border-inline-start-width -> border-left-width
        if let Some(at) = p.find(logical) { return format!("{}{}{}", &p[..at], a, &p[at + logical.len()..]); }
    }
    match p { "inset-inline-start" => "left".into(), "inset-inline-end" => "right".into(), "inset-block-start" => "top".into(), "inset-block-end" => "bottom".into(),
        "inline-size" => "width".into(), "block-size" => "height".into(), "min-inline-size" => "min-width".into(), "min-block-size" => "min-height".into(), "max-inline-size" => "max-width".into(), "max-block-size" => "max-height".into(), _ => p.to_string() }
}

fn apply(c: &mut Computed, parent: &Computed, p: &str, v: &str) {
    let physical_name = physical(p);
    let p = physical_name.as_str();
    let p = match p { "inset-left" => "left", "inset-right" => "right", "inset-top" => "top", "inset-bottom" => "bottom", x => x };
    // the logical pair shorthands: margin-inline: start end, padding-block: start end, inset-inline ...
    for (short, a, b) in [("margin-inline", "margin-left", "margin-right"), ("margin-block", "margin-top", "margin-bottom"), ("padding-inline", "padding-left", "padding-right"), ("padding-block", "padding-top", "padding-bottom"), ("inset-inline", "left", "right"), ("inset-block", "top", "bottom")] {
        if p == short { let w = words(v); let (x, y) = match w.as_slice() { [x] => (x.clone(), x.clone()), [x, y, ..] => (x.clone(), y.clone()), _ => return }; apply(c, parent, a, &x); apply(c, parent, b, &y); return; }
    }
    let (em, rem) = (c.font_size, c.root_font_size);
    let lv = v.trim().to_ascii_lowercase();
    let kw = lv.as_str();
    let len = |t: &str| length(t, em, rem);
    let side = |name: &str| ["top", "right", "bottom", "left"].iter().position(|s| *s == name);
    let corner = |name: &str| ["top-left", "top-right", "bottom-right", "bottom-left"].iter().position(|s| *s == name);
    // the inheritance keywords: inherit takes the parent's value, initial/unset the initial (unset inherits for
    // inherited properties)
    if p != "all" && matches!(kw, "inherit" | "initial" | "unset" | "revert") {
        let from = if kw == "inherit" || (kw != "initial" && is_inherited(p)) { parent.clone() } else { Computed::root(c.root_font_size) };
        copy_property(c, &from, p);
        return;
    }
    match p {
        "all" => if matches!(kw, "initial" | "unset" | "revert") {
            let mut fresh = if kw == "initial" { Computed::root(c.root_font_size) } else { parent.child() };
            fresh.display = "inline".into();
            fresh.vars = c.vars.clone();
            *c = fresh;
        },
        "display" => c.display = kw.to_string(),
        // font: [style] [variant] [weight] size[/line-height] family (a system font keyword leaves the values as they are)
        "font" => {
            let w = words(v.trim());
            if let Some(at) = w.iter().position(|t| { let t = t.split('/').next().unwrap_or(""); length(t, parent.font_size, rem).is_some() || matches!(t.to_ascii_lowercase().as_str(), "small" | "medium" | "large" | "x-small" | "x-large" | "xx-small" | "xx-large" | "smaller" | "larger") }) {
                c.font_style = "normal".into(); c.font_weight = 400.0; c.line_height = LineHeight::Normal;
                for t in &w[..at] { let t = t.to_ascii_lowercase(); match t.as_str() { "italic" | "oblique" => c.font_style = t, "normal" | "small-caps" => {} _ => apply(c, parent, "font-weight", &t) } }
                let (size, lh) = match w[at].split_once('/') { Some((a, b)) => (a.to_string(), Some(b.to_string())), None => (w[at].clone(), None) };
                apply(c, parent, "font-size", &size);
                if let Some(lh) = lh { apply(c, parent, "line-height", &lh); }
                let family = w[at + 1..].join(" ");
                if !family.is_empty() { c.other.retain(|(k, _)| k != "font-family"); c.other.push(("font-family".into(), family)); }
            }
        }
        "visibility" => c.visibility = kw.to_string(),
        "position" => c.position = kw.to_string(),
        "flex-direction" => c.flex_direction = kw.to_string(),
        "flex-wrap" => c.flex_wrap = kw.to_string(),
        "justify-content" => c.justify_content = kw.to_string(),
        "align-items" => c.align_items = kw.to_string(),
        "align-self" => c.align_self = kw.to_string(),
        "flex-grow" => if let Some(n) = num(kw) { c.flex_grow = n },
        "flex-shrink" => if let Some(n) = num(kw) { c.flex_shrink = n },
        "flex-basis" => if let Some(l) = len(kw) { c.flex_basis = if kw == "auto" { Len::Auto } else { l } },
        "flex" => {
            let w = words(kw);
            match w.as_slice() {
                [one] if one == "none" => { c.flex_grow = 0.0; c.flex_shrink = 0.0; c.flex_basis = Len::Auto; }
                [one] if one == "auto" => { c.flex_grow = 1.0; c.flex_shrink = 1.0; c.flex_basis = Len::Auto; }
                [one] => if let Some(n) = num(one) { c.flex_grow = n; c.flex_shrink = 1.0; c.flex_basis = Len::Pct(0.0); } else if let Some(l) = len(one) { c.flex_grow = 1.0; c.flex_shrink = 1.0; c.flex_basis = l; },
                [a, b] => if let Some(g) = num(a) { c.flex_grow = g; if let Some(s) = num(b) { c.flex_shrink = s; c.flex_basis = Len::Pct(0.0); } else if let Some(l) = len(b) { c.flex_shrink = 1.0; c.flex_basis = l; } },
                [a, b, d] => if let (Some(g), Some(s), Some(l)) = (num(a), num(b), len(d)) { c.flex_grow = g; c.flex_shrink = s; c.flex_basis = l; },
                _ => {}
            }
        }
        "row-gap" => if let Some(l) = len(kw) { c.row_gap = l },
        "column-gap" => if let Some(l) = len(kw) { c.column_gap = l },
        "gap" | "grid-gap" => { let w: Vec<Len> = words(kw).iter().filter_map(|t| len(t)).collect(); match w.as_slice() { [a] => { c.row_gap = a.clone(); c.column_gap = a.clone(); } [a, b] => { c.row_gap = a.clone(); c.column_gap = b.clone(); } _ => {} } }
        "padding" | "margin" | "inset" => {
            let w: Vec<Len> = words(kw).iter().filter_map(|t| len(t)).collect();
            if let Some(f) = four(&w) { match p { "padding" => c.padding = f, "margin" => c.margin = f, _ => c.inset = f } }
        }
        "width" => if let Some(l) = len(kw) { c.width = l },
        "height" => if let Some(l) = len(kw) { c.height = l },
        "min-width" => if let Some(l) = len(kw) { c.min_width = if l == Len::Auto { Len::Auto } else { l } },
        "min-height" => if let Some(l) = len(kw) { c.min_height = l },
        "max-width" => if let Some(l) = len(kw) { c.max_width = l },
        "max-height" => if let Some(l) = len(kw) { c.max_height = l },
        "z-index" => c.z_index = if kw == "auto" { None } else { num(kw).or_else(|| calc_number(kw)).map(|n| n.round() as i64) },
        "color" => if let Some(x) = colour(kw, parent.color) { c.color = x },
        "background-color" => if let Some(x) = colour(kw, c.color) { c.background = x },
        "background" => {
            // the colour layer of the shorthand (the last layer's colour); none named is transparent
            let last = top_level_commas(kw).pop().unwrap_or_default();
            let last = last.as_str();
            c.background = if kw.contains("gradient(") && !words(last).iter().any(|t| colour(t, c.color).is_some()) { Rgba::CLEAR } else { words(last).iter().rev().find_map(|t| colour(t, c.color)).unwrap_or(Rgba::CLEAR) };
        }
        "opacity" => if let Some(n) = if let Some(p) = kw.strip_suffix('%') { num(p).map(|x| x / 100.0) } else { num(kw) } { c.opacity = n.clamp(0.0, 1.0) },
        "border" | "border-top" | "border-right" | "border-bottom" | "border-left" => {
            let (mut w, mut s, mut col) = (None, None, None);
            for t in words(kw) { if BORDER_STYLES.contains(&t.as_str()) { s = Some(t); } else if let Some(x) = border_width(&t, em, rem) { w = Some(x); } else if let Some(x) = colour(&t, c.color) { col = Some(x); } }
            let sides: Vec<usize> = match p.strip_prefix("border-").and_then(side) { Some(i) => vec![i], None => vec![0, 1, 2, 3] };
            for i in sides { c.border_width[i] = snap_border(w.unwrap_or(3.0)); c.border_style[i] = s.clone().unwrap_or_else(|| "none".into()); c.border_color[i] = col; }
        }
        "border-width" => { let w: Vec<f64> = words(kw).iter().filter_map(|t| border_width(t, em, rem)).map(snap_border).collect(); if let Some(f) = four(&w) { c.border_width = f; } }
        "border-style" => { let w = words(kw); if let Some(f) = four(&w) { c.border_style = f; } }
        "border-color" => { let w: Vec<Option<Rgba>> = words(kw).iter().map(|t| if t == "currentcolor" { None } else { colour(t, c.color) }).collect(); if let Some(f) = four(&w) { c.border_color = f; } }
        "border-radius" => {
            let main = kw.split('/').next().unwrap_or(kw);
            let w: Vec<Len> = words(main).iter().filter_map(|t| len(t)).collect();
            if let Some(f) = four(&w) { c.radius = f; }
        }
        "font-size" => {
            let pf = parent.font_size;
            let size = match kw { "xx-small" => Some(9.0), "x-small" => Some(10.0), "small" => Some(13.0), "medium" => Some(16.0), "large" => Some(18.0), "x-large" => Some(24.0), "xx-large" => Some(32.0), "xxx-large" => Some(48.0),
                "larger" => Some(pf * 1.2), "smaller" => Some(pf / 1.2),
                _ => match length(kw, pf, rem) { Some(Len::Px(x)) => Some(x), Some(Len::Pct(x)) => Some(pf * x / 100.0), _ => None } };
            if let Some(s) = size { c.font_size = s; }
        }
        "font-weight" => {
            let pw = parent.font_weight;
            c.font_weight = match kw { "normal" => 400.0, "bold" => 700.0,
                "bolder" => if pw < 350.0 { 400.0 } else if pw < 550.0 { 700.0 } else { 900.0_f64.max(pw) },
                "lighter" => if pw < 550.0 { 100.0 } else if pw < 750.0 { 400.0 } else { 700.0 },
                _ => num(kw).unwrap_or(c.font_weight) };
        }
        "font-style" => c.font_style = kw.to_string(),
        "line-height" => c.line_height = match kw { "normal" => LineHeight::Normal, _ => match num(kw) { Some(f) => LineHeight::Factor(f), None => match len(kw) { Some(Len::Px(x)) => LineHeight::Px(x), Some(Len::Pct(x)) => LineHeight::Px(x / 100.0 * em), _ => c.line_height.clone() } } },
        "letter-spacing" => if let Some(l) = len(kw) { c.letter_spacing = if l == Len::Px(0.0) { Len::Normal } else { l } },
        "text-align" => c.text_align = kw.to_string(),
        "text-transform" => c.text_transform = kw.to_string(),
        "text-decoration-line" => c.text_decoration_line = kw.to_string(),
        "text-decoration" => { let lines: Vec<String> = words(kw).into_iter().filter(|t| matches!(t.as_str(), "underline" | "overline" | "line-through" | "none")).collect(); c.text_decoration_line = if lines.is_empty() { "none".into() } else { lines.join(" ") }; }
        "white-space" => c.white_space = kw.to_string(),
        "overflow" => { let w = words(kw); match w.as_slice() { [a] => { c.overflow_x = a.clone(); c.overflow_y = a.clone(); } [a, b] => { c.overflow_x = a.clone(); c.overflow_y = b.clone(); } _ => {} } }
        "overflow-x" => c.overflow_x = kw.to_string(),
        "overflow-y" => c.overflow_y = kw.to_string(),
        _ => {
            let w = |c: &mut Computed, i: usize| { if let Some(x) = border_width(kw, em, rem) { c.border_width[i] = snap_border(x); } };
            if let Some(rest) = p.strip_prefix("padding-") { if let (Some(i), Some(l)) = (side(rest), len(kw)) { c.padding[i] = l; } }
            else if let Some(rest) = p.strip_prefix("margin-") { if let (Some(i), Some(l)) = (side(rest), len(kw)) { c.margin[i] = l; } }
            else if let Some(i) = side(p) { if let Some(l) = len(kw) { c.inset[i] = l; } }
            else if let Some(rest) = p.strip_prefix("border-").and_then(|r| r.strip_suffix("-radius")) { if let (Some(i), Some(l)) = (corner(rest), words(kw).first().and_then(|t| len(t))) { c.radius[i] = l; } }
            else if let Some(rest) = p.strip_prefix("border-").and_then(|r| r.strip_suffix("-width")) { if let Some(i) = side(rest) { w(c, i); } }
            else if let Some(rest) = p.strip_prefix("border-").and_then(|r| r.strip_suffix("-style")) { if let Some(i) = side(rest) { c.border_style[i] = kw.to_string(); } }
            else if let Some(rest) = p.strip_prefix("border-").and_then(|r| r.strip_suffix("-color")) { if let Some(i) = side(rest) { c.border_color[i] = if kw == "currentcolor" { None } else { colour(kw, c.color) }; } }
            else { c.other.retain(|(k, _)| k != p); c.other.push((p.to_string(), v.trim().to_string())); }
        }
    }
}
fn is_inherited(p: &str) -> bool { matches!(p, "color" | "visibility" | "font-size" | "font-weight" | "font-style" | "line-height" | "letter-spacing" | "text-align" | "text-transform" | "white-space") }
fn copy_property(c: &mut Computed, from: &Computed, p: &str) {
    match p {
        "color" => c.color = from.color, "visibility" => c.visibility = from.visibility.clone(), "font-size" => c.font_size = from.font_size, "font-weight" => c.font_weight = from.font_weight,
        "font-style" => c.font_style = from.font_style.clone(), "line-height" => c.line_height = from.line_height.clone(), "letter-spacing" => c.letter_spacing = from.letter_spacing.clone(),
        "text-align" => c.text_align = from.text_align.clone(), "text-transform" => c.text_transform = from.text_transform.clone(), "white-space" => c.white_space = from.white_space.clone(),
        "display" => c.display = from.display.clone(), "background-color" | "background" => c.background = from.background, "opacity" => c.opacity = from.opacity,
        "padding" => c.padding = from.padding.clone(), "margin" => c.margin = from.margin.clone(), "width" => c.width = from.width.clone(), "height" => c.height = from.height.clone(),
        "border" => { c.border_width = from.border_width; c.border_style = from.border_style.clone(); c.border_color = from.border_color; }
        _ => {}
    }
}

// ---- getComputedStyle's text, for comparing with a browser ---------------------------------------------------------------
pub fn num_text(x: f64) -> String {
    let r = (x * 1e6).round() / 1e6;
    let mut t = format!("{:.6}", r);
    while t.contains('.') && (t.ends_with('0') || t.ends_with('.')) { t.pop(); }
    if t == "-0" { "0".into() } else { t }
}
fn len_text(l: &Len) -> String { match l { Len::Px(x) => format!("{}px", num_text(*x)), Len::Pct(x) => format!("{}%", num_text(*x)), Len::Auto => "auto".into(), Len::None => "none".into(), Len::Normal => "normal".into(), Len::Calc(t) => t.clone() } }
pub fn colour_text(c: &Rgba) -> String {
    let [r, g, b, _] = c.bytes();
    if c.a >= 1.0 { format!("rgb({r}, {g}, {b})") } else {
        let a8 = (c.a * 255.0).round() / 255.0;
        // a browser keeps alpha in 8 bits and writes the shortest of 2 or 3 decimals that reads back as the same byte
        let two = (a8 * 100.0).round() / 100.0;
        let a = if ((two * 255.0).round() - a8 * 255.0).abs() < 1e-9 { two } else { (a8 * 1000.0).round() / 1000.0 };
        format!("rgba({r}, {g}, {b}, {})", num_text(a))
    }
}
/// getComputedStyle's value for a property, as Chromium writes it
pub fn computed_text(c: &Computed, p: &str) -> Option<String> {
    let sides = ["top", "right", "bottom", "left"];
    let corners = ["top-left", "top-right", "bottom-right", "bottom-left"];
    Some(match p {
        "display" => c.display.clone(), "visibility" => c.visibility.clone(), "position" => c.position.clone(),
        "flex-direction" => c.flex_direction.clone(), "flex-wrap" => c.flex_wrap.clone(), "justify-content" => c.justify_content.clone(), "align-items" => c.align_items.clone(), "align-self" => c.align_self.clone(),
        "flex-grow" => num_text(c.flex_grow), "flex-shrink" => num_text(c.flex_shrink), "flex-basis" => len_text(&c.flex_basis),
        "row-gap" => len_text(&c.row_gap), "column-gap" => len_text(&c.column_gap),
        "width" => len_text(&c.width), "height" => len_text(&c.height), "min-width" => len_text(&c.min_width), "min-height" => len_text(&c.min_height), "max-width" => len_text(&c.max_width), "max-height" => len_text(&c.max_height),
        "z-index" => c.z_index.map(|z| z.to_string()).unwrap_or_else(|| "auto".into()),
        "color" => colour_text(&c.color), "background-color" => colour_text(&c.background), "opacity" => num_text(c.opacity),
        "font-size" => format!("{}px", num_text(c.font_size)), "font-weight" => num_text(c.font_weight), "font-style" => c.font_style.clone(),
        "line-height" => match c.line_height_px() { None => "normal".into(), Some(x) => format!("{}px", num_text(x)) },
        "letter-spacing" => len_text(&c.letter_spacing),
        "text-align" => c.text_align.clone(), "text-transform" => c.text_transform.clone(), "text-decoration-line" => c.text_decoration_line.clone(), "white-space" => c.white_space.clone(),
        "overflow-x" => c.overflow_x.clone(), "overflow-y" => c.overflow_y.clone(),
        _ => {
            if let Some(i) = p.strip_prefix("padding-").and_then(|r| sides.iter().position(|s| *s == r)) { return Some(len_text(&c.padding[i])); }
            if let Some(i) = p.strip_prefix("margin-").and_then(|r| sides.iter().position(|s| *s == r)) { return Some(len_text(&c.margin[i])); }
            if let Some(i) = sides.iter().position(|s| *s == p) { return Some(len_text(&c.inset[i])); }
            let b = p.strip_prefix("border-")?;
            if let Some(i) = b.strip_suffix("-radius").and_then(|r| corners.iter().position(|s| *s == r)) { return Some(len_text(&c.radius[i])); }
            if let Some(i) = b.strip_suffix("-width").and_then(|r| sides.iter().position(|s| *s == r)) { return Some(format!("{}px", num_text(c.used_border()[i]))); }
            if let Some(i) = b.strip_suffix("-style").and_then(|r| sides.iter().position(|s| *s == r)) { return Some(c.border_style[i].clone()); }
            if let Some(i) = b.strip_suffix("-color").and_then(|r| sides.iter().position(|s| *s == r)) { return Some(colour_text(&c.border_colour(i))); }
            return None;
        }
    })
}
