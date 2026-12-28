// Recipe kinds for generated façades (project rule, Dec 28 2026: translation processes abstract across any library we translate).
// Nothing here names a source or target library. A target library joins by implementing the base concept traits below
// (written by the façade writer from the pair table's call/binding rows); every helper recipe is then a generic
// function over those traits, written once. The library map's cover "needs" (entries, from-entries, get, put, remove,
// push, slice) are exactly these traits.

/// collection.entries: visit (key, value) in the kind's own order
pub trait Entries<K, V> { fn entries(&self) -> Vec<(K, V)>; }
/// collection.entries, by reference: visit (key, value) in order without copying them; f answers false to stop
pub trait Visit<K, V> { fn visit(&self, f: &mut dyn FnMut(&K, &V) -> bool); }
/// collection.from-entries: build one from (key, value) in order
pub trait FromEntries<K, V>: Sized { fn from_entries(es: Vec<(K, V)>) -> Self; }
/// collection.get
pub trait Get<K, V> { fn get_of(&self, k: &K) -> Option<V>; }
/// collection.get, by reference: no copy of the value
pub trait GetRef<K, V> { fn get_ref(&self, k: &K) -> Option<&V>; }
/// collection.put: a new value with k set (persistent: self unchanged)
pub trait Put<K, V>: Sized { fn put(&self, k: K, v: V) -> Self; }
/// collection.remove: a new value without k
pub trait Remove<K>: Sized { fn remove_of(&self, k: &K) -> Self; }
/// list.push
pub trait Push<V>: Sized { fn push_of(&self, v: V) -> Self; }
/// collection.size
pub trait Size { fn size_of(&self) -> usize; }

// ---- helper recipes: each named by the base concepts it needs ------------------------------------------------------------

/// helper over entries + from-entries: map every value
pub fn map_values<C, K: Clone, V, W, D>(c: &C, mut f: impl FnMut(&V, &K) -> W) -> D
where C: Entries<K, V>, D: FromEntries<K, W> {
    D::from_entries(c.entries().into_iter().map(|(k, v)| { let w = f(&v, &k); (k, w) }).collect())
}
/// helper over entries + from-entries: keep the entries a test accepts
pub fn filter_entries<C, K, V>(c: &C, mut keep: impl FnMut(&V, &K) -> bool) -> C
where C: Entries<K, V> + FromEntries<K, V> {
    C::from_entries(c.entries().into_iter().filter(|(k, v)| keep(v, k)).collect())
}
/// helper over entries: fold
pub fn reduce<C, K, V, A>(c: &C, init: A, mut f: impl FnMut(A, &V, &K) -> A) -> A where C: Entries<K, V> {
    c.entries().iter().fold(init, |acc, (k, v)| f(acc, v, k))
}
/// helper over entries: some / every / find / forEach (forEach stops when f answers false, as the source kinds do)
pub fn some<C, K, V>(c: &C, mut f: impl FnMut(&V, &K) -> bool) -> bool where C: Entries<K, V> { c.entries().iter().any(|(k, v)| f(v, k)) }
pub fn every<C, K, V>(c: &C, mut f: impl FnMut(&V, &K) -> bool) -> bool where C: Entries<K, V> { c.entries().iter().all(|(k, v)| f(v, k)) }
pub fn find<C, K, V>(c: &C, mut f: impl FnMut(&V, &K) -> bool) -> Option<V> where C: Entries<K, V> { c.entries().into_iter().find(|(k, v)| f(v, k)).map(|(_, v)| v) }
pub fn for_each<C, K, V>(c: &C, mut f: impl FnMut(&V, &K) -> bool) -> usize where C: Entries<K, V> {
    let es = c.entries(); let mut n = 0;
    for (k, v) in es.iter() { n += 1; if !f(v, k) { break; } }
    n
}
/// helper over get + put: update one key
pub fn update<C, K: Clone, V>(c: &C, k: K, f: impl FnOnce(Option<V>) -> V) -> C where C: Get<K, V> + Put<K, V> {
    let next = f(c.get_of(&k)); c.put(k, next)
}
/// helper over get + put: set along a path of nested values (each level a collection of the same kind)
pub fn set_in<C, K: Clone>(c: &C, path: &[K], v: C, empty: impl Fn() -> C + Copy) -> C where C: Get<K, C> + Put<K, C> + Clone {
    match path {
        [] => v,
        [k, rest @ ..] => { let inner = c.get_of(k).unwrap_or_else(empty); c.put(k.clone(), set_in(&inner, rest, v, empty)) }
    }
}
/// helper over get: read along a path
pub fn get_in<C, K>(c: &C, path: &[K]) -> Option<C> where C: Get<K, C> + Clone {
    let mut cur = c.clone();
    for k in path { cur = cur.get_of(k)?; }
    Some(cur)
}

// ---- composed kinds: a kind the target lacks, built from kinds it has ----------------------------------------------------

/// ordered-map (insertion order) over any target sequence + any target map: the "order shim" cover.
/// `order` (S) is the target's persistent sequence of entries in insertion order, a removed entry leaving a hole;
/// `index` (M) is the target's persistent map from key to place in `order`, made once there are SCAN_MAX keys (below
/// that a straight scan is cheaper than hashing). A key already present keeps its place; a new key goes last; holes are
/// closed up when they outnumber the entries. Get, put and remove cost what the target's get/put cost, not a copy.
pub struct InsertionOrdered<K, V, S, M> { pub order: S, pub index: Option<M>, pub live: usize, pub kv: std::marker::PhantomData<fn() -> (K, V)> }
impl<K, V, S: Clone, M: Clone> Clone for InsertionOrdered<K, V, S, M> { fn clone(&self) -> Self { InsertionOrdered { order: self.order.clone(), index: self.index.clone(), live: self.live, kv: std::marker::PhantomData } } }
impl<K, V, S: std::fmt::Debug, M> std::fmt::Debug for InsertionOrdered<K, V, S, M> { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.debug_struct("InsertionOrdered").field("order", &self.order).field("live", &self.live).finish() } }
pub const SCAN_MAX: usize = 8;

impl<K, V, S, M> InsertionOrdered<K, V, S, M> {
    /// the place of key k in `order`
    pub fn place_of(&self, k: &K) -> Option<usize>
    where K: PartialEq, S: Visit<usize, Option<(K, V)>>, M: Get<K, usize> {
        match &self.index {
            Some(ix) => ix.get_of(k),
            None => { let mut at = None; self.order.visit(&mut |i, e| { if matches!(e, Some((x, _)) if x == k) { at = Some(*i); false } else { true } }); at }
        }
    }
    /// visit the entries in order, without collecting or copying them
    pub fn each(&self, mut f: impl FnMut(&K, &V) -> bool) where S: Visit<usize, Option<(K, V)>> {
        self.order.visit(&mut |_, e| match e { Some((k, v)) => f(k, v), None => true });
    }
}
impl<K, V, S, M> Entries<K, V> for InsertionOrdered<K, V, S, M>
where S: Entries<usize, Option<(K, V)>> {
    fn entries(&self) -> Vec<(K, V)> { self.order.entries().into_iter().filter_map(|(_, e)| e).collect() }
}
impl<K, V, S, M> FromEntries<K, V> for InsertionOrdered<K, V, S, M>
where K: Clone + PartialEq, V: Clone,
      S: FromEntries<usize, Option<(K, V)>> + Entries<usize, Option<(K, V)>> + Visit<usize, Option<(K, V)>> + Get<usize, Option<(K, V)>> + GetRef<usize, Option<(K, V)>> + Put<usize, Option<(K, V)>> + Push<Option<(K, V)>> + Size + Clone,
      M: FromEntries<K, usize> + Get<K, usize> + Put<K, usize> + Remove<K> + Clone {
    fn from_entries(es: Vec<(K, V)>) -> Self {
        let mut out = InsertionOrdered { order: S::from_entries(vec![]), index: None, live: 0, kv: std::marker::PhantomData };
        for (k, v) in es { out = out.put(k, v); }
        out
    }
}
impl<K, V, S, M> Get<K, V> for InsertionOrdered<K, V, S, M>
where K: PartialEq, V: Clone, S: GetRef<usize, Option<(K, V)>> + Size + Visit<usize, Option<(K, V)>>, M: Get<K, usize> {
    fn get_of(&self, k: &K) -> Option<V> { let i = self.place_of(k)?; self.order.get_ref(&i)?.as_ref().map(|(_, v)| v.clone()) }
}
impl<K, V, S, M> Put<K, V> for InsertionOrdered<K, V, S, M>
where K: Clone + PartialEq, V: Clone,
      S: Entries<usize, Option<(K, V)>> + Visit<usize, Option<(K, V)>> + Get<usize, Option<(K, V)>> + GetRef<usize, Option<(K, V)>> + Put<usize, Option<(K, V)>> + Push<Option<(K, V)>> + Size + Clone,
      M: FromEntries<K, usize> + Get<K, usize> + Put<K, usize> + Clone {
    fn put(&self, k: K, v: V) -> Self {
        if let Some(i) = self.place_of(&k) {
            return InsertionOrdered { order: self.order.put(i, Some((k, v))), index: self.index.clone(), live: self.live, kv: std::marker::PhantomData };
        }
        let at = self.order.size_of();
        let order = self.order.push_of(Some((k.clone(), v)));
        let index = match &self.index {
            Some(ix) => Some(ix.put(k, at)),
            // the index is made once the keys outgrow a scan
            None if self.live + 1 > SCAN_MAX => Some(M::from_entries(order.entries().into_iter().filter_map(|(i, e)| e.map(|(k, _)| (k, i))).collect())),
            None => None,
        };
        InsertionOrdered { order, index, live: self.live + 1, kv: std::marker::PhantomData }
    }
}
impl<K, V, S, M> Remove<K> for InsertionOrdered<K, V, S, M>
where K: Clone + PartialEq, V: Clone,
      S: FromEntries<usize, Option<(K, V)>> + Entries<usize, Option<(K, V)>> + Visit<usize, Option<(K, V)>> + Get<usize, Option<(K, V)>> + GetRef<usize, Option<(K, V)>> + Put<usize, Option<(K, V)>> + Push<Option<(K, V)>> + Size + Clone,
      M: FromEntries<K, usize> + Get<K, usize> + Put<K, usize> + Remove<K> + Clone {
    fn remove_of(&self, k: &K) -> Self {
        let Some(i) = self.place_of(k) else { return self.clone() };
        let live = self.live - 1;
        let order = self.order.put(i, None);
        // more holes than entries: close them up (places change, so the index is made again)
        if order.size_of() > 2 * live.max(SCAN_MAX) { return Self::from_entries(order.entries().into_iter().filter_map(|(_, e)| e).collect()); }
        InsertionOrdered { order, index: self.index.as_ref().map(|ix| ix.remove_of(k)), live, kv: std::marker::PhantomData }
    }
}
impl<K, V, S, M> InsertionOrdered<K, V, S, M>
where K: Clone + PartialEq, V: Clone,
      S: FromEntries<usize, Option<(K, V)>> + Entries<usize, Option<(K, V)>> + Visit<usize, Option<(K, V)>> + Get<usize, Option<(K, V)>> + GetRef<usize, Option<(K, V)>> + Put<usize, Option<(K, V)>> + Push<Option<(K, V)>> + Size + Clone,
      M: FromEntries<K, usize> + Get<K, usize> + Put<K, usize> + Remove<K> + Clone {
    /// remove k with the last entry moved into its place (a source kind that keeps its few entries in one array and
    /// fills a removed slot from the end: its order after a removal)
    pub fn remove_swap(&self, k: &K) -> Self {
        let Some(i) = self.place_of(k) else { return self.clone() };
        let last = (0..self.order.size_of()).rev().find(|&j| matches!(self.order.get_of(&j), Some(Some(_))));
        match last {
            Some(j) if j != i => {
                let moved = self.order.get_of(&j).flatten().unwrap();
                let order = self.order.put(i, Some(moved.clone())).put(j, None);
                let index = self.index.as_ref().map(|ix| ix.remove_of(k).put(moved.0, i));
                let out = InsertionOrdered { order, index, live: self.live - 1, kv: std::marker::PhantomData };
                if out.order.size_of() > 2 * out.live.max(SCAN_MAX) { return Self::from_entries(out.entries()); }
                out
            }
            _ => self.remove_of(k),
        }
    }
}
impl<K, V, S, M> Size for InsertionOrdered<K, V, S, M> { fn size_of(&self) -> usize { self.live } }
