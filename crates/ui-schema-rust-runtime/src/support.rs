//! The values the typed API passes in and out, and how they cross into the translated library.
//!
//! Hand-written (not generated): part of the release template in convert/src/steps/writers/rust-api/. The translated
//! library keeps JavaScript's value model (see `crate::rt::V`), because that is what its tests and recordings prove;
//! this module is the one place that model meets plain Rust types.
use crate::adapters::immutable as im;
use crate::rt::{self, V};
use std::cell::Cell;
use std::fmt;
use std::rc::Rc;

/// What a translated function threw: the JavaScript error's class (`TypeError`, `Error` ...) and message, or, when the
/// original threw something that isn't an `Error`, that value.
#[derive(Clone)]
pub struct Error {
    /// the error's class name, such as `TypeError`; empty when the thrown value isn't an `Error`
    pub class: String,
    /// the error's message
    pub message: String,
    thrown: Value,
}

impl Error {
    /// The value the original code threw, as it is.
    pub fn thrown(&self) -> &Value { &self.thrown }
    #[doc(hidden)]
    pub fn from_v(v: V) -> Error {
        let class = match &v { V::Obj(o) => o.borrow().class.clone().unwrap_or_default(), _ => String::new() };
        let message = match &v { V::Obj(_) => rt::get(&v, "message").ok().and_then(|m| rt::to_str(&m).ok()).unwrap_or_default(), _ => rt::to_str(&v).unwrap_or_default() };
        Error { class, message, thrown: Value(v) }
    }
    #[doc(hidden)]
    pub fn wrong_type(want: &str, got: &V) -> Error {
        let got = rt::to_str(&rt::type_of(got)).unwrap_or_default();
        let message = format!("expected {want}, got {got}");
        Error { class: "TypeError".into(), thrown: Value(rt::type_error(&message)), message }
    }
}
impl fmt::Debug for Error { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}: {}", if self.class.is_empty() { "thrown" } else { &self.class }, self.message) } }
impl fmt::Display for Error { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { fmt::Debug::fmt(self, f) } }
impl std::error::Error for Error {}

/// A result of the translated library.
pub type Result<T> = std::result::Result<T, Error>;

/// A JSON Pointer key: an object property name or an array index.
#[derive(Clone, Debug, PartialEq)]
pub enum Key {
    /// a property name
    Name(String),
    /// an array index (JavaScript numbers are `f64`)
    Index(f64),
}
impl From<&str> for Key { fn from(x: &str) -> Key { Key::Name(x.to_string()) } }
impl From<String> for Key { fn from(x: String) -> Key { Key::Name(x) } }
impl From<f64> for Key { fn from(x: f64) -> Key { Key::Index(x) } }
impl From<usize> for Key { fn from(x: usize) -> Key { Key::Index(x as f64) } }
impl From<i32> for Key { fn from(x: i32) -> Key { Key::Index(x as f64) } }

/// Any value of the translated library: JSON values, `undefined`, functions, and the immutable collections
/// (List, Map, OrderedMap, Set, Record) UI Schema keeps schemas and form data in.
///
/// `Value` is cheap to clone (shared, like a JavaScript reference) and is not `Send`: keep one library's values on one
/// thread.
#[derive(Clone)]
pub struct Value(#[doc(hidden)] pub V);

impl Value {
    /// `undefined`
    pub fn undefined() -> Value { Value(V::Undef) }
    /// `null`
    pub fn null() -> Value { Value(V::Null) }
    /// Parses JSON into plain values (arrays and objects, as `JSON.parse` makes them).
    pub fn from_json(text: &str) -> Result<Value> {
        let j = crate::bridge::parse_json(text).map_err(|m| Error::from_v(rt::error("SyntaxError", &m)))?;
        Ok(Value(plain(&j)))
    }
    /// Parses JSON into immutable collections (objects become OrderedMap, arrays List), as UI Schema's
    /// `createOrderedMap` / Immutable's `fromJS` keep a schema.
    pub fn immutable_from_json(text: &str) -> Result<Value> {
        direct_ordered(text).map(Value).map_err(|m| Error::from_v(rt::error("SyntaxError", &m)))
    }
    /// The value as JSON text, as `JSON.stringify` writes it (immutable collections as their plain form; `undefined`
    /// and functions inside objects are left out).
    pub fn to_json(&self) -> String { let mut out = String::new(); write(&self.0, &mut out); out }
    /// Whether this is `undefined`.
    pub fn is_undefined(&self) -> bool { matches!(self.0, V::Undef) }
    /// Whether this is `null` or `undefined`.
    pub fn is_nullish(&self) -> bool { matches!(self.0, V::Undef | V::Null) }
    /// The text, when this is a string.
    pub fn as_str(&self) -> Option<String> { if let V::Str(t) = &self.0 { Some(t.to_string()) } else { None } }
    /// The number, when this is a number.
    pub fn as_f64(&self) -> Option<f64> { if let V::Num(x) = self.0 { Some(x) } else { None } }
    /// The boolean, when this is a boolean.
    pub fn as_bool(&self) -> Option<bool> { if let V::Bool(x) = self.0 { Some(x) } else { None } }
    /// JavaScript truthiness.
    pub fn truthy(&self) -> bool { rt::truthy(&self.0) }
    /// `typeof` of the value.
    pub fn type_of(&self) -> String { rt::to_str(&rt::type_of(&self.0)).unwrap_or_default() }
    /// A property of an object, a key of an immutable Map or Record, or an index of an array or List;
    /// `undefined` when it isn't there.
    pub fn get(&self, key: impl Into<Key>) -> Value {
        let k = match key.into() { Key::Name(t) => rt::s(&t), Key::Index(i) => rt::n(i) };
        if im::is_imm(&self.0) { return Value(im::get(&self.0, &k, &V::Undef).unwrap_or(V::Undef)); }
        Value(rt::property(&self.0, &k).unwrap_or(V::Undef))
    }
    /// Follows a path of keys (`get` at each step).
    pub fn get_in<K: Into<Key>>(&self, path: impl IntoIterator<Item = K>) -> Value { path.into_iter().fold(self.clone(), |v, k| v.get(k)) }
    /// The items of an array, List or Set, or the values of a Map or object, in order.
    pub fn items(&self) -> Vec<Value> {
        if let Some(xs) = im::values(&self.0) { return xs.into_iter().map(Value).collect(); }
        match &self.0 { V::Arr(xs) => xs.borrow().iter().cloned().map(Value).collect(), V::Obj(o) => o.borrow().vals.iter().cloned().map(Value).collect(), _ => vec![] }
    }
    /// Number of items (array/List/Set length, Map/object key count).
    pub fn len(&self) -> usize { if let Some(n) = im::size(&self.0) { return n; } match &self.0 { V::Arr(xs) => xs.borrow().len(), V::Obj(o) => o.borrow().keys.len(), _ => 0 } }
    /// Whether `len()` is 0.
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    /// Calls this value as a function.
    pub fn call(&self, args: &[Value]) -> Result<Value> { run(|| rt::call(&self.0, &args.iter().map(|a| a.0.clone()).collect::<Vec<_>>())) }
    /// Calls a method of this value (`value.name(...args)`).
    pub fn call_method(&self, name: &str, args: &[Value]) -> Result<Value> {
        run(|| rt::method_call(&self.0, &rt::s(name), &args.iter().map(|a| a.0.clone()).collect::<Vec<_>>(), false, false, name))
    }
    /// A plain array of the values.
    pub fn array(items: impl IntoIterator<Item = Value>) -> Value { Value(rt::arr(items.into_iter().map(|v| v.0).collect())) }
    /// An immutable List of the values.
    pub fn list(items: impl IntoIterator<Item = Value>) -> Value { Value(im::list(items.into_iter().map(|v| v.0).collect())) }
    /// An immutable OrderedMap with string keys, in the order given.
    pub fn ordered_map<K: AsRef<str>>(entries: impl IntoIterator<Item = (K, Value)>) -> Value { Value(im::map(true, entries.into_iter().map(|(k, v)| (rt::s(k.as_ref()), v.0)).collect())) }
    /// A function the library can call, made from a Rust closure.
    pub fn function(f: impl Fn(&[Value]) -> Result<Value> + 'static) -> Value {
        Value(rt::native(move |args: &[V]| f(&args.iter().cloned().map(Value).collect::<Vec<_>>()).map(|v| v.0).map_err(|e| e.thrown.0.clone())))
    }
    /// Value equality as Immutable's `is` sees it (deep for immutable collections, `===` otherwise).
    pub fn equals(&self, other: &Value) -> bool { im::is(&self.0, &other.0) }
}
impl fmt::Debug for Value { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { if self.is_undefined() { f.write_str("undefined") } else { f.write_str(&self.to_json()) } } }
impl PartialEq for Value { fn eq(&self, other: &Value) -> bool { self.equals(other) } }
impl From<&str> for Value { fn from(x: &str) -> Value { Value(rt::s(x)) } }
impl From<String> for Value { fn from(x: String) -> Value { Value(rt::s(&x)) } }
impl From<f64> for Value { fn from(x: f64) -> Value { Value(rt::n(x)) } }
impl From<i32> for Value { fn from(x: i32) -> Value { Value(rt::n(x as f64)) } }
impl From<bool> for Value { fn from(x: bool) -> Value { Value(V::Bool(x)) } }
impl From<Key> for Value { fn from(k: Key) -> Value { match k { Key::Name(t) => Value(rt::s(&t)), Key::Index(i) => Value(rt::n(i)) } } }
impl<T: Into<Value>> From<Option<T>> for Value { fn from(x: Option<T>) -> Value { x.map(Into::into).unwrap_or_else(Value::undefined) } }

fn plain(j: &crate::bridge::J) -> V {
    use crate::bridge::J;
    match j {
        J::Null => V::Null, J::Bool(b) => V::Bool(*b), J::Num(x) => rt::n(*x), J::Str(t) => rt::s(t),
        J::Arr(xs) => rt::arr(xs.iter().map(plain).collect()),
        J::Obj(es) => { let mut o = rt::Obj::default(); for (k, v) in es { o.set(k, plain(v)); } V::Obj(std::rc::Rc::new(rt::Marked::new(o))) }
    }
}
fn write(v: &V, out: &mut String) {
    let v = if im::is_imm(v) { im::to_js(v).unwrap_or(V::Null) } else { v.clone() };
    match &v {
        V::Undef | V::Func(_) => out.push_str("null"),
        V::Null => out.push_str("null"),
        V::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        V::Num(x) => out.push_str(&if x.is_finite() { rt::num_text(*x) } else { "null".into() }),
        V::Str(t) => out.push_str(&crate::bridge::json_string(t)),
        V::Arr(xs) => { out.push('['); for (i, x) in xs.borrow().iter().enumerate() { if i > 0 { out.push(','); } write(x, out); } out.push(']'); }
        V::Obj(o) => {
            out.push('{'); let o = o.borrow(); let mut first = true;
            for (k, x) in o.keys.iter().zip(&o.vals) { if matches!(x, V::Undef | V::Func(_)) { continue; } if !first { out.push(','); } first = false; out.push_str(&crate::bridge::json_string(k)); out.push(':'); write(x, out); }
            out.push('}');
        }
        V::Host(_) => out.push_str(&crate::bridge::json_string(&rt::to_str(&v).unwrap_or_default())),
    }
}

// ---- conversions the generated functions use ------------------------------------------------------------------------
/// A Rust type the typed API takes in.
pub trait IntoJs { fn into_js(self) -> V; }
/// A Rust type the typed API gives back.
pub trait FromJs: Sized { fn from_js(v: &V) -> Result<Self>; }

impl IntoJs for () { fn into_js(self) -> V { V::Undef } }
impl IntoJs for &str { fn into_js(self) -> V { rt::s(self) } }
impl IntoJs for String { fn into_js(self) -> V { rt::s(&self) } }
impl IntoJs for f64 { fn into_js(self) -> V { rt::n(self) } }
impl IntoJs for bool { fn into_js(self) -> V { V::Bool(self) } }
impl IntoJs for Key { fn into_js(self) -> V { Value::from(self).0 } }
impl IntoJs for &Value { fn into_js(self) -> V { self.0.clone() } }
impl IntoJs for Value { fn into_js(self) -> V { self.0 } }
impl<T: IntoJs> IntoJs for Option<T> { fn into_js(self) -> V { self.map(IntoJs::into_js).unwrap_or(V::Undef) } }
impl<T: Clone + IntoJs> IntoJs for &[T] { fn into_js(self) -> V { rt::arr(self.iter().cloned().map(IntoJs::into_js).collect()) } }
impl<T: IntoJs> IntoJs for Vec<T> { fn into_js(self) -> V { rt::arr(self.into_iter().map(IntoJs::into_js).collect()) } }

impl FromJs for String { fn from_js(v: &V) -> Result<Self> { if let V::Str(t) = v { Ok(t.to_string()) } else { Err(Error::wrong_type("a string", v)) } } }
impl FromJs for f64 { fn from_js(v: &V) -> Result<Self> { if let V::Num(x) = v { Ok(*x) } else { Err(Error::wrong_type("a number", v)) } } }
impl FromJs for bool { fn from_js(v: &V) -> Result<Self> { if let V::Bool(x) = v { Ok(*x) } else { Err(Error::wrong_type("a boolean", v)) } } }
impl FromJs for () { fn from_js(_: &V) -> Result<Self> { Ok(()) } }
impl FromJs for Value { fn from_js(v: &V) -> Result<Self> { Ok(Value(v.clone())) } }
impl FromJs for Key { fn from_js(v: &V) -> Result<Self> { match v { V::Str(t) => Ok(Key::Name(t.to_string())), V::Num(x) => Ok(Key::Index(*x)), _ => Err(Error::wrong_type("a string or number", v)) } } }
impl<T: FromJs> FromJs for Option<T> { fn from_js(v: &V) -> Result<Self> { if matches!(v, V::Undef | V::Null) { Ok(None) } else { T::from_js(v).map(Some) } } }
impl<T: FromJs> FromJs for Vec<T> {
    fn from_js(v: &V) -> Result<Self> {
        let xs = if let Some(xs) = im::values(v) { xs } else if let V::Arr(xs) = v { xs.borrow().clone() } else { return Err(Error::wrong_type("a list", v)) };
        xs.iter().map(T::from_js).collect()
    }
}

thread_local! { static READY: Cell<bool> = const { Cell::new(false) }; }

/// Runs one call into the translated library (its module top levels first, once per thread).
#[doc(hidden)]
pub fn run(f: impl FnOnce() -> rt::R) -> Result<Value> {
    // the library's top levels, once (with several translated crates, each model's once, as it is first registered)
    let _ = READY.with(|r| r.replace(true));
    crate::model::init_library().map_err(Error::from_v)?;
    f().map(Value).map_err(Error::from_v)
}
/// Calls one process of the model with the arguments already converted.
#[doc(hidden)]
pub fn call(f: rt::ProcFn, args: Vec<V>) -> Result<Value> { run(|| f(&[], &args)) }
/// A Rust closure handed to the library as a callback; its arguments and answer converted by type.
#[doc(hidden)]
pub fn callback(f: Rc<dyn Fn(&[V]) -> Result<V>>) -> V { V::Func(Rc::new(rt::Func::Native(Rc::new(move |args: &[V]| f(args).map_err(|e| e.thrown.0.clone()))))) }
/// A callback the package only calls while one call runs (the model's extension fact proves it isn't kept), lent to
/// that call: the caller's closure needn't be `'static`, so it can borrow the caller's own values. After the call
/// answers, or unwinds, the lease is ended: a later call of the value gets a TypeError, never the closure.
pub fn lend_callback<'a, T>(f: &'a (dyn Fn(&[V]) -> Result<V> + 'a), body: impl FnOnce(V) -> T) -> T {
    type Lent = *const (dyn Fn(&[V]) -> Result<V> + 'static);
    struct Lease(Rc<Cell<Option<Lent>>>);
    impl Drop for Lease { fn drop(&mut self) { self.0.set(None); } }
    // SAFETY: the pointer is read only while the slot holds it, and the slot is emptied (by Lease's drop, on return
    // or unwind) before `f`'s borrow ends, so the closure is never reached after 'a.
    let lent: Lent = unsafe { std::mem::transmute::<*const (dyn Fn(&[V]) -> Result<V> + 'a), Lent>(f) };
    let slot = Rc::new(Cell::new(Some(lent)));
    let lease = Lease(slot.clone());
    let v = V::Func(Rc::new(rt::Func::Native(Rc::new(move |args: &[V]| match slot.get() {
        Some(p) => unsafe { (*p)(args) }.map_err(|e| e.thrown.0.clone()),
        None => Err(rt::type_error("a callback lent for one call was called after that call answered")),
    }))));
    let out = body(v);
    drop(lease);
    out
}
/// An argument a callback received, converted to the type the closure takes.
#[doc(hidden)]
pub fn arg_as<T: FromJs>(args: &[V], i: usize) -> Result<T> { T::from_js(&rt::arg(args, i)) }
/// A plain array of values made into an immutable List (a parameter the original types as `List<T>`).
#[doc(hidden)]
pub fn list(v: V) -> V { if let V::Arr(xs) = &v { im::list(xs.borrow().clone()) } else { v } }
/// The model's module-level value (an exported constant or object), read once.
#[doc(hidden)]
pub fn value_of(f: rt::ProcFn) -> Result<Value> { call(f, vec![]) }

/// The translated library's raw values and calls, for the generated tests (not part of the public API).
#[doc(hidden)]
pub mod __translated {
    pub use crate::rt::{arr, n, obj, s, Obj, V};
    /// the runtime's value rules, for the generated tests' programs (operators, properties, calls)
    pub use crate::rt;
    use crate::adapters::immutable as im;
    /// a value built with an outside library's function (`immutable.List` ...)
    pub fn port(id: &str, args: &[V]) -> rt::R { crate::adapters::port(id, args, "") }
    /// one export by its model id
    pub fn call_process(id: &str, args: &[V]) -> rt::R {
        let (f, _) = crate::model::process(id).ok_or_else(|| rt::type_error(&format!("no process {id}")))?;
        super::run(|| f(&[], args)).map(|v| v.0).map_err(|e| e.thrown.0)
    }
    /// `value.name(...args)`
    pub fn method(v: &V, name: &str, args: &[V]) -> rt::R { rt::method_call(v, &rt::s(name), args, false, false, name) }
    /// an exported function used as a value (handed on, stored), by its model id
    pub fn export_value(id: &str, name: &str) -> rt::R {
        let (f, _) = crate::model::process(id).ok_or_else(|| rt::type_error(&format!("no process {id}")))?;
        super::run(|| Ok(rt::export_value(f, name, id))).map(|v| v.0).map_err(|e| e.thrown.0)
    }
    /// an exported class used as a value (`instanceof`, handed on), by its model id
    pub fn class_value(id: &str) -> rt::R {
        let c = crate::model::class(id).ok_or_else(|| rt::type_error(&format!("no class {id}")))?;
        super::run(|| Ok(rt::class_value(&c))).map(|v| v.0).map_err(|e| e.thrown.0)
    }
    /// `new` of an exported class, by its model id
    pub fn class_new(id: &str, args: &[V]) -> rt::R {
        let c = crate::model::class(id).ok_or_else(|| rt::type_error(&format!("no class {id}")))?;
        super::run(|| rt::class_new(c, args)).map(|v| v.0).map_err(|e| e.thrown.0)
    }
    /// an element rendered to rest by the translated React runtime, as a tree of plain values a test can query:
    /// a text node is a string, an element `{$tag, $props, $kids}` (feature ui-native; an error without it)
    pub fn render_tree(el: &V) -> rt::R {
        #[cfg(feature = "ui-native")]
        {
            fn tree(n: &crate::adapters::react::Node) -> V {
                match n {
                    crate::adapters::react::Node::Text(t) => rt::s(t),
                    crate::adapters::react::Node::Tag { tag, props, kids } => {
                        let mut p = Obj::default();
                        for (k, x) in props { p.set(k, x.clone()); }
                        rt::obj(vec![("$tag", rt::s(tag)), ("$props", V::Obj(std::rc::Rc::new(rt::Marked::new(p)))), ("$kids", rt::arr(kids.iter().map(tree).collect()))])
                    }
                }
            }
            let nodes = super::run(|| Ok(rt::arr(crate::adapters::react::render(el)?.iter().map(tree).collect()))).map_err(|e| e.thrown.0)?;
            Ok(nodes.0)
        }
        #[cfg(not(feature = "ui-native"))]
        { let _ = el; Err(rt::type_error("rendering needs the runtime's ui-native feature")) }
    }
    /// test.find: the drawn element's rows that hold a meaning ({role?, state?, named?}), as a screen reader finds
    /// them (feature ui-egui; an error without it)
    pub fn ui_find(el: &V, meaning: &V) -> Result<Vec<V>, V> {
        #[cfg(feature = "ui-egui")]
        { super::run(|| Ok(rt::arr(crate::adapters::egui::find_by_meaning(el, meaning)?))).map(|v| match v.0 { V::Arr(a) => a.borrow().clone(), _ => vec![] }).map_err(|e| e.thrown.0) }
        #[cfg(not(feature = "ui-egui"))]
        { let _ = (el, meaning); Err(rt::type_error("finding on the drawn screen needs the runtime's ui-egui feature")) }
    }
    /// test.find-text: the drawn element's nodes that read a text, as a screen reader reads them (feature ui-egui)
    pub fn ui_find_text(el: &V, text: &V) -> Result<Vec<V>, V> {
        #[cfg(feature = "ui-egui")]
        { super::run(|| Ok(rt::arr(crate::adapters::egui::find_by_text(el, text)?))).map(|v| match v.0 { V::Arr(a) => a.borrow().clone(), _ => vec![] }).map_err(|e| e.thrown.0) }
        #[cfg(not(feature = "ui-egui"))]
        { let _ = (el, text); Err(rt::type_error("finding on the drawn screen needs the runtime's ui-egui feature")) }
    }
    /// the numbers the next Math.random calls answer, in order (a recorded call's own draws)
    pub fn set_random_draws(draws: &[f64]) { crate::bridge::set_random_draws(draws) }
    pub fn define_global(g: &str, v: V) { crate::bridge::define_global(g, v) }
    /// `JSON.parse` of a text (plain arrays and objects)
    pub fn json_parse(text: &V) -> rt::R { super::Value::from_json(&rt::to_str(text)?).map(|v| v.0).map_err(|e| e.thrown.0) }
    /// `Object.is`
    pub fn same_value(a: &V, b: &V) -> bool { rt::same_value(a, b) }
    pub fn is_immutable(v: &V) -> bool { im::is_imm(v) }
    pub fn immutable_kind(v: &V) -> Option<&'static str> { im::kind_of(v).map(|k| k.name()) }
    pub fn immutable_equals(a: &V, b: &V) -> bool { im::is(a, b) }
    /// a value as text for a test's failure message
    pub fn show(v: &V) -> String {
        match v {
            V::Obj(o) if o.borrow().class.is_some() => { let c = o.borrow().class.clone().unwrap_or_default(); format!("{c}: {}", rt::get(v, "message").ok().and_then(|m| rt::to_str(&m).ok()).unwrap_or_default()) }
            _ => format!("{:?}", super::Value(v.clone())),
        }
    }
}

// ---- named types and keyed collections in the typed API ---------------------------------------------------------------
/// One field of a value as a struct reads it: an Immutable Record or Map through `get`, anything else as a member.
#[doc(hidden)]
pub fn field(v: &V, name: &str) -> V {
    // an object's own data property is read by name in place (no key text made); an Immutable value through get;
    // anything else (accessors, prototypes, class instances' methods) as JavaScript reads a member
    match v {
        V::Obj(o) => { if let Some(x) = o.borrow().get(name) { return x; } }
        V::Host(_) => { if im::kind_of(v).is_some() { return im::get(v, &rt::s(name), &V::Undef).unwrap_or(V::Undef); } }
        V::Undef | V::Null => return V::Undef,
        _ => {}
    }
    rt::member(v, &rt::s(name)).unwrap_or(V::Undef)
}
/// A struct as the library's value: an Immutable Map when the original's type was an Immutable one, else an object.
#[doc(hidden)]
pub fn object(immutable: bool, fields: Vec<(&str, V)>) -> V {
    if immutable { im::map(true, fields.into_iter().map(|(k, v)| (rt::s(k), v)).collect()) } else { rt::obj(fields) }
}

/// A map with text keys, as the original's type names it (an Immutable Map or OrderedMap, a JavaScript Map, or an
/// object used as a record): the library's value kept as it is, read with typed values.
#[derive(Clone, Debug, PartialEq)]
pub struct Map<T> { value: Value, _of: std::marker::PhantomData<T> }
impl<T: FromJs> Map<T> {
    /// The value at `key`, or None when the map has none.
    pub fn get(&self, key: &str) -> Result<Option<T>> { let v = field(&self.value.0, key); if matches!(v, V::Undef) { Ok(None) } else { T::from_js(&v).map(Some) } }
    /// Every key and its value, in the map's own order.
    pub fn entries(&self) -> Result<Vec<(String, T)>> {
        let pairs: Vec<V> = if let Some(xs) = im::items(&self.value.0) { xs } else { match rt::keys_of(&self.value.0) { Ok(V::Arr(ks)) => ks.borrow().iter().map(|k| rt::arr(vec![k.clone(), field(&self.value.0, &rt::to_str(k).unwrap_or_default())])).collect(), _ => vec![] } };
        pairs.iter().map(|p| Ok((rt::to_str(&rt::member(p, &rt::n(0.0)).map_err(Error::from_v)?).map_err(Error::from_v)?, T::from_js(&rt::member(p, &rt::n(1.0)).map_err(Error::from_v)?)?))).collect()
    }
    /// How many entries the map has.
    pub fn len(&self) -> usize { self.value.len() }
    /// Whether the map is empty.
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    /// The library's own value.
    pub fn value(&self) -> &Value { &self.value }
}
impl<T: IntoJs> Map<T> {
    /// An Immutable map (`ordered`: an OrderedMap) of these entries.
    pub fn from_entries<K: AsRef<str>>(ordered: bool, entries: impl IntoIterator<Item = (K, T)>) -> Map<T> { Map { value: Value(im::map(ordered, entries.into_iter().map(|(k, v)| (rt::s(k.as_ref()), v.into_js())).collect())), _of: std::marker::PhantomData } }
}
impl<T> FromJs for Map<T> { fn from_js(v: &V) -> Result<Self> { if matches!(v, V::Undef | V::Null) { return Err(Error::wrong_type("a map", v)); } Ok(Map { value: Value(v.clone()), _of: std::marker::PhantomData }) } }
impl<T> IntoJs for Map<T> { fn into_js(self) -> V { self.value.0 } }

/// A set, as the original's type names it (an Immutable Set or OrderedSet, or a JavaScript Set), read with typed values.
#[derive(Clone, Debug, PartialEq)]
pub struct Set<T> { value: Value, _of: std::marker::PhantomData<T> }
impl<T: FromJs> Set<T> {
    /// Every member, in the set's own order.
    pub fn values(&self) -> Result<Vec<T>> { Vec::<T>::from_js(&self.value.0) }
    /// How many members the set has.
    pub fn len(&self) -> usize { self.value.len() }
    /// Whether the set is empty.
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    /// The library's own value.
    pub fn value(&self) -> &Value { &self.value }
}
impl<T> FromJs for Set<T> { fn from_js(v: &V) -> Result<Self> { if matches!(v, V::Undef | V::Null) { return Err(Error::wrong_type("a set", v)); } Ok(Set { value: Value(v.clone()), _of: std::marker::PhantomData }) } }
impl<T> IntoJs for Set<T> { fn into_js(self) -> V { self.value.0 } }

/// A component of the original (a React component, drawn by the engine), typed by its props: the engine's own value,
/// which an app hands to the engine to draw with props of type `P`.
#[derive(Clone, Debug, PartialEq)]
pub struct Component<P> { value: Value, _props: std::marker::PhantomData<P> }
impl<P> Component<P> {
    /// The engine's own value for the component.
    pub fn value(&self) -> &Value { &self.value }
}
impl<P> FromJs for Component<P> { fn from_js(v: &V) -> Result<Self> { if matches!(v, V::Undef | V::Null) { return Err(Error::wrong_type("a component", v)); } Ok(Component { value: Value(v.clone()), _props: std::marker::PhantomData }) } }
impl<P> IntoJs for Component<P> { fn into_js(self) -> V { self.value.0 } }

/// Nested data, as the original types it (text, numbers, booleans, lists and maps holding more of the same, which a
/// type that refers to itself describes): the library's value kept as it is, read one level at a time.
#[derive(Clone, Debug, PartialEq)]
pub struct Json(pub Value);
/// One level of nested data.
#[derive(Clone, Debug, PartialEq)]
pub enum JsonView {
    /// null or undefined
    Null,
    /// a boolean
    Bool(bool),
    /// a number
    Number(f64),
    /// text
    Text(String),
    /// a list (an array or an Immutable List), in order
    List(Vec<Json>),
    /// a map (an object or an Immutable Map/Record), keys in the map's order
    Map(Vec<(String, Json)>),
}
impl Json {
    /// This level of the data.
    pub fn view(&self) -> JsonView {
        let v = &self.0 .0;
        match v {
            V::Undef | V::Null => JsonView::Null,
            V::Bool(b) => JsonView::Bool(*b),
            V::Num(x) => JsonView::Number(*x),
            V::Str(t) => JsonView::Text(t.to_string()),
            V::Arr(xs) => JsonView::List(xs.borrow().iter().map(|x| Json(Value(x.clone()))).collect()),
            _ => {
                if let Some(kind) = im::kind_of(v) {
                    if !kind.keyed() { return JsonView::List(im::values(v).unwrap_or_default().into_iter().map(|x| Json(Value(x))).collect()); }
                }
                let m: Map<Value> = Map { value: Value(v.clone()), _of: std::marker::PhantomData };
                JsonView::Map(m.entries().unwrap_or_default().into_iter().map(|(k, x)| (k, Json(x))).collect())
            }
        }
    }
    /// The value at `key` of a map, or None.
    pub fn get(&self, key: &str) -> Option<Json> { let x = field(&self.0 .0, key); if matches!(x, V::Undef) { None } else { Some(Json(Value(x))) } }
    /// The library's own value.
    pub fn value(&self) -> &Value { &self.0 }
}
impl FromJs for Json { fn from_js(v: &V) -> Result<Self> { if matches!(v, V::Func(_)) { return Err(Error::wrong_type("nested data", v)); } Ok(Json(Value(v.clone()))) } }
impl IntoJs for Json { fn into_js(self) -> V { self.0 .0 } }

/// A map whose keys aren't text (numbers, objects, any value), as the original's type names it: an Immutable Map or a
/// JavaScript Map, read with typed keys and values.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyedMap<K, T> { value: Value, _of: std::marker::PhantomData<(K, T)> }
impl<K: FromJs + IntoJs, T: FromJs> KeyedMap<K, T> {
    /// The value at `key`, or None.
    pub fn get(&self, key: K) -> Result<Option<T>> { match im::get(&self.value.0, &key.into_js(), &V::Undef) { Some(V::Undef) | None => Ok(None), Some(x) => T::from_js(&x).map(Some) } }
    /// Every key and value, in the map's order.
    pub fn entries(&self) -> Result<Vec<(K, T)>> {
        im::items(&self.value.0).unwrap_or_default().iter().map(|p| Ok((K::from_js(&rt::member(p, &rt::n(0.0)).map_err(Error::from_v)?)?, T::from_js(&rt::member(p, &rt::n(1.0)).map_err(Error::from_v)?)?))).collect()
    }
    /// How many entries the map has.
    pub fn len(&self) -> usize { self.value.len() }
    /// Whether the map is empty.
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    /// The library's own value.
    pub fn value(&self) -> &Value { &self.value }
}
impl<K, T> FromJs for KeyedMap<K, T> { fn from_js(v: &V) -> Result<Self> { if matches!(v, V::Undef | V::Null) { return Err(Error::wrong_type("a map", v)); } Ok(KeyedMap { value: Value(v.clone()), _of: std::marker::PhantomData }) } }
impl<K, T> IntoJs for KeyedMap<K, T> { fn into_js(self) -> V { self.value.0 } }

// ---- a struct read from the library hands back the value it was read from --------------------------------------------
/// Whether a typed value still says what the library's value `v` says (no new value made to ask): a struct read from
/// the library and handed back unchanged is that same value, not a copy (same identity, and any member its TypeScript
/// type leaves out kept).
#[doc(hidden)]
pub trait SameJs { fn same_js(&self, v: &V) -> bool; }
impl SameJs for String { fn same_js(&self, v: &V) -> bool { matches!(v, V::Str(t) if **t == **self) } }
impl SameJs for f64 { fn same_js(&self, v: &V) -> bool { matches!(v, V::Num(x) if x == self || x.is_nan() && self.is_nan()) } }
impl SameJs for bool { fn same_js(&self, v: &V) -> bool { matches!(v, V::Bool(x) if x == self) } }
impl SameJs for () { fn same_js(&self, v: &V) -> bool { matches!(v, V::Undef) } }
impl SameJs for Key { fn same_js(&self, v: &V) -> bool { match self { Key::Name(t) => t.same_js(v), Key::Index(i) => i.same_js(v) } } }
impl SameJs for Value { fn same_js(&self, v: &V) -> bool { rt::same_value(&self.0, v) } }
impl<T: SameJs> SameJs for Option<T> { fn same_js(&self, v: &V) -> bool { match self { None => matches!(v, V::Undef | V::Null), Some(x) => x.same_js(v) } } }
impl<T: SameJs> SameJs for Vec<T> {
    fn same_js(&self, v: &V) -> bool {
        match v {
            V::Arr(xs) => { let xs = xs.borrow(); xs.len() == self.len() && self.iter().zip(xs.iter()).all(|(a, b)| a.same_js(b)) }
            _ => match im::values(v) { Some(xs) => xs.len() == self.len() && self.iter().zip(xs.iter()).all(|(a, b)| a.same_js(b)), None => false },
        }
    }
}
impl<T> SameJs for Map<T> { fn same_js(&self, v: &V) -> bool { rt::same_value(&self.value.0, v) } }
impl<T> SameJs for Set<T> { fn same_js(&self, v: &V) -> bool { rt::same_value(&self.value.0, v) } }
impl<K, T> SameJs for KeyedMap<K, T> { fn same_js(&self, v: &V) -> bool { rt::same_value(&self.value.0, v) } }
impl<P> SameJs for Component<P> { fn same_js(&self, v: &V) -> bool { rt::same_value(&self.value.0, v) } }
impl SameJs for Json { fn same_js(&self, v: &V) -> bool { rt::same_value(&self.0 .0, v) } }
/// A struct handed back: the value it was read from when every field still says the same, else that value's members with
/// the changed fields set (a plain object copied; an Immutable one set through the library), else a new value.
#[doc(hidden)]
pub fn object_from(source: &Option<Value>, immutable: bool, same: bool, fields: Vec<(&str, V)>) -> V {
    match source {
        Some(src) if same => src.0.clone(),
        Some(Value(V::Obj(o))) => {
            let copy = { let o = o.borrow(); let mut c = rt::Obj::default(); c.keys = o.keys.clone(); c.vals = o.vals.clone(); c.class = o.class.clone(); c.proto = o.proto.clone(); c.pobj = o.pobj.clone(); c };
            let made = V::Obj(Rc::new(rt::Marked::new(copy)));
            if let V::Obj(c) = &made { let mut c = c.borrow_mut(); for (k, x) in fields { c.set(k, x); } }
            made
        }
        _ => object(immutable, fields),
    }
}

/// A value the original hands down to everything drawn under a provider (a React context), typed by what it holds:
/// the engine's own value, which an app gives a provider and a widget reads.
#[derive(Clone, Debug, PartialEq)]
pub struct Shared<T> { value: Value, _of: std::marker::PhantomData<T> }
impl<T> Shared<T> {
    /// The engine's own value for it.
    pub fn value(&self) -> &Value { &self.value }
}
impl<T> FromJs for Shared<T> { fn from_js(v: &V) -> Result<Self> { if matches!(v, V::Undef | V::Null) { return Err(Error::wrong_type("a shared value", v)); } Ok(Shared { value: Value(v.clone()), _of: std::marker::PhantomData }) } }
impl<T> IntoJs for Shared<T> { fn into_js(self) -> V { self.value.0 } }
impl<T> SameJs for Shared<T> { fn same_js(&self, v: &V) -> bool { rt::same_value(&self.value.0, v) } }

/// A keyboard event the original's handler gets (a browser KeyboardEvent; egui's key event, which the engine hands over the
/// same way): what was pressed, the modifier keys held, and the two things a handler can do with it.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyboardEvent(pub Value);
impl KeyboardEvent {
    fn text(&self, name: &str) -> String { match field(&self.0 .0, name) { V::Str(t) => t.to_string(), _ => String::new() } }
    fn flag(&self, name: &str) -> bool { matches!(field(&self.0 .0, name), V::Bool(true)) }
    /// The key's name (`"a"`, `"Enter"`, `"-"`).
    pub fn key(&self) -> String { self.text("key") }
    /// The physical key (`"KeyA"`).
    pub fn code(&self) -> String { self.text("code") }
    /// Whether Alt was held.
    pub fn alt_key(&self) -> bool { self.flag("altKey") }
    /// Whether Control was held.
    pub fn ctrl_key(&self) -> bool { self.flag("ctrlKey") }
    /// Whether Command/Meta was held.
    pub fn meta_key(&self) -> bool { self.flag("metaKey") }
    /// Whether Shift was held.
    pub fn shift_key(&self) -> bool { self.flag("shiftKey") }
    /// Whether the key is held down and repeating.
    pub fn repeat(&self) -> bool { self.flag("repeat") }
    /// Keeps the widget from doing what the key would do.
    pub fn prevent_default(&self) -> Result<()> { run(|| rt::method_call(&self.0 .0, &rt::s("preventDefault"), &[], false, false, "preventDefault")).map(|_| ()) }
    /// Stops the key reaching the handlers around this one.
    pub fn stop_propagation(&self) -> Result<()> { run(|| rt::method_call(&self.0 .0, &rt::s("stopPropagation"), &[], false, false, "stopPropagation")).map(|_| ()) }
    /// The engine's own value for it.
    pub fn value(&self) -> &Value { &self.0 }
}
impl FromJs for KeyboardEvent { fn from_js(v: &V) -> Result<Self> { if matches!(v, V::Undef | V::Null) { return Err(Error::wrong_type("a keyboard event", v)); } Ok(KeyboardEvent(Value(v.clone()))) } }
impl IntoJs for KeyboardEvent { fn into_js(self) -> V { self.0 .0 } }
impl SameJs for KeyboardEvent { fn same_js(&self, v: &V) -> bool { rt::same_value(&self.0 .0, v) } }

// ---- the page's own objects and events (browser DOM types in the original): typed handles over the engine's live
// objects, which the page layer (egui) hands over the same way the browser does -------------------------------------
macro_rules! live_handle {
    ($name:ident, $what:expr, $doc:expr) => {
        #[doc = $doc]
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name(pub Value);
        impl $name {
            /// A member of it, as the library's value.
            pub fn get(&self, name: &str) -> Value { Value(field(&self.0 .0, name)) }
            /// Calls one of its methods with the library's values.
            pub fn call(&self, name: &str, args: &[Value]) -> Result<Value> { let a: Vec<V> = args.iter().map(|x| x.0.clone()).collect(); run(|| rt::method_call(&self.0 .0, &rt::s(name), &a, false, false, name)) }
            /// The engine's own value for it.
            pub fn value(&self) -> &Value { &self.0 }
        }
        impl FromJs for $name { fn from_js(v: &V) -> Result<Self> { if matches!(v, V::Undef | V::Null) { return Err(Error::wrong_type($what, v)); } Ok($name(Value(v.clone()))) } }
        impl IntoJs for $name { fn into_js(self) -> V { self.0 .0 } }
        impl SameJs for $name { fn same_js(&self, v: &V) -> bool { rt::same_value(&self.0 .0, v) } }
    };
}
live_handle!(Element, "a page element", "An element of the page (HTMLElement, SVGElement, Node in the original).");
live_handle!(Document, "a page document", "The page's document.");
live_handle!(Window, "a page window", "A page window (the main one or a popout).");
live_handle!(ShadowRoot, "a shadow root", "A shadow root of an element.");
live_handle!(DataTransfer, "drag data", "The data a drag carries.");
live_handle!(UiEvent, "an event", "An event a handler gets.");
live_handle!(StyleSheets, "style sheets", "A document's style sheets.");
live_handle!(StyleSheet, "a style sheet", "One style sheet of the page.");
macro_rules! event_view {
    ($name:ident, $what:expr, $doc:expr) => {
        live_handle!($name, $what, $doc);
        impl $name {
            fn num(&self, n: &str) -> f64 { match field(&self.0 .0, n) { V::Num(x) => x, _ => 0.0 } }
            fn flag(&self, n: &str) -> bool { matches!(field(&self.0 .0, n), V::Bool(true)) }
            /// The event's type (`"pointerdown"`, `"dragover"`).
            pub fn event_type(&self) -> String { match field(&self.0 .0, "type") { V::Str(t) => t.to_string(), _ => String::new() } }
            /// Where the pointer is, in the window.
            pub fn client_x(&self) -> f64 { self.num("clientX") }
            /// Where the pointer is, in the window.
            pub fn client_y(&self) -> f64 { self.num("clientY") }
            /// Which button changed.
            pub fn button(&self) -> f64 { self.num("button") }
            /// Which buttons are held.
            pub fn buttons(&self) -> f64 { self.num("buttons") }
            /// Whether Alt was held.
            pub fn alt_key(&self) -> bool { self.flag("altKey") }
            /// Whether Control was held.
            pub fn ctrl_key(&self) -> bool { self.flag("ctrlKey") }
            /// Whether Command/Meta was held.
            pub fn meta_key(&self) -> bool { self.flag("metaKey") }
            /// Whether Shift was held.
            pub fn shift_key(&self) -> bool { self.flag("shiftKey") }
            /// The element the event is aimed at.
            pub fn target(&self) -> Option<Element> { Element::from_js(&field(&self.0 .0, "target")).ok() }
            /// Keeps the page from doing what the event would do.
            pub fn prevent_default(&self) -> Result<()> { self.call("preventDefault", &[]).map(|_| ()) }
            /// Stops the event reaching the handlers around this one.
            pub fn stop_propagation(&self) -> Result<()> { self.call("stopPropagation", &[]).map(|_| ()) }
        }
    };
}
event_view!(MouseEvent, "a mouse event", "A mouse event (the abstract form's mouse fields).");
event_view!(PointerEvent, "a pointer event", "A pointer event (the abstract form's pointer fields).");
event_view!(DragEvent, "a drag event", "A drag event: mouse fields and the data the drag carries.");
impl PointerEvent {
    /// The pointer's id.
    pub fn pointer_id(&self) -> f64 { self.num("pointerId") }
    /// `"mouse"`, `"pen"` or `"touch"`.
    pub fn pointer_type(&self) -> String { match field(&self.0 .0, "pointerType") { V::Str(t) => t.to_string(), _ => String::new() } }
}
impl DragEvent {
    /// The data the drag carries.
    pub fn data_transfer(&self) -> Option<DataTransfer> { DataTransfer::from_js(&field(&self.0 .0, "dataTransfer")).ok() }
}

/// A promise the original answers (an async result), typed by what it settles to: the engine's own promise, so it
/// settles as the original's does. Screens get the answer with `on_settled` (it never blocks a frame).
#[derive(Clone, Debug, PartialEq)]
pub struct Promise<T> { value: Value, _of: std::marker::PhantomData<T> }
impl<T: FromJs + 'static> Promise<T> {
    /// Calls `f` once the promise settles: with its value, or with the error it was rejected with.
    pub fn on_settled(&self, f: impl FnOnce(Result<T>) + 'static) -> Result<()> {
        let slot = Rc::new(std::cell::RefCell::new(Some(f)));
        let (a, b) = (slot.clone(), slot);
        let ok = callback(Rc::new(move |args: &[V]| { if let Some(f) = a.borrow_mut().take() { f(T::from_js(args.first().unwrap_or(&V::Undef))); } Ok(V::Undef) }));
        let err = callback(Rc::new(move |args: &[V]| { if let Some(f) = b.borrow_mut().take() { f(Err(Error::from_v(args.first().cloned().unwrap_or(V::Undef)))); } Ok(V::Undef) }));
        run(|| rt::method_call(&self.value.0, &rt::s("then"), &[ok, err], false, false, "then")).map(|_| ())
    }
    /// The engine's own value for it.
    pub fn value(&self) -> &Value { &self.value }
}
impl<T> FromJs for Promise<T> { fn from_js(v: &V) -> Result<Self> { if matches!(v, V::Undef | V::Null) { return Err(Error::wrong_type("a promise", v)); } Ok(Promise { value: Value(v.clone()), _of: std::marker::PhantomData }) } }
impl<T> IntoJs for Promise<T> { fn into_js(self) -> V { self.value.0 } }
impl<T> SameJs for Promise<T> { fn same_js(&self, v: &V) -> bool { rt::same_value(&self.value.0, v) } }

/// An iterator the original answers (IterableIterator<T>, a generator): read lazily, one item per `next()`, as the
/// original's caller reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct Iter<T> { value: Value, _of: std::marker::PhantomData<T> }
impl<T: FromJs> Iter<T> {
    /// The next item, or None when the iterator is done.
    pub fn next_item(&self) -> Result<Option<T>> {
        let r = run(|| rt::method_call(&self.value.0, &rt::s("next"), &[], false, false, "next"))?;
        if matches!(field(&r.0, "done"), V::Bool(true)) { return Ok(None); }
        T::from_js(&field(&r.0, "value")).map(Some)
    }
    /// Every item left, in order.
    pub fn collect_all(&self) -> Result<Vec<T>> { let mut out = vec![]; while let Some(x) = self.next_item()? { out.push(x); } Ok(out) }
    /// The engine's own value for it.
    pub fn value(&self) -> &Value { &self.value }
}
impl<T> FromJs for Iter<T> { fn from_js(v: &V) -> Result<Self> { if matches!(v, V::Undef | V::Null) { return Err(Error::wrong_type("an iterator", v)); } Ok(Iter { value: Value(v.clone()), _of: std::marker::PhantomData }) } }
impl<T> IntoJs for Iter<T> { fn into_js(self) -> V { self.value.0 } }
impl<T> SameJs for Iter<T> { fn same_js(&self, v: &V) -> bool { rt::same_value(&self.value.0, v) } }

// ---- tuples ([a, b] in the original): a list of that many items, each of its own type ---------------------------------
macro_rules! tuple_js {
    ($n:expr; $($t:ident $i:tt),+) => {
        impl<$($t: FromJs),+> FromJs for ($($t,)+) {
            fn from_js(v: &V) -> Result<Self> {
                let xs = if let Some(xs) = im::values(v) { xs } else if let V::Arr(xs) = v { xs.borrow().clone() } else { return Err(Error::wrong_type("a list", v)) };
                if xs.len() != $n { return Err(Error::wrong_type(concat!("a list of ", stringify!($n)), v)); }
                Ok(($($t::from_js(&xs[$i])?,)+))
            }
        }
        impl<$($t: IntoJs),+> IntoJs for ($($t,)+) { fn into_js(self) -> V { rt::arr(vec![$(self.$i.into_js()),+]) } }
        impl<$($t: SameJs),+> SameJs for ($($t,)+) {
            fn same_js(&self, v: &V) -> bool { match v { V::Arr(xs) => { let xs = xs.borrow(); xs.len() == $n $(&& self.$i.same_js(&xs[$i]))+ } _ => false } }
        }
    };
}
tuple_js!(2; A 0, B 1);
tuple_js!(3; A 0, B 1, C 2);
tuple_js!(4; A 0, B 1, C 2, D 3);

/// JSON read straight into the collections `ordered` makes (no tree in between): same values, same order,
/// texts shared as `ordered` shares them; a text with escapes goes through the bridge's reader for that text
// a list's or map's items are gathered on one stack kept from read to read, then moved into a list of exactly their
// number (no list growing as each item is read)
thread_local! { static ITEMS: std::cell::RefCell<(Vec<V>, Vec<(V, V)>)> = const { std::cell::RefCell::new((Vec::new(), Vec::new())) }; }
fn direct_ordered(t: &str) -> std::result::Result<V, String> {
    ITEMS.with(|s| { let mut s = s.borrow_mut(); s.0.clear(); s.1.clear(); });
    let b = t.as_bytes(); let mut i = 0;
    fn ws(t: &str, b: &[u8], i: &mut usize) { while *i < b.len() { if b[*i].is_ascii_whitespace() { *i += 1; continue; } if b[*i] >= 0x80 { if let Some(c) = t[*i..].chars().next() { if c.is_whitespace() { *i += c.len_utf8(); continue; } } } break; } }
    fn text(t: &str, b: &[u8], i: &mut usize) -> std::result::Result<V, String> {
        let st = *i + 1; let mut j = st;
        while j < b.len() && b[j] != b'"' && b[j] != b'\\' { j += 1; }
        if j < b.len() && b[j] == b'"' { *i = j + 1; return Ok(rt::s_shared(&t[st..j])); }
        // escapes: the bridge's own reader for this one text
        let mut e = j; let mut esc = false; while e < b.len() { if esc { esc = false } else if b[e] == b'\\' { esc = true } else if b[e] == b'"' { break } e += 1; }
        match crate::bridge::parse_json(&t[*i..e + 1])? { crate::bridge::J::Str(s) => { *i = e + 1; Ok(rt::s_shared(&s)) } _ => Err("text".into()) }
    }
    fn val(t: &str, b: &[u8], i: &mut usize, d: usize, max: usize) -> std::result::Result<V, String> {
        ws(t, b, i);
        if *i >= b.len() { return Err("end of JSON".into()); }
        // the bridge's reader's rule: as deep as this thread's stack holds, then an error, never a stack overflow
        if (b[*i] == b'[' || b[*i] == b'{') && (d >= max || rt::stack_room() < crate::bridge::JSON_STACK_RESERVE) { return Err(format!("JSON nested deeper than {max} levels (the most this thread's stack holds)")); }
        match b[*i] {
            b'n' => { *i += 4; Ok(V::Null) } b't' => { *i += 4; Ok(V::Bool(true)) } b'f' => { *i += 5; Ok(V::Bool(false)) }
            b'"' => text(t, b, i),
            b'[' => { *i += 1; ws(t, b, i); if b.get(*i) == Some(&b']') { *i += 1; return Ok(im::list(vec![])); }
                let base = ITEMS.with(|s| s.borrow().0.len());
                loop { let x = val(t, b, i, d + 1, max)?; ITEMS.with(|s| s.borrow_mut().0.push(x)); ws(t, b, i); if b.get(*i) == Some(&b',') { *i += 1; } else { *i += 1; break; } }
                Ok(im::list(ITEMS.with(|s| s.borrow_mut().0.drain(base..).collect()))) }
            b'{' => { *i += 1; ws(t, b, i); if b.get(*i) == Some(&b'}') { *i += 1; return Ok(im::map(true, vec![])); }
                let base = ITEMS.with(|s| s.borrow().1.len());
                loop { ws(t, b, i); let k = if b.get(*i) == Some(&b'"') { text(t, b, i)? } else { match val(t, b, i, d + 1, max)? { k @ V::Str(_) => k, _ => return Err("key".into()) } };
                    ws(t, b, i); *i += 1; let v = val(t, b, i, d + 1, max)?; ITEMS.with(|s| s.borrow_mut().1.push((k, v))); ws(t, b, i); if b.get(*i) == Some(&b',') { *i += 1; } else { *i += 1; break; } }
                Ok(im::map(true, ITEMS.with(|s| s.borrow_mut().1.drain(base..).collect()))) }
            _ => { let st = *i; while *i < b.len() && b"+-0123456789.eE".contains(&b[*i]) { *i += 1; } let n = &t[st..*i]; n.parse::<f64>().map(|x| plain(&crate::bridge::J::Num(x))).map_err(|e| format!("{}: {}", n, e)) }
        }
    }
    val(t, b, &mut i, 0, crate::bridge::json_depth_max())
}
