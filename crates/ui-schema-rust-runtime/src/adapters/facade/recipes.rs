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
pub struct InsertionOrdered<K, V, S, M> { pub order: S, pub index: Option<M>, pub live: usize, pub bits: u64, pub kv: std::marker::PhantomData<fn() -> (K, V)> }
impl<K, V, S: Clone, M: Clone> Clone for InsertionOrdered<K, V, S, M> { fn clone(&self) -> Self { InsertionOrdered { order: self.order.clone(), index: self.index.clone(), live: self.live, bits: self.bits, kv: std::marker::PhantomData } } }
impl<K, V, S: std::fmt::Debug, M> std::fmt::Debug for InsertionOrdered<K, V, S, M> { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.debug_struct("InsertionOrdered").field("order", &self.order).field("live", &self.live).finish() } }
pub const SCAN_MAX: usize = 8;
/// a key's one bit of a 64-bit summary, from its content (equal keys give the same bit; !0 = can't tell).
/// A short map ORs its keys' bits; a key whose bit is not there is not in the map, with no scan.
pub trait KeyBit { fn key_bit(&self) -> u64; }
/// a sequence made from its values in order (no index pairs to strip)
pub trait FromValues<T> { fn from_values(xs: Vec<T>) -> Self; }
impl<S: FromEntries<usize, T>, T> FromValues<T> for SmallFirst<S, T> {
    fn from_values(xs: Vec<T>) -> Self { if xs.len() <= SMALL_MAX { SmallFirst::Small(std::rc::Rc::new(xs)) } else { SmallFirst::Big(S::from_entries(xs.into_iter().enumerate().collect())) } }
}

impl<K, V, S, M> InsertionOrdered<K, V, S, M> {
    /// the place of key k in `order`
    pub fn place_of(&self, k: &K) -> Option<usize>
    where K: PartialEq + KeyBit, S: Visit<usize, Option<(K, V)>>, M: Get<K, usize> {
        match &self.index {
            Some(ix) => ix.get_of(k),
            None if self.bits & k.key_bit() == 0 => None,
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
where K: Clone + PartialEq + std::hash::Hash + Eq + KeyBit, V: Clone,
      S: FromEntries<usize, Option<(K, V)>> + FromValues<Option<(K, V)>> + Entries<usize, Option<(K, V)>> + Visit<usize, Option<(K, V)>> + Get<usize, Option<(K, V)>> + GetRef<usize, Option<(K, V)>> + Put<usize, Option<(K, V)>> + Push<Option<(K, V)>> + Size + Clone,
      M: FromEntries<K, usize> + Get<K, usize> + Put<K, usize> + Remove<K> + Clone {
    fn from_entries(es: Vec<(K, V)>) -> Self {
        // made in one go (one sequence, one index), as the puts one by one would leave it: a key given twice keeps its
        // first place and its last value. Past 64 keys the repeats are found through the index, put by put.
        if es.len() <= 64 {
            // the entries go straight into the sequence (no second copy), and a key whose bit is new can't be a
            // repeat, so only keys whose bit was seen are looked for
            let mut order: Vec<Option<(K, V)>> = Vec::with_capacity(es.len());
            let mut bits = 0u64;
            for (k, v) in es {
                let kb = k.key_bit();
                let seen = if bits & kb == 0 { None } else { order.iter_mut().find(|e| matches!(e, Some((x, _)) if *x == k)) };
                bits |= kb;
                match seen { Some(e) => *e = Some((k, v)), None => order.push(Some((k, v))) }
            }
            let live = order.len();
            let index = if live > SCAN_MAX { Some(M::from_entries(order.iter().enumerate().filter_map(|(i, e)| e.as_ref().map(|(k, _)| (k.clone(), i))).collect())) } else { None };
            return InsertionOrdered { order: S::from_values(order), index, live, bits, kv: std::marker::PhantomData };
        }
        // past 64 keys too, made in one go: repeats found through a throwaway hash map of places, then one
        // sequence and one index built once (the puts one by one made a new persistent sequence + index per key)
        let mut seen: std::collections::HashMap<K, usize> = std::collections::HashMap::with_capacity(es.len());
        let mut order: Vec<(usize, Option<(K, V)>)> = Vec::with_capacity(es.len());
        for (k, v) in es {
            match seen.get(&k) { Some(&i) => order[i].1 = Some((k, v)), None => { let i = order.len(); seen.insert(k.clone(), i); order.push((i, Some((k, v)))); } }
        }
        let live = order.len();
        let index = Some(M::from_entries(seen.into_iter().map(|(k, i)| (k, i)).collect()));
        InsertionOrdered { order: S::from_entries(order), index, live, bits: !0, kv: std::marker::PhantomData }
    }
}
impl<K, V, S, M> Get<K, V> for InsertionOrdered<K, V, S, M>
where K: PartialEq + KeyBit, V: Clone, S: GetRef<usize, Option<(K, V)>> + Size + Visit<usize, Option<(K, V)>>, M: Get<K, usize> {
    fn get_of(&self, k: &K) -> Option<V> { let i = self.place_of(k)?; self.order.get_ref(&i)?.as_ref().map(|(_, v)| v.clone()) }
}
impl<K, V, S, M> Put<K, V> for InsertionOrdered<K, V, S, M>
where K: Clone + PartialEq + KeyBit, V: Clone,
      S: Entries<usize, Option<(K, V)>> + Visit<usize, Option<(K, V)>> + Get<usize, Option<(K, V)>> + GetRef<usize, Option<(K, V)>> + Put<usize, Option<(K, V)>> + Push<Option<(K, V)>> + Size + Clone,
      M: FromEntries<K, usize> + Get<K, usize> + Put<K, usize> + Clone {
    fn put(&self, k: K, v: V) -> Self {
        if let Some(i) = self.place_of(&k) {
            return InsertionOrdered { order: self.order.put(i, Some((k, v))), index: self.index.clone(), live: self.live, bits: self.bits, kv: std::marker::PhantomData };
        }
        let at = self.order.size_of();
        let bits = self.bits | k.key_bit();
        let order = self.order.push_of(Some((k.clone(), v)));
        let index = match &self.index {
            Some(ix) => Some(ix.put(k, at)),
            // the index is made once the keys outgrow a scan
            None if self.live + 1 > SCAN_MAX => Some(M::from_entries(order.entries().into_iter().filter_map(|(i, e)| e.map(|(k, _)| (k, i))).collect())),
            None => None,
        };
        InsertionOrdered { order, index, live: self.live + 1, bits, kv: std::marker::PhantomData }
    }
}
impl<K, V, S, M> Remove<K> for InsertionOrdered<K, V, S, M>
where K: Clone + PartialEq + std::hash::Hash + Eq + KeyBit, V: Clone,
      S: FromEntries<usize, Option<(K, V)>> + FromValues<Option<(K, V)>> + Entries<usize, Option<(K, V)>> + Visit<usize, Option<(K, V)>> + Get<usize, Option<(K, V)>> + GetRef<usize, Option<(K, V)>> + Put<usize, Option<(K, V)>> + Push<Option<(K, V)>> + Size + Clone,
      M: FromEntries<K, usize> + Get<K, usize> + Put<K, usize> + Remove<K> + Clone {
    fn remove_of(&self, k: &K) -> Self {
        let Some(i) = self.place_of(k) else { return self.clone() };
        let live = self.live - 1;
        let order = self.order.put(i, None);
        // more holes than entries: close them up (places change, so the index is made again)
        if order.size_of() > 2 * live.max(SCAN_MAX) { return Self::from_entries(order.entries().into_iter().filter_map(|(_, e)| e).collect()); }
        InsertionOrdered { order, index: self.index.as_ref().map(|ix| ix.remove_of(k)), live, bits: self.bits, kv: std::marker::PhantomData }
    }
}
impl<K, V, S, M> InsertionOrdered<K, V, S, M>
where K: Clone + PartialEq + std::hash::Hash + Eq + KeyBit, V: Clone,
      S: FromEntries<usize, Option<(K, V)>> + FromValues<Option<(K, V)>> + Entries<usize, Option<(K, V)>> + Visit<usize, Option<(K, V)>> + Get<usize, Option<(K, V)>> + GetRef<usize, Option<(K, V)>> + Put<usize, Option<(K, V)>> + Push<Option<(K, V)>> + Size + Clone,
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
                let out = InsertionOrdered { order, index, live: self.live - 1, bits: self.bits, kv: std::marker::PhantomData };
                if out.order.size_of() > 2 * out.live.max(SCAN_MAX) { return Self::from_entries(out.entries()); }
                out
            }
            _ => self.remove_of(k),
        }
    }
}
impl<K, V, S, M> Size for InsertionOrdered<K, V, S, M> { fn size_of(&self) -> usize { self.live } }

// ---- small first: a short sequence kept flat, any longer one in the target's own -------------------------------------

/// small-first sequence over any target sequence S: a
/// collection of at most SMALL_MAX items (most JSON objects: a schema node's handful of keywords) is one flat,
/// shared Vec, read by a straight scan and copied whole on change (cheaper at that size than the target's tree of
/// chunks); past SMALL_MAX it moves into S for good. Persistent like S: a change makes a new value, the old one stays.
pub enum SmallFirst<S, T> { Small(std::rc::Rc<Vec<T>>), Big(S) }
pub const SMALL_MAX: usize = 8;
impl<S: Clone, T> Clone for SmallFirst<S, T> { fn clone(&self) -> Self { match self { SmallFirst::Small(v) => SmallFirst::Small(v.clone()), SmallFirst::Big(s) => SmallFirst::Big(s.clone()) } } }
impl<S: std::fmt::Debug, T: std::fmt::Debug> std::fmt::Debug for SmallFirst<S, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { match self { SmallFirst::Small(v) => f.debug_list().entries(v.iter()).finish(), SmallFirst::Big(s) => s.fmt(f) } }
}
impl<S, T: Clone> SmallFirst<S, T> where S: FromEntries<usize, T> {
    fn grown(v: &[T], more: T) -> Self { let mut es: Vec<(usize, T)> = v.iter().cloned().enumerate().collect(); es.push((es.len(), more)); SmallFirst::Big(S::from_entries(es)) }
}
impl<S: Entries<usize, T>, T: Clone> Entries<usize, T> for SmallFirst<S, T> {
    fn entries(&self) -> Vec<(usize, T)> { match self { SmallFirst::Small(v) => v.iter().cloned().enumerate().collect(), SmallFirst::Big(s) => s.entries() } }
}
impl<S: Visit<usize, T>, T> Visit<usize, T> for SmallFirst<S, T> {
    fn visit(&self, f: &mut dyn FnMut(&usize, &T) -> bool) { match self { SmallFirst::Small(v) => { for (i, x) in v.iter().enumerate() { if !f(&i, x) { break; } } } SmallFirst::Big(s) => s.visit(f) } }
}
impl<S: FromEntries<usize, T>, T> FromEntries<usize, T> for SmallFirst<S, T> {
    fn from_entries(es: Vec<(usize, T)>) -> Self { if es.len() <= SMALL_MAX { SmallFirst::Small(std::rc::Rc::new(es.into_iter().map(|(_, x)| x).collect())) } else { SmallFirst::Big(S::from_entries(es)) } }
}
impl<S: Get<usize, T>, T: Clone> Get<usize, T> for SmallFirst<S, T> {
    fn get_of(&self, k: &usize) -> Option<T> { match self { SmallFirst::Small(v) => v.get(*k).cloned(), SmallFirst::Big(s) => s.get_of(k) } }
}
impl<S: GetRef<usize, T>, T> GetRef<usize, T> for SmallFirst<S, T> {
    fn get_ref(&self, k: &usize) -> Option<&T> { match self { SmallFirst::Small(v) => v.get(*k), SmallFirst::Big(s) => s.get_ref(k) } }
}
impl<S: Put<usize, T>, T: Clone> Put<usize, T> for SmallFirst<S, T> {
    fn put(&self, k: usize, x: T) -> Self {
        match self {
            SmallFirst::Small(v) => { let mut w: Vec<T> = (**v).clone(); if k < w.len() { w[k] = x; } SmallFirst::Small(std::rc::Rc::new(w)) }
            SmallFirst::Big(s) => SmallFirst::Big(s.put(k, x)),
        }
    }
}
impl<S: Remove<usize>, T: Clone> Remove<usize> for SmallFirst<S, T> {
    fn remove_of(&self, k: &usize) -> Self {
        match self {
            SmallFirst::Small(v) => { let mut w: Vec<T> = (**v).clone(); if *k < w.len() { w.remove(*k); } SmallFirst::Small(std::rc::Rc::new(w)) }
            SmallFirst::Big(s) => SmallFirst::Big(s.remove_of(k)),
        }
    }
}
impl<S: Push<T> + FromEntries<usize, T>, T: Clone> Push<T> for SmallFirst<S, T> {
    fn push_of(&self, x: T) -> Self {
        match self {
            SmallFirst::Small(v) if v.len() < SMALL_MAX => { let mut w: Vec<T> = Vec::with_capacity(v.len() + 1); w.extend(v.iter().cloned()); w.push(x); SmallFirst::Small(std::rc::Rc::new(w)) }
            SmallFirst::Small(v) => Self::grown(v, x),
            SmallFirst::Big(s) => SmallFirst::Big(s.push_of(x)),
        }
    }
}
impl<S: Size, T> Size for SmallFirst<S, T> { fn size_of(&self) -> usize { match self { SmallFirst::Small(v) => v.len(), SmallFirst::Big(s) => s.size_of() } } }

// ---- blocked: a long sequence kept as short shared blocks in the target's own ------------------------------------------

/// blocked sequence over any target sequence S of shared blocks of at most B items: a change copies one block of B
/// items and the target's path to it, not the target's own leaf (a persistent vector's leaf holds 64 items, each
/// counted once more on the copy and once less when the old value goes). Chosen per target by the façade storage table
/// (docs/process/facade-storage.dmn) from the target's facts: its leaf width and whether an item holds counted values.
pub struct Blocked<S, T, const B: usize> { pub blocks: S, pub len: usize, pub t: std::marker::PhantomData<fn() -> T> }
impl<S: Clone, T, const B: usize> Clone for Blocked<S, T, B> { fn clone(&self) -> Self { Blocked { blocks: self.blocks.clone(), len: self.len, t: std::marker::PhantomData } } }
impl<S, T, const B: usize> std::fmt::Debug for Blocked<S, T, B> { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.debug_struct("Blocked").field("len", &self.len).finish() } }
impl<S: FromEntries<usize, std::rc::Rc<Vec<T>>>, T, const B: usize> Blocked<S, T, B> {
    fn of(xs: Vec<T>) -> Self {
        let len = xs.len();
        let mut blocks: Vec<(usize, std::rc::Rc<Vec<T>>)> = Vec::with_capacity(len.div_ceil(B));
        let mut it = xs.into_iter();
        loop { let b: Vec<T> = it.by_ref().take(B).collect(); if b.is_empty() { break; } blocks.push((blocks.len(), std::rc::Rc::new(b))); }
        Blocked { blocks: S::from_entries(blocks), len, t: std::marker::PhantomData }
    }
}
impl<S: Visit<usize, std::rc::Rc<Vec<T>>>, T, const B: usize> Visit<usize, T> for Blocked<S, T, B> {
    fn visit(&self, f: &mut dyn FnMut(&usize, &T) -> bool) {
        self.blocks.visit(&mut |bi, b| { for (j, x) in b.iter().enumerate() { if !f(&(bi * B + j), x) { return false; } } true });
    }
}
impl<S: Visit<usize, std::rc::Rc<Vec<T>>>, T: Clone, const B: usize> Entries<usize, T> for Blocked<S, T, B> {
    fn entries(&self) -> Vec<(usize, T)> { let mut out = Vec::with_capacity(self.len); self.visit(&mut |i, x| { out.push((*i, x.clone())); true }); out }
}
impl<S: FromEntries<usize, std::rc::Rc<Vec<T>>>, T, const B: usize> FromEntries<usize, T> for Blocked<S, T, B> {
    fn from_entries(es: Vec<(usize, T)>) -> Self { Self::of(es.into_iter().map(|(_, x)| x).collect()) }
}
impl<S: FromEntries<usize, std::rc::Rc<Vec<T>>>, T, const B: usize> FromValues<T> for Blocked<S, T, B> {
    fn from_values(xs: Vec<T>) -> Self { Self::of(xs) }
}
impl<S: GetRef<usize, std::rc::Rc<Vec<T>>>, T, const B: usize> GetRef<usize, T> for Blocked<S, T, B> {
    fn get_ref(&self, k: &usize) -> Option<&T> { self.blocks.get_ref(&(k / B))?.get(k % B) }
}
impl<S: GetRef<usize, std::rc::Rc<Vec<T>>>, T: Clone, const B: usize> Get<usize, T> for Blocked<S, T, B> {
    fn get_of(&self, k: &usize) -> Option<T> { self.get_ref(k).cloned() }
}
impl<S: GetRef<usize, std::rc::Rc<Vec<T>>> + Put<usize, std::rc::Rc<Vec<T>>> + Clone, T: Clone, const B: usize> Put<usize, T> for Blocked<S, T, B> {
    fn put(&self, k: usize, x: T) -> Self {
        let Some(b) = self.blocks.get_ref(&(k / B)) else { return self.clone() };
        let mut w: Vec<T> = (**b).clone(); w[k % B] = x;
        Blocked { blocks: self.blocks.put(k / B, std::rc::Rc::new(w)), len: self.len, t: std::marker::PhantomData }
    }
}
impl<S: GetRef<usize, std::rc::Rc<Vec<T>>> + Put<usize, std::rc::Rc<Vec<T>>> + Push<std::rc::Rc<Vec<T>>> + Clone, T: Clone, const B: usize> Push<T> for Blocked<S, T, B> {
    fn push_of(&self, x: T) -> Self {
        let blocks = if self.len % B == 0 { let mut w = Vec::with_capacity(B); w.push(x); self.blocks.push_of(std::rc::Rc::new(w)) }
            else { let last = self.len / B; let b = self.blocks.get_ref(&last).expect("last block"); let mut w: Vec<T> = Vec::with_capacity(B); w.extend(b.iter().cloned()); w.push(x); self.blocks.put(last, std::rc::Rc::new(w)) };
        Blocked { blocks, len: self.len + 1, t: std::marker::PhantomData }
    }
}
impl<S: Visit<usize, std::rc::Rc<Vec<T>>> + FromEntries<usize, std::rc::Rc<Vec<T>>>, T: Clone, const B: usize> Remove<usize> for Blocked<S, T, B> {
    fn remove_of(&self, k: &usize) -> Self { let mut xs: Vec<T> = self.entries().into_iter().map(|(_, x)| x).collect(); if *k < xs.len() { xs.remove(*k); } Self::of(xs) }
}
impl<S, T, const B: usize> Size for Blocked<S, T, B> { fn size_of(&self) -> usize { self.len } }
