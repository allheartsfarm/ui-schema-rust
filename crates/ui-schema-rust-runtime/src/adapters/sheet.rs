// The style sheet Emotion's cache writes into, kept in memory, and which of its rules reach an element: the rules whose
// selector matches the element's classes (and its ancestors', for descendant and child selectors), in the state it is
// in (hover, focus, disabled ...), at the screen width (min-width/max-width media), ordered by specificity then sheet
// order as a browser cascades them. egui reads an element's declarations here and turns them into values (./style.rs).
// Selectors a shell can't hold to an element (siblings, :not(), pseudo-elements) never match; they are counted so a
// screen shows what it left out.
#![allow(dead_code)]

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Compound { pub tag: Option<String>, pub id: Option<String>, pub classes: Vec<String>, pub states: Vec<String>, pub unsupported: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum Comb { Descendant, Child }
#[derive(Clone, Debug, PartialEq)]
pub struct Selector { pub parts: Vec<(Comb, Compound)>, pub specificity: (u32, u32, u32) }
#[derive(Clone, Debug)]
pub struct Rule { pub selectors: Vec<Selector>, pub decls: String, pub min_width: Option<f64>, pub max_width: Option<f64>, pub order: usize }

/// An element as the matcher sees it: its tag, classes and the states it is in
#[derive(Clone, Debug, Default)]
pub struct Element { pub tag: String, pub id: Option<String>, pub classes: Vec<String>, pub states: Vec<String> }

const STATES: &[&str] = &["hover", "focus", "focus-visible", "focus-within", "active", "disabled", "checked", "first-child", "last-child", "empty", "required", "invalid", "read-only", "placeholder-shown"];

fn compound(t: &str) -> Compound {
    let mut c = Compound::default();
    let cs: Vec<char> = t.chars().collect();
    let mut i = 0;
    let ident = |i: &mut usize| { let s = *i; while *i < cs.len() && (cs[*i].is_alphanumeric() || cs[*i] == '-' || cs[*i] == '_' || cs[*i] == '\\') { *i += 1; } cs[s..*i].iter().collect::<String>() };
    while i < cs.len() {
        match cs[i] {
            '.' => { i += 1; let n = ident(&mut i); c.classes.push(n); }
            '#' => { i += 1; c.id = Some(ident(&mut i)); }
            ':' => {
                i += 1;
                if cs.get(i) == Some(&':') { c.unsupported = true; i += 1; ident(&mut i); continue; }
                let n = ident(&mut i);
                if cs.get(i) == Some(&'(') { c.unsupported = true; let mut d = 0; while i < cs.len() { if cs[i] == '(' { d += 1 } if cs[i] == ')' { d -= 1; if d == 0 { i += 1; break; } } i += 1; } continue; }
                if STATES.contains(&n.as_str()) { c.states.push(n); } else { c.unsupported = true; }
            }
            '[' => { c.unsupported = true; while i < cs.len() && cs[i] != ']' { i += 1; } i += 1; }
            '*' => { i += 1; }
            ch if ch.is_alphabetic() => { let n = ident(&mut i); c.tag = Some(n.to_ascii_lowercase()); }
            _ => { c.unsupported = true; i += 1; }
        }
    }
    c
}

/// a selector list's one selector: compounds joined by descendant or child combinators; sibling combinators can't match
pub fn selector(t: &str) -> Selector {
    let mut parts = vec![];
    let mut comb = Comb::Descendant;
    let mut cur = String::new();
    let mut unsupported = false;
    let (mut depth, mut chars) = (0, t.trim().chars().peekable());
    let push = |cur: &mut String, comb: &mut Comb, parts: &mut Vec<(Comb, Compound)>| { if !cur.trim().is_empty() { parts.push((comb.clone(), compound(cur.trim()))); *comb = Comb::Descendant; } cur.clear(); };
    while let Some(ch) = chars.next() {
        match ch {
            '(' => { depth += 1; cur.push(ch); }
            ')' => { depth -= 1; cur.push(ch); }
            '>' if depth == 0 => { push(&mut cur, &mut comb, &mut parts); comb = Comb::Child; }
            '+' | '~' if depth == 0 => { unsupported = true; push(&mut cur, &mut comb, &mut parts); }
            c if c.is_whitespace() && depth == 0 => { push(&mut cur, &mut comb, &mut parts); }
            _ => cur.push(ch),
        }
    }
    push(&mut cur, &mut comb, &mut parts);
    if unsupported { if let Some(last) = parts.last_mut() { last.1.unsupported = true; } }
    let mut sp = (0, 0, 0);
    for (_, c) in &parts { sp.0 += c.id.is_some() as u32; sp.1 += (c.classes.len() + c.states.len()) as u32; sp.2 += c.tag.is_some() as u32; }
    Selector { parts, specificity: sp }
}

fn split_top(t: &str, at: char) -> Vec<String> {
    let (mut d, mut out, mut cur) = (0, vec![], String::new());
    for ch in t.chars() { match ch { '(' | '[' => { d += 1; cur.push(ch) } ')' | ']' => { d -= 1; cur.push(ch) } c if c == at && d == 0 => out.push(std::mem::take(&mut cur)), _ => cur.push(ch) } }
    out.push(cur);
    out
}
fn media_widths(q: &str) -> (Option<f64>, Option<f64>, bool) {
    let q = q.to_ascii_lowercase().replace(' ', "");
    let num = |key: &str| q.find(key).and_then(|i| { let rest = &q[i + key.len()..]; let e = rest.find("px").unwrap_or(rest.len()); rest[..e].parse::<f64>().ok() });
    let other = q.contains("prefers-") || q.contains("print") || q.contains("hover:none") || q.contains("pointer:");
    (num("min-width:"), num("max-width:"), other)
}

#[derive(Clone, Debug, Default)]
pub struct Sheet { pub rules: Vec<Rule>, pub skipped: usize }
impl Sheet {
    /// one rule as Emotion inserts it: "selectors{declarations}" or "@media (...){selectors{declarations}...}"
    pub fn insert(&mut self, text: &str) {
        let t = text.trim();
        if let Some(rest) = t.strip_prefix("@media") {
            let Some(open) = rest.find('{') else { return };
            let (min, max, other) = media_widths(&rest[..open]);
            if other { self.skipped += 1; return; }
            let body = rest[open + 1..].trim_end().strip_suffix('}').unwrap_or("");
            let mut inner = Sheet::default();
            let mut depth = 0; let mut start = 0;
            for (i, ch) in body.char_indices() { match ch { '{' => depth += 1, '}' => { depth -= 1; if depth == 0 { inner.insert(&body[start..=i]); start = i + 1; } } _ => {} } }
            for mut r in inner.rules { r.min_width = min.or(r.min_width); r.max_width = max.or(r.max_width); r.order = self.rules.len(); self.rules.push(r); }
            return;
        }
        if t.starts_with('@') { self.skipped += 1; return; }
        let Some(open) = t.find('{') else { return };
        let decls = t[open + 1..].trim_end().strip_suffix('}').unwrap_or("").to_string();
        let selectors: Vec<Selector> = split_top(&t[..open], ',').iter().map(|s| selector(s)).collect();
        if selectors.iter().all(|s| s.parts.last().map(|p| p.1.unsupported).unwrap_or(true)) { self.skipped += 1; }
        self.rules.push(Rule { selectors, decls, min_width: None, max_width: None, order: self.rules.len() });
    }
    pub fn clear(&mut self) { self.rules.clear(); self.skipped = 0; }

    /// The declarations that reach `el` (its ancestors nearest first), cascaded: specificity, then sheet order
    pub fn declarations_for(&self, el: &Element, ancestors: &[Element], width: f64) -> String {
        let mut hits: Vec<((u32, u32, u32), usize, &str)> = vec![];
        for r in &self.rules {
            if r.min_width.is_some_and(|m| width < m) || r.max_width.is_some_and(|m| width > m) { continue; }
            if let Some(sp) = r.selectors.iter().filter(|s| matches(s, el, ancestors)).map(|s| s.specificity).max() { hits.push((sp, r.order, &r.decls)); }
        }
        hits.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
        hits.iter().map(|h| { let d = h.2.trim(); if d.ends_with(';') || d.is_empty() { d.to_string() } else { format!("{d};") } }).collect()
    }
}

fn fits(c: &Compound, el: &Element) -> bool {
    !c.unsupported
        && c.tag.as_ref().is_none_or(|t| *t == el.tag)
        && c.id.as_ref().is_none_or(|i| Some(i) == el.id.as_ref())
        && c.classes.iter().all(|k| el.classes.contains(k))
        && c.states.iter().all(|s| el.states.contains(s) || (s == "disabled" && el.classes.iter().any(|k| k == "Mui-disabled")))
}
/// a selector matches when its last compound fits the element and each earlier one fits an ancestor (any for a
/// descendant combinator, the parent for a child combinator)
pub fn matches(s: &Selector, el: &Element, ancestors: &[Element]) -> bool {
    let Some(((_, last), rest)) = s.parts.split_last() else { return false };
    if !fits(last, el) { return false; }
    let mut comb = s.parts.last().map(|p| p.0.clone()).unwrap_or(Comb::Descendant);
    let mut at = 0usize;
    for (c_comb, c) in rest.iter().rev() {
        match comb {
            Comb::Child => { if at >= ancestors.len() || !fits(c, &ancestors[at]) { return false; } at += 1; }
            Comb::Descendant => { let mut found = false; while at < ancestors.len() { let ok = fits(c, &ancestors[at]); at += 1; if ok { found = true; break; } } if !found { return false; } }
        }
        comb = c_comb.clone();
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn el(classes: &[&str], states: &[&str]) -> Element { Element { tag: "div".into(), id: None, classes: classes.iter().map(|s| s.to_string()).collect(), states: states.iter().map(|s| s.to_string()).collect() } }
    #[test]
    fn cascade_by_specificity_then_order_state_and_width() {
        let mut sh = Sheet::default();
        for r in [".css-a.Mui-disabled{color:gray;}", ".css-a{color:red;padding:8px;}", ".css-a:hover{color:blue;}", "@media (min-width:600px){.css-a{padding:16px;}}", ".css-p .css-a{margin:2px;}", ".css-q>.css-a{margin:4px;}", ".css-a::after{content:'';}", ".css-a+.css-a{margin-left:8px;}"] { sh.insert(r); }
        assert_eq!(sh.declarations_for(&el(&["css-a"], &[]), &[], 400.0), "color:red;padding:8px;");
        assert_eq!(sh.declarations_for(&el(&["css-a"], &["hover"]), &[], 400.0), "color:red;padding:8px;color:blue;");
        assert_eq!(sh.declarations_for(&el(&["css-a", "Mui-disabled"], &[]), &[], 800.0), "color:red;padding:8px;padding:16px;color:gray;");
        assert_eq!(sh.declarations_for(&el(&["css-a"], &[]), &[el(&["x"], &[]), el(&["css-p"], &[])], 400.0), "color:red;padding:8px;margin:2px;");
        assert_eq!(sh.declarations_for(&el(&["css-a"], &[]), &[el(&["css-q"], &[])], 400.0), "color:red;padding:8px;margin:4px;");
        assert_eq!(sh.declarations_for(&el(&["css-a"], &[]), &[el(&["x"], &[]), el(&["css-q"], &[])], 400.0), "color:red;padding:8px;");
        assert_eq!(sh.skipped, 2);
    }
}
