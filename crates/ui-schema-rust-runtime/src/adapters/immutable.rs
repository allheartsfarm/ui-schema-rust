// immutable-js's collections (https://github.com/immutable-js/immutable-js, MIT) as Rust values, behind the same ports
// the JavaScript adapter fills (convert/src/adapters/js-immutable.mjs): List, Map, OrderedMap, Set, OrderedSet, Seq,
// Record. Written from immutable-js's documented behaviour, not translated from its source.
// Every kind keeps its values in the generated façade's store (adapters/facade, from the library map: Immutable over
// imbl, or Rust std in the own build): List and indexed Seqs a sequence of values, every other kind entries in the
// order immutable-js visits them (a set's items as keys) with a key index. A change makes a new value, except on a value
// made mutable (asMutable / inside withMutations), which changes in place and returns itself. What this file still adds
// over the store (Records, Seqs, value equality, notSetValue, negative indexes, lists growing past their end) are
// immutable-js behaviours the façade's concepts don't hold yet.
use crate::rt::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::adapters::facade::{Store, facade_runtime::Store as S};


#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { List, Map, OrderedMap, Set, OrderedSet, IndexedSeq, KeyedSeq, SetSeq, Record }
impl Kind {
    pub fn name(self) -> &'static str { match self { Kind::List => "List", Kind::Map => "Map", Kind::OrderedMap => "OrderedMap", Kind::Set => "Set", Kind::OrderedSet => "OrderedSet", Kind::IndexedSeq => "IndexedSeq", Kind::KeyedSeq => "KeyedSeq", Kind::SetSeq => "SetSeq", Kind::Record => "Record" } }
    pub fn keyed(self) -> bool { matches!(self, Kind::Map | Kind::OrderedMap | Kind::KeyedSeq | Kind::Record) }
    pub fn indexed(self) -> bool { matches!(self, Kind::List | Kind::IndexedSeq) }
    pub fn set_like(self) -> bool { matches!(self, Kind::Set | Kind::OrderedSet | Kind::SetSeq) }
    pub fn ordered(self) -> bool { !matches!(self, Kind::Map | Kind::Set) }
    pub fn seq(self) -> bool { matches!(self, Kind::IndexedSeq | Kind::KeyedSeq | Kind::SetSeq) }
}

/// one collection: its kind, its store (a sequence of values for indexed kinds, entries with a key index otherwise)
/// sized: false for a Seq whose length Immutable does not know until it is walked (filter, flatMap ... of a Seq: size undefined)
/// lazy: a Seq's map/filter/filterNot not yet run (Immutable's mapFactory/filterFactory): its callbacks run when it is
/// read, again on every read through a method, and stop early for first/get/find/some/every/includes; any other read
/// (another file's as_coll) runs them once and keeps the answer in the store
pub struct Coll { pub kind: Kind, pub store: RefCell<Store>, pub mutable: Cell<bool>, pub name: String, pub rtype: Option<Rc<RecordType>>, pub sized: Cell<bool>, pub lazy: RefCell<Option<Rc<Lazy>>>, pub prep: std::cell::OnceCell<Prep> }
/// a step not yet run over `src`: map, or keep the items whose test answers `keep` (filter true, filterNot false)
pub struct Lazy { src: V, op: LazyOp, f: V }
#[derive(Clone, Copy)] enum LazyOp { Map, Keep(bool) }
/// which of the program's written keys (rt::key_slot) a map holds, and their values in slot order; `known`: how many
/// slots existed when it was made (a slot made later is not in it)
pub struct Prep { pub held: u128, pub known: u8, pub vals: Box<[V]> }
impl Host for Coll { fn kind(&self) -> &'static str { self.kind.name() } fn as_any(&self) -> &dyn std::any::Any { self } #[inline] fn imm(&self) -> Option<&Coll> { Some(self) } }
impl Coll {
    /// [key, value] entries in order (keyed kinds; a set's items as both)
    pub fn es(&self) -> Vec<(V, V)> { match &*self.store.borrow() { S::Ordered(o) => { let mut out = Vec::with_capacity(o.live); o.each(|k, x| { out.push((k.0.clone(), x.clone())); true }); out } S::Seq(xs) => xs.iter().cloned().enumerate().map(|(i, x)| (n(i as f64), x)).collect() } }
    /// the values in order (a set's items)
    pub fn xs(&self) -> Vec<V> { match &*self.store.borrow() { S::Seq(xs) => xs.iter().cloned().collect(), S::Ordered(o) => { let mut out = Vec::with_capacity(o.live); o.each(|k, x| { out.push(if self.kind.set_like() { k.0.clone() } else { x.clone() }); true }); out } } }
    pub fn len(&self) -> usize { self.store.borrow().size() }
}
/// a store of this kind: values in order, or entries (a set's items as keys) made unique by is(), a later value for a
/// key replacing the earlier one's value in its place
fn store_of(kind: Kind, items: impl IntoIterator<Item = V>, entries: impl IntoIterator<Item = (V, V)>) -> Store {
    semantics();
    if kind.indexed() { S::seq(items.into_iter().collect()) }
    else if kind.set_like() { S::ordered(items.into_iter().map(|x| (x.clone(), x)).collect()) }
    else { S::ordered(entries.into_iter().collect()) }
}
/// Immutable's own values compare by value (is) as keys: the façade's language recipe asks this file for them
fn semantics() {
    thread_local! { static ONCE: Cell<bool> = const { Cell::new(false) }; }
    if ONCE.with(|o| o.replace(true)) { return; }
    crate::adapters::facade::lang_js_rt::value_semantics(crate::adapters::facade::lang_js_rt::ValueSemantics {
        // every collection in one bucket, told apart by is() (a hash that agrees with value equality)
        hash: |v| as_coll(v).map(|_| 0x1_0000_u64),
        eq: |a, b| if is_imm(a) || is_imm(b) { Some(is(a, b)) } else { None },
    });
}

pub fn coll(kind: Kind, items: impl IntoIterator<Item = V>, entries: impl IntoIterator<Item = (V, V)>) -> V {
    V::Host(Rc::new(Coll { kind, store: RefCell::new(store_of(kind, items, entries)), mutable: Cell::new(false), name: String::new(), rtype: None, sized: Cell::new(true), lazy: RefCell::new(None), prep: Default::default() }))
}
pub fn list(xs: Vec<V>) -> V { coll(Kind::List, xs, vec![]) }
pub fn map(ordered: bool, entries: Vec<(V, V)>) -> V { coll(if ordered { Kind::OrderedMap } else { Kind::Map }, vec![], entries) }
pub fn set(ordered: bool, items: Vec<V>) -> V { coll(if ordered { Kind::OrderedSet } else { Kind::Set }, items, vec![]) }
pub fn record(name: &str, entries: impl IntoIterator<Item = (V, V)>) -> V { record_typed(None, name, entries) }
/// a record of a type made here (Record({...}, name)): it keeps the type, whose defaults delete and clear go back to
pub fn record_typed(rtype: Option<Rc<RecordType>>, name: &str, entries: impl IntoIterator<Item = (V, V)>) -> V { V::Host(Rc::new(Coll { kind: Kind::Record, store: RefCell::new(store_of(Kind::Record, None, entries)), mutable: Cell::new(false), name: name.to_string(), rtype, sized: Cell::new(true), lazy: RefCell::new(None), prep: Default::default() })) }


/// Record(defaults, name?): a record type (a factory, called with or without new). Its records have exactly the
/// defaults' keys, in their order; a key the values given don't name keeps its default; unknown keys are left out.
pub struct RecordType { pub name: String, pub defaults: Vec<(V, V)>, pub named: bool, pub class: Option<&'static str> }
/// the record type as a value (the factory): its type shared by every record it makes
pub struct RecordTypeV(pub Rc<RecordType>);
impl Host for RecordTypeV { fn kind(&self) -> &'static str { "RecordType" } fn as_any(&self) -> &dyn std::any::Any { self } }
/// the record type of a class extending one (class UIStorePro extends Record({...})): the base's keys and defaults,
/// named as Immutable's getDescriptiveName names its records (the base's own name, else the class's), made once per class
pub fn class_record_type(cls: &Rc<crate::rt::Class>, base: &Rc<RecordType>) -> Rc<RecordType> {
    thread_local! { static BY_CLASS: RefCell<Vec<(&'static str, Rc<RecordType>)>> = RefCell::new(Vec::new()); }
    BY_CLASS.with(|m| {
        if let Some((_, rt)) = m.borrow().iter().find(|(id, _)| *id == cls.id) { return rt.clone(); }
        let rt = Rc::new(RecordType { name: if base.named { base.name.clone() } else { cls.name.to_string() }, defaults: base.defaults.clone(), named: base.named, class: Some(cls.id) });
        m.borrow_mut().push((cls.id, rt.clone()));
        rt
    })
}
pub fn record_type_of(v: &V) -> Option<Rc<RecordType>> { if let V::Host(h) = v { h.as_any().downcast_ref::<RecordTypeV>().map(|r| r.0.clone()) } else { None } }
pub fn make_record_type(defaults: &V, name: &V) -> R {
    let defaults = match defaults {
        V::Obj(o) => { let o = o.borrow(); o.keys.iter().zip(o.vals.iter()).map(|(k, x)| (s(k), x.clone())).collect() }
        x if as_coll(x).map(|c| c.kind.keyed()).unwrap_or(false) => pairs(as_coll(x).unwrap()),
        V::Undef | V::Null => return Err(type_error("Can not call `Record` with a non-object as default values. Use a plain javascript object instead.")),
        _ => return Err(type_error("Can not call `Record` with a non-object as default values. Use a plain javascript object instead.")),
    };
    let (name, named) = match name { V::Undef | V::Null => ("Record".to_string(), false), x => (to_str(x)?, true) };
    Ok(V::Host(Rc::new(RecordTypeV(Rc::new(RecordType { name, defaults, named, class: None })))))
}
/// RecordType(values) / new RecordType(values): the defaults, each replaced by the value given under its key
pub fn new_record(rt: &Rc<RecordType>, values: &V) -> R {
    let given: Vec<(V, V)> = match values {
        V::Undef | V::Null => vec![],
        V::Obj(o) => { let o = o.borrow(); o.keys.iter().zip(o.vals.iter()).map(|(k, x)| (s(k), x.clone())).collect() }
        x if as_coll(x).map(|c| c.kind.keyed()).unwrap_or(false) => pairs(as_coll(x).unwrap()),
        _ => vec![],
    };
    // a value given as undefined reads as the default, as Immutable keeps undefined for "not set"
    let entries: Vec<(V, V)> = rt.defaults.iter().map(|(k, d)| (k.clone(), given.iter().rev().find(|(g, _)| is(g, k)).map(|(_, x)| x.clone()).filter(|x| !matches!(x, V::Undef)).unwrap_or_else(|| d.clone()))).collect();
    Ok(record_typed(Some(rt.clone()), &rt.name, entries))
}
/// the collection, its lazy steps run first (kept in its store) when it has any
pub fn as_coll(v: &V) -> Option<&Coll> { let c = coll_raw(v)?; force(c); Some(c) }
/// the collection as it is, lazy steps not run (its kind, size known without them, the lazy steps themselves)
pub fn coll_raw(v: &V) -> Option<&Coll> { if let V::Host(h) = v { h.imm() } else { None } }
/// the collection when it has no lazy steps pending (a fast path that reads its store must not run them)
pub fn coll_ready(v: &V) -> Option<&Coll> { coll_raw(v).filter(|c| !is_lazy(c)) }
pub fn is_imm(v: &V) -> bool { coll_raw(v).is_some() }
pub fn kind_of(v: &V) -> Option<Kind> { coll_raw(v).map(|c| c.kind) }
fn is_lazy(c: &Coll) -> bool { c.lazy.borrow().is_some() }
/// whether v is a lazy Seq whose steps haven't run yet (a check that must not run them asks this first)
pub fn lazy_pending(v: &V) -> bool { coll_raw(v).map_or(false, is_lazy) }
/// a Seq of `kind` whose items are `op` over src's, run when read
fn lazy_of(src: &V, kind: Kind, op: LazyOp, f: V, sized: bool) -> V {
    V::Host(Rc::new(Coll { kind, store: RefCell::new(store_of(kind, None, None)), mutable: Cell::new(false), name: String::new(), rtype: None, sized: Cell::new(sized), lazy: RefCell::new(Some(Rc::new(Lazy { src: src.clone(), op, f }))), prep: Default::default() }))
}
/// each [key, value] of v in order, its lazy steps run as they go; `each` answering false stops the walk (and every
/// step under it: no callback runs past the item that stopped it). Answers false when stopped.
fn walk(v: &V, each: &mut dyn FnMut(V, V) -> Result<bool, V>) -> Result<bool, V> {
    let c = coll_raw(v).unwrap();
    let lz = c.lazy.borrow().clone();
    match lz {
        None => { for (k, x) in c.es() { if !each(k, x)? { return Ok(false); } } Ok(true) }
        Some(l) => walk_lazy(&l, c.kind.indexed(), each),
    }
}
fn walk_lazy(l: &Lazy, indexed: bool, each: &mut dyn FnMut(V, V) -> Result<bool, V>) -> Result<bool, V> {
    let mut i = 0usize;
    walk(&l.src, &mut |k, x| match l.op {
        LazyOp::Map => { let y = call(&l.f, &[x, k.clone(), l.src.clone()])?; each(k, y) }
        // a kept item of an indexed Seq takes the next index (Immutable renumbers a filtered indexed Seq)
        LazyOp::Keep(keep) => if truthy(&call(&l.f, &[x.clone(), k.clone(), l.src.clone()])?) == keep { let k = if indexed { let at = n(i as f64); i += 1; at } else { k }; each(k, x) } else { Ok(true) },
    })
}
fn store_from(kind: Kind, ps: Vec<(V, V)>) -> Store {
    if kind.keyed() { store_of(kind, None, ps) } else { store_of(kind, ps.into_iter().map(|(_, x)| x), None) }
}
/// run a lazy Seq's steps once and keep the answer (a callback that throws leaves the items made before it)
fn force(c: &Coll) {
    let Some(l) = c.lazy.borrow_mut().take() else { return };
    let mut ps = vec![];
    let _ = walk_lazy(&l, c.kind.indexed(), &mut |k, x| { ps.push((k, x)); Ok(true) });
    *c.store.borrow_mut() = store_from(c.kind, ps);
}
/// a lazy Seq's items as a new plain Seq, its steps run now (the next read runs them again, as Immutable does)
fn fresh(v: &V) -> R {
    let c = coll_raw(v).unwrap();
    let mut ps = vec![];
    walk(v, &mut |k, x| { ps.push((k, x)); Ok(true) })?;
    Ok(V::Host(Rc::new(Coll { kind: c.kind, store: RefCell::new(store_from(c.kind, ps)), mutable: Cell::new(false), name: String::new(), rtype: None, sized: Cell::new(c.sized.get()), lazy: RefCell::new(None), prep: Default::default() })))
}
/// the size of v without running lazy steps where Immutable knows it (map keeps its source's size)
fn size_of(v: &V) -> usize {
    let c = coll_raw(v).unwrap();
    let lz = c.lazy.borrow().clone();
    match lz {
        None => c.len(),
        Some(l) if matches!(l.op, LazyOp::Map) => size_of(&l.src),
        Some(_) => { let mut k = 0; let _ = walk(v, &mut |_, _| { k += 1; Ok(true) }); k }
    }
}
/// a method of a lazy Seq: reads that stop early walk only as far as they need; map/filter/filterNot add a step;
/// any other method runs the steps into a plain Seq and asks it
fn lazy_method(v: &V, c: &Coll, name: &str, args: &[V], text: &str) -> R {
    let a = |i| arg(args, i);
    let f = a(0);
    let test = |x: &V, k: &V| -> Result<bool, V> { Ok(truthy(&call(&f, &[x.clone(), k.clone(), v.clone()])?)) };
    match name {
        "size" => Ok(if c.sized.get() { n(size_of(v) as f64) } else { V::Undef }),
        "map" => Ok(lazy_of(v, c.kind, LazyOp::Map, f.clone(), c.sized.get())),
        "filter" | "filterNot" => Ok(lazy_of(v, c.kind, LazyOp::Keep(name == "filter"), f.clone(), false)),
        "toSeq" => Ok(v.clone()),
        "first" => { let mut got = None; walk(v, &mut |_, x| { got = Some(x); Ok(false) })?; Ok(got.unwrap_or(a(0))) }
        "find" => { let mut got = None; walk(v, &mut |k, x| { if test(&x, &k)? { got = Some(x); Ok(false) } else { Ok(true) } })?; Ok(got.unwrap_or(a(1))) }
        "findIndex" if c.kind.indexed() => { let mut got = n(-1.0); walk(v, &mut |k, x| { if test(&x, &k)? { got = k; Ok(false) } else { Ok(true) } })?; Ok(got) }
        "some" => Ok(V::Bool(!walk(v, &mut |k, x| Ok(!test(&x, &k)?))?)),
        "every" => walk(v, &mut |k, x| test(&x, &k)).map(V::Bool),
        "includes" | "contains" => { let want = a(0); Ok(V::Bool(!walk(v, &mut |_, x| Ok(!is(&x, &want)))?)) }
        "get" => {
            let l = c.lazy.borrow().clone().unwrap();
            // a mapped Seq reads its source's item and maps that one alone (mapFactory's get)
            if let (LazyOp::Map, Some(sc)) = (l.op, coll_raw(&l.src)) {
                if !is_lazy(sc) {
                    let k = if sc.kind.indexed() { match index_of_key(sc.len(), &a(0)) { Some(i) => n(i as f64), None => return Ok(a(1)) } } else { a(0) };
                    if !has(&l.src, &k) { return Ok(a(1)); }
                    let x = get(&l.src, &k, &V::Undef).unwrap_or(V::Undef);
                    return call(&l.f, &[x, k, l.src.clone()]);
                }
            }
            let want = a(0); let mut got = None;
            walk(v, &mut |k, x| { if is(&k, &want) { got = Some(x); Ok(false) } else { Ok(true) } })?;
            Ok(got.unwrap_or(a(1)))
        }
        _ => { let t = fresh(v)?; method(&t, name, args, text) }
    }
}
pub fn is_list(v: &V) -> bool { kind_of(v) == Some(Kind::List) }
pub fn is_map(v: &V) -> bool { matches!(kind_of(v), Some(Kind::Map | Kind::OrderedMap)) }
pub fn is_ordered_map(v: &V) -> bool { kind_of(v) == Some(Kind::OrderedMap) }
pub fn is_set(v: &V) -> bool { matches!(kind_of(v), Some(Kind::Set | Kind::OrderedSet)) }
pub fn is_record(v: &V) -> bool { kind_of(v) == Some(Kind::Record) }
pub fn is_seq(v: &V) -> bool { kind_of(v).map(|k| k.seq()).unwrap_or(false) }

// the collection's [key, value] pairs in order (indexed: index as key; set: value as key)
pub fn pairs(c: &Coll) -> Vec<(V, V)> { c.es() }
pub fn values(v: &V) -> Option<Vec<V>> { let c = as_coll(v)?; Some(c.xs()) }
pub fn size(v: &V) -> Option<usize> { let c = as_coll(v)?; Some(c.len()) }

/// a new value of the same kind (or `kind`), or this one changed in place when it is mutable
fn rebuild(v: &V, kind: Kind, items: impl IntoIterator<Item = V>, entries: impl IntoIterator<Item = (V, V)>) -> V {
    let c = as_coll(v).unwrap();
    if c.mutable.get() && c.kind == kind { *c.store.borrow_mut() = store_of(kind, items, entries); return v.clone(); }
    if kind == Kind::Record { return record_typed(c.rtype.clone(), &c.name, entries); }
    coll(kind, items, entries)
}
/// this value with its store changed (in place when it is mutable)
fn with_store(v: &V, st: Store) -> V {
    let c = as_coll(v).unwrap();
    if c.mutable.get() { *c.store.borrow_mut() = st; return v.clone(); }
    let (name, rtype) = if c.kind == Kind::Record { (c.name.clone(), c.rtype.clone()) } else { (String::new(), None) };
    V::Host(Rc::new(Coll { kind: c.kind, store: RefCell::new(st), mutable: Cell::new(false), name, rtype, sized: Cell::new(true), lazy: RefCell::new(None), prep: Default::default() }))
}
fn with_entries(v: &V, entries: impl IntoIterator<Item = (V, V)>) -> V { let k = as_coll(v).unwrap().kind; rebuild(v, k, None, entries) }
fn with_items(v: &V, items: impl IntoIterator<Item = V>) -> V { let k = as_coll(v).unwrap().kind; rebuild(v, k, items, None) }


/// Immutable.is: SameValueZero for plain values, value equality for collections (and valueOf/equals of others)
/// a collection that can no longer change: not made mutable (asMutable / withMutations) and with no step left to run
pub fn settled(v: &V) -> bool { as_coll(v).map_or(false, |c| !c.mutable.get() && c.lazy.borrow().is_none()) }
pub fn is(a: &V, b: &V) -> bool {
    if same_value_zero(a, b) { return true; }
    let (x, y) = match (as_coll(a), as_coll(b)) { (Some(x), Some(y)) => (x, y), _ => return false };
    deep_equal(x, y)
}
fn deep_equal(x: &Coll, y: &Coll) -> bool {
    if x.kind.keyed() != y.kind.keyed() || x.kind.indexed() != y.kind.indexed() || x.kind.ordered() != y.kind.ordered() || x.kind.set_like() != y.kind.set_like() { return false; }
    if x.kind == Kind::Record || y.kind == Kind::Record { if x.kind != y.kind || x.name != y.name { return false; } }
    let (px, py) = (pairs(x), pairs(y));
    if px.len() != py.len() { return false; }
    if x.kind.ordered() { return px.iter().zip(&py).all(|((k1, v1), (k2, v2))| is(k1, k2) && is(v1, v2)); }
    if x.kind.set_like() { return px.iter().all(|(k, _)| py.iter().any(|(k2, _)| is(k, k2))); }
    px.iter().all(|(k, v)| py.iter().any(|(k2, v2)| is(k, k2) && is(v, v2)))
}

/// immutable-js's wrapIndex: a number as it is (negative counts from the end), text only when it is a whole uint32
fn wrap_index(size: usize, k: &V) -> Option<f64> {
    let i = match k { V::Num(x) => *x, _ => { let t = to_str(k).ok()?; let u: u64 = t.parse().ok()?; if u.to_string() != t || u >= 4294967295 { return None; } u as f64 } };
    Some(if i < 0.0 { size as f64 + i } else { i })
}
fn index_of_key(len: usize, k: &V) -> Option<usize> { match wrap_index(len, k) { Some(i) if i >= 0.0 && i < len as f64 => Some(i as usize), _ => None } }

/// the prepared form of a keyed collection that never changes (not mutable, not a record), made on first use
#[inline]
fn prep_of(c: &Coll) -> Option<&Prep> {
    if let Some(p) = c.prep.get() { return Some(p); }
    if c.mutable.get() || c.kind.indexed() || c.kind.set_like() || c.kind == Kind::Record { return None; }
    let st = c.store.borrow();
    let S::Ordered(o) = &*st else { return None };
    let known = slots_known();
    let mut found: Vec<(u8, V)> = Vec::with_capacity(o.live);
    o.each(|k, x| { if let V::Str(t) = &k.0 { if let Some(i) = slot_of_text(t) { found.push((i, x.clone())); } } true });
    found.sort_by_key(|e| e.0);
    let mut held = 0u128; for (i, _) in &found { held |= 1u128 << i; }
    Some(c.prep.get_or_init(|| Prep { held, known, vals: found.into_iter().map(|e| e.1).collect() }))
}
/// the written keys a map holds, when every slot up to `top` was known as it was prepared
#[inline]
/// the prepared form's held slots and how many slots it knows (rt::SkipFirst)
pub fn held_and_known(c: &Coll) -> Option<(u128, u8)> { let p = prep_of(c)?; Some((p.held, p.known)) }
/// whether reads are being recorded (rt::SkipFirst asks once per loop)
pub fn reads_active_any() -> bool { crate::adapters::reads::active() }
pub fn slots_held(c: &Coll, top: u8) -> Option<u128> { let p = prep_of(c)?; if top < p.known { Some(p.held) } else { None } }
/// a read by a written key's slot: Some(the value or None) when the prepared form answers it
#[inline]
/// a schema node's keyword by its slot, from the prepared form made on the node's first read: one call to find the
/// collection, no lazy test (a prepared collection has none pending)
#[inline]
pub fn slot_prepared(v: &V, slot: u8) -> Option<Option<&V>> {
    let V::Host(h) = v else { return None };
    let p = h.imm()?.prep.get()?;
    if slot >= p.known { return None; }
    let bit = 1u128 << slot;
    Some(if p.held & bit == 0 { None } else { p.vals.get((p.held & (bit - 1)).count_ones() as usize) })
}
pub fn slot_get(c: &Coll, slot: u8) -> Option<Option<&V>> {
    let p = prep_of(c)?;
    if slot >= p.known { return None; }
    let bit = 1u128 << slot;
    Some(if p.held & bit == 0 { None } else { p.vals.get((p.held & (bit - 1)).count_ones() as usize) })
}
pub fn get(v: &V, k: &V, not_set: &V) -> Option<V> {
    let c = as_coll(v)?;
    let st = c.store.borrow();
    Some(if c.kind.indexed() { index_of_key(st.size(), k).and_then(|i| st.get(&n(i as f64), false)).unwrap_or_else(|| not_set.clone()) }
        else { st.get(k, false).unwrap_or_else(|| not_set.clone()) })
}
pub fn has(v: &V, k: &V) -> bool {
    let c = match as_coll(v) { Some(c) => c, None => return false };
    let st = c.store.borrow();
    if c.kind.indexed() { index_of_key(st.size(), k).is_some() } else { st.get(k, false).is_some() }
}
fn set_key(v: &V, k: &V, x: V) -> R {
    let c = as_coll(v).unwrap();
    if c.kind.indexed() {
        let len = c.len();
        let i = match wrap_index(len, k) { Some(i) if i >= 0.0 => i, _ => return Err(error("RangeError", "Index out of bounds")) };
        // past the end the list grows, its holes undefined (the store does this)
        let st = c.store.borrow().put(n(i), x, false);
        return Ok(with_store(v, st));
    }
    if c.kind == Kind::Record && !has(v, k) { return Err(type_error(&format!("Cannot set unknown key \"{}\" on {}", to_str(k)?, c.name))); }
    // the key's place stays; a new key goes last
    let st = c.store.borrow().put(k.clone(), x, false);
    Ok(with_store(v, st))
}
fn remove_key(v: &V, k: &V) -> R {
    let c = as_coll(v).unwrap();
    // a record of a known type keeps the key, back at its default (Record#remove; deleteIn/removeIn end here too)
    if c.kind == Kind::Record { if let Some(rt) = c.rtype.clone() {
        if !has(v, k) { return Ok(v.clone()); }
        let d = rt.defaults.iter().find(|(d, _)| is(d, k)).map(|(_, x)| x.clone()).unwrap_or(V::Undef);
        let st = c.store.borrow().put(k.clone(), d, false);
        return Ok(with_store(v, st));
    } }
    if c.kind.indexed() { let len = c.len(); return Ok(match index_of_key(len, k) { Some(i) => { let st = c.store.borrow().remove(&n(i as f64), false); with_store(v, st) } None => with_store(v, c.store.borrow().clone()) }); }
    // an unordered Map or Set keeps its few entries in one array (immutable-js's ArrayMapNode): a removed entry's slot
    // takes the last entry, so the order after a removal is immutable-js's; ordered kinds keep their order
    let swap = matches!(c.kind, Kind::Map | Kind::Set);
    let st = if swap { c.store.borrow().remove_swap(k, false) } else { c.store.borrow().remove(k, false) };
    Ok(with_store(v, st))
}


/// the items for...of visits: a list's values, a map's [key, value] pairs, a set's values
pub fn items(v: &V) -> Option<Vec<V>> { let c = as_coll(v)?; Some(if c.kind.keyed() { c.es().iter().map(|(k, x)| arr(vec![k.clone(), x.clone()])).collect() } else { c.xs() }) }

// ---- making values ------------------------------------------------------------------------------------------------
/// List(value) / Set(value) / Seq(value) ...: from an array, a collection, an iterable text; empty for undefined or null
fn values_of_input(v: &V) -> Result<Vec<V>, V> {
    Ok(match v {
        V::Undef | V::Null => vec![],
        V::Arr(xs) => xs.borrow().clone(),
        V::Str(t) => t.chars().map(|c| s(&c.to_string())).collect(),
        _ => if let Some(c) = as_coll(v) { if c.kind.keyed() && !c.kind.seq() { c.es().iter().map(|(_, x)| x.clone()).collect() } else { values(v).unwrap() } }
            else if let Some(xs) = crate::adapters::js::iterate(v)? { xs }
            else { return Err(type_error(&format!("Expected Array or collection object of values: {}", to_str(v).unwrap_or_default()))); },
    })
}
/// a List, Set or OrderedSet made from, concatenated with or merged with a keyed collection (a Map, a Record, a keyed
/// Seq) takes its [key, value] entries, as Immutable 5 does (List([1]).concat(Map({a: 1})) is [1, ["a", 1]],
/// Set(Map({a: 1})) is {["a", 1]}); an indexed Seq takes only the values
fn items_of_input(kind: Kind, o: &V) -> Result<Vec<V>, V> {
    if !kind.seq() { if let Some(c) = as_coll(o) { if c.kind.keyed() { return Ok(c.es().iter().map(|(k, x)| arr(vec![k.clone(), x.clone()])).collect()); } } }
    values_of_input(o)
}
fn entries_of_input(v: &V) -> Result<Vec<(V, V)>, V> {
    // Map(x) / OrderedMap(x): a plain object's own keys, a keyed collection's entries; anything else iterable
    // (an array, a List, a Set, a text) is read as [key, value] entries, each of which must be an object
    // (immutable-js's fromEntrySeq: "Expected [K, V] tuple: <entry>")
    fn entry(e: &V) -> Result<(V, V), V> {
        match e { V::Obj(_) | V::Arr(_) | V::Host(_) | V::Func(_) => Ok((crate::rt::property(e, &n(0.0))?, crate::rt::property(e, &n(1.0))?)), _ => Err(type_error(&format!("Expected [K, V] tuple: {}", to_str(e)?))) }
    }
    Ok(match v {
        V::Undef | V::Null => vec![],
        V::Obj(o) => { let o = o.borrow(); o.keys.iter().zip(&o.vals).map(|(k, x)| (s(k), x.clone())).collect() }
        _ => if let Some(c) = as_coll(v) {
                if c.kind.keyed() { c.es() } else { let mut out = vec![]; for e in c.xs().iter() { out.push(entry(e)?); } out }
            } else if let Some(xs) = crate::adapters::js::iterate(v)? { let mut out = vec![]; for e in xs { out.push(entry(&e)?); } out }
            else { return Err(type_error(&format!("Expected Array or collection object of [k, v] entries, or keyed object: {}", to_str(v)?))); },
    })
}
pub fn make(kind: Kind, args: &[V]) -> R {
    let v = arg(args, 0);
    if let Some(c) = as_coll(&v) { if c.kind == kind { return Ok(v); } }
    let made = match kind {
        Kind::List | Kind::Set | Kind::OrderedSet => coll(kind, items_of_input(kind, &v)?, vec![]),
        Kind::Map | Kind::OrderedMap => coll(kind, vec![], entries_of_input(&v)?),
        _ => return Err(type_error("no such collection")),
    };
    Ok(if kind != Kind::List && as_coll(&made).map_or(false, |c| c.len() == 0) { empty_of(kind, made) } else { made })
}
thread_local! { static EMPTY: RefCell<Vec<(Kind, V)>> = RefCell::new(Vec::new()); }
/// an empty Map, OrderedMap, Set or OrderedSet from a constructor is one value per kind, as Immutable 5.1.3's emptyMap,
/// emptySet ... are (Set() === Set([])); its emptyList makes a new list each time, so List() !== List([]) stays so. A
/// mutable copy is still a copy (asMutable)
fn empty_of(kind: Kind, made: V) -> V {
    EMPTY.with(|e| { let mut e = e.borrow_mut(); if let Some((_, x)) = e.iter().find(|(k, _)| *k == kind) { return x.clone(); } e.push((kind, made.clone())); made })
}
/// Seq(value): an indexed seq of an array, a keyed seq of an object, the collection's own seq kind of a collection
pub fn make_seq(args: &[V]) -> R {
    let v = arg(args, 0);
    if let Some(c) = as_coll(&v) {
        if c.kind.seq() { return Ok(v); }
        return Ok(if c.kind.keyed() { coll(Kind::KeyedSeq, vec![], c.es()) } else if c.kind.set_like() { coll(Kind::SetSeq, c.xs(), vec![]) } else { coll(Kind::IndexedSeq, c.xs(), vec![]) });
    }
    // a JavaScript Map iterates its entries (a keyed Seq), a Set its keys (a set Seq), as immutable-js tells them apart
    if let V::Host(h) = &v {
        if let Some(m) = h.as_any().downcast_ref::<crate::adapters::js::MapV>() { return Ok(coll(Kind::KeyedSeq, vec![], m.entries.borrow().clone())); }
        if let Some(m) = h.as_any().downcast_ref::<crate::adapters::js::SetV>() { return Ok(coll(Kind::SetSeq, m.items.borrow().clone(), vec![])); }
    }
    match &v { V::Obj(_) => Ok(coll(Kind::KeyedSeq, vec![], entries_of_input(&v)?)), _ => Ok(coll(Kind::IndexedSeq, values_of_input(&v)?, vec![])) }
}
/// fromJS(value): arrays to Lists and plain objects to Maps, deeply
pub fn from_js(v: &V) -> V {
    match v {
        V::Arr(xs) => list(xs.borrow().iter().map(from_js).collect()),
        V::Obj(o) if o.borrow().class.is_none() && o.borrow().proto.is_none() => { let o = o.borrow(); map(false, o.keys.iter().zip(&o.vals).map(|(k, x)| (s(k), from_js(x))).collect()) }
        _ => v.clone(),
    }
}
/// toJS(): Lists and Sets to arrays, Maps to objects (keys as text), deeply; plain arrays and objects on the way are
/// copied with their contents converted (immutable-js's toJS treats them as data structures too)
pub fn to_js(v: &V) -> Result<V, V> {
    let c = match as_coll(v) {
        Some(c) => c,
        None => return match v {
            V::Arr(xs) => { let xs = xs.borrow().clone(); Ok(arr(xs.iter().map(to_js).collect::<Result<Vec<_>, _>>()?)) }
            V::Obj(o) if o.borrow().class.is_none() && o.borrow().proto.is_none() => {
                // a copy of a plain object: its keys are already distinct and in JavaScript's order, so the copy shares
                // its key list and only its values are made (a key placed by a search of the ones before it made a copy
                // of a long object, a form's 1,000 values, cost the square of its length)
                let (keys, vals) = { let o = o.borrow(); (o.keys.clone(), o.vals.clone()) };
                let vals = vals.iter().map(to_js).collect::<Result<Vec<_>, _>>()?;
                Ok(V::Obj(Rc::new(crate::rt::Marked::new(Obj { keys, vals, ..Default::default() }))))
            }
            _ => Ok(v.clone()),
        },
    };
    if c.kind.keyed() { return keyed_obj(&c.es(), to_js); }
    let mut out = vec![]; for x in c.xs().iter() { out.push(to_js(x)?); } Ok(arr(out))
}
/// a keyed collection written to a plain object (`obj[String(k)] = f(v)` for each entry, in order). Keys that are all
/// texts are distinct (a collection holds a key once) and, none being an array index, keep their order: the object takes
/// them as they are. Any other key may land on an earlier one's text or an index's place, so it is set one by one.
fn keyed_obj(es: &[(V, V)], f: impl Fn(&V) -> Result<V, V>) -> Result<V, V> {
    let plain = es.iter().all(|(k, _)| matches!(k, V::Str(s) if !index_like(s)));
    let mut o = Obj::default();
    if plain {
        let mut keys = Vec::with_capacity(es.len()); let mut vals = Vec::with_capacity(es.len());
        for (k, x) in es { let V::Str(s) = k else { unreachable!() }; keys.push(crate::rt::key_text(s)); vals.push(f(x)?); }
        o.keys = crate::rt::Keys::shared(&Rc::new(keys)); o.vals = vals;
    } else {
        for (k, x) in es { o.set(&to_str(k)?, f(x)?); }
    }
    Ok(V::Obj(Rc::new(crate::rt::Marked::new(o))))
}
/// a key JavaScript puts in an object's index places (a canonical whole number below 2^32 - 1), not in order of setting
fn index_like(k: &str) -> bool { !k.is_empty() && k.len() <= 10 && k.bytes().all(|b| b.is_ascii_digit()) && (k == "0" || !k.starts_with('0')) && k.parse::<u64>().map(|n| n < 4294967295).unwrap_or(false) }
fn to_json_shallow(v: &V) -> Result<V, V> {
    let c = as_coll(v).unwrap();
    if c.kind.keyed() { return keyed_obj(&c.es(), |x| Ok(x.clone())); }
    Ok(arr(c.xs()))
}

fn quoted(v: &V) -> Result<String, V> { Ok(match v { V::Str(t) => crate::bridge::json_string(t), _ => to_str(v)? }) }
/// toString(), as immutable-js writes it: List [ 1, "a" ], Map { "a": 1 }
pub fn text(v: &V) -> Option<Result<String, V>> {
    let c = as_coll(v)?;
    let name = match c.kind { Kind::Record => c.name.as_str(), Kind::IndexedSeq | Kind::SetSeq => "Seq", Kind::KeyedSeq => "Seq", k => k.name() };
    let parts: Result<Vec<String>, V> = if c.kind.keyed() { c.es().iter().map(|(k, x)| Ok(if c.kind == Kind::Record { format!("{}: {}", to_str(k)?, quoted(x)?) } else { format!("{}: {}", quoted(k)?, quoted(x)?) })).collect() } else { c.xs().iter().map(quoted).collect() };
    let (open, close) = if c.kind.indexed() { ("[", "]") } else { ("{", "}") };
    Some(parts.map(|p| if p.is_empty() { format!("{} {}{}", name, open, close) } else { format!("{} {} {} {}", name, open, p.join(", "), close) }))
}

/// the METHODS names each kind's prototype doesn't have (Immutable 5.1), so `"splice" in map` is false as in JS
fn lacks(kind: Kind) -> &'static [&'static str] {
    match kind {
        Kind::List => &["deleteAll", "removeAll", "mergeDeep", "union", "intersect", "subtract", "add"],
        Kind::Map | Kind::OrderedMap => &["indexOf", "push", "pop", "shift", "unshift", "insert", "splice", "findIndex", "union", "intersect", "subtract", "add"],
        Kind::Set | Kind::OrderedSet => &["indexOf", "set", "setIn", "deleteIn", "removeIn", "deleteAll", "removeAll", "updateIn", "mergeDeep", "mergeIn", "push", "pop", "shift", "unshift", "insert", "splice", "findIndex"],
        Kind::IndexedSeq => &["set", "setIn", "delete", "remove", "deleteIn", "removeIn", "deleteAll", "removeAll", "updateIn", "merge", "mergeDeep", "mergeIn", "push", "pop", "shift", "unshift", "insert", "withMutations", "asMutable", "asImmutable", "wasAltered", "clear", "union", "intersect", "subtract", "add"],
        Kind::KeyedSeq | Kind::SetSeq => &["indexOf", "set", "setIn", "delete", "remove", "deleteIn", "removeIn", "deleteAll", "removeAll", "updateIn", "merge", "mergeDeep", "mergeIn", "push", "pop", "shift", "unshift", "insert", "splice", "findIndex", "withMutations", "asMutable", "asImmutable", "wasAltered", "clear", "union", "intersect", "subtract", "add"],
        Kind::Record => &["includes", "contains", "join", "toArray", "first", "last", "indexOf", "count", "isEmpty", "deleteAll", "removeAll", "push", "pop", "shift", "unshift", "insert", "splice", "map", "filter", "filterNot", "slice", "concat", "keySeq", "valueSeq", "entrySeq", "toList", "toMap", "toOrderedMap", "toSet", "toOrderedSet", "toIndexedSeq", "toKeyedSeq", "sort", "sortBy", "reverse", "forEach", "some", "every", "find", "findIndex", "reduce", "keys", "values", "flatten", "flatMap", "groupBy", "union", "intersect", "subtract", "add", "isSubset", "isSuperset", "max", "min", "skip", "take", "rest", "butLast"],
    }
}
/// `key in v` for an Immutable collection: its prototype's methods, size, and a record's own fields; None when v isn't one
pub fn has_member(v: &V, key: &str) -> Option<bool> {
    let c = coll_raw(v)?;
    if key == "size" && c.kind != Kind::Record { return Some(true); }
    if c.kind == Kind::Record && c.es().iter().any(|(k, _)| matches!(k, V::Str(t) if &**t == key)) { return Some(true); }
    if lacks(c.kind).contains(&key) { return Some(false); }
    if METHODS.contains(&key) { return Some(true); }
    None
}
pub(crate) const METHODS: &[&str] = &["get", "getIn", "has", "hasIn", "equals", "includes", "contains", "join", "toJS", "toJSON", "toArray", "toObject", "first", "last", "indexOf", "count", "isEmpty", "set", "setIn", "delete", "remove", "deleteIn", "removeIn", "deleteAll", "removeAll", "update", "updateIn", "merge", "mergeDeep", "mergeIn", "push", "pop", "shift", "unshift", "insert", "splice", "map", "filter", "filterNot", "slice", "concat", "keySeq", "valueSeq", "entrySeq", "toList", "toMap", "toOrderedMap", "toSet", "toOrderedSet", "toSeq", "toIndexedSeq", "toKeyedSeq", "sort", "sortBy", "reverse", "forEach", "some", "every", "find", "findIndex", "reduce", "keys", "values", "entries", "hashCode", "withMutations", "asMutable", "asImmutable", "wasAltered", "flatten", "flatMap", "groupBy", "clear", "union", "intersect", "subtract", "add", "isSubset", "isSuperset", "toString", "max", "min", "skip", "take", "rest", "butLast"];
/// value.<name>: size, a record's field, a method read as a value (bound to the value, as JavaScript reads it)
pub fn member(v: &V, name: &str) -> Option<R> {
    let c = coll_raw(v)?;
    if name == "size" { return Some(Ok(if c.sized.get() { n(size_of(v) as f64) } else { V::Undef })); }
    if c.kind == Kind::Record { if let Some((_, x)) = c.es().iter().find(|(k, _)| matches!(k, V::Str(t) if &**t == name)) { return Some(Ok(x.clone())); } }
    if !METHODS.contains(&name) { return Some(Ok(V::Undef)); }
    let recv = v.clone(); let nm = name.to_string();
    Some(Ok(native(move |args| method(&recv, &nm, args, &nm))))
}

fn path_of(v: &V) -> Result<Vec<V>, V> { values_of_input(v) }
fn get_in(v: &V, path: &[V], not_set: &V) -> R {
    let mut cur = v.clone();
    for k in path {
        cur = if is_imm(&cur) { get(&cur, k, &s("\u{0}ao-not-set")).unwrap() } else if let V::Obj(_) | V::Arr(_) = cur { let key = key_of(k)?; if crate::rt::own_key(&cur, &key) { crate::rt::member(&cur, &s(&key))? } else { s("\u{0}ao-not-set") } } else { s("\u{0}ao-not-set") };
        if matches!(&cur, V::Str(t) if &**t == "\u{0}ao-not-set") { return Ok(not_set.clone()); }
    }
    Ok(cur)
}
fn empty_like(v: &V) -> V { let k = as_coll(v).map(|c| c.kind).unwrap_or(Kind::Map); if k == Kind::List { list(vec![]) } else { map(false, vec![]) } }
fn update_in(v: &V, path: &[V], not_set: &V, f: &V) -> R {
    if path.is_empty() { return call(f, &[v.clone()]); }
    let has_it = is_imm(v) && has(v, &path[0]);
    let child = if has_it { get(v, &path[0], &V::Undef).unwrap() } else if path.len() > 1 { s("\u{0}ao-not-set") } else { not_set.clone() };
    let next = if matches!(&child, V::Str(t) if &**t == "\u{0}ao-not-set") { update_in(&map(false, vec![]), &path[1..], not_set, f)? } else if path.len() == 1 { call(f, &[child])? } else {
        if !is_imm(&child) && !matches!(child, V::Undef | V::Null) { return Err(type_error(&format!("Cannot update within non-data-structure value in path [{}]: {}", path.iter().map(|k| to_str(k).unwrap_or_default()).collect::<Vec<_>>().join(","), to_str(&child)?))); }
        update_in(&if is_imm(&child) { child } else { map(false, vec![]) }, &path[1..], not_set, f)?
    };
    let base = if is_imm(v) { v.clone() } else { empty_like(v) };
    set_key(&base, &path[0], next)
}
/// a change that changed nothing hands back the receiver itself, as Immutable 5.1.3 does (Map.delete of a missing key,
/// List.delete past its end, withMutations whose function altered nothing): same kind, same entries in the same order,
/// each the same value (===)
fn unchanged_is_same(v: &V, out: V) -> R {
    if let (Some(a), Some(b)) = (as_coll(v), as_coll(&out)) {
        if a.kind == b.kind && a.len() == b.len() {
            let (x, y) = (a.es(), b.es());
            if x.iter().zip(y.iter()).all(|((k1, v1), (k2, v2))| crate::rt::strict_eq(k1, k2) && crate::rt::strict_eq(v1, v2)) { return Ok(v.clone()); }
        }
    }
    Ok(out)
}
/// which value a join (concat, merge, union) hands back, as Immutable 5.1.3 does (List.concat, mergeIntoKeyedWith,
/// Set.union): when no argument adds anything, the receiver itself; an empty receiver joined with one collection the
/// receiver's own constructor keeps as it is (Set(aSet) is aSet), that collection; a join that changed nothing (withMutations
/// with nothing altered), the receiver. So `xs.concat() === xs` holds in Rust as it does in JavaScript.
fn joined(v: &V, kind: Kind, args: &[V], out: V) -> R {
    if kind == Kind::Record || kind.seq() { return Ok(out); }
    // the arguments that count: List skips empty sequences, a keyed join skips empty keyed inputs, Set.union skips only
    // collections whose size is 0 (an empty array still counts there: its size is undefined)
    let counts = |o: &V| -> Result<bool, V> {
        if let Some(c) = as_coll(o) { return Ok(c.len() != 0); }
        Ok(match kind {
            _ if kind.set_like() => true,
            _ if kind.indexed() => match o { V::Arr(_) => !values_of_input(o)?.is_empty(), _ => true },
            _ => !entries_of_input(o)?.is_empty(),
        })
    };
    let mut kept = vec![];
    for o in args { if counts(o)? { kept.push(o); } }
    if kept.is_empty() { return Ok(v.clone()); }
    let len = as_coll(v).map_or(0, |c| c.len());
    if len == 0 && kept.len() == 1 && kind_of(kept[0]) == Some(kind) { return Ok(kept[0].clone()); }
    // nothing altered: a set gained no member, a map no key and no value that differs (===)
    let (a, b) = (as_coll(v).unwrap(), as_coll(&out).unwrap());
    if !kind.indexed() && a.len() == b.len() {
        if kind.set_like() { return Ok(v.clone()); }
        // a merge into existing keys keeps their order, so the entries line up one to one
        let before = a.es();
        if b.es().iter().zip(before.iter()).all(|((k1, x1), (k2, x2))| crate::rt::strict_eq(k1, k2) && crate::rt::strict_eq(x1, x2)) { return Ok(v.clone()); }
    }
    Ok(out)
}
fn merge_into(v: &V, others: &[V], deep: bool) -> R {
    let c = as_coll(v).unwrap();
    if c.kind.indexed() {
        if deep { let mut xs = c.xs(); for o in others { for (i, x) in values_of_input(o)?.into_iter().enumerate() { if i < xs.len() && is_imm(&xs[i]) && (is_imm(&x) || matches!(x, V::Obj(_) | V::Arr(_))) { xs[i] = merge_into(&xs[i], &[x], true)?; } else if i < xs.len() { xs[i] = x; } else { xs.push(x); } } } return Ok(with_items(v, xs)); }
        let mut xs = c.xs(); for o in others { xs.extend(items_of_input(c.kind, o)?); } return Ok(with_items(v, xs));
    }
    if c.kind.set_like() { let mut xs = c.xs(); for o in others { xs.extend(items_of_input(c.kind, o)?); } return Ok(with_items(v, xs)); }
    let mut st = c.store.borrow().clone();
    for o in others {
        for (k, x) in entries_of_input(o)? {
            let next = match st.get(&k, false) {
                Some(cur) => if deep && is_imm(&cur) && (is_imm(&x) || matches!(x, V::Obj(_) | V::Arr(_))) { merge_into(&cur, &[x], true)? } else if deep && !is_imm(&cur) { from_js(&x) } else { x },
                None => if deep { from_js(&x) } else { x },
            };
            st = st.put(k, next, false);
        }
    }
    Ok(with_store(v, st))
}
fn default_compare(a: &V, b: &V) -> Result<std::cmp::Ordering, V> {
    use std::cmp::Ordering::*;
    if matches!(a, V::Undef) && matches!(b, V::Undef) { return Ok(Equal); }
    if matches!(a, V::Undef) { return Ok(Greater); } if matches!(b, V::Undef) { return Ok(Less); }
    Ok(if truthy(&compare("gt", a, b)?) { Greater } else if truthy(&compare("lt", a, b)?) { Less } else { Equal })
}
fn sorted<T: Clone>(xs: Vec<T>, key: impl Fn(&T) -> V, cmp: &V) -> Result<Vec<T>, V> {
    // a stable merge sort that can fail (the comparator is the library user's function)
    let mut v: Vec<T> = xs; let mut err: Option<V> = None;
    let mut idx: Vec<usize> = (0..v.len()).collect();
    stable_sort_by(&mut idx, |&i, &j| {
        if err.is_some() { return std::cmp::Ordering::Equal; }
        let (a, b) = (key(&v[i]), key(&v[j]));
        let r = if matches!(cmp, V::Undef) { default_compare(&a, &b) } else { call(cmp, &[a, b]).and_then(|x| to_num(&x)).map(|x| if x > 0.0 { std::cmp::Ordering::Greater } else if x < 0.0 { std::cmp::Ordering::Less } else { std::cmp::Ordering::Equal }) };
        match r { Ok(o) => o, Err(e) => { err = Some(e); std::cmp::Ordering::Equal } }
    });
    if let Some(e) = err { return Err(e); }
    let out = idx.into_iter().map(|i| v[i].clone()).collect(); v.clear(); Ok(out)
}

/// filter, filterNot, flatMap and flatten of a Seq answer a Seq of unknown size (Immutable's lazy filterFactory and
/// flatMapFactory leave size undefined), so its `size` reads undefined as in JavaScript
fn unsized_if_lazy(v: &V, name: &str, r: R) -> R {
    // and a Seq made lazily from a Seq of unknown size has no size either (mapFactory and the rest copy size)
    if matches!(name, "filter" | "filterNot" | "flatMap" | "flatten") || coll_raw(v).map_or(false, |c| c.kind.seq() && !c.sized.get()) {
        if let (Ok(out), Some(c)) = (&r, coll_raw(v)) { if c.kind.seq() { if let Some(o) = coll_raw(out) { if o.kind.seq() && !o.mutable.get() && !std::ptr::eq(c, o) { o.sized.set(false); } } } }
    }
    r
}
/// a method of an immutable value (the receiver comes first in the port's arguments)
pub fn method(v: &V, name: &str, args: &[V], text: &str) -> R {
    if let Some(c) = coll_raw(v) { if is_lazy(c) { let r = lazy_method(v, c, name, args, text); if crate::adapters::reads::active() { crate::adapters::reads::on_whole(v); } return r; } }
    if !crate::adapters::reads::active() { return unsized_if_lazy(v, name, method_inner(v, name, args, text)); }
    let r = unsized_if_lazy(v, name, method_inner(v, name, args, text))?;
    match name {
        "get" => crate::adapters::reads::on_read(v, &args[..1.min(args.len())], &r),
        "getIn" => { let path = values_of_input(&arg(args, 0)).unwrap_or_default(); crate::adapters::reads::on_read(v, &path, &r) }
        "has" | "hasIn" => {
            let path = if name == "has" { vec![arg(args, 0)] } else { values_of_input(&arg(args, 0)).unwrap_or_default() };
            let got = get_in(v, &path, &V::Undef).unwrap_or(V::Undef);
            crate::adapters::reads::on_read(v, &path, &got)
        }
        _ if is_record(v) && as_coll(v).map_or(false, |c| c.es().iter().any(|(k, x)| matches!(k, V::Str(t) if &**t == name) && matches!(x, V::Func(_)))) => {}
        _ => crate::adapters::reads::on_whole(v),
    }
    // a tracked value handed to the method (`kept.equals(list)`, `a.concat(b)`, `m.merge(x)`): the answer can depend
    // on all of it, so it counts as read whole (a value with no tracked origin records nothing)
    for a in args { crate::adapters::reads::on_whole(a); }
    Ok(r)
}
fn method_inner(v: &V, name: &str, args: &[V], text: &str) -> R {
    let c = as_coll(v).unwrap();
    let a = |i| arg(args, i);
    let kind = c.kind;
    let call3 = |f: &V, x: &V, k: &V| call(f, &[x.clone(), k.clone(), v.clone()]);
    if kind == Kind::Record {
        // a field holding a function (UIStore's getValues: function () { return this.values }): called with this = the record
        let field = c.es().iter().find(|(k, _)| matches!(k, V::Str(t) if &**t == name)).map(|(_, x)| x.clone());
        if let Some(f @ V::Func(_)) = field { return crate::rt::call_this(&f, v, args); }
        if let Some(rt) = c.rtype.clone() {
            match name {
                "delete" | "remove" => { let k = a(0); let es: Vec<(V, V)> = c.es().iter().map(|(k2, x)| if is(k2, &k) { (k2.clone(), rt.defaults.iter().find(|(d, _)| is(d, &k)).map(|(_, x)| x.clone()).unwrap_or(V::Undef)) } else { (k2.clone(), x.clone()) }).collect(); return Ok(rebuild(v, kind, vec![], es)); }
                "clear" => return Ok(rebuild(v, kind, vec![], rt.defaults.clone())),
                // set(k, undefined) reads as the default afterwards
                "set" if matches!(a(1), V::Undef) && rt.defaults.iter().any(|(d, _)| is(d, &a(0))) => { let k = a(0); let d = rt.defaults.iter().find(|(d, _)| is(d, &k)).map(|(_, x)| x.clone()).unwrap(); let es: Vec<(V, V)> = c.es().iter().map(|(k2, x)| if is(k2, &k) { (k2.clone(), d.clone()) } else { (k2.clone(), x.clone()) }).collect(); return Ok(rebuild(v, kind, vec![], es)); }
                _ => {}
            }
        }
    }
    match name {
        "size" => Ok(if c.sized.get() { n(size(v).unwrap() as f64) } else { V::Undef }),
        "get" => Ok(get(v, &a(0), &a(1)).unwrap()),
        "has" => Ok(V::Bool(has(v, &a(0)))),
        "includes" | "contains" => Ok(V::Bool(values(v).unwrap().iter().any(|x| is(x, &a(0))))),
        "getIn" => get_in(v, &path_of(&a(0))?, &a(1)),
        "hasIn" => Ok(V::Bool(!matches!(get_in(v, &path_of(&a(0))?, &s("\u{0}ao-not-set"))?, V::Str(ref t) if &**t == "\u{0}ao-not-set"))),
        "equals" => Ok(V::Bool(is(v, &a(0)))),
        "join" => string_join(&arr(values(v).unwrap()), &match a(0) { V::Undef => s(","), x => x }),
        "toJS" => to_js(v), "toJSON" => to_json_shallow(v),
        "toArray" => Ok(arr(if kind.keyed() && kind != Kind::Record { pairs(c).into_iter().map(|(k, x)| arr(vec![k, x])).collect() } else { values(v).unwrap() })),
        "toObject" => { let mut o = Obj::default(); for (k, x) in pairs(c) { o.set(&to_str(&k)?, x); } Ok(V::Obj(Rc::new(crate::rt::Marked::new(o)))) }
        "first" => Ok(values(v).unwrap().first().cloned().unwrap_or(a(0))),
        "last" => Ok(values(v).unwrap().last().cloned().unwrap_or(a(0))),
        "indexOf" => Ok(n(values(v).unwrap().iter().position(|x| is(x, &a(0))).map(|i| i as f64).unwrap_or(-1.0))),
        "isEmpty" => Ok(V::Bool(size(v) == Some(0))),
        "count" => if args.is_empty() { Ok(n(size(v).unwrap() as f64)) } else { let mut k = 0; for (key, x) in pairs(c) { if truthy(&call3(&a(0), &x, &key)?) { k += 1; } } Ok(n(k as f64)) },
        "set" => set_key(v, &a(0), a(1)),
        "add" => { let mut xs = c.xs(); xs.push(a(0)); Ok(with_items(v, xs)) }
        "delete" | "remove" => unchanged_is_same(v, remove_key(v, &a(0))?),
        "deleteAll" | "removeAll" => { let mut cur = v.clone(); for k in values_of_input(&a(0))? { cur = remove_key(&cur, &k)?; } unchanged_is_same(v, cur) }
        "clear" => Ok(rebuild(v, kind, vec![], vec![])),
        "setIn" => { let p = path_of(&a(0))?; let x = a(1); update_in(v, &p, &V::Undef, &native(move |_| Ok(x.clone()))) }
        "deleteIn" | "removeIn" => { let p = path_of(&a(0))?; if p.is_empty() { return Ok(v.clone()); } let last = p.last().unwrap().clone(); update_in(v, &p[..p.len() - 1], &V::Undef, &native(move |xs| { let t = arg(xs, 0); if is_imm(&t) { remove_key(&t, &last) } else { Ok(t) } })) }
        "update" => if args.len() == 1 { call(&a(0), &[v.clone()]) } else if args.len() == 2 { update_in(v, &[a(0)], &V::Undef, &a(1)) } else { update_in(v, &[a(0)], &a(1), &a(2)) },
        "updateIn" => if args.len() == 2 { update_in(v, &path_of(&a(0))?, &V::Undef, &a(1)) } else { update_in(v, &path_of(&a(0))?, &a(1), &a(2)) },
        "merge" | "concat" | "union" => {
            let out = if kind.indexed() && name != "merge" { let mut xs = c.xs(); for o in args { if is_imm(o) || matches!(o, V::Arr(_)) { xs.extend(items_of_input(kind, o)?); } else { xs.push(o.clone()); } } with_items(v, xs) } else { merge_into(v, args, false)? };
            joined(v, kind, args, out)
        }
        "mergeDeep" => merge_into(v, args, true),
        "mergeIn" => { let p = path_of(&a(0))?; let rest: Vec<V> = args[1..].to_vec(); update_in(v, &p, &map(false, vec![]), &native(move |xs| { let t = arg(xs, 0); if is_imm(&t) { merge_into(&t, &rest, false) } else { Ok(t) } })) }
        "push" => { let mut xs = c.xs(); xs.extend(args.iter().cloned()); Ok(with_items(v, xs)) }
        "unshift" => { let mut xs: Vec<V> = args.to_vec(); xs.extend(c.xs().iter().cloned()); Ok(with_items(v, xs)) }
        "pop" => { let mut xs = c.xs(); xs.pop(); Ok(with_items(v, xs)) }
        "shift" => { let mut xs = c.xs(); if !xs.is_empty() { xs.remove(0); } Ok(with_items(v, xs)) }
        "insert" => { let mut xs = c.xs(); let i = (to_num(&a(0))?.max(0.0) as usize).min(xs.len()); xs.insert(i, a(1)); Ok(with_items(v, xs)) }
        "splice" => {
            let mut xs = c.xs(); let len = xs.len() as f64;
            let st = to_num(&a(0))?; let st = if st < 0.0 { (len + st).max(0.0) } else { st.min(len) } as usize;
            let del = if args.len() < 2 { xs.len() - st } else { (to_num(&a(1))?.max(0.0) as usize).min(xs.len() - st) };
            { let end = (st + del).min(xs.len()); xs.splice(st..end, args.iter().skip(2).cloned()); } Ok(with_items(v, xs))
        }
        "map" if kind.seq() && !c.mutable.get() => Ok(lazy_of(v, kind, LazyOp::Map, a(0), c.sized.get())),
        "filter" | "filterNot" if kind.seq() && !c.mutable.get() => Ok(lazy_of(v, kind, LazyOp::Keep(name == "filter"), a(0), false)),
        "map" => if kind.keyed() { let mut out = vec![]; for (k, x) in pairs(c) { out.push((k.clone(), call3(&a(0), &x, &k)?)); } Ok(rebuild(v, if kind == Kind::Record { Kind::Map } else { kind }, vec![], out)) } else { let mut out = vec![]; for (k, x) in pairs(c) { out.push(call3(&a(0), &x, &k)?); } Ok(rebuild(v, kind, out, vec![])) },
        "filter" | "filterNot" => { let keep = name == "filter"; if kind.keyed() { let mut out = vec![]; for (k, x) in pairs(c) { if truthy(&call3(&a(0), &x, &k)?) == keep { out.push((k, x)); } } Ok(with_entries(v, out)) } else { let mut out = vec![]; for (k, x) in pairs(c) { if truthy(&call3(&a(0), &x, &k)?) == keep { out.push(x); } } Ok(with_items(v, out)) } }
        "forEach" => { let mut k = 0; for (key, x) in pairs(c) { k += 1; if matches!(call3(&a(0), &x, &key)?, V::Bool(false)) { break; } } Ok(n(k as f64)) }
        "some" => { for (k, x) in pairs(c) { if truthy(&call3(&a(0), &x, &k)?) { return Ok(V::Bool(true)); } } Ok(V::Bool(false)) }
        "every" => { for (k, x) in pairs(c) { if !truthy(&call3(&a(0), &x, &k)?) { return Ok(V::Bool(false)); } } Ok(V::Bool(true)) }
        "find" => { for (k, x) in pairs(c) { if truthy(&call3(&a(0), &x, &k)?) { return Ok(x); } } Ok(a(1)) }
        "findIndex" => { for (k, x) in pairs(c) { if truthy(&call3(&a(0), &x, &k)?) { return Ok(k); } } Ok(n(-1.0)) }
        "reduce" => {
            let ps = pairs(c); let mut it = ps.into_iter(); let mut acc = if args.len() >= 2 { a(1) } else { match it.next() { Some((_, x)) => x, None => return Err(type_error("Reduce of empty structure with no initial value")) } };
            for (k, x) in it { acc = call(&a(0), &[acc, x, k, v.clone()])?; } Ok(acc)
        }
        "slice" => { let xs = values(v).unwrap(); let len = xs.len() as f64; let rel = |x: f64| -> usize { (if x < 0.0 { (len + x).max(0.0) } else { x.min(len) }) as usize }; let st = rel(match a(0) { V::Undef => 0.0, x => to_num(&x)? }); let en = rel(match a(1) { V::Undef => len, x => to_num(&x)? }); if kind.keyed() { let es: Vec<(V, V)> = c.es().iter().skip(st).take(en.saturating_sub(st)).cloned().collect(); Ok(with_entries(v, es)) } else { Ok(with_items(v, if st < en { xs[st..en].to_vec() } else { vec![] })) } }
        "reverse" => if kind.keyed() { let mut es = c.es(); es.reverse(); Ok(with_entries(v, es)) } else { let mut xs = c.xs(); xs.reverse(); Ok(with_items(v, xs)) },
        "sort" | "sortBy" => {
            let (by, cmp) = if name == "sortBy" { (a(0), a(1)) } else { (V::Undef, a(0)) };
            let keyf = |x: &V, k: &V| -> V { if matches!(by, V::Undef) { x.clone() } else { call(&by, &[x.clone(), k.clone(), v.clone()]).unwrap_or(V::Undef) } };
            let ps = pairs(c);
            let s2 = sorted(ps, |(k, x)| keyf(x, k), &cmp)?;
            if kind.keyed() { Ok(rebuild(v, if kind == Kind::Map { Kind::OrderedMap } else { kind }, vec![], s2)) } else { Ok(rebuild(v, if kind == Kind::Set { Kind::OrderedSet } else { kind }, s2.into_iter().map(|(_, x)| x).collect::<Vec<_>>(), vec![])) }
        }
        "keySeq" => Ok(coll(Kind::IndexedSeq, pairs(c).into_iter().map(|(k, _)| k).collect::<Vec<_>>(), vec![])),
        "valueSeq" => Ok(coll(Kind::IndexedSeq, values(v).unwrap(), vec![])),
        "entrySeq" => Ok(coll(Kind::IndexedSeq, pairs(c).into_iter().map(|(k, x)| arr(vec![k, x])).collect::<Vec<_>>(), vec![])),
        "toList" => Ok(list(values(v).unwrap())),
        "toMap" | "toOrderedMap" => Ok(map(name == "toOrderedMap", pairs(c))),
        "toSet" | "toOrderedSet" => Ok(set(name == "toOrderedSet", values(v).unwrap())),
        "toSeq" => make_seq(&[v.clone()]),
        "toIndexedSeq" => Ok(coll(Kind::IndexedSeq, values(v).unwrap(), vec![])),
        "toKeyedSeq" => Ok(coll(Kind::KeyedSeq, vec![], pairs(c))),
        "keys" | "values" | "entries" => Ok(crate::adapters::js::iterator_over(match name { "keys" => pairs(c).into_iter().map(|(k, _)| k).collect(), "values" => values(v).unwrap(), _ => pairs(c).into_iter().map(|(k, x)| arr(vec![k, x])).collect() })),
        "withMutations" => { let m = method(v, "asMutable", &[], text)?; call(&a(0), &[m.clone()])?; as_coll(&m).unwrap().mutable.set(false); unchanged_is_same(v, m) }
        "asMutable" => { if c.mutable.get() { return Ok(v.clone()); } let m = V::Host(Rc::new(Coll { kind, store: RefCell::new(c.store.borrow().clone()), mutable: Cell::new(true), name: c.name.clone(), rtype: c.rtype.clone(), sized: Cell::new(true), lazy: RefCell::new(None), prep: Default::default() })); Ok(m) }
        "asImmutable" => { c.mutable.set(false); Ok(v.clone()) }
        // as immutable-js does it: each value of this set the others lack removed in turn (so removals reorder alike)
        "intersect" | "subtract" => { let others: Vec<Vec<V>> = args.iter().map(values_of_input).collect::<Result<_, _>>()?; let mut cur = v.clone(); for x in c.xs() { let inall = others.iter().all(|o| o.iter().any(|y| is(&x, y))); let inany = others.iter().any(|o| o.iter().any(|y| is(&x, y))); if (name == "intersect" && !inall) || (name == "subtract" && inany) { cur = remove_key(&cur, &x)?; } } Ok(cur) }
        "isSubset" => { let o = values_of_input(&a(0))?; Ok(V::Bool(values(v).unwrap().iter().all(|x| o.iter().any(|y| is(x, y))))) }
        "isSuperset" => { let o = values_of_input(&a(0))?; let mine = values(v).unwrap(); Ok(V::Bool(o.iter().all(|x| mine.iter().any(|y| is(x, y))))) }
        "flatten" => { let mut xs = vec![]; for x in values(v).unwrap() { if is_imm(&x) { xs.extend(values(&x).unwrap()); } else { xs.push(x); } } Ok(rebuild(v, if kind.keyed() { Kind::List } else { kind }, xs, vec![])) }
        // map, each result read as a collection of this side (indexed: its values, an array's too; keyed: its entries),
        // then flattened one level, as immutable-js's flatMapFactory does
        "flatMap" => if kind.keyed() { let mut out = vec![]; for (k, x) in pairs(c) { out.extend(entries_of_input(&call3(&a(0), &x, &k)?)?); } Ok(rebuild(v, if kind == Kind::Record { Kind::Map } else { kind }, vec![], out)) }
            else { let mut out = vec![]; for (k, x) in pairs(c) { out.extend(values_of_input(&call3(&a(0), &x, &k)?)?); } Ok(rebuild(v, kind, out, vec![])) },
        // groups by what the grouper answers (keys compared as Immutable.is does), each group a collection of this kind
        // (a Seq stays a Seq; a Record's groups are Maps), in an OrderedMap when this collection is ordered, as
        // immutable-js's groupByFactory does
        "groupBy" => {
            let mut groups: Vec<(V, Vec<V>, Vec<(V, V)>)> = vec![];
            for (k, x) in pairs(c) {
                let g = call3(&a(0), &x, &k)?;
                let at = match groups.iter().position(|(gk, ..)| is(gk, &g)) { Some(i) => i, None => { groups.push((g, vec![], vec![])); groups.len() - 1 } };
                if kind.keyed() { groups[at].2.push((k, x)); } else { groups[at].1.push(x); }
            }
            let each = if kind == Kind::Record { Kind::Map } else { kind };
            Ok(coll(if kind.ordered() { Kind::OrderedMap } else { Kind::Map }, vec![], groups.into_iter().map(|(g, xs, es)| (g, coll(each, xs, es))).collect::<Vec<_>>()))
        }
        "toString" => Ok(s(&self::text(v).unwrap()?)),
        "hashCode" => Ok(n(0.0)),
        "skip" | "rest" => method(v, "slice", &[if name == "rest" { n(1.0) } else { a(0) }], text),
        "take" => method(v, "slice", &[n(0.0), a(0)], text),
        "butLast" => method(v, "slice", &[n(0.0), n(-1.0)], text),
        _ => Err(type_error(&format!("{} is not a function (the immutable adapter has no {} yet)", if text.is_empty() { name } else { text }, name))),
    }
}

