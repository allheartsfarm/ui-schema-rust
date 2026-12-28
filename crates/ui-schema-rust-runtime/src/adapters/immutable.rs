// immutable-js's collections (https://github.com/immutable-js/immutable-js, MIT) as Rust values, behind the same ports
// the JavaScript adapter fills (convert/src/adapters/js-immutable.mjs): List, Map, OrderedMap, Set, OrderedSet, Seq,
// Record. Written from immutable-js's documented behaviour, not translated from its source.
// Every kind keeps its items in one sequence (maps: entries in the order immutable-js visits them); a change makes a new
// value, except on a value made mutable (asMutable / inside withMutations), which changes in place and returns itself.
// The sequence is the store: with the crate feature "imbl" it is imbl's persistent Vector (structural sharing; MPL-2.0,
// chosen Dec 24 2026), without it a plain Vec, the reference the imbl build is held to. Everything immutable-js
// does that imbl doesn't (insertion and swap-removal order, Records, Seqs, value equality, notSetValue, negative
// indexes, lists growing past their end) is this file's shim over either store.
use crate::rt::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

// ---- the store: imbl::Vector or Vec, one set of operations over both ------------------------------------------------
#[cfg(feature = "imbl")]
pub type Store<T> = imbl::Vector<T>;
#[cfg(not(feature = "imbl"))]
pub type Store<T> = Vec<T>;
/// the Vec operations this file uses, which imbl::Vector spells differently or lacks
pub trait StoreOps<T: Clone> {
    fn push(&mut self, x: T);
    fn pop(&mut self) -> Option<T>;
    fn swap_remove(&mut self, i: usize) -> T;
    fn reverse(&mut self);
    fn splice_at(&mut self, at: usize, del: usize, with: Vec<T>);
}
#[cfg(feature = "imbl")]
impl<T: Clone> StoreOps<T> for imbl::Vector<T> {
    fn push(&mut self, x: T) { self.push_back(x); }
    fn pop(&mut self) -> Option<T> { self.pop_back() }
    fn swap_remove(&mut self, i: usize) -> T { let last = self.len() - 1; if i != last { self.swap(i, last); } self.pop_back().unwrap() }
    fn reverse(&mut self) { *self = self.iter().rev().cloned().collect(); }
    fn splice_at(&mut self, at: usize, del: usize, with: Vec<T>) { let mut tail = self.split_off(at); let rest = tail.split_off(del.min(tail.len())); self.extend(with); self.append(rest); }
}
#[cfg(not(feature = "imbl"))]
impl<T: Clone> StoreOps<T> for Vec<T> {
    fn push(&mut self, x: T) { Vec::push(self, x); }
    fn pop(&mut self) -> Option<T> { Vec::pop(self) }
    fn swap_remove(&mut self, i: usize) -> T { Vec::swap_remove(self, i) }
    fn reverse(&mut self) { <[T]>::reverse(self); }
    fn splice_at(&mut self, at: usize, del: usize, with: Vec<T>) { let end = (at + del).min(self.len()); self.splice(at..end, with); }
}
fn store<T: Clone>(xs: impl IntoIterator<Item = T>) -> Store<T> { xs.into_iter().collect() }
fn to_vec<T: Clone>(xs: &Store<T>) -> Vec<T> { xs.iter().cloned().collect() }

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

/// one collection: indexed and set kinds keep values in `items`; keyed kinds keep [key, value] in `entries`
pub struct Coll { pub kind: Kind, pub items: RefCell<Store<V>>, pub entries: RefCell<Store<(V, V)>>, pub mutable: Cell<bool>, pub name: String, pub rtype: Option<Rc<RecordType>>, pub idx: RefCell<Option<Rc<IdxMap>>> }
impl Host for Coll { fn kind(&self) -> &'static str { self.kind.name() } fn as_any(&self) -> &dyn std::any::Any { self } }

pub fn coll(kind: Kind, items: impl IntoIterator<Item = V>, entries: impl IntoIterator<Item = (V, V)>) -> V {
    let (items, entries, idx) = if kind.set_like() { let (xs, ix) = dedup(items); (xs, Store::new(), ix) } else if kind.keyed() { let (es, ix) = dedup_entries(entries); (Store::new(), es, ix) } else { (store(items), Store::new(), None) };
    V::Host(Rc::new(Coll { kind, items: RefCell::new(items), entries: RefCell::new(entries), mutable: Cell::new(false), name: String::new(), rtype: None, idx: RefCell::new(idx) }))
}
pub fn list(xs: Vec<V>) -> V { coll(Kind::List, xs, vec![]) }
pub fn map(ordered: bool, entries: Vec<(V, V)>) -> V { coll(if ordered { Kind::OrderedMap } else { Kind::Map }, vec![], entries) }
pub fn set(ordered: bool, items: Vec<V>) -> V { coll(if ordered { Kind::OrderedSet } else { Kind::Set }, items, vec![]) }
pub fn record(name: &str, entries: impl IntoIterator<Item = (V, V)>) -> V { record_typed(None, name, entries) }
/// a record of a type made here (Record({...}, name)): it keeps the type, whose defaults delete and clear go back to
pub fn record_typed(rtype: Option<Rc<RecordType>>, name: &str, entries: impl IntoIterator<Item = (V, V)>) -> V { V::Host(Rc::new(Coll { kind: Kind::Record, items: RefCell::new(Store::new()), entries: RefCell::new(store(entries)), mutable: Cell::new(false), name: name.to_string(), rtype, idx: RefCell::new(None) })) }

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
// ---- the key index: a hash that agrees with is(), so a lookup or a set reads one bucket instead of every key ---------
// Numbers hash with -0 as 0 and every NaN alike, text by its content, arrays and objects by identity (what
// SameValueZero compares); collections, functions and other host values share one bucket and are told apart by is().
// The index only finds positions; the entries Store alone keeps the order immutable-js iterates in.
#[cfg(feature = "imbl")]
pub type IdxMap = imbl::HashMap<u64, Vec<usize>>;
#[cfg(not(feature = "imbl"))]
pub type IdxMap = std::collections::HashMap<u64, Vec<usize>>;
/// below this many keys a straight scan is cheaper than hashing
const IDX_MIN: usize = 9;
pub fn key_hash(v: &V) -> u64 {
    // FNV-1a over a tag and the value's bytes
    let mut h: u64 = 0xcbf29ce484222325;
    let mut eat = |bs: &[u8]| for b in bs { h ^= *b as u64; h = h.wrapping_mul(0x100000001b3); };
    match v {
        V::Undef => eat(&[0]), V::Null => eat(&[1]), V::Bool(b) => eat(&[2, *b as u8]),
        V::Num(x) => { let x = if *x == 0.0 { 0.0 } else if x.is_nan() { f64::NAN } else { *x }; eat(&[3]); eat(&x.to_bits().to_le_bytes()); }
        V::Str(t) => { eat(&[4]); eat(t.as_bytes()); }
        V::Arr(a) => { eat(&[5]); eat(&(Rc::as_ptr(a) as *const u8 as usize).to_le_bytes()); }
        V::Obj(o) => { eat(&[6]); eat(&(Rc::as_ptr(o) as *const u8 as usize).to_le_bytes()); }
        _ => eat(&[7]),
    }
    h
}
fn idx_of<'a>(keys: impl Iterator<Item = &'a V>) -> IdxMap { let mut m = IdxMap::new(); for (i, k) in keys.enumerate() { m.entry(key_hash(k)).or_default().push(i); } m }
/// the position of key k among a collection's keys (entries' keys, or a set's items), by its index when it is large
fn pos_of(c: &Coll, k: &V) -> Option<usize> {
    if c.kind.keyed() {
        let es = c.entries.borrow();
        if es.len() < IDX_MIN { return es.iter().position(|(k2, _)| is(k2, k)); }
        let ix = idx_ready(c, || idx_of(es.iter().map(|(k, _)| k)));
        ix.get(&key_hash(k)).and_then(|ps| ps.iter().copied().find(|&i| is(&es[i].0, k)))
    } else {
        let xs = c.items.borrow();
        if xs.len() < IDX_MIN { return xs.iter().position(|x| is(x, k)); }
        let ix = idx_ready(c, || idx_of(xs.iter()));
        ix.get(&key_hash(k)).and_then(|ps| ps.iter().copied().find(|&i| is(&xs[i], k)))
    }
}
fn idx_ready(c: &Coll, make: impl FnOnce() -> IdxMap) -> Rc<IdxMap> {
    if let Some(ix) = c.idx.borrow().as_ref() { return ix.clone(); }
    let ix = Rc::new(make()); *c.idx.borrow_mut() = Some(ix.clone()); ix
}
/// keys made unique by is(), first place kept (a later value for a key replaces the earlier one's value), with the index
fn dedup(xs: impl IntoIterator<Item = V>) -> (Store<V>, Option<Rc<IdxMap>>) {
    let mut out: Vec<V> = Vec::new(); let mut ix = IdxMap::new();
    for x in xs { let h = key_hash(&x); let ps = ix.entry(h).or_default(); if !ps.iter().any(|&i| is(&out[i], &x)) { ps.push(out.len()); out.push(x); } }
    let ix = if out.len() >= IDX_MIN { Some(Rc::new(ix)) } else { None };
    (store(out), ix)
}
fn dedup_entries(es: impl IntoIterator<Item = (V, V)>) -> (Store<(V, V)>, Option<Rc<IdxMap>>) {
    let mut out: Vec<(V, V)> = Vec::new(); let mut ix = IdxMap::new();
    for (k, x) in es { let h = key_hash(&k); let ps = ix.entry(h).or_default(); match ps.iter().copied().find(|&i| is(&out[i].0, &k)) { Some(i) => out[i].1 = x, None => { ps.push(out.len()); out.push((k, x)); } } }
    let ix = if out.len() >= IDX_MIN { Some(Rc::new(ix)) } else { None };
    (store(out), ix)
}
/// a changed copy (or this value changed in place when mutable) whose entries are already unique, keeping index idx
fn with_unique_entries(v: &V, es: Store<(V, V)>, idx: Option<Rc<IdxMap>>) -> V {
    let c = as_coll(v).unwrap();
    if c.mutable.get() { *c.entries.borrow_mut() = es; *c.idx.borrow_mut() = idx; return v.clone(); }
    let (name, rtype) = if c.kind == Kind::Record { (c.name.clone(), c.rtype.clone()) } else { (String::new(), None) };
    V::Host(Rc::new(Coll { kind: c.kind, items: RefCell::new(Store::new()), entries: RefCell::new(es), mutable: Cell::new(false), name, rtype, idx: RefCell::new(idx) }))
}

pub fn as_coll(v: &V) -> Option<&Coll> { if let V::Host(h) = v { h.as_any().downcast_ref::<Coll>() } else { None } }
pub fn is_imm(v: &V) -> bool { as_coll(v).is_some() }
pub fn kind_of(v: &V) -> Option<Kind> { as_coll(v).map(|c| c.kind) }
pub fn is_list(v: &V) -> bool { kind_of(v) == Some(Kind::List) }
pub fn is_map(v: &V) -> bool { matches!(kind_of(v), Some(Kind::Map | Kind::OrderedMap)) }
pub fn is_ordered_map(v: &V) -> bool { kind_of(v) == Some(Kind::OrderedMap) }
pub fn is_set(v: &V) -> bool { matches!(kind_of(v), Some(Kind::Set | Kind::OrderedSet)) }
pub fn is_record(v: &V) -> bool { kind_of(v) == Some(Kind::Record) }
pub fn is_seq(v: &V) -> bool { kind_of(v).map(|k| k.seq()).unwrap_or(false) }

// the collection's [key, value] pairs in order (indexed: index as key; set: value as key)
pub fn pairs(c: &Coll) -> Vec<(V, V)> {
    if c.kind.keyed() { to_vec(&c.entries.borrow()) }
    else if c.kind.set_like() { c.items.borrow().iter().map(|x| (x.clone(), x.clone())).collect() }
    else { c.items.borrow().iter().enumerate().map(|(i, x)| (n(i as f64), x.clone())).collect() }
}
pub fn values(v: &V) -> Option<Vec<V>> { let c = as_coll(v)?; Some(if c.kind.keyed() { c.entries.borrow().iter().map(|(_, x)| x.clone()).collect() } else { to_vec(&c.items.borrow()) }) }
pub fn size(v: &V) -> Option<usize> { let c = as_coll(v)?; Some(if c.kind.keyed() { c.entries.borrow().len() } else { c.items.borrow().len() }) }

/// a new value of the same kind (or `kind`), or this one changed in place when it is mutable
fn rebuild(v: &V, kind: Kind, items: impl IntoIterator<Item = V>, entries: impl IntoIterator<Item = (V, V)>) -> V {
    let c = as_coll(v).unwrap();
    if c.mutable.get() && c.kind == kind {
        if kind.set_like() { let (xs, ix) = dedup(items); *c.items.borrow_mut() = xs; *c.idx.borrow_mut() = ix; } else if kind.keyed() { let (es, ix) = dedup_entries(entries); *c.entries.borrow_mut() = es; *c.idx.borrow_mut() = ix; } else { *c.items.borrow_mut() = store(items); }
        return v.clone();
    }
    if kind == Kind::Record { return record_typed(c.rtype.clone(), &c.name, entries); }
    coll(kind, items, entries)
}
fn with_entries(v: &V, entries: impl IntoIterator<Item = (V, V)>) -> V { let k = as_coll(v).unwrap().kind; rebuild(v, k, None, entries) }
fn with_items(v: &V, items: impl IntoIterator<Item = V>) -> V { let k = as_coll(v).unwrap().kind; rebuild(v, k, items, None) }

/// Immutable.is: SameValueZero for plain values, value equality for collections (and valueOf/equals of others)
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

pub fn get(v: &V, k: &V, not_set: &V) -> Option<V> {
    let c = as_coll(v)?;
    Some(if c.kind.indexed() { let xs = c.items.borrow(); index_of_key(xs.len(), k).map(|i| xs[i].clone()).unwrap_or_else(|| not_set.clone()) }
        else if c.kind.set_like() { pos_of(c, k).map(|i| c.items.borrow()[i].clone()).unwrap_or_else(|| not_set.clone()) }
        else { pos_of(c, k).map(|i| c.entries.borrow()[i].1.clone()).unwrap_or_else(|| not_set.clone()) })
}
pub fn has(v: &V, k: &V) -> bool {
    let c = match as_coll(v) { Some(c) => c, None => return false };
    if c.kind.indexed() { index_of_key(c.items.borrow().len(), k).is_some() } else { pos_of(c, k).is_some() }
}
fn set_key(v: &V, k: &V, x: V) -> R {
    let c = as_coll(v).unwrap();
    if c.kind.indexed() {
        let mut xs = c.items.borrow().clone();
        let i = match wrap_index(xs.len(), k) { Some(i) if i >= 0.0 => i as usize, _ => return Err(error("RangeError", "Index out of bounds")) };
        while xs.len() <= i { xs.push(V::Undef); }
        xs[i] = x; return Ok(with_items(v, xs));
    }
    let at = pos_of(c, k);
    if c.kind == Kind::Record && at.is_none() { return Err(type_error(&format!("Cannot set unknown key \"{}\" on {}", to_str(k)?, c.name))); }
    let mut es = c.entries.borrow().clone();
    let idx = c.idx.borrow().clone();
    // the key's place stays (the index is shared as it is); a new key goes last and joins the index
    let idx = match at {
        Some(i) => { es.get_mut(i).unwrap().1 = x; idx }
        None => { es.push((k.clone(), x)); let len = es.len(); match idx { Some(ix) => { let mut m = (*ix).clone(); m.entry(key_hash(k)).or_default().push(len - 1); Some(Rc::new(m)) } None if len >= IDX_MIN => Some(Rc::new(idx_of(es.iter().map(|(k, _)| k)))), None => None } }
    };
    Ok(with_unique_entries(v, es, idx))
}
fn remove_key(v: &V, k: &V) -> R {
    let c = as_coll(v).unwrap();
    // a record of a known type keeps the key, back at its default (Record#remove; deleteIn/removeIn end here too)
    if c.kind == Kind::Record { if let Some(rt) = c.rtype.clone() {
        let es: Vec<(V, V)> = c.entries.borrow().iter().map(|(k2, x)| if is(k2, k) { (k2.clone(), rt.defaults.iter().find(|(d, _)| is(d, k)).map(|(_, x)| x.clone()).unwrap_or(V::Undef)) } else { (k2.clone(), x.clone()) }).collect();
        return Ok(rebuild(v, c.kind, vec![], es));
    } }
    if c.kind.indexed() { let mut xs = c.items.borrow().clone(); if let Some(i) = index_of_key(xs.len(), k) { xs.remove(i); } return Ok(with_items(v, xs)); }
    // an unordered Map or Set keeps its few entries in one array (immutable-js's ArrayMapNode): a removed entry's slot
    // takes the last entry, so the order after a removal is immutable-js's; ordered kinds keep their order
    let swap = matches!(c.kind, Kind::Map | Kind::Set);
    if c.kind.set_like() {
        let mut xs = c.items.borrow().clone();
        if let Some(i) = pos_of(c, k) { if swap { xs.swap_remove(i); } else { xs.remove(i); } }
        return Ok(with_items(v, xs));
    }
    let mut es = c.entries.borrow().clone();
    if let Some(i) = pos_of(c, k) { if swap { es.swap_remove(i); } else { es.remove(i); } }
    Ok(with_entries(v, es))
}

/// the items for...of visits: a list's values, a map's [key, value] pairs, a set's values
pub fn items(v: &V) -> Option<Vec<V>> { let c = as_coll(v)?; Some(if c.kind.keyed() { c.entries.borrow().iter().map(|(k, x)| arr(vec![k.clone(), x.clone()])).collect() } else { to_vec(&c.items.borrow()) }) }

// ---- making values ------------------------------------------------------------------------------------------------
/// List(value) / Set(value) / Seq(value) ...: from an array, a collection, an iterable text; empty for undefined or null
fn values_of_input(v: &V) -> Result<Vec<V>, V> {
    Ok(match v {
        V::Undef | V::Null => vec![],
        V::Arr(xs) => xs.borrow().clone(),
        V::Str(t) => t.chars().map(|c| s(&c.to_string())).collect(),
        _ => if let Some(c) = as_coll(v) { if c.kind.keyed() && !c.kind.seq() { c.entries.borrow().iter().map(|(_, x)| x.clone()).collect() } else { values(v).unwrap() } }
            else if let Some(xs) = crate::adapters::js::iterate(v)? { xs }
            else { return Err(type_error(&format!("Expected Array or collection object of values: {}", to_str(v).unwrap_or_default()))); },
    })
}
/// a List, Set or OrderedSet made from, concatenated with or merged with a keyed collection (a Map, a Record, a keyed
/// Seq) takes its [key, value] entries, as Immutable 5 does (List([1]).concat(Map({a: 1})) is [1, ["a", 1]],
/// Set(Map({a: 1})) is {["a", 1]}); an indexed Seq takes only the values
fn items_of_input(kind: Kind, o: &V) -> Result<Vec<V>, V> {
    if !kind.seq() { if let Some(c) = as_coll(o) { if c.kind.keyed() { return Ok(c.entries.borrow().iter().map(|(k, x)| arr(vec![k.clone(), x.clone()])).collect()); } } }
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
                if c.kind.keyed() { to_vec(&c.entries.borrow()) } else { let mut out = vec![]; for e in c.items.borrow().iter() { out.push(entry(e)?); } out }
            } else if let Some(xs) = crate::adapters::js::iterate(v)? { let mut out = vec![]; for e in xs { out.push(entry(&e)?); } out }
            else { return Err(type_error(&format!("Expected Array or collection object of [k, v] entries, or keyed object: {}", to_str(v)?))); },
    })
}
pub fn make(kind: Kind, args: &[V]) -> R {
    let v = arg(args, 0);
    if let Some(c) = as_coll(&v) { if c.kind == kind { return Ok(v); } }
    match kind {
        Kind::List | Kind::Set | Kind::OrderedSet => Ok(coll(kind, items_of_input(kind, &v)?, vec![])),
        Kind::Map | Kind::OrderedMap => Ok(coll(kind, vec![], entries_of_input(&v)?)),
        _ => Err(type_error("no such collection")),
    }
}
/// Seq(value): an indexed seq of an array, a keyed seq of an object, the collection's own seq kind of a collection
pub fn make_seq(args: &[V]) -> R {
    let v = arg(args, 0);
    if let Some(c) = as_coll(&v) {
        if c.kind.seq() { return Ok(v); }
        return Ok(if c.kind.keyed() { coll(Kind::KeyedSeq, vec![], c.entries.borrow().clone()) } else if c.kind.set_like() { coll(Kind::SetSeq, c.items.borrow().clone(), vec![]) } else { coll(Kind::IndexedSeq, c.items.borrow().clone(), vec![]) });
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
                let (keys, vals) = { let o = o.borrow(); (o.keys.clone(), o.vals.clone()) };
                let mut out = Obj::default(); for (k, x) in keys.iter().zip(vals.iter()) { out.set(k, to_js(x)?); }
                Ok(V::Obj(Rc::new(RefCell::new(out))))
            }
            _ => Ok(v.clone()),
        },
    };
    if c.kind.keyed() { let mut o = Obj::default(); for (k, x) in c.entries.borrow().iter() { o.set(&to_str(k)?, to_js(x)?); } return Ok(V::Obj(Rc::new(RefCell::new(o)))); }
    let mut out = vec![]; for x in c.items.borrow().iter() { out.push(to_js(x)?); } Ok(arr(out))
}
fn to_json_shallow(v: &V) -> Result<V, V> {
    let c = as_coll(v).unwrap();
    if c.kind.keyed() { let mut o = Obj::default(); for (k, x) in c.entries.borrow().iter() { o.set(&to_str(k)?, x.clone()); } return Ok(V::Obj(Rc::new(RefCell::new(o)))); }
    Ok(arr(to_vec(&c.items.borrow())))
}

fn quoted(v: &V) -> Result<String, V> { Ok(match v { V::Str(t) => crate::bridge::json_string(t), _ => to_str(v)? }) }
/// toString(), as immutable-js writes it: List [ 1, "a" ], Map { "a": 1 }
pub fn text(v: &V) -> Option<Result<String, V>> {
    let c = as_coll(v)?;
    let name = match c.kind { Kind::Record => c.name.as_str(), Kind::IndexedSeq | Kind::SetSeq => "Seq", Kind::KeyedSeq => "Seq", k => k.name() };
    let parts: Result<Vec<String>, V> = if c.kind.keyed() { c.entries.borrow().iter().map(|(k, x)| Ok(if c.kind == Kind::Record { format!("{}: {}", to_str(k)?, quoted(x)?) } else { format!("{}: {}", quoted(k)?, quoted(x)?) })).collect() } else { c.items.borrow().iter().map(quoted).collect() };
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
    let c = as_coll(v)?;
    if key == "size" && c.kind != Kind::Record { return Some(true); }
    if c.kind == Kind::Record && c.entries.borrow().iter().any(|(k, _)| matches!(k, V::Str(t) if &**t == key)) { return Some(true); }
    if lacks(c.kind).contains(&key) { return Some(false); }
    if METHODS.contains(&key) { return Some(true); }
    None
}
const METHODS: &[&str] = &["get", "getIn", "has", "hasIn", "equals", "includes", "contains", "join", "toJS", "toJSON", "toArray", "toObject", "first", "last", "indexOf", "count", "isEmpty", "set", "setIn", "delete", "remove", "deleteIn", "removeIn", "deleteAll", "removeAll", "update", "updateIn", "merge", "mergeDeep", "mergeIn", "push", "pop", "shift", "unshift", "insert", "splice", "map", "filter", "filterNot", "slice", "concat", "keySeq", "valueSeq", "entrySeq", "toList", "toMap", "toOrderedMap", "toSet", "toOrderedSet", "toSeq", "toIndexedSeq", "toKeyedSeq", "sort", "sortBy", "reverse", "forEach", "some", "every", "find", "findIndex", "reduce", "keys", "values", "entries", "hashCode", "withMutations", "asMutable", "asImmutable", "wasAltered", "flatten", "flatMap", "groupBy", "clear", "union", "intersect", "subtract", "add", "isSubset", "isSuperset", "toString", "max", "min", "skip", "take", "rest", "butLast"];
/// value.<name>: size, a record's field, a method read as a value (bound to the value, as JavaScript reads it)
pub fn member(v: &V, name: &str) -> Option<R> {
    let c = as_coll(v)?;
    if name == "size" { return Some(Ok(n(size(v).unwrap() as f64))); }
    if c.kind == Kind::Record { if let Some((_, x)) = c.entries.borrow().iter().find(|(k, _)| matches!(k, V::Str(t) if &**t == name)) { return Some(Ok(x.clone())); } }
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
fn merge_into(v: &V, others: &[V], deep: bool) -> R {
    let c = as_coll(v).unwrap();
    if c.kind.indexed() {
        if deep { let mut xs = c.items.borrow().clone(); for o in others { for (i, x) in values_of_input(o)?.into_iter().enumerate() { if i < xs.len() && is_imm(&xs[i]) && (is_imm(&x) || matches!(x, V::Obj(_) | V::Arr(_))) { xs[i] = merge_into(&xs[i], &[x], true)?; } else if i < xs.len() { xs[i] = x; } else { xs.push(x); } } } return Ok(with_items(v, xs)); }
        let mut xs = c.items.borrow().clone(); for o in others { xs.extend(items_of_input(c.kind, o)?); } return Ok(with_items(v, xs));
    }
    if c.kind.set_like() { let mut xs = c.items.borrow().clone(); for o in others { xs.extend(items_of_input(c.kind, o)?); } return Ok(with_items(v, xs)); }
    let mut es = c.entries.borrow().clone();
    let mut ix = idx_of(es.iter().map(|(k, _)| k));
    for o in others {
        for (k, x) in entries_of_input(o)? {
            let h = key_hash(&k);
            let at = ix.get(&h).and_then(|ps| ps.iter().copied().find(|&i| is(&es[i].0, &k)));
            if at.is_none() { ix.entry(h).or_default().push(es.len()); }
            if let Some(e) = at.and_then(|i| es.get_mut(i)) {
                e.1 = if deep && is_imm(&e.1) && (is_imm(&x) || matches!(x, V::Obj(_) | V::Arr(_))) { merge_into(&e.1, &[x], true)? } else if deep && !is_imm(&e.1) { from_js(&x) } else { x };
            } else { es.push((k, if deep { from_js(&x) } else { x })); }
        }
    }
    Ok(with_entries(v, es))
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

/// a method of an immutable value (the receiver comes first in the port's arguments)
pub fn method(v: &V, name: &str, args: &[V], text: &str) -> R {
    let c = as_coll(v).unwrap();
    let a = |i| arg(args, i);
    let kind = c.kind;
    let call3 = |f: &V, x: &V, k: &V| call(f, &[x.clone(), k.clone(), v.clone()]);
    if kind == Kind::Record {
        // a field holding a function (UIStore's getValues: function () { return this.values }): called with this = the record
        let field = c.entries.borrow().iter().find(|(k, _)| matches!(k, V::Str(t) if &**t == name)).map(|(_, x)| x.clone());
        if let Some(f @ V::Func(_)) = field { return crate::rt::call_this(&f, v, args); }
        if let Some(rt) = c.rtype.clone() {
            match name {
                "delete" | "remove" => { let k = a(0); let es: Vec<(V, V)> = c.entries.borrow().iter().map(|(k2, x)| if is(k2, &k) { (k2.clone(), rt.defaults.iter().find(|(d, _)| is(d, &k)).map(|(_, x)| x.clone()).unwrap_or(V::Undef)) } else { (k2.clone(), x.clone()) }).collect(); return Ok(rebuild(v, kind, vec![], es)); }
                "clear" => return Ok(rebuild(v, kind, vec![], rt.defaults.clone())),
                // set(k, undefined) reads as the default afterwards
                "set" if matches!(a(1), V::Undef) && rt.defaults.iter().any(|(d, _)| is(d, &a(0))) => { let k = a(0); let d = rt.defaults.iter().find(|(d, _)| is(d, &k)).map(|(_, x)| x.clone()).unwrap(); let es: Vec<(V, V)> = c.entries.borrow().iter().map(|(k2, x)| if is(k2, &k) { (k2.clone(), d.clone()) } else { (k2.clone(), x.clone()) }).collect(); return Ok(rebuild(v, kind, vec![], es)); }
                _ => {}
            }
        }
    }
    match name {
        "size" => Ok(n(size(v).unwrap() as f64)),
        "get" => Ok(get(v, &a(0), &a(1)).unwrap()),
        "has" => Ok(V::Bool(has(v, &a(0)))),
        "includes" | "contains" => Ok(V::Bool(values(v).unwrap().iter().any(|x| is(x, &a(0))))),
        "getIn" => get_in(v, &path_of(&a(0))?, &a(1)),
        "hasIn" => Ok(V::Bool(!matches!(get_in(v, &path_of(&a(0))?, &s("\u{0}ao-not-set"))?, V::Str(ref t) if &**t == "\u{0}ao-not-set"))),
        "equals" => Ok(V::Bool(is(v, &a(0)))),
        "join" => string_join(&arr(values(v).unwrap()), &match a(0) { V::Undef => s(","), x => x }),
        "toJS" => to_js(v), "toJSON" => to_json_shallow(v),
        "toArray" => Ok(arr(if kind.keyed() && kind != Kind::Record { pairs(c).into_iter().map(|(k, x)| arr(vec![k, x])).collect() } else { values(v).unwrap() })),
        "toObject" => { let mut o = Obj::default(); for (k, x) in pairs(c) { o.set(&to_str(&k)?, x); } Ok(V::Obj(Rc::new(RefCell::new(o)))) }
        "first" => Ok(values(v).unwrap().first().cloned().unwrap_or(a(0))),
        "last" => Ok(values(v).unwrap().last().cloned().unwrap_or(a(0))),
        "indexOf" => Ok(n(values(v).unwrap().iter().position(|x| is(x, &a(0))).map(|i| i as f64).unwrap_or(-1.0))),
        "isEmpty" => Ok(V::Bool(size(v) == Some(0))),
        "count" => if args.is_empty() { Ok(n(size(v).unwrap() as f64)) } else { let mut k = 0; for (key, x) in pairs(c) { if truthy(&call3(&a(0), &x, &key)?) { k += 1; } } Ok(n(k as f64)) },
        "set" => set_key(v, &a(0), a(1)),
        "add" => { let mut xs = c.items.borrow().clone(); xs.push(a(0)); Ok(with_items(v, xs)) }
        "delete" | "remove" => remove_key(v, &a(0)),
        "deleteAll" | "removeAll" => { let mut cur = v.clone(); for k in values_of_input(&a(0))? { cur = remove_key(&cur, &k)?; } Ok(cur) }
        "clear" => Ok(rebuild(v, kind, vec![], vec![])),
        "setIn" => { let p = path_of(&a(0))?; let x = a(1); update_in(v, &p, &V::Undef, &native(move |_| Ok(x.clone()))) }
        "deleteIn" | "removeIn" => { let p = path_of(&a(0))?; if p.is_empty() { return Ok(v.clone()); } let last = p.last().unwrap().clone(); update_in(v, &p[..p.len() - 1], &V::Undef, &native(move |xs| { let t = arg(xs, 0); if is_imm(&t) { remove_key(&t, &last) } else { Ok(t) } })) }
        "update" => if args.len() == 1 { call(&a(0), &[v.clone()]) } else if args.len() == 2 { update_in(v, &[a(0)], &V::Undef, &a(1)) } else { update_in(v, &[a(0)], &a(1), &a(2)) },
        "updateIn" => if args.len() == 2 { update_in(v, &path_of(&a(0))?, &V::Undef, &a(1)) } else { update_in(v, &path_of(&a(0))?, &a(1), &a(2)) },
        "merge" | "concat" | "union" => if kind.indexed() && name != "merge" { let mut xs = c.items.borrow().clone(); for o in args { if is_imm(o) || matches!(o, V::Arr(_)) { xs.extend(items_of_input(kind, o)?); } else { xs.push(o.clone()); } } Ok(with_items(v, xs)) } else { merge_into(v, args, false) },
        "mergeDeep" => merge_into(v, args, true),
        "mergeIn" => { let p = path_of(&a(0))?; let rest: Vec<V> = args[1..].to_vec(); update_in(v, &p, &map(false, vec![]), &native(move |xs| { let t = arg(xs, 0); if is_imm(&t) { merge_into(&t, &rest, false) } else { Ok(t) } })) }
        "push" => { let mut xs = c.items.borrow().clone(); xs.extend(args.iter().cloned()); Ok(with_items(v, xs)) }
        "unshift" => { let mut xs: Vec<V> = args.to_vec(); xs.extend(c.items.borrow().iter().cloned()); Ok(with_items(v, xs)) }
        "pop" => { let mut xs = c.items.borrow().clone(); xs.pop(); Ok(with_items(v, xs)) }
        "shift" => { let mut xs = c.items.borrow().clone(); if !xs.is_empty() { xs.remove(0); } Ok(with_items(v, xs)) }
        "insert" => { let mut xs = c.items.borrow().clone(); let i = (to_num(&a(0))?.max(0.0) as usize).min(xs.len()); xs.insert(i, a(1)); Ok(with_items(v, xs)) }
        "splice" => {
            let mut xs = c.items.borrow().clone(); let len = xs.len() as f64;
            let st = to_num(&a(0))?; let st = if st < 0.0 { (len + st).max(0.0) } else { st.min(len) } as usize;
            let del = if args.len() < 2 { xs.len() - st } else { (to_num(&a(1))?.max(0.0) as usize).min(xs.len() - st) };
            xs.splice_at(st, del, args.iter().skip(2).cloned().collect()); Ok(with_items(v, xs))
        }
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
        "slice" => { let xs = values(v).unwrap(); let len = xs.len() as f64; let rel = |x: f64| -> usize { (if x < 0.0 { (len + x).max(0.0) } else { x.min(len) }) as usize }; let st = rel(match a(0) { V::Undef => 0.0, x => to_num(&x)? }); let en = rel(match a(1) { V::Undef => len, x => to_num(&x)? }); if kind.keyed() { let es: Vec<(V, V)> = c.entries.borrow().iter().skip(st).take(en.saturating_sub(st)).cloned().collect(); Ok(with_entries(v, es)) } else { Ok(with_items(v, if st < en { xs[st..en].to_vec() } else { vec![] })) } }
        "reverse" => if kind.keyed() { let mut es = c.entries.borrow().clone(); es.reverse(); Ok(with_entries(v, es)) } else { let mut xs = c.items.borrow().clone(); xs.reverse(); Ok(with_items(v, xs)) },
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
        "withMutations" => { let m = method(v, "asMutable", &[], text)?; call(&a(0), &[m.clone()])?; as_coll(&m).unwrap().mutable.set(false); Ok(m) }
        "asMutable" => { if c.mutable.get() { return Ok(v.clone()); } let m = if kind == Kind::Record { record_typed(c.rtype.clone(), &c.name, c.entries.borrow().clone()) } else { coll(kind, c.items.borrow().clone(), c.entries.borrow().clone()) }; as_coll(&m).unwrap().mutable.set(true); Ok(m) }
        "asImmutable" => { c.mutable.set(false); Ok(v.clone()) }
        // as immutable-js does it: each value of this set the others lack removed in turn (so removals reorder alike)
        "intersect" | "subtract" => { let others: Vec<Vec<V>> = args.iter().map(values_of_input).collect::<Result<_, _>>()?; let mut cur = v.clone(); for x in c.items.borrow().clone() { let inall = others.iter().all(|o| o.iter().any(|y| is(&x, y))); let inany = others.iter().any(|o| o.iter().any(|y| is(&x, y))); if (name == "intersect" && !inall) || (name == "subtract" && inany) { cur = remove_key(&cur, &x)?; } } Ok(cur) }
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
