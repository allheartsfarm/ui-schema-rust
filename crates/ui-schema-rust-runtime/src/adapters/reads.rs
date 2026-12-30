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

/// a small fast hasher for the runtime's own tables (keys are paths and addresses, not attacker input)
#[derive(Default, Clone, Copy)]
pub struct Fx(u64);
impl std::hash::Hasher for Fx {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, bytes: &[u8]) { for c in bytes.chunks(8) { let mut b = [0u8; 8]; b[..c.len()].copy_from_slice(c); self.write_u64(u64::from_le_bytes(b)); } }
    fn write_u64(&mut self, x: u64) { self.0 = (self.0.rotate_left(5) ^ x).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95); }
    fn write_usize(&mut self, x: usize) { self.write_u64(x as u64) }
    fn write_u32(&mut self, x: u32) { self.write_u64(x as u64) }
    fn write_u8(&mut self, x: u8) { self.write_u64(x as u64) }
}
pub type FxBuild = std::hash::BuildHasherDefault<Fx>;
pub type FxMap<K, V> = HashMap<K, V, FxBuild>;
pub type FxSet<K> = std::collections::HashSet<K, FxBuild>;

/// a read path: a chain from a source (root) through keys, each step hashed (shared, never copied)
pub struct Step { pub parent: Option<Rc<Step>>, pub root: u32, pub key: V, pub hash: u64, pub len: usize }
impl Step {
    /// each key from the source to here, in order, with no list made
    pub fn walk(&self, f: &mut dyn FnMut(&V)) { if let Some(p) = self.parent.as_deref() { p.walk(f); f(&self.key); } }
    /// the keys from the source to here
    pub fn keys(&self) -> Vec<V> { let mut out = Vec::with_capacity(self.len); let mut s = Some(self); while let Some(x) = s { if x.parent.is_some() { out.push(x.key.clone()); } s = x.parent.as_deref(); } out.reverse(); out }
}
fn key_hash(k: &V) -> u64 {
    use std::hash::Hasher; let mut h = Fx::default();
    match k { V::Str(t) => { h.write_u8(1); h.write(t.as_bytes()); } V::Num(x) => { h.write_u8(2); h.write_u64(if *x == 0.0 { 0 } else { x.to_bits() }); } V::Bool(b) => { h.write_u8(3); h.write_u8(*b as u8); } _ => { h.write_u8(4); h.write_usize(addr(k).unwrap_or(0)); } }
    h.finish()
}
fn mix(a: u64, b: u64) -> u64 { (a.rotate_left(17) ^ b).wrapping_mul(0x9e37_79b9_7f4a_7c15) }
#[derive(Clone)]
pub struct Read { pub root: u32, pub at: Option<usize>, pub step: Rc<Step>, pub answer: V, pub whole: bool }
impl Read { pub fn path(&self) -> Vec<V> { self.step.keys() } }
thread_local! {
    static ACTIVE: Cell<usize> = const { Cell::new(0) };
    // every read of the frames open now, in order; each frame keeps where it started and its depth
    static LOG: RefCell<Vec<Read>> = const { RefCell::new(Vec::new()) };
    static FRAMES: RefCell<Vec<(usize, usize)>> = const { RefCell::new(Vec::new()) };
    // per open frame, the parts of LOG that belong to work inside it (frames ended inside it, reads replayed into it)
    static NESTED: RefCell<Vec<Vec<(usize, usize)>>> = const { RefCell::new(Vec::new()) };
    static ORIGIN: RefCell<FxMap<usize, (Option<usize>, Rc<Step>)>> = RefCell::new(FxMap::default());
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
/// run `f` with nothing recorded: reads made only to check what was recorded already (a reuse check reading the paths a
/// subtree read before) are not reads of the work around them; the subtree's own reads are replayed if it is reused, or
/// made again by its render if not
pub fn untracked<T>(f: impl FnOnce() -> T) -> T {
    let was = ACTIVE.with(|a| a.replace(0));
    let r = f();
    ACTIVE.with(|a| a.set(was));
    r
}
pub fn clear_origins() { ORIGIN.with(|o| o.borrow_mut().clear()); }
/// start recording work whose own sources sit at `depth` and below (sources above it are outside the work)
/// the runtime's direct reads (member_lit, direct Immutable methods) go through read() while this is on (rt::track_reads)
pub fn begin(depth: usize) { ACTIVE.with(|a| a.set(a.get() + 1)); crate::rt::track_reads(true); let start = LOG.with(|l| l.borrow().len()); FRAMES.with(|f| f.borrow_mut().push((start, depth))); NESTED.with(|n| n.borrow_mut().push(Vec::new())); }
/// the reads of the work begun last: outside sources only, the deepest reads, each once
pub fn end() -> Vec<Read> { end_split().0 }
/// the reads of the work begun last, and the part of them it made itself (not work nested in it, nor reads replayed
/// into it): the work alone depends on its own part; the work with everything inside it, on all
pub fn end_split() -> (Vec<Read>, Vec<Read>) {
    ACTIVE.with(|a| a.set(a.get().saturating_sub(1)));
    crate::rt::track_reads(active());
    let Some((start, depth)) = FRAMES.with(|f| f.borrow_mut().pop()) else { return (vec![], vec![]) };
    let nested = NESTED.with(|n| n.borrow_mut().pop()).unwrap_or_default();
    let (all, own, end) = LOG.with(|l| {
        let l = l.borrow();
        let all = reduce(&l[start..], depth);
        let own = if nested.is_empty() { all.clone() } else {
            // the stretches of the log between nested work, read in place
            let mut parts: Vec<&[Read]> = Vec::with_capacity(nested.len() + 1); let mut at = start;
            for &(a, b) in &nested { if a > at { parts.push(&l[at..a]); } at = at.max(b); }
            if at < l.len() { parts.push(&l[at..]); }
            reduce_parts(&parts, depth)
        };
        (all, own, l.len())
    });
    if FRAMES.with(|f| f.borrow().is_empty()) { LOG.with(|l| l.borrow_mut().clear()); }
    else { NESTED.with(|n| if let Some(top) = n.borrow_mut().last_mut() { top.push((start, end)); }); }
    (all, own)
}
/// reads kept from earlier work that is reused as it was: the work around it depends on them too
pub fn replay(rs: &[Read]) {
    if !active() { return; }
    let (a, b) = LOG.with(|l| { let mut l = l.borrow_mut(); let a = l.len(); l.extend(rs.iter().cloned()); (a, l.len()) });
    NESTED.with(|n| if let Some(top) = n.borrow_mut().last_mut() { top.push((a, b)); });
}
/// a value read only to read further into it is not itself a dependency: keep the deepest reads, and any read used whole
fn reduce(rs: &[Read], depth: usize) -> Vec<Read> { reduce_parts(&[rs], depth) }
fn reduce_parts(parts: &[&[Read]], depth: usize) -> Vec<Read> {
    let outside = |r: &Read| r.at.map_or(true, |k| k < depth);
    let mut inner: FxSet<u64> = FxSet::default(); let mut whole: FxSet<u64> = FxSet::default();
    for r in parts.iter().flat_map(|p| p.iter()).filter(|r| outside(r)) {
        if r.whole { whole.insert(r.step.hash); }
        let mut p = r.step.parent.as_deref(); while let Some(x) = p { if !inner.insert(x.hash) { break; } p = x.parent.as_deref(); }
    }
    let mut seen: FxSet<u64> = FxSet::default();
    parts.iter().flat_map(|p| p.iter()).filter(|r| outside(r) && (whole.contains(&r.step.hash) || !inner.contains(&r.step.hash)) && seen.insert(r.step.hash)).cloned().collect()
}
fn record(r: Read) { LOG.with(|l| l.borrow_mut().push(r)) }
/// a source value handed out under `root` (e.g. a context's current value): reads through it are tracked
/// `at`: where the source sits (None = outside every piece of work)
pub fn root(root: u32, at: Option<usize>, v: &V) {
    if let Some(a) = addr(v) { let step = Rc::new(Step { parent: None, root, key: V::Undef, hash: mix(0x5eed, root as u64), len: 0 }); ORIGIN.with(|o| { o.borrow_mut().insert(a, (at, step)); }); }
}
fn origin(v: &V) -> Option<(Option<usize>, Rc<Step>)> { let a = addr(v)?; ORIGIN.with(|o| o.borrow().get(&a).cloned()) }
/// a keyed read of `v` answered `answer` (property, index, or a collection's get along `keys`)
pub fn on_read(v: &V, keys: &[V], answer: &V) {
    if !active() { return; }
    let Some((at, mut step)) = origin(v) else { return };
    for k in keys { step = Rc::new(Step { root: step.root, hash: mix(step.hash, key_hash(k)), len: step.len + 1, key: k.clone(), parent: Some(step) }); }
    if let Some(a) = addr(answer) { ORIGIN.with(|o| { o.borrow_mut().insert(a, (at, step.clone())); }); }
    record(Read { root: step.root, at, step, answer: answer.clone(), whole: false });
}
/// `v` used in a way that may depend on all of it (iteration, conversion, a call taking it): recorded whole
pub fn on_whole(v: &V) {
    if !active() { return; }
    if let Some((at, step)) = origin(v) { record(Read { root: step.root, at, step, answer: v.clone(), whole: true }); }
}
