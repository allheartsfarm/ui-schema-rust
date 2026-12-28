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
        let j = crate::bridge::parse_json(text).map_err(|m| Error::from_v(rt::error("SyntaxError", &m)))?;
        Ok(Value(ordered(&j)))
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
        J::Obj(es) => { let mut o = rt::Obj::default(); for (k, v) in es { o.set(k, plain(v)); } V::Obj(std::rc::Rc::new(std::cell::RefCell::new(o))) }
    }
}
fn ordered(j: &crate::bridge::J) -> V {
    use crate::bridge::J;
    match j {
        J::Arr(xs) => im::list(xs.iter().map(ordered).collect()),
        J::Obj(es) => im::map(true, es.iter().map(|(k, v)| (rt::s(k), ordered(v))).collect()),
        _ => plain(j),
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
                        rt::obj(vec![("$tag", rt::s(tag)), ("$props", V::Obj(std::rc::Rc::new(std::cell::RefCell::new(p)))), ("$kids", rt::arr(kids.iter().map(tree).collect()))])
                    }
                }
            }
            let nodes = super::run(|| Ok(rt::arr(crate::adapters::react::render(el)?.iter().map(tree).collect()))).map_err(|e| e.thrown.0)?;
            Ok(nodes.0)
        }
        #[cfg(not(feature = "ui-native"))]
        { let _ = el; Err(rt::type_error("rendering needs the runtime's ui-native feature")) }
    }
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
    if let Some(x) = im::get(v, &rt::s(name), &V::Undef) { return x; }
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
