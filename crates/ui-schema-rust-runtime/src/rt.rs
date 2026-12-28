// The runtime of a library written to Rust from a step model that came from JavaScript (../rust-js.mjs): one value
// type with JavaScript's meaning (undefined kept, === for =, truthiness, UTF-16 lengths, throws as Err), the step
// vocabulary's functions as library mode spells them, the ports' dispatch and the bridge a host uses to call in.
// Written by our writer, standard library plus `regress` (ECMAScript regular expressions, MIT/Apache-2.0).
#![allow(dead_code, unused_variables, unused_mut, unreachable_code, non_snake_case, unused_parens, unused_imports, clippy::all)]
use std::cell::RefCell;
use std::rc::Rc;

pub type R = Result<V, V>;
/// a list's items as call arguments (f(...xs))
pub fn spread(v: &V) -> Vec<V> { match v { V::Arr(xs) => xs.borrow().clone(), V::Undef | V::Null => vec![], x => vec![x.clone()] } }
pub type ProcFn = fn(&[V], &[V]) -> R; // (bound values, arguments)

/// A JavaScript object: keys in insertion order (integer-like keys first, as JavaScript orders them), an optional
/// error class (an Error made by `new TypeError(...)` and friends).
#[derive(Default)]
pub struct Obj {
    pub keys: Vec<Rc<str>>, pub vals: Vec<V>, pub class: Option<String>, pub proto: Option<Rc<Class>>,
    pub pobj: Option<V>,                 // its [[Prototype]] when given (Object.create, setPrototypeOf): V::Null for none
    pub class_of: Option<Rc<Class>>,     // this object is a class itself (class_value): callable, its prototype, statics
    pub proto_of: Option<Rc<Class>>,     // this object is a class's prototype object (proto_object): its methods read here
    pub getters: Vec<(String, V, V)>,    // accessor properties (defineProperty get/set): key, getter, setter
}

/// a class of the model (biz:class): its constructor's parts and its methods, each a process taking `this` first
pub struct Class {
    pub id: &'static str, pub name: &'static str,
    pub extends: Option<&'static str>,          // a library base ("js.Error") the instance is made from
    pub parent: Option<fn() -> Rc<Class>>,      // a class of the model it extends
    pub super_args: Option<ProcFn>,             // the arguments the constructor hands its base (super(...))
    pub init: Option<ProcFn>,                   // sets the instance's fields (this, ...args)
    pub methods: &'static [(&'static str, ProcFn)],
    pub callable: bool,                         // may be called without new (a class compiled to a plain function)
    pub no_super: bool,                         // its constructor never calls its base's (a compiled class's own function)
    pub statics: &'static [(&'static str, ProcFn, bool)], // static methods; true: takes the class it was called on first
}
impl Class {
    pub fn method(&self, k: &str) -> Option<ProcFn> { self.methods.iter().find(|(m, _)| *m == k).map(|(_, f)| *f).or_else(|| self.parent.and_then(|p| p().method(k))) }
    pub fn is_a(&self, id: &str) -> bool { self.id == id || self.parent.map(|p| p().is_a(id)).unwrap_or(false) }
    pub fn base(&self) -> Option<&'static str> { self.extends.or_else(|| self.parent.and_then(|p| p().base())) }
}
/// new C(...args): the base made first (an Error's message from the arguments super gets), then the fields
/// the record type a class extending a record type makes its instances of (class X extends Record({...}))
pub fn class_record_type(c: &Rc<Class>) -> Option<Rc<crate::adapters::immutable::RecordType>> {
    let pid = c.base()?.strip_prefix("value:")?;
    let base = crate::model::process(pid)?.0(&[], &[]).ok()?;
    crate::adapters::immutable::record_type_of(&base).map(|rt| crate::adapters::immutable::class_record_type(c, &rt))
}
pub fn class_new(c: Rc<Class>, args: &[V]) -> R {
    // a class extending a value of the model: a record type makes the instance (a record of its type)
    if let Some(pid) = c.base().and_then(|b| b.strip_prefix("value:")) {
        let base = match crate::model::process(pid) { Some((f, _)) => f(&[], &[])?, None => V::Undef };
        if let Some(rt) = crate::adapters::immutable::record_type_of(&base) { return crate::adapters::immutable::new_record(&crate::adapters::immutable::class_record_type(&c, &rt), &arg(args, 0)); }
        return Err(type_error(&format!("Class extends value {} is not a constructor or null", to_str(&base).unwrap_or_default())));
    }
    let mut o = Obj::default();
    o.proto = Some(c.clone());
    let this = V::Obj(Rc::new(RefCell::new(o)));
    // a constructor that returns an object (a class compiled to a plain function: return emptyList()) answers new with it
    match construct(&c, &this, args)? { Some(made) => Ok(made), None => Ok(this) }
}
fn is_object(v: &V) -> bool { matches!(v, V::Obj(_) | V::Arr(_) | V::Func(_)) || (matches!(v, V::Host(_)) && !crate::adapters::js::is_bigint(v) && !crate::adapters::js::is_symbol(v)) }
fn construct(c: &Rc<Class>, this: &V, args: &[V]) -> Result<Option<V>, V> {
    let sup = match c.super_args { Some(f) => spread(&f(&[], args)?), None => args.to_vec() };
    if let Some(p) = c.parent { if c.init.is_none() { return construct(&p(), this, &sup); } if !c.no_super { let _ = construct(&p(), this, &sup)?; } }
    else if let Some(b) = c.extends {
        if let Some(cls) = b.strip_prefix("js.") { if crate::adapters::js::ERROR_CLASSES.contains(&cls) {
            if let V::Obj(o) = this { let mut o = o.borrow_mut(); o.class = Some(cls.to_string()); if let Some(m) = sup.first() { if !matches!(m, V::Undef) { let t = to_str(m)?; o.set("message", s(&t)); } } }
        } }
    }
    if let Some(f) = c.init { let mut a = vec![this.clone()]; a.extend(args.iter().cloned()); let r = f(&[], &a)?; if is_object(&r) { return Ok(Some(r)); } }
    Ok(None)
}
pub fn is_instance(v: &V, id: &str) -> bool {
    if let V::Obj(o) = v { if o.borrow().proto.as_ref().map(|c| c.is_a(id)).unwrap_or(false) { return true; } }
    match crate::model::class(id) { Some(c) => in_chain(v, &proto_object(&c)), None => false }
}
impl Obj {
    #[inline]
    pub fn get(&self, k: &str) -> Option<V> { self.keys.iter().position(|x| &**x == k).map(|i| self.vals[i].clone()) }
    pub fn set(&mut self, k: &str, v: V) {
        if let Some(i) = self.keys.iter().position(|x| &**x == k) { self.vals[i] = v; return; }
        self.add(key_text(k), v);
    }
    /// set with a key already shared (copying keys from another object makes no new text)
    #[inline]
    pub fn set_key(&mut self, k: &Rc<str>, v: V) {
        if let Some(i) = self.keys.iter().position(|x| Rc::ptr_eq(x, k) || x == k) { self.vals[i] = v; return; }
        self.add(k.clone(), v);
    }
    fn add(&mut self, k: Rc<str>, v: V) {
        if is_index_key(&k) {
            let n: u64 = k.parse().unwrap();
            let at = self.keys.iter().position(|x| !is_index_key(x) || x.parse::<u64>().unwrap() > n).unwrap_or(self.keys.len());
            self.keys.insert(at, k); self.vals.insert(at, v);
        } else {
            // objects grow to 4 keys at once, not one by one (most objects the code makes hold a few keys)
            if self.keys.capacity() == 0 { self.keys.reserve(4); self.vals.reserve(4); }
            self.keys.push(k); self.vals.push(v);
        }
    }
    /// delete o[k]: the key leaves; set again later, it goes to the end (or its index place), as in JavaScript
    pub fn remove(&mut self, k: &str) -> bool { match self.keys.iter().position(|x| &**x == k) { Some(i) => { self.keys.remove(i); self.vals.remove(i); true } None => false } }
}
/// a property key's text, shared: the same short key ("value", "done", "errors") is one text for the whole run, so
/// making an object with known keys makes no new text
pub fn key_text(k: &str) -> Rc<str> {
    if k.len() > 40 { return Rc::from(k); }
    thread_local! { static KEYS: RefCell<std::collections::HashMap<Box<str>, Rc<str>, KeyHash>> = RefCell::new(Default::default()); }
    KEYS.with(|m| {
        if let Some(r) = m.borrow().get(k) { return r.clone(); }
        let r: Rc<str> = Rc::from(k);
        let mut m = m.borrow_mut();
        if m.len() < 8192 { m.insert(Box::from(k), r.clone()); }
        r
    })
}
/// FxHash (rustc's own): fast on short keys; the runtime's maps hash small texts and addresses, never untrusted input
/// that could collide on purpose
#[derive(Default, Clone, Copy)]
pub struct KeyHash;
impl std::hash::BuildHasher for KeyHash { type Hasher = FxHasher; fn build_hasher(&self) -> FxHasher { FxHasher(0) } }
pub struct FxHasher(u64);
impl std::hash::Hasher for FxHasher {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, bytes: &[u8]) {
        let mut b = bytes;
        while b.len() >= 8 { self.add(u64::from_le_bytes(b[..8].try_into().unwrap())); b = &b[8..]; }
        if b.len() >= 4 { self.add(u32::from_le_bytes(b[..4].try_into().unwrap()) as u64); b = &b[4..]; }
        for &x in b { self.add(x as u64); }
    }
    fn write_u8(&mut self, i: u8) { self.add(i as u64) }
    fn write_u32(&mut self, i: u32) { self.add(i as u64) }
    fn write_u64(&mut self, i: u64) { self.add(i) }
    fn write_usize(&mut self, i: usize) { self.add(i as u64) }
}
impl FxHasher { #[inline] fn add(&mut self, w: u64) { self.0 = (self.0.rotate_left(5) ^ w).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95); } }
/// an array index key ("0" .. "4294967294"): JavaScript lists these first, in number order, before the other keys
fn is_index_key(k: &str) -> bool { !k.is_empty() && k.len() <= 10 && k.bytes().all(|b| b.is_ascii_digit()) && (k == "0" || !k.starts_with('0')) && k.parse::<u64>().map(|n| n < 4294967295).unwrap_or(false) }

pub enum Func {
    Proc { f: ProcFn, bound: Vec<V>, name: String, pid: Option<String>, method: bool }, // pid: an exported process, traced when called; method: takes `this` first
    Host(u32),            // a function the host handed in (a callback), called back through the bridge
    Builtin(String),      // a built-in method read as a value (xs.map): its kind is "function"
    Native(Rc<dyn Fn(&[V]) -> R>),
}

/// A value an adapter owns (an immutable List, a Map ...): only ports look inside.
pub trait Host {
    fn kind(&self) -> &'static str;
    fn as_any(&self) -> &dyn std::any::Any;
}

#[derive(Clone)]
pub enum V { Undef, Null, Bool(bool), Num(f64), Str(Rc<str>), Arr(Rc<RefCell<Vec<V>>>), Obj(Rc<RefCell<Obj>>), Func(Rc<Func>), Host(Rc<dyn Host>) }

/// a constant text value, made once per place in the written code (the writer's constant-text pattern)
#[macro_export]
macro_rules! lit { ($t:literal) => {{ thread_local! { static L: $crate::rt::V = $crate::rt::s($t); } L.with(|v| v.clone()) }} }
pub fn s(x: &str) -> V { V::Str(Rc::from(pair_lone(x).as_ref())) }
#[inline]
pub fn n(x: f64) -> V { V::Num(x) }
#[inline]
pub fn arr(xs: Vec<V>) -> V { V::Arr(Rc::new(RefCell::new(xs))) }
/// an object literal the writer spelled out: its keys are texts in the code ('static), each found by its place
pub fn obj_lit(kv: Vec<(&'static str, V)>) -> V {
    let mut o = Obj::default(); o.keys.reserve_exact(kv.len()); o.vals.reserve_exact(kv.len());
    for (k, v) in kv { o.set_key(&lit_key(k), v); }
    V::Obj(Rc::new(RefCell::new(o)))
}
/// a key text written in the code, shared: a 'static text keeps its place and its bytes, so its place finds it (a
/// small table by place; a miss asks key_text, which shares by bytes)
pub fn lit_key(k: &'static str) -> Rc<str> {
    thread_local! { static AT: RefCell<Vec<(usize, usize, Option<Rc<str>>)>> = RefCell::new(vec![(0, 0, None); 512]); }
    let p = k.as_ptr() as usize;
    AT.with(|at| {
        let mut at = at.borrow_mut();
        let slot = &mut at[((p >> 3) ^ k.len()) & 511];
        if slot.0 == p && slot.1 == k.len() { if let Some(r) = &slot.2 { return r.clone(); } }
        let r = key_text(k); *slot = (p, k.len(), Some(r.clone())); r
    })
}
pub fn obj(kv: Vec<(&str, V)>) -> V { let mut o = Obj::default(); o.keys.reserve_exact(kv.len()); o.vals.reserve_exact(kv.len()); for (k, v) in kv { o.set(k, v); } V::Obj(Rc::new(RefCell::new(o))) }
pub fn proc_value(f: ProcFn, bound: Vec<V>, name: &str) -> V { V::Func(Rc::new(Func::Proc { f, bound, name: name.to_string(), pid: None, method: false })) }
pub fn method_value(f: ProcFn, bound: Vec<V>, name: &str) -> V { V::Func(Rc::new(Func::Proc { f, bound, name: name.to_string(), pid: None, method: true })) }
pub fn export_value(f: ProcFn, name: &str, pid: &str) -> V { V::Func(Rc::new(Func::Proc { f, bound: vec![], name: name.to_string(), pid: Some(pid.to_string()), method: false })) }
/// one function value for good per declared function: the first made is the one every later reference gets
pub fn declared_value(made: V, f: ProcFn) -> V {
    thread_local! { static SAME: RefCell<std::collections::HashMap<usize, V>> = RefCell::new(std::collections::HashMap::new()); }
    SAME.with(|m| m.borrow_mut().entry(f as usize).or_insert(made).clone())
}
pub fn native(f: impl Fn(&[V]) -> R + 'static) -> V { V::Func(Rc::new(Func::Native(Rc::new(f)))) }
impl Default for V { fn default() -> V { V::Undef } }
/// an empty list only read (the items of `...(x || [])`): one per thread, shared, never written
#[inline]
pub fn no_items() -> V { thread_local! { static NONE: V = arr(vec![]); } NONE.with(|v| v.clone()) }
#[inline]
pub fn arg(args: &[V], i: usize) -> V { args.get(i).cloned().unwrap_or(V::Undef) }

/// A JavaScript Error of a class, thrown as Err(...)
pub fn error(class: &str, message: &str) -> V {
    let mut o = Obj::default(); o.class = Some(class.to_string());
    o.set("message", s(message));
    V::Obj(Rc::new(RefCell::new(o)))
}
pub fn type_error(message: &str) -> V { error("TypeError", message) }

// ---- JavaScript's conversions -------------------------------------------------------------------------------------
#[inline]
pub fn truthy(v: &V) -> bool {
    match v { V::Undef | V::Null => false, V::Bool(b) => *b, V::Num(x) => !(*x == 0.0 || x.is_nan()), V::Str(t) => !t.is_empty(), _ => true }
}
pub fn num_text(x: f64) -> String {
    // Number::toString(10) by the ECMAScript algorithm: ryu-js (Boa's crate) matches V8 on every finite value
    if x.is_nan() { return "NaN".into(); }
    if x.is_infinite() { return if x > 0.0 { "Infinity".into() } else { "-Infinity".into() }; }
    ryu_js::Buffer::new().format(x).to_string()
}
/// Number::exponentiate: as powf but for what ECMAScript sets apart (a NaN exponent, or 1 or -1 to an infinite power, is
/// NaN; IEEE pow answers 1)
pub fn js_pow(x: f64, y: f64) -> f64 { if y.is_nan() || (x.abs() == 1.0 && y.is_infinite()) { f64::NAN } else { x.powf(y) } }
/// String(v), as JavaScript writes it
pub fn to_str(v: &V) -> Result<String, V> {
    Ok(match v {
        V::Undef => "undefined".into(), V::Null => "null".into(), V::Bool(b) => b.to_string(), V::Num(x) => num_text(*x),
        V::Str(t) => t.to_string(),
        V::Arr(xs) => { let xs = xs.borrow(); let mut out = Vec::new(); for x in xs.iter() { out.push(match x { V::Undef | V::Null => String::new(), _ => to_str(x)? }); } out.join(",") }
        V::Obj(o) => { let o = o.borrow(); if let Some(c) = &o.class { let m = o.get("message").map(|m| to_str(&m)).transpose()?.unwrap_or_default(); if m.is_empty() { c.clone() } else { format!("{}: {}", c, m) } } else { "[object Object]".into() } }
        V::Func(_) => "function () { [native code] }".into(),
        V::Host(h) => crate::adapters::host_text(h)?,
    })
}
/// Number(v), as JavaScript converts it
pub fn to_num(v: &V) -> Result<f64, V> {
    Ok(match v {
        V::Undef => f64::NAN, V::Null => 0.0, V::Bool(b) => if *b { 1.0 } else { 0.0 }, V::Num(x) => *x,
        V::Str(t) => str_to_num(t),
        V::Arr(_) | V::Obj(_) | V::Host(_) => { let t = to_str(v)?; str_to_num(&t) }
        V::Func(_) => f64::NAN,
    })
}
pub fn str_to_num(t: &str) -> f64 {
    let t = t.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}');
    if t.is_empty() { return 0.0; }
    let radix = |p: &str, r: u32| -> f64 { if p.is_empty() { return f64::NAN; } let mut x = 0f64; for c in p.chars() { match c.to_digit(r) { Some(d) => x = x * r as f64 + d as f64, None => return f64::NAN } } x };
    let lower = t.to_ascii_lowercase();
    if let Some(p) = lower.strip_prefix("0x") { return radix(p, 16); }
    if let Some(p) = lower.strip_prefix("0o") { return radix(p, 8); }
    if let Some(p) = lower.strip_prefix("0b") { return radix(p, 2); }
    match t { "Infinity" | "+Infinity" => return f64::INFINITY, "-Infinity" => return f64::NEG_INFINITY, _ => {} }
    // JavaScript's StrDecimalLiteral: digits, one dot, an exponent; nothing Rust adds (inf, nan, underscores)
    let b = t.as_bytes(); let mut i = 0; if i < b.len() && (b[i] == b'+' || b[i] == b'-') { i += 1; }
    let (mut digits, ds) = (0, i); while i < b.len() && b[i].is_ascii_digit() { i += 1; digits += 1; }
    if i < b.len() && b[i] == b'.' { i += 1; while i < b.len() && b[i].is_ascii_digit() { i += 1; digits += 1; } }
    if digits == 0 { return f64::NAN; }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') { i += 1; if i < b.len() && (b[i] == b'+' || b[i] == b'-') { i += 1; } let e0 = i; while i < b.len() && b[i].is_ascii_digit() { i += 1; } if i == e0 { return f64::NAN; } }
    if i != b.len() { return f64::NAN; }
    let _ = ds; t.parse::<f64>().unwrap_or(f64::NAN)
}
/// the property key a value names (String(key), numbers as JavaScript writes them)
pub fn key_of(k: &V) -> Result<std::borrow::Cow<'_, str>, V> {
    // text keys are borrowed: reading o.k makes no new text (the common case, every member read and method call)
    if let V::Str(t) = k { return Ok(std::borrow::Cow::Borrowed(t)); }
    if crate::adapters::js::is_symbol(k) { return Ok(std::borrow::Cow::Owned(crate::adapters::js::symbol_key(k))); }
    to_str(k).map(std::borrow::Cow::Owned)
}

// ---- UTF-16 text --------------------------------------------------------------------------------------------------
// ---- JavaScript text in Rust strings ------------------------------------------------------------------------------
// JavaScript text is UTF-16 and may hold a lone surrogate ("😀".slice(0, 1)); a Rust String can't. A lone surrogate
// U+D800..U+DFFF is kept as the character U+10F800 + (unit - 0xD800), the top 2,048 code points of plane 16's private
// use area, and counts as one unit; two that meet again (a high then a low) become the real character. The cost of the
// shim: a real character in U+10F800..U+10FFFF reads as a lone surrogate (private use, not seen in UI Schema's data).
const LONE: u32 = 0x10F800;
pub fn lone_unit(c: char) -> Option<u16> { let c = c as u32; if c >= LONE { Some((0xD800 + (c - LONE)) as u16) } else { None } }
fn lone_char(u: u16) -> char { char::from_u32(LONE + (u as u32 - 0xD800)).unwrap() }
/// the text's UTF-16 code units, as JavaScript counts and indexes them
pub fn u16s(t: &str) -> Vec<u16> {
    if !t.as_bytes().contains(&0xF4) { return t.encode_utf16().collect(); }
    let mut out = Vec::with_capacity(t.len());
    for c in t.chars() { match lone_unit(c) { Some(u) => out.push(u), None => { let mut b = [0u16; 2]; out.extend_from_slice(c.encode_utf16(&mut b)); } } }
    out
}
/// UTF-16 code units back to text: pairs become characters, a lone surrogate its stand-in
pub fn from_u16(xs: &[u16]) -> String {
    let mut out = String::with_capacity(xs.len());
    for r in char::decode_utf16(xs.iter().copied()) { match r { Ok(c) => out.push(c), Err(e) => out.push(lone_char(e.unpaired_surrogate())) } }
    out
}
pub fn len16(t: &str) -> usize { if t.is_ascii() { t.len() } else if !t.as_bytes().contains(&0xF4) { t.encode_utf16().count() } else { t.chars().map(|c| if lone_unit(c).is_some() { 1 } else { c.len_utf16() }).sum() } }
/// text made by joining others: a lone high surrogate now followed by a lone low one becomes the real character
fn pair_lone(t: &str) -> std::borrow::Cow<'_, str> {
    if !t.as_bytes().contains(&0xF4) { return std::borrow::Cow::Borrowed(t); }
    let cs: Vec<char> = t.chars().collect();
    if !cs.windows(2).any(|w| matches!((lone_unit(w[0]), lone_unit(w[1])), (Some(h), Some(l)) if (0xD800..0xDC00).contains(&h) && (0xDC00..0xE000).contains(&l))) { return std::borrow::Cow::Borrowed(t); }
    std::borrow::Cow::Owned(from_u16(&u16s(t)))
}
/// String.prototype.slice(start, end?)
pub fn slice16(t: &str, start: f64, end: Option<f64>) -> String {
    let u = u16s(t); let len = u.len() as f64;
    let rel = |x: f64| -> usize { let x = if x.is_nan() { 0.0 } else { x.trunc() }; (if x < 0.0 { (len + x).max(0.0) } else { x.min(len) }) as usize };
    let a = rel(start); let b = end.map(rel).unwrap_or(u.len());
    if a >= b { String::new() } else { from_u16(&u[a..b]) }
}

// ---- operators ----------------------------------------------------------------------------------------------------
/// ===
#[inline]
pub fn strict_eq(a: &V, b: &V) -> bool {
    match (a, b) {
        (V::Undef, V::Undef) | (V::Null, V::Null) => true,
        (V::Bool(x), V::Bool(y)) => x == y, (V::Num(x), V::Num(y)) => x == y, (V::Str(x), V::Str(y)) => Rc::ptr_eq(x, y) || x == y,
        (V::Arr(x), V::Arr(y)) => Rc::ptr_eq(x, y), (V::Obj(x), V::Obj(y)) => Rc::ptr_eq(x, y),
        (V::Func(x), V::Func(y)) => Rc::ptr_eq(x, y) || matches!((&**x, &**y), (Func::Host(p), Func::Host(q)) if p == q),
        (V::Host(_), V::Host(_)) if crate::adapters::js::is_bigint(a) => matches!(crate::adapters::js::bigint_op("eq", a, b), Some(Ok(V::Bool(true)))),
        (V::Host(x), V::Host(y)) => std::ptr::eq(Rc::as_ptr(x) as *const u8, Rc::as_ptr(y) as *const u8),
        _ => false,
    }
}
/// Object.is
pub fn same_value(a: &V, b: &V) -> bool {
    match (a, b) { (V::Num(x), V::Num(y)) => (x.is_nan() && y.is_nan()) || (x == y && x.is_sign_negative() == y.is_sign_negative()), _ => strict_eq(a, b) }
}
fn prim(v: &V) -> Result<V, V> { if crate::adapters::js::is_bigint(v) { return Ok(v.clone()); } Ok(match v { V::Arr(_) | V::Obj(_) | V::Host(_) | V::Func(_) => s(&to_str(v)?), _ => v.clone() }) }
/// a + b
pub fn add(a: &V, b: &V) -> R {
    if let (V::Num(x), V::Num(y)) = (a, b) { return Ok(n(*x + *y)); }
    let (pa, pb) = (prim(a)?, prim(b)?);
    if let Some(r) = crate::adapters::js::bigint_op("add", &pa, &pb) { return r; }
    if matches!(pa, V::Str(_)) || matches!(pb, V::Str(_)) { return Ok(s(&(to_str(&pa)? + &to_str(&pb)?))); }
    Ok(n(to_num(&pa)? + to_num(&pb)?))
}
pub fn arith(op: &str, a: &V, b: &V) -> R {
    let (x, y) = match (a, b) {
        (V::Num(x), V::Num(y)) => (*x, *y),
        _ => {
            if let Some(r) = crate::adapters::js::bigint_op(op, &prim(a)?, &prim(b)?) { return r; }
            (to_num(a)?, to_num(b)?)
        }
    };
    Ok(n(match op { "sub" => x - y, "mul" => x * y, "div" => x / y, "pow" => js_pow(x, y), _ => f64::NAN }))
}
pub fn neg(a: &V) -> R { if let Some(r) = crate::adapters::js::bigint_neg(a) { return r; } Ok(n(-to_num(a)?)) }
/// < <= > >= (JavaScript's abstract relational comparison)
pub fn compare(op: &str, a: &V, b: &V) -> R {
    if let (V::Num(x), V::Num(y)) = (a, b) {
        return Ok(V::Bool(match op {
            "lt" => x < y, "le" => x <= y, "gt" => x > y, "ge" => x >= y, _ => false,
        }));
    }
    let (pa, pb) = (prim(a)?, prim(b)?);
    if let Some(r) = crate::adapters::js::bigint_op(op, &pa, &pb) { return r; }
    let ord = if let (V::Str(x), V::Str(y)) = (&pa, &pb) { Some(if x.is_ascii() && y.is_ascii() { x.cmp(y) } else { u16s(x).cmp(&u16s(y)) }) } else {
        let (x, y) = (to_num(&pa)?, to_num(&pb)?); x.partial_cmp(&y)
    };
    use std::cmp::Ordering::*;
    Ok(V::Bool(match (op, ord) { (_, None) => false, ("lt", Some(o)) => o == Less, ("le", Some(o)) => o != Greater, ("gt", Some(o)) => o == Greater, ("ge", Some(o)) => o != Less, _ => false }))
}

// ---- reading values -----------------------------------------------------------------------------------------------
const ARRAY_METHODS: &[&str] = &["map", "filter", "forEach", "reduce", "some", "every", "find", "findIndex", "indexOf", "includes", "join", "slice", "concat", "push", "pop", "shift", "unshift", "splice", "sort", "reverse", "flat", "flatMap", "keys", "values", "entries", "at", "fill", "lastIndexOf", "reduceRight", "toString", "findLast", "findLastIndex", "toSorted", "toReversed", "toSpliced", "with"];
/// an Array method name (as ARRAY_METHODS lists them), by a match the compiler makes a jump table of, not a scan
fn is_array_method(k: &str) -> bool { matches!(k, "map" | "filter" | "forEach" | "reduce" | "some" | "every" | "find" | "findIndex" | "indexOf" | "includes" | "join" | "slice" | "concat" | "push" | "pop" | "shift" | "unshift" | "splice" | "sort" | "reverse" | "flat" | "flatMap" | "keys" | "values" | "entries" | "at" | "fill" | "lastIndexOf" | "reduceRight" | "toString" | "findLast" | "findLastIndex" | "toSorted" | "toReversed" | "toSpliced" | "with") }
const STRING_METHODS: &[&str] = &["charAt", "charCodeAt", "codePointAt", "concat", "endsWith", "includes", "indexOf", "lastIndexOf", "match", "matchAll", "padEnd", "padStart", "repeat", "replace", "replaceAll", "slice", "split", "startsWith", "substring", "toLowerCase", "toUpperCase", "trim", "trimEnd", "trimStart", "at", "toString", "normalize", "search", "localeCompare", "valueOf"];
/// v[k] where v is no null or undefined
fn read(v: &V, k: &V) -> R {
    let r = read_inner(v, k)?;
    if crate::adapters::reads::active() { crate::adapters::reads::on_read(v, std::slice::from_ref(k), &r); }
    Ok(r)
}
fn read_inner(v: &V, k: &V) -> R {
    match v {
        V::Arr(xs) => {
            let key = key_of(k)?; let xs = xs.borrow();
            if key == "length" { return Ok(n(xs.len() as f64)); }
            if is_index_key(&key) { return Ok(xs.get(key.parse::<usize>().unwrap()).cloned().unwrap_or(V::Undef)); }
            if let Some(x) = arr_prop(v, &key) { return Ok(x); }
            if &*key == "constructor" { return Ok(crate::adapters::js::global_value("Array")); }
            Ok(if is_array_method(&key) { V::Func(Rc::new(Func::Builtin(format!("Array.prototype.{}", key)))) } else { V::Undef })
        }
        V::Str(t) => {
            let key = key_of(k)?;
            if key == "length" { return Ok(n(len16(t) as f64)); }
            if is_index_key(&key) { let u = u16s(t); let i: usize = key.parse().unwrap(); return Ok(u.get(i).map(|c| s(&from_u16(&[*c]))).unwrap_or(V::Undef)); }
            if &*key == "constructor" { return Ok(crate::adapters::js::global_value("String")); }
            Ok(if STRING_METHODS.contains(&&*key) { V::Func(Rc::new(Func::Builtin(format!("String.prototype.{}", key)))) } else { V::Undef })
        }
        V::Obj(o) => {
            let key = key_of(k)?; let ob = o.borrow();
            if let Some(x) = ob.get(&key) { return Ok(x); }
            if let Some(c) = &ob.proto { if let Some(f) = c.method(&key) { return Ok(bound_method(f, v.clone(), &key)); } }
            if ob.class.is_some() && key == "name" { return Ok(s(ob.class.as_ref().unwrap())); }
            // an error of a built-in class made in Rust: its constructor is the host's own (TypeError, RangeError ...), so
            // e.constructor.name and e.constructor === TypeError answer as in JavaScript
            if key == "constructor" && ob.proto.is_none() && ob.pobj.is_none() { if let Some(c) = ob.class.clone() { if crate::adapters::js::ERROR_CLASSES.contains(&c.as_str()) { drop(ob); return crate::bridge::host_global("__global.get", &[s(&c)]); } } }
            drop(ob);
            match find_member(v, &key)? { Some(x) => Ok(x), None if key == "constructor" && reaches_object_proto(v) => Ok(crate::adapters::js::global_value("Object")), None => Ok(V::Undef) }
        }
        V::Host(h) => crate::adapters::host_member(h, &key_of(k)?),
        V::Func(f) => {
            let key = key_of(k)?; if let Some(x) = fn_prop(v, &key) { return Ok(x); }
            // a host function's own properties are the host's (name, displayName, prototype, a class's statics)
            if matches!(&**f, Func::Host(_)) { return crate::bridge::host_global("__fn.get", &[v.clone(), s(&key)]); }
            // a plain function's own prototype object, made when first read ({constructor: f}), so new f() and
            // f.prototype.m = ... work as in JavaScript
            if key == "prototype" && matches!(&**f, Func::Proc { method: false, .. }) { let p = V::Obj(Rc::new(RefCell::new(Obj { pobj: Some(object_proto()), ..Default::default() }))); put(&p, &s("constructor"), v.clone())?; put(v, &s("prototype"), p.clone())?; return Ok(p); }
            Ok(match (&**f, &*key) { (Func::Proc { name, .. }, "name") => s(name), (_, "constructor") => crate::adapters::js::global_value("Function"), _ => V::Undef })
        }
        // a number's or a boolean's constructor (the wrapper's): Number, Boolean
        V::Num(_) if key_of(k)? == "constructor" => Ok(crate::adapters::js::global_value("Number")),
        V::Bool(_) if key_of(k)? == "constructor" => Ok(crate::adapters::js::global_value("Boolean")),
        _ => Ok(V::Undef),
    }
}
fn shown_key(k: &V) -> String { match k { V::Str(t) => t.to_string(), _ => to_str(k).unwrap_or_default() } }
/// member(v, k): v.k / v[k], a TypeError on null or undefined
#[inline]
pub fn member(v: &V, k: &V) -> R {
    match v {
        V::Undef | V::Null => Err(type_error(&format!("Cannot read properties of {} (reading '{}')", if matches!(v, V::Undef) { "undefined" } else { "null" }, shown_key(k)))),
        _ => read(v, k),
    }
}
/// v.k where k is written in the code: a plain object's own key read where it is; anything else as member reads it
thread_local! { static READS_TRACKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
/// on while something records what is read (a widget's reads, for redrawing only what changed): every read then goes
/// the whole way (read()), so no fast path skips the record
pub fn track_reads(on: bool) { READS_TRACKED.with(|c| c.set(on)) }
#[inline] pub fn reads_tracked() -> bool { READS_TRACKED.with(|c| c.get()) }
#[inline]
pub fn member_lit(v: &V, k: &'static str) -> R {
    if let V::Obj(o) = v { if !reads_tracked() { if let Some(x) = o.borrow().get(k) { return Ok(x); } } }
    member(v, &V::Str(lit_key(k)))
}
/// property(v, k): v?.[k]
#[inline]
pub fn property(v: &V, k: &V) -> R {
    match v { V::Undef | V::Null => Ok(V::Undef),
        V::Obj(o) if is_app(o) => { let x = read(v, k)?; module_read(k, &x); Ok(x) }
        _ => read(v, k) } }
/// a list's item counted from 1 (FEEL's [i]), undefined outside it
pub fn at(v: &V, i: &V) -> R {
    let i = to_num(i)?;
    if !(i >= 1.0) || i.fract() != 0.0 { return Ok(V::Undef); }
    match v { V::Undef | V::Null => Ok(V::Undef), _ => read(v, &n(i - 1.0)) }
}
/// a context's entry by name (FEEL's a.b): optional, as the writer reads it
pub fn get(v: &V, k: &str) -> R { property(v, &s(k)) }

// ---- the vocabulary's functions, as library mode means them -------------------------------------------------------
/// a short fixed word as a text value, shared (no new text made each time it is answered)
#[inline] fn word(w: &'static str) -> V { V::Str(lit_key(w)) }
pub fn kind_of(v: &V) -> V {
    word(match v {
        V::Undef | V::Null => "null", V::Arr(_) => "list", V::Str(_) => "text", V::Num(_) => "number", V::Bool(_) => "boolean", V::Func(_) => "function",
        V::Obj(o) => { if let Some(V::Str(t)) = o.borrow().get("@type") { return V::Str(t); } "map" }
        V::Host(_) => "map",
    })
}
/// typeof v, as a word in the code (no text value made)
pub fn type_word(v: &V) -> &'static str { if let V::Obj(o) = v { if o.borrow().class_of.is_some() { return "function"; } } (match v { V::Undef => "undefined", V::Null => "object", V::Bool(_) => "boolean", V::Num(_) => "number", V::Str(_) => "string", V::Func(_) => "function", V::Host(_) if crate::adapters::js::is_bigint(v) => "bigint", V::Host(_) if crate::adapters::js::is_symbol(v) => "symbol", V::Host(_) if crate::adapters::immutable::record_type_of(v).is_some() => "function", _ => "object" }) }
pub fn type_of(v: &V) -> V { word(type_word(v)) }
/// typeof v === w, with w written in the code
#[inline] pub fn type_is(v: &V, w: &str) -> bool { type_word(v) == w }
/// kind of(v) = w, with w written in the code
#[inline]
pub fn kind_is(v: &V, w: &str) -> bool { match v { V::Obj(o) => match o.borrow().get("@type") { Some(V::Str(t)) => &*t == w, _ => w == "map" }, V::Undef | V::Null => w == "null", V::Arr(_) => w == "list", V::Str(_) => w == "text", V::Num(_) => w == "number", V::Bool(_) => w == "boolean", V::Func(_) => w == "function", V::Host(_) => w == "map" } }
pub fn length_of(v: &V) -> V { match v { V::Arr(xs) => n(xs.borrow().len() as f64), V::Str(t) => n(len16(t) as f64), _ => V::Null } }
pub fn count(v: &V) -> R { Ok(match v { V::Arr(xs) => n(xs.borrow().len() as f64), V::Undef | V::Null => n(0.0), V::Host(h) => crate::adapters::host_member(h, "size")?, _ => n(1.0) }) }
pub fn to_text(v: &V) -> R { Ok(match v { V::Undef | V::Null => s("null"), _ => s(&to_str(v)?) }) }
pub fn coalesce(a: &V, b: &V) -> V { if matches!(a, V::Undef | V::Null) { b.clone() } else { a.clone() } }
pub fn is_undefined(v: &V) -> V { V::Bool(matches!(v, V::Undef)) }
fn text_of(v: &V, what: &str) -> Result<String, V> {
    match v { V::Str(t) => Ok(t.to_string()), V::Undef | V::Null => Err(type_error(&format!("Cannot read properties of {} (reading '{}')", if matches!(v, V::Undef) { "undefined" } else { "null" }, what))), _ => Err(type_error(&format!("{} is not a function", what))) }
}
pub fn starts_with(a: &V, b: &V) -> R { let t = text_of(a, "startsWith")?; Ok(V::Bool(t.starts_with(&to_str(b)?))) }
pub fn ends_with(a: &V, b: &V) -> R { let t = text_of(a, "endsWith")?; Ok(V::Bool(t.ends_with(&to_str(b)?))) }
pub fn contains(a: &V, b: &V) -> R {
    match a { V::Arr(xs) => Ok(V::Bool(xs.borrow().iter().any(|x| same_value_zero(x, b)))),
        // any other object: its own includes (an immutable List's, ...), as x.includes(y) calls it
        V::Host(_) | V::Obj(_) | V::Undef | V::Null => method_call(a, &s("includes"), &[b.clone()], false, false, ""),
        _ => { let t = text_of(a, "includes")?; Ok(V::Bool(t.contains(&*to_str(b)?))) } }
}
pub fn same_value_zero(a: &V, b: &V) -> bool { match (a, b) { (V::Num(x), V::Num(y)) => (x.is_nan() && y.is_nan()) || x == y, _ => strict_eq(a, b) } }
/// substring(text, start from 1, length?) = text.slice(start - 1[, start - 1 + length])
pub fn substring(t: &V, start: &V, len: &V) -> R {
    let txt = text_of(t, "slice")?; let st = to_num(start)? - 1.0;
    Ok(s(&match len { V::Undef | V::Null => slice16(&txt, st, None), _ => slice16(&txt, st, Some(st + to_num(len)?)) }))
}
pub fn upper(a: &V) -> R { Ok(s(&text_of(a, "toUpperCase")?.to_uppercase())) }
pub fn lower(a: &V) -> R { Ok(s(&text_of(a, "toLowerCase")?.to_lowercase())) }
pub fn trim(a: &V) -> R { Ok(s(text_of(a, "trim")?.trim())) }
fn regex(pattern: &str, flags: &str) -> Result<regress::Regex, V> {
    regress::Regex::with_flags(pattern, flags).map_err(|e| error("SyntaxError", &format!("Invalid regular expression: /{}/{}: {}", pattern, flags, e)))
}
/// split(text, separator): a separator with no regular-expression signs splits on the text, else on the pattern
pub fn split(a: &V, d: &V) -> R {
    let t = text_of(a, "split")?; let sep = to_str(d)?;
    let plain = !sep.chars().any(|c| "\\^$.*+?()[]{}|".contains(c));
    if plain {
        if sep.is_empty() { return Ok(arr(u16s(&t).iter().map(|c| s(&from_u16(&[*c]))).collect())); }
        return Ok(arr(t.split(sep.as_str()).map(s).collect()));
    }
    let re = regex(&sep, "")?; let mut out = Vec::new(); let mut last = 0usize;
    if t.is_empty() { return Ok(arr(if re.find("").is_some() { vec![] } else { vec![s("")] })); }
    for m in re.find_iter(&t) { let r = m.range(); if r.end == r.start && (r.start == 0 || r.start >= t.len()) { continue; } out.push(s(&t[last..r.start])); for g in 1..m.captures.len() + 1 { out.push(m.group(g).map(|x| s(&t[x])).unwrap_or(V::Undef)); } last = r.end; }
    out.push(s(&t[last..])); Ok(arr(out))
}
/// The writer proves the pattern and replacement are literals in the BPMN expression.
pub fn replace_literal(value: &V, needle: &str, replacement: &str) -> R {
    let V::Str(text) = value else { return text_of(value, "replace").map(|v| s(&v)); };
    if !text.contains(needle) { return Ok(value.clone()); }
    Ok(s(&text.replace(needle, replacement)))
}
/// regex replace(text, pattern, replacement): text.replace(/pattern/gu, replacement) with $&, $1 ... $<name>, $$
pub fn regex_replace(a: &V, p: &V, r: &V) -> R {
    let t = text_of(a, "replace")?; let re = regex(&to_str(p)?, "gu")?; let rep = to_str(r)?;
    let mut out = String::new(); let mut last = 0usize;
    for m in re.find_iter(&t) {
        let rg = m.range(); out.push_str(&t[last..rg.start]);
        let rb = rep.as_bytes(); let mut i = 0;
        while i < rb.len() {
            if rb[i] == b'$' && i + 1 < rb.len() {
                let c = rb[i + 1];
                if c == b'$' { out.push('$'); i += 2; continue; }
                if c == b'&' { out.push_str(&t[rg.clone()]); i += 2; continue; }
                if c == b'`' { out.push_str(&t[..rg.start]); i += 2; continue; }
                if c == b'\'' { out.push_str(&t[rg.end..]); i += 2; continue; }
                if c.is_ascii_digit() {
                    let groups = m.captures.len();
                    let two = if i + 2 < rb.len() && rb[i + 2].is_ascii_digit() { Some(((c - b'0') * 10 + (rb[i + 2] - b'0')) as usize) } else { None };
                    let (g, w) = match two { Some(g) if g >= 1 && g <= groups => (g, 3), _ => ((c - b'0') as usize, 2) };
                    if g >= 1 && g <= groups { if let Some(x) = m.group(g) { out.push_str(&t[x]); } i += w; continue; }
                }
            }
            let ch = rep[i..].chars().next().unwrap(); out.push(ch); i += ch.len_utf8();
        }
        last = rg.end;
    }
    out.push_str(&t[last..]); Ok(s(&out))
}
pub fn regex_match(a: &V, p: &V) -> R { let t = to_str(a)?; Ok(V::Bool(regex(&to_str(p)?, "u")?.find(&t).is_some())) }
pub fn append(a: &V, rest: &[V]) -> R { let mut xs = match a { V::Arr(xs) => xs.borrow().clone(), V::Undef | V::Null => vec![], x => vec![x.clone()] }; xs.extend(rest.iter().cloned()); Ok(arr(xs)) }
/// string join(list, separator?) = list.join(separator ?? ""): a list joined here, anything else by its own join (an Immutable collection, an object with a join method), as run.mjs calls it
pub fn string_join(a: &V, d: &V) -> R {
    let sep = match d { V::Undef | V::Null => String::new(), _ => to_str(d)? };
    match a { V::Arr(xs) => { let mut out = Vec::new(); for x in xs.borrow().iter() { out.push(match x { V::Undef | V::Null => String::new(), _ => to_str(x)? }); } Ok(s(&out.join(&sep))) } _ => method_call(a, &s("join"), &[match d { V::Undef | V::Null => s(""), _ => d.clone() }], false, false, "join") }
}
pub fn not(a: &V) -> V { V::Bool(!truthy(a)) }

thread_local! { pub static TRACE: std::cell::Cell<bool> = std::cell::Cell::new(false); }
/// a call of an exported process from inside the library: when the host records calls (its recorder is on), the call
/// goes through the host so it is recorded as the original's inner calls are (the host may hand back the arguments
/// with callbacks wrapped, so their calls are recorded too); otherwise a plain call
#[inline]
pub fn traced(pid: &str, args: &[V], f: ProcFn) -> R {
    if !TRACE.with(|t| t.get()) { return f(&[], args); }
    match crate::bridge::trace_begin(pid, args) {
        None => f(&[], args),
        Some((token, given)) => { let r = f(&[], &given); crate::bridge::trace_end(token, &r); r }
    }
}

/// calling a function value (fn.call): a process of the model, a host callback, a native closure
#[inline]
pub fn call(f: &V, args: &[V]) -> R {
    match f {
        V::Func(fv) => match &**fv {
            Func::Proc { f, bound, method: true, .. } => { let mut a = vec![V::Undef]; a.extend(args.iter().cloned()); f(bound, &a) }
            Func::Proc { f, bound, pid: Some(pid), .. } if bound.is_empty() => traced(pid, args, *f),
            Func::Proc { f, bound, .. } => f(bound, args),
            Func::Native(g) => g(args),
            Func::Host(h) => crate::bridge::host_call(*h, args),
            Func::Builtin(name) => call_builtin(name, args),
        },
        // a class value called: a class compiled to a plain function runs its constructor (List(...) without new)
        V::Obj(o) if o.borrow().class_of.is_some() => { let c = o.borrow().class_of.clone().unwrap(); if c.callable { class_new(c, args) } else { Err(type_error(&format!("Class constructor {} cannot be invoked without 'new'", c.name))) } }
        // a record type (Record({...})) called without new makes a record, as immutable-js's factory does
        V::Host(_) if crate::adapters::immutable::record_type_of(f).is_some() => crate::adapters::immutable::new_record(&crate::adapters::immutable::record_type_of(f).unwrap(), &arg(args, 0)),
        _ => Err(type_error(&format!("{} is not a function", to_str(f).unwrap_or_default()))),
    }
}
fn call_builtin(name: &str, args: &[V]) -> R { Err(type_error(&format!("{} is not callable as a value yet", name))) }

/// Array.prototype.map(fn): fn(item, index, array)
pub fn array_map(xs: &V, f: &V) -> R {
    let items = match xs { V::Arr(a) => a.borrow().clone(), _ => return Err(type_error("map is not a function")) };
    let mut out = Vec::with_capacity(items.len());
    for (i, x) in items.iter().enumerate() { out.push(call(f, &[x.clone(), n(i as f64), xs.clone()])?); }
    Ok(arr(out))
}

// ---- more of the vocabulary's functions (json-schema thread), each as the plain JavaScript writer spells it --------
/// has own(value, key): Object.hasOwn(value, key), a TypeError on null or undefined
pub fn has_own(v: &V, k: &V) -> R {
    let key = match v { V::Undef | V::Null => return Err(type_error("Cannot convert undefined or null to object")), _ => key_of(k)? };
    Ok(V::Bool(match v {
        V::Obj(o) => o.borrow().keys.iter().any(|x| **x == *key) || o.borrow().getters.iter().any(|(x, _, _)| *x == key),
        V::Arr(xs) => key == "length" || (is_index_key(&key) && key.parse::<usize>().map(|i| i < xs.borrow().len()).unwrap_or(false)),
        V::Str(t) => key == "length" || (is_index_key(&key) && key.parse::<usize>().map(|i| i < len16(t)).unwrap_or(false)),
        V::Func(_) => key == "name" || key == "length",
        _ => false,
    }))
}
/// concatenate(lists...): the lists' items in order, null unless every argument is a list
/// [...a, x, y] with the items written in the code: a's items, then these (no list made for them alone)
pub fn concat_then(lists: &[V], tail: Vec<V>) -> V {
    let room = tail.len() + lists.iter().map(|l| if let V::Arr(xs) = l { xs.borrow().len() } else { 0 }).sum::<usize>();
    let mut out = Vec::with_capacity(room);
    for l in lists { match l { V::Arr(xs) => out.extend(xs.borrow().iter().cloned()), _ => return V::Null } }
    out.extend(tail);
    arr(out)
}
pub fn concatenate(lists: &[V]) -> V {
    let mut out = Vec::with_capacity(lists.iter().map(|l| if let V::Arr(xs) = l { xs.borrow().len() } else { 0 }).sum());
    for l in lists { match l { V::Arr(xs) => out.extend(xs.borrow().iter().cloned()), _ => return V::Null } }
    arr(out)
}
/// destructure(value, key, text): the value an object pattern takes apart, V8's TypeError on null or undefined
pub fn destructure(v: &V, key: &V, text: &V) -> R {
    if !matches!(v, V::Undef | V::Null) { return Ok(v.clone()); }
    let what = if matches!(v, V::Undef) { "undefined" } else { "null" };
    let of = match text { V::Undef | V::Null => what.to_string(), t => to_str(t)? };
    let k = match key { V::Undef | V::Null => String::new(), k => to_str(k)? };
    Err(type_error(&if k.is_empty() { format!("Cannot destructure '{}' as it is {}.", of, what) } else { format!("Cannot destructure property '{}' of '{}' as it is {}.", k, of, what) }))
}
/// increment(value): a number or BigInt with one added, of the same kind
pub fn increment(v: &V) -> R { if let Some(r) = crate::adapters::js::bigint_op("add", v, &crate::adapters::js::bigint_from_i64(1)) { if crate::adapters::js::is_bigint(v) { return r; } } Ok(n(to_num(v)? + 1.0)) }
/// JSON.stringify as text comparison needs it (undefined, functions and symbols give None)
pub fn json_text(v: &V) -> Result<Option<String>, V> { Ok(match json_stringify(v, &V::Undef)? { V::Str(t) => Some(t.to_string()), _ => None }) }
/// has item(list, item): whether an item of the list equals the item as JSON text
pub fn has_item(xs: &V, x: &V) -> R {
    let k = json_text(x)?;
    let items = match xs { V::Arr(a) => a.borrow().clone(), V::Undef | V::Null => vec![], _ => return Err(type_error("(xs || []).some is not a function")) };
    for y in &items { if json_text(y)? == k { return Ok(V::Bool(true)); } }
    Ok(V::Bool(false))
}
/// merge maps(maps): {...a, ...b}: later maps win, null adds nothing, a text its characters and a list its items by index
pub fn merge_maps(ms: &V) -> R {
    match ms { V::Arr(a) => { let items = a.borrow().clone(); merge_list(&items) } V::Undef | V::Null => merge_list(&[]), x => merge_list(&crate::adapters::immutable::values(x).unwrap_or_default()) }
}
/// merge maps of a list the writer spelled out ({...a, b: 1}): its items read where they are
pub fn merge_list(items: &[V]) -> R { merge_room(items, 0) }
/// {...a, k: v} with the keys written in the code: a's entries, then these (no object made for them alone)
pub fn merge_then(items: &[V], tail: Vec<(&'static str, V)>) -> R {
    let r = merge_room(items, tail.len())?;
    if let V::Obj(o) = &r { let mut o = o.borrow_mut(); for (k, v) in tail { o.set_key(&lit_key(k), v); } }
    Ok(r)
}
fn merge_room(items: &[V], more: usize) -> R {
    let mut o = Obj::default();
    // {...p, k: v}: one plain object's keys and values copied as they stand (they hold no key twice, in order already)
    if let [V::Obj(src)] = items {
        let src = src.borrow();
        if src.class.is_none() {
            o.keys.reserve_exact(src.keys.len() + more); o.vals.reserve_exact(src.keys.len() + more);
            o.keys.extend(src.keys.iter().cloned()); o.vals.extend(src.vals.iter().cloned());
            return Ok(V::Obj(Rc::new(RefCell::new(o))));
        }
    }
    // room for every key at once (a key given twice leaves a little over)
    let room: usize = more + items.iter().map(|m| match m { V::Obj(x) => x.borrow().keys.len(), V::Arr(x) => x.borrow().len(), _ => 0 }).sum::<usize>();
    o.keys.reserve_exact(room); o.vals.reserve_exact(room);
    for m in items {
        match m {
            V::Undef | V::Null | V::Bool(_) | V::Num(_) | V::Func(_) => {}
            V::Str(t) => for (i, c) in u16s(t).iter().enumerate() { o.set(&i.to_string(), s(&from_u16(&[*c]))); },
            V::Arr(xs) => for (i, x) in xs.borrow().iter().enumerate() { o.set(&i.to_string(), x.clone()); },
            V::Obj(src) => { let src = src.borrow(); for (k, x) in src.keys.iter().zip(&src.vals) { if src.class.is_some() && &**k == "message" { continue; } o.set_key(k, x.clone()); } }
            // a live JavaScript object (props React froze, a class instance of the caller's) spreads its own entries
            V::Host(_) if crate::adapters::js::js_ref_of(m).is_some() => for (k, x) in crate::adapters::js::ref_entries(m).unwrap()? { o.set(&k, x); },
            // an adapter's value spreads its own fields, which no translated library reads: nothing
            V::Host(_) => {}
        }
    }
    Ok(V::Obj(Rc::new(RefCell::new(o))))
}
/// string of(value): String(value)
pub fn string_of(v: &V) -> R { Ok(s(&to_str(v)?)) }
const OBJECT_PROTO: &[&str] = &["constructor", "hasOwnProperty", "isPrototypeOf", "propertyIsEnumerable", "toLocaleString", "toString", "valueOf", "__proto__", "__defineGetter__", "__defineSetter__", "__lookupGetter__", "__lookupSetter__"];
/// has property(value, key): key in value (the prototype chain too), a TypeError on a value that is no object
pub fn has_property(v: &V, k: &V) -> R {
    match v {
        V::Obj(_) | V::Arr(_) | V::Func(_) | V::Host(_) => {}
        _ => return Err(type_error(&format!("Cannot use 'in' operator to search for '{}' in {}", to_str(k)?, to_str(v)?))),
    }
    let key = key_of(k)?;
    // the host's own values answer for themselves
    if let V::Func(f) = v { if matches!(&**f, Func::Host(_)) { return crate::bridge::host_global("__fn.has", &[v.clone(), s(&key)]); } }
    if let Some(r) = crate::adapters::js::js_ref_of(v) { return crate::bridge::host_global("__ref.has", &[n(r as f64), s(&key)]); }
    if matches!(has_own(v, k)?, V::Bool(true)) || OBJECT_PROTO.contains(&&*key) { return Ok(V::Bool(true)); }
    Ok(V::Bool(match v {
        V::Arr(_) => is_array_method(&key),
        V::Obj(o) => o.borrow().class.is_some() && (key == "name" || key == "message" || key == "stack"),
        V::Func(_) => ["apply", "bind", "call"].contains(&&*key),
        V::Host(_) => match crate::adapters::immutable::has_member(v, &key) { Some(b) => b, None => key == "size" || !matches!(read(v, k)?, V::Undef) },
        _ => false,
    }))
}
/// remainder(a, b): JavaScript's % (the sign follows a), BigInts too
pub fn remainder(a: &V, b: &V) -> R {
    if let Some(r) = crate::adapters::js::bigint_op("rem", a, b) { return r; }
    Ok(n(to_num(a)? % to_num(b)?))
}
/// a JavaScript bitwise operator on two numbers: ToInt32 of each side (ToUint32 for >>>'s left), the count mod 32;
/// BigInts go to the js adapter when it has the operator, else a TypeError as mixing would give
pub fn bitwise(op: &str, a: &V, b: &V) -> R {
    if let Some(r) = crate::adapters::js::bigint_op(op, a, b) { return r; }
    fn int32(x: f64) -> i32 { if !x.is_finite() { return 0; } let m = x.trunc().rem_euclid(4294967296.0); (m as u64 as u32) as i32 }
    let x = to_num(a)?;
    let y = if op == "~" { 0.0 } else { to_num(b)? };
    let (i, j) = (int32(x), int32(y));
    let c = (j as u32) & 31;
    Ok(n(match op {
        "&" => (i & j) as f64, "|" => (i | j) as f64, "^" => (i ^ j) as f64, "~" => (!i) as f64,
        "<<" => i.wrapping_shl(c) as f64, ">>" => (i >> c) as f64, ">>>" => ((i as u32) >> c) as f64,
        _ => return Err(type_error(&format!("no bitwise operator {}", op))),
    }))
}
/// keys of(value): Object.keys(value), a TypeError on null or undefined
pub fn keys_of(v: &V) -> R { crate::adapters::js::port("Object.keys", &[v.clone()]).unwrap() }
/// keys in(value): the keys for...in visits (own enumerable, in order); none for null or undefined
pub fn keys_in(v: &V) -> R {
    Ok(arr(match v {
        V::Obj(o) => { let o = o.borrow(); o.keys.iter().filter(|k| !(o.class.is_some() && &***k == "message") && !k.starts_with(crate::adapters::js::SYM_KEY)).map(|k| s(k)).collect() }
        V::Arr(xs) => (0..xs.borrow().len()).map(|i| s(&i.to_string())).collect(),
        V::Str(t) => (0..len16(t)).map(|i| s(&i.to_string())).collect(),
        // an Immutable.js value: its own fields and its prototypes' enumerable members, as the original's for...in visits
        V::Host(_) if crate::adapters::immutable::kind_of(v).is_some() => crate::adapters::imm_for_in::keys(crate::adapters::immutable::kind_of(v).unwrap().name()).unwrap_or(&[]).iter().map(|k| s(k)).collect(),
        V::Host(_) if crate::adapters::js::js_ref_of(v).is_some() => crate::adapters::js::ref_entries(v).unwrap()?.into_iter().map(|(k, _)| s(&k)).collect(),
        _ => vec![],
    }))
}
/// matches(text, pattern, flags?): new RegExp(pattern, flags).test(String(text)), JavaScript's regular expressions
pub fn matches_re(t: &V, p: &V, f: &V) -> R {
    let flags = match f { V::Undef => String::new(), x => to_str(x)? };
    let pat = to_str(p)?;
    for c in flags.chars() { if !"dgimsuvy".contains(c) || flags.matches(c).count() > 1 { return Err(error("SyntaxError", &format!("Invalid flags supplied to RegExp constructor '{}'", flags))); } }
    // a fresh RegExp's test starts at lastIndex 0: g changes nothing, y anchors the match at the start
    let sticky = flags.contains('y');
    let kept: String = flags.chars().filter(|c| "imsuv".contains(*c)).collect();
    let re = regex(&pat, &kept)?;
    let text = to_str(t)?;
    Ok(V::Bool(match re.find(&text) { Some(m) => !sticky || m.range().start == 0, None => false }))
}
/// to numeric(value): ToNumeric, as ++ and -- read their operand: a BigInt kept, anything else a number
pub fn to_numeric(v: &V) -> R { let p = prim(v)?; if crate::adapters::js::is_bigint(&p) { return Ok(p); } Ok(n(to_num(&p)?)) }
thread_local! { static APP: V = V::Obj(Rc::new(RefCell::new(Obj::default()))); }
/// the model's app map: the library's module state, one object for the whole library
pub fn app_state() -> V { APP.with(|a| a.clone()) }
fn is_app(o: &Rc<RefCell<Obj>>) -> bool { APP.with(|a| matches!(a, V::Obj(x) if Rc::ptr_eq(x, o))) }
// module state a call not reused reads while it runs (while any such call is running): each value read, with what it
// holds when first read (a list, record, Map or Set can change in place), as the call's answer depends on it
thread_local! { static MODULE_READS: RefCell<(u32, Vec<(Rc<str>, V, u64)>)> = const { RefCell::new((0, Vec::new())) }; }
fn module_read(k: &V, x: &V) {
    let (active, known) = MODULE_READS.with(|m| { let m = m.borrow(); (m.0 > 0, matches!(k, V::Str(key) if m.1.iter().any(|(q, _, _)| q == key))) });
    if !active || known { return; }
    let V::Str(key) = k else { unsteady(); return };
    let Some(sig) = held_of(std::slice::from_ref(x)) else { unsteady(); return };
    MODULE_READS.with(|m| m.borrow_mut().1.push((key.clone(), x.clone(), sig)));
}
// the module state read is as it was: the same value, holding the same
fn module_same(reads: &[(Rc<str>, V, u64)]) -> bool {
    if reads.is_empty() { return true; }
    let now: Vec<Option<V>> = APP.with(|a| if let V::Obj(a) = a { let a = a.borrow(); reads.iter().map(|(k, _, _)| a.get(k)).collect() } else { vec![] });
    reads.iter().zip(now).all(|((_, x, sig), y)| y.is_some_and(|y| same_value(x, &y)) && held_of(std::slice::from_ref(x)) == Some(*sig))
}

// ---- objects, methods ---------------------------------------------------------------------------------------------
/// a class method read as a value (obj.m): called later with the instance as `this`
pub fn bound_method(f: ProcFn, this: V, name: &str) -> V { native(move |args| { let mut a = vec![this.clone()]; a.extend(args.iter().cloned()); f(&[], &a) }) }
pub fn own_key(v: &V, k: &str) -> bool {
    match v { V::Obj(o) => o.borrow().get(k).is_some(), V::Arr(xs) => k == "length" || (is_index_key(k) && k.parse::<usize>().map(|i| i < xs.borrow().len()).unwrap_or(false)), _ => false }
}
/// value.put: o[k] = x (a TypeError on null or undefined, as JavaScript's)
pub fn put(o: &V, k: &V, x: V) -> Result<(), V> {
    match o {
        V::Obj(ob) => {
            let key = key_of(k)?;
            // module state set: an effect a reused answer would skip
            if is_app(ob) { unsteady(); }
            // an accessor (own or on the prototype chain) set through its setter
            if let Some(set) = setter_of(o, &key) { return call_with_this(&set, o, &[x], "", &key).map(|_| ()); }
            ob.borrow_mut().set(&key, x); Ok(())
        }
        V::Arr(xs) => {
            let key = key_of(k)?;
            if key == "length" { let l = to_num(&x)?; xs.borrow_mut().resize(l as usize, V::Undef); return Ok(()); }
            if is_index_key(&key) { let i: usize = key.parse().unwrap(); let mut xs = xs.borrow_mut(); while xs.len() <= i { xs.push(V::Undef); } xs[i] = x; return Ok(()); }
            // a named property on a list (a tagged template's strings.raw): kept beside the list, by its address
            drop(xs); set_arr_prop(o, &key, x); Ok(())
        }
        V::Undef | V::Null => Err(type_error(&format!("Cannot set properties of {} (setting '{}')", if matches!(o, V::Undef) { "undefined" } else { "null" }, shown_key(k)))),
        V::Host(_) => crate::adapters::host_put(o, &key_of(k)?, x),
        // a host function's property is written there, so the host's own code sees it (Component.muiName = ...)
        V::Func(f) if matches!(&**f, Func::Host(_)) => crate::bridge::host_global("__fn.set", &[o.clone(), s(&key_of(k)?), x]).map(|_| ()),
        V::Func(f) => { let key = key_of(k)?; let a = Rc::as_ptr(f) as *const u8 as usize; FN_PROPS.with(|m| { let mut m = m.borrow_mut(); let e = m.entry(a).or_insert_with(|| (o.clone(), Obj::default())); e.1.set(&key, x); }); Ok(()) }
        // a primitive: strict code (modules, classes: library code) throws where non-strict code would drop the write
        V::Str(t) => Err(type_error(&format!("Cannot create property '{}' on string '{}'", shown_key(k), t))),
        V::Num(_) | V::Bool(_) => Err(type_error(&format!("Cannot create property '{}' on {} '{}'", shown_key(k), if matches!(o, V::Num(_)) { "number" } else { "boolean" }, to_str(o)?))),
    }
}
fn not_fn(text: &str, name: &str) -> V { type_error(&format!("{} is not a function", if text.is_empty() { name.to_string() } else { text.to_string() })) }
/// method.call: value.name(...args), with `?.` on the value (link) or on the call (call) where the original had it
pub fn method_call(v: &V, name: &V, args: &[V], link: bool, opt_call: bool, text: &str) -> R {
    if link && matches!(v, V::Undef | V::Null) { return Ok(V::Undef); }
    let key = key_of(name)?;
    if let V::Obj(o) = v {
        let (own, proto) = { let ob = o.borrow(); (ob.get(&key), ob.proto.clone()) };
        if let Some(f) = own { if matches!(f, V::Undef | V::Null) && opt_call { return Ok(V::Undef); } return call_with_this(&f, v, args, text, &key); }
        if let Some(c) = proto { if let Some(f) = c.method(&key) { let mut a = vec![v.clone()]; a.extend(args.iter().cloned()); return f(&[], &a); } }
        if o.borrow().class.is_some() && key == "toString" && find_member(v, &key)?.map_or(true, |f| matches!(&f, V::Func(x) if matches!(&**x, Func::Builtin(_)))) { return Ok(s(&to_str(v)?)); }
        if let Some(f) = find_member(v, &key)? { if !(matches!(f, V::Undef | V::Null) && opt_call) { return call_with_this(&f, v, args, text, &key); } }
        if key == "hasOwnProperty" { return Ok(V::Bool(own_key(v, &key_of(&arg(args, 0))?))); }
        if opt_call { return Ok(V::Undef); }
        return Err(not_fn(text, &key));
    }
    match v {
        V::Undef | V::Null => Err(type_error(&format!("Cannot read properties of {} (reading '{}')", if matches!(v, V::Undef) { "undefined" } else { "null" }, key))),
        // an item or a named property holding a function (fs[0](), xs.custom()): called with the list as this
        V::Arr(_) if !is_array_method(&key) => match read(v, name)? { f @ V::Func(_) => call_with_this(&f, v, args, text, &key), V::Undef | V::Null if opt_call => Ok(V::Undef), _ => Err(not_fn(text, &key)) },
        V::Arr(_) => array_method(v, &key, args, text),
        V::Str(t) => string_method(t, &key, args, text),
        V::Num(x) if key == "toString" => num_to_radix(*x, &arg(args, 0)),
        V::Num(x) if key == "toFixed" => to_fixed(*x, &arg(args, 0)),
        V::Num(x) if key == "toPrecision" => to_precision(*x, &arg(args, 0)),
        V::Num(x) if key == "toExponential" => to_exponential(*x, &arg(args, 0)),
        V::Num(x) if key == "valueOf" => Ok(n(*x)),
        V::Num(x) if key == "toLocaleString" => Ok(s(&num_text(*x))),
        V::Host(_) => crate::adapters::host_method(v, &key, args, text),
        V::Func(_) if key == "call" => { let rest = if args.is_empty() { vec![] } else { args[1..].to_vec() }; call_with_this(v, &arg(args, 0), &rest, text, &key) }
        V::Func(_) if key == "apply" => call_with_this(v, &arg(args, 0), &spread(&arg(args, 1)), text, &key),
        // f.bind(this, ...a): a function calling f with that this and those arguments first (a host function keeps its
        // this, as performance.now.bind(performance) needs)
        // a host function's own method (Date.now, Promise.resolve ...): called by the host on that function
        V::Func(fv) if matches!(&**fv, Func::Host(_)) && !["call", "apply", "bind"].contains(&&*key) => { let mut a = vec![v.clone(), s(&key)]; a.extend(args.iter().cloned()); crate::bridge::host_global("__fn.method", &a) }
        V::Func(_) if key == "bind" => {
            let (f, this, first) = (v.clone(), arg(args, 0), if args.is_empty() { vec![] } else { args[1..].to_vec() });
            Ok(V::Func(Rc::new(Func::Native(Rc::new(move |rest: &[V]| { let mut a = first.clone(); a.extend(rest.iter().cloned()); call_with_this(&f, &this, &a, "bound function", "bind") })))))
        }
        // a function's own property (Object.getOwnPropertySymbols, a static set on a plain function)
        V::Func(_) => match member(v, &s(&key))? { f @ V::Func(_) => call_with_this(&f, v, args, text, &key), f @ V::Obj(_) if matches!(&f, V::Obj(o) if o.borrow().class_of.is_some()) => call_with_this(&f, v, args, text, &key), _ if opt_call => Ok(V::Undef), _ => Err(not_fn(text, &key)) },
        _ => if opt_call { Ok(V::Undef) } else { Err(not_fn(text, &key)) },
    }
}
fn call_with_this(f: &V, this: &V, args: &[V], text: &str, key: &str) -> R {
    match f {
        V::Func(fv) => match &**fv {
            Func::Proc { f, bound, method: true, .. } => { let mut a = vec![this.clone()]; a.extend(args.iter().cloned()); f(bound, &a) }
            // a host function called on a receiver: called there with that this (performance.now needs its performance)
            Func::Host(_) if !matches!(this, V::Undef) => { let mut a = vec![f.clone(), this.clone()]; a.extend(args.iter().cloned()); crate::bridge::host_global("__fn.call", &a) }
            // a built-in method read as a value, called on a receiver (Object.prototype.toString.call(x), xs.map read off)
            Func::Builtin(name) => builtin_on(name, this, args),
            _ => call(f, args)
        },
        V::Obj(o) if o.borrow().class_of.is_some() => call(f, args),
        _ => Err(not_fn(text, key)),
    }
}
/// a built-in method on a receiver: Object.prototype's own (toString, hasOwnProperty ...), Function.prototype's
/// (call, apply, bind), else the receiver's method of that name (Array.prototype.map on an array)
pub fn builtin_on(name: &str, this: &V, args: &[V]) -> R {
    let key = name.rsplit('.').next().unwrap_or(name);
    match name {
        "Object.prototype.hasOwnProperty" | "Object.prototype.propertyIsEnumerable" => has_own(this, &arg(args, 0)),
        "Object.prototype.isPrototypeOf" => Ok(V::Bool(matches!(this, V::Obj(_)) && in_chain(&arg(args, 0), this))),
        "Object.prototype.valueOf" => Ok(this.clone()),
        "Object.prototype.toLocaleString" => Ok(s(&to_str(this)?)),
        "Object.prototype.toString" => Ok(s(&object_tag(this))),
        // an Array method on something array-like (Array.prototype.map.call("ab", f), on {length, 0: ...}): on its items
        // as a list, as the generic algorithms read them through length and indexes
        _ if name.starts_with("Array.prototype.") && !matches!(this, V::Arr(_)) && !matches!(this, V::Undef | V::Null) => {
            let len = to_num(&read(this, &s("length"))?)?; let len = if len.is_nan() || len < 0.0 { 0 } else { len.min(4294967295.0) as usize };
            let mut items = Vec::with_capacity(len); for i in 0..len { items.push(read(this, &n(i as f64))?); }
            method_call(&arr(items), &s(key), args, false, false, name)
        }
        _ => method_call(this, &s(key), args, false, false, name),
    }
}
/// Object.prototype.toString's "[object Tag]"
pub fn object_tag(v: &V) -> String {
    match v {
        V::Undef => "[object Undefined]".into(), V::Null => "[object Null]".into(),
        V::Bool(_) => "[object Boolean]".into(), V::Num(_) => "[object Number]".into(), V::Str(_) => "[object String]".into(),
        V::Arr(_) => "[object Array]".into(), V::Func(_) => "[object Function]".into(),
        V::Obj(o) if o.borrow().class_of.is_some() => "[object Function]".into(),
        V::Obj(o) if o.borrow().class.is_some() => "[object Error]".into(),
        V::Obj(_) => match find_member(v, "\u{0}sym:Symbol.toStringTag") { Ok(Some(V::Str(t))) => format!("[object {}]", t), _ => "[object Object]".into() },
        V::Host(_) => match crate::adapters::js::text_of(v) { Some(t) if t.starts_with("[object ") => t, _ => if crate::adapters::js::is_bigint(v) { "[object BigInt]".into() } else { "[object Object]".into() } },
    }
}
fn rel_index(x: &V, len: usize, dflt: f64) -> Result<usize, V> { let l = len as f64; let x = match x { V::Undef => dflt, _ => { let v = to_num(x)?; if v.is_nan() { 0.0 } else { v.trunc() } } }; Ok((if x < 0.0 { (l + x).max(0.0) } else { x.min(l) }) as usize) }
/// Array.prototype methods
pub fn array_method(v: &V, key: &str, args: &[V], text: &str) -> R {
    let xs = match v { V::Arr(xs) => xs.clone(), _ => unreachable!() };
    let a = |i| arg(args, i);
    let items = || xs.borrow().clone();
    let cb = |f: &V, x: &V, i: usize| call(f, &[x.clone(), n(i as f64), v.clone()]);
    match key {
        "push" => { let mut b = xs.borrow_mut(); b.extend(args.iter().cloned()); Ok(n(b.len() as f64)) }
        "pop" => Ok(xs.borrow_mut().pop().unwrap_or(V::Undef)),
        "shift" => { let mut b = xs.borrow_mut(); Ok(if b.is_empty() { V::Undef } else { b.remove(0) }) }
        "unshift" => { let mut b = xs.borrow_mut(); for (i, x) in args.iter().enumerate() { b.insert(i, x.clone()); } Ok(n(b.len() as f64)) }
        "indexOf" => { let b = xs.borrow(); let st = rel_index(&a(1), b.len(), 0.0)?; Ok(n(b.iter().enumerate().skip(st).find(|(_, x)| strict_eq(x, &a(0))).map(|(i, _)| i as f64).unwrap_or(-1.0))) }
        "lastIndexOf" => { let b = xs.borrow(); Ok(n(b.iter().rposition(|x| strict_eq(x, &a(0))).map(|i| i as f64).unwrap_or(-1.0))) }
        "includes" => Ok(V::Bool(xs.borrow().iter().any(|x| same_value_zero(x, &a(0))))),
        "slice" => { let b = xs.borrow(); let st = rel_index(&a(0), b.len(), 0.0)?; let en = rel_index(&a(1), b.len(), b.len() as f64)?; Ok(arr(if st < en { b[st..en].to_vec() } else { vec![] })) }
        "splice" => { let mut b = xs.borrow_mut(); let st = rel_index(&a(0), b.len(), 0.0)?; let del = if args.len() < 2 { b.len() - st } else { (to_num(&a(1))?.max(0.0) as usize).min(b.len() - st) }; let out: Vec<V> = b.splice(st..st + del, args.iter().skip(2).cloned()).collect(); Ok(arr(out)) }
        "reverse" => { xs.borrow_mut().reverse(); Ok(v.clone()) }
        "fill" => { let mut b = xs.borrow_mut(); let st = rel_index(&a(1), b.len(), 0.0)?; let en = rel_index(&a(2), b.len(), b.len() as f64)?; for i in st..en.max(st) { b[i] = a(0); } drop(b); Ok(v.clone()) }
        "concat" => { let mut out = items(); for x in args { match x { V::Arr(ys) => out.extend(ys.borrow().iter().cloned()), _ => out.push(x.clone()) } } Ok(arr(out)) }
        "join" => string_join(v, &match a(0) { V::Undef => s(","), x => x }),
        "map" => array_map(v, &a(0)),
        "forEach" => { for (i, x) in items().iter().enumerate() { cb(&a(0), x, i)?; } Ok(V::Undef) }
        "filter" => { let mut out = vec![]; for (i, x) in items().iter().enumerate() { if truthy(&cb(&a(0), x, i)?) { out.push(x.clone()); } } Ok(arr(out)) }
        "some" => { for (i, x) in items().iter().enumerate() { if truthy(&cb(&a(0), x, i)?) { return Ok(V::Bool(true)); } } Ok(V::Bool(false)) }
        "every" => { for (i, x) in items().iter().enumerate() { if !truthy(&cb(&a(0), x, i)?) { return Ok(V::Bool(false)); } } Ok(V::Bool(true)) }
        "find" => { for (i, x) in items().iter().enumerate() { if truthy(&cb(&a(0), x, i)?) { return Ok(x.clone()); } } Ok(V::Undef) }
        "findIndex" => { for (i, x) in items().iter().enumerate() { if truthy(&cb(&a(0), x, i)?) { return Ok(n(i as f64)); } } Ok(n(-1.0)) }
        "reduce" => { let it = items(); let mut i0 = 0; let mut acc = if args.len() >= 2 { a(1) } else { if it.is_empty() { return Err(type_error("Reduce of empty array with no initial value")); } i0 = 1; it[0].clone() }; for (i, x) in it.iter().enumerate().skip(i0) { acc = call(&a(0), &[acc, x.clone(), n(i as f64), v.clone()])?; } Ok(acc) }
        "fill" => { let len = xs.borrow().len(); let st = rel_index(&a(1), len, 0.0)?; let en = rel_index(&a(2), len, len as f64)?; let mut b = xs.borrow_mut(); for x in b.iter_mut().take(en).skip(st) { *x = a(0); } drop(b); Ok(v.clone()) }
        "flatMap" => { let mut out = vec![]; for (i, x) in items().iter().enumerate() { match cb(&a(0), x, i)? { V::Arr(ys) => out.extend(ys.borrow().iter().cloned()), y => out.push(y) } } Ok(arr(out)) }
        "reduceRight" => { let it = items(); let mut acc = if args.len() >= 2 { a(1) } else { match it.last() { Some(x) => x.clone(), None => return Err(type_error("Reduce of empty array with no initial value")) } }; let skip = if args.len() >= 2 { 0 } else { 1 }; for (i, x) in it.iter().enumerate().rev().skip(skip) { acc = call(&a(0), &[acc, x.clone(), n(i as f64), v.clone()])?; } Ok(acc) }
        "flat" => { let mut out = vec![]; for x in items() { match &x { V::Arr(ys) => out.extend(ys.borrow().iter().cloned()), _ => out.push(x) } } Ok(arr(out)) }
        "at" => { let b = xs.borrow(); let i = to_num(&a(0))?.trunc(); let i = if i < 0.0 { b.len() as f64 + i } else { i }; Ok(if i >= 0.0 && (i as usize) < b.len() { b[i as usize].clone() } else { V::Undef }) }
        "sort" => {
            let it = items(); let cmp = a(0); let mut err = None;
            let mut idx: Vec<usize> = (0..it.len()).collect();
            stable_sort_by(&mut idx, |&i, &j| { if err.is_some() { return std::cmp::Ordering::Equal; } let (x, y) = (&it[i], &it[j]);
                use std::cmp::Ordering::*;
                if matches!(x, V::Undef) || matches!(y, V::Undef) { return match (matches!(x, V::Undef), matches!(y, V::Undef)) { (true, true) => Equal, (true, false) => Greater, _ => Less }; }
                let r = if matches!(cmp, V::Undef) { (|| -> Result<std::cmp::Ordering, V> { Ok(u16s(&to_str(x)?).cmp(&u16s(&to_str(y)?))) })() } else { call(&cmp, &[x.clone(), y.clone()]).and_then(|r| to_num(&r)).map(|r| if r > 0.0 { Greater } else if r < 0.0 { Less } else { Equal }) };
                match r { Ok(o) => o, Err(e) => { err = Some(e); Equal } } });
            if let Some(e) = err { return Err(e); }
            *xs.borrow_mut() = idx.into_iter().map(|i| it[i].clone()).collect(); Ok(v.clone())
        }
        "keys" => Ok(crate::adapters::js::iterator_over((0..xs.borrow().len()).map(|i| n(i as f64)).collect())),
        "values" => Ok(crate::adapters::js::iterator_over(items())),
        "entries" => Ok(crate::adapters::js::iterator_over(items().into_iter().enumerate().map(|(i, x)| arr(vec![n(i as f64), x])).collect())),
        "toString" => Ok(s(&to_str(v)?)),
        // ES2023's from-the-end searches and copying methods (the list itself unchanged)
        "findLast" | "findLastIndex" => {
            let f = a(0); if !matches!(f, V::Func(_)) { return Err(type_error(&format!("{} is not a function", shown_value(&f)))); }
            let it = items();
            for i in (0..it.len()).rev() { if truthy(&cb(&f, &it[i], i)?) { return Ok(if key == "findLast" { it[i].clone() } else { n(i as f64) }); } }
            Ok(if key == "findLast" { V::Undef } else { n(-1.0) })
        }
        "toSorted" => {
            let f = a(0); if !matches!(f, V::Undef | V::Func(_)) { return Err(type_error(&format!("The comparison function must be either a function or undefined: {}", to_str(&f).unwrap_or_default()))); }
            let copy = arr(items()); array_method(&copy, "sort", args, text)
        }
        "toReversed" => { let mut it = items(); it.reverse(); Ok(arr(it)) }
        "toSpliced" => {
            let mut it = items(); let st = rel_index(&a(0), it.len(), 0.0)?;
            let del = match args.len() { 0 => 0, 1 => it.len() - st, _ => { let d = to_num(&a(1))?; (if d.is_nan() { 0.0 } else { d.trunc().max(0.0) }).min((it.len() - st) as f64) as usize } };
            it.splice(st..st + del, args.iter().skip(2).cloned()); Ok(arr(it))
        }
        "with" => {
            let mut it = items(); let r = to_num(&a(0))?; let r = if r.is_nan() { 0.0 } else { r.trunc() };
            let i = if r >= 0.0 { r } else { it.len() as f64 + r };
            if i < 0.0 || i >= it.len() as f64 { return Err(error("RangeError", &format!("Invalid index : {}", num_text(r)))); }
            it[i as usize] = a(1); Ok(arr(it))
        }
        _ => Err(not_fn(text, key)),
    }
}
/// a value as V8 names it in a TypeError ("number 3 is not a function", "#<Object>")
fn shown_value(v: &V) -> String {
    match v { V::Str(t) => format!("\"{}\"", t), V::Obj(_) => "#<Object>".into(), V::Arr(_) => to_str(v).unwrap_or_default(), V::Num(_) => format!("number {}", to_str(v).unwrap_or_default()), V::Bool(_) => format!("boolean {}", to_str(v).unwrap_or_default()), _ => to_str(v).unwrap_or_default() }
}
/// String.prototype methods
pub fn string_method(t: &str, key: &str, args: &[V], text: &str) -> R {
    let a = |i| arg(args, i);
    let u = || u16s(t);
    match key {
        "substring" => { let len = len16(t) as f64; let cl = |x: &V, d: f64| -> Result<f64, V> { Ok(match x { V::Undef => d, _ => { let v = to_num(x)?; if v.is_nan() { 0.0 } else { v.trunc().max(0.0).min(len) } } }) }; let (mut st, mut en) = (cl(&a(0), 0.0)?, cl(&a(1), len)?); if st > en { std::mem::swap(&mut st, &mut en); } Ok(s(&from_u16(&u()[st as usize..en as usize]))) }
        "slice" => Ok(s(&slice16(t, match a(0) { V::Undef => 0.0, x => to_num(&x)? }, match a(1) { V::Undef => None, x => Some(to_num(&x)?) }))),
        "indexOf" => { let h = u(); let nd = u16s(&to_str(&a(0))?); let st = match a(1) { V::Undef => 0, x => (to_num(&x)?.max(0.0) as usize).min(h.len()) }; Ok(n((st..=h.len().saturating_sub(nd.len())).find(|&i| h.len() >= nd.len() && h[i..i + nd.len()] == nd[..]).map(|i| i as f64).unwrap_or(-1.0))) }
        "lastIndexOf" => { let h = u(); let nd = u16s(&to_str(&a(0))?); Ok(n((0..=h.len().saturating_sub(nd.len())).rev().find(|&i| h.len() >= nd.len() && h[i..i + nd.len()] == nd[..]).map(|i| i as f64).unwrap_or(-1.0))) }
        "startsWith" => starts_with(&s(t), &a(0)), "endsWith" => ends_with(&s(t), &a(0)), "includes" => contains(&s(t), &a(0)),
        "toLowerCase" => Ok(s(&t.to_lowercase())), "toUpperCase" => Ok(s(&t.to_uppercase())),
        "trim" => Ok(s(t.trim())), "trimStart" => Ok(s(t.trim_start())), "trimEnd" => Ok(s(t.trim_end())),
        "split" => split(&s(t), &a(0)),
        "match" => crate::adapters::js::string_match(t, &a(0)),
        "charAt" => { let h = u(); let i = to_num(&a(0)).unwrap_or(0.0); Ok(s(&if i >= 0.0 && (i as usize) < h.len() { from_u16(&h[i as usize..i as usize + 1]) } else { String::new() })) }
        "charCodeAt" => { let h = u(); let i = match a(0) { V::Undef => 0.0, x => to_num(&x)? }; Ok(n(if i >= 0.0 && (i as usize) < h.len() { h[i as usize] as f64 } else { f64::NAN })) }
        "repeat" => Ok(s(&t.repeat(to_num(&a(0))?.max(0.0) as usize))),
        "padStart" | "padEnd" => { let w = to_num(&a(0))? as usize; let fill = match a(1) { V::Undef => " ".to_string(), x => to_str(&x)? }; let l = len16(t); if w <= l || fill.is_empty() { return Ok(s(t)); } let need = w - l; let pad: String = fill.chars().cycle().take(need).collect(); Ok(s(&if key == "padStart" { pad + t } else { t.to_string() + &pad })) }
        "localeCompare" => Ok(n(match locale_compare(t, &to_str(&a(0))?) { std::cmp::Ordering::Less => -1.0, std::cmp::Ordering::Equal => 0.0, _ => 1.0 })),
        "replace" | "replaceAll" => crate::adapters::js::string_replace(t, &a(0), &a(1), key == "replaceAll"),
        "toString" | "valueOf" => Ok(s(t)),
        "concat" => { let mut out = t.to_string(); for x in args { out.push_str(&to_str(x)?); } Ok(s(&out)) }
        "at" => { let h = u(); let r = to_num(&a(0))?; let r = if r.is_nan() { 0.0 } else { r.trunc() }; let i = if r >= 0.0 { r } else { h.len() as f64 + r }; Ok(if i >= 0.0 && i < h.len() as f64 { s(&from_u16(&h[i as usize..i as usize + 1])) } else { V::Undef }) }
        "codePointAt" => {
            let h = u(); let p = to_num(&a(0))?; let p = if p.is_nan() { 0.0 } else { p.trunc() };
            if p < 0.0 || p >= h.len() as f64 { return Ok(V::Undef); }
            let i = p as usize; let c = h[i];
            Ok(n(if (0xD800..0xDC00).contains(&c) && i + 1 < h.len() && (0xDC00..0xE000).contains(&h[i + 1]) { (((c as u32 - 0xD800) << 10) + (h[i + 1] as u32 - 0xDC00) + 0x10000) as f64 } else { c as f64 }))
        }
        "search" => crate::adapters::js::string_search(t, &a(0)),
        // Unicode normalization is the host's own (its tables are the engine's): asked of it, the form checked here
        "normalize" => {
            let f = match a(0) { V::Undef => "NFC".to_string(), x => to_str(&x)? };
            if !["NFC", "NFD", "NFKC", "NFKD"].contains(&f.as_str()) { return Err(error("RangeError", "The normalization form should be one of NFC, NFD, NFKC, NFKD.")); }
            if t.is_ascii() { return Ok(s(t)); }
            crate::bridge::host_global("__string.normalize", &[s(t), s(&f)])
        }
        _ => Err(not_fn(text, key)),
    }
}

/// JSON.stringify(value, replacer?, space?), as JavaScript writes it (toJSON first, undefined and functions left out)
pub fn json_stringify(v: &V, space: &V) -> R {
    let indent = match space { V::Num(x) => " ".repeat((*x).max(0.0).min(10.0) as usize), V::Str(t) => t.chars().take(10).collect(), _ => String::new() };
    // the objects being written, outermost first: (address, constructor name, the key that led into it)
    let mut seen: Vec<(usize, String, String)> = vec![];
    // V8's message for a cycle: where it starts, each step inside it (past three: the first two, ..., the last), and the
    // key that closes it
    fn circular(seen: &[(usize, String, String)], at: usize, key: &str) -> V {
        let mut m = format!("Converting circular structure to JSON\n    --> starting at object with constructor '{}'", seen[at].1);
        let inner = &seen[at + 1..];
        let line = |e: &(usize, String, String)| format!("\n    |     {} -> object with constructor '{}'", e.2, e.1);
        if inner.len() > 3 { m.push_str(&line(&inner[0])); m.push_str(&line(&inner[1])); m.push_str("\n    |     ..."); m.push_str(&line(&inner[inner.len() - 1])); } else { for e in inner { m.push_str(&line(e)); } }
        m.push_str(&format!("\n    --- {} closes the circle", key));
        type_error(&m)
    }
    fn quote(t: &str) -> String {
        let mut b = String::from("\"");
        let u: Vec<u16> = u16s(t); let mut i = 0;
        while i < u.len() {
            let c = u[i];
            match c {
                0x22 => b.push_str("\\\""), 0x5c => b.push_str("\\\\"), 0x08 => b.push_str("\\b"), 0x0c => b.push_str("\\f"), 0x0a => b.push_str("\\n"), 0x0d => b.push_str("\\r"), 0x09 => b.push_str("\\t"),
                c if c < 0x20 => b.push_str(&format!("\\u{:04x}", c)),
                c if (0xD800..0xDC00).contains(&c) && i + 1 < u.len() && (0xDC00..0xE000).contains(&u[i + 1]) => { b.push_str(&String::from_utf16_lossy(&u[i..i + 2])); i += 1; }
                c if (0xD800..0xE000).contains(&c) => b.push_str(&format!("\\u{:04x}", c)),
                c => b.push_str(&String::from_utf16_lossy(&[c])),
            }
            i += 1;
        }
        b.push('"'); b
    }
    fn go(v: &V, ind: &str, cur: &str, seen: &mut Vec<(usize, String, String)>, edge: &str) -> Result<Option<String>, V> {
        let mut v = v.clone();
        if crate::adapters::immutable::is_imm(&v) { v = crate::adapters::immutable::method(&v, "toJSON", &[], "")?; }
        else if let V::Obj(o) = &v { let f = o.borrow().get("toJSON"); if let Some(f @ V::Func(_)) = f { v = call_with_this(&f, &v, &[], "toJSON", "toJSON")?; } }
        let nl = if ind.is_empty() { String::new() } else { format!("\n{}{}", cur, ind) };
        let end = if ind.is_empty() { String::new() } else { format!("\n{}", cur) };
        let deeper = format!("{}{}", cur, ind);
        Ok(Some(match &v {
            V::Undef | V::Func(_) => return Ok(None),
            V::Null => "null".into(), V::Bool(b) => b.to_string(),
            V::Num(x) => if x.is_finite() { num_text(*x) } else { "null".into() },
            V::Str(t) => quote(t),
            V::Arr(xs) => {
                let p = Rc::as_ptr(xs) as usize; if let Some(i) = seen.iter().position(|e| e.0 == p) { return Err(circular(seen, i, edge)); } seen.push((p, "Array".into(), edge.to_string()));
                let mut parts = vec![]; for (i, x) in xs.borrow().iter().enumerate() { parts.push(go(x, ind, &deeper, seen, &format!("index {}", i))?.unwrap_or_else(|| "null".into())); }
                seen.pop();
                if parts.is_empty() { "[]".into() } else { format!("[{}{}{}]", nl, parts.join(&format!(",{}", nl)), end) }
            }
            V::Obj(o) => {
                let p = Rc::as_ptr(o) as usize; if let Some(i) = seen.iter().position(|e| e.0 == p) { return Err(circular(seen, i, edge)); }
                let ctor = { let ob = o.borrow(); ob.proto.as_ref().map(|c| c.name.to_string()).or_else(|| ob.class.clone()).unwrap_or_else(|| "Object".into()) };
                seen.push((p, ctor, edge.to_string()));
                let (keys, vals) = { let ob = o.borrow(); (ob.keys.clone(), ob.vals.clone()) };
                let mut parts = vec![];
                for (k, x) in keys.iter().zip(vals.iter()) { if k.starts_with(crate::adapters::js::SYM_KEY) { continue; } if let Some(t) = go(x, ind, &deeper, seen, &format!("property '{}'", k))? { parts.push(format!("{}:{}{}", quote(k), if ind.is_empty() { "" } else { " " }, t)); } }
                seen.pop();
                if parts.is_empty() { "{}".into() } else { format!("{{{}{}{}}}", nl, parts.join(&format!(",{}", nl)), end) }
            }
            V::Host(_) if crate::adapters::js::is_bigint(&v) => return Err(type_error("Do not know how to serialize a BigInt")),
            V::Host(_) => { match crate::adapters::js::host_json(&v) { Some(t) => t, None => "{}".into() } }
        }))
    }
    Ok(match go(v, &indent, "", &mut seen, "")? { Some(t) => s(&t), None => V::Undef })
}

/// encodeURIComponent: every character but letters, digits and -_.!~*'() as %XX of its UTF-8 bytes (URIError on a lone surrogate)
pub fn encode_uri_component(v: &V) -> R {
    let t = to_str(v)?;
    let mut out = String::new();
    for b in t.bytes() { if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) { out.push(b as char); } else { out.push_str(&format!("%{:02X}", b)); } }
    Ok(s(&out))
}

/// String.prototype.localeCompare as ICU's root collation orders text (what V8 uses with no locale): spaces and
/// punctuation first in ICU's order, then digits, then letters; letters compare without case first, and lower case
/// sorts before upper case only when the texts are otherwise equal. Non-ASCII letters compare by their lower case.
pub fn locale_compare(a: &str, b: &str) -> std::cmp::Ordering {
    const PUNCT: &str = " _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";
    fn primary(c: char) -> (u8, u32) {
        if let Some(i) = PUNCT.find(c) { return (0, i as u32); }
        if c.is_whitespace() { return (0, 0); }
        if c.is_ascii_digit() { return (1, c as u32); }
        if c.is_alphabetic() { return (2, c.to_lowercase().next().unwrap_or(c) as u32); }
        (0, 1000 + c as u32)
    }
    let (pa, pb): (Vec<_>, Vec<_>) = (a.chars().map(primary).collect(), b.chars().map(primary).collect());
    match pa.cmp(&pb) {
        std::cmp::Ordering::Equal => {
            // tertiary: lower case before upper case, position by position
            let ta: Vec<bool> = a.chars().map(|c| c.is_uppercase()).collect();
            let tb: Vec<bool> = b.chars().map(|c| c.is_uppercase()).collect();
            ta.cmp(&tb)
        }
        o => o,
    }
}
/// A closure that names a variable not set yet when the function value is made (const register = {toJSON() { return f(register) }})
/// reads it when it runs, as JavaScript's closures do: the function value holds this cell, which each assignment of the
/// variable after that point fills; the closure's head reads through it (values already set are bound as they are)
pub struct LateCell(pub RefCell<V>);
impl Host for LateCell { fn kind(&self) -> &'static str { "late" } fn as_any(&self) -> &dyn std::any::Any { self } }
pub fn late_cell() -> Rc<LateCell> { Rc::new(LateCell(RefCell::new(V::Undef))) }
/// the bound value for a variable a function value captures: the cell while the variable is still unset, else its value
pub fn late_cap(v: &V, cell: &Rc<LateCell>) -> V { if matches!(v, V::Undef) { V::Host(cell.clone()) } else { v.clone() } }
pub fn late_set(cell: &Rc<LateCell>, v: &V) { *cell.0.borrow_mut() = v.clone(); }
/// a bound value as the closure reads it: through a late cell, else as it is
#[inline]
pub fn bound_arg(bound: &[V], i: usize) -> V {
    match bound.get(i) { Some(V::Host(h)) => match h.as_any().downcast_ref::<LateCell>() { Some(c) => c.0.borrow().clone(), None => V::Host(h.clone()) }, Some(v) => v.clone(), None => V::Undef }
}

/// a stable merge sort that never panics, whatever the comparator answers (Array.prototype.sort accepts an
/// inconsistent comparator, e.g. () => Math.random() - 0.5; Rust's slice sort may panic on one since 1.81)
pub fn stable_sort_by<T: Clone, F: FnMut(&T, &T) -> std::cmp::Ordering>(xs: &mut Vec<T>, mut cmp: F) {
    fn go<T: Clone, F: FnMut(&T, &T) -> std::cmp::Ordering>(xs: &[T], cmp: &mut F) -> Vec<T> {
        if xs.len() <= 1 { return xs.to_vec(); }
        let mid = xs.len() / 2;
        let (a, b) = (go(&xs[..mid], cmp), go(&xs[mid..], cmp));
        let (mut i, mut j, mut out) = (0, 0, Vec::with_capacity(xs.len()));
        while i < a.len() && j < b.len() { if cmp(&b[j], &a[i]) == std::cmp::Ordering::Less { out.push(b[j].clone()); j += 1; } else { out.push(a[i].clone()); i += 1; } }
        out.extend_from_slice(&a[i..]); out.extend_from_slice(&b[j..]); out
    }
    let sorted = go(xs, &mut cmp); *xs = sorted;
}

// properties set on a function value (validateValue.errors = ...), as JavaScript functions are objects: kept beside
// the function, by its address, with the function itself so the address stays its own
thread_local! { pub static ARR_PROPS: RefCell<std::collections::HashMap<usize, (V, Obj)>> = RefCell::new(std::collections::HashMap::new()); }
fn arr_addr(v: &V) -> Option<usize> { if let V::Arr(r) = v { Some(Rc::as_ptr(r) as *const u8 as usize) } else { None } }
/// a named (not index) property of a list, as JavaScript arrays carry them
pub fn arr_prop(v: &V, k: &str) -> Option<V> { let a = arr_addr(v)?; ARR_PROPS.with(|m| m.borrow().get(&a).and_then(|(_, o)| o.get(k))) }
pub fn set_arr_prop(v: &V, k: &str, x: V) { if let Some(a) = arr_addr(v) { ARR_PROPS.with(|m| { let mut m = m.borrow_mut(); let e = m.entry(a).or_insert_with(|| (v.clone(), Obj::default())); e.1.set(k, x); }); } }
pub fn arr_props(v: &V) -> Vec<(String, V)> { let Some(a) = arr_addr(v) else { return vec![] }; ARR_PROPS.with(|m| m.borrow().get(&a).map(|(_, o)| o.keys.iter().map(|k| k.to_string()).zip(o.vals.iter().cloned()).collect()).unwrap_or_default()) }
thread_local! { pub static FN_PROPS: RefCell<std::collections::HashMap<usize, (V, Obj)>> = RefCell::new(std::collections::HashMap::new()); }
pub fn fn_prop(f: &V, k: &str) -> Option<V> { if let V::Func(r) = f { let a = Rc::as_ptr(r) as *const u8 as usize; FN_PROPS.with(|m| m.borrow().get(&a).and_then(|(_, o)| o.get(k))) } else { None } }
pub fn fn_props(f: &V) -> Option<Vec<(String, V)>> { if let V::Func(r) = f { let a = Rc::as_ptr(r) as *const u8 as usize; FN_PROPS.with(|m| m.borrow().get(&a).map(|(_, o)| o.keys.iter().map(|k| k.to_string()).zip(o.vals.iter().cloned()).collect())) } else { None } }

/// calling a value a step names (fn.call): one that isn't a function throws "<the source> is not a function", as
/// JavaScript names the expression called
#[inline]
pub fn call_text(f: &V, args: &[V], text: &str) -> R {
    if !text.is_empty() && !matches!(f, V::Func(_)) && !matches!(f, V::Obj(o) if o.borrow().class_of.is_some()) { return Err(type_error(&format!("{} is not a function", text))); }
    call(f, args)
}
/// a call whose result is only iterated at once: "a.b is not a function" reads "... or its return value is not iterable"
pub fn or_not_iterable(r: R) -> R {
    match r {
        Err(e) => { let m = to_str(&property(&e, &s("message")).unwrap_or(V::Undef)).unwrap_or_default();
            if m.ends_with(" is not a function") { Err(type_error(&format!("{} or its return value is not iterable", m))) } else { Err(e) } }
        r => r,
    }
}
/// decrement(value): a number or BigInt with one taken away, of the same kind (JavaScript's --)
pub fn decrement(v: &V) -> R { if crate::adapters::js::is_bigint(v) { if let Some(r) = crate::adapters::js::bigint_op("sub", v, &crate::adapters::js::bigint_from_i64(1)) { return r; } } Ok(n(to_num(v)? - 1.0)) }
/// values of(value): a map's values in order, as Object.values; none for null or undefined
pub fn values_of(v: &V) -> R {
    match v {
        V::Undef | V::Null => Ok(arr(vec![])),
        V::Arr(xs) => Ok(arr(xs.borrow().clone())),
        V::Str(_) => { let ks = keys_in(v)?; let ks = if let V::Arr(k) = &ks { k.borrow().clone() } else { vec![] }; let mut out = Vec::new(); for k in ks { out.push(get(v, &to_str(&k)?)?); } Ok(arr(out)) }
        V::Obj(_) => { let ks = keys_of(v)?; let ks = if let V::Arr(k) = &ks { k.borrow().clone() } else { vec![] }; let mut out = Vec::new(); for k in ks { out.push(property(v, &k)?); } Ok(arr(out)) }
        V::Host(_) if crate::adapters::js::js_ref_of(v).is_some() => Ok(arr(crate::adapters::js::ref_entries(v).unwrap()?.into_iter().map(|(_, x)| x).collect())),
        _ => Ok(arr(vec![])),
    }
}
/// a function value called as a method of `this` (a record's function field, store.getValues())
pub fn call_this(f: &V, this: &V, args: &[V]) -> R { call_with_this(f, this, args, "", "") }
/// Number.prototype.toFixed(digits): the integer n nearest to x * 10^digits written with digits decimals, the larger n
/// on an exact tie (so 2.5 -> "3", where Rust's formatting would round half to even); 1e21 and over as toString
pub fn to_fixed(x: f64, digits: &V) -> R {
    let d = match digits { V::Undef => 0.0, v => { let f = to_num(v)?; if f.is_nan() { 0.0 } else { f.trunc() } } };
    if !(0.0..=100.0).contains(&d) { return Err(error("RangeError", "toFixed() digits argument must be between 0 and 100")); }
    let d = d as usize;
    if x.is_nan() { return Ok(s("NaN")); }
    if x.abs() >= 1e21 || x.is_infinite() { return Ok(s(&num_text(x))); }
    let neg = x < 0.0; let ax = x.abs();
    // the exact decimal value of the double (every finite double has a finite one), then rounded half up by hand
    let exact = format!("{:.1100}", ax);
    let (int, frac) = exact.split_once('.').unwrap_or((&exact, ""));
    let mut digits_v: Vec<u8> = int.bytes().chain(frac.bytes().take(d)).map(|b| b - b'0').collect();
    let rest = frac.as_bytes().get(d..).unwrap_or(&[]);
    if rest.first().map(|b| *b >= b'5').unwrap_or(false) {
        let mut i = digits_v.len();
        loop { if i == 0 { digits_v.insert(0, 1); break; } i -= 1; if digits_v[i] == 9 { digits_v[i] = 0; } else { digits_v[i] += 1; break; } }
    }
    let txt: String = digits_v.iter().map(|b| (b + b'0') as char).collect();
    let (ip, fp) = txt.split_at(txt.len() - d);
    let ip = if ip.is_empty() { "0" } else { ip };
    let out = if d == 0 { ip.to_string() } else { format!("{}.{}", ip, fp) };
    // x < 0 keeps its sign even when the digits are all zero ((-0.0001).toFixed(2) is "-0.00"); -0 has none
    Ok(s(&if neg { format!("-{}", out) } else { out }))
}
/// the exact decimal digits of a finite double's magnitude (no leading or trailing zeros) and the power of ten of the
/// first one (1234.5 is ([1,2,3,4,5], 3)); zero is ([], 0)
fn exact_digits(ax: f64) -> (Vec<u8>, i32) {
    let t = format!("{:.1100}", ax);
    let (ip, fp) = t.split_once('.').unwrap_or((&t, ""));
    let all: Vec<u8> = ip.bytes().chain(fp.bytes()).map(|b| b - b'0').collect();
    let Some(k) = all.iter().position(|d| *d != 0) else { return (vec![], 0) };
    let mut ds = all[k..].to_vec(); while ds.last() == Some(&0) { ds.pop(); }
    (ds, ip.len() as i32 - 1 - k as i32)
}
/// those digits rounded to p significant ones, half up (as ECMAScript picks the larger n on a tie), and the power of
/// ten of the first after rounding
fn round_digits(ds: &[u8], e: i32, p: usize) -> (Vec<u8>, i32) {
    let mut out: Vec<u8> = (0..p).map(|i| ds.get(i).copied().unwrap_or(0)).collect();
    if ds.get(p).map(|d| *d >= 5).unwrap_or(false) {
        let mut i = p;
        loop { if i == 0 { out.insert(0, 1); out.truncate(p); return (out, e + 1); } i -= 1; if out[i] == 9 { out[i] = 0; } else { out[i] += 1; break; } }
    }
    (out, e)
}
fn exp_text(ds: &[u8], e: i32) -> String {
    let d: String = ds.iter().map(|b| (b + b'0') as char).collect();
    format!("{}{}{}e{}{}", &d[..1], if d.len() > 1 { "." } else { "" }, &d[1..], if e < 0 { "-" } else { "+" }, e.abs())
}
/// Number.prototype.toPrecision(precision), as ECMAScript words it
pub fn to_precision(x: f64, precision: &V) -> R {
    if matches!(precision, V::Undef) { return Ok(s(&num_text(x))); }
    let p = to_num(precision)?; let p = if p.is_nan() { 0.0 } else { p.trunc() };
    if !x.is_finite() { return Ok(s(&num_text(x))); }
    if !(1.0..=100.0).contains(&p) { return Err(error("RangeError", "toPrecision() argument must be between 1 and 100")); }
    let p = p as usize; let sign = if x < 0.0 { "-" } else { "" };
    let (ds, e) = if x == 0.0 { (vec![0; p], 0) } else { let (d, e) = exact_digits(x.abs()); round_digits(&d, e, p) };
    let d: String = ds.iter().map(|b| (b + b'0') as char).collect();
    let body = if e < -6 || e >= p as i32 { exp_text(&ds, e) }
        else if e >= 0 { let (a, b) = d.split_at(e as usize + 1); if b.is_empty() { a.to_string() } else { format!("{}.{}", a, b) } }
        else { format!("0.{}{}", "0".repeat((-e - 1) as usize), d) };
    Ok(s(&format!("{}{}", sign, body)))
}
/// Number.prototype.toExponential(fractionDigits), as ECMAScript words it (none: as many digits as the number needs)
pub fn to_exponential(x: f64, digits: &V) -> R {
    let f = match digits { V::Undef => None, v => { let f = to_num(v)?; Some(if f.is_nan() { 0.0 } else { f.trunc() }) } };
    if !x.is_finite() { return Ok(s(&num_text(x))); }
    if let Some(f) = f { if !(0.0..=100.0).contains(&f) { return Err(error("RangeError", "toExponential() argument must be between 0 and 100")); } }
    let sign = if x < 0.0 { "-" } else { "" };
    let (ds, e) = match f {
        _ if x == 0.0 => (vec![0; f.unwrap_or(0.0) as usize + 1], 0),
        // the shortest digits that read back as x (ryu-js's, as ToString writes them)
        None => { let t = format!("{:e}", x.abs()); let (m, e) = t.split_once('e').unwrap(); (m.bytes().filter(|b| b.is_ascii_digit()).map(|b| b - b'0').collect(), e.parse().unwrap()) }
        Some(f) => { let (d, e) = exact_digits(x.abs()); round_digits(&d, e, f as usize + 1) }
    };
    Ok(s(&format!("{}{}", sign, exp_text(&ds, e))))
}
/// Number.prototype.toString(radix): radix 10 (or none) as ToString; another radix 2..36 digit by digit as V8 writes
/// it (DoubleToRadixCString): fraction digits only up to the double's own precision, rounded half to even, then the
/// integer part, with digits past 2^53 written as zeros
pub fn num_to_radix(x: f64, radix: &V) -> R {
    let r = match radix { V::Undef => 10.0, v => to_num(v)?.trunc() };
    if !(2.0..=36.0).contains(&r) { return Err(error("RangeError", "toString() radix must be between 2 and 36")); }
    if r == 10.0 || x.is_nan() || x.is_infinite() { return Ok(s(&num_text(x))); }
    let radix = r as u32; let rf = r;
    const CH: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let neg = x < 0.0; let value = x.abs();
    let mut integer = value.floor(); let mut fraction = value - integer;
    let next_up = |v: f64| f64::from_bits(v.to_bits() + 1);
    let mut delta = (0.5 * (next_up(value) - value)).max(next_up(0.0));
    let mut frac: Vec<u8> = Vec::new();
    if fraction >= delta {
        loop {
            fraction *= rf; delta *= rf;
            let digit = fraction as u32; frac.push(CH[digit as usize]); fraction -= digit as f64;
            if fraction > 0.5 || (fraction == 0.5 && digit & 1 == 1) {
                if fraction + delta > 1.0 {
                    // carry back through the digits already written
                    loop {
                        match frac.pop() {
                            None => { integer += 1.0; break; }
                            Some(c) => { let d = if c > b'9' { (c - b'a' + 10) as u32 } else { (c - b'0') as u32 }; if d + 1 < radix { frac.push(CH[(d + 1) as usize]); break; } }
                        }
                    }
                    break;
                }
            }
            if fraction < delta { break; }
        }
    }
    let exponent = |v: f64| -> i64 { let e = ((v.to_bits() >> 52) & 0x7ff) as i64; if e == 0 { 1 - 1075 } else { e - 1075 } };
    let mut int: Vec<u8> = Vec::new();
    while exponent(integer / rf) > 0 { integer /= rf; int.push(b'0'); }
    loop { let rem = integer % rf; int.push(CH[rem as usize]); integer = (integer - rem) / rf; if integer <= 0.0 { break; } }
    if neg { int.push(b'-'); }
    int.reverse();
    let mut out = String::from_utf8(int).unwrap();
    if !frac.is_empty() { out.push('.'); out.push_str(std::str::from_utf8(&frac).unwrap()); }
    Ok(s(&out))
}
/// number of(v): JavaScript's unary + (ToNumber after ToPrimitive), a TypeError for a BigInt or a symbol
pub fn number_of(v: &V) -> R {
    let p = prim(v)?;
    if crate::adapters::js::is_bigint(&p) { return Err(type_error("Cannot convert a BigInt value to a number")); }
    if crate::adapters::js::is_symbol(&p) { return Err(type_error("Cannot convert a Symbol value to a number")); }
    Ok(n(to_num(&p)?))
}
/// loose equal(a, b): JavaScript's == (IsLooselyEqual): same kinds compare strictly, null equals undefined, numbers
/// against text, booleans as numbers, BigInts against numbers and text by value, an object by its primitive value
pub fn loose_equal(a: &V, b: &V) -> R {
    use crate::adapters::js::{is_bigint, is_symbol, big, parse_bigint};
    let is_obj = |v: &V| matches!(v, V::Arr(_) | V::Obj(_) | V::Func(_)) || (matches!(v, V::Host(_)) && !is_bigint(v) && !is_symbol(v));
    let kind = |v: &V| -> u8 { match v { V::Undef | V::Null => 0, V::Bool(_) => 1, V::Num(_) => 2, V::Str(_) => 3, _ if is_bigint(v) => 4, _ if is_symbol(v) => 5, _ => 6 } };
    let (ka, kb) = (kind(a), kind(b));
    if ka == 0 || kb == 0 { return Ok(V::Bool(ka == kb)); }
    if ka == kb { return Ok(V::Bool(strict_eq(a, b))); }
    if ka == 1 { return loose_equal(&n(to_num(a)?), b); }
    if kb == 1 { return loose_equal(a, &n(to_num(b)?)); }
    match (ka, kb) {
        (2, 3) => return Ok(V::Bool(match a { V::Num(x) => *x == to_num(b)?, _ => false })),
        (3, 2) => return loose_equal(b, a),
        (4, 3) | (3, 4) => { let (bi, t) = if ka == 4 { (a, b) } else { (b, a) }; let t = to_str(t)?; return Ok(V::Bool(parse_bigint(&t).map(|x| Some(&x) == big(bi)).unwrap_or(false))); }
        (4, 2) | (2, 4) => { let (bi, x) = if ka == 4 { (a, b) } else { (b, a) }; let x = to_num(x)?; if !x.is_finite() || x.fract() != 0.0 { return Ok(V::Bool(false)); } return Ok(V::Bool(parse_bigint(&format!("{:.0}", x)).as_ref() == big(bi))); }
        _ => {}
    }
    if is_obj(a) && !is_obj(b) { return loose_equal(&prim(a)?, b); }
    if is_obj(b) && !is_obj(a) { return loose_equal(a, &prim(b)?); }
    Ok(V::Bool(false))
}
/// sublist(list, start from 1 (negative from the end), length?) = the items from there, as many as length (or to the end)
pub fn sublist(xs: &V, start: &V, len: &V) -> R {
    let V::Arr(xs) = xs else { return Ok(V::Null) };
    let xs = xs.borrow(); let l = xs.len() as f64;
    let st = to_num(start)?; let from = if st < 0.0 { l + st } else { st - 1.0 };
    let from = if from.is_nan() { 0.0 } else { from.max(0.0).min(l) };
    let to = match len { V::Undef | V::Null => l, _ => { let k = to_num(len)?; if k.is_nan() { from } else { (from + k.trunc()).max(from).min(l) } } };
    Ok(arr(xs[from as usize..to as usize].to_vec()))
}
/// the key JavaScript makes of a value used as one ({[k]: v}, o[k]): a symbol as it is, anything else its text
/// time.now: milliseconds since 1970 (UTC), the host's clock in WebAssembly (Date.now, a test's fake one included)
#[cfg(target_arch = "wasm32")]
pub fn time_now() -> R { crate::bridge::host_global("Date.now", &[]) }
#[cfg(not(target_arch = "wasm32"))]
pub fn time_now() -> R { unsteady(); Ok(n(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0))) }
/// format time(millis, layout): new Date(Number(millis)).toISOString(), with layout "rfc3339 nano" dropping the
/// fraction's trailing zeros (and its dot when nothing is left) and "rfc3339" dropping the fraction
pub fn format_time(ms: &V, layout: &V) -> R {
    let t = to_num(ms)?;
    if !t.is_finite() || t.abs() > 8.64e15 { return Err(error("RangeError", "Invalid time value")); }
    let t = t.trunc() as i64;
    let (days, rem) = (t.div_euclid(86_400_000), t.rem_euclid(86_400_000));
    // the civil date of a day count (Howard Hinnant's days_from_civil, inverted)
    let z = days + 719_468; let era = z.div_euclid(146_097); let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    let year = if (0..=9999).contains(&y) { format!("{:04}", y) } else { format!("{}{:06}", if y < 0 { '-' } else { '+' }, y.abs()) };
    let iso = format!("{}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z", year, m, d, rem / 3_600_000, rem / 60_000 % 60, rem / 1000 % 60, rem % 1000);
    let layout = match layout { V::Str(l) => l.to_string(), _ => String::new() };
    Ok(s(&match layout.as_str() {
        "rfc3339 nano" => { let b = iso.trim_end_matches('Z').trim_end_matches('0'); format!("{}Z", b.strip_suffix('.').unwrap_or(b)) }
        "rfc3339" => format!("{}Z", &iso[..iso.rfind('.').unwrap()]),
        _ => iso,
    }))
}
pub fn property_key(k: &V) -> R {
    if crate::adapters::js::is_symbol(k) { return Ok(k.clone()); }
    match k { V::Str(_) => Ok(k.clone()), _ => Ok(s(&to_str(&prim(k)?)?)) }
}
/// text position(a, b) = a.indexOf(b): in a text, where b first comes in UTF-16 units (-1 when it doesn't); in a list,
/// the first item strictly equal to b; any other object's own indexOf
pub fn text_position(a: &V, b: &V) -> R {
    match a {
        V::Arr(xs) => Ok(n(xs.borrow().iter().position(|x| strict_eq(x, b)).map(|i| i as f64).unwrap_or(-1.0))),
        V::Str(t) => {
            let (h, f) = (u16s(t), u16s(&to_str(b)?));
            if f.is_empty() { return Ok(n(0.0)); }
            Ok(n(h.windows(f.len()).position(|w| w == &f[..]).map(|i| i as f64).unwrap_or(-1.0)))
        }
        _ => method_call(a, &s("indexOf"), &[b.clone()], false, false, "indexOf"),
    }
}

// ---- JavaScript's object model: prototypes, class values, accessors -----------------------------------------------
// A class used as a value is one object per class (class_value): new and calls make instances, its "prototype" is one
// object per class (proto_object) holding what the model writes onto it (a mixin's methods) besides the class's own
// methods, and its statics. Every object reads through its prototype chain: its own keys, then each prototype's.
thread_local! {
    static CLASS_VALUES: RefCell<Vec<(&'static str, V)>> = RefCell::new(Vec::new());
    static PROTO_OBJS: RefCell<Vec<(&'static str, V)>> = RefCell::new(Vec::new());
    static OBJECT_PROTO_V: V = V::Obj(Rc::new(RefCell::new(Obj { pobj: Some(V::Null), ..Default::default() })));
    static FUNCTION_PROTO: V = V::Obj(Rc::new(RefCell::new(Obj::default())));
    static ARRAY_PROTO: V = V::Obj(Rc::new(RefCell::new(Obj::default())));
    static INITED: std::cell::Cell<bool> = std::cell::Cell::new(false);
}
/// Object.prototype: the one prototype every plain object has
// each holds its built-in methods (read as values: Object.prototype.toString.call(x)), filled on first use
fn builtin_proto(p: &V, of: &str, keys: &[&str]) -> V {
    if let V::Obj(o) = p { if o.borrow().keys.is_empty() {
        let mut o = o.borrow_mut();
        for k in keys { o.set(k, V::Func(Rc::new(Func::Builtin(format!("{}.prototype.{}", of, k))))); }
    } }
    p.clone()
}
pub fn object_proto() -> V { OBJECT_PROTO_V.with(|v| builtin_proto(v, "Object", &["hasOwnProperty", "isPrototypeOf", "propertyIsEnumerable", "toString", "toLocaleString", "valueOf"])) }
pub fn function_proto() -> V { FUNCTION_PROTO.with(|v| builtin_proto(v, "Function", &["call", "apply", "bind", "toString"])) }
pub fn array_proto() -> V { ARRAY_PROTO.with(|v| builtin_proto(v, "Array", ARRAY_METHODS)) }
/// the class itself as a value, one per class
pub fn class_value(c: &Rc<Class>) -> V {
    if let Some(v) = CLASS_VALUES.with(|m| m.borrow().iter().find(|(id, _)| *id == c.id).map(|(_, v)| v.clone())) { return v; }
    let v = V::Obj(Rc::new(RefCell::new(Obj { class_of: Some(c.clone()), ..Default::default() })));
    CLASS_VALUES.with(|m| m.borrow_mut().push((c.id, v.clone())));
    v
}
/// a class by its model id as a value ({"@type": "class", class} in the model)
pub fn class_value_of(id: &V) -> V {
    let id = to_str(id).unwrap_or_default();
    match crate::model::class(&id) { Some(c) => class_value(&c), None => obj(vec![("@type", s("class")), ("class", s(&id))]) }
}
/// a class's prototype object, one per class: its [[Prototype]] its base's prototype object, else Object.prototype
pub fn proto_object(c: &Rc<Class>) -> V {
    if let Some(v) = PROTO_OBJS.with(|m| m.borrow().iter().find(|(id, _)| *id == c.id).map(|(_, v)| v.clone())) { return v; }
    let up = match c.parent { Some(p) => proto_object(&p()), None => object_proto() };
    let v = V::Obj(Rc::new(RefCell::new(Obj { proto_of: Some(c.clone()), pobj: Some(up), ..Default::default() })));
    PROTO_OBJS.with(|m| m.borrow_mut().push((c.id, v.clone())));
    v
}
/// Object.getPrototypeOf(v)
/// whether Object.prototype is on v's prototype chain (an object made with a null prototype has no constructor)
fn reaches_object_proto(v: &V) -> bool {
    let op = object_proto(); let mut cur = proto_of_value(v);
    for _ in 0..10_000 { match &cur { V::Obj(r) => { if let V::Obj(o) = &op { if Rc::ptr_eq(r, o) { return true; } } let next = proto_of_value(&cur); cur = next; } _ => return false } }
    false
}
pub fn proto_of_value(v: &V) -> V {
    match v {
        V::Obj(o) => {
            let ob = o.borrow();
            if let Some(p) = &ob.pobj { return p.clone(); }
            if let Some(c) = &ob.proto { return proto_object(c); }
            if let Some(c) = &ob.class_of { return match c.parent { Some(p) => class_value(&p()), None => function_proto() }; }
            if ob.class.is_some() { return object_proto(); }
            object_proto()
        }
        V::Arr(_) => array_proto(),
        // the host's own values: their prototypes as the host has them (a class's parent class, a node's prototype)
        V::Func(f) if matches!(&**f, Func::Host(_)) => crate::bridge::host_global("__fn.proto", &[v.clone()]).unwrap_or_else(|_| function_proto()),
        V::Host(_) if crate::adapters::js::js_ref_of(v).is_some() => crate::bridge::host_global("__ref.proto", &[n(crate::adapters::js::js_ref_of(v).unwrap() as f64)]).unwrap_or_else(|_| object_proto()),
        V::Func(_) => function_proto(),
        V::Undef | V::Null => V::Null,
        _ => object_proto(),
    }
}
/// p is on v's prototype chain (instanceof)
pub fn in_chain(v: &V, p: &V) -> bool {
    let live = |x: &V| crate::adapters::js::js_ref_of(x).is_some();
    if !matches!(v, V::Obj(_) | V::Arr(_) | V::Func(_)) && !live(v) { return false; }
    let mut cur = proto_of_value(v);
    for _ in 0..10_000 { if strict_eq(&cur, p) { return true; } if !matches!(cur, V::Obj(_)) && !live(&cur) { return false; } cur = proto_of_value(&cur); }
    false
}
/// what an object itself holds beyond its plain keys: an accessor (called with this), a class value's prototype, name
/// and statics, a prototype object's constructor and its class's methods
pub fn own_virtual(o: &V, key: &str, this: &V) -> Result<Option<V>, V> {
    let V::Obj(r) = o else { return Ok(None) };
    let (getter, class_of, proto_of) = { let ob = r.borrow(); (ob.getters.iter().find(|(k, _, _)| k == key).map(|(_, g, _)| g.clone()), ob.class_of.clone(), ob.proto_of.clone()) };
    if let Some(g) = getter { return if matches!(g, V::Undef) { Ok(Some(V::Undef)) } else { call_with_this(&g, this, &[], "", key).map(Some) }; }
    if let Some(c) = class_of {
        if key == "prototype" { return Ok(Some(proto_object(&c))); }
        if key == "name" { return Ok(Some(s(c.name))); }
        if let Some((_, f, takes_this)) = c.statics.iter().find(|(m, _, _)| *m == key) { return Ok(Some(if *takes_this { method_value(*f, vec![], key) } else { proc_value(*f, vec![], key) })); }
    }
    if let Some(c) = proto_of {
        if key == "constructor" { return Ok(Some(class_value(&c))); }
        if let Some((_, f)) = c.methods.iter().find(|(m, _)| *m == key) { return Ok(Some(method_value(*f, vec![], key))); }
    }
    Ok(None)
}
/// v[key] past v's own plain keys: v's own virtual members, then each prototype's keys and members, this staying v
pub fn find_member(v: &V, key: &str) -> Result<Option<V>, V> {
    if let Some(x) = own_virtual(v, key, v)? { return Ok(Some(x)); }
    let mut cur = proto_of_value(v);
    for _ in 0..10_000 {
        let V::Obj(r) = &cur else { return Ok(None) };
        if let Some(x) = r.borrow().get(key) { return Ok(Some(x)); }
        if let Some(x) = own_virtual(&cur, key, v)? { return Ok(Some(x)); }
        cur = proto_of_value(&cur);
    }
    Ok(None)
}
/// the setter of an accessor on v or its chain
fn setter_of(v: &V, key: &str) -> Option<V> {
    let mut cur = v.clone();
    for _ in 0..10_000 {
        let V::Obj(r) = &cur else { return None };
        { let ob = r.borrow(); if ob.keys.iter().any(|k| &**k == key) { return None; } if let Some((_, _, set)) = ob.getters.iter().find(|(k, _, _)| k == key) { return if matches!(set, V::Undef) { None } else { Some(set.clone()) }; } }
        cur = proto_of_value(&cur);
    }
    None
}
/// Object.create(proto, props?)
pub fn object_create(p: &V, props: &V) -> R {
    if !matches!(p, V::Obj(_) | V::Null | V::Arr(_) | V::Func(_)) { return Err(type_error(&format!("Object prototype may only be an Object or null: {}", to_str(p).unwrap_or_default()))); }
    let o = V::Obj(Rc::new(RefCell::new(Obj { pobj: Some(p.clone()), ..Default::default() })));
    if let V::Obj(ps) = props { let es: Vec<(String, V)> = { let b = ps.borrow(); b.keys.iter().map(|k| k.to_string()).zip(b.vals.iter().cloned()).collect() }; for (k, d) in es { define_property(&o, &s(&k), &d)?; } }
    Ok(o)
}
/// Object.setPrototypeOf(o, proto)
pub fn set_proto(o: &V, p: &V) -> R { if let V::Obj(r) = o { r.borrow_mut().pobj = Some(p.clone()); } Ok(o.clone()) }
/// Object.defineProperty(o, key, {value | get, set}): an accessor kept as one, a value set as a key
pub fn define_property(o: &V, k: &V, d: &V) -> R {
    let key = key_of(k)?;
    let (get, set, value) = (property(d, &s("get"))?, property(d, &s("set"))?, property(d, &s("value"))?);
    match o {
        V::Obj(r) => {
            if !matches!(get, V::Undef) || !matches!(set, V::Undef) { let mut ob = r.borrow_mut(); ob.remove(&key); ob.getters.retain(|(x, _, _)| *x != key); ob.getters.push((key.into_owned(), get, set)); }
            else { let mut ob = r.borrow_mut(); ob.getters.retain(|(x, _, _)| *x != key); ob.set(&key, value); }
        }
        V::Func(_) => { put(o, &s(&key), value)?; }
        _ => return Err(type_error("Object.defineProperty called on non-object")),
    }
    Ok(o.clone())
}
thread_local! {
    static INIT_THROW: RefCell<Option<V>> = RefCell::new(None);
    static MODULE_LOADS: std::cell::Cell<bool> = std::cell::Cell::new(false);
    static MODULE_INITS: RefCell<Vec<(String, Option<V>)>> = RefCell::new(Vec::new());
}
/// the face runs each module's top level when that module loads, as JavaScript does, instead of all before the first call
pub fn module_loads() { MODULE_LOADS.with(|c| c.set(true)); }
/// one module's top level, once: a throw there is answered again on each later load of the module
pub fn module_init(module: &str, steps: &[ProcFn]) -> Result<(), V> {
    if let Some(was) = MODULE_INITS.with(|m| m.borrow().iter().find(|(k, _)| k == module).map(|(_, e)| e.clone())) { return match was { Some(e) => Err(e), None => Ok(()) }; }
    MODULE_INITS.with(|m| m.borrow_mut().push((module.to_string(), None)));
    for f in steps { if let Err(e) = f(&[], &[]) { MODULE_INITS.with(|m| { if let Some(x) = m.borrow_mut().iter_mut().find(|(k, _)| k == module) { x.1 = Some(e.clone()); } }); return Err(e); } }
    Ok(())
}
/// forget that the top levels ran: the next library_init runs its steps (one model of several, each registered once)
pub fn library_init_reset() { INITED.with(|c| c.set(false)); INIT_THROW.with(|t| *t.borrow_mut() = None); }
/// the library's top levels, run once before its first call
pub fn library_init(steps: &[ProcFn]) -> Result<(), V> {
    // a face that loads module by module runs each module's top level itself (init:<module>)
    if MODULE_LOADS.with(|c| c.get()) { return Ok(()); }
    // once; a top level that threw answers that throw on every later call, as the JavaScript runtime does
    if INITED.with(|c| c.replace(true)) { return INIT_THROW.with(|t| match &*t.borrow() { Some(e) => Err(e.clone()), None => Ok(()) }); }
    for f in steps { if let Err(e) = f(&[], &[]) { INIT_THROW.with(|t| *t.borrow_mut() = Some(e.clone())); return Err(e); } }
    Ok(())
}

// The generated future owns its locals across suspension. Each poll yields
// one request to the JS host, which resumes with a value or thrown error.
#[derive(Clone, Default)]
pub struct Suspension {
    request: Rc<RefCell<Option<V>>>,
    answer: Rc<RefCell<Option<R>>>,
}

impl Suspension {
    pub async fn pause(&self, kind: &str, value: V) -> R {
        self.request.replace(Some(arr(vec![s(kind), value])));
        std::future::poll_fn(|_| match self.answer.take() {
            Some(answer) => std::task::Poll::Ready(answer),
            None => std::task::Poll::Pending,
        }).await
    }
}

pub fn resumable<F: std::future::Future<Output = R> + 'static>(
    start: impl FnOnce(Suspension) -> F,
) -> V {
    use std::task::{Context, Poll, Waker};
    let state = Suspension::default();
    let task = RefCell::new(Some(Box::pin(start(state.clone()))));
    native(move |args| {
        let mut slot = task.try_borrow_mut().map_err(|_| type_error("Already running"))?;
        let mut future = slot.take().ok_or_else(|| type_error("Already complete"))?;
        match args.first() {
            Some(V::Str(k)) if &**k == "close" => return Ok(V::Undef),
            Some(V::Str(k)) if &**k == "throw" => state.answer.replace(Some(Err(arg(args,1)))),
            Some(_) => state.answer.replace(Some(Ok(arg(args,1)))),
            None => None,
        };
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(result) => result.map(|v| arr(vec![s("return"),v])),
            Poll::Pending => {
                let request = state.request.take().ok_or_else(|| type_error("Missing suspension"))?;
                *slot = Some(future);
                Ok(request)
            }
        }
    })
}

#[cfg(test)]
mod typed_arithmetic {
    use super::*;

    #[test]
    fn fast_paths_preserve_js_semantics() {
        assert!(matches!(add(&n(1.0), &n(2.0)), Ok(V::Num(3.0))));
        assert!(matches!(add(&s("1"), &n(2.0)), Ok(V::Str(v)) if &*v == "12"));
        assert!(matches!(arith("mul", &n(-0.0), &n(2.0)), Ok(V::Num(v)) if v.is_sign_negative()));
        assert!(matches!(arith("div", &n(0.0), &n(0.0)), Ok(V::Num(v)) if v.is_nan()));
        assert!(matches!(compare("gt", &s("z"), &s("a")), Ok(V::Bool(true))));
        assert!(matches!(compare("lt", &s("\u{10000}"), &s("\u{e000}")), Ok(V::Bool(true))));
        for op in ["lt", "le", "gt", "ge"] {
            assert!(matches!(compare(op, &n(f64::NAN), &n(0.0)), Ok(V::Bool(false))));
        }
    }
}

/// a.push(...xs) for a list a and a list xs: xs's items appended in place, no argument list made (an empty xs does
/// nothing); anything else goes the way method_call takes it (an iterable xs read as items first)
pub fn push_items(a: &V, xs: &V, text: &str) -> R {
    if let (V::Arr(to), V::Arr(from)) = (a, xs) {
        if !Rc::ptr_eq(to, from) {
            let from = from.borrow();
            if from.is_empty() { return Ok(V::Num(to.borrow().len() as f64)); }
            let mut to = to.borrow_mut();
            to.extend(from.iter().cloned());
            return Ok(V::Num(to.len() as f64));
        }
    }
    method_call(a, &s("push"), &spread(&crate::adapters::loop_port("items", &[xs.clone()], "")?), false, false, text)
}

/// a.push(...(xs || [])): nothing done for a falsy xs, xs's items appended otherwise (push_items)
pub fn push_items_or(a: &V, xs: &V, text: &str) -> R {
    if !truthy(xs) { return Ok(match a { V::Arr(to) => V::Num(to.borrow().len() as f64), _ => return push_items(a, &no_items(), text) }); }
    push_items(a, xs, text)
}

/// A test of an Immutable value alone (a function's early return on what its schema holds), answered once per value:
/// an Immutable value never changes, so the same value (the same pointer, held here so no other value can take its
/// address: a weak reference keeps the allocation, not the value) gives the same answer. Any other value is tested
/// each time. `site` names the test (its place in the code).
pub fn memo_test(site: usize, input: &V, test: impl FnOnce() -> Result<bool, V>) -> Result<bool, V> {
    let V::Host(h) = input else { return test() };
    if reads_tracked() || crate::adapters::immutable::as_coll(input).is_none() { return test(); }
    thread_local! { static SEEN: RefCell<std::collections::HashMap<(usize, usize), (std::rc::Weak<dyn Host>, bool), KeyHash>> = RefCell::new(Default::default()); }
    let key = (site, Rc::as_ptr(h) as *const () as usize);
    if let Some(b) = SEEN.with(|m| m.borrow().get(&key).map(|x| x.1)) { return Ok(b); }
    let b = test()?;
    SEEN.with(|m| { let mut m = m.borrow_mut(); if m.len() >= 65_536 { m.clear(); } m.insert(key, (Rc::downgrade(h), b)); });
    Ok(b)
}

/// Reuse of a call's answer when nothing it reads has changed (project rule, Dec 28 2026: recheck only what changed).
/// The call's arguments and bound values are written down as a fingerprint: texts, numbers and booleans by value,
/// plain lists and objects by their contents, Immutable values and functions by identity (held weakly, so no other
/// value can take their address while the entry lives). A value of any other kind (a class instance, a host object
/// that can change) is not fingerprinted and the call just runs. One argument field, `out` of argument `out_arg`, is
/// where the call reports (an object it only adds to): its numbers' growth and its lists' new items are kept with the
/// answer and replayed on reuse; a call that changes it any other way, or fails, is not kept.
#[derive(PartialEq, Eq, Hash, Clone)]
enum Fp { U, Nl, B(bool), N(u64), S(Rc<str>), P(usize), A(usize), O(usize), K(Rc<str>) }
enum Pin { H(std::rc::Weak<dyn Host>), F(std::rc::Weak<Func>), O(std::rc::Weak<RefCell<Obj>>), A(std::rc::Weak<RefCell<Vec<V>>>) }
impl Pin { fn alive(&self) -> bool { match self { Pin::H(w) => w.strong_count() > 0, Pin::F(w) => w.strong_count() > 0, Pin::O(w) => w.strong_count() > 0, Pin::A(w) => w.strong_count() > 0 } } }
// a value by identity alone (a translated function's bound values: made once, read, not compared by contents)
fn identity(v: &V, fp: &mut Vec<Fp>, pins: &mut Vec<Pin>) -> bool {
    match v {
        V::Obj(o) => { fp.push(Fp::P(Rc::as_ptr(o) as *const u8 as usize)); pins.push(Pin::O(Rc::downgrade(o))); }
        V::Arr(a) => { fp.push(Fp::P(Rc::as_ptr(a) as *const u8 as usize)); pins.push(Pin::A(Rc::downgrade(a))); }
        V::Func(f) => return func_fp(f, fp, pins),
        V::Host(h) => { fp.push(Fp::P(Rc::as_ptr(h) as *const () as usize)); pins.push(Pin::H(Rc::downgrade(h))); }
        x => { let mut p = vec![]; return fingerprint(x, fp, &mut p, 0, None); }
    }
    true
}
// a translated function by what it runs and the identities of what it holds (two closures of one process over the
// same values are the same function to a call); any other function by identity
fn func_fp(f: &Rc<Func>, fp: &mut Vec<Fp>, pins: &mut Vec<Pin>) -> bool {
    if let Func::Proc { f: run, bound, method, .. } = &**f {
        fp.push(Fp::P(*run as usize)); fp.push(Fp::B(*method)); fp.push(Fp::A(bound.len()));
        for b in bound { if let V::Func(g) = b { fp.push(Fp::P(Rc::as_ptr(g) as *const () as usize)); pins.push(Pin::F(Rc::downgrade(g))); } else if !identity(b, fp, pins) { return false; } }
        // (and what it holds now: checked again before a kept answer is given back)
        return held_of(bound).is_some();
    }
    // an app's closure or a host callback: its state and its effects can't be seen, so no answer is reused past it
    if matches!(&**f, Func::Native(_) | Func::Host(_)) { return false; }
    fp.push(Fp::P(Rc::as_ptr(f) as *const () as usize)); pins.push(Pin::F(Rc::downgrade(f))); true
}
fn fingerprint(v: &V, fp: &mut Vec<Fp>, pins: &mut Vec<Pin>, depth: usize, skip: Option<&str>) -> bool {
    if fp.len() > 512 || depth > 6 { return false; }
    match v {
        V::Undef => fp.push(Fp::U), V::Null => fp.push(Fp::Nl), V::Bool(b) => fp.push(Fp::B(*b)),
        V::Num(n) => fp.push(Fp::N(n.to_bits())), V::Str(t) => fp.push(Fp::S(t.clone())),
        V::Host(h) => { if crate::adapters::immutable::as_coll(v).is_none() { return false; } fp.push(Fp::P(Rc::as_ptr(h) as *const () as usize)); pins.push(Pin::H(Rc::downgrade(h))); }
        V::Func(f) => { if !func_fp(f, fp, pins) { return false; } }
        V::Arr(xs) => { let xs = xs.borrow(); fp.push(Fp::A(xs.len())); for x in xs.iter() { if !fingerprint(x, fp, pins, depth + 1, None) { return false; } } }
        V::Obj(o) => {
            let o = o.borrow();
            if o.class.is_some() || o.proto.is_some() || o.pobj.is_some() || o.class_of.is_some() { return false; }
            fp.push(Fp::O(o.keys.len()));
            for (k, x) in o.keys.iter().zip(&o.vals) { fp.push(Fp::K(k.clone())); if Some(&**k) == skip { continue; } if !fingerprint(x, fp, pins, depth + 1, None) { return false; } }
        }
    }
    true
}
// an answer's own fields: keys, and values by identity (numbers, texts and booleans by value)
fn shallow(v: &V) -> Option<Vec<Fp>> {
    let id = |x: &V| match x {
        V::Undef => Fp::U, V::Null => Fp::Nl, V::Bool(b) => Fp::B(*b), V::Num(n) => Fp::N(n.to_bits()), V::Str(t) => Fp::S(t.clone()),
        V::Arr(r) => Fp::P(Rc::as_ptr(r) as *const u8 as usize), V::Obj(r) => Fp::P(Rc::as_ptr(r) as *const u8 as usize),
        V::Func(r) => Fp::P(Rc::as_ptr(r) as *const u8 as usize), V::Host(r) => Fp::P(Rc::as_ptr(r) as *const () as usize) };
    match v {
        V::Obj(o) => { let o = o.borrow(); let mut s = vec![Fp::O(o.keys.len())]; for (k, x) in o.keys.iter().zip(&o.vals) { s.push(Fp::K(k.clone())); s.push(id(x)); } Some(s) }
        V::Arr(xs) => { let xs = xs.borrow(); let mut s = vec![Fp::A(xs.len())]; s.extend(xs.iter().map(id)); Some(s) }
        x => Some(vec![id(x)]),
    }
}
// whether an answer's own fields are still those written down when it was kept (as shallow, without a list made)
fn same_shape(v: &V, shape: &[Fp]) -> bool {
    let id = |x: &V, f: &Fp| match (x, f) {
        (V::Undef, Fp::U) | (V::Null, Fp::Nl) => true, (V::Bool(b), Fp::B(c)) => b == c, (V::Num(n), Fp::N(m)) => n.to_bits() == *m,
        (V::Str(t), Fp::S(u)) => t == u, (V::Arr(r), Fp::P(p)) => Rc::as_ptr(r) as *const u8 as usize == *p,
        (V::Obj(r), Fp::P(p)) => Rc::as_ptr(r) as *const u8 as usize == *p, (V::Func(r), Fp::P(p)) => Rc::as_ptr(r) as *const u8 as usize == *p,
        (V::Host(r), Fp::P(p)) => Rc::as_ptr(r) as *const () as usize == *p, _ => false };
    match v {
        V::Obj(o) => { let o = o.borrow(); if shape.len() != 1 + 2 * o.keys.len() || shape[0] != Fp::O(o.keys.len()) { return false; }
            o.keys.iter().zip(&o.vals).enumerate().all(|(i, (k, x))| matches!(&shape[1 + 2 * i], Fp::K(j) if j == k) && id(x, &shape[2 + 2 * i])) }
        V::Arr(xs) => { let xs = xs.borrow(); shape.len() == 1 + xs.len() && shape[0] == Fp::A(xs.len()) && xs.iter().zip(&shape[1..]).all(|(x, f)| id(x, f)) }
        x => shape.len() == 1 && id(x, &shape[0]),
    }
}
// fingerprint lists used again from call to call (a call inside a call takes its own), so writing one down allocates
// only when an answer is kept with it
thread_local! { static FP_POOL: RefCell<Vec<(Vec<Fp>, Vec<Pin>)>> = const { RefCell::new(Vec::new()) }; }
fn fp_lists() -> (Vec<Fp>, Vec<Pin>) { FP_POOL.with(|p| p.borrow_mut().pop()).unwrap_or_else(|| (Vec::with_capacity(64), Vec::with_capacity(8))) }
fn fp_return(mut fp: Vec<Fp>, mut pins: Vec<Pin>) { fp.clear(); pins.clear(); FP_POOL.with(|p| { let mut p = p.borrow_mut(); if p.len() < 16 { p.push((fp, pins)); } }); }
// what a caller could still see of an argument after the call: a list or object only the argument itself holds (an
// object written into the call, as {...p, context: {}}) may change, so only its parts held elsewhere too are written
// down (and compared before and after)
fn shared_parts(v: &V, fp: &mut Vec<Fp>, depth: usize, held: bool, skip: Option<&str>) -> bool {
    if fp.len() > 512 || depth > 6 { return false; }
    match v {
        V::Arr(xs) => {
            let mine = !held && Rc::strong_count(xs) == 1;
            let xs = xs.borrow(); if !mine { fp.push(Fp::A(xs.len())); } else { fp.push(Fp::U); }
            for x in xs.iter() { if !shared_parts(x, fp, depth + 1, !mine, None) { return false; } }
        }
        V::Obj(o) => {
            let mine = !held && Rc::strong_count(o) == 1;
            let o = o.borrow();
            if o.class.is_some() || o.proto.is_some() || o.pobj.is_some() || o.class_of.is_some() { return false; }
            if mine { fp.push(Fp::U); for (k, x) in o.keys.iter().zip(&o.vals) { if Some(&**k) == skip { continue; } if let V::Host(h) = x { if Rc::strong_count(h) == 1 { continue; } } if !shared_parts(x, fp, depth + 1, false, None) { return false; } } }
            else { fp.push(Fp::O(o.keys.len())); for (k, x) in o.keys.iter().zip(&o.vals) { fp.push(Fp::K(k.clone())); if Some(&**k) == skip { continue; } if !shared_parts(x, fp, depth + 1, true, None) { return false; } } }
        }
        V::Host(h) => { if crate::adapters::immutable::as_coll(v).is_none() { return false; } fp.push(Fp::P(Rc::as_ptr(h) as *const () as usize)); }
        V::Undef => fp.push(Fp::U), V::Null => fp.push(Fp::Nl), V::Bool(b) => fp.push(Fp::B(*b)),
        V::Num(n) => fp.push(Fp::N(n.to_bits())), V::Str(t) => fp.push(Fp::S(t.clone())),
        V::Func(g) => fp.push(Fp::P(Rc::as_ptr(g) as *const () as usize)),
    }
    true
}
thread_local! { static KEPT: RefCell<std::collections::HashMap<Vec<Fp>, Reused, KeyHash>> = RefCell::new(Default::default()); }
/// how many answers are kept now (at most 8,192; the store starts again when full)
pub fn reused_kept() -> usize { KEPT.with(|m| m.borrow().len()) }
struct Reused { pins: Vec<Pin>, answer: V, shape: Vec<Fp>, nums: Vec<(Rc<str>, f64)>, items: Vec<(Rc<str>, Vec<V>)>, held: u64, links: Vec<(Rc<str>, Rc<str>)>, module: Vec<(Rc<str>, V, u64)> }
thread_local! { static UNSTEADY: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }
/// a read of something outside the call's arguments that may answer differently next time (the clock, random
/// numbers, any host global): a call that made one keeps no answer
pub fn unsteady() { UNSTEADY.with(|c| c.set(c.get().wrapping_add(1))); }
fn unsteady_count() -> u64 { UNSTEADY.with(|c| c.get()) }
fn mix(h: u64, x: u64) -> u64 { (h ^ x).wrapping_mul(0x100000001b3).rotate_left(5) }
fn text_hash(t: &str) -> u64 { t.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }
// what a function holds, as far as an answer can depend on it: lists, maps and sets by length and items, records by
// their fields, translated functions by what they hold in turn, texts and numbers by value, Immutable values by
// identity (they don't change). false (keep and give nothing) for a function whose code isn't translated (an app's
// closure or a host callback: its own state and its effects can't be seen), a getter, or more than a bounded walk
fn held_sig(v: &V, depth: usize, h: &mut u64, budget: &mut u32, seen: &mut Seen) -> bool {
    if *budget == 0 || depth > 8 { return false; }
    *budget -= 1;
    // each container once (a closure holding itself, a record holding its parent, one record held twice): later
    // meetings by identity alone
    let at = match v { V::Arr(r) => Rc::as_ptr(r) as *const u8 as usize, V::Obj(r) => Rc::as_ptr(r) as *const u8 as usize,
        V::Func(r) => Rc::as_ptr(r) as *const u8 as usize, V::Host(r) => Rc::as_ptr(r) as *const () as *const u8 as usize, _ => 0 };
    if at != 0 && !seen.first(at) { *h = mix(*h, at as u64); return true; }
    match v {
        V::Undef => *h = mix(*h, 1), V::Null => *h = mix(*h, 2), V::Bool(b) => *h = mix(*h, 3 + *b as u64),
        V::Num(x) => *h = mix(*h, x.to_bits()), V::Str(t) => *h = mix(*h, t.as_ptr() as u64 ^ ((t.len() as u64) << 48)),
        V::Func(f) => match &**f {
            Func::Proc { f: run, bound, .. } => { *h = mix(*h, *run as usize as u64); for b in bound { if !held_sig(b, depth + 1, h, budget, seen) { return false; } } }
            Func::Builtin(name) => *h = mix(*h, text_hash(name)),
            Func::Native(_) | Func::Host(_) => return false,
        },
        V::Arr(a) => { *h = mix(*h, Rc::as_ptr(a) as *const u8 as u64); let a = a.borrow(); *h = mix(*h, a.len() as u64); for x in a.iter() { if !held_sig(x, depth + 1, h, budget, seen) { return false; } } }
        V::Obj(o) => {
            *h = mix(*h, Rc::as_ptr(o) as *const u8 as u64);
            let o = o.borrow();
            if !o.getters.is_empty() { return false; }
            *h = mix(*h, o.keys.len() as u64);
            for (k, x) in o.keys.iter().zip(&o.vals) { *h = mix(*h, k.as_ptr() as u64 ^ ((k.len() as u64) << 48)); if !held_sig(x, depth + 1, h, budget, seen) { return false; } }
        }
        V::Host(r) => {
            *h = mix(*h, Rc::as_ptr(r) as *const () as *const u8 as u64);
            if crate::adapters::immutable::as_coll(v).is_some() { return true; }
            let any = r.as_any();
            // a variable a closure captured before it was set: what it holds now
            if let Some(c) = any.downcast_ref::<LateCell>() { let x = c.0.borrow().clone(); return held_sig(&x, depth + 1, h, budget, seen); }
            if let Some(m) = any.downcast_ref::<crate::adapters::js::MapV>() { let es = m.entries.borrow(); *h = mix(*h, es.len() as u64); for (k, x) in es.iter() { if !held_sig(k, depth + 1, h, budget, seen) || !held_sig(x, depth + 1, h, budget, seen) { return false; } } }
            else if let Some(st) = any.downcast_ref::<crate::adapters::js::SetV>() { let xs = st.items.borrow(); *h = mix(*h, xs.len() as u64); for x in xs.iter() { if !held_sig(x, depth + 1, h, budget, seen) { return false; } } }
            else if crate::adapters::js::big(v).is_none() && !crate::adapters::js::is_symbol(v) { return false; }
        }
    }
    true
}
// addresses met on one walk (open addressing, slots stamped with the walk's number so nothing is cleared; the walk's
// bound keeps it under half full)
struct Seen { slots: Vec<(usize, u32)>, walk: u32 }
impl Seen { fn first(&mut self, at: usize) -> bool { let mut i = (at >> 4).wrapping_mul(0x9E3779B1) & 2047; loop { let (a, w) = self.slots[i]; if w != self.walk { self.slots[i] = (at, self.walk); return true; } if a == at { return false; } i = (i + 1) & 2047; } } }
thread_local! { static SEEN: RefCell<Seen> = RefCell::new(Seen { slots: vec![(0, 0); 2048], walk: 0 }); }
fn held_of(bound: &[V]) -> Option<u64> {
    let (mut h, mut budget) = (0u64, 1024u32);
    SEEN.with(|sn| { let mut seen = sn.borrow_mut(); seen.walk = seen.walk.wrapping_add(1); if seen.walk == 0 { seen.slots.fill((0, 0)); seen.walk = 1; }
        for x in bound { if !held_sig(x, 0, &mut h, &mut budget, &mut seen) { return None; } } Some(()) })?;
    Some(h)
}
// a copy of a kept answer, so what a caller does to the answer it got (as JavaScript makes it fresh on each call)
// reaches neither the kept one nor the next caller's: plain records and lists copied, anything else shared
fn fresh(v: &V, depth: usize, budget: &mut u32) -> Option<V> {
    if *budget == 0 || depth > 8 { return None; }
    *budget -= 1;
    Some(match v {
        V::Arr(a) => { let a = a.borrow(); let mut xs = Vec::with_capacity(a.len()); for x in a.iter() { xs.push(fresh(x, depth + 1, budget)?); } arr(xs) }
        V::Obj(o) => {
            let ob = o.borrow();
            if ob.class.is_some() || ob.proto.is_some() || ob.pobj.is_some() || ob.class_of.is_some() || ob.proto_of.is_some() || !ob.getters.is_empty() { return None; }
            let mut c = Obj::default(); c.keys = ob.keys.clone(); c.vals = Vec::with_capacity(ob.vals.len());
            for x in ob.vals.iter() { c.vals.push(fresh(x, depth + 1, budget)?); }
            V::Obj(Rc::new(RefCell::new(c)))
        }
        x => x.clone(),
    })
}
fn fresh_of(v: &V) -> Option<V> { let mut b = 4096u32; fresh(v, 0, &mut b) }
// the report object's fields as they stand: numbers by value, lists by identity and length, anything else by identity
fn report_state(out: &V) -> Option<Vec<(Rc<str>, V, usize)>> {
    let V::Obj(o) = out else { return None };
    Some(o.borrow().keys.iter().zip(&o.borrow().vals).map(|(k, x)| (k.clone(), x.clone(), if let V::Arr(xs) = x { xs.borrow().len() } else { 0 })).collect())
}
thread_local! { static REUSE_ON: std::cell::Cell<bool> = const { std::cell::Cell::new(true) }; }
/// answers reused (the default) or every call run (checks compare the two)
pub fn reuse_answers(on: bool) { REUSE_ON.with(|c| c.set(on)); }
// what functions hold, by the identities of their bound values, while a reused call is running: what a function holds
// can change only while code runs, which is inside a call not reused (each walks again as it ends and puts its walk
// here) or outside every reused call (the cache is emptied when the outermost one ends)
thread_local! { static HELD_NOW: RefCell<(u32, Vec<(u64, Option<u64>)>)> = const { RefCell::new((0, Vec::new())) }; }
fn bound_key(bound: &[V]) -> u64 { bound.iter().fold(bound.len() as u64, |h, x| mix(h, match x { V::Arr(r) => Rc::as_ptr(r) as *const u8 as u64, V::Obj(r) => Rc::as_ptr(r) as *const u8 as u64,
    V::Func(r) => Rc::as_ptr(r) as *const u8 as u64, V::Host(r) => Rc::as_ptr(r) as *const () as *const u8 as u64, V::Num(n) => n.to_bits(), V::Str(t) => t.as_ptr() as u64 ^ t.len() as u64, V::Bool(b) => 3 + *b as u64, V::Null => 2, V::Undef => 1 })) }
fn held_cached(bound: &[V]) -> Option<u64> {
    let key = bound_key(bound);
    if let Some(h) = HELD_NOW.with(|c| { let c = c.borrow(); if c.0 > 1 { c.1.iter().find(|(k, _)| *k == key).map(|(_, h)| *h) } else { None } }) { return h; }
    let h = held_of(bound);
    held_put(key, h); h
}
fn held_put(key: u64, h: Option<u64>) { HELD_NOW.with(|c| { let mut c = c.borrow_mut(); if let Some(e) = c.1.iter_mut().find(|(k, _)| *k == key) { e.1 = h; } else if c.1.len() < 64 { c.1.push((key, h)); } }); }
struct ReuseDepth;
impl ReuseDepth { fn enter() -> ReuseDepth { HELD_NOW.with(|c| c.borrow_mut().0 += 1); ReuseDepth } }
impl Drop for ReuseDepth { fn drop(&mut self) { HELD_NOW.with(|c| { let mut c = c.borrow_mut(); c.0 -= 1; if c.0 == 0 { c.1.clear(); } }); } }
pub fn reuse_call(site: usize, bound: &[V], args: &[V], out_arg: usize, out: &'static str, f: ProcFn) -> R {
    if reads_tracked() || !REUSE_ON.with(|c| c.get()) { return f(bound, args); }
    // a place whose answers have not been reused for a long run of calls (every input new, as with a new schema each
    // time) is tried on one call in 32 only, until an answer is reused there again
    thread_local! { static RUN: RefCell<std::collections::HashMap<usize, (u32, u32), KeyHash>> = RefCell::new(Default::default()); }
    let skip = RUN.with(|r| { let mut r = r.borrow_mut(); let e = r.entry(site).or_insert((0, 0)); e.1 = e.1.wrapping_add(1); e.0 > 1024 && e.1 % 32 != 0 });
    if skip { return f(bound, args); }
    let missed = |hit: bool| RUN.with(|r| { if let Some(e) = r.borrow_mut().get_mut(&site) { e.0 = if hit { 0 } else { e.0.saturating_add(1) }; } });
    let (mut fp, mut pins) = fp_lists();
    // the place in the code, then what the function holds (each bound value by identity)
    fp.push(Fp::P(site)); fp.push(Fp::A(bound.len()));
    let mut ok = true;
    for x in bound { if !identity(x, &mut fp, &mut pins) { ok = false; break; } }
    if ok { for (i, a) in args.iter().enumerate() { if !fingerprint(a, &mut fp, &mut pins, 0, if i == out_arg { Some(out) } else { None }) { ok = false; break; } } }
    if !ok { fp_return(fp, pins); return f(bound, args); }
    // what the function holds now (its handler lists, records, closures): none when it holds a function whose code isn't
    // translated, as an app's closure may read state no argument shows and have effects a reused answer would skip
    let _depth = ReuseDepth::enter();
    let Some(held) = held_cached(bound) else { fp_return(fp, pins); return f(bound, args) };
    let report = match args.get(out_arg).map(|p| member_lit(p, out)).transpose() { Ok(r) => r.unwrap_or(V::Undef), Err(e) => { fp_return(fp, pins); return Err(e); } };
    // a kept answer whose own fields a caller has set since is not given again (its fields are compared by identity:
    // a list in it may be the report's own, which grows); the report's growth is replayed in place
    let hit = KEPT.with(|m| {
        let m = m.borrow();
        let Some(e) = m.get(&fp) else { return None };
        if !e.pins.iter().all(Pin::alive) || !same_shape(&e.answer, &e.shape) || e.held != held { return None; }
        // the module state it read, as it is now
        if !module_same(&e.module) { return None; }
        // (a call not reused that this one runs inside depends on that state too)
        if !e.module.is_empty() { MODULE_READS.with(|m| { let mut m = m.borrow_mut(); if m.0 > 0 { for r in &e.module { if !m.1.iter().any(|(q, _, _)| *q == r.0) { m.1.push(r.clone()); } } } }); }
        // the answer handed out is a fresh copy (JavaScript makes it anew each call); its fields that were the report's
        // lists are this call's report lists, as the answer names them
        let answer = fresh_of(&e.answer)?;
        match &report {
            V::Obj(o) => {
                let items: Vec<(Rc<str>, Vec<V>)> = e.items.iter().map(|(k, xs)| xs.iter().map(fresh_of).collect::<Option<Vec<V>>>().map(|xs| (k.clone(), xs))).collect::<Option<_>>()?;
                let mut o = o.borrow_mut();
                for (k, d) in &e.nums { if let Some(i) = o.keys.iter().position(|x| x == k) { if let V::Num(n) = o.vals[i] { o.vals[i] = V::Num(n + d); } } }
                for (k, xs) in items { if let Some(i) = o.keys.iter().position(|x| *x == k) { if let V::Arr(l) = &o.vals[i] { l.borrow_mut().extend(xs); } } }
                if let V::Obj(a) = &answer { let mut a = a.borrow_mut();
                    for (ak, rk) in &e.links { if let (Some(i), Some(j)) = (a.keys.iter().position(|x| x == ak), o.keys.iter().position(|x| x == rk)) { a.vals[i] = o.vals[j].clone(); } } }
                Some(answer)
            }
            V::Undef => Some(answer),
            _ => None,
        }
    });
    missed(hit.is_some());
    if let Some(answer) = hit { fp_return(fp, pins); return Ok(answer); }
    let r = reuse_miss(fp, pins, bound, args, out_arg, out, report, f);
    r
}
#[allow(clippy::too_many_arguments)]
fn reuse_miss(fp: Vec<Fp>, pins: Vec<Pin>, bound: &[V], args: &[V], out_arg: usize, out: &'static str, report: V, f: ProcFn) -> R {
    // each way out that keeps nothing gives the lists back
    macro_rules! give { ($e:expr) => {{ fp_return(fp, pins); return $e; }} }
    let seen_before = { let mut s = vec![]; for (i, a) in args.iter().enumerate() { if !shared_parts(a, &mut s, 0, false, if i == out_arg { Some(out) } else { None }) { give!(f(bound, args)) } } s };
    let before = if matches!(report, V::Undef) { Some(vec![]) } else { report_state(&report) };
    let steady = unsteady_count();
    let from = MODULE_READS.with(|m| { let mut m = m.borrow_mut(); m.0 += 1; m.1.len() });
    let ran = f(bound, args);
    let module: Vec<(Rc<str>, V, u64)> = MODULE_READS.with(|m| { let mut m = m.borrow_mut(); m.0 -= 1; let r = m.1[from.min(m.1.len())..].to_vec(); if m.0 == 0 { m.1.clear(); } r });
    let answer = match ran { Ok(a) => a, Err(e) => give!(Err(e)) };
    if unsteady_count() != steady { give!(Ok(answer)) }
    // module state the call read and changed (a list it pushed to): an effect a reused answer would skip
    if !module_same(&module) { give!(Ok(answer)) }
    // with no report (a pure function's answers) only a plain answer (text, number, boolean) is kept: a value made
    // fresh each time stays fresh, as code may tell two of them apart
    if out_arg == usize::MAX && !matches!(answer, V::Undef | V::Null | V::Bool(_) | V::Num(_) | V::Str(_)) { give!(Ok(answer)) }
    let Some(before) = before else { give!(Ok(answer)) };
    let after = if matches!(report, V::Undef) { Some(vec![]) } else { report_state(&report) };
    let Some(after) = after else { give!(Ok(answer)) };
    if after.len() != before.len() { give!(Ok(answer)) }
    let (mut nums, mut items) = (vec![], vec![]);
    for ((k, b, bl), (k2, a, al)) in before.iter().zip(&after) {
        if k != k2 { give!(Ok(answer)) }
        match (b, a) {
            (V::Num(x), V::Num(y)) => if x != y { nums.push((k.clone(), y - x)); },
            (V::Arr(x), V::Arr(y)) if Rc::ptr_eq(x, y) && al >= bl => if al > bl { items.push((k.clone(), y.borrow()[*bl..].to_vec())); },
            _ => if !strict_eq(b, a) { give!(Ok(answer)) },
        }
    }
    // the call left what its caller can still see of its arguments as it was (apart from what it reported)
    if shallow(&answer).is_none() { give!(Ok(answer)) }
    let mut a2 = vec![];
    for (i, a) in args.iter().enumerate() { if !shared_parts(a, &mut a2, 0, false, if i == out_arg { Some(out) } else { None }) { give!(Ok(answer)) } }
    if a2 != seen_before { give!(Ok(answer)) }

    // (what the function holds now; the answer kept is a copy only this store sees, its report lists named by key)
    let held = held_of(bound);
    held_put(bound_key(bound), held);
    let Some(held) = held else { give!(Ok(answer)) };
    let links: Vec<(Rc<str>, Rc<str>)> = match &answer { V::Obj(a) => a.borrow().keys.iter().zip(&a.borrow().vals).filter_map(|(k, x)| {
        let V::Arr(x) = x else { return None }; after.iter().find(|(_, r, _)| matches!(r, V::Arr(y) if Rc::ptr_eq(x, y))).map(|(rk, _, _)| (k.clone(), rk.clone())) }).collect(), _ => vec![] };
    let Some(kept) = fresh_of(&answer) else { give!(Ok(answer)) };
    let Some(items) = items.iter().map(|(k, xs)| xs.iter().map(fresh_of).collect::<Option<Vec<V>>>().map(|xs| (k.clone(), xs))).collect::<Option<Vec<_>>>() else { give!(Ok(answer)) };
    let Some(shape) = shallow(&kept) else { give!(Ok(answer)) };
    KEPT.with(|m| { let mut m = m.borrow_mut(); if m.len() >= 8192 { m.clear(); } m.insert(fp, Reused { pins, answer: kept, shape, nums, items, held, links, module }); });
    Ok(answer)
}


// reuse of a call's answer stays right when what the call can read changes in place (Dec 28 2026: published 0.3.0 gave
// old answers for the first four): a held app closure's own state, its effects, a held record changed, an answer its
// caller changed; also the clock, a captured variable set later, a held JS Map changed
#[cfg(test)]
mod reuse_in_place {
    use super::*;
    use std::cell::Cell;
    thread_local! { static RUNS: Cell<u32> = const { Cell::new(0) }; }
    // checks(value, params{output}) as a validator runs its handlers: each check answering true adds an error to the report
    fn checks(bound: &[V], args: &[V]) -> R {
        RUNS.with(|c| c.set(c.get() + 1));
        let out = member_lit(&args[1], "output")?;
        if let V::Arr(cs) = bound_arg(bound, 0) { for c in cs.borrow().iter().filter(|c| matches!(c, V::Func(_))) {
            if truthy(&call(c, &[args[0].clone()])?) {
                if let V::Arr(es) = member_lit(&out, "errors")? { es.borrow_mut().push(obj(vec![("error", s("bad"))])); }
                let k = to_num(&member_lit(&out, "errCount")?)?; put(&out, &s("errCount"), n(k + 1.0))?;
            } } }
        Ok(obj(vec![("valid", V::Bool(to_num(&member_lit(&out, "errCount")?)? == 0.0)), ("errors", member_lit(&out, "errors")?)]))
    }
    fn site(i: usize) -> usize { 0x5e7e_0000 + i }
    fn params() -> V { obj(vec![("output", obj(vec![("errors", arr(vec![])), ("errCount", n(0.0))]))]) }
    fn run(i: usize, list: &V, value: &V) -> V { reuse_call(site(i), &[list.clone()], &[value.clone(), params()], 1, "output", checks).unwrap_or_else(|_| panic!("threw")) }
    fn errs(a: &V) -> usize { if let Ok(V::Arr(es)) = member_lit(a, "errors") { es.borrow().len() } else { 99 } }
    fn proc_of(f: ProcFn, bound: Vec<V>) -> V { proc_value(f, bound, "check") }
    fn runs() -> u32 { RUNS.with(|c| c.get()) }
    fn deny(bound: &[V], args: &[V]) -> R { Ok(V::Bool(strict_eq(&args[0], &member_lit(&bound_arg(bound, 0), "deny")?))) }
    fn never(_: &[V], _: &[V]) -> R { Ok(V::Bool(false)) }
    fn late_check(bound: &[V], args: &[V]) -> R { let held = match bound_arg(bound, 0) { V::Host(h) => h.as_any().downcast_ref::<LateCell>().map(|c| c.0.borrow().clone()).unwrap_or(V::Undef), x => x }; Ok(V::Bool(strict_eq(&args[0], &member_lit(&held, "deny")?))) }
    fn clock_check(_: &[V], _: &[V]) -> R { let _ = time_now()?; Ok(V::Bool(false)) }

    #[test]
    fn unchanged_is_reused() {
        let list = arr(vec![proc_of(never, vec![])]);
        let r0 = runs(); run(0, &list, &s("x")); run(0, &list, &s("x"));
        assert_eq!(runs() - r0, 1, "a call with nothing changed runs once");
    }
    #[test]
    fn app_closure_state_and_effects() {
        let strict = Rc::new(Cell::new(false)); let calls = Rc::new(Cell::new(0));
        let (st, cl) = (strict.clone(), calls.clone());
        let f = V::Func(Rc::new(Func::Native(Rc::new(move |_| { cl.set(cl.get() + 1); Ok(V::Bool(st.get())) }))));
        let list = arr(vec![f]);
        assert_eq!(errs(&run(1, &list, &s("x"))), 0);
        strict.set(true);
        assert_eq!(errs(&run(1, &list, &s("x"))), 1, "an app closure's own state changed");
        run(1, &list, &s("x"));
        assert_eq!(calls.get(), 3, "an app closure is called every time, as its effects can't be skipped");
    }
    #[test]
    fn held_record_changed() {
        let cfg = obj(vec![("deny", s("zz"))]);
        let list = arr(vec![proc_of(deny, vec![cfg.clone()])]);
        assert_eq!(errs(&run(2, &list, &s("xy"))), 0);
        put(&cfg, &s("deny"), s("xy")).unwrap_or_else(|_| panic!("threw"));
        assert_eq!(errs(&run(2, &list, &s("xy"))), 1, "a record a held function holds changed in place");
        let more = arr(vec![]);
        let list2 = arr(vec![proc_of(never, vec![]), more.clone()]);
        let r0 = runs(); run(3, &list2, &s("q"));
        if let V::Arr(m) = &more { m.borrow_mut().push(n(1.0)); }
        run(3, &list2, &s("q"));
        assert_eq!(runs() - r0, 2, "a held list changed in place");
    }
    #[test]
    fn answer_changed_by_caller() {
        let list = arr(vec![proc_of(deny, vec![obj(vec![("deny", s("b"))])])]);
        let a1 = run(4, &list, &s("b"));
        if let Ok(V::Arr(es)) = member_lit(&a1, "errors") { es.borrow_mut().push(s("mine")); }
        if let Ok(V::Arr(es)) = member_lit(&a1, "errors") { if let Some(V::Obj(e)) = es.borrow().first() { e.borrow_mut().set("error", s("changed")); } }
        let a2 = run(4, &list, &s("b"));
        assert!(matches!(member_lit(&member_lit(&a2, "errors").unwrap_or_else(|_| panic!("threw")), "0"), Ok(V::Obj(e)) if matches!(e.borrow().get("error"), Some(V::Str(t)) if &*t == "bad")), "nor what it did to a record in it");
        assert_eq!(errs(&a2), 1, "what a caller did to an answer it got reaches no later caller");
        assert!(matches!(member_lit(&a2, "valid"), Ok(V::Bool(false))));
        assert!(!same_value(&a1, &a2), "each call answers a fresh object");
    }
    #[test]
    fn report_list_is_this_calls() {
        let list = arr(vec![proc_of(deny, vec![obj(vec![("deny", s("b"))])])]);
        run(5, &list, &s("b"));
        let p = params(); let out = member_lit(&p, "output").unwrap_or_else(|_| panic!("threw"));
        let a = reuse_call(site(5), &[list.clone()], &[s("b"), p.clone()], 1, "output", checks).unwrap_or_else(|_| panic!("threw"));
        assert!(same_value(&member_lit(&a, "errors").unwrap_or_else(|_| panic!("threw")), &member_lit(&out, "errors").unwrap_or_else(|_| panic!("threw"))), "the answer's errors are this call's report list");
        assert_eq!(errs(&a), 1);
    }
    #[test]
    fn clock_read_keeps_nothing() {
        let list = arr(vec![proc_of(clock_check, vec![])]);
        let r0 = runs(); run(6, &list, &s("x")); run(6, &list, &s("x"));
        assert_eq!(runs() - r0, 2, "a call that read the clock is run again");
    }
    #[test]
    fn captured_variable_set_later() {
        let cell = late_cell();
        let list = arr(vec![proc_of(late_check, vec![V::Host(cell.clone())])]);
        late_set(&cell, &obj(vec![("deny", s("zz"))]));
        assert_eq!(errs(&run(7, &list, &s("xy"))), 0);
        late_set(&cell, &obj(vec![("deny", s("xy"))]));
        assert_eq!(errs(&run(7, &list, &s("xy"))), 1, "a variable a held closure captured was set again");
    }
    fn module_check(_: &[V], args: &[V]) -> R { Ok(V::Bool(strict_eq(&args[0], &property(&app_state(), &s("t_deny_value"))?))) }
    fn module_push(_: &[V], _: &[V]) -> R { if let V::Arr(l) = property(&app_state(), &s("t_calls_value"))? { l.borrow_mut().push(n(1.0)); } Ok(V::Bool(false)) }
    #[test]
    fn module_variable_set_again() {
        put(&app_state(), &s("t_deny_value"), s("zz")).unwrap_or_else(|_| panic!("threw"));
        let list = arr(vec![proc_of(module_check, vec![])]);
        run(9, &list, &s("xy")); assert_eq!(errs(&run(9, &list, &s("xy"))), 0);
        put(&app_state(), &s("t_deny_value"), s("xy")).unwrap_or_else(|_| panic!("threw"));
        assert_eq!(errs(&run(9, &list, &s("xy"))), 1, "a module variable another function set");
    }
    #[test]
    fn module_list_pushed_by_the_call() {
        let calls = arr(vec![]);
        put(&app_state(), &s("t_calls_value"), calls.clone()).unwrap_or_else(|_| panic!("threw"));
        let list = arr(vec![proc_of(module_push, vec![])]);
        for _ in 0..3 { run(10, &list, &s("x")); }
        assert!(matches!(&calls, V::Arr(l) if l.borrow().len() == 3), "a call that changed module state is run every time");
    }
    #[test]
    fn held_js_map_changed() {
        let m = crate::adapters::port("js.new.Map", &[], "").unwrap_or_else(|_| panic!("threw"));
        let list = arr(vec![proc_of(never, vec![]), m.clone()]);
        let r0 = runs(); run(8, &list, &s("x"));
        method_call(&m, &s("set"), &[s("k"), n(1.0)], false, false, "m.set").unwrap_or_else(|_| panic!("threw"));
        run(8, &list, &s("x"));
        assert_eq!(runs() - r0, 2, "a held Map changed in place");
    }
}
