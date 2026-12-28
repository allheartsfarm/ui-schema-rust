// Read sets: which parts of a source value a piece of work read, so the work can be reused while those parts are
// unchanged (any library, any framework: a component reading a store context, a selector, a cached computation).
// A source value is registered as a root under an id; values reached from it by property or keyed reads are tracked
// with their path; each read is recorded as (root, path, answer). Any other use of a tracked value records the value
// itself (path read whole). Reuse = every recorded path, followed again from the root's current value, gives an equal
// answer (identity for objects and functions, value equality for persistent collections, SameValue for the rest).
use crate::rt::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone)]
pub struct Read { pub root: u32, pub path: Vec<V>, pub answer: V, pub whole: bool }
thread_local! {
    static ACTIVE: Cell<usize> = const { Cell::new(0) };
    static FRAMES: RefCell<Vec<(usize, Vec<Read>)>> = const { RefCell::new(Vec::new()) };
    static ORIGIN: RefCell<HashMap<usize, (u32, Option<usize>, Rc<Vec<V>>)>> = RefCell::new(HashMap::new());
}
pub fn addr(v: &V) -> Option<usize> {
    match v {
        V::Arr(r) => Some(Rc::as_ptr(r) as *const u8 as usize),
        V::Obj(r) => Some(Rc::as_ptr(r) as *const u8 as usize),
        V::Host(r) => Some(Rc::as_ptr(r) as *const u8 as usize),
        _ => None,
    }
}
#[inline] pub fn active() -> bool { ACTIVE.with(|a| a.get() > 0) }
pub fn clear_origins() { ORIGIN.with(|o| o.borrow_mut().clear()); }
/// start recording work whose own sources sit at `depth` and below (sources above it are outside the work)
pub fn begin(depth: usize) { ACTIVE.with(|a| a.set(a.get() + 1)); FRAMES.with(|f| f.borrow_mut().push((depth, vec![]))); }
pub fn end() -> Vec<Read> { ACTIVE.with(|a| a.set(a.get().saturating_sub(1))); FRAMES.with(|f| f.borrow_mut().pop().map(|x| reduce(x.1)).unwrap_or_default()) }
/// a value read only to read further into it is not itself a dependency: keep the deepest reads, and any read used whole
fn reduce(rs: Vec<Read>) -> Vec<Read> {
    let key = |r: &Read| -> String { let mut k = r.root.to_string(); for p in &r.path { k.push('\u{1}'); k.push_str(&to_str(p).unwrap_or_default()); } k };
    let keys: Vec<String> = rs.iter().map(key).collect();
    let mut inner: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for (r, k) in rs.iter().zip(&keys) { if r.path.is_empty() { continue; } if let Some(i) = k.rfind('\u{1}') { let mut p = &k[..i]; inner.insert(p); while let Some(j) = p.rfind('\u{1}') { p = &p[..j]; inner.insert(p); } } }
    let whole: std::collections::HashSet<&str> = rs.iter().zip(&keys).filter(|(r, _)| r.whole).map(|(_, k)| k.as_str()).collect();
    let mut seen = std::collections::HashSet::new();
    rs.iter().zip(&keys).filter(|(_, k)| (!inner.contains(k.as_str()) || whole.contains(k.as_str())) && seen.insert(k.as_str())).map(|(r, _)| r.clone()).collect()
}
fn record(at: Option<usize>, r: Read) { FRAMES.with(|f| for (depth, xs) in f.borrow_mut().iter_mut() { if at.map_or(true, |k| k < *depth) { xs.push(r.clone()); } }) }
/// a source value handed out under `root` (e.g. a context's current value): reads through it are tracked
/// `at`: where the source sits (None = outside every piece of work)
pub fn root(root: u32, at: Option<usize>, v: &V) {
    if let Some(a) = addr(v) { ORIGIN.with(|o| { o.borrow_mut().insert(a, (root, at, Rc::new(vec![]))); }); }
}
fn origin(v: &V) -> Option<(u32, Option<usize>, Rc<Vec<V>>)> { let a = addr(v)?; ORIGIN.with(|o| o.borrow().get(&a).cloned()) }
/// a keyed read of `v` answered `answer` (property, index, or a collection's get along `keys`)
pub fn on_read(v: &V, keys: &[V], answer: &V) {
    if !active() { return; }
    let Some((root, at, path)) = origin(v) else { return };
    let mut p = (*path).clone(); p.extend(keys.iter().cloned());
    if let Some(a) = addr(answer) { let p2 = Rc::new(p.clone()); ORIGIN.with(|o| { o.borrow_mut().insert(a, (root, at, p2)); }); }
    record(at, Read { root, path: p, answer: answer.clone(), whole: false });
}
/// `v` used in a way that may depend on all of it (iteration, conversion, a call taking it): recorded whole
pub fn on_whole(v: &V) {
    if !active() { return; }
    if let Some((root, at, path)) = origin(v) { record(at, Read { root, path: (*path).clone(), answer: v.clone(), whole: true }); }
}
