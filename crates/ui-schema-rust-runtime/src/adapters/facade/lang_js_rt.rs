// Language recipe: JavaScript as the translated Rust runtime holds it (rt::V), plugged into the façade runtime as its
// source language (facade_runtime.rs Lang). One per source language, never per library (project rule, Dec 28 2026: "translation
// processes that are abstract across any sort of library"). A library with value semantics (its own kinds compare by
// content) registers how to hash and compare its values with `value_semantics`; everything else is the language's own
// rule: SameValueZero for plain values, identity for objects and functions.
use super::facade_runtime::Lang;
use super::value_key::ValueEq;
use crate::rt::*;
use std::cell::RefCell;

/// how a library's own values (host values) hash and compare by content, when it says they do
pub struct ValueSemantics { pub hash: fn(&V) -> Option<u64>, pub eq: fn(&V, &V) -> Option<bool> }
thread_local! { static SEMANTICS: RefCell<Vec<ValueSemantics>> = const { RefCell::new(Vec::new()) }; }
pub fn value_semantics(s: ValueSemantics) { SEMANTICS.with(|x| x.borrow_mut().push(s)); }

fn text_hash(t: &str) -> u64 { t.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3)) }
fn identity(v: &V) -> usize {
    match v {
        V::Arr(r) => std::rc::Rc::as_ptr(r) as *const u8 as usize,
        V::Obj(r) => std::rc::Rc::as_ptr(r) as *const u8 as usize,
        V::Func(r) => std::rc::Rc::as_ptr(r) as *const u8 as usize,
        V::Host(r) => std::rc::Rc::as_ptr(r) as *const u8 as usize,
        _ => 0,
    }
}

impl ValueEq for V {
    fn value_hash(&self) -> u64 {
        match self {
            V::Undef => 1, V::Null => 2, V::Bool(b) => 3 + *b as u64,
            // SameValueZero: -0 and 0 are one key, every NaN is one key
            V::Num(x) => if *x == 0.0 { 0x9e37 } else if x.is_nan() { 0x7ff8 } else { x.to_bits() },
            V::Str(t) => text_hash(t),
            V::Host(_) => SEMANTICS.with(|s| s.borrow().iter().find_map(|x| (x.hash)(self))).unwrap_or_else(|| identity(self) as u64),
            _ => identity(self) as u64,
        }
    }
    #[inline] fn value_bit(&self) -> u64 {
        match self { V::Str(t) => { let b = t.as_bytes(); match b.len() { 0 => 1, n => 1u64 << ((n as u32).wrapping_mul(7).wrapping_add(b[0] as u32).wrapping_add((b[n - 1] as u32) << 1) & 63) } } _ => !0 }
    }
    fn value_eq(&self, o: &Self) -> bool {
        match (self, o) {
            (V::Num(a), V::Num(b)) => a == b || (a.is_nan() && b.is_nan()),
            // texts first: the common key, often the same shared copy
            (V::Str(a), V::Str(b)) => std::rc::Rc::ptr_eq(a, b) || a == b,
            (V::Host(_), _) | (_, V::Host(_)) => SEMANTICS.with(|s| s.borrow().iter().find_map(|x| (x.eq)(self, o))).unwrap_or_else(|| identity(self) == identity(o) && identity(self) != 0),
            _ => strict_eq(self, o),
        }
    }
}

impl Lang for V {
    type Err = V;
    fn undefined() -> Self { V::Undef }
    fn num(x: f64) -> Self { V::Num(x) }
    fn boolean(b: bool) -> Self { V::Bool(b) }
    fn as_index(&self) -> Option<i64> { match self { V::Num(x) if x.fract() == 0.0 && x.is_finite() => Some(*x as i64), _ => None } }
    fn truthy(&self) -> bool { truthy(self) }
    fn call(f: &Self, args: &[Self]) -> Result<Self, Self::Err> { call(f, args) }
    fn plain_list(xs: Vec<Self>) -> Self { arr(xs) }
    fn plain_object(kv: Vec<(Self, Self)>) -> Self {
        let kv: Vec<(String, V)> = kv.into_iter().map(|(k, v)| (to_str(&k).unwrap_or_default(), v)).collect();
        obj(kv.iter().map(|(k, v)| (k.as_str(), v.clone())).collect())
    }
    fn plain_items(&self) -> Option<Vec<Self>> { if let V::Arr(xs) = self { Some(xs.borrow().clone()) } else { None } }
    fn plain_entries(&self) -> Option<Vec<(Self, Self)>> {
        if let V::Obj(o) = self { let o = o.borrow(); Some(o.keys.iter().zip(&o.vals).map(|(k, v)| (s(k), v.clone())).collect()) } else { None }
    }
    fn error(text: &str) -> Self::Err { error("TypeError", text) }
}
