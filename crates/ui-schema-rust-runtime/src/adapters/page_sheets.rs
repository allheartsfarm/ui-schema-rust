// Style sheets by their text, read once. A page asks for a sheet each time it gathers its style elements (after any
// style element moves, a restyle, an adopted sheet, a shadow root); the text is the same almost every time, so:
// 1. sheets the translator found in the library (string constants and the package's .css files that read as style
//    sheets) are parsed at translation time by this file's own `compile_source`, with page_css's parser, and stored in
//    the crate as a compact form (page_sheets_known.rs): at run time they are decoded, never parsed;
// 2. any other text is parsed once per thread and remembered (a theme switch, a sheet a test or the app writes).
// Text that changes keeps the old path: a new text is a new sheet. Either way the Sheet is the one page_css's parser
// makes for that text (compiled_sheets_read_as_parsed holds the two equal), so selectors, declarations and the
// invalidation data (Sheet::reach, has_keys, has_names) are the same.
use crate::adapters::page_css::{Comb, Complex, FontFace, Rule, Sheet, Simple};
use std::cell::RefCell;

/// a sheet text's key: its length and two 64-bit FNV-1a hashes with different seeds
pub type Key = (u64, u64, usize);
pub fn key_of(t: &str) -> Key {
    let (mut a, mut b): (u64, u64) = (0xcbf29ce484222325, 0x84222325cbf29ce4);
    for x in t.bytes() { a = (a ^ x as u64).wrapping_mul(0x100000001b3); b = (b ^ x as u64).wrapping_mul(0x100000001b3).rotate_left(5); }
    (a, b, t.len())
}

/// how many distinct run-time texts a thread keeps (the oldest goes first)
const KEEP: usize = 64;
thread_local! {
    static MEMO: RefCell<Vec<(Key, std::rc::Rc<str>, Sheet)>> = const { RefCell::new(Vec::new()) };
    static STATS: RefCell<(usize, usize, usize)> = const { RefCell::new((0, 0, 0)) };
}

/// the sheet for a style text: compiled ahead, remembered, or parsed now (and remembered)
pub fn sheet_for(text: &str) -> Sheet {
    let k = key_of(text);
    if let Some(s) = MEMO.with(|m| m.borrow().iter().find(|(x, t, _)| *x == k && **t == *text).map(|e| e.2.clone())) { STATS.with(|s| s.borrow_mut().0 += 1); return s; }
    let sheet = match crate::adapters::page_sheets_known::KNOWN.iter().find(|(x, _)| *x == k) {
        Some((_, bytes)) => { STATS.with(|s| s.borrow_mut().1 += 1); decode(bytes).unwrap_or_else(|| parse(text)) }
        None => { STATS.with(|s| s.borrow_mut().2 += 1); parse(text) }
    };
    MEMO.with(|m| { let mut m = m.borrow_mut(); if m.len() >= KEEP { m.remove(0); } m.push((k, text.into(), sheet.clone())); });
    sheet
}
fn parse(text: &str) -> Sheet { let mut s = Sheet::default(); s.insert(text); s }
/// (remembered, decoded from the compiled form, parsed) since the thread started
pub fn stats() -> (usize, usize, usize) { STATS.with(|s| *s.borrow()) }

// ---- the compiled form ----------------------------------------------------------------------------------------
// A byte string: lengths and numbers as LEB128, text as length + UTF-8, enums as one tag byte. It holds exactly what
// Sheet::insert makes (rules in order with selectors, declarations and media; dropped count; other at-rules; fonts).

struct W(Vec<u8>);
impl W {
    fn n(&mut self, mut v: u64) { loop { let b = (v & 0x7f) as u8; v >>= 7; if v == 0 { self.0.push(b); break; } self.0.push(b | 0x80); } }
    fn i(&mut self, v: i64) { self.n(((v << 1) ^ (v >> 63)) as u64); }
    fn s(&mut self, t: &str) { self.n(t.len() as u64); self.0.extend_from_slice(t.as_bytes()); }
    fn f(&mut self, v: f64) { self.0.extend_from_slice(&v.to_le_bytes()); }
    fn comb(&mut self, c: &Comb) { self.0.push(match c { Comb::Descendant => 0, Comb::Child => 1, Comb::Next => 2, Comb::Subsequent => 3 }); }
    fn complex(&mut self, c: &Complex) {
        self.n(c.parts.len() as u64);
        for (comb, simples) in &c.parts { self.comb(comb); self.n(simples.len() as u64); for x in simples { self.simple(x); } }
        match &c.element { Some(e) => { self.0.push(1); self.s(e); } None => self.0.push(0) }
    }
    fn list(&mut self, l: &[Complex]) { self.n(l.len() as u64); for c in l { self.complex(c); } }
    fn simple(&mut self, x: &Simple) {
        match x {
            Simple::Universal => self.0.push(0),
            Simple::Tag(t) => { self.0.push(1); self.s(t); }
            Simple::Id(t) => { self.0.push(2); self.s(t); }
            Simple::Class(t) => { self.0.push(3); self.s(t); }
            Simple::Attr(a, b, c, ci) => { self.0.push(4); self.s(a); self.s(b); self.s(c); self.0.push(*ci as u8); }
            Simple::Pseudo(t) => { self.0.push(5); self.s(t); }
            Simple::Nth(k, a, b) => { self.0.push(6); self.s(k); self.i(*a); self.i(*b); }
            Simple::Not(l) => { self.0.push(7); self.list(l); }
            Simple::Is(l) => { self.0.push(8); self.list(l); }
            Simple::Where(l) => { self.0.push(9); self.list(l); }
            Simple::Has(l) => { self.0.push(10); self.n(l.len() as u64); for (comb, c) in l { self.comb(comb); self.complex(c); } }
            Simple::Unknown(t) => { self.0.push(11); self.s(t); }
        }
    }
}

/// a parsed sheet as its compiled form
pub fn encode(s: &Sheet) -> Vec<u8> {
    let mut w = W(vec![]);
    w.n(s.rules.len() as u64);
    for r in s.rules.iter() {
        w.list(&r.selectors);
        w.n(r.decls.len() as u64);
        for (p, v, imp) in &r.decls { w.s(p); w.s(v); w.0.push(*imp as u8); }
        w.n(r.media.len() as u64);
        for m in &r.media { w.s(m); }
        w.n(r.order as u64);
    }
    w.n(s.dropped as u64);
    w.n(s.at_rules.len() as u64);
    for a in &s.at_rules { w.s(a); }
    w.n(s.font_faces.len() as u64);
    for f in &s.font_faces { w.s(&f.family); w.f(f.weight.0); w.f(f.weight.1); w.0.push(f.italic as u8); w.n(f.srcs.len() as u64); for x in &f.srcs { w.s(x); } }
    w.0
}

struct Rd<'a>(&'a [u8], usize);
impl Rd<'_> {
    fn b(&mut self) -> Option<u8> { let v = *self.0.get(self.1)?; self.1 += 1; Some(v) }
    fn n(&mut self) -> Option<u64> { let (mut v, mut sh) = (0u64, 0); loop { let b = self.b()?; v |= ((b & 0x7f) as u64) << sh; if b & 0x80 == 0 { return Some(v); } sh += 7; if sh > 63 { return None; } } }
    fn u(&mut self) -> Option<usize> { self.n().map(|v| v as usize) }
    fn i(&mut self) -> Option<i64> { let v = self.n()?; Some(((v >> 1) as i64) ^ -((v & 1) as i64)) }
    fn s(&mut self) -> Option<String> { let l = self.u()?; let t = std::str::from_utf8(self.0.get(self.1..self.1 + l)?).ok()?.to_string(); self.1 += l; Some(t) }
    fn f(&mut self) -> Option<f64> { let x = self.0.get(self.1..self.1 + 8)?; self.1 += 8; Some(f64::from_le_bytes(x.try_into().ok()?)) }
    fn comb(&mut self) -> Option<Comb> { Some(match self.b()? { 0 => Comb::Descendant, 1 => Comb::Child, 2 => Comb::Next, 3 => Comb::Subsequent, _ => return None }) }
    fn complex(&mut self) -> Option<Complex> {
        let k = self.u()?;
        let mut parts = Vec::with_capacity(k);
        for _ in 0..k { let c = self.comb()?; let m = self.u()?; let mut v = Vec::with_capacity(m); for _ in 0..m { v.push(self.simple()?); } parts.push((c, v)); }
        let element = if self.b()? == 1 { Some(self.s()?) } else { None };
        Some(Complex { parts, element })
    }
    fn list(&mut self) -> Option<Vec<Complex>> { let k = self.u()?; (0..k).map(|_| self.complex()).collect() }
    fn simple(&mut self) -> Option<Simple> {
        Some(match self.b()? {
            0 => Simple::Universal,
            1 => Simple::Tag(self.s()?),
            2 => Simple::Id(self.s()?),
            3 => Simple::Class(self.s()?),
            4 => Simple::Attr(self.s()?, self.s()?, self.s()?, self.b()? == 1),
            5 => Simple::Pseudo(self.s()?),
            6 => Simple::Nth(self.s()?, self.i()?, self.i()?),
            7 => Simple::Not(self.list()?),
            8 => Simple::Is(self.list()?),
            9 => Simple::Where(self.list()?),
            10 => { let k = self.u()?; Simple::Has((0..k).map(|_| Some((self.comb()?, self.complex()?))).collect::<Option<Vec<_>>>()?) }
            11 => Simple::Unknown(self.s()?),
            _ => return None,
        })
    }
}

/// a compiled form back into its sheet (None: not one this version wrote; the caller parses the text instead)
pub fn decode(bytes: &[u8]) -> Option<Sheet> {
    let mut r = Rd(bytes, 0);
    let k = r.u()?;
    let mut rules = Vec::with_capacity(k);
    for _ in 0..k {
        let selectors = r.list()?;
        let d = r.u()?;
        let mut decls = Vec::with_capacity(d);
        for _ in 0..d { decls.push((r.s()?, r.s()?, r.b()? == 1)); }
        let m = r.u()?;
        let media = (0..m).map(|_| r.s()).collect::<Option<Vec<_>>>()?;
        rules.push(Rule { selectors, decls, media, order: r.u()? });
    }
    let mut s = Sheet { rules: std::rc::Rc::new(rules), dropped: r.u()?, ..Sheet::default() };
    let a = r.u()?;
    s.at_rules = (0..a).map(|_| r.s()).collect::<Option<Vec<_>>>()?;
    let f = r.u()?;
    for _ in 0..f {
        let family = r.s()?; let weight = (r.f()?, r.f()?); let italic = r.b()? == 1;
        let n = r.u()?; let srcs = (0..n).map(|_| r.s()).collect::<Option<Vec<_>>>()?;
        s.font_faces.push(FontFace { family, weight, italic, srcs });
    }
    if r.1 != bytes.len() { return None; }
    Some(s)
}

/// page_sheets_known.rs for a crate: each text parsed by page_css (as the page would) and stored compiled. Texts that
/// hold no rule at all are left out.
pub fn compile_source(texts: &[String]) -> String {
    let mut out = String::from("// Style sheets found in the translated library, parsed at translation time (page_sheets.rs compile_source).\n// Generated: do not edit.\npub static KNOWN: &[(crate::adapters::page_sheets::Key, &[u8])] = &[\n");
    let mut seen = std::collections::HashSet::new();
    for t in texts {
        let k = key_of(t);
        if !seen.insert(k) { continue; }
        let s = parse(t);
        if s.rules.is_empty() && s.font_faces.is_empty() { continue; }
        let bytes = encode(&s);
        out.push_str(&format!("    (({}, {}, {}), b\"", k.0, k.1, k.2));
        for b in bytes { match b { b'"' => out.push_str("\\\""), b'\\' => out.push_str("\\\\"), 0x20..=0x7e => out.push(b as char), _ => out.push_str(&format!("\\x{b:02x}")) } }
        out.push_str("\"),\n");
    }
    out.push_str("];\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    const CSS: &str = ".a, #b > .c:hover::before { color: red; --x: 1px !important } @media (max-width: 600px) { div ~ p:not(.q, [data-x=\"y\" i]) { margin: 0 } }
        .p:has(> .k + .m) :nth-child(2n+1 of .z), :is(a, b):where(.w) { padding: var(--x, 2px) } @font-face { font-family: \"F\"; src: url(f.woff2), local(G); font-weight: 300 700 }
        @keyframes k { from { opacity: 0 } } .n { & .o { color: blue } } ::selection { color: red } ;;";
    #[test]
    fn compiled_sheets_read_as_parsed() {
        let s = parse(CSS);
        let d = decode(&encode(&s)).unwrap();
        assert_eq!(format!("{:?}", (&*s.rules, s.dropped, &s.at_rules, &s.font_faces)), format!("{:?}", (&*d.rules, d.dropped, &d.at_rules, &d.font_faces)));
        assert_eq!((s.reach(), s.has_keys(), s.has_names()), (d.reach(), d.has_keys(), d.has_names()));
        assert!(decode(&encode(&s)[..10]).is_none());
    }
    #[test]
    fn one_parse_per_text() {
        let t = format!("{CSS} .unique-{} {{ color: red }}", line!());
        let before = stats();
        let a = sheet_for(&t); let b = sheet_for(&t);
        let after = stats();
        assert_eq!((after.0 - before.0, after.2 - before.2), (1, 1));
        assert!(std::rc::Rc::ptr_eq(&a.rules, &b.rules));
    }
}
