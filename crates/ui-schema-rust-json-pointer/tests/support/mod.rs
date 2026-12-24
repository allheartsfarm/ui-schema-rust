//! What the generated tests call: one translated export by its model id, the original test's matcher, and the
//! values the original test passes in.
//!
//! Hand-written (not generated): part of the release template in convert/src/steps/writers/rust-api/. The matchers
//! follow jest's: `toBe` is `Object.is`, `toEqual` compares contents and skips undefined properties,
//! `toStrictEqual` also compares undefined properties and classes.
#![allow(dead_code)]
pub use ui_schema_rust_json_pointer::__translated::{arr, n, obj, s, V};
use ui_schema_rust_json_pointer::__translated as t;

/// `undefined`
pub fn undef() -> V { V::Undef }
/// a value the original test builds with a library outside the package (`List([...])`, `Map({...})`)
pub fn port(id: &str, args: &[V]) -> V { t::port(id, args).unwrap_or_else(|e| panic!("{id}: {}", t::show(&e))) }

/// Calls one translated export by its model id, as the original test calls the export.
pub fn call(process: &str, args: &[V]) -> Result<V, V> { t::call_process(process, args) }

/// The answer's method called as the test calls it before matching (`expect(x.equals(y)).toBe(true)`).
pub fn through(got: Result<V, V>, method: &str, args: &[V]) -> Result<V, V> {
    let v = got?;
    t::method(&v, method, args)
}

fn answer(got: Result<V, V>, test: &str) -> V { got.unwrap_or_else(|e| panic!("{test}: threw {}", t::show(&e))) }

/// jest `toBe` (Object.is)
pub fn to_be(got: Result<V, V>, want: V, test: &str) {
    let v = answer(got, test);
    assert!(t::same_value(&v, &want), "{test}: got {}, want {}", t::show(&v), t::show(&want));
}
/// jest `toEqual`
pub fn to_equal(got: Result<V, V>, want: V, test: &str) {
    let v = answer(got, test);
    assert!(deep(&v, &want, false), "{test}: got {}, want {}", t::show(&v), t::show(&want));
}
/// jest `toStrictEqual`
pub fn to_strict_equal(got: Result<V, V>, want: V, test: &str) {
    let v = answer(got, test);
    assert!(deep(&v, &want, true), "{test}: got {}, want {}", t::show(&v), t::show(&want));
}
/// jest `toThrow` (any throw)
pub fn to_throw(got: Result<V, V>, test: &str) { assert!(got.is_err(), "{test}: expected a throw, got {}", got.map(|v| t::show(&v)).unwrap_or_default()); }

fn deep(a: &V, b: &V, strict: bool) -> bool {
    if t::is_immutable(a) || t::is_immutable(b) { return t::is_immutable(a) && t::is_immutable(b) && t::immutable_kind(a) == t::immutable_kind(b) && t::immutable_equals(a, b); }
    match (a, b) {
        (V::Arr(x), V::Arr(y)) => { let (x, y) = (x.borrow(), y.borrow()); x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| deep(p, q, strict)) }
        (V::Obj(x), V::Obj(y)) => {
            let (x, y) = (x.borrow(), y.borrow());
            if strict && x.class != y.class { return false; }
            let keys = |o: &t::Obj| o.keys.iter().zip(&o.vals).filter(|(_, v)| strict || !matches!(v, V::Undef)).map(|(k, _)| k.clone()).collect::<Vec<_>>();
            let (kx, ky) = (keys(&x), keys(&y));
            kx.len() == ky.len() && kx.iter().all(|k| ky.contains(k) && deep(&x.get(k).unwrap_or(V::Undef), &y.get(k).unwrap_or(V::Undef), strict))
        }
        _ => t::same_value(a, b),
    }
}
