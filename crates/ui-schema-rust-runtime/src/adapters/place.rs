//! Places in a component tree, as ids. A place is where an element sits: its parent's place, a separator ('/' for a
//! list item, ':' for an element's type) and a segment (the item's key or index, the type's name). React keys its
//! fibers by the same thing. Each place is made once and shared (interned under its parent), so comparing, hashing and
//! keeping a place costs one pointer and one number, never its text. The text ("…/kname:Field") is built only where a
//! person reads it: componentStack and error messages, and the egui id of a host element a library holds a ref to.
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use crate::adapters::reads::FxMap;

pub(crate) struct PlaceNode {
    parent: Option<Place>,
    sep: u8,
    seg: Box<str>,
    serial: u64,
    /// a sweep's answer for this place: (sweep number << 1) | under a reused subtree
    mark: Cell<u64>,
    /// the places made under this one, by separator and segment hash (a list holds the rare hash collision)
    kids: RefCell<FxMap<(u8, u64), Vec<Place>>>,
}
/// a place in the tree: one shared node per place while anything keeps it
#[derive(Clone)]
pub struct Place(Rc<PlaceNode>);
impl PartialEq for Place { fn eq(&self, o: &Self) -> bool { Rc::ptr_eq(&self.0, &o.0) } }
impl Eq for Place {}
impl std::hash::Hash for Place { fn hash<H: std::hash::Hasher>(&self, h: &mut H) { h.write_u64(self.0.serial) } }
impl std::fmt::Display for Place { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.text()) } }
impl std::fmt::Debug for Place { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{:?}", self.text()) } }
impl Default for Place { fn default() -> Self { Place::root() } }

thread_local! {
    static ROOT: Place = Place(Rc::new(PlaceNode { parent: None, sep: 0, seg: "".into(), serial: 0, mark: Cell::new(0), kids: Default::default() }));
    static SERIAL: Cell<u64> = const { Cell::new(1) };
    static SWEEP: Cell<u64> = const { Cell::new(0) };
    // places made since the last prune, and how many were alive after it: a prune runs when the first passes the second
    static MADE: Cell<usize> = const { Cell::new(0) };
    static ALIVE: Cell<usize> = const { Cell::new(1024) };
}
fn seg_hash(s: &str) -> u64 { s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3)) }

impl Place {
    /// the place of a tree's root ("" as text)
    pub fn root() -> Place { ROOT.with(|r| r.clone()) }
    /// a number for this place, never given to another place on this thread
    pub fn serial(&self) -> u64 { self.0.serial }
    pub fn parent(&self) -> Option<&Place> { self.0.parent.as_ref() }
    pub fn sep(&self) -> u8 { self.0.sep }
    pub fn seg(&self) -> &str { &self.0.seg }
    /// the place under this one at `sep` + `seg` (the same place each time it is asked for)
    pub fn child(&self, sep: u8, seg: &str) -> Place {
        let h = seg_hash(seg);
        let mut kids = self.0.kids.borrow_mut();
        let list = kids.entry((sep, h)).or_default();
        if let Some(p) = list.iter().find(|p| &*p.0.seg == seg) { return p.clone(); }
        let serial = SERIAL.with(|s| { let n = s.get(); s.set(n + 1); n });
        MADE.with(|m| m.set(m.get() + 1));
        let p = Place(Rc::new(PlaceNode { parent: Some(self.clone()), sep, seg: seg.into(), serial, mark: Cell::new(0), kids: Default::default() }));
        list.push(p.clone());
        p
    }
    /// the place's text: its parent's, then separator and segment ("" for a root)
    pub fn text(&self) -> String {
        let mut chain = vec![];
        let mut at = Some(self);
        while let Some(p) = at { if p.0.parent.is_some() { chain.push(p); } at = p.0.parent.as_ref(); }
        let mut t = String::new();
        for p in chain.iter().rev() { t.push(p.0.sep as char); t.push_str(&p.0.seg); }
        t
    }
    /// `q` is this place or a place under it
    pub fn inside_or_at(&self, q: &Place) -> bool {
        let mut at = Some(q);
        while let Some(p) = at { if p == self { return true; } at = p.0.parent.as_ref(); }
        false
    }
    /// this place or one above it is in `kept` (by serial), and no place between is in `opened`; `sweep` numbers the question, so an answer found for a
    /// place is kept on it and read back for every place under it with the same number (no table, no copies)
    /// `opened`: places rendered again inside a kept one; the nearest of the two above a place decides, and a place in
    /// both (rendered again, then kept by its own descent) counts as kept
    pub fn under_kept(&self, kept: &crate::adapters::reads::FxSet<u64>, opened: &crate::adapters::reads::FxSet<u64>, sweep: u64) -> bool {
        if kept.is_empty() { return false; }
        let mut found = false;
        let mut at = Some(self);
        let mut decided: Option<&Place> = None;
        while let Some(p) = at {
            let m = p.0.mark.get();
            if m >> 1 == sweep { found = m & 1 == 1; decided = Some(p); break; }
            // (a place rendered again that descended is kept as well: what it didn't render again stays)
            if kept.contains(&p.0.serial) { found = true; decided = Some(p); break; }
            if opened.contains(&p.0.serial) { decided = Some(p); break; }
            at = p.0.parent.as_ref();
        }
        // the answer holds for the places from this one up to the one that decided it, never above it: a place above
        // an opened one may itself be kept, and its other branches with it
        let mut at = Some(self);
        while let Some(p) = at {
            if p.0.mark.get() >> 1 == sweep { break; }
            p.0.mark.set(sweep << 1 | found as u64);
            if decided.is_some_and(|d| d == p) { break; }
            at = p.0.parent.as_ref();
        }
        found
    }
    /// a new number for `under_kept`
    pub fn next_sweep() -> u64 { SWEEP.with(|s| { let n = s.get() + 1; s.set(n); n }) }
    /// this place or one above it is in `set` (by serial)
    pub fn under_any(&self, set: &crate::adapters::reads::FxSet<u64>) -> bool {
        if set.is_empty() { return false; }
        let mut at = Some(self);
        while let Some(p) = at { if set.contains(&p.0.serial) { return true; } at = p.0.parent.as_ref(); }
        false
    }
}

/// forget the places nothing keeps any more (no slot, subtree, handle or closure holds them or a place under them).
/// Cheap per place made: it runs only once as many places were made since the last run as were alive after it.
pub fn prune_if_due() {
    if MADE.with(|m| m.get()) < ALIVE.with(|a| a.get()) { return; }
    let root = Place::root();
    let alive = prune(&root);
    MADE.with(|m| m.set(0));
    ALIVE.with(|a| a.set(alive.max(1024)));
}
/// drop the kids of `p` that nothing else holds; returns how many places are left under and at `p`
fn prune(p: &Place) -> usize {
    let mut alive = 1;
    let mut kids = p.0.kids.borrow_mut();
    kids.retain(|_, list| {
        list.retain(|k| {
            let under = prune(k);
            // held only by this list and by its own kids' parent links
            let held = Rc::strong_count(&k.0) > 1 + k.0.kids.borrow().values().map(|l| l.len()).sum::<usize>();
            if held || under > 1 { alive += under; true } else { false }
        });
        !list.is_empty()
    });
    alive
}
