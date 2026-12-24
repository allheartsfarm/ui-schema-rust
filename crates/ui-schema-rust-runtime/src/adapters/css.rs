// The styling adapter's core (no runtime values, no egui): what Emotion 11.14 and stylis 4.2 answer, in Rust, so a
// translated Material UI (or any CSS-in-JS caller) gets the same class names and rules with no JavaScript host, and the
// egui drawing gets typed style values (./style.rs) from the same rules. Held to the libraries' own answers by
// adapters/test/fixtures/ports/styling.ndjson (recorded by adapters/styling/record.mjs; replayed by
// rust/ao-ui-adapters/tests/cases.rs). Port wrappers over runtime values: ./styling.rs.
//
// stylis's parser is a hand-written state machine whose answers depend on its exact steps (where `&` and pseudo
// classes are joined, which whitespace is kept), so compile() follows its algorithm step for step, over UTF-16 code
// units as JavaScript strings are. stylis and Emotion are MIT licensed (Copyright (c) 2016-present Sultan Tarimo;
// Copyright (c) Emotion team and other contributors).
#![allow(dead_code)]
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::{Rc, Weak};

pub type S = Vec<u16>;
pub fn u(t: &str) -> S { t.encode_utf16().collect() }
pub fn st(t: &[u16]) -> String { String::from_utf16_lossy(t) }
fn at(t: &[u16], i: i64) -> i64 { if i < 0 { 0 } else { t.get(i as usize).map(|c| *c as i64).unwrap_or(0) } }
fn index_of(t: &[u16], pat: &[u16]) -> i64 { if pat.is_empty() { return 0; } t.windows(pat.len()).position(|w| w == pat).map(|p| p as i64).unwrap_or(-1) }
/// JavaScript's String.prototype.slice(begin, end): negative counts from the end, an empty answer when begin >= end
fn js_slice(t: &[u16], begin: i64, end: Option<i64>) -> S {
    let n = t.len() as i64;
    let norm = |x: i64| if x < 0 { (n + x).max(0) } else { x.min(n) };
    let (b, e) = (norm(begin), norm(end.unwrap_or(n)));
    if b >= e { vec![] } else { t[b as usize..e as usize].to_vec() }
}
fn js_ws(c: u16) -> bool { matches!(c, 9..=13 | 32 | 0xa0 | 0x1680 | 0x2000..=0x200a | 0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000 | 0xfeff) }
fn trim(t: &[u16]) -> S {
    let b = t.iter().position(|c| !js_ws(*c)).unwrap_or(t.len());
    let e = t.iter().rposition(|c| !js_ws(*c)).map(|p| p + 1).unwrap_or(b);
    if b >= e { vec![] } else { t[b..e].to_vec() }
}
/// value.replace(pat, with): the first occurrence (a string pattern), or every one (`all`, a /g pattern)
fn replace(t: &[u16], pat: &[u16], with: &[u16], all: bool) -> S {
    let mut out = vec![];
    let mut i = 0;
    let mut done = false;
    while i < t.len() {
        if !done && !pat.is_empty() && t[i..].starts_with(pat) { out.extend_from_slice(with); i += pat.len(); if !all { done = true; } continue; }
        out.push(t[i]); i += 1;
    }
    out
}
fn cat(a: &[u16], b: &[u16]) -> S { let mut v = a.to_vec(); v.extend_from_slice(b); v }

// ---- stylis elements ---------------------------------------------------------------------------------------------------
pub type ElRef = Rc<RefCell<El>>;
pub type EList = Rc<RefCell<Vec<ElRef>>>;
pub type SList = Rc<RefCell<Vec<S>>>;
#[derive(Clone)]
pub enum Props { List(SList), Text(S) }
#[derive(Clone)]
pub enum Kids { List(EList), Text(S) }
pub struct El {
    pub value: S,
    pub root: Option<Weak<RefCell<El>>>,
    pub parent: Option<Weak<RefCell<El>>>,
    pub kind: String,
    pub props: Props,
    pub children: Kids,
    pub line: i64,
    pub column: i64,
    pub length: i64,
    pub ret: S,
}
pub const COMMENT: &str = "comm";
pub const RULESET: &str = "rule";
pub const DECLARATION: &str = "decl";
pub const IMPORT: &str = "@import";
pub const KEYFRAMES: &str = "@keyframes";
pub const LAYER: &str = "@layer";
fn slist(v: Vec<S>) -> SList { Rc::new(RefCell::new(v)) }
fn elist() -> EList { Rc::new(RefCell::new(vec![])) }

// ---- stylis's tokenizer (its module state, one per text) ---------------------------------------------------------------
struct Tok { line: i64, column: i64, length: i64, position: i64, character: i64, characters: S }
fn token(c: i64) -> i64 {
    match c {
        0 | 9 | 10 | 13 | 32 => 5,
        33 | 43 | 44 | 47 | 62 | 64 | 126 | 59 | 123 | 125 => 4,
        58 => 3,
        34 | 39 | 40 | 91 => 2,
        41 | 93 => 1,
        _ => 0,
    }
}
impl Tok {
    fn alloc(value: &[u16]) -> Tok { Tok { line: 1, column: 1, length: value.len() as i64, position: 0, character: 0, characters: value.to_vec() } }
    fn node(&self, value: S, root: Option<&ElRef>, parent: Option<&ElRef>, kind: &str, props: Props, children: Kids, length: i64) -> ElRef {
        Rc::new(RefCell::new(El { value, root: root.map(Rc::downgrade), parent: parent.map(Rc::downgrade), kind: kind.to_string(), props, children, line: self.line, column: self.column, length, ret: vec![] }))
    }
    fn next(&mut self) -> i64 {
        self.character = if self.position < self.length { let c = at(&self.characters, self.position); self.position += 1; c } else { 0 };
        self.column += 1;
        if self.character == 10 { self.column = 1; self.line += 1; }
        self.character
    }
    fn prev(&mut self) -> i64 {
        self.character = if self.position > 0 { self.position -= 1; at(&self.characters, self.position) } else { 0 };
        self.column -= 1;
        if self.character == 10 { self.column = 1; self.line -= 1; }
        self.character
    }
    fn peek(&self) -> i64 { at(&self.characters, self.position) }
    fn caret(&self) -> i64 { self.position }
    fn slice(&self, b: i64, e: i64) -> S { js_slice(&self.characters, b, Some(e)) }
    fn delimit(&mut self, t: i64) -> S { let b = self.position - 1; let e = self.delimiter(if t == 91 { t + 2 } else if t == 40 { t + 1 } else { t }); trim(&self.slice(b, e)) }
    fn whitespace(&mut self, t: i64) -> S {
        loop { self.character = self.peek(); if self.character == 0 { break; } if self.character < 33 { self.next(); } else { break; } }
        if token(t) > 2 || token(self.character) > 3 { vec![] } else { u(" ") }
    }
    fn escaping(&mut self, index: i64, mut count: i64) -> S {
        loop {
            count -= 1;
            if count == 0 || self.next() == 0 { break; }
            let c = self.character;
            if c < 48 || c > 102 || (c > 57 && c < 65) || (c > 70 && c < 97) { break; }
        }
        let extra = if count < 6 && self.peek() == 32 && self.next() == 32 { 1 } else { 0 };
        self.slice(index, self.caret() + extra)
    }
    fn delimiter(&mut self, t: i64) -> i64 {
        while self.next() != 0 {
            let c = self.character;
            if c == t { return self.position; }
            match c {
                34 | 39 => { if t != 34 && t != 39 { self.delimiter(c); } }
                40 => { if t == 41 { self.delimiter(t); } }
                92 => { self.next(); }
                _ => {}
            }
        }
        self.position
    }
    fn commenter(&mut self, t: i64, index: i64) -> S {
        while self.next() != 0 {
            if t + self.character == 47 + 10 { break; }
            else if t + self.character == 42 + 42 && self.peek() == 47 { break; }
        }
        let body = self.slice(index, self.position - 1);
        let last = if t == 47 { t } else { self.next() };
        let mut out = u("/*"); out.extend(body); out.extend(u("*")); out.push(last as u16); out
    }
    fn identifier(&mut self, index: i64) -> S { while token(self.peek()) == 0 { self.next(); } self.slice(index, self.position) }
}

// ---- stylis's parser ---------------------------------------------------------------------------------------------------
/// stylis compile(text): the elements, nested rules flattened beside their parents as stylis does
pub fn compile(value: &str) -> EList {
    let v = u(value);
    let mut t = Tok::alloc(&v);
    let out = elist();
    let sink = elist(); // stylis appends top-level declarations to the text itself (a TypeError there); dropped here
    parse(&mut t, &[], None, None, None, slist(vec![vec![]]), out.clone(), 0, &Rc::new(RefCell::new(vec![0])), sink);
    out
}

fn set_point(points: &Rc<RefCell<Vec<i64>>>, i: usize, v: i64) { let mut p = points.borrow_mut(); if p.len() <= i { p.resize(i + 1, 0); } p[i] = v; }

#[allow(clippy::too_many_arguments)]
fn parse(t: &mut Tok, value: &[u16], root: Option<&ElRef>, parent: Option<&ElRef>, rule: Option<&ElRef>, rules: SList, rulesets: EList, pseudo: i64, points: &Rc<RefCell<Vec<i64>>>, declarations: EList) -> EList {
    let mut index: usize = 0;
    let mut offset: i64 = 0;
    let mut length = pseudo;
    let mut atrule: i64 = 0;
    let mut property: i64 = 0;
    let mut previous: i64;
    let mut variable: i64 = 1;
    let mut scanning = true;
    let mut ampersand: i64 = 1;
    let mut character: i64 = 0;
    let mut kind: S = vec![];
    #[allow(unused_assignments)] // stylis starts them as the outer lists; every path reassigns before reading
    let mut props: SList = rules.clone();
    #[allow(unused_assignments)]
    let mut children: EList = rulesets.clone();
    let mut reference: Option<ElRef> = rule.cloned();
    let mut characters: S = vec![];
    let amp_f = u("&\u{c}");

    while scanning {
        previous = character;
        character = t.next();
        let c = character;
        // the case labels in stylis's order: ( " ' [ whitespace \ / {*variable }*variable ; \0 : default
        let ws = matches!(c, 9 | 10 | 13 | 32);
        enum B { Paren, Delim, Ws, Esc, Slash, Open, Close, Colon, Default }
        let b = if c == 40 { B::Paren } else if c == 34 || c == 39 || c == 91 { B::Delim } else if ws { B::Ws } else if c == 92 { B::Esc } else if c == 47 { B::Slash }
            else if c == 123 * variable { B::Open } else if c == 125 * variable || c == 59 || c == 0 { B::Close } else if c == 58 { B::Colon } else { B::Default };
        match b {
            B::Paren | B::Delim => {
                if matches!(b, B::Paren) && previous != 108 && at(&characters, length - 1) == 58 {
                    let d = t.delimit(c);
                    characters.extend(replace(&d, &u("&"), &amp_f, false));
                    if index_of(&characters, &amp_f) != -1 { ampersand = -1; }
                    continue;
                }
                let d = t.delimit(c);
                characters.extend(d);
            }
            B::Ws => { let w = t.whitespace(previous); characters.extend(w); }
            B::Esc => { let e = t.escaping(t.caret() - 1, 7); characters.extend(e); }
            B::Slash => {
                match t.peek() {
                    42 | 47 => {
                        let n = t.next();
                        let cm = t.commenter(n, t.caret());
                        let el = t.node(cm.clone(), root, parent, COMMENT, Props::Text(vec![t.character as u16]), Kids::Text(js_slice(&cm, 2, Some(-2))), 0);
                        declarations.borrow_mut().push(el);
                    }
                    _ => characters.extend(u("/")),
                }
            }
            B::Open | B::Close => {
                if matches!(b, B::Open) { set_point(points, index, characters.len() as i64 * ampersand); index += 1; }
                // the inner switch: \0 } (end), ;+offset (a declaration), ; (an at-rule statement), default (a rule)
                let ch = character;
                let decl = ch == 0 || ch == 125 || ch == 59 + offset;
                if ch == 0 || ch == 125 { scanning = false; }
                if decl {
                    if ampersand == -1 { characters = replace(&characters, &[12], &[], true); }
                    if property > 0 && (characters.len() as i64 - length) != 0 {
                        let el = if property > 32 {
                            declaration(t, cat(&characters, &u(";")), rule, parent, length - 1)
                        } else {
                            declaration(t, cat(&replace(&characters, &u(" "), &[], false), &u(";")), rule, parent, length - 2)
                        };
                        declarations.borrow_mut().push(el);
                    }
                } else {
                    if ch == 59 { characters.extend(u(";")); }
                    props = slist(vec![]);
                    children = elist();
                    let r = ruleset(t, &characters, root, parent, index, offset, &rules, points, &kind, props.clone(), Kids::List(children.clone()), length);
                    rulesets.borrow_mut().push(r.clone());
                    reference = Some(r.clone());
                    if ch == 123 {
                        if offset == 0 {
                            parse(t, &characters.clone(), root, Some(&r), Some(&r), props.clone(), rulesets.clone(), length, points, children.clone());
                        } else {
                            let which = if atrule == 99 && at(&characters, 3) == 110 { 100 } else { atrule };
                            match which {
                                100 | 108 | 109 | 115 => {
                                    let target = if let Some(_) = rule {
                                        props = slist(vec![]);
                                        let implicit_kids = elist();
                                        let imp = ruleset(t, value, Some(&r), Some(&r), 0, 0, &rules, points, &kind, rules.clone(), Kids::List(implicit_kids.clone()), length);
                                        children.borrow_mut().push(imp.clone());
                                        let _ = &props;
                                        (Some(imp), implicit_kids)
                                    } else { (None, children.clone()) };
                                    parse(t, value, Some(&r), Some(&r), target.0.as_ref(), rules.clone(), children.clone(), length, points, target.1);
                                }
                                _ => {
                                    parse(t, &characters.clone(), Some(&r), Some(&r), Some(&r), slist(vec![vec![]]), children.clone(), 0, points, children.clone());
                                }
                            }
                        }
                    }
                }
                index = 0; offset = 0; property = 0; variable = 1; ampersand = 1; kind = vec![]; characters = vec![]; length = pseudo;
            }
            B::Colon | B::Default => {
                if matches!(b, B::Colon) { length = 1 + characters.len() as i64; property = previous; }
                if variable < 1 {
                    if character == 123 { variable -= 1; }
                    else if character == 125 { let was = variable; variable += 1; if was == 0 && t.prev() == 125 { continue; } }
                }
                characters.push(character as u16);
                match character * variable {
                    38 => { if offset > 0 { ampersand = 1; } else { characters.push(12); ampersand = -1; } }
                    44 => { set_point(points, index, (characters.len() as i64 - 1) * ampersand); index += 1; ampersand = 1; }
                    64 => {
                        if t.peek() == 45 { let n = t.next(); let d = t.delimit(n); characters.extend(d); }
                        atrule = t.peek();
                        let id = t.identifier(t.caret());
                        characters.extend(id);
                        kind = characters.clone();
                        offset = kind.len() as i64; length = offset;
                        character += 1;
                    }
                    45 => { if previous == 45 && characters.len() == 2 { variable = 0; } }
                    _ => {}
                }
            }
        }
    }
    let _ = reference;
    rulesets
}

#[allow(clippy::too_many_arguments)]
fn ruleset(t: &Tok, value: &[u16], root: Option<&ElRef>, parent: Option<&ElRef>, index: usize, offset: i64, rules: &SList, points: &Rc<RefCell<Vec<i64>>>, kind: &[u16], props: SList, children: Kids, length: i64) -> ElRef {
    let mut post = offset - 1;
    let rule: Vec<S> = if offset == 0 { rules.borrow().clone() } else { vec![vec![]] };
    let size = rule.len();
    let mut k = 0usize;
    let amp_f = u("&\u{c}");
    let pts = points.borrow().clone();
    for i in 0..index {
        let j = *pts.get(i).unwrap_or(&0);
        let y = js_slice(value, post + 1, Some(j.abs()));
        post = j.abs();
        for x in rule.iter().take(size) {
            let z = trim(&if j > 0 { let mut a = x.clone(); a.push(32); a.extend(&y); a } else { replace(&y, &amp_f, x, true) });
            if !z.is_empty() { let mut p = props.borrow_mut(); if p.len() <= k { p.resize(k + 1, vec![]); } p[k] = z; k += 1; }
        }
    }
    let kind = if offset == 0 { RULESET.to_string() } else { st(kind) };
    t.node(value.to_vec(), root, parent, &kind, Props::List(props), children, length)
}

fn declaration(t: &Tok, value: S, root: Option<&ElRef>, parent: Option<&ElRef>, length: i64) -> ElRef {
    let props = js_slice(&value, 0, Some(length));
    let kids = js_slice(&value, length + 1, Some(-1));
    t.node(value, root, parent, DECLARATION, Props::Text(props), Kids::Text(kids), length)
}

// ---- serializing -------------------------------------------------------------------------------------------------------
pub type Visit<'a> = &'a dyn Fn(&ElRef, &EList, &dyn Fn(&EList) -> S) -> S;
/// stylis serialize(children, callback)
pub fn serialize(children: &EList, cb: Visit) -> S {
    let list = children.borrow().clone();
    let mut out = vec![];
    let ser = |kids: &EList| serialize(kids, cb);
    for el in &list { out.extend(cb(el, children, &ser)); }
    out
}
fn props_join(p: &Props) -> S { match p { Props::List(l) => { let l = l.borrow(); let mut o = vec![]; for (i, x) in l.iter().enumerate() { if i > 0 { o.push(44); } o.extend(x); } o } Props::Text(t) => t.clone() } }
/// stylis stringify
pub fn stringify(el: &ElRef, _children: &EList, ser: &dyn Fn(&EList) -> S) -> S {
    let kind = el.borrow().kind.clone();
    let leaf = |el: &ElRef| { let mut e = el.borrow_mut(); if e.ret.is_empty() { e.ret = e.value.clone(); } e.ret.clone() };
    match kind.as_str() {
        LAYER => { if let Kids::List(k) = &el.borrow().children.clone() { if k.borrow().is_empty() { return leaf(el); } } }
        IMPORT | DECLARATION => return leaf(el),
        COMMENT => return vec![],
        KEYFRAMES => {
            let kids = match &el.borrow().children { Kids::List(k) => k.clone(), Kids::Text(_) => elist() };
            let inner = ser(&kids);
            let mut e = el.borrow_mut(); let mut r = e.value.clone(); r.push(123); r.extend(inner); r.push(125); e.ret = r.clone(); return r;
        }
        RULESET => { let v = props_join(&el.borrow().props); el.borrow_mut().value = v; }
        _ => {}
    }
    let kids = match &el.borrow().children { Kids::List(k) => k.clone(), Kids::Text(_) => elist() };
    let inner = ser(&kids);
    if inner.is_empty() { return vec![]; }
    let mut e = el.borrow_mut(); let mut r = e.value.clone(); r.push(123); r.extend(inner); r.push(125); e.ret = r.clone(); r
}
/// serialize(compile(text), stringify)
pub fn compile_to_text(text: &str) -> String { st(&serialize(&compile(text), &stringify)) }

// ---- Emotion's cache: its compat and removeLabel plugins, stringify, and one rule per sheet insert -----------------------
fn ident_points(t: &mut Tok, begin: i64, points: &mut Vec<i64>, index: usize) -> S {
    let mut previous; let mut character = 0;
    loop {
        previous = character; character = t.peek();
        if previous == 38 && character == 12 { if points.len() <= index { points.resize(index + 1, 0); } points[index] = 1; }
        if token(character) != 0 { break; }
        t.next();
    }
    t.slice(begin, t.position)
}
fn to_rules(value: &[u16], points: &mut Vec<i64>) -> Vec<S> {
    let mut t = Tok::alloc(value);
    let mut parsed: Vec<S> = vec![];
    let mut index: i64 = -1;
    let mut character: i64 = 44;
    let setp = |points: &mut Vec<i64>, i: i64, v: i64| { let i = i.max(0) as usize; if points.len() <= i { points.resize(i + 1, 0); } points[i] = v; };
    loop {
        match token(character) {
            0 => {
                if character == 38 && t.peek() == 12 { setp(points, index, 1); }
                let pos = t.position - 1;
                let id = ident_points(&mut t, pos, points, index.max(0) as usize);
                parsed[index as usize].extend(id);
            }
            2 => { let d = t.delimit(character); parsed[index as usize].extend(d); }
            4 if character == 44 => {
                index += 1;
                let start = if t.peek() == 58 { u("&\u{c}") } else { vec![] };
                let len = start.len() as i64;
                if parsed.len() <= index as usize { parsed.resize(index as usize + 1, vec![]); }
                parsed[index as usize] = start;
                setp(points, index, len);
            }
            _ => { if index >= 0 { parsed[index as usize].push(character as u16); } }
        }
        character = t.next();
        if character == 0 { break; }
    }
    parsed
}
fn compat(el: &ElRef, fixed: &RefCell<HashSet<usize>>) {
    let (is_rule, parent, length) = { let e = el.borrow(); (e.kind == RULESET, e.parent.as_ref().and_then(|p| p.upgrade()), e.length) };
    let Some(mut parent) = parent else { return };
    if !is_rule || length < 1 { return; }
    let (value, line, column, nprops) = { let e = el.borrow(); (e.value.clone(), e.line, e.column, match &e.props { Props::List(l) => l.borrow().len(), _ => 0 }) };
    let implicit = { let p = parent.borrow(); column == p.column && line == p.line };
    loop {
        if parent.borrow().kind == RULESET { break; }
        let up = parent.borrow().parent.as_ref().and_then(|p| p.upgrade());
        match up { Some(p) => parent = p, None => return }
    }
    let key = |r: &ElRef| Rc::as_ptr(r) as usize;
    if nprops == 1 && at(&value, 0) != 58 && !fixed.borrow().contains(&key(&parent)) { return; }
    if implicit { return; }
    fixed.borrow_mut().insert(key(el));
    let mut points = vec![];
    let rules = to_rules(&value, &mut points);
    let parent_rules: Vec<S> = match &parent.borrow().props { Props::List(l) => l.borrow().clone(), _ => vec![] };
    let props = match &el.borrow().props { Props::List(l) => l.clone(), _ => return };
    let mut k = 0;
    let amp_f = u("&\u{c}");
    for (i, r) in rules.iter().enumerate() {
        for pr in &parent_rules {
            let v = if points.get(i).copied().unwrap_or(0) != 0 { replace(r, &amp_f, pr, true) } else { let mut a = pr.clone(); a.push(32); a.extend(r); a };
            let mut p = props.borrow_mut(); if p.len() <= k { p.resize(k + 1, vec![]); } p[k] = v; k += 1;
        }
    }
}
fn remove_label(el: &ElRef) {
    let mut e = el.borrow_mut();
    if e.kind == DECLARATION && at(&e.value, 0) == 108 && at(&e.value, 2) == 98 { e.ret = vec![]; e.value = vec![]; }
}
/// The rules Emotion's cache inserts for `selector{styles}` (or bare styles), one per sheet insert, without the vendor
/// prefixer (stylisPlugins: []): prefixes mean nothing outside a browser.
pub fn insert_rules(selector: &str, styles: &str) -> Vec<String> {
    let text = if selector.is_empty() { styles.to_string() } else { format!("{}{{{}}}", selector, styles) };
    let tree = compile(&text);
    let fixed = RefCell::new(HashSet::new());
    let sheet: RefCell<Vec<String>> = RefCell::new(vec![]);
    fn visit(el: &ElRef, kids: &EList, ser: &dyn Fn(&EList) -> S, fixed: &RefCell<HashSet<usize>>, sheet: &RefCell<Vec<String>>) -> S {
        compat(el, fixed);
        remove_label(el);
        let out = stringify(el, kids, ser);
        // rulesheet: a top-level element's text goes to the sheet
        let (top, ret) = { let e = el.borrow(); (e.root.is_none(), e.ret.clone()) };
        if top && !ret.is_empty() { sheet.borrow_mut().push(st(&ret)); }
        out
    }
    let cb = |el: &ElRef, kids: &EList, ser: &dyn Fn(&EList) -> S| visit(el, kids, ser, &fixed, &sheet);
    serialize(&tree, &cb);
    sheet.into_inner()
}

// ---- @emotion/hash, @emotion/unitless, @emotion/serialize ---------------------------------------------------------------
/// murmurhash2 over UTF-16 code units (low byte of each), in base 36
pub fn hash(t: &str) -> String {
    let s = u(t);
    let m: u32 = 0x5bd1e995;
    let mut h: u32 = 0;
    let mut i = 0;
    let mut len = s.len();
    while len >= 4 {
        let mut k = (s[i] as u32 & 0xff) | (s[i + 1] as u32 & 0xff) << 8 | (s[i + 2] as u32 & 0xff) << 16 | (s[i + 3] as u32 & 0xff) << 24;
        k = k.wrapping_mul(m); k ^= k >> 24;
        h = k.wrapping_mul(m) ^ h.wrapping_mul(m);
        i += 4; len -= 4;
    }
    if len >= 3 { h ^= (s[i + 2] as u32 & 0xff) << 16; }
    if len >= 2 { h ^= (s[i + 1] as u32 & 0xff) << 8; }
    if len >= 1 { h ^= s[i] as u32 & 0xff; h = h.wrapping_mul(m); }
    h ^= h >> 13; h = h.wrapping_mul(m);
    radix36(h ^ (h >> 15))
}
fn radix36(mut n: u32) -> String {
    if n == 0 { return "0".into(); }
    let d = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut out = vec![];
    while n > 0 { out.push(d[(n % 36) as usize]); n /= 36; }
    out.reverse();
    String::from_utf8(out).unwrap()
}

/// @emotion/unitless 0.10: numeric properties written without px
pub const UNITLESS: &[&str] = &["animationIterationCount", "aspectRatio", "borderImageOutset", "borderImageSlice", "borderImageWidth", "boxFlex", "boxFlexGroup", "boxOrdinalGroup", "columnCount", "columns", "flex", "flexGrow", "flexPositive", "flexShrink", "flexNegative", "flexOrder", "gridRow", "gridRowEnd", "gridRowSpan", "gridRowStart", "gridColumn", "gridColumnEnd", "gridColumnSpan", "gridColumnStart", "msGridRow", "msGridRowSpan", "msGridColumn", "msGridColumnSpan", "fontWeight", "lineHeight", "opacity", "order", "orphans", "scale", "tabSize", "widows", "zIndex", "zoom", "WebkitLineClamp", "fillOpacity", "floodOpacity", "stopOpacity", "strokeDasharray", "strokeDashoffset", "strokeMiterlimit", "strokeOpacity", "strokeWidth"];
pub fn unitless(key: &str) -> bool { UNITLESS.contains(&key) }

/// A style value as a CSS-in-JS caller hands it over (JavaScript's values, keys in JavaScript's order)
#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    Undef,
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Val>),
    Obj(Vec<(String, Val)>),
    /// an already serialized style ({name, styles, next}); keyframes carry anim
    Styles { name: String, styles: String, next: Vec<(String, String)>, anim: bool },
}
pub fn js_num(x: f64) -> String {
    if x.is_nan() { return "NaN".into(); }
    if x.is_infinite() { return if x > 0.0 { "Infinity".into() } else { "-Infinity".into() }; }
    if x == 0.0 { return "0".into(); }
    let a = x.abs();
    if a >= 1e21 || a < 1e-6 {
        let t = format!("{:e}", x);
        let (m, e) = t.split_once('e').unwrap();
        return if e.starts_with('-') { format!("{}e{}", m, e) } else { format!("{}e+{}", m, e) };
    }
    format!("{}", x)
}
fn is_custom(p: &str) -> bool { p.as_bytes().get(1) == Some(&b'-') }
fn processable(v: &Val) -> bool { !matches!(v, Val::Undef | Val::Null | Val::Bool(_)) }
/// camelCase -> kebab-case as Emotion writes property names (/[A-Z]|^ms/g -> -$&, lower case); custom properties kept
pub fn style_name(k: &str) -> String {
    if is_custom(k) { return k.to_string(); }
    let mut out = String::new();
    if k.starts_with("ms") { out.push('-'); }
    for c in k.chars() { if c.is_ascii_uppercase() { out.push('-'); } out.push(c); }
    out.to_lowercase()
}
fn text_of(v: &Val) -> String {
    match v { Val::Str(t) => t.clone(), Val::Num(x) => js_num(*x), Val::Bool(b) => b.to_string(), Val::Null => "null".into(), Val::Undef => "undefined".into(), Val::Arr(a) => a.iter().map(|x| match x { Val::Undef | Val::Null => String::new(), _ => text_of(x) }).collect::<Vec<_>>().join(","), Val::Obj(_) => "[object Object]".into(), Val::Styles { name, styles, .. } => format!("{}{{{}}}", name, styles) }
}
struct Ser<'a> { registered: &'a [(String, String)], cursor: Vec<(String, String)> }
impl<'a> Ser<'a> {
    fn reg(&self, k: &str) -> Option<&str> { self.registered.iter().find(|(a, _)| a == k).map(|(_, b)| b.as_str()) }
    fn value(&mut self, key: &str, v: &Val) -> String {
        if key == "animation" || key == "animationName" { if let Val::Str(t) = v { return self.animations(t); } }
        if let Val::Num(x) = v { if !unitless(key) && !is_custom(key) && *x != 0.0 { return format!("{}px", js_num(*x)); } }
        text_of(v)
    }
    /// /_EMO_([^_]+?)_([^]*?)_EMO_/g: a keyframes value written into a string keeps its rules on the cursor
    fn animations(&mut self, t: &str) -> String {
        let mut out = String::new();
        let mut rest = t;
        while let Some(p) = rest.find("_EMO_") {
            let after = &rest[p + 5..];
            let name_end = after.find('_').filter(|e| *e > 0);
            let Some(ne) = name_end else { out.push_str(&rest[..p + 5]); rest = after; continue };
            let body = &after[ne + 1..];
            let Some(be) = body.find("_EMO_") else { out.push_str(&rest[..p + 5]); rest = after; continue };
            out.push_str(&rest[..p]);
            let name = &after[..ne];
            self.cursor.push((name.to_string(), body[..be].to_string()));
            out.push_str(name);
            rest = &body[be + 5..];
        }
        out.push_str(rest);
        out
    }
    fn interpolation(&mut self, v: &Val) -> String {
        match v {
            Val::Undef | Val::Null | Val::Bool(_) => String::new(),
            Val::Styles { name, styles, next, anim } => {
                if *anim { self.cursor.push((name.clone(), styles.clone())); return name.clone(); }
                for n in next { self.cursor.push(n.clone()); }
                format!("{};", styles)
            }
            Val::Obj(_) | Val::Arr(_) => self.object(v),
            _ => { let t = text_of(v); self.reg(&t).map(|r| r.to_string()).unwrap_or(t) }
        }
    }
    fn object(&mut self, v: &Val) -> String {
        let mut out = String::new();
        match v {
            Val::Arr(xs) => for x in xs { out.push_str(&self.interpolation(x)); out.push(';'); },
            Val::Obj(kv) => for (k, x) in kv {
                if !matches!(x, Val::Obj(_) | Val::Arr(_) | Val::Null | Val::Styles { .. }) {
                    let t = text_of(x);
                    if let (true, Some(r)) = (processable(x), self.reg(&t).map(|r| r.to_string())) { out.push_str(&format!("{}{{{}}}", k, r)); }
                    else if processable(x) { let val = self.value(k, x); out.push_str(&format!("{}:{};", style_name(k), val)); }
                } else if let Val::Arr(items) = x {
                    if matches!(items.first(), Some(Val::Str(f)) if self.reg(f).is_none()) {
                        for it in items { if processable(it) { let val = self.value(k, it); out.push_str(&format!("{}:{};", style_name(k), val)); } }
                    } else {
                        let inner = self.interpolation(x);
                        if k == "animation" || k == "animationName" { out.push_str(&format!("{}:{};", style_name(k), inner)); } else { out.push_str(&format!("{}{{{}}}", k, inner)); }
                    }
                } else {
                    let inner = self.interpolation(x);
                    if k == "animation" || k == "animationName" { out.push_str(&format!("{}:{};", style_name(k), inner)); } else { out.push_str(&format!("{}{{{}}}", k, inner)); }
                }
            },
            _ => {}
        }
        out
    }
}
/// The labels in written styles: /label:\s*([^\s;{]+)\s*(;|$)/g, each as "-<label>"
fn labels(styles: &str) -> String {
    let c: Vec<char> = styles.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let pat: Vec<char> = "label:".chars().collect();
    while i + pat.len() <= c.len() {
        if c[i..i + pat.len()] != pat[..] { i += 1; continue; }
        let mut j = i + pat.len();
        while j < c.len() && c[j].is_whitespace() { j += 1; }
        let b = j;
        while j < c.len() && !c[j].is_whitespace() && c[j] != ';' && c[j] != '{' { j += 1; }
        let e = j;
        while j < c.len() && c[j].is_whitespace() { j += 1; }
        if e > b && (j == c.len() || c[j] == ';') { out.push('-'); out.extend(&c[b..e]); i = if j < c.len() { j + 1 } else { j }; } else { i += 1; }
    }
    out
}
/// @emotion/serialize serializeStyles(args, registered): {name, styles, next}; template strings are the caller's (a
/// translated tagged template hands its strings joined). Function interpolations are called by the port wrapper first.
pub fn serialize_styles(args: &[Val], registered: &[(String, String)]) -> Val {
    if args.len() == 1 { if let Val::Styles { .. } = &args[0] { return args[0].clone(); } }
    let mut s = Ser { registered, cursor: vec![] };
    let mut styles = String::new();
    for a in args { styles.push_str(&s.interpolation(a)); }
    let name = format!("{}{}", hash(&styles), labels(&styles));
    Val::Styles { name, styles, next: s.cursor, anim: false }
}
/// @emotion/react keyframes(...): {name: "animation-<hash>", styles: "@keyframes <name>{...}", anim}
pub fn keyframes(args: &[Val]) -> Val {
    match serialize_styles(args, &[]) {
        Val::Styles { name, styles, .. } => { let n = format!("animation-{}", name); Val::Styles { styles: format!("@keyframes {}{{{}}}", n, styles), name: n, next: vec![], anim: true } }
        v => v,
    }
}

// ---- dom-helpers' class helpers, over a class attribute's text ----------------------------------------------------------
pub fn has_class(have: &str, c: &str) -> bool { format!(" {} ", have).contains(&format!(" {} ", c)) }
pub fn add_class(have: &str, c: &str) -> String { if has_class(have, c) { have.to_string() } else { format!("{} {}", have, c) } }
/// dom-helpers removeClass: /(^|\s)<class>(?:\s|$)/g -> $1, then runs of whitespace made one space, ends trimmed
pub fn remove_class(have: &str, c: &str) -> String {
    let h: Vec<char> = have.chars().collect();
    let k: Vec<char> = c.chars().collect();
    let class_at = |q: usize| -> Option<usize> {
        if q + k.len() > h.len() || h[q..q + k.len()] != k[..] { return None; }
        let e = q + k.len();
        if e == h.len() { Some(e) } else if h[e].is_whitespace() { Some(e + 1) } else { None }
    };
    let mut out = String::new();
    let mut p = 0;
    while p < h.len() {
        // (^|\s): the start (nothing kept), else one whitespace (kept as $1)
        if p == 0 { if let Some(e) = class_at(0) { p = e; continue; } }
        if h[p].is_whitespace() { if let Some(e) = class_at(p + 1) { out.push(h[p]); p = e; continue; } }
        out.push(h[p]);
        p += 1;
    }
    let mut squeezed = String::new();
    let mut sp = false;
    for ch in out.chars() { if ch.is_whitespace() { if !sp { squeezed.push(' '); } sp = true; } else { squeezed.push(ch); sp = false; } }
    squeezed.trim().to_string()
}
