//! The CSS values the two packages hand CodeMirror (colours, lengths, boxes, outlines), parsed into numbers egui can
//! draw with, and printed in the one spelling the stories compare (`rgba(r,g,b,a)`, px numbers).

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    /// 0..=1, not premultiplied
    pub a: f32,
}

impl Rgba {
    pub const TRANSPARENT: Rgba = Rgba { r: 0, g: 0, b: 0, a: 0.0 };
    pub fn to_color32(self) -> egui::Color32 {
        egui::Color32::from_rgba_unmultiplied(self.r, self.g, self.b, (self.a * 255.0).round() as u8)
    }
}

impl std::fmt::Display for Rgba {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "rgba({},{},{},{})", self.r, self.g, self.b, num((self.a as f64 * 1000.0).round() / 1000.0))
    }
}

/// A number the way JavaScript prints it (`1`, `0.87`, `1.43125`).
pub fn num(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{}", v)
    }
}

/// `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, `rgb()`, `rgba()`, `transparent`, `black`, `white`.
pub fn parse_color(css: &str) -> Option<Rgba> {
    let s = css.trim().to_ascii_lowercase();
    match s.as_str() {
        "transparent" => return Some(Rgba::TRANSPARENT),
        "black" => return Some(Rgba { r: 0, g: 0, b: 0, a: 1.0 }),
        "white" => return Some(Rgba { r: 255, g: 255, b: 255, a: 1.0 }),
        _ => {}
    }
    if let Some(h) = s.strip_prefix('#') {
        let full: String = if h.len() <= 4 { h.chars().flat_map(|c| [c, c]).collect() } else { h.to_string() };
        let byte = |i: usize| u8::from_str_radix(full.get(i..i + 2)?, 16).ok();
        let a = if full.len() == 8 { byte(6)? as f32 / 255.0 } else { 1.0 };
        return Some(Rgba { r: byte(0)?, g: byte(2)?, b: byte(4)?, a });
    }
    let inner = s.strip_prefix("rgba(").or_else(|| s.strip_prefix("rgb("))?.strip_suffix(')')?;
    let n: Vec<f32> = inner.split(',').map(|x| x.trim().parse::<f32>()).collect::<Result<_, _>>().ok()?;
    if n.len() < 3 {
        return None;
    }
    Some(Rgba { r: n[0] as u8, g: n[1] as u8, b: n[2] as u8, a: *n.get(3).unwrap_or(&1.0) })
}

/// A length in px (`4px`, `0`, a bare number). `em` lengths are kept as em by callers that need them.
pub fn parse_px(css: &str) -> Option<f32> {
    let s = css.trim();
    if s == "0" {
        return Some(0.0);
    }
    s.strip_suffix("px").unwrap_or(s).trim().parse().ok()
}

/// A padding shorthand: one to four lengths -> [top, right, bottom, left].
pub fn parse_box(css: &str) -> Option<[f32; 4]> {
    let p: Vec<f32> = css.split_whitespace().map(parse_px).collect::<Option<_>>()?;
    let (t, r, b, l) = match p.as_slice() {
        [t] => (*t, *t, *t, *t),
        [t, r] => (*t, *r, *t, *r),
        [t, r, b] => (*t, *r, *b, *r),
        [t, r, b, l] => (*t, *r, *b, *l),
        _ => return None,
    };
    Some([t, r, b, l])
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outline {
    pub width: f32,
    pub style: &'static str,
    pub color: Rgba,
}

/// `1px solid <colour>`, `0`, `none`.
pub fn parse_outline(css: &str) -> Option<Option<Outline>> {
    let s = css.trim();
    if s == "0" || s == "none" || s.is_empty() {
        return Some(None);
    }
    let mut it = s.splitn(3, char::is_whitespace);
    let width = parse_px(it.next()?)?;
    let style = match it.next()? {
        "solid" => "solid",
        "dotted" => "dotted",
        "dashed" => "dashed",
        _ => return None,
    };
    let color = parse_color(it.next()?)?;
    Some(Some(Outline { width, style, color }))
}

pub fn fmt_box(b: [f32; 4]) -> String {
    b.iter().map(|v| num(*v as f64)).collect::<Vec<_>>().join(" ")
}

pub fn fmt_outline(o: Option<Outline>) -> String {
    match o {
        None => "none".into(),
        Some(o) => format!("{}px {} {}", num(o.width as f64), o.style, o.color),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn colours() {
        assert_eq!(parse_color("#fff").unwrap().to_string(), "rgba(255,255,255,1)");
        assert_eq!(parse_color("rgba(0, 0, 0, 0.87)").unwrap().to_string(), "rgba(0,0,0,0.87)");
        assert_eq!(parse_color("#ae38a782").unwrap().to_string(), "rgba(174,56,167,0.51)");
        assert_eq!(fmt_outline(parse_outline("2px solid #1976d2").unwrap()), "2px solid rgba(25,118,210,1)");
        assert_eq!(fmt_box(parse_box("4px 0").unwrap()), "4 0 4 0");
    }
}
