// The façade runtime: runs a source library's calls on a target library through concept actions (project rule, Dec 28 2026:
// "the pipeline should generate façade layers for any dependency"; "translation processes that are abstract across any
// sort of library"). Written once. Two things plug in, neither hand-written per library:
//   - Lang: the source LANGUAGE's values (call a function, plain arrays/objects, its value equality). One per language.
//   - a generated table (facade.mjs facadeTable): source member name -> concept action + difference codes, and each
//     source kind -> its storage (a target kind, or a composed one when the target has no kind with that order).
use super::recipes::*;
use super::value_key::{ValueEq, VKey};

/// what a façade needs from the source language
pub trait Lang: Clone + ValueEq + 'static {
    type Err;
    fn undefined() -> Self;
    fn num(x: f64) -> Self;
    fn boolean(b: bool) -> Self;
    fn as_index(&self) -> Option<i64>;
    fn truthy(&self) -> bool;
    fn call(f: &Self, args: &[Self]) -> Result<Self, Self::Err>;
    fn plain_list(xs: Vec<Self>) -> Self;
    fn plain_object(kv: Vec<(Self, Self)>) -> Self;
    /// a plain value's items (array) or entries (object), when it is one
    fn plain_items(&self) -> Option<Vec<Self>>;
    fn plain_entries(&self) -> Option<Vec<(Self, Self)>>;
    fn error(text: &str) -> Self::Err;
}

/// storage kinds a source kind can map to. Which one each source kind uses comes from the generated table.
/// List: the target's sequence of values; Order + Index: the target's sequence and map composed into an insertion-ordered
/// keyed store (a source kind whose order is its insertion order, or whose order the target cannot promise)
#[derive(Clone, Debug)]
pub enum Store<L: Lang, List, Order, Index> where List: Clone, Order: Clone, Index: Clone {
    /// index-ordered sequence (target sequence)
    Seq(List),
    /// keyed, insertion order (composed: target sequence of entries + target map from key to place)
    Ordered(InsertionOrdered<VKey<L>, L, Order, Index>),
}

/// the concept actions a source member can be (concepts/<kind>/<action>.json), with argument conventions from codes
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action { Get, Has, Put, Remove, Size, Push, Entries, Keys, Values, Map, Filter, Reduce, Some, Every, Find, ForEach, GetIn, SetIn, Update, Merge, First, Last, ToPlain, Equals, IsEmpty,
    /// kind-parameterised (Row.kind): build one, ask what it is, convert to it
    Make, IsKind, ToKind, FromPlain,
    /// a batch of changes on one value (the source's transient/withMutations): run f on it, answer what f left
    Transient,
    MergeDeep, DeleteIn, Splice, Slice, Concat, Join, IndexOf, RemoveAll, FlatMap, GroupBy }

/// one generated row: what a source member does and how its arguments differ from the action's own
#[derive(Clone, Copy, Debug)]
pub struct Row { pub name: &'static str, pub action: Action, pub not_set_arg: bool, pub wrap_index: bool, pub kind: Option<&'static str> }

/// what run() needs from the façade around it: make a value of a source kind, and read a value's source kind/store
pub trait Kinds<L: Lang, List: Clone, Order: Clone, Index: Clone> {
    fn make(&self, kind: &str, entries: Vec<(L, L)>) -> L;
    fn kind_of(&self, v: &L) -> Option<&'static str>;
    fn store_of(&self, v: &L) -> Option<Store<L, List, Order, Index>>;
}

type Entry<L> = Option<(VKey<L>, L)>;
impl<L, List, Order, Index> Store<L, List, Order, Index>
where L: Lang,
      List: Clone + Entries<usize, L> + Visit<usize, L> + FromEntries<usize, L> + Get<usize, L> + Put<usize, L> + Remove<usize> + Push<L> + Size,
      Order: Clone + super::recipes::FromValues<Entry<L>> + Entries<usize, Entry<L>> + Visit<usize, Entry<L>> + GetRef<usize, Entry<L>> + FromEntries<usize, Entry<L>> + Get<usize, Entry<L>> + Put<usize, Entry<L>> + Push<Entry<L>> + Size,
      Index: Clone + FromEntries<VKey<L>, usize> + Get<VKey<L>, usize> + Put<VKey<L>, usize> + Remove<VKey<L>>,
{
    pub fn ordered(es: Vec<(L, L)>) -> Self { Store::Ordered(InsertionOrdered::from_entries(es.into_iter().map(|(k, v)| (VKey(k), v)).collect())) }
    pub fn seq(xs: Vec<L>) -> Self { Store::Seq(List::from_entries(xs.into_iter().enumerate().collect())) }
    pub fn entries(&self) -> Vec<(L, L)> {
        match self {
            Store::Seq(s) => s.entries().into_iter().map(|(i, v)| (L::num(i as f64), v)).collect(),
            Store::Ordered(o) => o.entries().into_iter().map(|(k, v): (VKey<L>, L)| (k.0, v)).collect(),
        }
    }
    pub fn size(&self) -> usize { match self { Store::Seq(s) => s.size_of(), Store::Ordered(o) => o.size_of() } }
    fn rebuild(&self, es: Vec<(L, L)>) -> Self {
        match self {
            Store::Seq(_) => Self::seq(es.into_iter().map(|(_, v)| v).collect()),
            Store::Ordered(_) => Self::ordered(es),
        }
    }
    /// a source index (negative counts from the end when the row says so) as a position
    fn index(&self, k: &L, wrap: bool) -> Option<usize> {
        let i = k.as_index()?; let n = self.size() as i64;
        let i = if wrap && i < 0 { i + n } else { i };
        if i >= 0 && i < n { Some(i as usize) } else { None }
    }
    pub fn get(&self, k: &L, wrap: bool) -> Option<L> {
        match self {
            Store::Seq(s) => self.index(k, wrap).and_then(|i| s.get_of(&i)),
            Store::Ordered(o) => o.get_of(VKey::of(k)),
        }
    }
    pub fn put(&self, k: L, v: L, wrap: bool) -> Self {
        match self {
            Store::Seq(s) => match self.index(&k, wrap) {
                Some(i) => Store::Seq(s.put(i, v)),
                // past the end: the sequence grows, holes are undefined (source sequences do this)
                None => { let mut s = s.clone(); let at = k.as_index().unwrap_or(0).max(0) as usize; while s.size_of() < at { s = s.push_of(L::undefined()); } Store::Seq(s.push_of(v)) }
            },
            Store::Ordered(o) => Store::Ordered(o.put(VKey(k), v)),
        }
    }
    /// remove with the last entry moved into the removed one's place (Ordered); a sequence removes as remove does
    pub fn remove_swap(&self, k: &L, wrap: bool) -> Self {
        match self { Store::Ordered(o) => Store::Ordered(o.remove_swap(VKey::of(k))), _ => self.remove(k, wrap) }
    }
    pub fn remove(&self, k: &L, wrap: bool) -> Self {
        match self {
            Store::Seq(s) => match self.index(k, wrap) { Some(i) => Store::Seq(s.remove_of(&i)), None => self.clone() },
            Store::Ordered(o) => Store::Ordered(o.remove_of(VKey::of(k))),
        }
    }

    /// run one row: the generated table decides `row`; this is the same for every library
    pub fn run(&self, row: &Row, args: &[L], wrap_self: impl Fn(Self) -> L, kinds: &impl Kinds<L, List, Order, Index>) -> Result<L, L::Err> {
        let a = |i: usize| args.get(i).cloned().unwrap_or_else(L::undefined);
        let not_set = |i: usize| if row.not_set_arg { a(i) } else { L::undefined() };
        let f = |i: usize| a(i);
        Ok(match row.action {
            Action::Get => self.get(&a(0), row.wrap_index).unwrap_or_else(|| not_set(1)),
            Action::Has => L::boolean(self.get(&a(0), row.wrap_index).is_some()),
            Action::Put => wrap_self(self.put(a(0), a(1), row.wrap_index)),
            Action::Remove => wrap_self(self.remove(&a(0), row.wrap_index)),
            Action::Size => L::num(self.size() as f64),
            Action::IsEmpty => L::boolean(self.size() == 0),
            Action::Push => { let mut es = self.entries(); for x in args { es.push((L::undefined(), x.clone())); } wrap_self(self.rebuild(es)) }
            Action::Entries => L::plain_list(self.entries().into_iter().map(|(k, v)| L::plain_list(vec![k, v])).collect()),
            Action::Keys => L::plain_list(self.entries().into_iter().map(|(k, _)| k).collect()),
            Action::Values => L::plain_list(self.entries().into_iter().map(|(_, v)| v).collect()),
            Action::First => self.entries().into_iter().next().map(|(_, v)| v).unwrap_or_else(|| not_set(0)),
            Action::Last => self.entries().into_iter().last().map(|(_, v)| v).unwrap_or_else(|| not_set(0)),
            Action::Map => { let mut es = vec![]; for (k, v) in self.entries() { let w = L::call(&f(0), &[v, k.clone()])?; es.push((k, w)); } wrap_self(self.rebuild(es)) }
            Action::Filter => { let mut es = vec![]; for (k, v) in self.entries() { if L::call(&f(0), &[v.clone(), k.clone()])?.truthy() { es.push((k, v)); } } wrap_self(self.rebuild(es)) }
            Action::Reduce => { let mut es = self.entries().into_iter(); let mut acc = if args.len() > 1 { a(1) } else { match es.next() { Some((_, v)) => v, None => return Err(L::error("Reduce of empty structure with no initial value")) } }; for (k, v) in es { acc = L::call(&f(0), &[acc, v, k])?; } acc }
            Action::Some => { for (k, v) in self.entries() { if L::call(&f(0), &[v, k])?.truthy() { return Ok(L::boolean(true)); } } L::boolean(false) }
            Action::Every => { for (k, v) in self.entries() { if !L::call(&f(0), &[v, k])?.truthy() { return Ok(L::boolean(false)); } } L::boolean(true) }
            Action::Find => { for (k, v) in self.entries() { if L::call(&f(0), &[v.clone(), k])?.truthy() { return Ok(v); } } not_set(1) }
            Action::ForEach => { let mut n = 0.0; for (k, v) in self.entries() { n += 1.0; // a callback answering exactly false stops the walk (the count includes that call)
                let r = L::call(&f(0), &[v, k])?; if r.value_eq(&L::boolean(false)) { break; } } L::num(n) }
            Action::Update => { let cur = self.get(&a(0), row.wrap_index).unwrap_or_else(L::undefined); let next = L::call(&f(1), &[cur])?; wrap_self(self.put(a(0), next, row.wrap_index)) }
            Action::Merge => { let mut out = self.clone(); for o in args { for (k, v) in o.plain_entries().unwrap_or_default() { out = out.put(k, v, false); } } wrap_self(out) }
            Action::ToPlain => L::plain_object(self.entries()),
            Action::Make => kinds.make(row.kind.unwrap_or("map"), self.entries()),
            Action::IsKind => L::boolean(true),
            Action::ToKind => kinds.make(row.kind.unwrap_or("map"), self.entries()),
            Action::FromPlain | Action::Equals | Action::GetIn | Action::SetIn | Action::MergeDeep | Action::DeleteIn => return Err(L::error("this action runs through the deep recipes (paths, value equality, plain values), not one store")),
            Action::Transient => { let me = wrap_self(self.clone()); L::call(&f(0), &[me.clone()])?; me }
            Action::Slice => { let es = self.entries(); let n = es.len() as i64; let at = |x: &L, d: i64| { let i = x.as_index().unwrap_or(d); (if i < 0 { (n + i).max(0) } else { i.min(n) }) as usize }; let (b, e) = (at(&a(0), 0), if args.len() > 1 && a(1).as_index().is_some() { at(&a(1), n) } else { n as usize }); wrap_self(self.rebuild(if b < e { es[b..e].to_vec() } else { vec![] })) }
            Action::Splice => { let mut es = self.entries(); let n = es.len() as i64; let i = a(0).as_index().unwrap_or(0); let at = (if i < 0 { (n + i).max(0) } else { i.min(n) }) as usize; let del = if args.len() > 1 { a(1).as_index().unwrap_or(0).max(0) as usize } else { es.len() - at }; let end = (at + del).min(es.len()); es.splice(at..end, args.iter().skip(2).map(|x| (L::undefined(), x.clone()))); wrap_self(self.rebuild(es)) }
            Action::Concat => { let mut es = self.entries(); for o in args { match kinds.store_of(o) { Some(st) => es.extend(st.entries()), None => match o.plain_items() { Some(xs) => es.extend(xs.into_iter().map(|x| (L::undefined(), x))), None => es.push((L::undefined(), o.clone())) } } } wrap_self(self.rebuild(es)) }
            Action::IndexOf => { for (i, (_, v)) in self.entries().into_iter().enumerate() { if v.value_eq(&a(0)) { return Ok(L::num(i as f64)); } } L::num(-1.0) }
            Action::RemoveAll => { let mut out = self.clone(); for k in a(0).plain_items().unwrap_or_default() { out = out.remove(&k, row.wrap_index); } wrap_self(out) }
            Action::FlatMap => { let mut es = vec![]; for (k, v) in self.entries() { let r = L::call(&f(0), &[v, k])?; match kinds.store_of(&r) { Some(st) => es.extend(st.entries()), None => es.extend(r.plain_entries().unwrap_or_default()) } } wrap_self(self.rebuild(es)) }
            Action::GroupBy => { let mut groups: Vec<(L, Vec<(L, L)>)> = vec![]; for (k, v) in self.entries() { let g = L::call(&f(0), &[v.clone(), k.clone()])?; match groups.iter_mut().find(|(x, _)| x.value_eq(&g)) { Some((_, xs)) => xs.push((k, v)), None => groups.push((g, vec![(k, v)])) } } kinds.make(row.kind.unwrap_or("ordered-map"), groups.into_iter().map(|(g, xs)| (g, wrap_self(self.rebuild(xs)))).collect()) }
            Action::Join => return Err(L::error("join needs the source language's text of a value: a Lang recipe, not one store")),
        })
    }
}
