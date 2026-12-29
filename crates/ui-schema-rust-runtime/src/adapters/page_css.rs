// A page's style sheets as a browser reads them, for any element tree: selectors (Selectors Level 4: type, class, id,
// attribute operators, the tree pseudo-classes, the state ones a shell reports, :not/:is/:where/:has, all four
// combinators, ::before/::after), the at-rules that decide whether rules apply (@media by width, colour scheme, motion
// and forced colours; @supports; @layer read in order) and the cascade (origin by !important, specificity, then order;
// inline style last). No runtime values and no egui: page.rs keeps the tree and hands it here through `Tree`, and
// style.rs turns the winning declarations into computed values.
// Selectors a shell can't hold (an unknown pseudo-class) never match, and are counted so a screen shows what it left out.

/// how page_css reads an element tree (page.rs answers it over its own nodes)
pub trait Tree {
    /// the parent element (None at the root element)
    fn parent(&self, n: usize) -> Option<usize>;
    /// the element children, in order
    fn element_children(&self, n: usize) -> Vec<usize>;
    /// the lower-case tag name (an HTML element's) or the local name as written (SVG)
    fn tag(&self, n: usize) -> &str;
    fn attr(&self, n: usize, name: &str) -> Option<&str>;
    /// a state the shell holds for the element: hover, active, focus, focus-visible, focus-within, disabled, checked
    fn state(&self, n: usize, state: &str) -> bool;
    /// :scope: the element a query was asked on (querySelector, matches, closest), else the root element as in a sheet
    fn is_scope(&self, n: usize) -> bool { self.parent(n).is_none() }
}

/// how the screen is, for @media
#[derive(Clone, Debug)]
/// `coarse`: the primary pointer is a finger (pointer: coarse, hover: none), as when the shell sees touch input
pub struct Media { pub width: f64, pub height: f64, pub dark: bool, pub reduced_motion: bool, pub forced_colors: bool, pub coarse: bool }
impl Default for Media { fn default() -> Self { Media { width: 1024.0, height: 768.0, dark: false, reduced_motion: false, forced_colors: false, coarse: false } } }

#[derive(Clone, Debug, PartialEq)]
pub enum Comb { Descendant, Child, Next, Subsequent }

#[derive(Clone, Debug, PartialEq)]
pub enum Simple {
    Universal,
    Tag(String),
    Id(String),
    Class(String),
    /// name, operator ("" = present, "=", "~=", "|=", "^=", "$=", "*="), value, case-insensitive
    Attr(String, String, String, bool),
    /// a state or a tree pseudo-class with no argument (hover, first-child, root, empty ...)
    Pseudo(String),
    /// :nth-child(an+b) / :nth-last-child / :nth-of-type / :nth-last-of-type: (kind, a, b)
    Nth(String, i64, i64),
    Not(Vec<Complex>),
    Is(Vec<Complex>),
    Where(Vec<Complex>),
    /// :has(): each relative selector with its leading combinator
    Has(Vec<(Comb, Complex)>),
    /// a pseudo-class or form this reader can't hold: never matches
    Unknown(String),
}

/// a complex selector: compounds joined by combinators, the subject last; `element` is a trailing ::before/::after
#[derive(Clone, Debug, PartialEq)]
pub struct Complex { pub parts: Vec<(Comb, Vec<Simple>)>, pub element: Option<String> }

pub fn specificity(c: &Complex) -> (u32, u32, u32) {
    let mut s = (0, 0, 0);
    for (_, comp) in &c.parts { for x in comp { let t = simple_spec(x); s = (s.0 + t.0, s.1 + t.1, s.2 + t.2); } }
    if c.element.is_some() { s.2 += 1; }
    s
}
fn max_spec(list: &[Complex]) -> (u32, u32, u32) { list.iter().map(specificity).max().unwrap_or((0, 0, 0)) }
fn simple_spec(x: &Simple) -> (u32, u32, u32) {
    match x {
        Simple::Universal => (0, 0, 0),
        Simple::Tag(_) => (0, 0, 1),
        Simple::Id(_) => (1, 0, 0),
        Simple::Class(_) | Simple::Attr(..) | Simple::Pseudo(_) | Simple::Nth(..) | Simple::Unknown(_) => (0, 1, 0),
        Simple::Not(l) | Simple::Is(l) => max_spec(l),
        Simple::Has(l) => l.iter().map(|(_, c)| specificity(c)).max().unwrap_or((0, 0, 0)),
        Simple::Where(_) => (0, 0, 0),
    }
}

// ---- reading selectors --------------------------------------------------------------------------------------------
/// split at top-level commas (brackets, parentheses and quotes kept whole)
pub fn split_top(t: &str, sep: char) -> Vec<String> {
    let (mut out, mut cur, mut depth, mut quote) = (vec![], String::new(), 0i32, None::<char>);
    for c in t.chars() {
        match (quote, c) {
            (Some(q), _) if c == q => { quote = None; cur.push(c); }
            (Some(_), _) => cur.push(c),
            (None, '"' | '\'') => { quote = Some(c); cur.push(c); }
            (None, '(' | '[') => { depth += 1; cur.push(c); }
            (None, ')' | ']') => { depth -= 1; cur.push(c); }
            (None, _) if c == sep && depth == 0 => { out.push(cur.trim().to_string()); cur.clear(); }
            _ => cur.push(c),
        }
    }
    if !cur.trim().is_empty() { out.push(cur.trim().to_string()); }
    out
}

/// a selector list (`a, b > c`); a list with a selector this reader can't parse reads as None, as a browser drops
/// the whole rule
pub fn selector_list(t: &str) -> Option<Vec<Complex>> { split_top(t, ',').iter().map(|s| complex(s)).collect() }

fn ident_char(c: char) -> bool { c.is_alphanumeric() || c == '-' || c == '_' || c as u32 > 0x7f }

/// one complex selector; a leading combinator (in :has) is read by `relative`
pub fn complex(t: &str) -> Option<Complex> {
    let chars: Vec<char> = t.trim().chars().collect();
    let mut i = 0;
    let mut parts: Vec<(Comb, Vec<Simple>)> = vec![];
    let mut comb = Comb::Descendant;
    let mut element = None;
    while i < chars.len() {
        // combinator
        let mut saw_space = false;
        while i < chars.len() && chars[i].is_whitespace() { i += 1; saw_space = true; }
        if i >= chars.len() { break; }
        if matches!(chars[i], '>' | '+' | '~') {
            comb = match chars[i] { '>' => Comb::Child, '+' => Comb::Next, _ => Comb::Subsequent };
            i += 1;
            while i < chars.len() && chars[i].is_whitespace() { i += 1; }
        } else if saw_space && !parts.is_empty() { comb = Comb::Descendant; }
        if element.is_some() { return None; } // nothing may follow a pseudo-element
        let (compound, el, next) = compound(&chars, i)?;
        if compound.is_empty() && el.is_none() { return None; }
        element = el;
        parts.push((comb.clone(), if compound.is_empty() { vec![Simple::Universal] } else { compound }));
        comb = Comb::Descendant;
        i = next;
    }
    if parts.is_empty() { return None; }
    Some(Complex { parts, element })
}

fn read_ident(chars: &[char], mut i: usize) -> (String, usize) {
    let mut s = String::new();
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() { s.push(chars[i + 1]); i += 2; continue; }
        if !ident_char(chars[i]) { break; }
        s.push(chars[i]); i += 1;
    }
    (s, i)
}
fn read_group(chars: &[char], i: usize, open: char, close: char) -> Option<(String, usize)> {
    // chars[i] == open
    let (mut depth, mut j, mut quote) = (0i32, i, None::<char>);
    while j < chars.len() {
        let c = chars[j];
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, _) if c == open => depth += 1,
            (None, _) if c == close => { depth -= 1; if depth == 0 { return Some((chars[i + 1..j].iter().collect(), j + 1)); } }
            _ => {}
        }
        j += 1;
    }
    None
}

/// one compound (`div.a#b[x]:hover`) from chars[i..]: its simples, a pseudo-element, and where it ends
fn compound(chars: &[char], mut i: usize) -> Option<(Vec<Simple>, Option<String>, usize)> {
    let mut out = vec![];
    let mut element = None;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() || matches!(c, '>' | '+' | '~' | ',') { break; }
        match c {
            '*' => { out.push(Simple::Universal); i += 1; }
            '.' => { let (n, j) = read_ident(chars, i + 1); if n.is_empty() { return None; } out.push(Simple::Class(n)); i = j; }
            '#' => { let (n, j) = read_ident(chars, i + 1); if n.is_empty() { return None; } out.push(Simple::Id(n)); i = j; }
            '[' => { let (body, j) = read_group(chars, i, '[', ']')?; out.push(attribute(&body)?); i = j; }
            ':' if i + 1 < chars.len() && chars[i + 1] == ':' => {
                let (n, j) = read_ident(chars, i + 2);
                let n = n.to_ascii_lowercase();
                // every pseudo-element weighs as a type (Selectors 4); one the shell doesn't draw (::placeholder,
                // ::-webkit-*, ::part()) is still the subject's pseudo-element, so it never matches the element itself
                if j < chars.len() && chars[j] == '(' { let (_, k) = read_group(chars, j, '(', ')')?; element = Some(format!("{n}()")); i = k; continue; }
                element = Some(n);
                i = j;
            }
            ':' => {
                let (n, j) = read_ident(chars, i + 1);
                let n = n.to_ascii_lowercase();
                if j < chars.len() && chars[j] == '(' {
                    let (arg, k) = read_group(chars, j, '(', ')')?;
                    out.push(functional(&n, &arg));
                    i = k;
                } else {
                    // the CSS2 pseudo-elements may be written with one colon
                    if matches!(n.as_str(), "before" | "after" | "first-line" | "first-letter") { element = Some(n); } else { out.push(Simple::Pseudo(n)); }
                    i = j;
                }
            }
            _ if ident_char(c) => { let (n, j) = read_ident(chars, i); out.push(Simple::Tag(n)); i = j; }
            _ => return None,
        }
    }
    Some((out, element, i))
}

fn attribute(body: &str) -> Option<Simple> {
    let b = body.trim();
    let ops = ["~=", "|=", "^=", "$=", "*=", "="];
    for op in ops {
        if let Some(at) = b.find(op) {
            let name = b[..at].trim().to_ascii_lowercase();
            let mut v = b[at + op.len()..].trim().to_string();
            let mut ci = false;
            if v.ends_with(" i") || v.ends_with(" I") { ci = true; v = v[..v.len() - 2].trim().to_string(); }
            else if v.ends_with(" s") || v.ends_with(" S") { v = v[..v.len() - 2].trim().to_string(); }
            let v = v.trim_matches(|c| c == '"' || c == '\'').to_string();
            return Some(Simple::Attr(name, op.to_string(), v, ci));
        }
    }
    Some(Simple::Attr(b.to_ascii_lowercase(), String::new(), String::new(), false))
}

/// an+b (odd, even, 3, 2n+1, -n+3)
fn nth(arg: &str) -> Option<(i64, i64)> {
    let a = arg.trim().to_ascii_lowercase().replace(' ', "");
    if a == "odd" { return Some((2, 1)); }
    if a == "even" { return Some((2, 0)); }
    if let Some(at) = a.find('n') {
        let coef = &a[..at];
        let k = match coef { "" | "+" => 1, "-" => -1, x => x.parse().ok()? };
        let rest = &a[at + 1..];
        let b = if rest.is_empty() { 0 } else { rest.parse().ok()? };
        return Some((k, b));
    }
    a.parse().ok().map(|b| (0, b))
}

fn functional(name: &str, arg: &str) -> Simple {
    match name {
        "not" | "is" | "matches" | "where" | "-webkit-any" => {
            // :is/:where take a forgiving list: selectors that don't parse are dropped
            let list: Vec<Complex> = split_top(arg, ',').iter().filter_map(|s| complex(s)).collect();
            match name { "not" => if list.is_empty() { Simple::Unknown(":not()".into()) } else { Simple::Not(list) }, "where" => Simple::Where(list), _ => Simple::Is(list) }
        }
        "has" => {
            let list: Vec<(Comb, Complex)> = split_top(arg, ',').iter().filter_map(|s| relative(s)).collect();
            if list.is_empty() { Simple::Unknown(":has()".into()) } else { Simple::Has(list) }
        }
        "nth-child" | "nth-last-child" | "nth-of-type" | "nth-last-of-type" => match nth(arg) { Some((a, b)) => Simple::Nth(name.to_string(), a, b), None => Simple::Unknown(format!(":{name}()")) },
        _ => Simple::Unknown(format!(":{name}()")),
    }
}

/// a relative selector (in :has): a leading combinator, descendant when none
fn relative(t: &str) -> Option<(Comb, Complex)> {
    let t = t.trim();
    let (comb, rest) = match t.chars().next()? { '>' => (Comb::Child, &t[1..]), '+' => (Comb::Next, &t[1..]), '~' => (Comb::Subsequent, &t[1..]), _ => (Comb::Descendant, t) };
    Some((comb, complex(rest)?))
}

// ---- matching -----------------------------------------------------------------------------------------------------
fn siblings<T: Tree + ?Sized>(t: &T, n: usize) -> Vec<usize> {
    match t.parent(n) { Some(p) => t.element_children(p), None => vec![n] }
}
fn prev_sibling<T: Tree + ?Sized>(t: &T, n: usize) -> Option<usize> {
    let s = siblings(t, n); let at = s.iter().position(|x| *x == n)?; if at == 0 { None } else { Some(s[at - 1]) }
}

fn nth_matches(a: i64, b: i64, pos: i64) -> bool {
    // pos is 1-based; is there n >= 0 with a*n + b == pos
    if a == 0 { return pos == b; }
    let d = pos - b;
    d % a == 0 && d / a >= 0
}

fn simple_matches<T: Tree + ?Sized>(t: &T, n: usize, x: &Simple) -> bool {
    match x {
        Simple::Universal => true,
        Simple::Tag(name) => t.tag(n).eq_ignore_ascii_case(name),
        Simple::Id(id) => t.attr(n, "id") == Some(id.as_str()),
        Simple::Class(c) => t.attr(n, "class").map_or(false, |v| v.split_ascii_whitespace().any(|w| w == c)),
        Simple::Attr(name, op, val, ci) => {
            let Some(v) = t.attr(n, name) else { return false };
            let (v, val) = if *ci { (v.to_ascii_lowercase(), val.to_ascii_lowercase()) } else { (v.to_string(), val.clone()) };
            match op.as_str() {
                "" => true,
                "=" => v == val,
                "~=" => !val.is_empty() && v.split_ascii_whitespace().any(|w| w == val),
                "|=" => v == val || v.starts_with(&format!("{val}-")),
                "^=" => !val.is_empty() && v.starts_with(&val),
                "$=" => !val.is_empty() && v.ends_with(&val),
                "*=" => !val.is_empty() && v.contains(&val),
                _ => false,
            }
        }
        Simple::Pseudo(p) => match p.as_str() {
            "root" => t.parent(n).is_none(),
            "first-child" => prev_sibling(t, n).is_none(),
            "last-child" => siblings(t, n).last() == Some(&n),
            "only-child" => siblings(t, n).len() == 1,
            "first-of-type" | "last-of-type" | "only-of-type" => {
                let same: Vec<usize> = siblings(t, n).into_iter().filter(|s| t.tag(*s) == t.tag(n)).collect();
                match p.as_str() { "first-of-type" => same.first() == Some(&n), "last-of-type" => same.last() == Some(&n), _ => same.len() == 1 }
            }
            "empty" => t.element_children(n).is_empty() && t.state(n, "empty"),
            "enabled" => !t.state(n, "disabled"),
            "scope" => t.is_scope(n),
            "link" | "any-link" => t.tag(n) == "a" && t.attr(n, "href").is_some(),
            "focus-within" => t.state(n, "focus-within"),
            s => t.state(n, s),
        },
        Simple::Nth(kind, a, b) => {
            let mut s = siblings(t, n);
            if kind.ends_with("of-type") { let tag = t.tag(n).to_string(); s.retain(|x| t.tag(*x) == tag); }
            if kind.contains("last") { s.reverse(); }
            let pos = s.iter().position(|x| *x == n).map(|p| p as i64 + 1).unwrap_or(0);
            nth_matches(*a, *b, pos)
        }
        Simple::Not(list) => !list.iter().any(|c| matches(t, c, n)),
        Simple::Is(list) | Simple::Where(list) => list.iter().any(|c| matches(t, c, n)),
        Simple::Has(list) => list.iter().any(|(comb, c)| has(t, n, comb, c)),
        Simple::Unknown(_) => false,
    }
}

fn compound_matches<T: Tree + ?Sized>(t: &T, n: usize, comp: &[Simple]) -> bool { comp.iter().all(|x| simple_matches(t, n, x)) }

/// does the element match the complex selector as its subject (a pseudo-element selector matches its originating
/// element here; the caller decides which box gets the declarations)
pub fn matches<T: Tree + ?Sized>(t: &T, c: &Complex, n: usize) -> bool { match_from(t, &c.parts, c.parts.len() - 1, n) }

fn match_from<T: Tree + ?Sized>(t: &T, parts: &[(Comb, Vec<Simple>)], k: usize, n: usize) -> bool {
    if !compound_matches(t, n, &parts[k].1) { return false; }
    if k == 0 { return true; }
    match parts[k].0 {
        Comb::Child => t.parent(n).map_or(false, |p| match_from(t, parts, k - 1, p)),
        Comb::Descendant => { let mut p = t.parent(n); while let Some(x) = p { if match_from(t, parts, k - 1, x) { return true; } p = t.parent(x); } false }
        Comb::Next => prev_sibling(t, n).map_or(false, |p| match_from(t, parts, k - 1, p)),
        Comb::Subsequent => { let s = siblings(t, n); let at = s.iter().position(|x| *x == n).unwrap_or(0); s[..at].iter().any(|p| match_from(t, parts, k - 1, *p)) }
    }
}

/// :has(<comb> c) anchored at n
fn has<T: Tree + ?Sized>(t: &T, n: usize, comb: &Comb, c: &Complex) -> bool {
    let candidates: Vec<usize> = match comb {
        Comb::Child => t.element_children(n),
        Comb::Descendant => { let mut out = vec![]; let mut stack = t.element_children(n); while let Some(x) = stack.pop() { out.push(x); stack.extend(t.element_children(x)); } out }
        Comb::Next => { let s = siblings(t, n); let at = s.iter().position(|x| *x == n).unwrap_or(0); s.get(at + 1).copied().into_iter().collect() }
        Comb::Subsequent => { let s = siblings(t, n); let at = s.iter().position(|x| *x == n).unwrap_or(0); s[at + 1..].to_vec() }
    };
    // the relative selector's first compound is related to n by `comb`; the rest chains from there
    candidates.into_iter().any(|x| {
        if !matches(t, c, x) { return false; }
        // the chain's leftmost compound must itself stand in `comb` to n
        let first = &c.parts[0].1;
        let mut found = false;
        let mut stack = vec![x];
        let mut seen = std::collections::HashSet::new();
        while let Some(y) = stack.pop() {
            if !seen.insert(y) { continue; }
            if compound_matches(t, y, first) && related(t, n, y, comb) { found = true; break; }
            if let Some(p) = t.parent(y) { stack.push(p); }
            if let Some(p) = prev_sibling(t, y) { stack.push(p); }
        }
        found
    })
}
fn related<T: Tree + ?Sized>(t: &T, anchor: usize, y: usize, comb: &Comb) -> bool {
    match comb {
        Comb::Child => t.parent(y) == Some(anchor),
        Comb::Descendant => { let mut p = t.parent(y); while let Some(x) = p { if x == anchor { return true; } p = t.parent(x); } false }
        Comb::Next => prev_sibling(t, y) == Some(anchor),
        Comb::Subsequent => { let s = siblings(t, y); let a = s.iter().position(|x| *x == anchor); let b = s.iter().position(|x| *x == y); matches!((a, b), (Some(a), Some(b)) if a < b) }
    }
}

// ---- style sheets -------------------------------------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct Rule { pub selectors: Vec<Complex>, pub decls: Vec<(String, String, bool)>, pub media: Vec<String>, pub order: usize }

#[derive(Clone, Debug, Default)]
/// (rules and their index are shared: a sheet read once is handed to every page that holds its text, page_sheets.rs)
pub struct Sheet { pub rules: std::rc::Rc<Vec<Rule>>, pub dropped: usize, pub at_rules: Vec<String>, pub font_faces: Vec<FontFace>, pub index: std::rc::Rc<std::cell::RefCell<Option<RuleIndex>>> }

/// rules by the key of each selector's subject compound (an id, else a class, else a tag, else none), as a browser's
/// rule hash: an element is tested only against the rules that could reach it
#[derive(Clone, Debug, Default)]
pub struct RuleIndex { pub built_for: usize, pub by_key: std::collections::HashMap<String, Vec<usize>>, pub any: Vec<usize>,
    /// per rule, per selector: the hashed keys its ancestor compounds need (see ancestor_keys)
    pub anc: Vec<Vec<Vec<u64>>> }
/// a short hash of a compound key ("#id", ".class", "<tag")
fn key_hash(kind: u8, t: &str) -> u64 { let mut h: u64 = 0xcbf29ce484222325 ^ kind as u64; for b in t.bytes() { h = (h ^ b as u64).wrapping_mul(0x100000001b3); } h }
/// the keys a selector's ancestor compounds must find among the element's ancestors (as Blink's ancestor filter): the
/// compounds reached from the subject through child and descendant combinators only, each by its most selective key
fn ancestor_keys(c: &Complex) -> Vec<u64> {
    let mut out = vec![];
    let mut k = c.parts.len();
    while k > 1 {
        if !matches!(c.parts[k - 1].0, Comb::Child | Comb::Descendant) { break; }
        k -= 1;
        if let Some(key) = compound_key(&c.parts[k - 1].1) { out.push(key_hash(key.as_bytes()[0], &key[1..])); }
    }
    out
}
thread_local! {
    /// (pass, element, its ancestor set): one element's rule matching runs once per sheet and per pseudo-element
    static ANC_CACHE: std::cell::RefCell<(u64, usize, std::rc::Rc<Vec<u64>>)> = std::cell::RefCell::new((0, usize::MAX, Default::default()));
    static PASS: std::cell::Cell<u64> = const { std::cell::Cell::new(1) };
}
/// the ancestor set of n's children: n's own set plus n's tag, id and classes (sorted, no repeats)
pub fn ancestors_below<T: Tree + ?Sized>(set: &[u64], t: &T, n: usize) -> Vec<u64> {
    let mut out = Vec::with_capacity(set.len() + 4);
    out.extend_from_slice(set);
    let tag = t.tag(n);
    out.push(if tag.bytes().any(|b| b.is_ascii_uppercase()) { key_hash(b'<', &tag.to_ascii_lowercase()) } else { key_hash(b'<', tag) });
    if let Some(id) = t.attr(n, "id") { out.push(key_hash(b'#', id)); }
    if let Some(cl) = t.attr(n, "class") { for w in cl.split_ascii_whitespace() { out.push(key_hash(b'.', w)); } }
    out.sort_unstable(); out.dedup();
    out
}
/// n's ancestor set, known to the caller (a walk down the tree), for this pass's rule matching
pub fn set_ancestors(n: usize, set: std::rc::Rc<Vec<u64>>) { let pass = PASS.with(|p| p.get()); ANC_CACHE.with(|c| *c.borrow_mut() = (pass, n, set)); }
/// a new style pass: the tree may have changed since the last one (the ancestor sets kept so far are dropped)
pub fn begin_pass() { PASS.with(|p| p.set(p.get() + 1)); }
fn ancestor_set_cached<T: Tree + ?Sized>(t: &T, n: usize) -> std::rc::Rc<Vec<u64>> {
    let pass = PASS.with(|p| p.get());
    ANC_CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.0 == pass && c.1 == n { return c.2.clone(); }
        let s = std::rc::Rc::new(ancestor_set(t, n));
        *c = (pass, n, s.clone());
        s
    })
}
/// the hashed keys of every ancestor of n: tag, id and each class
pub fn ancestor_set<T: Tree + ?Sized>(t: &T, n: usize) -> Vec<u64> {
    let mut out = Vec::with_capacity(64);
    let mut p = t.parent(n);
    while let Some(a) = p {
        let tag = t.tag(a);
        out.push(if tag.bytes().any(|b| b.is_ascii_uppercase()) { key_hash(b'<', &tag.to_ascii_lowercase()) } else { key_hash(b'<', tag) });
        if let Some(id) = t.attr(a, "id") { out.push(key_hash(b'#', id)); }
        if let Some(cl) = t.attr(a, "class") { for w in cl.split_ascii_whitespace() { out.push(key_hash(b'.', w)); } }
        p = t.parent(a);
    }
    out.sort_unstable(); out.dedup();
    out
}
/// the attribute names and ids a selector looks at (style sharing compares only these between two elements)
pub fn selector_names(c: &Complex, attrs: &mut std::collections::HashSet<String>, ids: &mut std::collections::HashSet<String>) {
    for (_, comp) in &c.parts { for x in comp { match x {
        Simple::Id(i) => { ids.insert(i.clone()); }
        Simple::Attr(a, ..) => { attrs.insert(a.to_ascii_lowercase()); }
        Simple::Not(cs) | Simple::Is(cs) | Simple::Where(cs) => for c in cs { selector_names(c, attrs, ids) },
        Simple::Has(cs) => for (_, c) in cs { selector_names(c, attrs, ids) },
        _ => {}
    } } }
}
/// what a selector can depend on beyond the element and its ancestors: (siblings or child position, descendants via :has)
pub fn selector_reach(c: &Complex) -> (bool, bool) {
    let mut r = (false, false);
    fn simple(x: &Simple, r: &mut (bool, bool)) {
        match x {
            Simple::Nth(..) => r.0 = true,
            Simple::Pseudo(p) if matches!(p.as_str(), "first-child" | "last-child" | "only-child" | "first-of-type" | "last-of-type" | "only-of-type" | "empty") => r.0 = true,
            Simple::Not(cs) | Simple::Is(cs) | Simple::Where(cs) => for c in cs { let (a, b) = selector_reach(c); r.0 |= a; r.1 |= b; },
            Simple::Has(_) => r.1 = true,
            _ => {}
        }
    }
    for (comb, comp) in &c.parts {
        if matches!(comb, Comb::Next | Comb::Subsequent) { r.0 = true; }
        for x in comp { simple(x, &mut r); }
    }
    r
}
/// the keys of the compounds holding a :has() (an element whose descendants decide its match): Some(key) for a
/// keyed compound, None for one any element could be (or a :has() reaching siblings), which the caller can't scope
pub fn has_anchors(c: &Complex, out: &mut Vec<Option<String>>) {
    for (_, comp) in &c.parts {
        for x in comp {
            match x {
                Simple::Has(rel) => { let sib = rel.iter().any(|(cb, _)| matches!(cb, Comb::Next | Comb::Subsequent)) || rel.iter().any(|(_, c)| selector_reach(c).0 || selector_reach(c).1); out.push(if sib { None } else { compound_key(comp) }); }
                Simple::Not(cs) | Simple::Is(cs) | Simple::Where(cs) => for c in cs { if selector_reach(c).1 { out.push(None); } },
                _ => {}
            }
        }
    }
}
/// what a :has() argument can see change below its anchor: ".class", "#id", "[attr" and "<tag" of every compound in
/// it (its invalidation set, as browsers keep one); a change naming none of them can't flip the :has()
pub fn has_names(c: &Complex, inside: bool, out: &mut Vec<String>) {
    for (_, comp) in &c.parts {
        for x in comp {
            match x {
                Simple::Class(v) if inside => out.push(format!(".{v}")),
                Simple::Id(v) if inside => out.push(format!("#{v}")),
                Simple::Attr(v, ..) if inside => out.push(format!("[{v}")),
                Simple::Tag(v) if inside => out.push(format!("<{}", v.to_ascii_lowercase())),
                Simple::Pseudo(v) if inside => out.push(format!(":{v}")),
                Simple::Has(rel) => for (_, c) in rel { has_names(c, true, out); },
                Simple::Not(cs) | Simple::Is(cs) | Simple::Where(cs) => for c in cs { has_names(c, inside, out); },
                _ => {}
            }
        }
    }
}
/// what a change on an element must name to reach its later siblings: the names (".class", "#id", "[attr", "<tag") of
/// every compound followed by + or ~ (a change naming none can't flip whether it matches there; child positions move
/// only with the tree)
/// the marker sibling_names gives when a compound before + or ~ can flip with its element's children
pub const KIDS_REACH_SIBLINGS: &str = ":kids";
/// whether a compound's match on an element can change when only that element's children change (:empty, :has(),
/// also inside :not()/:is()/:where())
fn compound_sees_children(comp: &[Simple]) -> bool {
    comp.iter().any(|x| match x {
        Simple::Pseudo(p) => p == "empty",
        Simple::Has(_) => true,
        Simple::Not(cs) | Simple::Is(cs) | Simple::Where(cs) => cs.iter().any(|c| c.parts.last().is_some_and(|(_, comp)| compound_sees_children(comp))),
        _ => false,
    })
}
pub fn sibling_names(c: &Complex, out: &mut Vec<String>) {
    for i in 1..c.parts.len() {
        if matches!(c.parts[i].0, Comb::Next | Comb::Subsequent) {
            let one = Complex { parts: vec![(Comb::Descendant, c.parts[i - 1].1.clone())], ..c.clone() };
            has_names(&one, true, out);
            // the compound can flip with the element's own children (:empty, :has()): a child-list change reaches the
            // element's later siblings, so it restyles from the parent (page.rs cascade_some, concept style.child-change-scope)
            if compound_sees_children(&c.parts[i - 1].1) { out.push(KIDS_REACH_SIBLINGS.into()); }
        }
    }
    for (_, comp) in &c.parts { for x in comp { match x {
        Simple::Not(cs) | Simple::Is(cs) | Simple::Where(cs) => for c in cs { sibling_names(c, out); },
        Simple::Has(rel) => for (_, c) in rel { sibling_names(c, out); },
        _ => {}
    } } }
}
impl Sheet {
    /// sibling_names over every rule
    pub fn sibling_names(&self) -> Vec<String> { let mut out = vec![]; for r in self.rules.iter() { for c in &r.selectors { sibling_names(c, &mut out); } } out.sort(); out.dedup(); out }
    /// has_names over every rule
    pub fn has_names(&self) -> Vec<String> { let mut out = vec![]; for r in self.rules.iter() { for c in &r.selectors { has_names(c, false, &mut out); } } out.sort(); out.dedup(); out }
    /// has_anchors over every rule
    pub fn has_keys(&self) -> Vec<Option<String>> { let mut out = vec![]; for r in self.rules.iter() { for c in &r.selectors { has_anchors(c, &mut out); } } out.sort(); out.dedup(); out }
    /// selector_reach over every rule
    pub fn reach(&self) -> (bool, bool) {
        let mut r = (false, false);
        for rule in self.rules.iter() { for c in &rule.selectors { let (a, b) = selector_reach(c); r.0 |= a; r.1 |= b; } }
        r
    }
}
fn subject_key(c: &Complex) -> Option<String> { compound_key(&c.parts.last()?.1) }
/// a compound's most selective plain part: "#id", ".class" or "<tag" (None: none of them)
pub fn compound_key(comp: &[Simple]) -> Option<String> {
    if let Some(Simple::Id(x)) = comp.iter().find(|x| matches!(x, Simple::Id(_))) { return Some(format!("#{x}")); }
    if let Some(Simple::Class(x)) = comp.iter().find(|x| matches!(x, Simple::Class(_))) { return Some(format!(".{x}")); }
    if let Some(Simple::Tag(x)) = comp.iter().find(|x| matches!(x, Simple::Tag(_))) { return Some(format!("<{}", x.to_ascii_lowercase())); }
    None
}

/// an @font-face rule: the family name it defines, its weight range and style, and its sources in order (url(...) as
/// written, local(...) as "local:<name>")
#[derive(Clone, Debug, PartialEq)]
pub struct FontFace { pub family: String, pub weight: (f64, f64), pub italic: bool, pub srcs: Vec<String> }

/// a CSS font-family list: each name unquoted, in order
pub fn family_list(t: &str) -> Vec<String> {
    split_top(t, ',').iter().map(|x| x.trim().trim_matches(|c| c == '"' || c == '\'').trim().to_string()).filter(|x| !x.is_empty()).collect()
}
fn font_face(body: &str) -> Option<FontFace> {
    let decls = crate::adapters::style::declarations(body);
    let get = |k: &str| decls.iter().rev().find(|d| d.0 == k).map(|d| d.1.clone());
    let family = family_list(&get("font-family")?).into_iter().next()?;
    let weight = get("font-weight").map(|w| {
        let ns: Vec<f64> = w.split_whitespace().filter_map(|x| match x { "normal" => Some(400.0), "bold" => Some(700.0), x => x.parse().ok() }).collect();
        match ns.as_slice() { [a] => (*a, *a), [a, b, ..] => (*a, *b), _ => (400.0, 400.0) }
    }).unwrap_or((400.0, 400.0));
    let italic = get("font-style").is_some_and(|x| x.starts_with("italic") || x.starts_with("oblique"));
    let mut srcs = vec![];
    for part in split_top(&get("src").unwrap_or_default(), ',') {
        let part = part.trim();
        let inner = |f: &str| part.strip_prefix(f).and_then(|r| r.split_once(')')).map(|(x, _)| x.trim().trim_matches(|c| c == '"' || c == '\'').to_string());
        if let Some(u) = inner("url(") { srcs.push(u); } else if let Some(l) = inner("local(") { srcs.push(format!("local:{l}")); }
    }
    Some(FontFace { family, weight, italic, srcs })
}

fn strip_comments(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    let b: Vec<char> = t.chars().collect();
    let (mut i, mut quote) = (0, None::<char>);
    while i < b.len() {
        let c = b[i];
        if let Some(q) = quote { out.push(c); if c == q { quote = None; } else if c == '\\' && i + 1 < b.len() { out.push(b[i + 1]); i += 1; } i += 1; continue; }
        if c == '"' || c == '\'' { quote = Some(c); out.push(c); i += 1; continue; }
        if c == '/' && i + 1 < b.len() && b[i + 1] == '*' { i += 2; while i + 1 < b.len() && !(b[i] == '*' && b[i + 1] == '/') { i += 1; } i += 2; continue; }
        out.push(c); i += 1;
    }
    out
}

/// the blocks of a style sheet's text: (prelude, body) at the top level
fn blocks(t: &str) -> Vec<(String, String)> {
    let chars: Vec<char> = t.chars().collect();
    let (mut out, mut i, mut start) = (vec![], 0usize, 0usize);
    let mut quote = None::<char>;
    while i < chars.len() {
        let c = chars[i];
        if let Some(q) = quote { if c == q { quote = None; } i += 1; continue; }
        match c {
            '"' | '\'' => quote = Some(c),
            ';' => { // a statement at-rule (@import, @charset, @layer a, b;)
                let pre: String = chars[start..i].iter().collect();
                if pre.trim().starts_with('@') { out.push((pre.trim().to_string(), String::new())); }
                start = i + 1;
            }
            '{' => {
                if let Some((body, j)) = read_group(&chars, i, '{', '}') {
                    out.push((chars[start..i].iter().collect::<String>().trim().to_string(), body));
                    i = j; start = j; continue;
                } else { break; }
            }
            _ => {}
        }
        i += 1;
    }
    out
}

/// does a media query list hold for the screen (comma = or; `and`; `not`; `only`; width/height ranges; colour
/// scheme, motion, forced colours, hover/pointer as a mouse screen; unknown features are false)
pub fn media_holds(q: &str, m: &Media) -> bool {
    let q = q.trim();
    if q.is_empty() { return true; }
    split_top(q, ',').iter().any(|one| {
        let one = one.trim().to_ascii_lowercase();
        let (neg, rest) = if let Some(r) = one.strip_prefix("not ") { (true, r.trim().to_string()) } else { (false, one.strip_prefix("only ").unwrap_or(&one).to_string()) };
        let ok = rest.split(" and ").all(|part| feature_holds(part.trim(), m));
        ok != neg
    })
}
fn px_of(v: &str) -> Option<f64> {
    let v = v.trim();
    if let Some(x) = v.strip_suffix("px") { return x.trim().parse().ok(); }
    if let Some(x) = v.strip_suffix("em") { return x.trim().parse::<f64>().ok().map(|x| x * 16.0); }
    v.parse().ok()
}
fn feature_holds(f: &str, m: &Media) -> bool {
    match f { "screen" | "all" => return true, "print" | "speech" => return false, _ => {} }
    let Some(inner) = f.strip_prefix('(').and_then(|x| x.strip_suffix(')')) else { return false };
    if let Some((k, v)) = inner.split_once(':') {
        let (k, v) = (k.trim(), v.trim());
        return match k {
            "min-width" => px_of(v).map_or(false, |x| m.width >= x),
            "max-width" => px_of(v).map_or(false, |x| m.width <= x),
            "min-height" => px_of(v).map_or(false, |x| m.height >= x),
            "max-height" => px_of(v).map_or(false, |x| m.height <= x),
            "prefers-color-scheme" => (v == "dark") == m.dark,
            "prefers-reduced-motion" => (v == "reduce") == m.reduced_motion,
            "forced-colors" => (v == "active") == m.forced_colors,
            "hover" | "any-hover" => v == if m.coarse { "none" } else { "hover" },
            "pointer" | "any-pointer" => v == if m.coarse { "coarse" } else { "fine" },
            "orientation" => (v == "landscape") == (m.width >= m.height),
            _ => false,
        };
    }
    // range syntax: (width >= 600px), (400px <= width <= 700px)
    for (op, f) in [(">=", 0), ("<=", 1), (">", 2), ("<", 3)] {
        if let Some((a, b)) = inner.split_once(op) {
            let (a, b) = (a.trim(), b.trim());
            let (val, name, flip) = if a == "width" || a == "height" { (b, a, false) } else { (a, b, true) };
            let have = if name == "width" { m.width } else { m.height };
            let Some(x) = px_of(val) else { return false };
            let f = if flip { [1, 0, 3, 2][f] } else { f };
            return match f { 0 => have >= x, 1 => have <= x, 2 => have > x, _ => have < x };
        }
    }
    match inner.trim() { "hover" | "any-hover" => !m.coarse, "pointer" | "any-pointer" | "color" => true, _ => false }
}

impl Sheet {
    /// add a style sheet's text (rules nested in @media/@supports/@layer/@container are read with their condition)
    pub fn insert(&mut self, text: &str) { self.index = Default::default(); let t = strip_comments(text); self.insert_blocks(&t, &[]); }
    fn insert_blocks(&mut self, t: &str, media: &[String]) {
        for (pre, body) in blocks(t) {
            if let Some(at) = pre.strip_prefix('@') {
                let name: String = at.chars().take_while(|c| ident_char(*c)).collect();
                let cond = at[name.len()..].trim().to_string();
                match name.as_str() {
                    "media" => { let mut m = media.to_vec(); m.push(cond); self.insert_blocks(&body, &m); }
                    "supports" | "layer" | "container" | "scope" | "document" | "-moz-document" => self.insert_blocks(&body, media),
                    "font-face" => { if let Some(f) = font_face(&body) { self.font_faces.push(f); } }
                    _ => self.at_rules.push(name),
                }
                continue;
            }
            let Some(selectors) = selector_list(&pre) else { self.dropped += 1; continue };
            // nested rules (CSS nesting): `&` stands for the parent, a bare nested selector is its descendant
            let (decl_text, nested) = split_nested(&body);
            let order = self.rules.len();
            std::rc::Rc::make_mut(&mut self.rules).push(Rule { selectors: selectors.clone(), decls: crate::adapters::style::declarations(&decl_text), media: media.to_vec(), order });
            for (npre, nbody) in nested {
                let joined: Vec<String> = split_top(&pre, ',').iter().flat_map(|p| split_top(&npre, ',').into_iter().map(move |n| if n.contains('&') { n.replace('&', p) } else { format!("{p} {n}") })).collect();
                self.insert_blocks(&format!("{} {{{}}}", joined.join(", "), nbody), media);
            }
        }
    }
    /// every rule that reaches the element (or its ::before/::after when `pseudo` names one), lowest first
    pub fn matching<'a, T: Tree + ?Sized>(&'a self, t: &T, n: usize, pseudo: Option<&str>, m: &Media) -> Vec<(&'a Rule, (u32, u32, u32))> {
        let mut out = vec![];
        let candidates = {
            let mut ix = self.index.borrow_mut();
            if ix.as_ref().is_none_or(|x| x.built_for != self.rules.len()) {
                let mut x = RuleIndex { built_for: self.rules.len(), ..RuleIndex::default() };
                x.anc = self.rules.iter().map(|r| r.selectors.iter().map(ancestor_keys).collect()).collect();
                for (i, r) in self.rules.iter().enumerate() {
                    let mut keys: Vec<Option<String>> = r.selectors.iter().map(subject_key).collect();
                    keys.sort(); keys.dedup();
                    for k in keys { match k { Some(k) => x.by_key.entry(k).or_default().push(i), None => x.any.push(i) } }
                }
                *ix = Some(x);
            }
            let x = ix.as_ref().unwrap();
            let mut c: Vec<usize> = x.any.clone();
            // (one key buffer for every lookup: this runs for every element restyled)
            let mut key = String::with_capacity(32);
            let mut look = |pre: char, name: &str, lower: bool, c: &mut Vec<usize>| { key.clear(); key.push(pre); if lower { key.extend(name.chars().map(|ch| ch.to_ascii_lowercase())); } else { key.push_str(name); } if let Some(v) = x.by_key.get(key.as_str()) { c.extend(v); } };
            if let Some(id) = t.attr(n, "id") { look('#', &id, false, &mut c); }
            if let Some(cl) = t.attr(n, "class") { for w in cl.split_ascii_whitespace() { look('.', w, false, &mut c); } }
            look('<', &t.tag(n), true, &mut c);
            c.sort_unstable(); c.dedup();
            c
        };
        let ix = self.index.borrow();
        let anc = &ix.as_ref().unwrap().anc;
        let mut set: Option<std::rc::Rc<Vec<u64>>> = None;
        for i in candidates {
            let r = &self.rules[i];
            if !r.media.iter().all(|q| media_holds(q, m)) { continue; }
            let best = r.selectors.iter().enumerate().filter(|(si, c)| c.element.as_deref() == pseudo && {
                // a key an ancestor compound needs that no ancestor has: it can't match (no walk up the tree)
                let need = &anc[i][*si];
                need.is_empty() || { let s = set.get_or_insert_with(|| ancestor_set_cached(t, n)); need.iter().all(|h| s.binary_search(h).is_ok()) }
            } && matches(t, c, n)).map(|(_, c)| specificity(c)).max();
            if let Some(s) = best { out.push((r, s)); }
        }
        out.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.order.cmp(&b.0.order)));
        out
    }
}

/// a rule body split into its own declarations and its nested rules
fn split_nested(body: &str) -> (String, Vec<(String, String)>) {
    if !body.contains('{') { return (body.to_string(), vec![]); }
    let chars: Vec<char> = body.chars().collect();
    let (mut decls, mut nested, mut i, mut start) = (String::new(), vec![], 0usize, 0usize);
    let mut quote = None::<char>;
    let mut paren = 0i32;
    while i < chars.len() {
        let c = chars[i];
        if let Some(q) = quote { if c == q { quote = None; } i += 1; continue; }
        match c {
            '"' | '\'' => quote = Some(c),
            '(' => paren += 1, ')' => paren -= 1,
            ';' if paren == 0 => { decls.push_str(&chars[start..=i].iter().collect::<String>()); start = i + 1; }
            '{' => if let Some((b, j)) = read_group(&chars, i, '{', '}') { nested.push((chars[start..i].iter().collect::<String>().trim().to_string(), b)); i = j; start = j; continue; },
            _ => {}
        }
        i += 1;
    }
    decls.push_str(&chars[start.min(chars.len())..].iter().collect::<String>());
    (decls, nested)
}

/// the cascaded declarations for an element, as one declaration text style.rs reads (normal ones in cascade order,
/// then the inline style, important ones after; style.rs keeps important declarations last)
pub fn cascade<T: Tree + ?Sized>(sheets: &[&Sheet], t: &T, n: usize, pseudo: Option<&str>, inline: &[(String, String, bool)], m: &Media) -> Vec<(String, String, bool)> {
    let mut rules = vec![];
    for (si, s) in sheets.iter().enumerate() { for (r, sp) in s.matching(t, n, pseudo, m) { rules.push((sp, si, r.order, r)); } }
    rules.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut out: Vec<(String, String, bool)> = vec![];
    for (_, _, _, r) in &rules { out.extend(r.decls.iter().cloned()); }
    if pseudo.is_none() { out.extend(inline.iter().cloned()); }
    out
}

/// declarations as text for style::style_of
pub fn declaration_text(d: &[(String, String, bool)]) -> String {
    let mut s = String::new();
    for (p, v, imp) in d { s.push_str(p); s.push(':'); s.push_str(v); if *imp { s.push_str(" !important"); } s.push(';'); }
    s
}
