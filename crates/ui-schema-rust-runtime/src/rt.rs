// The runtime of a library written to Rust from a step model that came from JavaScript (../rust-js.mjs): one value
// type with JavaScript's meaning (undefined kept, === for =, truthiness, UTF-16 lengths, throws as Err), the step
// vocabulary's functions as library mode spells them, the ports' dispatch and the bridge a host uses to call in.
// Written by our writer, standard library plus `regress` (ECMAScript regular expressions, MIT/Apache-2.0).
#![allow(dead_code, unused_variables, unused_mut, unreachable_code, non_snake_case, unused_parens, unused_imports, clippy::all)]
use std::cell::RefCell;
use std::rc::Rc;

pub type R = Result<V, V>;
/// a list's items as call arguments (f(...xs))
pub fn spread(v: &V) -> Vec<V> { match v { V::Arr(xs) => xs.borrow().clone(), V::Undef | V::Null => vec![], x => vec![x.clone()] } }
pub type ProcFn = fn(&[V], &[V]) -> R; // (bound values, arguments)


/// an object's key list, shared between objects of the same shape: a spread or a literal at the same place hands the
/// same list on (one count), and a list is copied only when one of its holders adds or removes a key (copy on write)
#[derive(Clone, Default)]
pub struct Keys(Option<Rc<Vec<Rc<str>>>>);
impl std::ops::Deref for Keys { type Target = Vec<Rc<str>>; #[inline] fn deref(&self) -> &Vec<Rc<str>> { thread_local! { static NONE: &'static Vec<Rc<str>> = Box::leak(Box::new(Vec::new())); } match &self.0 { Some(k) => k, None => NONE.with(|n| *n) } } }
impl std::ops::DerefMut for Keys { #[inline] fn deref_mut(&mut self) -> &mut Vec<Rc<str>> {
    // a long key list changed in place: the index of its places goes (Keys::pos makes it again when next asked)
    if let Some(k) = &self.0 { if k.len() >= KEY_INDEX_FROM && Rc::strong_count(k) == 1 { key_index_drop(Rc::as_ptr(k) as usize); } }
    Rc::make_mut(self.0.get_or_insert_with(|| Rc::new(Vec::new()))) } }
/// objects used as tables (one key per panel, per row): past this many keys a read finds its key's place through an
/// index kept beside the key list, not by walking every key, so reads cost the same however many keys there are
const KEY_INDEX_FROM: usize = 24;
thread_local! {
    // by the key list's address: the list itself (weak, so the address stays its own while the index lives) and places
    static KEY_INDEX: RefCell<std::collections::HashMap<usize, (std::rc::Weak<Vec<Rc<str>>>, std::collections::HashMap<Rc<str>, u32, KeyHash>), KeyHash>> = RefCell::new(Default::default());
    // reads of long lists not indexed yet, by address: a list read only a few times (a copy made for one change and
    // dropped) is walked, and only one read often enough to pay for its index gets one
    static KEY_PROBES: RefCell<std::collections::HashMap<usize, (std::rc::Weak<Vec<Rc<str>>>, u32), KeyHash>> = RefCell::new(Default::default());
}
#[inline(never)] fn key_index_drop(a: usize) { KEY_INDEX.with(|m| { m.borrow_mut().remove(&a); }); }
#[inline(never)]
fn key_index_pos(k: &Rc<Vec<Rc<str>>>, key: &str) -> Option<usize> {
    let a = Rc::as_ptr(k) as usize;
    KEY_INDEX.with(|m| {
        let mut m = m.borrow_mut();
        let fresh = match m.get(&a) { Some((w, ix)) => w.strong_count() > 0 && ix.len() == k.len(), None => false };
        if !fresh {
            // not indexed: walked until it has been read len/8 times (an index costs about that many walks to make)
            let walk = KEY_PROBES.with(|p| {
                let mut p = p.borrow_mut();
                let e = p.entry(a).or_insert_with(|| (Rc::downgrade(k), 0));
                if e.0.as_ptr() != Rc::as_ptr(k) || e.0.strong_count() == 0 { *e = (Rc::downgrade(k), 0); }
                e.1 += 1;
                if (e.1 as usize) * 8 < k.len() { if p.len() >= 4096 { p.retain(|_, (w, _)| w.strong_count() > 0); } true } else { p.remove(&a); false }
            });
            if walk { return k.iter().position(|x| &**x == key); }
            // (lists gone since: their entries go before the table grows)
            if m.len() >= 4096 { m.retain(|_, (w, _)| w.strong_count() > 0); }
            let mut ix: std::collections::HashMap<Rc<str>, u32, KeyHash> = Default::default(); ix.reserve(k.len());
            for (i, x) in k.iter().enumerate() { ix.entry(x.clone()).or_insert(i as u32); }
            m.insert(a, (Rc::downgrade(k), ix));
        }
        m.get(&a).and_then(|(_, ix)| ix.get(key)).map(|i| *i as usize)
    })
}
impl Keys {
    /// where key k is in the list
    #[inline]
    pub fn pos(&self, key: &str) -> Option<usize> {
        match &self.0 { Some(k) if k.len() >= KEY_INDEX_FROM => key_index_pos(k, key), Some(k) => k.iter().position(|x| &**x == key), None => None }
    }
}
impl Keys {
    #[inline] pub fn shared(k: &Rc<Vec<Rc<str>>>) -> Keys { Keys(Some(k.clone())) }
    #[inline] pub fn rc(&self) -> Option<&Rc<Vec<Rc<str>>>> { self.0.as_ref() }
    #[inline] pub fn same(&self, o: &Keys) -> bool { match (&self.0, &o.0) { (Some(a), Some(b)) => Rc::ptr_eq(a, b), (None, None) => true, _ => false } }
}
impl From<Vec<Rc<str>>> for Keys { fn from(v: Vec<Rc<str>>) -> Keys { Keys(Some(Rc::new(v))) } }

/// A JavaScript object: keys in insertion order (integer-like keys first, as JavaScript orders them), an optional
/// error class (an Error made by `new TypeError(...)` and friends).
#[derive(Default)]
pub struct Obj {
    pub keys: Keys, pub vals: Vec<V>,
    // the fields most objects never set, in a box made only when one is set: a plain object is two words smaller
    // to make and to free, and reads them from one shared empty set
    pub more: Option<Box<ObjMore>>,
}
#[derive(Default)]
pub struct ObjMore {
    pub class: Option<String>, pub proto: Option<Rc<Class>>,
    pub pobj: Option<V>,                 // its [[Prototype]] when given (Object.create, setPrototypeOf): V::Null for none
    pub class_of: Option<Rc<Class>>,     // this object is a class itself (class_value): callable, its prototype, statics
    pub proto_of: Option<Rc<Class>>,     // this object is a class's prototype object (proto_object): its methods read here
    pub integrity: u8,                   // 0 extensible, 1 not extensible, 2 sealed, 3 frozen (Object.preventExtensions/seal/freeze)
    pub getters: Vec<(String, V, V)>,    // accessor properties (defineProperty get/set): key, getter, setter
    pub enum_acc: Vec<(usize, String)>,  // accessors written in an object literal (enumerable): where among the keys, its name
}
struct NoMore(ObjMore);
// the shared empty set is only ever read, and holds no value that counts its holders
unsafe impl Sync for NoMore {}
static NO_MORE: NoMore = NoMore(ObjMore { integrity: 0, class: None, proto: None, pobj: None, class_of: None, proto_of: None, getters: Vec::new(), enum_acc: Vec::new() });
impl std::ops::Deref for Obj { type Target = ObjMore; #[inline] fn deref(&self) -> &ObjMore { match &self.more { Some(m) => m, None => &NO_MORE.0 } } }
impl std::ops::DerefMut for Obj { #[inline] fn deref_mut(&mut self) -> &mut ObjMore { self.more.get_or_insert_with(Default::default) } }
impl Obj {
    /// an object with none of the rarely set fields: a class, prototype, accessors
    #[inline] pub fn plain(&self) -> bool { self.more.is_none() }
    pub fn with_more(m: ObjMore) -> Obj { Obj { more: Some(Box::new(m)), ..Default::default() } }
}

const METHOD_MEMO_CAP: usize = 512;
/// what a class's instances read for a name among the classes' members (Class::member)
#[derive(Clone, Copy)]
pub enum ClassMember { Method(ProcFn), Get(ProcFn), SetOnly, Absent }
thread_local! {
    static MEMBER_SITES: RefCell<[(usize, usize, usize, ClassMember); 256]> = const { RefCell::new([(0, 0, 0, ClassMember::Absent); 256]) };
    static MEMBER_MEMO: RefCell<std::collections::HashMap<(usize, usize, usize), std::collections::HashMap<Box<str>, ClassMember, KeyHash>, KeyHash>> = RefCell::new(Default::default());
}
thread_local! {
    // per class (by its id's address): each name looked up, and the method it names there or on a base (None: none)
    static METHOD_MEMO: RefCell<std::collections::HashMap<(usize, usize, usize), std::collections::HashMap<Box<str>, Option<ProcFn>, KeyHash>, KeyHash>> = RefCell::new(Default::default());
}
/// a class of the model (biz:class): its constructor's parts and its methods, each a process taking `this` first
pub struct Class {
    pub id: &'static str, pub name: &'static str,
    pub extends: Option<&'static str>,          // a library base ("js.Error") the instance is made from
    pub parent: Option<fn() -> Rc<Class>>,      // a class of the model it extends
    pub super_args: Option<ProcFn>,             // the arguments the constructor hands its base (super(...))
    pub init: Option<ProcFn>,                   // sets the instance's fields (this, ...args)
    pub methods: &'static [(&'static str, ProcFn)],
    pub callable: bool,                         // may be called without new (a class compiled to a plain function)
    pub no_super: bool,                         // its constructor never calls its base's (a compiled class's own function)
    pub statics: &'static [(&'static str, ProcFn, bool)], // static methods; true: takes the class it was called on first
    pub static_init: Option<ProcFn>,            // its static fields and blocks (this: the class value), run when the class value is first made
}
impl Class {
    /// the method named k on this class or its bases; a class's answers are kept once looked up (a class never
    /// changes), up to METHOD_MEMO_CAP names a class
    pub fn method(&self, k: &str) -> Option<ProcFn> {
        if self.methods.len() < 8 && self.parent.is_none() { return self.methods.iter().find(|(m, _)| *m == k).map(|(_, f)| *f); }
        // (one id may name classes of two crates: the methods list and base tell them apart)
        let id = (self.id.as_ptr() as usize, self.methods.as_ptr() as usize, self.parent.map(|p| p as usize).unwrap_or(0));
        if let Some(f) = METHOD_MEMO.with(|m| m.borrow().get(&id).and_then(|t| t.get(k).copied())) { return f; }
        let f = self.method_walk(k);
        METHOD_MEMO.with(|m| { let mut m = m.borrow_mut(); let t = m.entry(id).or_default(); if t.len() < METHOD_MEMO_CAP { t.insert(k.into(), f); } });
        f
    }
    /// what reading k on an instance of this class finds among the classes' members, nearest class first: a method,
    /// a getter ("get k"), a setter alone (reads undefined) or nothing; kept once looked up, as method() keeps its answers
    pub fn member(&self, k: &str) -> ClassMember {
        let id = (self.id.as_ptr() as usize, self.methods.as_ptr() as usize, self.parent.map(|p| p as usize).unwrap_or(0));
        if let Some(a) = MEMBER_MEMO.with(|m| m.borrow().get(&id).and_then(|t| t.get(k).copied())) { return a; }
        let a = self.member_walk(k);
        MEMBER_MEMO.with(|m| { let mut m = m.borrow_mut(); let t = m.entry(id).or_default(); if t.len() < METHOD_MEMO_CAP { t.insert(k.into(), a); } });
        a
    }
    /// member() for a key written in the code (a 'static text, so its address names it): a small table by class and
    /// key address answers before the per-class map (Dockview's layout reads the same few getters on every view)
    #[inline]
    pub fn member_static(&self, k: &'static str) -> ClassMember {
        let (cid, kid) = (self.methods.as_ptr() as usize ^ (self.id.as_ptr() as usize).rotate_left(17), k.as_ptr() as usize);
        let slot = (((cid ^ kid.rotate_left(7)) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 56) as usize;
        if let Some(a) = MEMBER_SITES.with(|t| { let e = t.borrow()[slot]; if e.0 == cid && e.1 == kid && e.2 == k.len() { Some(e.3) } else { None } }) { return a; }
        let a = self.member(k);
        MEMBER_SITES.with(|t| t.borrow_mut()[slot] = (cid, kid, k.len(), a));
        a
    }
    fn member_walk(&self, k: &str) -> ClassMember {
        let mut set_only = false;
        for (m, f) in self.methods.iter() {
            if *m == k { return ClassMember::Method(*f); }
            if m.len() == k.len() + 4 && m.ends_with(k) { if m.starts_with("get ") { return ClassMember::Get(*f); } if m.starts_with("set ") { set_only = true; } }
        }
        if set_only { return ClassMember::SetOnly; }
        match self.parent { Some(p) => p().member_walk(k), None => ClassMember::Absent }
    }
    fn method_walk(&self, k: &str) -> Option<ProcFn> { self.methods.iter().find(|(m, _)| *m == k).map(|(_, f)| *f).or_else(|| self.parent.and_then(|p| p().method_walk(k))) }
    /// a member of the class's instances, nearest class first: a method, or an accessor (`get k` / `set k`, written as
    /// methods named so), as JavaScript's prototype chain finds it
    pub fn member_of(&self, k: &str) -> Option<Member> {
        let (g, st) = (format!("get {k}"), format!("set {k}"));
        for (m, f) in self.methods { if *m == k { return Some(Member::Method(*f)); } }
        let get = self.methods.iter().find(|(m, _)| *m == g).map(|(_, f)| *f);
        let set = self.methods.iter().find(|(m, _)| *m == st).map(|(_, f)| *f);
        if get.is_some() || set.is_some() { return Some(Member::Accessor(get, set)); }
        self.parent.and_then(|p| p().member_of(k))
    }
    /// a static member: a method (true: takes the class first) or an accessor (`static get k` / `static set k`)
    pub fn static_of(&self, k: &str) -> Option<(Option<(ProcFn, bool)>, Option<(ProcFn, bool)>, bool)> {
        if let Some((_, f, t)) = self.statics.iter().find(|(m, _, _)| *m == k) { return Some((Some((*f, *t)), None, false)); }
        let (g, st) = (format!("get {k}"), format!("set {k}"));
        let get = self.statics.iter().find(|(m, _, _)| *m == g).map(|(_, f, t)| (*f, *t));
        let set = self.statics.iter().find(|(m, _, _)| *m == st).map(|(_, f, t)| (*f, *t));
        if get.is_some() || set.is_some() { return Some((get, set, true)); }
        None
    }
    pub fn is_a(&self, id: &str) -> bool { self.id == id || self.parent.map(|p| p().is_a(id)).unwrap_or(false) }
    pub fn base(&self) -> Option<&'static str> { self.extends.or_else(|| self.parent.and_then(|p| p().base())) }
}
/// what a class's instances find under a key: a method, or an accessor's getter and setter (either may be missing)
#[derive(Clone, Copy)]
pub enum Member { Method(ProcFn), Accessor(Option<ProcFn>, Option<ProcFn>) }
/// a class static called on its class value: with the class first when it takes it
fn call_static(f: ProcFn, takes_this: bool, class: &V, args: &[V]) -> R { if takes_this { let mut a = vec![class.clone()]; a.extend(args.iter().cloned()); f(&[], &a) } else { f(&[], args) } }
/// new C(...args): the base made first (an Error's message from the arguments super gets), then the fields
/// the record type a class extending a record type makes its instances of (class X extends Record({...}))
pub fn class_record_type(c: &Rc<Class>) -> Option<Rc<crate::adapters::immutable::RecordType>> {
    let pid = c.base()?.strip_prefix("value:")?;
    let base = crate::model::process(pid)?.0(&[], &[]).ok()?;
    crate::adapters::immutable::record_type_of(&base).map(|rt| crate::adapters::immutable::class_record_type(c, &rt))
}
pub fn class_new(c: Rc<Class>, args: &[V]) -> R {
    // a class extending a value of the model: a record type makes the instance (a record of its type)
    if let Some(pid) = c.base().and_then(|b| b.strip_prefix("value:")) {
        let base = match crate::model::process(pid) { Some((f, _)) => f(&[], &[])?, None => V::Undef };
        if let Some(rt) = crate::adapters::immutable::record_type_of(&base) { return crate::adapters::immutable::new_record(&crate::adapters::immutable::class_record_type(&c, &rt), &arg(args, 0)); }
        return Err(type_error(&format!("Class extends value {} is not a constructor or null", to_str(&base).unwrap_or_default())));
    }
    let mut o = Obj::default();
    o.proto = Some(c.clone());
    let this = V::Obj(Rc::new(Marked::new(o)));
    // a constructor that returns an object (a class compiled to a plain function: return emptyList()) answers new with it
    match construct(&c, &this, args)? { Some(made) => Ok(made), None => Ok(this) }
}
fn is_object(v: &V) -> bool { matches!(v, V::Obj(_) | V::Arr(_) | V::Func(_)) || (matches!(v, V::Host(_)) && !crate::adapters::js::is_bigint(v) && !crate::adapters::js::is_symbol(v)) }
fn construct(c: &Rc<Class>, this: &V, args: &[V]) -> Result<Option<V>, V> {
    let sup = match c.super_args { Some(f) => spread(&f(&[], args)?), None => args.to_vec() };
    if let Some(p) = c.parent { if c.init.is_none() { return construct(&p(), this, &sup); } if !c.no_super { let _ = construct(&p(), this, &sup)?; } }
    else if let Some(b) = c.extends {
        if let Some(cls) = b.strip_prefix("js.") { if crate::adapters::js::ERROR_CLASSES.contains(&cls) {
            if let V::Obj(o) = this { let mut o = o.borrow_mut(); o.class = Some(cls.to_string()); if let Some(m) = sup.first() { if !matches!(m, V::Undef) { let t = to_str(m)?; o.set("message", s(&t)); } } }
        } }
    }
    if let Some(f) = c.init { let mut a = vec![this.clone()]; a.extend(args.iter().cloned()); let r = f(&[], &a)?; if is_object(&r) { return Ok(Some(r)); } }
    Ok(None)
}
/// super.name(...args) in a method of class home: the method found from home's base (the class it extends), run on
/// this same object; a base that has no such method is JavaScript's TypeError
pub fn super_call(home: Rc<Class>, this: &V, name: &V, args: &[V]) -> R {
    let key = to_str(name)?;
    match home.parent.and_then(|p| p().method(&key)) {
        Some(f) => { let mut a = Vec::with_capacity(args.len() + 1); a.push(this.clone()); a.extend(args.iter().cloned()); f(&[], &a) }
        None => Err(type_error(&format!("(intermediate value).{} is not a function", key))),
    }
}
/// super_call from an arrow inside the method: the method's own super (via) isn't needed, home and this name the base
pub fn super_call_via(home: Rc<Class>, this: &V, name: &V, args: &[V], _via: &V) -> R { super_call(home, this, name, args) }
pub fn is_instance(v: &V, id: &str) -> bool {
    if let V::Obj(o) = v { if o.borrow().proto.as_ref().map(|c| c.is_a(id)).unwrap_or(false) { return true; } }
    match crate::model::class(id) { Some(c) => in_chain(v, &proto_object(&c)), None => false }
}
impl Obj {
    /// the object's own enumerable keys in order: its plain keys with the literal's accessors where they were defined
    pub fn enum_keys(&self) -> Vec<(Rc<str>, bool)> {
        let mut out: Vec<(Rc<str>, bool)> = Vec::with_capacity(self.keys.len() + self.enum_acc.len());
        let mut acc = self.enum_acc.iter().peekable();
        for (i, k) in self.keys.iter().enumerate() {
            while let Some((at, name)) = acc.peek() { if *at <= i { out.push((Rc::from(name.as_str()), true)); acc.next(); } else { break; } }
            out.push((k.clone(), false));
        }
        for (_, name) in acc { out.push((Rc::from(name.as_str()), true)); }
        out
    }
    #[inline]
    pub fn get(&self, k: &str) -> Option<V> { self.keys.pos(k).map(|i| self.vals[i].clone()) }
    pub fn set(&mut self, k: &str, v: V) {
        if let Some(i) = self.keys.pos(k) { self.vals[i] = v; return; }
        self.add(key_text(k), v);
    }
    /// set with a key already shared (copying keys from another object makes no new text)
    #[inline]
    pub fn set_key(&mut self, k: &Rc<str>, v: V) {
        if let Some(i) = self.keys.pos(k) { self.vals[i] = v; return; }
        self.add(k.clone(), v);
    }
    fn add(&mut self, k: Rc<str>, v: V) {
        if is_index_key(&k) {
            let n: u64 = k.parse().unwrap();
            let at = self.keys.iter().position(|x| !is_index_key(x) || x.parse::<u64>().unwrap() > n).unwrap_or(self.keys.len());
            self.keys.insert(at, k); self.vals.insert(at, v);
        } else {
            // objects that gain the same keys in the same order share one key list (a shape), so a read of a key
            // written in the code finds its place once per shape (shape_slot), not by a walk of each object's keys
            if self.vals.capacity() == 0 { self.vals.reserve(4); }
            match shape_next(&self.keys, &k) {
                Some(next) => self.keys = Keys(Some(next)),
                // objects grow to 4 keys at once, not one by one (most objects the code makes hold a few keys)
                None => {
                    if self.keys.capacity() == 0 { self.keys.reserve(4); }
                    // a long table gaining one key: its index gains the one place (not made again from every key)
                    let held = match &self.keys.0 { Some(r) if r.len() >= KEY_INDEX_FROM && Rc::strong_count(r) == 1 => { let a = Rc::as_ptr(r) as usize; KEY_INDEX.with(|m| m.borrow_mut().remove(&a)).filter(|(_, ix)| ix.len() == r.len()).map(|e| (a, e)) } _ => None };
                    self.keys.push(k.clone());
                    if let (Some((a, (w, mut ix))), Some(r)) = (held, &self.keys.0) { if Rc::as_ptr(r) as usize == a { ix.entry(k).or_insert((r.len() - 1) as u32); KEY_INDEX.with(|m| m.borrow_mut().insert(a, (w, ix))); } }
                }
            }
            self.vals.push(v);
        }
    }
    /// delete o[k]: the key leaves; set again later, it goes to the end (or its index place), as in JavaScript
    pub fn remove(&mut self, k: &str) -> bool { match self.keys.iter().position(|x| &**x == k) { Some(i) => { self.keys.remove(i); self.vals.remove(i); if let Some(m) = self.more.as_mut() { for a in m.enum_acc.iter_mut() { if a.0 > i { a.0 -= 1; } } } true } None => false } }
}
/// a property key's text, shared: the same short key ("value", "done", "errors") is one text for the whole run, so
/// making an object with known keys makes no new text
pub fn key_text(k: &str) -> Rc<str> {
    if k.len() > 40 { return Rc::from(k); }
    thread_local! { static KEYS: RefCell<std::collections::HashMap<Box<str>, Rc<str>, KeyHash>> = RefCell::new(Default::default()); }
    KEYS.with(|m| {
        if let Some(r) = m.borrow().get(k) { return r.clone(); }
        let r: Rc<str> = Rc::from(k);
        let mut m = m.borrow_mut();
        if m.len() < 8192 { m.insert(Box::from(k), r.clone()); }
        r
    })
}
/// shapes: a key list the shape table made, reached from the empty list by adding keys one at a time; (the list,
/// the key added) answers the list with that key after it. A list is only ever shared, never written in place (an
/// object that changes its keys otherwise copies it first), and the table holds every list and key it names, so an
/// address there is never reused. Objects past SHAPE_KEYS_MAX keys, and every object once the table holds
/// SHAPES_MAX lists, keep lists of their own.
const SHAPE_KEYS_MAX: usize = 64;
const SHAPES_MAX: usize = 1 << 16;
type KeyList = Rc<Vec<Rc<str>>>;
thread_local! {
    static SHAPES: RefCell<(std::collections::HashMap<(usize, usize), (Option<KeyList>, Rc<str>, KeyList), KeyHash>, std::collections::HashSet<usize, KeyHash>)> = RefCell::new(Default::default());
}
fn shape_next(keys: &Keys, k: &Rc<str>) -> Option<KeyList> {
    let parent = keys.0.as_ref().filter(|p| !p.is_empty());
    let n = parent.map_or(0, |p| p.len());
    if n >= SHAPE_KEYS_MAX { return None; }
    let pp = parent.map_or(0, |p| Rc::as_ptr(p) as usize);
    SHAPES.with(|t| {
        let mut t = t.borrow_mut();
        if pp != 0 && !t.1.contains(&pp) { return None; }
        let at = (pp, Rc::as_ptr(k) as *const u8 as usize);
        if let Some((_, _, next)) = t.0.get(&at) { return Some(next.clone()); }
        if t.0.len() >= SHAPES_MAX { return None; }
        let mut v: Vec<Rc<str>> = Vec::with_capacity(n + 1);
        if let Some(p) = parent { v.extend(p.iter().cloned()); }
        v.push(k.clone());
        let next = Rc::new(v);
        t.1.insert(Rc::as_ptr(&next) as usize);
        t.0.insert(at, (parent.cloned(), k.clone(), next.clone()));
        Some(next)
    })
}
/// FxHash (rustc's own): fast on short keys; the runtime's maps hash small texts and addresses, never untrusted input
/// that could collide on purpose
#[derive(Default, Clone, Copy)]
pub struct KeyHash;
impl std::hash::BuildHasher for KeyHash { type Hasher = FxHasher; fn build_hasher(&self) -> FxHasher { FxHasher(0) } }
pub struct FxHasher(u64);
impl std::hash::Hasher for FxHasher {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, bytes: &[u8]) {
        let mut b = bytes;
        while b.len() >= 8 { self.add(u64::from_le_bytes(b[..8].try_into().unwrap())); b = &b[8..]; }
        if b.len() >= 4 { self.add(u32::from_le_bytes(b[..4].try_into().unwrap()) as u64); b = &b[4..]; }
        for &x in b { self.add(x as u64); }
    }
    fn write_u8(&mut self, i: u8) { self.add(i as u64) }
    fn write_u32(&mut self, i: u32) { self.add(i as u64) }
    fn write_u64(&mut self, i: u64) { self.add(i) }
    fn write_usize(&mut self, i: usize) { self.add(i as u64) }
}
impl FxHasher { #[inline] fn add(&mut self, w: u64) { self.0 = (self.0.rotate_left(5) ^ w).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95); } }
/// an array index key ("0" .. "4294967294"): JavaScript lists these first, in number order, before the other keys
fn is_index_key(k: &str) -> bool { !k.is_empty() && k.len() <= 10 && k.bytes().all(|b| b.is_ascii_digit()) && (k == "0" || !k.starts_with('0')) && k.parse::<u64>().map(|n| n < 4294967295).unwrap_or(false) }

pub enum Func {
    // pid: an exported process, traced when called; method: takes `this` first; skip_unless: the process answers
    // undefined at once when its first argument is a collection without this key (its own first test), so a call with
    // such an argument is answered undefined without entering it
    Proc { f: ProcFn, bound: Vec<V>, name: String, pid: Option<String>, method: bool, skip_unless: Option<Rc<[V]>>, typed: Option<(u32, usize)> },
    Host(u32),            // a function the host handed in (a callback), called back through the bridge
    Builtin(String),      // a built-in method read as a value (xs.map): its kind is "function"
    Native(Rc<dyn Fn(&[V]) -> R>),
}

/// A value an adapter owns (an immutable List, a Map ...): only ports look inside.
pub trait Host {
    fn kind(&self) -> &'static str;
    fn as_any(&self) -> &dyn std::any::Any;
    /// the data-library collection this host is (one call, where as_any + downcast takes two)
    #[inline] fn imm(&self) -> Option<&crate::adapters::immutable::Coll> { None }
    /// every value it holds, for the cycle collector (collect_cycles); a host that gives none has its values counted
    /// as held from outside, so nothing is ever freed through it
    fn trace(&self, _f: &mut dyn FnMut(&V)) {}
    /// drop every value it holds: only called on a value nothing outside can reach any more
    fn clear(&self) {}
    /// references to this value that the adapter's own tables hold only to find it again (a page's element handles):
    /// they don't keep it alive, so the collector doesn't count them as outside holders
    fn registry_refs(&self) -> isize { 0 }
    /// values that live and die together (the elements of one removed tree: any of them held keeps all): a key for
    /// the group and how many values it has now; when the collection sees fewer, the group lives
    fn group(&self) -> Option<(usize, usize)> { None }
}

#[derive(Clone)]
pub enum V { Undef, Null, Bool(bool), Num(f64), Str(Rc<str>), Arr(Rc<Marked<Vec<V>>>), Obj(Rc<Marked<Obj>>), Func(Rc<Func>), Host(Rc<dyn Host>) }
/// The cell of every list, record, JS Map/Set and captured variable. Its only way to write is borrow_mut, which counts
/// the write when the container is held (a value a kept answer depends on, marked by the walk that read it). Code that
/// would change a container any other way doesn't compile, so no write is missed, and the walk need not run again
/// while the count stands still.
pub struct Marked<T> { cell: RefCell<T>, held: std::cell::Cell<bool>, noted: std::cell::Cell<bool>, gc_old: std::cell::Cell<u16>, gc_ix: std::cell::Cell<u32> }
thread_local! { static HELD_WRITES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }
/// how many writes to held containers so far (a change means a kept answer's held values may differ)
pub fn held_writes() -> u64 { HELD_WRITES.with(|c| c.get()) }
impl<T> Marked<T> {
    pub const fn new(v: T) -> Self { Marked { cell: RefCell::new(v), held: std::cell::Cell::new(false), noted: std::cell::Cell::new(false), gc_old: std::cell::Cell::new(0), gc_ix: std::cell::Cell::new(0) } }
    /// noted for the cycle collector already (in its list until a collection drops it): true the first time it is asked
    #[inline] fn note_once(&self) -> bool { !self.noted.replace(true) }
    #[inline] pub fn borrow(&self) -> std::cell::Ref<'_, T> { self.cell.borrow() }
    #[inline] pub fn try_borrow(&self) -> Result<std::cell::Ref<'_, T>, std::cell::BorrowError> { self.cell.try_borrow() }
    #[inline] pub fn borrow_mut(&self) -> std::cell::RefMut<'_, T> { self.wrote(); self.cell.borrow_mut() }
    #[inline] pub fn try_borrow_mut(&self) -> Result<std::cell::RefMut<'_, T>, std::cell::BorrowMutError> { self.wrote(); self.cell.try_borrow_mut() }
    #[inline] pub fn replace(&self, v: T) -> T { std::mem::replace(&mut *self.borrow_mut(), v) }
    #[inline] pub fn take(&self) -> T where T: Default { std::mem::take(&mut *self.borrow_mut()) }
    #[inline] fn wrote(&self) { GC_WRITES.with(|c| c.set(c.get() + 1)); if self.held.get() { HELD_WRITES.with(|c| c.set(c.get() + 1)); } }
    /// a kept answer depends on this container from now on: its writes are counted
    #[inline] pub fn hold(&self) { self.held.set(true); }
}
impl<T: Default> Default for Marked<T> { fn default() -> Self { Marked::new(T::default()) } }

/// Slots for keys written in the code (the writer's keySlots rule): every text the program reads a map by gets a small
/// number the first time its place runs. An immutable map then keeps, made on its first read by slot, which slots it
/// holds and their values (adapters::immutable::Prep), so a read by a written key is a bit test and an index.
/// 255: no slot left (the read then takes the general way).
pub fn key_slot(k: &str) -> u8 {
    KEY_SLOTS.with(|m| { let mut m = m.borrow_mut(); if let Some(i) = m.get(k) { return *i; } if m.len() >= 127 { return 255; } let i = m.len() as u8; m.insert(Box::from(k), i); i })
}
/// (the slot of a key text, how many slots exist now)
#[inline]
pub fn slot_of_text(k: &str) -> Option<u8> { KEY_SLOTS.with(|m| m.borrow().get(k).copied()) }
#[inline]
pub fn slots_known() -> u8 { KEY_SLOTS.with(|m| m.borrow().len() as u8) }
thread_local! { static KEY_SLOTS: RefCell<std::collections::HashMap<Box<str>, u8, KeyHash>> = RefCell::new(Default::default()); }
#[macro_export]
macro_rules! slot { ($t:literal) => {{ thread_local! { static S: u8 = $crate::rt::key_slot($t); } S.with(|v| *v) }} }
/// a lookup by name (a host's ao_call, run_lines, the generated tests' call_process): the first expression with the
/// runtime's "by-name" feature, else the second, so an app that calls only the typed API keeps no table of every process
#[cfg(feature = "by-name")]
#[macro_export]
macro_rules! by_name { ($on:expr, $off:expr) => { $on } }
#[cfg(not(feature = "by-name"))]
#[macro_export]
macro_rules! by_name { ($on:expr, $off:expr) => { $off } }

/// a constant text value, made once per place in the written code (the writer's constant-text pattern)
#[macro_export]
macro_rules! lit { ($t:literal) => {{ thread_local! { static L: $crate::rt::V = $crate::rt::s_shared($t); } L.with(|v| v.clone()) }} }
/// a place in the code that keeps one answer per thread (a method site's last class):
/// a plain static (its key and a number taken on first use) and one table per thread, so every site shares the same
/// out-of-line first-use code instead of a thread_local! of its own (each of those is its own lazy-init and
/// destructor copy: ~9,000 in Dockview, ~3 MB). After first use a read is one load, one compare and one table slot.
pub struct SiteKey { pub key: &'static str, at: std::sync::atomic::AtomicU32 }
impl SiteKey { pub const fn new(key: &'static str) -> SiteKey { SiteKey { key, at: std::sync::atomic::AtomicU32::new(0) } } }
thread_local! {
    // slot i: site i's MethodSite, boxed so a site's address stays put while the
    // table grows (a call through one site can make another)
    static METHOD_TABLE: std::cell::UnsafeCell<Vec<Option<Box<MethodSite>>>> = const { std::cell::UnsafeCell::new(Vec::new()) };
}
static SITE_NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
#[cold]
#[inline(never)]
fn site_index(k: &SiteKey) -> usize {
    let i = k.at.load(std::sync::atomic::Ordering::Relaxed);
    if i != 0 { return (i - 1) as usize; }
    let n = SITE_NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    match k.at.compare_exchange(0, n, std::sync::atomic::Ordering::Relaxed, std::sync::atomic::Ordering::Relaxed) { Ok(_) => (n - 1) as usize, Err(had) => (had - 1) as usize }
}
#[inline]
pub fn method_site(k: &'static SiteKey) -> &'static MethodSite {
    let i = k.at.load(std::sync::atomic::Ordering::Relaxed) as usize;
    if i != 0 {
        if let Some(p) = METHOD_TABLE.with(|t| unsafe { (&*t.get()).get(i - 1).and_then(|b| b.as_deref()).map(|s| s as *const MethodSite) }) { return unsafe { &*p }; }
    }
    method_site_slow(k)
}
#[cold]
#[inline(never)]
fn method_site_slow(k: &'static SiteKey) -> &'static MethodSite {
    let i = site_index(k);
    METHOD_TABLE.with(|t| {
        let t = unsafe { &mut *t.get() };
        if t.len() <= i { t.resize_with(i + 1, || None); }
        // (a box is never taken out or replaced while the thread lives, so its address outlives every call made
        // through it on this thread)
        let s: *const MethodSite = &**t[i].get_or_insert_with(|| Box::new(MethodSite::new(k.key)));
        unsafe { &*s }
    })
}
pub fn s(x: &str) -> V { V::Str(Rc::from(pair_lone(x).as_ref())) }
/// a text as the shared copy of it (key_text): texts in the code and keys read from data are then one text, so
/// comparing them is comparing addresses
pub fn s_shared(x: &str) -> V { V::Str(key_text(&pair_lone(x))) }
#[inline]
pub fn n(x: f64) -> V { V::Num(x) }
#[inline]
pub fn arr(xs: Vec<V>) -> V { V::Arr(Rc::new(Marked::new(xs))) }
/// an object literal the writer spelled out: its keys are texts in the code ('static), each found by its place
pub fn obj_lit(kv: Vec<(&'static str, V)>) -> V {
    // (first key's address, last key's address, count, the key list): a plain table, each list kept alive by one
    // count it holds (as shape_slot's)
    thread_local! { static SITES: std::cell::UnsafeCell<[(usize, usize, usize, *const Vec<Rc<str>>); 256]> = const { std::cell::UnsafeCell::new([(0, 0, 0, std::ptr::null()); 256]) }; }
    let (p0, pl) = match (kv.first(), kv.last()) { (Some(a), Some(b)) => (a.0.as_ptr() as usize, b.0.as_ptr() as usize), _ => (0, 0) };
    let distinct = || { for i in 0..kv.len() { for j in 0..i { if kv[i].0 == kv[j].0 { return false; } } } kv.iter().all(|(k, _)| !is_index_key(k)) };
    let at = ((p0 >> 3) ^ (pl >> 5) ^ kv.len()) & 255;
    let held = SITES.with(|t| { let slot = unsafe { &(*t.get())[at] }; if slot.0 == p0 && slot.1 == pl && slot.2 == kv.len() && !slot.3.is_null() { Some(slot.3) } else { None } });
    let ks = match held {
        Some(p) if unsafe { &*p }.iter().zip(&kv).all(|(a, b)| std::ptr::eq(a.as_ptr(), b.0.as_ptr()) || &**a == b.0) => Some(unsafe { Rc::increment_strong_count(p); Rc::from_raw(p) }),
        _ if !distinct() => None,
        _ => {
            let k = Rc::new(kv.iter().map(|(k, _)| lit_key(k)).collect::<Vec<_>>());
            let p = Rc::into_raw(k.clone());
            let old = SITES.with(|t| { let slot = unsafe { &mut (*t.get())[at] }; std::mem::replace(slot, (p0, pl, kv.len(), p)).3 });
            if !old.is_null() { unsafe { Rc::decrement_strong_count(old); } }
            Some(k)
        }
    };
    let mut o = Obj::default();
    match ks {
        Some(k) => { o.keys = Keys::shared(&k); o.vals = kv.into_iter().map(|(_, v)| v).collect(); }
        None => { o.keys.reserve_exact(kv.len()); o.vals.reserve_exact(kv.len()); for (k, v) in kv { o.set_key(&lit_key(k), v); } }
    }
    V::Obj(Rc::new(Marked::new(o)))
}
/// a key text written in the code, shared: a 'static text keeps its place and its bytes, so its place finds it (a
/// small table by place; a miss asks key_text, which shares by bytes)
pub fn lit_key(k: &'static str) -> Rc<str> {
    thread_local! { static AT: RefCell<Vec<(usize, usize, Option<Rc<str>>)>> = RefCell::new(vec![(0, 0, None); 512]); }
    let p = k.as_ptr() as usize;
    AT.with(|at| {
        let mut at = at.borrow_mut();
        // two places per text: two texts whose places fall on one entry would otherwise push each other out on every use
        let i = ((p >> 3) ^ k.len()) & 511; let j = (i ^ ((p >> 12) | 1)) & 511;
        for n in [i, j] { let slot = &at[n]; if slot.0 == p && slot.1 == k.len() { if let Some(r) = &slot.2 { return r.clone(); } } }
        let r = key_text(k);
        let n = if at[i].2.is_none() { i } else if at[j].2.is_none() { j } else { i };
        if n == i && at[i].2.is_some() { at[j] = std::mem::replace(&mut at[i], (0, 0, None)); }
        at[n] = (p, k.len(), Some(r.clone())); r
    })
}
pub fn obj(kv: Vec<(&str, V)>) -> V { let mut o = Obj::default(); o.keys.reserve_exact(kv.len()); o.vals.reserve_exact(kv.len()); for (k, v) in kv { o.set(k, v); } V::Obj(Rc::new(Marked::new(o))) }
pub fn proc_value(f: ProcFn, bound: Vec<V>, name: &str) -> V { tracked_func(Rc::new(Func::Proc { f, bound, name: name.to_string(), pid: None, method: false, skip_unless: None, typed: None })) }
pub fn method_value(f: ProcFn, bound: Vec<V>, name: &str) -> V { tracked_func(Rc::new(Func::Proc { f, bound, name: name.to_string(), pid: None, method: true, skip_unless: None, typed: None })) }
/// an ES5 constructor function (F.prototype.m = ...; new F()): a method value with its own prototype object, whose
/// constructor is F
pub fn ctor_value(f: ProcFn, bound: Vec<V>, name: &str) -> V {
    let v = method_value(f, bound, name);
    let mut o = Obj::default(); o.pobj = Some(object_proto()); let p = V::Obj(Rc::new(Marked::new(o)));
    let _ = put(&p, &s("constructor"), v.clone());
    let _ = put(&v, &s("prototype"), p);
    v
}
pub fn export_value(f: ProcFn, name: &str, pid: &str) -> V { tracked_func(Rc::new(Func::Proc { f, bound: vec![], name: name.to_string(), pid: Some(pid.to_string()), method: false, skip_unless: None, typed: None })) }
/// an exported process whose first test answers undefined when its first argument lacks every one of `keys` (written by the
/// writer's guard rule, Func::Proc skip_unless)
pub fn export_value_if(f: ProcFn, name: &str, pid: &str, keys: &[V]) -> V { tracked_func(Rc::new(Func::Proc { f, bound: vec![], name: name.to_string(), pid: Some(pid.to_string()), method: false, skip_unless: Some(keys.into()), typed: None })) }
pub fn proc_value_if(f: ProcFn, bound: Vec<V>, name: &str, keys: &[V]) -> V { tracked_func(Rc::new(Func::Proc { f, bound, name: name.to_string(), pid: None, method: false, skip_unless: Some(keys.into()), typed: None })) }
/// a typed record's key order with `add` set after it (a key it has keeps its place): the same (order, add) answers the
/// same shared list, so records made at one site share theirs
/// (a copy that sets only keys its base already has shares the base's order: tested here, in the caller)
#[inline]
pub fn order_add(o: &Rc<[u16]>, add: &[u16]) -> Rc<[u16]> {
    if add.iter().all(|c| o.contains(c)) { o.clone() } else { order_grow(o, add) }
}
#[inline(never)]
fn order_grow(o: &Rc<[u16]>, add: &[u16]) -> Rc<[u16]> {
    thread_local! { static AT: RefCell<Vec<Option<(Rc<[u16]>, Vec<u16>, Rc<[u16]>)>>> = RefCell::new(vec![None; 256]); }
    let h = ((Rc::as_ptr(o) as *const u16 as usize >> 3) ^ add.iter().fold(0usize, |h, c| h.wrapping_mul(31) ^ *c as usize)) & 255;
    AT.with(|t| {
        let mut t = t.borrow_mut();
        if let Some((a, b, r)) = &t[h] { if Rc::ptr_eq(a, o) && b.as_slice() == add { return r.clone(); } }
        let mut v: Vec<u16> = o.to_vec();
        for c in add { if !v.contains(c) { v.push(*c); } }
        let r: Rc<[u16]> = order_shared(v);
        t[h] = Some((o.clone(), add.to_vec(), r.clone()));
        r
    })
}
/// a key order as the one shared list for it
pub fn order_shared(v: Vec<u16>) -> Rc<[u16]> {
    thread_local! { static ALL: RefCell<std::collections::HashMap<Vec<u16>, Rc<[u16]>, KeyHash>> = RefCell::new(Default::default()); }
    ALL.with(|m| { let mut m = m.borrow_mut(); if let Some(r) = m.get(&v) { return r.clone(); } let r: Rc<[u16]> = v.clone().into(); if m.len() < 4096 { m.insert(v, r.clone()); } r })
}
/// a plain object of these keys and values, in this order (keys given once each)
/// a plain object whose key list is shared with others of its shape
pub fn obj_shared(keys: &Rc<Vec<Rc<str>>>, vals: Vec<V>) -> V { let mut o = Obj::default(); o.keys = Keys::shared(keys); o.vals = vals; V::Obj(Rc::new(Marked::new(o))) }
pub fn obj_of(kv: Vec<(Rc<str>, V)>) -> V {
    let mut o = Obj::default(); let (ks, vs): (Vec<Rc<str>>, Vec<V>) = kv.into_iter().unzip(); o.keys = ks.into(); o.vals = vs;
    V::Obj(Rc::new(Marked::new(o)))
}
/// a function value that also has a typed entry (the writer's typed regions, typed.mjs): `sig` names the entry's Rust
/// signature, `entry` is the entry itself as an address. A call site of that signature calls the entry straight
/// (typed_entry); any other call takes the general entry `f`.
pub fn with_typed(v: V, sig: u32, entry: usize) -> V {
    match &v {
        V::Func(f) => match &**f {
            Func::Proc { f, bound, name, pid, method, skip_unless, .. } => tracked_func(Rc::new(Func::Proc { f: *f, bound: bound.clone(), name: name.clone(), pid: pid.clone(), method: *method, skip_unless: skip_unless.clone(), typed: Some((sig, entry)) })),
            _ => v.clone(),
        },
        _ => v,
    }
}
/// the typed entry of a function value for signature `sig`, with the values it holds: none while calls are traced or
/// for any other function (a host callback, another signature), which then goes through its general entry
#[inline]
pub fn typed_entry(v: &V, sig: u32) -> Option<(usize, &[V])> {
    if let V::Func(f) = v { if let Func::Proc { typed: Some((s, e)), bound, method: false, .. } = &**f { if *s == sig && !tracing() { return Some((*e, bound.as_slice())); } } }
    None
}
/// the empty key order of a typed record (typed-records.mjs), shared
pub fn order_empty() -> Rc<[u16]> { thread_local! { static E: Rc<[u16]> = Rc::from(Vec::new()); } E.with(|e| e.clone()) }
/// a typed record's view (the plain object it answers as) and the record, so reading the view back as that record
/// gives the record itself (no new record made of it): by the view object's address, checked on the way out (the
/// object still the same one, its key list the same, the record still alive)
type Back = Option<(std::rc::Weak<Marked<Obj>>, usize, std::rc::Weak<dyn std::any::Any>)>;
thread_local! { static BACK: RefCell<Vec<Back>> = RefCell::new(vec![None; 1024]); }
#[inline] fn back_slot(o: &Rc<Marked<Obj>>) -> usize { (Rc::as_ptr(o) as usize >> 4) & 1023 }
pub fn view_back_put<T: 'static>(view: &V, rec: Rc<T>) {
    let V::Obj(o) = view else { return };
    let keys = o.try_borrow().ok().and_then(|b| b.keys.rc().map(|k| Rc::as_ptr(k) as usize)).unwrap_or(0);
    let any: Rc<dyn std::any::Any> = rec;
    BACK.with(|b| b.borrow_mut()[back_slot(o)] = Some((Rc::downgrade(o), keys, Rc::downgrade(&any))));
}
pub fn view_back_get<T: 'static>(view: &V) -> Option<Rc<T>> {
    let V::Obj(o) = view else { return None };
    BACK.with(|b| {
        let b = b.borrow();
        let (wo, keys, wr) = b[back_slot(o)].as_ref()?;
        if !std::ptr::eq(wo.as_ptr(), Rc::as_ptr(o)) || wo.strong_count() == 0 { return None; }
        let now = o.try_borrow().ok()?.keys.rc().map(|k| Rc::as_ptr(k) as usize).unwrap_or(0);
        if now != *keys { return None; }
        wr.upgrade()?.downcast::<T>().ok()
    })
}
/// a test build's run-time counts of typed regions (written only with AO_RUST_TYPED_COUNT=1): per process or record,
/// typed and general entries, conversions each way, typed sites entered or passed by
pub fn typed_count(kind: &'static str, key: &'static str) {
    TYPED_COUNTS.with(|c| *c.borrow_mut().entry((key, kind)).or_insert(0) += 1);
}
thread_local! { static TYPED_COUNTS: RefCell<std::collections::BTreeMap<(&'static str, &'static str), u64>> = RefCell::new(Default::default()); }
/// the counts so far as JSON {key: {kind: n}}, and cleared
pub fn typed_counts() -> String {
    TYPED_COUNTS.with(|c| {
        let mut c = c.borrow_mut();
        let mut out = String::from("{"); let mut last: Option<&str> = None;
        for ((k, kind), n) in c.iter() {
            if last != Some(*k) { if last.is_some() { out.push_str("},"); } out.push_str(&format!("{:?}:{{", k)); last = Some(k); } else { out.push(','); }
            out.push_str(&format!("{:?}:{}", kind, n));
        }
        if last.is_some() { out.push('}'); }
        out.push('}'); c.clear(); out
    })
}
/// A loop that calls function values with one first argument it never changes (a register's handlers, each given the
/// schema): what that argument holds, its key slots, is worked out once before the loop, so each handler's "none of my
/// keys" test is one mask (skips answers as typed_skips does; anything the slots can't answer asks typed_skips)
pub struct SkipFirst<'a> { first: &'a V, held: Option<(u128, u8)> }
impl<'a> SkipFirst<'a> {
    pub fn of(first: &'a V) -> SkipFirst<'a> {
        let held = (|| {
            if !matches!(first, V::Host(_)) || tracing() || reads_tracked() || crate::adapters::immutable::reads_active_any() { return None; }
            let c = crate::adapters::immutable::coll_ready(first)?;
            if c.kind == crate::adapters::immutable::Kind::Record { return None; }
            crate::adapters::immutable::held_and_known(c)
        })();
        SkipFirst { first, held }
    }
    #[inline]
    pub fn skips(&self, v: &V) -> bool {
        let V::Func(f) = v else { return false };
        let Func::Proc { skip_unless: Some(keys), .. } = &**f else { return false };
        if let Some((held, known)) = self.held { let (bits, top) = skip_set(keys); if top < known { return held & bits == 0; } }
        skips(keys, std::slice::from_ref(self.first))
    }
}
/// A list of function values walked inside a closed copy (variants.mjs listPlans), worked out once per list: each
/// item with its typed entry in the copy's table and its skip keys' slots. Kept while the list is the same object and
/// no held container has been written since (the list is held, so a write to it counts); the analysis proves the
/// copy's lists of handlers are not written after they are made, so a walk never sees its list change under it.
pub struct PlanItem { pub v: V, e: usize, bits: Option<(u128, u8)> }
impl PlanItem {
    /// the item's typed entry (as typed_entry_in answers it) and its bound values
    #[inline] pub fn entry(&self) -> Option<(usize, &[V])> {
        if self.e == 0 || tracing() { return None; }
        if let V::Func(f) = &self.v { if let Func::Proc { bound, .. } = &**f { return Some((self.e, bound.as_slice())); } }
        None
    }
}
type PlanSlot = (usize, u32, u64, std::rc::Weak<Marked<Vec<V>>>, Option<Rc<[PlanItem]>>);
thread_local! { static LIST_PLANS: RefCell<Vec<PlanSlot>> = RefCell::new(Vec::new()); }
pub fn list_plan(list: &V, table: &[(usize, u32, usize)], sig: u32) -> Option<Rc<[PlanItem]>> {
    let V::Arr(xs) = list else { return None };
    if tracing() { return None; }
    let (at, w) = (Rc::as_ptr(xs) as usize, held_writes());
    let hit = LIST_PLANS.with(|p| p.borrow().iter().find(|s| s.0 == at && s.1 == sig && s.2 == w && s.3.strong_count() > 0 && std::ptr::eq(s.3.as_ptr(), Rc::as_ptr(xs))).and_then(|s| s.4.clone()));
    if hit.is_some() { return hit; }
    xs.hold();
    let items: Vec<PlanItem> = xs.borrow().iter().map(|v| {
        let e = typed_entry_in(table, v, sig).map_or(0, |(e, _)| e);
        let bits = if let V::Func(f) = v { if let Func::Proc { skip_unless: Some(keys), .. } = &**f { Some(skip_set(keys)) } else { None } } else { None };
        PlanItem { v: v.clone(), e, bits }
    }).collect();
    let items: Rc<[PlanItem]> = Rc::from(items);
    let w = held_writes();
    LIST_PLANS.with(|p| { let mut p = p.borrow_mut(); p.retain(|s| s.3.strong_count() > 0 && !(s.0 == at && s.1 == sig)); if p.len() >= 64 { p.remove(0); } p.push((at, sig, w, Rc::downgrade(xs), Some(items.clone()))); });
    Some(items)
}
impl<'a> SkipFirst<'a> {
    /// skips for an item of a list plan (its skip keys' slots worked out with the plan)
    #[inline]
    pub fn skips_item(&self, it: &PlanItem) -> bool {
        let Some((bits, top)) = it.bits else { return false };
        if let Some((held, known)) = self.held { if top < known { return held & bits == 0; } }
        self.skips(&it.v)
    }
}
/// a typed call of a function value with skip_unless (the writer's guardedCalls) answered undefined without entering it,
/// as its general call would be
#[inline]
pub fn typed_skips(v: &V, first: &V) -> bool {
    if let V::Func(f) = v { if let Func::Proc { skip_unless: Some(keys), .. } = &**f { return skips(keys, std::slice::from_ref(first)); } }
    false
}
/// whether a call of a process with skip_unless can be answered undefined without entering it: its first argument is
/// a collection (not a record) holding none of the keys, read as the process's own test reads it (no reads being tracked, no
/// call being traced)
#[inline]
// a key list as one set of slots (worked out once per key list); top 255 when a key has no slot
fn skip_set(keys: &[V]) -> (u128, u8) {
    // one place per key list in a table read without a borrow (asked for once per function value per checked node)
    thread_local! { static NEAR: [std::cell::Cell<(usize, u128, u8)>; 256] = const { [const { std::cell::Cell::new((0, 0, 0)) }; 256] }; }
    let id = keys.as_ptr() as usize;
    let at = (id >> 4) & 255;
    let (k, b, t) = NEAR.with(|n| n[at].get());
    if k == id { return (b, t); }
    let x = skip_set_slow(keys);
    NEAR.with(|n| n[at].set((id, x.0, x.1)));
    x
}
#[inline(never)]
fn skip_set_slow(keys: &[V]) -> (u128, u8) {
    thread_local! { static SETS: RefCell<std::collections::HashMap<usize, (u128, u8), KeyHash>> = RefCell::new(Default::default()); }
    let id = keys.as_ptr() as usize;
    SETS.with(|m| { if let Some(x) = m.borrow().get(&id) { return *x; }
        let mut bits = 0u128; let mut top = 0u8;
        for k in keys { match k { V::Str(t) => { let i = key_slot(t); if i == 255 { top = 255; break; } bits |= 1u128 << i; top = top.max(i); } _ => { top = 255; break; } } }
        let mut m = m.borrow_mut(); if m.len() < 4096 { m.insert(id, (bits, top)); } (bits, top) })
}
fn skips(keys: &[V], args: &[V]) -> bool {
    let Some(a @ V::Host(_)) = args.first() else { return false };
    if tracing() || reads_tracked() || crate::adapters::reads::active() { return false; }
    let Some(c) = crate::adapters::immutable::coll_ready(a) else { return false };
    if c.kind == crate::adapters::immutable::Kind::Record { return false; }
    // the keys as one set of slots (worked out once per key list): none of them held is one test
    let set = skip_set(keys);
    if set.1 != 255 { if let Some(held) = crate::adapters::immutable::slots_held(c, set.1) { return held & set.0 == 0; } }
    !keys.iter().any(|k| crate::adapters::immutable::has(a, k))
}
/// one function value for good per declared function: the first made is the one every later reference gets
pub fn declared_value(made: V, f: ProcFn) -> V {
    thread_local! { static SAME: RefCell<std::collections::HashMap<usize, V, KeyHash>> = RefCell::new(Default::default()); }
    SAME.with(|m| m.borrow_mut().entry(f as usize).or_insert(made).clone())
}
pub fn native(f: impl Fn(&[V]) -> R + 'static) -> V { V::Func(Rc::new(Func::Native(Rc::new(f)))) }
impl Default for V { fn default() -> V { V::Undef } }
/// an empty list only read (the items of `...(x || [])`): one per thread, shared, never written
#[inline]
pub fn no_items() -> V { thread_local! { static NONE: V = arr(vec![]); } NONE.with(|v| v.clone()) }
#[inline]
pub fn arg(args: &[V], i: usize) -> V { args.get(i).cloned().unwrap_or(V::Undef) }

/// A JavaScript Error of a class, thrown as Err(...)
pub fn error(class: &str, message: &str) -> V {
    let mut o = Obj::default(); o.class = Some(class.to_string());
    o.set("message", s(message));
    V::Obj(Rc::new(Marked::new(o)))
}
pub fn type_error(message: &str) -> V { error("TypeError", message) }

// ---- JavaScript's conversions -------------------------------------------------------------------------------------
#[inline]
pub fn truthy(v: &V) -> bool {
    match v { V::Undef | V::Null => false, V::Bool(b) => *b, V::Num(x) => !(*x == 0.0 || x.is_nan()), V::Str(t) => !t.is_empty(), _ => true }
}
pub fn num_text(x: f64) -> String {
    // Number::toString(10) by the ECMAScript algorithm: ryu-js (Boa's crate) matches V8 on every finite value
    if x.is_nan() { return "NaN".into(); }
    if x.is_infinite() { return if x > 0.0 { "Infinity".into() } else { "-Infinity".into() }; }
    // a whole number below 2^53 is its digits (-0 is "0", as JavaScript writes it)
    if x.fract() == 0.0 && x.abs() < 9007199254740992.0 { let mut b = String::new(); push_int(&mut b, x as i64); return b; }
    ryu_js::Buffer::new().format(x).to_string()
}
/// a whole number's digits pushed onto b (no formatting machinery)
pub fn push_int(b: &mut String, n: i64) {
    if n < 0 { b.push('-'); }
    let mut u = n.unsigned_abs(); let mut d = [0u8; 20]; let mut i = d.len();
    loop { i -= 1; d[i] = b'0' + (u % 10) as u8; u /= 10; if u == 0 { break; } }
    b.push_str(unsafe { std::str::from_utf8_unchecked(&d[i..]) });
}
/// Number::toString(10) pushed onto b
pub fn push_num(b: &mut String, x: f64) {
    if x.is_finite() && x.fract() == 0.0 && x.abs() < 9007199254740992.0 { push_int(b, x as i64) } else { b.push_str(&num_text(x)) }
}
/// Number::exponentiate: as powf but for what ECMAScript sets apart (a NaN exponent, or 1 or -1 to an infinite power, is
/// NaN; IEEE pow answers 1)
pub fn js_pow(x: f64, y: f64) -> f64 { if y.is_nan() || (x.abs() == 1.0 && y.is_infinite()) { f64::NAN } else { x.powf(y) } }
/// String(v), as JavaScript writes it
pub fn to_str(v: &V) -> Result<String, V> {
    Ok(match v {
        V::Undef => "undefined".into(), V::Null => "null".into(), V::Bool(b) => b.to_string(), V::Num(x) => num_text(*x),
        V::Str(t) => t.to_string(),
        V::Arr(xs) => { let xs = xs.borrow(); let mut out = Vec::new(); for x in xs.iter() { out.push(match x { V::Undef | V::Null => String::new(), _ => to_str(x)? }); } out.join(",") }
        V::Obj(o) if o.borrow().class.is_some() => { let o = o.borrow(); let c = o.class.as_ref().unwrap(); let m = o.get("message").map(|m| to_str(&m)).transpose()?.unwrap_or_default(); if m.is_empty() { c.clone() } else { format!("{}: {}", c, m) } }
        // an object's own toString (on it or its prototypes); none at all (Object.create(null)) can't be made text
        V::Obj(o) => {
            if o.borrow().class_of.is_some() { return Ok(format!("class {} {{ }}", o.borrow().class_of.as_ref().unwrap().name)); }
            match find_member(v, "toString")? {
                Some(V::Func(b)) if matches!(&*b, Func::Builtin(nm) if nm == "Object.prototype.toString") => object_tag(v),
                Some(f @ V::Func(_)) => { let r = call_with_this(&f, v, &[], "", "toString")?; if matches!(r, V::Obj(_) | V::Arr(_) | V::Func(_)) { return Err(type_error("Cannot convert object to primitive value")); } to_str(&r)? }
                _ => return Err(type_error("Cannot convert object to primitive value")),
            }
        }
        V::Func(_) => "function () { [native code] }".into(),
        V::Host(h) => crate::adapters::host_text(h)?,
    })
}
/// Number(v), as JavaScript converts it
pub fn to_num(v: &V) -> Result<f64, V> {
    Ok(match v {
        V::Undef => f64::NAN, V::Null => 0.0, V::Bool(b) => if *b { 1.0 } else { 0.0 }, V::Num(x) => *x,
        V::Str(t) => str_to_num(t),
        // a Date's valueOf is its time value
        V::Host(_) if crate::adapters::intl::date_of(v).is_some() => crate::adapters::intl::date_of(v).map(|d| d.0.get()).unwrap_or(f64::NAN),
        V::Arr(_) | V::Obj(_) | V::Host(_) => { let t = to_str(v)?; str_to_num(&t) }
        V::Func(_) => f64::NAN,
    })
}
pub fn str_to_num(t: &str) -> f64 {
    let t = t.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}');
    if t.is_empty() { return 0.0; }
    let radix = |p: &str, r: u32| -> f64 { if p.is_empty() { return f64::NAN; } let mut x = 0f64; for c in p.chars() { match c.to_digit(r) { Some(d) => x = x * r as f64 + d as f64, None => return f64::NAN } } x };
    let lower = t.to_ascii_lowercase();
    if let Some(p) = lower.strip_prefix("0x") { return radix(p, 16); }
    if let Some(p) = lower.strip_prefix("0o") { return radix(p, 8); }
    if let Some(p) = lower.strip_prefix("0b") { return radix(p, 2); }
    match t { "Infinity" | "+Infinity" => return f64::INFINITY, "-Infinity" => return f64::NEG_INFINITY, _ => {} }
    // JavaScript's StrDecimalLiteral: digits, one dot, an exponent; nothing Rust adds (inf, nan, underscores)
    let b = t.as_bytes(); let mut i = 0; if i < b.len() && (b[i] == b'+' || b[i] == b'-') { i += 1; }
    let (mut digits, ds) = (0, i); while i < b.len() && b[i].is_ascii_digit() { i += 1; digits += 1; }
    if i < b.len() && b[i] == b'.' { i += 1; while i < b.len() && b[i].is_ascii_digit() { i += 1; digits += 1; } }
    if digits == 0 { return f64::NAN; }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') { i += 1; if i < b.len() && (b[i] == b'+' || b[i] == b'-') { i += 1; } let e0 = i; while i < b.len() && b[i].is_ascii_digit() { i += 1; } if i == e0 { return f64::NAN; } }
    if i != b.len() { return f64::NAN; }
    let _ = ds; t.parse::<f64>().unwrap_or(f64::NAN)
}
/// the property key a value names (String(key), numbers as JavaScript writes them)
pub fn key_of(k: &V) -> Result<std::borrow::Cow<'_, str>, V> {
    // text keys are borrowed: reading o.k makes no new text (the common case, every member read and method call)
    if let V::Str(t) = k { return Ok(std::borrow::Cow::Borrowed(t)); }
    if crate::adapters::js::is_symbol(k) { return Ok(std::borrow::Cow::Owned(crate::adapters::js::symbol_key(k))); }
    to_str(k).map(std::borrow::Cow::Owned)
}

// ---- UTF-16 text --------------------------------------------------------------------------------------------------
// ---- JavaScript text in Rust strings ------------------------------------------------------------------------------
// JavaScript text is UTF-16 and may hold a lone surrogate ("😀".slice(0, 1)); a Rust String can't. A lone surrogate
// U+D800..U+DFFF is kept as the character U+10F800 + (unit - 0xD800), the top 2,048 code points of plane 16's private
// use area, and counts as one unit; two that meet again (a high then a low) become the real character. The cost of the
// shim: a real character in U+10F800..U+10FFFF reads as a lone surrogate (private use, not seen in UI Schema's data).
const LONE: u32 = 0x10F800;
pub fn lone_unit(c: char) -> Option<u16> { let c = c as u32; if c >= LONE { Some((0xD800 + (c - LONE)) as u16) } else { None } }
fn lone_char(u: u16) -> char { char::from_u32(LONE + (u as u32 - 0xD800)).unwrap() }
/// the text's UTF-16 code units, as JavaScript counts and indexes them
pub fn u16s(t: &str) -> Vec<u16> {
    if !t.as_bytes().contains(&0xF4) { return t.encode_utf16().collect(); }
    let mut out = Vec::with_capacity(t.len());
    for c in t.chars() { match lone_unit(c) { Some(u) => out.push(u), None => { let mut b = [0u16; 2]; out.extend_from_slice(c.encode_utf16(&mut b)); } } }
    out
}
// UTF-16 code units of the last few long texts a string method was called on, each kept with the text itself (so its
// address can't be reused by another text while it is here): a loop calling charAt or substring on one text (a diff
// walking two texts) reads them in place instead of converting the whole text on every call, as a handwritten port
// converts once at its entry
thread_local! { static UNITS: RefCell<Vec<(Rc<str>, Option<Rc<[u16]>>)>> = const { RefCell::new(Vec::new()) }; }
const UNITS_MIN: usize = 64;
/// a long text a string method is about to read: kept (as plain ASCII, or with its code units), found again by address
pub fn units_offer(t: &Rc<str>) {
    if t.len() < UNITS_MIN { return; }
    UNITS.with(|c| {
        let mut c = c.borrow_mut();
        if let Some(i) = c.iter().position(|(k, _)| Rc::ptr_eq(k, t)) { if i > 0 { let e = c.remove(i); c.insert(0, e); } return; }
        let u = if t.is_ascii() { None } else { Some(Rc::from(u16s(t))) };
        c.insert(0, (t.clone(), u)); c.truncate(4);
    })
}
/// Some(None): a kept text of plain ASCII (positions are bytes); Some(Some(units)): a kept text's code units; None: not kept
pub fn units_kept(t: &str) -> Option<Option<Rc<[u16]>>> {
    if t.len() < UNITS_MIN { return None; }
    UNITS.with(|c| c.borrow().iter().find(|(k, _)| k.as_ptr() == t.as_ptr() && k.len() == t.len()).map(|(_, u)| u.clone()))
}
thread_local! { static ASCII_CHARS: Vec<V> = (0u8..128).map(|b| V::Str(Rc::from((b as char).to_string().as_str()))).collect(); }
/// the one-character text at UTF-16 position i of a kept text (None when it isn't kept, or i is past its end, or the
/// unit is half of a pair); an ASCII character is one shared value
pub fn unit_at(t: &str, i: usize) -> Option<V> {
    match units_kept(t)? {
        None => { let b = *t.as_bytes().get(i)?; Some(ASCII_CHARS.with(|c| c[b as usize].clone())) }
        Some(u) => { let x = *u.get(i)?; if x < 128 { Some(ASCII_CHARS.with(|c| c[x as usize].clone())) } else if (0xD800..0xE000).contains(&x) { None } else { Some(s(&String::from_utf16_lossy(&[x]))) } }
    }
}
fn units(t: &str) -> Rc<[u16]> { match units_kept(t) { Some(Some(u)) => u, _ => Rc::from(u16s(t)) } }
/// UTF-16 code units back to text: pairs become characters, a lone surrogate its stand-in
pub fn from_u16(xs: &[u16]) -> String {
    let mut out = String::with_capacity(xs.len());
    for r in char::decode_utf16(xs.iter().copied()) { match r { Ok(c) => out.push(c), Err(e) => out.push(lone_char(e.unpaired_surrogate())) } }
    out
}
pub fn len16(t: &str) -> usize { if t.is_ascii() { t.len() } else if !t.as_bytes().contains(&0xF4) { t.encode_utf16().count() } else { t.chars().map(|c| if lone_unit(c).is_some() { 1 } else { c.len_utf16() }).sum() } }
/// text made by joining others: a lone high surrogate now followed by a lone low one becomes the real character
fn pair_lone(t: &str) -> std::borrow::Cow<'_, str> {
    if !t.as_bytes().contains(&0xF4) { return std::borrow::Cow::Borrowed(t); }
    let cs: Vec<char> = t.chars().collect();
    if !cs.windows(2).any(|w| matches!((lone_unit(w[0]), lone_unit(w[1])), (Some(h), Some(l)) if (0xD800..0xDC00).contains(&h) && (0xDC00..0xE000).contains(&l))) { return std::borrow::Cow::Borrowed(t); }
    std::borrow::Cow::Owned(from_u16(&u16s(t)))
}
/// String.prototype.slice(start, end?)
pub fn slice16(t: &str, start: f64, end: Option<f64>) -> String {
    let kept = units_kept(t);
    // text of one-byte characters only: UTF-16 positions are byte positions, cut in place
    if matches!(kept, Some(None)) || (kept.is_none() && t.is_ascii()) {
        let len = t.len() as f64;
        let rel = |x: f64| -> usize { let x = if x.is_nan() { 0.0 } else { x.trunc() }; (if x < 0.0 { (len + x).max(0.0) } else { x.min(len) }) as usize };
        let a = rel(start); let b = end.map(rel).unwrap_or(t.len());
        return if a >= b { String::new() } else { t[a..b].to_string() };
    }
    // other text with no lone surrogates and positions from the start: walk to the two byte offsets, nothing copied but
    // the answer; a cut inside a pair (or a lone surrogate, a negative position) goes the whole-text way below
    if let Some(Some(u)) = kept {
        let len = u.len() as f64;
        let rel = |x: f64| -> usize { let x = if x.is_nan() { 0.0 } else { x.trunc() }; (if x < 0.0 { (len + x).max(0.0) } else { x.min(len) }) as usize };
        let a = rel(start); let b = end.map(rel).unwrap_or(u.len());
        return if a >= b { String::new() } else { from_u16(&u[a..b]) };
    }
    if start >= 0.0 && end.map_or(true, |e| e >= 0.0 || e.is_nan()) && !t.as_bytes().contains(&0xF4) {
        let a16 = if start.is_nan() { 0 } else { start.trunc() as usize };
        let b16 = end.map(|e| if e.is_nan() { 0 } else { e.trunc().min(usize::MAX as f64) as usize });
        if b16.map_or(false, |b| a16 >= b) { return String::new(); }
        let (mut pos, mut ab, mut bb, mut split) = (0usize, None, None, false);
        for (i, c) in t.char_indices() {
            if ab.is_none() { if pos == a16 { ab = Some(i); } else if pos > a16 { split = true; break; } }
            if let Some(b) = b16 { if pos == b { bb = Some(i); break; } else if pos > b { split = true; break; } }
            pos += c.len_utf16();
        }
        // a position the walk passed without landing on (inside the last character, a pair cut in two)
        if !split && ((ab.is_none() && a16 < pos) || b16.map_or(false, |b| bb.is_none() && b < pos)) { split = true; }
        if !split {
            let a = ab.unwrap_or(t.len()); let b = bb.unwrap_or(t.len());
            return if a >= b { String::new() } else { t[a..b].to_string() };
        }
    }
    let u = units(t); let len = u.len() as f64;
    let rel = |x: f64| -> usize { let x = if x.is_nan() { 0.0 } else { x.trunc() }; (if x < 0.0 { (len + x).max(0.0) } else { x.min(len) }) as usize };
    let a = rel(start); let b = end.map(rel).unwrap_or(u.len());
    if a >= b { String::new() } else { from_u16(&u[a..b]) }
}

// ---- operators ----------------------------------------------------------------------------------------------------
/// ===
#[inline]
#[inline]
pub fn strict_eq(a: &V, b: &V) -> bool {
    // against undefined or null (the most written test) no call is made
    match (a, b) {
        (_, V::Undef) => matches!(a, V::Undef), (_, V::Null) => matches!(a, V::Null),
        _ => strict_eq_any(a, b),
    }
}
/// a strict equality test against a text written in the code (plain ASCII, so its JS and Rust texts agree; the
/// writer's plainTests rule)
#[inline] pub fn text_is(a: &V, t: &str) -> bool { matches!(a, V::Str(x) if &**x == t) }
#[inline(never)]
fn strict_eq_any(a: &V, b: &V) -> bool {
    match (a, b) {
        (V::Undef, V::Undef) | (V::Null, V::Null) => true,
        (V::Bool(x), V::Bool(y)) => x == y, (V::Num(x), V::Num(y)) => x == y, (V::Str(x), V::Str(y)) => Rc::ptr_eq(x, y) || x == y,
        (V::Arr(x), V::Arr(y)) => Rc::ptr_eq(x, y), (V::Obj(x), V::Obj(y)) => Rc::ptr_eq(x, y),
        (V::Func(x), V::Func(y)) => Rc::ptr_eq(x, y) || matches!((&**x, &**y), (Func::Host(p), Func::Host(q)) if p == q),
        (V::Host(_), V::Host(_)) if crate::adapters::js::is_bigint(a) => matches!(crate::adapters::js::bigint_op("eq", a, b), Some(Ok(V::Bool(true)))),
        (V::Host(x), V::Host(y)) => std::ptr::eq(Rc::as_ptr(x) as *const u8, Rc::as_ptr(y) as *const u8),
        _ => false,
    }
}
/// == (IsLooselyEqual): null and undefined equal each other only; a number against text or a boolean compares as
/// numbers; an object against a primitive compares by the object's primitive value; otherwise ===
pub fn loose_eq(a: &V, b: &V) -> Result<bool, V> {
    let nullish = |v: &V| matches!(v, V::Undef | V::Null);
    if nullish(a) || nullish(b) { return Ok(nullish(a) && nullish(b)); }
    let object = |v: &V| matches!(v, V::Arr(_) | V::Obj(_) | V::Func(_)) || (matches!(v, V::Host(_)) && !crate::adapters::js::is_bigint(v));
    match (a, b) {
        _ if object(a) && object(b) => Ok(strict_eq(a, b)),
        _ if object(a) => loose_eq(&prim(a)?, b),
        _ if object(b) => loose_eq(a, &prim(b)?),
        (V::Bool(_), _) => loose_eq(&n(to_num(a)?), b),
        (_, V::Bool(_)) => loose_eq(a, &n(to_num(b)?)),
        (V::Num(x), V::Str(_)) => Ok(*x == to_num(b)?),
        (V::Str(_), V::Num(y)) => Ok(to_num(a)? == *y),
        _ if crate::adapters::js::is_bigint(a) || crate::adapters::js::is_bigint(b) => Ok(matches!(crate::adapters::js::bigint_op("eq", a, b), Some(Ok(V::Bool(true))))),
        _ => Ok(strict_eq(a, b)),
    }
}
/// Object.is
pub fn same_value(a: &V, b: &V) -> bool {
    match (a, b) { (V::Num(x), V::Num(y)) => (x.is_nan() && y.is_nan()) || (x == y && x.is_sign_negative() == y.is_sign_negative()), _ => strict_eq(a, b) }
}
// (ToPrimitive with the number hint: a Date gives its time value; a + b asks with no hint, which a Date answers as text)
fn prim(v: &V) -> Result<V, V> { if let Some(d) = crate::adapters::intl::date_of(v) { return Ok(n(d.0.get())); } prim_text(v) }
fn prim_text(v: &V) -> Result<V, V> { if crate::adapters::js::is_bigint(v) { return Ok(v.clone()); } Ok(match v { V::Arr(_) | V::Obj(_) | V::Host(_) | V::Func(_) => s(&to_str(v)?), _ => v.clone() }) }
/// a + b
pub fn add(a: &V, b: &V) -> R {
    if let (V::Num(x), V::Num(y)) = (a, b) { return Ok(n(*x + *y)); }
    let (pa, pb) = (prim_text(a)?, prim_text(b)?);
    if let Some(r) = crate::adapters::js::bigint_op("add", &pa, &pb) { return r; }
    if matches!(pa, V::Str(_)) || matches!(pb, V::Str(_)) { return Ok(s(&(to_str(&pa)? + &to_str(&pb)?))); }
    Ok(n(to_num(&pa)? + to_num(&pb)?))
}
pub fn arith(op: &str, a: &V, b: &V) -> R {
    let (x, y) = match (a, b) {
        (V::Num(x), V::Num(y)) => (*x, *y),
        _ => {
            if let Some(r) = crate::adapters::js::bigint_op(op, &prim(a)?, &prim(b)?) { return r; }
            (to_num(a)?, to_num(b)?)
        }
    };
    Ok(n(match op { "sub" => x - y, "mul" => x * y, "div" => x / y, "pow" => js_pow(x, y), _ => f64::NAN }))
}
pub fn neg(a: &V) -> R { if let Some(r) = crate::adapters::js::bigint_neg(a) { return r; } Ok(n(-to_num(a)?)) }
/// < <= > >= (JavaScript's abstract relational comparison)
pub fn compare(op: &str, a: &V, b: &V) -> R {
    if let (V::Num(x), V::Num(y)) = (a, b) {
        return Ok(V::Bool(match op {
            "lt" => x < y, "le" => x <= y, "gt" => x > y, "ge" => x >= y, _ => false,
        }));
    }
    let (pa, pb) = (prim(a)?, prim(b)?);
    if let Some(r) = crate::adapters::js::bigint_op(op, &pa, &pb) { return r; }
    let ord = if let (V::Str(x), V::Str(y)) = (&pa, &pb) { Some(if x.is_ascii() && y.is_ascii() { x.cmp(y) } else { u16s(x).cmp(&u16s(y)) }) } else {
        let (x, y) = (to_num(&pa)?, to_num(&pb)?); x.partial_cmp(&y)
    };
    use std::cmp::Ordering::*;
    Ok(V::Bool(match (op, ord) { (_, None) => false, ("lt", Some(o)) => o == Less, ("le", Some(o)) => o != Greater, ("gt", Some(o)) => o == Greater, ("ge", Some(o)) => o != Less, _ => false }))
}

// ---- reading values -----------------------------------------------------------------------------------------------
const ARRAY_METHODS: &[&str] = &["map", "filter", "forEach", "reduce", "some", "every", "find", "findIndex", "indexOf", "includes", "join", "slice", "concat", "push", "pop", "shift", "unshift", "splice", "sort", "reverse", "flat", "flatMap", "keys", "values", "entries", "at", "fill", "lastIndexOf", "reduceRight", "toString", "findLast", "findLastIndex", "toSorted", "toReversed", "toSpliced", "with"];
/// an Array method name (as ARRAY_METHODS lists them), by a match the compiler makes a jump table of, not a scan
fn is_array_method(k: &str) -> bool { matches!(k, "copyWithin" | "map" | "filter" | "forEach" | "reduce" | "some" | "every" | "find" | "findIndex" | "indexOf" | "includes" | "join" | "slice" | "concat" | "push" | "pop" | "shift" | "unshift" | "splice" | "sort" | "reverse" | "flat" | "flatMap" | "keys" | "values" | "entries" | "at" | "fill" | "lastIndexOf" | "reduceRight" | "toString" | "findLast" | "findLastIndex" | "toSorted" | "toReversed" | "toSpliced" | "with") }
const STRING_METHODS: &[&str] = &["substr", "charAt", "charCodeAt", "codePointAt", "concat", "endsWith", "includes", "indexOf", "lastIndexOf", "match", "matchAll", "padEnd", "padStart", "repeat", "replace", "replaceAll", "slice", "split", "startsWith", "substring", "toLowerCase", "toUpperCase", "trim", "trimEnd", "trimStart", "at", "toString", "normalize", "search", "localeCompare", "valueOf"];
/// v[k] where v is no null or undefined
/// Symbol.iterator as a property key
pub const SYM_ITERATOR: &str = "\u{0}sym:Symbol.iterator";
/// a built-in method as a value: one per name, so it keeps its identity (Map.prototype.entries === map[Symbol.iterator])
pub fn builtin_value(name: String) -> V {
    thread_local! { static BUILTINS: RefCell<std::collections::HashMap<String, V>> = RefCell::new(Default::default()); }
    BUILTINS.with(|m| m.borrow_mut().entry(name.clone()).or_insert_with(|| V::Func(Rc::new(Func::Builtin(name)))).clone())
}
fn read(v: &V, k: &V) -> R {
    let r = read_inner(v, k)?;
    if crate::adapters::reads::active() { crate::adapters::reads::on_read(v, std::slice::from_ref(k), &r); }
    Ok(r)
}
/// an object's member past its own keys (it has none named key): a host subclass's, its class's method, a built-in
/// error's name and constructor, then its accessors and prototype chain
fn obj_past_own(v: &V, o: &Rc<Marked<Obj>>, key: &str) -> R {
    // an accessor on the object itself (Object.defineProperty) comes before its class's members
    if o.borrow().getters.iter().any(|(k, _, _)| k == key) { return Ok(find_member(v, key)?.unwrap_or(V::Undef)); }
    let ob = o.borrow();
    if let Some(c) = &ob.proto { match c.member(key) {
        ClassMember::Method(f) => return Ok(bound_method(f, v.clone(), key)),
        // a getter of the class or a class above it, run on this (no walk over the prototype objects)
        ClassMember::Get(f) => if ob.pobj.is_none() { drop(ob); return f(&[], &[v.clone()]); },
        ClassMember::SetOnly => if ob.pobj.is_none() { return Ok(V::Undef); },
        ClassMember::Absent => {}
    } }
    if ob.class.is_some() && key == "name" { return Ok(s(ob.class.as_ref().unwrap())); }
    // an error of a built-in class made in Rust: its constructor is the host's own (TypeError, RangeError ...), so
    // e.constructor.name and e.constructor === TypeError answer as in JavaScript
    if key == "constructor" && ob.proto.is_none() && ob.pobj.is_none() { if let Some(c) = ob.class.clone() { if crate::adapters::js::ERROR_CLASSES.contains(&c.as_str()) { drop(ob); return crate::bridge::host_global("__global.get", &[s(&c)]); } } }
    drop(ob);
    match find_member(v, key)? { Some(x) => Ok(x), None if key == "constructor" && reaches_object_proto(v) => Ok(crate::adapters::js::global_value("Object")), None => Ok(V::Undef) }
}
fn read_inner(v: &V, k: &V) -> R {
    match v {
        // a whole-number index read as a number (xs[i]): straight from its place, no key text made
        V::Arr(xs) if matches!(k, V::Num(i) if *i >= 0.0 && i.fract() == 0.0 && *i < 4294967295.0) => {
            let i = if let V::Num(i) = k { *i as usize } else { 0 };
            Ok(xs.borrow().get(i).cloned().unwrap_or(V::Undef))
        }
        V::Arr(xs) => {
            // a whole-number index (a loop's counter, at(list, i)): read by place, no index text made and parsed back
            if let V::Num(f) = k { if *f >= 0.0 && f.fract() == 0.0 && *f < 4294967295.0 { return Ok(xs.borrow().get(*f as usize).cloned().unwrap_or(V::Undef)); } }
            let key = key_of(k)?; let xs = xs.borrow();
            if key == "length" { return Ok(n(xs.len() as f64)); }
            if is_index_key(&key) { return Ok(xs.get(key.parse::<usize>().unwrap()).cloned().unwrap_or(V::Undef)); }
            if let Some(x) = arr_prop(v, &key) { return Ok(x); }
            if &*key == SYM_ITERATOR { return Ok(builtin_value("Array.prototype.values".into())); }
            if &*key == "constructor" { return Ok(crate::adapters::js::global_value("Array")); }
            Ok(if is_array_method(&key) { V::Func(Rc::new(Func::Builtin(format!("Array.prototype.{}", key)))) } else { V::Undef })
        }
        V::Str(t) => {
            let key = key_of(k)?;
            if key == "length" { return Ok(n(len16(t) as f64)); }
            if is_index_key(&key) { let u = u16s(t); let i: usize = key.parse().unwrap(); return Ok(u.get(i).map(|c| s(&from_u16(&[*c]))).unwrap_or(V::Undef)); }
            if &*key == SYM_ITERATOR { return Ok(builtin_value("String.prototype.@@iterator".into())); }
            if &*key == "constructor" { return Ok(crate::adapters::js::global_value("String")); }
            Ok(if STRING_METHODS.contains(&&*key) { V::Func(Rc::new(Func::Builtin(format!("String.prototype.{}", key)))) } else { V::Undef })
        }
        V::Obj(o) => {
            let key = key_of(k)?;
            { let ob = o.borrow(); if let Some(x) = ob.get(&key) { return Ok(x); } }
            obj_past_own(v, o, &key)
        }
        V::Host(h) => {
            let key = key_of(k)?;
            // a Map, Set or iterator of the runtime: its [Symbol.iterator]
            if &*key == SYM_ITERATOR {
                if crate::adapters::js::host_of::<crate::adapters::js::MapV>(v).is_some() { return Ok(builtin_value("Map.prototype.entries".into())); }
                if crate::adapters::js::host_of::<crate::adapters::js::SetV>(v).is_some() { return Ok(builtin_value("Set.prototype.values".into())); }
                if crate::adapters::js::host_of::<crate::adapters::js::IterV>(v).is_some() { return Ok(builtin_value("Iterator.prototype.@@self".into())); }
            }
            crate::adapters::host_member(h, &key)
        }
        V::Func(f) => {
            let key = key_of(k)?; if let Some(x) = fn_prop(v, &key) { return Ok(x); }
            // a host function's own properties are the host's (name, displayName, prototype, a class's statics)
            if matches!(&**f, Func::Host(_)) { return crate::bridge::host_global("__fn.get", &[v.clone(), s(&key)]); }
            // a plain function's own prototype object, made when first read ({constructor: f}), so new f() and
            // f.prototype.m = ... work as in JavaScript
            if key == "prototype" && matches!(&**f, Func::Proc { method: false, .. }) { let p = V::Obj(Rc::new(Marked::new(Obj::with_more(ObjMore { pobj: Some(object_proto()), ..Default::default() })))); put(&p, &s("constructor"), v.clone())?; put(v, &s("prototype"), p.clone())?; return Ok(p); }
            Ok(match (&**f, &*key) { (Func::Proc { name, .. }, "name") => s(name), (_, "constructor") => crate::adapters::js::global_value("Function"), _ => V::Undef })
        }
        // a number's or a boolean's constructor (the wrapper's): Number, Boolean
        V::Num(_) if key_of(k)? == "constructor" => Ok(crate::adapters::js::global_value("Number")),
        V::Bool(_) if key_of(k)? == "constructor" => Ok(crate::adapters::js::global_value("Boolean")),
        _ => Ok(V::Undef),
    }
}
fn shown_key(k: &V) -> String { match k { V::Str(t) => t.to_string(), _ => to_str(k).unwrap_or_default() } }
/// member(v, k): v.k / v[k], a TypeError on null or undefined
#[inline]
pub fn member(v: &V, k: &V) -> R {
    match v {
        V::Undef | V::Null => Err(type_error(&format!("Cannot read properties of {} (reading '{}')", if matches!(v, V::Undef) { "undefined" } else { "null" }, shown_key(k)))),
        _ => read(v, k),
    }
}
/// v.k where k is written in the code: a plain object's own key read where it is; anything else as member reads it
thread_local! { static READS_TRACKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
/// on while something records what is read (a widget's reads, for redrawing only what changed): every read then goes
/// the whole way (read()), so no fast path skips the record
pub fn track_reads(on: bool) { READS_TRACKED.with(|c| c.set(on)) }
#[inline] pub fn reads_tracked() -> bool { READS_TRACKED.with(|c| c.get()) }
#[inline]
pub fn member_lit(v: &V, k: &'static str) -> R {
    if let V::Obj(o) = v { if !reads_tracked() {
        let ob = o.borrow();
        let shaped = match shape_place(&ob.keys, k) {
            Some(Some(i)) => return Ok(ob.vals[i].clone()),
            Some(None) => true,
            None => { if let Some(x) = ob.get(k) { return Ok(x); } false }
        };
        // a key a plain object doesn't have (an optional field, a report not given): Object.prototype's own, or
        // undefined, as the whole chain walk finds it (a plain object's chain is Object.prototype and then null)
        if ob.proto.is_none() && ob.pobj.is_none() && ob.class.is_none() && ob.class_of.is_none() && ob.proto_of.is_none() && ob.getters.is_empty() && k != "constructor" && k != "__proto__" && !is_app(o) {
            drop(ob);
            if let V::Obj(po) = object_proto() { let pb = po.borrow(); if pb.getters.is_empty() { return Ok(pb.get(k).unwrap_or(V::Undef)); } }
            return member(v, &V::Str(lit_key(k)));
        }
        if shaped {
            // a class's getter or method (the own keys' shape already says the object lacks k)
            if let Some(c) = &ob.proto { if ob.pobj.is_none() { match c.member_static(k) {
                ClassMember::Get(f) => { drop(ob); return f(&[], &[v.clone()]); }
                ClassMember::Method(f) => return Ok(bound_method(f, v.clone(), k)),
                _ => {}
            } } }
            drop(ob); return obj_past_own(v, o, k);
        }
    } }
    member(v, &V::Str(lit_key(k)))
}
/// a class instance's field read by its fixed place (rust-js/class-places.mjs): place i still holding key k answers
/// its value; anything else (a key not yet written or removed, another shape, reads being tracked) is member_lit's
// (inlined at each place: the key is a constant there, so its compare is a few instructions, not a call)
#[inline(always)]
pub fn place_get(v: &V, i: usize, k: &'static str) -> R {
    if let V::Obj(o) = v { let ob = o.borrow(); if let Some(x) = ob.keys.get(i) { if x.len() == k.len() && x.as_bytes() == k.as_bytes() && !reads_tracked() { return Ok(ob.vals[i].clone()); } } }
    place_missed(v, k)
}
#[cold] #[inline(never)] fn place_missed(v: &V, k: &'static str) -> R { member_lit(v, k) }
/// a class instance's field written at its fixed place: an own key there on a plain extensible instance (no
/// prototype object, not the module's state) is set in place; anything else is put's
#[inline(always)]
pub fn place_put(o: &V, i: usize, k: &'static str, kv: &V, x: V) -> Result<(), V> {
    if let V::Obj(ob) = o {
        let hit = { let b = ob.borrow(); b.keys.get(i).is_some_and(|y| y.len() == k.len() && y.as_bytes() == k.as_bytes()) && b.integrity == 0 && b.proto_of.is_none() };
        if hit && !is_app(ob) { if gc_container(&x) { gc_suspect(o); } ob.borrow_mut().vals[i] = x; return Ok(()); }
    }
    // (a constructor's first write of a field lands here: the key as the code wrote it, with no text looked up)
    place_put_missed(o, kv, x)
}
#[cold] #[inline(never)] fn place_put_missed(o: &V, kv: &V, x: V) -> Result<(), V> { put(o, kv, x) }
/// the class whose own function an instance of exactly that class answers for a key (by: each class id and its
/// function); None when the instance is of none of them, has its own prototype, or a prototype was written at run time
#[inline]
fn direct_of(v: &V, by: &[(&'static str, ProcFn)]) -> Option<ProcFn> {
    let V::Obj(o) = v else { return None };
    if PROTO_TOUCHED.with(|t| t.get()) { return None; }
    let b = o.borrow();
    if b.pobj.is_some() || !b.getters.is_empty() { return None; }
    let c = b.proto.as_ref()?;
    by.iter().find(|(id, _)| std::ptr::eq(id.as_ptr(), c.id.as_ptr()) || *id == c.id).map(|x| x.1)
}
/// a getter of the instance's exact class called straight; any other value is member_lit's
#[inline]
pub fn getter_direct(v: &V, k: &'static str, by: &[(&'static str, ProcFn)]) -> R {
    if !reads_tracked() { if let Some(f) = direct_of(v, by) { return f(&[], &[v.clone()]); } }
    member_lit(v, k)
}
/// a setter of the instance's exact class called straight; any other value is put's
#[inline]
pub fn setter_direct(o: &V, k: &'static str, by: &[(&'static str, ProcFn)], x: V) -> Result<(), V> {
    if let Some(f) = direct_of(o, by) { if let V::Obj(ob) = o { if !is_app(ob) { return f(&[], &[o.clone(), x]).map(|_| ()); } } }
    put(o, &V::Str(lit_key(k)), x)
}
/// property(v, k): v?.[k]
#[inline]
pub fn property(v: &V, k: &V) -> R {
    match v { V::Undef | V::Null => Ok(V::Undef),
        V::Obj(o) if is_app(o) => { let x = read(v, k)?; module_read(k, &x); Ok(x) }
        _ => read(v, k) } }
/// a list's item counted from 1 (FEEL's [i]), undefined outside it
pub fn at(v: &V, i: &V) -> R {
    let i = to_num(i)?;
    if !(i >= 1.0) || i.fract() != 0.0 { return Ok(V::Undef); }
    match v { V::Undef | V::Null => Ok(V::Undef), _ => read(v, &n(i - 1.0)) }
}
/// a context's entry by name (FEEL's a.b): optional, as the writer reads it
pub fn get(v: &V, k: &str) -> R { property(v, &s(k)) }

// ---- the vocabulary's functions, as library mode means them -------------------------------------------------------
/// a short fixed word as a text value, shared (no new text made each time it is answered)
#[inline] fn word(w: &'static str) -> V { V::Str(lit_key(w)) }
pub fn kind_of(v: &V) -> V {
    word(match v {
        V::Undef | V::Null => "null", V::Arr(_) => "list", V::Str(_) => "text", V::Num(_) => "number", V::Bool(_) => "boolean", V::Func(_) => "function",
        V::Obj(o) => { if let Some(V::Str(t)) = o.borrow().get("@type") { return V::Str(t); } "map" }
        V::Host(_) => "map",
    })
}
/// typeof v, as a word in the code (no text value made)
pub fn type_word(v: &V) -> &'static str { if let V::Obj(o) = v { if o.borrow().class_of.is_some() { return "function"; } } (match v { V::Undef => "undefined", V::Null => "object", V::Bool(_) => "boolean", V::Num(_) => "number", V::Str(_) => "string", V::Func(_) => "function", V::Host(_) if crate::adapters::js::is_bigint(v) => "bigint", V::Host(_) if crate::adapters::js::is_symbol(v) => "symbol", V::Host(_) if crate::adapters::immutable::record_type_of(v).is_some() => "function", _ => "object" }) }
pub fn type_of(v: &V) -> V { word(type_word(v)) }
/// typeof v === w, with w written in the code
#[inline] pub fn type_is(v: &V, w: &str) -> bool { type_word(v) == w }
/// kind of(v) = w, with w written in the code
#[inline]
pub fn kind_is(v: &V, w: &str) -> bool { match v { V::Obj(o) => match o.borrow().get("@type") { Some(V::Str(t)) => &*t == w, _ => w == "map" }, V::Undef | V::Null => w == "null", V::Arr(_) => w == "list", V::Str(_) => w == "text", V::Num(_) => w == "number", V::Bool(_) => w == "boolean", V::Func(_) => w == "function", V::Host(_) => w == "map" } }
pub fn length_of(v: &V) -> V { match v { V::Arr(xs) => n(xs.borrow().len() as f64), V::Str(t) => n(len16(t) as f64), _ => V::Null } }
pub fn count(v: &V) -> R { Ok(match v { V::Arr(xs) => n(xs.borrow().len() as f64), V::Undef | V::Null => n(0.0), V::Host(h) => crate::adapters::host_member(h, "size")?, _ => n(1.0) }) }
pub fn to_text(v: &V) -> R { Ok(match v { V::Undef | V::Null => s("null"), _ => s(&to_str(v)?) }) }
pub fn coalesce(a: &V, b: &V) -> V { if matches!(a, V::Undef | V::Null) { b.clone() } else { a.clone() } }
pub fn is_undefined(v: &V) -> V { V::Bool(matches!(v, V::Undef)) }
fn text_of(v: &V, what: &str) -> Result<String, V> {
    match v { V::Str(t) => Ok(t.to_string()), V::Undef | V::Null => Err(type_error(&format!("Cannot read properties of {} (reading '{}')", if matches!(v, V::Undef) { "undefined" } else { "null" }, what))), _ => Err(type_error(&format!("{} is not a function", what))) }
}
pub fn starts_with(a: &V, b: &V) -> R { let t = text_of(a, "startsWith")?; Ok(V::Bool(t.starts_with(&to_str(b)?))) }
pub fn ends_with(a: &V, b: &V) -> R { let t = text_of(a, "endsWith")?; Ok(V::Bool(t.ends_with(&to_str(b)?))) }
pub fn contains(a: &V, b: &V) -> R {
    match a { V::Arr(xs) => Ok(V::Bool(xs.borrow().iter().any(|x| same_value_zero(x, b)))),
        // any other object: its own includes (an immutable List's, ...), as x.includes(y) calls it
        V::Host(_) | V::Obj(_) | V::Undef | V::Null => method_call(a, &s("includes"), &[b.clone()], false, false, ""),
        _ => { let t = text_of(a, "includes")?; Ok(V::Bool(t.contains(&*to_str(b)?))) } }
}
pub fn same_value_zero(a: &V, b: &V) -> bool { match (a, b) { (V::Num(x), V::Num(y)) => (x.is_nan() && y.is_nan()) || x == y, _ => strict_eq(a, b) } }
/// substring(text, start from 1, length?) = text.slice(start - 1[, start - 1 + length])
pub fn substring(t: &V, start: &V, len: &V) -> R {
    // the text read where it is (not copied first), so a long text's code units can be kept between calls
    let st = to_num(start)? - 1.0;
    let end = match len { V::Undef | V::Null => None, _ => Some(st + to_num(len)?) };
    if let V::Str(rc) = t {
        units_offer(rc);
        // one character (charAt, substring(i, i + 1)): read in place from the kept text, an ASCII one shared, not made
        if let (Some(e), true) = (end, st >= 0.0 && st.fract() == 0.0) { if e == st + 1.0 { if let Some(c) = unit_at(rc, st as usize) { return Ok(c); } } }
        return Ok(s(&slice16(rc, st, end)));
    }
    let txt = text_of(t, "slice")?;
    Ok(s(&slice16(&txt, st, end)))
}
pub fn upper(a: &V) -> R { Ok(s(&text_of(a, "toUpperCase")?.to_uppercase())) }
pub fn lower(a: &V) -> R { Ok(s(&text_of(a, "toLowerCase")?.to_lowercase())) }
pub fn trim(a: &V) -> R { Ok(s(text_of(a, "trim")?.trim())) }
// a pattern is compiled once per (pattern, flags) and kept (as adapters::js keeps a RegExp's): split(t, "\\."), a
// pointer's escape replace and a pattern keyword's test made it anew on every call
thread_local! { static RT_REGEX: RefCell<std::collections::HashMap<u64, (Box<str>, Box<str>, Rc<regress::Regex>), KeyHash>> = RefCell::new(Default::default()); }
fn regex(pattern: &str, flags: &str) -> Result<Rc<regress::Regex>, V> {
    use std::hash::{BuildHasher, Hash, Hasher};
    let mut h = KeyHash.build_hasher(); pattern.hash(&mut h); flags.hash(&mut h); let h = h.finish();
    if let Some(re) = RT_REGEX.with(|c| c.borrow().get(&h).filter(|(p, f, _)| &**p == pattern && &**f == flags).map(|(_, _, r)| r.clone())) { return Ok(re); }
    let re = Rc::new(regress::Regex::with_flags(pattern, flags).map_err(|e| error("SyntaxError", &format!("Invalid regular expression: /{}/{}: {}", pattern, flags, e)))?);
    RT_REGEX.with(|c| { let mut c = c.borrow_mut(); if c.len() > 512 { c.clear(); } c.insert(h, (pattern.into(), flags.into(), re.clone())); });
    Ok(re)
}
/// split(text, separator): a separator with no regular-expression signs splits on the text, else on the pattern (the
/// reader writes a text separator as its escaped pattern, FEEL's split); a RegExp value (x.split(/\t/g), a method call)
/// splits on its own pattern, its flags aside
pub fn split(a: &V, d: &V) -> R {
    let t = text_of(a, "split")?;
    if matches!(d, V::Undef) { return Ok(arr(vec![s(&t)])); }
    let (mut sep, is_re) = match crate::adapters::js::regexp_source(d) { Some(src) => (src, true), None => (to_str(d)?, false) };
    // a pattern of one escaped sign (\. \/ \-) matches that sign alone: split on the text
    let mut one = false;
    { let mut c = sep.chars(); if let (Some('\\'), Some(x), None) = (c.next(), c.next(), c.next()) { if x.is_ascii_punctuation() { sep = x.to_string(); one = true; } } }
    let plain = one || (!is_re && !sep.chars().any(|c| "\\^$.*+?()[]{}|".contains(c)));
    if plain {
        if sep.is_empty() { return Ok(arr(u16s(&t).iter().map(|c| s(&from_u16(&[*c]))).collect())); }
        return Ok(arr(t.split(sep.as_str()).map(s).collect()));
    }
    let re = regex(&sep, "")?; let mut out = Vec::new(); let mut last = 0usize;
    if t.is_empty() { return Ok(arr(if re.find("").is_some() { vec![] } else { vec![s("")] })); }
    for m in re.find_iter(&t) { let r = m.range(); if r.end == r.start && (r.start == 0 || r.start >= t.len()) { continue; } out.push(s(&t[last..r.start])); for g in 1..m.captures.len() + 1 { out.push(m.group(g).map(|x| s(&t[x])).unwrap_or(V::Undef)); } last = r.end; }
    out.push(s(&t[last..])); Ok(arr(out))
}
/// The writer proves the pattern and replacement are literals in the BPMN expression.
pub fn replace_literal(value: &V, needle: &str, replacement: &str) -> R {
    let V::Str(text) = value else { return text_of(value, "replace").map(|v| s(&v)); };
    if !text.contains(needle) { return Ok(value.clone()); }
    Ok(s(&text.replace(needle, replacement)))
}
/// regex replace(text, pattern, replacement): text.replace(/pattern/gu, replacement) with $&, $1 ... $<name>, $$
pub fn regex_replace(a: &V, p: &V, r: &V) -> R {
    let t = text_of(a, "replace")?; let re = regex(&to_str(p)?, "gu")?; let rep = to_str(r)?;
    let mut out = String::new(); let mut last = 0usize;
    for m in re.find_iter(&t) {
        let rg = m.range(); out.push_str(&t[last..rg.start]);
        let rb = rep.as_bytes(); let mut i = 0;
        while i < rb.len() {
            if rb[i] == b'$' && i + 1 < rb.len() {
                let c = rb[i + 1];
                if c == b'$' { out.push('$'); i += 2; continue; }
                if c == b'&' { out.push_str(&t[rg.clone()]); i += 2; continue; }
                if c == b'`' { out.push_str(&t[..rg.start]); i += 2; continue; }
                if c == b'\'' { out.push_str(&t[rg.end..]); i += 2; continue; }
                if c.is_ascii_digit() {
                    let groups = m.captures.len();
                    let two = if i + 2 < rb.len() && rb[i + 2].is_ascii_digit() { Some(((c - b'0') * 10 + (rb[i + 2] - b'0')) as usize) } else { None };
                    let (g, w) = match two { Some(g) if g >= 1 && g <= groups => (g, 3), _ => ((c - b'0') as usize, 2) };
                    if g >= 1 && g <= groups { if let Some(x) = m.group(g) { out.push_str(&t[x]); } i += w; continue; }
                }
            }
            let ch = rep[i..].chars().next().unwrap(); out.push(ch); i += ch.len_utf8();
        }
        last = rg.end;
    }
    out.push_str(&t[last..]); Ok(s(&out))
}
pub fn regex_match(a: &V, p: &V) -> R { let t = to_str(a)?; Ok(V::Bool(regex(&to_str(p)?, "u")?.find(&t).is_some())) }
pub fn append(a: &V, rest: &[V]) -> R { let mut xs = match a { V::Arr(xs) => xs.borrow().clone(), V::Undef | V::Null => vec![], x => vec![x.clone()] }; xs.extend(rest.iter().cloned()); Ok(arr(xs)) }
/// `x = append(x, items)` with x a local set back to the answer (the writer's appendInPlace rule; JavaScript's
/// `acc = [...acc, item]` or a map lowered to a loop): when nothing else holds x's list, the items go on its end in
/// place, so building a list of n items costs n steps, not n squared. A list anything else holds (another name, a
/// kept answer, a weak reference) is copied as `append` does, so no other holder sees the change.
pub fn append_in_place(a: &mut V, rest: &[V]) -> Result<(), V> {
    if let V::Arr(xs) = a { if let Some(m) = Rc::get_mut(xs) { m.wrote(); m.cell.get_mut().extend(rest.iter().cloned()); return Ok(()); } }
    *a = append(a, rest)?;
    Ok(())
}
/// string join(list, separator?) = list.join(separator ?? ""): a list joined here, anything else by its own join (an Immutable collection, an object with a join method), as run.mjs calls it
pub fn string_join(a: &V, d: &V) -> R {
    let sep = match d { V::Undef | V::Null => String::new(), _ => to_str(d)? };
    match a { V::Arr(xs) => { let mut out = Vec::new(); for x in xs.borrow().iter() { out.push(match x { V::Undef | V::Null => String::new(), _ => to_str(x)? }); } Ok(s(&out.join(&sep))) } _ => method_call(a, &s("join"), &[match d { V::Undef | V::Null => s(""), _ => d.clone() }], false, false, "join") }
}
pub fn not(a: &V) -> V { V::Bool(!truthy(a)) }

thread_local! { pub static TRACE: std::cell::Cell<bool> = std::cell::Cell::new(false); }
/// call recording is on: only the proof harness's host (WebAssembly with the proof-bridge feature) turns it on, so in
/// any other build this is false at compile time and code that only recording reaches is left out of the program
#[inline(always)]
pub fn tracing() -> bool {
    #[cfg(all(target_arch = "wasm32", feature = "proof-bridge"))]
    { return TRACE.with(|t| t.get()); }
    #[allow(unreachable_code)]
    false
}
/// a call of an exported process from inside the library: when the host records calls (its recorder is on), the call
/// goes through the host so it is recorded as the original's inner calls are (the host may hand back the arguments
/// with callbacks wrapped, so their calls are recorded too); otherwise a plain call
#[inline]
pub fn traced(pid: &str, args: &[V], f: ProcFn) -> R {
    if !tracing() { return f(&[], args); }
    match crate::bridge::trace_begin(pid, args) {
        None => f(&[], args),
        Some((token, given)) => { let r = f(&[], &given); crate::bridge::trace_end(token, &r); r }
    }
}

/// How deep the library's calls may go before a call throws `RangeError: Maximum call stack size exceeded` as
/// JavaScript does (a circular `$ref`, data nested too deep): past the stack's end Rust cannot recover, the whole
/// program ends. The limit comes from the stack the thread really has, where the platform tells it (Linux, Android,
/// macOS, iOS, Windows): its lowest address plus a reserve for the work between two calls. Elsewhere (WebAssembly)
/// the first call on a thread sets it `FALLBACK_STACK_BUDGET` bytes below itself. `set_stack_budget` overrides both.
pub const FALLBACK_STACK_BUDGET: usize = if cfg!(target_arch = "wasm32") { 512 << 10 } else { 1 << 20 };
/// the part of a thread's stack kept back for work between two checked calls (parsing, dropping, drawing)
pub const STACK_RESERVE: usize = 256 << 10;
thread_local! {
    // the lowest frame address a call may start at; 0 until the thread's first call sets it
    static STACK_LIMIT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
#[inline(always)]
fn frame_address() -> usize { let mark = 0u8; std::hint::black_box(&mark) as *const u8 as usize }
/// Lets this thread's calls into the library use `bytes` of stack below the caller's frame before they throw a
/// RangeError (for a thread whose stack the platform can't report, or to allow less than it has).
pub fn set_stack_budget(bytes: usize) { let here = frame_address(); STACK_LIMIT.with(|t| t.set(here.saturating_sub(bytes))) }
#[cold]
fn stack_limit_now(here: usize) -> usize {
    match stack_bounds::low() {
        // the platform's lowest stack address, with the reserve kept (half of what is left, on a very small stack)
        Some(low) if here > low => low + STACK_RESERVE.min((here - low) / 2),
        _ => here.saturating_sub(FALLBACK_STACK_BUDGET),
    }
}
/// bytes of stack this thread has left before calls throw RangeError (for work that recurses without calls, such as
/// reading nested JSON, to size itself)
pub fn stack_room() -> usize {
    let here = frame_address();
    STACK_LIMIT.with(|t| { let mut lim = t.get(); if lim == 0 { lim = stack_limit_now(here); t.set(lim); } here.saturating_sub(lim) })
}
/// one thread-local read and a compare per call: the frame's address against the limit (stacks grow down); false
/// when the call must go on more stack (or throw)
#[inline(always)]
fn stack_check() -> bool {
    let here = frame_address();
    STACK_LIMIT.with(|t| {
        let mut lim = t.get();
        if lim == 0 { lim = stack_limit_now(here); t.set(lim); }
        here >= lim
    })
}
/// The most stack, beyond the thread's own, that the library's calls may take in all before they throw RangeError.
/// Natively a call that reaches the thread's limit goes on in a new piece of stack (`STACK_SEGMENT` bytes, from the
/// heap, through the `stacker` crate), so data JavaScript reads at any depth is read here too, on any thread, whatever
/// its stack (feature `more-stack`, on by default; `stacker` builds a little assembly, so it needs the target's C
/// compiler, which a native build has for linking). Without it, and in WebAssembly, the call throws at the limit.
pub const MAX_EXTRA_STACK: usize = 12 << 20;
pub const STACK_SEGMENT: usize = 2 << 20;
thread_local! { static EXTRA_STACK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
fn too_deep() -> V { error("RangeError", "Maximum call stack size exceeded") }
#[cfg(all(feature = "more-stack", not(target_arch = "wasm32")))]
#[cold]
#[inline(never)]
fn on_more_stack(f: impl FnOnce() -> R) -> R {
    let extra = EXTRA_STACK.with(|e| e.get());
    if extra + STACK_SEGMENT > MAX_EXTRA_STACK { return Err(too_deep()); }
    // puts the thread's limit and count back however the call ends (an answer, a throw, a panic)
    struct Back(usize, usize);
    impl Drop for Back { fn drop(&mut self) { STACK_LIMIT.with(|t| t.set(self.0)); EXTRA_STACK.with(|e| e.set(self.1)); } }
    let _back = Back(STACK_LIMIT.with(|t| t.get()), extra);
    EXTRA_STACK.with(|e| e.set(extra + STACK_SEGMENT));
    stacker::grow(STACK_SEGMENT, move || {
        let here = frame_address();
        STACK_LIMIT.with(|t| t.set(here.saturating_sub(STACK_SEGMENT) + STACK_RESERVE));
        f()
    })
}
#[cfg(not(all(feature = "more-stack", not(target_arch = "wasm32"))))]
#[cold]
fn on_more_stack(_f: impl FnOnce() -> R) -> R { Err(too_deep()) }
/// a typed entry's own test of the stack limit (the writer's typedStackChecked): a typed call names its entry
/// directly, so it passes no call() that would test for it
#[inline(always)]
pub fn typed_stack_check() -> bool { stack_check() }
/// a typed entry at the limit: goes on in more stack, or throws RangeError, as call() does, whatever it answers with
#[cold]
#[inline(never)]
pub fn typed_on_more_stack<T>(f: impl FnOnce() -> Result<T, V>) -> Result<T, V> {
    let mut out: Option<Result<T, V>> = None;
    let ran = on_more_stack(|| { out = Some(f()); Ok(V::Undef) });
    match out { Some(x) => x, None => Err(ran.err().unwrap_or_else(too_deep)) }
}
/// the lowest address of the running thread's stack, as the platform reports it (no extra crate: the C library's
/// own calls, declared here)
mod stack_bounds {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    pub fn low() -> Option<usize> {
        extern "C" {
            fn pthread_self() -> usize;
            fn pthread_getattr_np(t: usize, attr: *mut u8) -> i32;
            fn pthread_attr_getstack(attr: *const u8, addr: *mut *mut u8, size: *mut usize) -> i32;
            fn pthread_attr_destroy(attr: *mut u8) -> i32;
        }
        // pthread_attr_t is at most 64 bytes on these platforms; room to spare, aligned for any of its fields
        #[repr(C, align(16))]
        struct Attr([u8; 128]);
        let mut attr = Attr([0; 128]);
        let (mut addr, mut size) = (std::ptr::null_mut::<u8>(), 0usize);
        unsafe {
            if pthread_getattr_np(pthread_self(), attr.0.as_mut_ptr()) != 0 { return None; }
            let ok = pthread_attr_getstack(attr.0.as_ptr(), &mut addr, &mut size) == 0;
            pthread_attr_destroy(attr.0.as_mut_ptr());
            if ok && !addr.is_null() && size > 0 { Some(addr as usize) } else { None }
        }
    }
    #[cfg(target_vendor = "apple")]
    pub fn low() -> Option<usize> {
        extern "C" {
            fn pthread_self() -> usize;
            fn pthread_get_stackaddr_np(t: usize) -> usize;
            fn pthread_get_stacksize_np(t: usize) -> usize;
        }
        unsafe {
            let t = pthread_self();
            let (high, size) = (pthread_get_stackaddr_np(t), pthread_get_stacksize_np(t));
            if high == 0 || size == 0 || size > high { None } else { Some(high - size) }
        }
    }
    #[cfg(windows)]
    pub fn low() -> Option<usize> {
        #[link(name = "kernel32")]
        extern "system" { fn GetCurrentThreadStackLimits(low: *mut usize, high: *mut usize); }
        let (mut low, mut high) = (0usize, 0usize);
        unsafe { GetCurrentThreadStackLimits(&mut low, &mut high) };
        if low == 0 { None } else { Some(low) }
    }
    #[cfg(not(any(target_os = "linux", target_os = "android", target_vendor = "apple", windows)))]
    pub fn low() -> Option<usize> { None }
}

/// calling a function value (fn.call): a process of the model, a host callback, a native closure
#[inline]
pub fn call(f: &V, args: &[V]) -> R {
    GC_CALLS.with(|c| c.set(c.get() + 1));
    if !stack_check() { return on_more_stack(|| call(f, args)); }
    match f {
        V::Func(fv) => match &**fv {
            Func::Proc { skip_unless: Some(k), method: false, .. } if skips(k, args) => Ok(V::Undef),
            Func::Proc { f, bound, method: true, .. } => { let mut a = vec![V::Undef]; a.extend(args.iter().cloned()); f(bound, &a) }
            Func::Proc { f, bound, pid: Some(pid), .. } if bound.is_empty() => traced(pid, args, *f),
            Func::Proc { f, bound, .. } => f(bound, args),
            Func::Native(g) => g(args),
            Func::Host(h) => crate::bridge::host_call(*h, args),
            Func::Builtin(name) => call_builtin(name, args),
        },
        // a class value called: a class compiled to a plain function runs its constructor (List(...) without new)
        V::Obj(o) if o.borrow().class_of.is_some() => { let c = o.borrow().class_of.clone().unwrap(); if c.callable { class_new(c, args) } else { Err(type_error(&format!("Class constructor {} cannot be invoked without 'new'", c.name))) } }
        // a record type (Record({...})) called without new makes a record, as immutable-js's factory does
        V::Host(_) if crate::adapters::immutable::record_type_of(f).is_some() => crate::adapters::immutable::new_record(&crate::adapters::immutable::record_type_of(f).unwrap(), &arg(args, 0)),
        _ => Err(type_error(&format!("{} is not a function", to_str(f).unwrap_or_default()))),
    }
}
fn call_builtin(name: &str, args: &[V]) -> R { Err(type_error(&format!("{} is not callable as a value yet", name))) }

/// Array.prototype.map(fn): fn(item, index, array)
pub fn array_map(xs: &V, f: &V) -> R {
    let V::Arr(a) = xs else { return Err(type_error("map is not a function")) };
    // each item read as it stands when its turn comes, up to the length the list had at the start (no copy made first);
    // an item taken away meanwhile leaves its place undefined
    let len0 = a.borrow().len();
    let mut out = Vec::with_capacity(len0);
    for i in 0..len0 { let x = a.borrow().get(i).cloned(); out.push(match x { Some(x) => call(f, &[x, n(i as f64), xs.clone()])?, None => V::Undef }); }
    Ok(arr(out))
}

// ---- more of the vocabulary's functions (json-schema thread), each as the plain JavaScript writer spells it --------
/// has own(value, key): Object.hasOwn(value, key), a TypeError on null or undefined
pub fn has_own(v: &V, k: &V) -> R {
    let key = match v { V::Undef | V::Null => return Err(type_error("Cannot convert undefined or null to object")), _ => key_of(k)? };
    Ok(V::Bool(match v {
        V::Obj(o) => o.borrow().keys.iter().any(|x| **x == *key) || o.borrow().getters.iter().any(|(x, _, _)| *x == key),
        V::Arr(xs) => key == "length" || (is_index_key(&key) && key.parse::<usize>().map(|i| i < xs.borrow().len()).unwrap_or(false)),
        V::Str(t) => key == "length" || (is_index_key(&key) && key.parse::<usize>().map(|i| i < len16(t)).unwrap_or(false)),
        V::Func(_) => key == "name" || key == "length",
        _ => false,
    }))
}
/// concatenate(lists...): the lists' items in order, null unless every argument is a list
/// [...a, x, y] with the items written in the code: a's items, then these (no list made for them alone)
/// A location list kept as its parent and the keys added ([...parent, ...keys]), made into a list only when read (then
/// kept, so every read is the same list). Written by a closed copy (variants.mjs lazyLocations) for a record field
/// that is only ever built from the same field of the record it was given; the parent is a list made earlier and not
/// written after (the analysis's list facts), so the list made late holds what the early one would have held.
#[derive(Clone)]
pub enum Loc { V(V), Push(Rc<LocPush>) }
pub struct LocPush { parent: Loc, keys: [V; 2], n: u8, made: std::cell::OnceCell<V> }
impl From<V> for Loc { #[inline] fn from(v: V) -> Loc { Loc::V(v) } }
impl Loc {
    /// the list itself
    pub fn v(&self) -> V {
        match self {
            Loc::V(v) => v.clone(),
            Loc::Push(p) => p.made.get_or_init(|| concat_then(&[p.parent.v()], p.keys[..p.n as usize].to_vec())).clone(),
        }
    }
    fn listy(&self) -> bool { matches!(self, Loc::Push(_) | Loc::V(V::Arr(_))) }
    /// [...parent, ...keys]: kept as the two while the parent is a list, else made now from read() as the original does
    #[inline]
    pub fn then<const N: usize>(parent: Option<&Loc>, read: impl FnOnce() -> R, keys: [V; N]) -> Result<Loc, V> {
        match parent {
            Some(l) if l.listy() && N <= 2 => { let mut ks = [V::Undef, V::Undef]; for (i, k) in keys.into_iter().enumerate() { ks[i] = k; } // a parent list that is a value (the app's own list at the root, which the app may change after the call): its items
                // as they stand now, in a list of our own
                let parent = match l { Loc::V(V::Arr(xs)) => Loc::V(arr(xs.borrow().clone())), _ => l.clone() };
                Ok(Loc::Push(Rc::new(LocPush { parent, keys: ks, n: N as u8, made: std::cell::OnceCell::new() }))) }
            _ => Ok(Loc::V(concat_then(&[read()?], keys))),
        }
    }
}
pub fn concat_then<T: IntoIterator<Item = V>>(lists: &[V], tail: T) -> V where T::IntoIter: ExactSizeIterator {
    let tail = tail.into_iter();
    let room = tail.len() + lists.iter().map(|l| if let V::Arr(xs) = l { xs.borrow().len() } else { 0 }).sum::<usize>();
    let mut out = Vec::with_capacity(room);
    for l in lists { match l { V::Arr(xs) => out.extend(xs.borrow().iter().cloned()), _ => return V::Null } }
    out.extend(tail);
    arr(out)
}
pub fn concatenate(lists: &[V]) -> V {
    let mut out = Vec::with_capacity(lists.iter().map(|l| if let V::Arr(xs) = l { xs.borrow().len() } else { 0 }).sum());
    for l in lists { match l { V::Arr(xs) => out.extend(xs.borrow().iter().cloned()), _ => return V::Null } }
    arr(out)
}
/// destructure(value, key, text): the value an object pattern takes apart, V8's TypeError on null or undefined
pub fn destructure(v: &V, key: &V, text: &V) -> R {
    if !matches!(v, V::Undef | V::Null) { return Ok(v.clone()); }
    let what = if matches!(v, V::Undef) { "undefined" } else { "null" };
    let of = match text { V::Undef | V::Null => what.to_string(), t => to_str(t)? };
    let k = match key { V::Undef | V::Null => String::new(), k => to_str(k)? };
    Err(type_error(&if k.is_empty() { format!("Cannot destructure '{}' as it is {}.", of, what) } else { format!("Cannot destructure property '{}' of '{}' as it is {}.", k, of, what) }))
}
/// increment(value): a number or BigInt with one added, of the same kind
pub fn increment(v: &V) -> R { if let V::Num(x) = v { return Ok(V::Num(x + 1.0)); } if crate::adapters::js::is_bigint(v) { if let Some(r) = crate::adapters::js::bigint_op("add", v, &crate::adapters::js::bigint_from_i64(1)) { return r; } } Ok(n(to_num(v)? + 1.0)) }
/// JSON.stringify as text comparison needs it (undefined, functions and symbols give None)
pub fn json_text(v: &V) -> Result<Option<String>, V> { Ok(match json_stringify(v, &V::Undef)? { V::Str(t) => Some(t.to_string()), _ => None }) }
/// has item(list, item): whether an item of the list equals the item as JSON text
pub fn has_item(xs: &V, x: &V) -> R {
    let k = json_text(x)?;
    let items = match xs { V::Arr(a) => a.borrow().clone(), V::Undef | V::Null => vec![], _ => return Err(type_error("(xs || []).some is not a function")) };
    for y in &items { if json_text(y)? == k { return Ok(V::Bool(true)); } }
    Ok(V::Bool(false))
}
/// merge maps(maps): {...a, ...b}: later maps win, null adds nothing, a text its characters and a list its items by index
pub fn merge_maps(ms: &V) -> R {
    match ms { V::Arr(a) => { let items = a.borrow().clone(); merge_list(&items) } V::Undef | V::Null => merge_list(&[]), x => merge_list(&crate::adapters::immutable::values(x).unwrap_or_default()) }
}
/// merge maps of a list the writer spelled out ({...a, b: 1}): its items read where they are
pub fn merge_list(items: &[V]) -> R { merge_room(items, 0) }
/// {...a, k: v} with the keys written in the code: a's entries, then these (no object made for them alone)
/// where key `k` sits in a shared key list (objects of one shape share theirs, Keys): found once by name and kept with
/// the list held, so the same list (which, held twice, is never changed in place) answers by place after
#[inline]
fn shape_slot(keys: &Keys, k: &'static str) -> Option<usize> { shape_place(keys, k).flatten() }
/// as shape_slot, and Some(None) when the shared list lacks k (kept too: a list held twice never changes, so a key
/// it lacks stays lacking); None when there is no shared list to go by
#[inline]
fn shape_place(keys: &Keys, k: &'static str) -> Option<Option<usize>> {
    let rc = keys.rc()?;
    // (key text's address, key list's address, place): a plain table with nothing to drop, so reaching it is one
    // thread-local address; each list it names is kept alive by one count it holds (given back when replaced), so
    // an address there is never a list freed and made again
    thread_local! { static SLOTS: std::cell::UnsafeCell<[(usize, *const Vec<Rc<str>>, usize); 1024]> = const { std::cell::UnsafeCell::new([(0, std::ptr::null(), 0); 1024]) }; }
    let (pk, pl) = (k.as_ptr() as usize, Rc::as_ptr(rc));
    let at = ((pk >> 3) ^ (pl as usize >> 4)) & 1023;
    let hit = SLOTS.with(|t| { let slot = unsafe { &(*t.get())[at] }; if slot.0 == pk && slot.1 == pl { Some(slot.2) } else { None } });
    if let Some(i) = hit { return Some(if i == usize::MAX { None } else { Some(i) }); }
    let i = rc.iter().position(|x| &**x == k);
    unsafe { Rc::increment_strong_count(pl); }
    let old = SLOTS.with(|t| { let slot = unsafe { &mut (*t.get())[at] }; std::mem::replace(slot, (pk, pl, i.unwrap_or(usize::MAX))).1 });
    if !old.is_null() { unsafe { Rc::decrement_strong_count(old); } }
    Some(i)
}
/// {...p, a: x, b: y} for one plain object p whose key list is shared: the keys the result will have and where each
/// tail value goes are found once per (p's list, the tail's keys) and kept with both lists held, so the next object of
/// that shape is copied by place with no key compared
fn merge_shaped(items: &[V], tail: &mut Vec<(&'static str, V)>) -> Option<V> {
    let [V::Obj(src)] = items else { return None };
    let src = src.borrow();
    if !src.plain() && (src.class.is_some() || src.getters.len() > 0 || src.pobj.is_some() || src.proto.is_some()) { return None; }
    let rc = src.keys.rc()?;
    // the shape {...p, k: v} makes from p's shape, kept per (p's shape, the written keys): the keys are the writer's
    // constant texts, so a hit compares their addresses (their text only when two copies of one text meet)
    struct Hit { src: Rc<Vec<Rc<str>>>, tk: Vec<&'static str>, keys: Rc<Vec<Rc<str>>>, at: Vec<usize> }
    thread_local! { static MERGES: RefCell<Vec<Option<Hit>>> = RefCell::new((0..256).map(|_| None).collect()); }
    let first = tail.first().map_or(0, |(k, _)| k.as_ptr() as usize);
    let h = ((Rc::as_ptr(rc) as usize >> 4) ^ (first >> 3) ^ tail.len()) & 255;
    let same = |a: &str, b: &str| (a.as_ptr() == b.as_ptr() && a.len() == b.len()) || a == b;
    // the copy's values: p's in order, then each written value where its key stands
    let fill = |keys: &Rc<Vec<Rc<str>>>, at: &[usize], tail: &mut Vec<(&'static str, V)>| {
        let mut vals = Vec::with_capacity(keys.len());
        vals.extend(src.vals.iter().cloned());
        vals.resize(keys.len(), V::Undef);
        for ((_, v), &i) in tail.iter_mut().zip(at) { vals[i] = std::mem::replace(v, V::Undef); }
        let mut o = Obj::default(); o.keys = Keys::shared(keys); o.vals = vals;
        V::Obj(Rc::new(Marked::new(o)))
    };
    let hit = MERGES.with(|m| match &m.borrow()[h] {
        Some(x) if Rc::ptr_eq(&x.src, rc) && x.tk.len() == tail.len() && tail.iter().zip(&x.tk).all(|((k, _), t)| same(k, t)) => Some(fill(&x.keys, &x.at, &mut *tail)),
        _ => None,
    });
    if hit.is_some() { return hit; }
    if tail.iter().any(|(k, _)| is_index_key(k)) { return None; }
    let mut ks: Vec<Rc<str>> = rc.as_ref().clone();
    let mut at = Vec::with_capacity(tail.len());
    for (k, _) in tail.iter() { match ks.iter().position(|x| &**x == *k) { Some(i) => at.push(i), None => { ks.push(lit_key(k)); at.push(ks.len() - 1); } } }
    let keys = Rc::new(ks);
    let tk = tail.iter().map(|(k, _)| *k).collect();
    let made = fill(&keys, &at, &mut *tail);
    MERGES.with(|m| m.borrow_mut()[h] = Some(Hit { src: rc.clone(), tk, keys, at }));
    Some(made)
}
pub fn merge_then(items: &[V], mut tail: Vec<(&'static str, V)>) -> R {
    if let Some(r) = merge_shaped(items, &mut tail) { return Ok(r); }
    let r = merge_room(items, tail.len())?;
    if let V::Obj(o) = &r { let mut o = o.borrow_mut(); for (k, v) in tail { o.set_key(&lit_key(k), v); } }
    Ok(r)
}
fn merge_room(items: &[V], more: usize) -> R {
    let mut o = Obj::default();
    // {...p, k: v}: one plain object's keys and values copied as they stand (they hold no key twice, in order already)
    if let [V::Obj(src)] = items {
        let src = src.borrow();
        if src.class.is_none() && src.enum_acc.is_empty() {
            o.keys = src.keys.clone(); o.vals.reserve_exact(src.keys.len() + more);
            o.vals.extend(src.vals.iter().cloned());
            return Ok(V::Obj(Rc::new(Marked::new(o))));
        }
    }
    // room for every key at once (a key given twice leaves a little over)
    let room: usize = more + items.iter().map(|m| match m { V::Obj(x) => x.borrow().keys.len(), V::Arr(x) => x.borrow().len(), _ => 0 }).sum::<usize>();
    o.keys.reserve_exact(room); o.vals.reserve_exact(room);
    for m in items {
        match m {
            V::Undef | V::Null | V::Bool(_) | V::Num(_) | V::Func(_) => {}
            V::Str(t) => for (i, c) in u16s(t).iter().enumerate() { o.set(&i.to_string(), s(&from_u16(&[*c]))); },
            V::Arr(xs) => for (i, x) in xs.borrow().iter().enumerate() { o.set(&i.to_string(), x.clone()); },
            // an object literal's accessors are read (their getters called) where they stand among the keys
            V::Obj(r) if !r.borrow().enum_acc.is_empty() => { let ks = r.borrow().enum_keys(); for (k, acc) in ks { let x = if acc { own_virtual(m, &k, m)?.unwrap_or(V::Undef) } else { r.borrow().get(&k).unwrap_or(V::Undef) }; o.set_key(&k, x); } }
            V::Obj(src) => { let src = src.borrow(); for (k, x) in src.keys.iter().zip(&src.vals) { if src.class.is_some() && &**k == "message" { continue; } o.set_key(k, x.clone()); } }
            // a live JavaScript object (props React froze, a class instance of the caller's) spreads its own entries
            V::Host(_) if crate::adapters::js::js_ref_of(m).is_some() => for (k, x) in crate::adapters::js::ref_entries(m).unwrap()? { o.set(&k, x); },
            // an adapter's value spreads its own fields, which no translated library reads: nothing
            V::Host(_) => {}
        }
    }
    Ok(V::Obj(Rc::new(Marked::new(o))))
}
/// string of(value): String(value)
pub fn string_of(v: &V) -> R { Ok(s(&to_str(v)?)) }
const OBJECT_PROTO: &[&str] = &["constructor", "hasOwnProperty", "isPrototypeOf", "propertyIsEnumerable", "toLocaleString", "toString", "valueOf", "__proto__", "__defineGetter__", "__defineSetter__", "__lookupGetter__", "__lookupSetter__"];
/// has property(value, key): key in value (the prototype chain too), a TypeError on a value that is no object
/// a method or accessor of this class or a class above it (key in instance)
fn class_has(c: Option<Rc<Class>>, key: &str) -> bool {
    let mut cur = c;
    while let Some(c) = cur {
        if c.methods.iter().any(|(m, _)| *m == key) || class_accessor(&c, "get ", key).is_some() || class_accessor(&c, "set ", key).is_some() { return true; }
        cur = c.parent.map(|p| p());
    }
    false
}
pub fn has_property(v: &V, k: &V) -> R {
    match v {
        V::Obj(_) | V::Arr(_) | V::Func(_) | V::Host(_) => {}
        _ => return Err(type_error(&format!("Cannot use 'in' operator to search for '{}' in {}", to_str(k)?, to_str(v)?))),
    }
    let key = key_of(k)?;
    // the host's own values answer for themselves
    if let V::Func(f) = v { if matches!(&**f, Func::Host(_)) { return crate::bridge::host_global("__fn.has", &[v.clone(), s(&key)]); } }
    if let Some(r) = crate::adapters::js::js_ref_of(v) { return crate::bridge::host_global("__ref.has", &[n(r as f64), s(&key)]); }
    if matches!(has_own(v, k)?, V::Bool(true)) || OBJECT_PROTO.contains(&&*key) { return Ok(V::Bool(true)); }
    Ok(V::Bool(match v {
        V::Arr(_) => is_array_method(&key),
        V::Obj(o) => (o.borrow().class.is_some() && (key == "name" || key == "message" || key == "stack")) || on_chain(v, &key),
        V::Func(_) => ["apply", "bind", "call"].contains(&&*key),
        V::Host(_) => match crate::adapters::immutable::has_member(v, &key) { Some(b) => b, None => key == "size" || !matches!(read(v, k)?, V::Undef) },
        _ => false,
    }))
}
/// whether key is on an object's prototype chain past its own keys: its class's methods and accessors (a getter is
/// not called to tell), a class value's statics and prototype, a prototype object's keys and accessors
fn on_chain(v: &V, key: &str) -> bool {
    let mut cur = v.clone();
    for _ in 0..10_000 {
        let V::Obj(r) = &cur else { return false };
        {
            let ob = r.borrow();
            if ob.keys.iter().any(|k| &**k == key) || ob.getters.iter().any(|(k, _, _)| k == key) { return true; }
            if let Some(c) = &ob.proto { if c.member_of(key).is_some() { return true; } }
            if let Some(c) = &ob.proto_of { if c.member_of(key).is_some() || key == "constructor" { return true; } }
            if let Some(c) = &ob.class_of { if c.static_of(key).is_some() || key == "prototype" || key == "name" { return true; } }
        }
        cur = proto_of_value(&cur);
    }
    false
}
/// remainder(a, b): JavaScript's % (the sign follows a), BigInts too
pub fn remainder(a: &V, b: &V) -> R {
    if let Some(r) = crate::adapters::js::bigint_op("rem", a, b) { return r; }
    Ok(n(to_num(a)? % to_num(b)?))
}
/// a JavaScript bitwise operator on two numbers: ToInt32 of each side (ToUint32 for >>>'s left), the count mod 32;
/// BigInts go to the js adapter when it has the operator, else a TypeError as mixing would give
pub fn bitwise(op: &str, a: &V, b: &V) -> R {
    if let Some(r) = crate::adapters::js::bigint_op(op, a, b) { return r; }
    fn int32(x: f64) -> i32 { if !x.is_finite() { return 0; } let m = x.trunc().rem_euclid(4294967296.0); (m as u64 as u32) as i32 }
    let x = to_num(a)?;
    let y = if op == "~" { 0.0 } else { to_num(b)? };
    let (i, j) = (int32(x), int32(y));
    let c = (j as u32) & 31;
    Ok(n(match op {
        "&" => (i & j) as f64, "|" => (i | j) as f64, "^" => (i ^ j) as f64, "~" => (!i) as f64,
        "<<" => i.wrapping_shl(c) as f64, ">>" => (i >> c) as f64, ">>>" => ((i as u32) >> c) as f64,
        _ => return Err(type_error(&format!("no bitwise operator {}", op))),
    }))
}
/// keys of(value): Object.keys(value), a TypeError on null or undefined
pub fn keys_of(v: &V) -> R { crate::adapters::js::port("Object.keys", &[v.clone()]).unwrap() }
/// keys in(value): the keys for...in visits (own enumerable, in order); none for null or undefined
pub fn keys_in(v: &V) -> R {
    Ok(arr(match v {
        V::Obj(o) => { let o = o.borrow(); o.keys.iter().filter(|k| !(o.class.is_some() && &***k == "message") && !k.starts_with(crate::adapters::js::SYM_KEY)).map(|k| s(k)).collect() }
        V::Arr(xs) => (0..xs.borrow().len()).map(|i| s(&i.to_string())).collect(),
        V::Str(t) => (0..len16(t)).map(|i| s(&i.to_string())).collect(),
        // an Immutable.js value: its own fields and its prototypes' enumerable members, as the original's for...in visits
        V::Host(_) if crate::adapters::immutable::kind_of(v).is_some() => crate::adapters::imm_for_in::keys(crate::adapters::immutable::kind_of(v).unwrap().name()).unwrap_or(&[]).iter().map(|k| s(k)).collect(),
        V::Host(_) if crate::adapters::js::js_ref_of(v).is_some() => crate::adapters::js::ref_entries(v).unwrap()?.into_iter().map(|(k, _)| s(&k)).collect(),
        _ => vec![],
    }))
}
/// matches(text, pattern, flags?): new RegExp(pattern, flags).test(String(text)), JavaScript's regular expressions
pub fn matches_re(t: &V, p: &V, f: &V) -> R {
    let flags = match f { V::Undef => String::new(), x => to_str(x)? };
    let pat = to_str(p)?;
    for c in flags.chars() { if !"dgimsuvy".contains(c) || flags.matches(c).count() > 1 { return Err(error("SyntaxError", &format!("Invalid flags supplied to RegExp constructor '{}'", flags))); } }
    // a fresh RegExp's test starts at lastIndex 0: g changes nothing, y anchors the match at the start
    let sticky = flags.contains('y');
    let kept: String = flags.chars().filter(|c| "imsuv".contains(*c)).collect();
    let re = regex(&pat, &kept)?;
    let text = to_str(t)?;
    Ok(V::Bool(match re.find(&text) { Some(m) => !sticky || m.range().start == 0, None => false }))
}
/// to numeric(value): ToNumeric, as ++ and -- read their operand: a BigInt kept, anything else a number
pub fn to_numeric(v: &V) -> R { if let V::Num(_) = v { return Ok(v.clone()); } let p = prim(v)?; if crate::adapters::js::is_bigint(&p) { return Ok(p); } Ok(n(to_num(&p)?)) }
thread_local! { static APP: V = V::Obj(Rc::new(Marked::new(Obj::default()))); }
/// the model's app map: the library's module state, one object for the whole library
pub fn app_state() -> V { APP.with(|a| a.clone()) }
fn is_app(o: &Rc<Marked<Obj>>) -> bool { APP.with(|a| matches!(a, V::Obj(x) if Rc::ptr_eq(x, o))) }
// module state a call not reused reads while it runs (while any such call is running): each value read, with what it
// holds when first read (a list, record, Map or Set can change in place), as the call's answer depends on it
thread_local! { static MODULE_READS: RefCell<(u32, Vec<(Rc<str>, V, u64)>)> = const { RefCell::new((0, Vec::new())) }; }
fn module_read(k: &V, x: &V) {
    let (active, known) = MODULE_READS.with(|m| { let m = m.borrow(); (m.0 > 0, matches!(k, V::Str(key) if m.1.iter().any(|(q, _, _)| q == key))) });
    if !active || known { return; }
    let V::Str(key) = k else { unsteady(); return };
    let Some(sig) = held_cached(std::slice::from_ref(x)) else { unsteady(); return };
    MODULE_READS.with(|m| m.borrow_mut().1.push((key.clone(), x.clone(), sig)));
}
// the module state read is as it was: the same value, holding the same
fn module_same(reads: &[(Rc<str>, V, u64)]) -> bool {
    if reads.is_empty() { return true; }
    let now: Vec<Option<V>> = APP.with(|a| if let V::Obj(a) = a { let a = a.borrow(); reads.iter().map(|(k, _, _)| a.get(k)).collect() } else { vec![] });
    reads.iter().zip(now).all(|((_, x, sig), y)| y.is_some_and(|y| same_value(x, &y)) && held_cached(std::slice::from_ref(x)) == Some(*sig))
}

// ---- objects, methods ---------------------------------------------------------------------------------------------
/// a class method read as a value (obj.m): called later with the instance as `this`
pub fn bound_method(f: ProcFn, this: V, name: &str) -> V { native(move |args| { let mut a = vec![this.clone()]; a.extend(args.iter().cloned()); f(&[], &a) }) }
pub fn own_key(v: &V, k: &str) -> bool {
    match v { V::Obj(o) => o.borrow().get(k).is_some(), V::Arr(xs) => k == "length" || (is_index_key(k) && k.parse::<usize>().map(|i| i < xs.borrow().len()).unwrap_or(false)), _ => false }
}
/// value.put: o[k] = x (a TypeError on null or undefined, as JavaScript's)
pub fn put(o: &V, k: &V, x: V) -> Result<(), V> {
    match o {
        V::Obj(ob) => {
            let key = key_of(k)?;
            // module state set: an effect a reused answer would skip
            if is_app(ob) { unsteady(); }
            // an accessor (own or on the prototype chain) set through its setter
            if let Some(set) = setter_of(o, &key) { return call_with_this(&set, o, &[x], "", &key).map(|_| ()); }
            proto_touched(ob);
            // a class getter with no setter (its setter, if any, setter_of found) or a class value's static set, unless the object holds the key
            if !ob.borrow().keys.iter().any(|k| &**k == &*key) {
                let (proto, class_of) = { let b = ob.borrow(); (b.proto.clone(), b.class_of.clone()) };
                if let Some(c) = proto { if matches!(c.member(&key), ClassMember::Get(_) | ClassMember::SetOnly) { return Ok(()); } }
                if let Some(c) = class_of { if let Some((_, set, true)) = c.static_of(&key) { return match set { Some((f, t)) => call_static(f, t, o, &[x]).map(|_| ()), None => Ok(()) }; } }
            }
            // a frozen object's keys can't change, and one that isn't extensible gains none (strict code: TypeError)
            { let b = ob.borrow(); if b.integrity > 0 { let has = b.keys.iter().any(|k| **k == *key);
                if b.integrity >= 3 && has { return Err(type_error(&format!("Cannot assign to read only property '{}' of object", shown_key(k)))); }
                if !has { return Err(type_error(&format!("Cannot add property {}, object is not extensible", shown_key(k)))); } } }
            if gc_container(&x) { gc_suspect(o); }
            ob.borrow_mut().set(&key, x); Ok(())
        }
        V::Arr(xs) => {
            // a whole-number index written as a number (xs[i] = x): straight to its place, no key text made
            if let V::Num(i) = k { if *i >= 0.0 && i.fract() == 0.0 && *i < 4294967295.0 { let i = *i as usize; let mut xs = xs.borrow_mut(); if xs.len() <= i { xs.resize(i + 1, V::Undef); } xs[i] = x; return Ok(()); } }
            let key = key_of(k)?;
            if key == "length" { let l = to_num(&x)?; xs.borrow_mut().resize(l as usize, V::Undef); return Ok(()); }
            if is_index_key(&key) { if gc_container(&x) { gc_suspect(o); } let i: usize = key.parse().unwrap(); let mut xs = xs.borrow_mut(); while xs.len() <= i { xs.push(V::Undef); } xs[i] = x; return Ok(()); }
            // a named property on a list (a tagged template's strings.raw): kept beside the list, by its address
            drop(xs); set_arr_prop(o, &key, x); Ok(())
        }
        V::Undef | V::Null => Err(type_error(&format!("Cannot set properties of {} (setting '{}')", if matches!(o, V::Undef) { "undefined" } else { "null" }, shown_key(k)))),
        V::Host(_) => crate::adapters::host_put(o, &key_of(k)?, x),
        // a host function's property is written there, so the host's own code sees it (Component.muiName = ...)
        V::Func(f) if matches!(&**f, Func::Host(_)) => crate::bridge::host_global("__fn.set", &[o.clone(), s(&key_of(k)?), x]).map(|_| ()),
        V::Func(f) => { let key = key_of(k)?; let a = Rc::as_ptr(f) as *const u8 as usize; FN_PROPS.with(|m| { let mut m = m.borrow_mut(); held_entry(&mut m, a, o).1.set(&key, x); }); fn_props_touched(a); Ok(()) }
        // a primitive: strict code (modules, classes: library code) throws where non-strict code would drop the write
        V::Str(t) => Err(type_error(&format!("Cannot create property '{}' on string '{}'", shown_key(k), t))),
        V::Num(_) | V::Bool(_) => Err(type_error(&format!("Cannot create property '{}' on {} '{}'", shown_key(k), if matches!(o, V::Num(_)) { "number" } else { "boolean" }, to_str(o)?))),
    }
}
fn not_fn(text: &str, name: &str) -> V { type_error(&format!("{} is not a function", if text.is_empty() { name.to_string() } else { text.to_string() })) }
/// method.call: value.name(...args), with `?.` on the value (link) or on the call (call) where the original had it
/// a method call whose name is written in the code (o.name(...)): the place remembers the class it last met and the
/// method it found there, so a call on an object of that class without an own property of that name goes straight to
/// the method; anything else (an own property, another kind of value, a class without the method) is method_call's
pub struct MethodSite { pub key: &'static str, name: V, last: RefCell<Option<(Rc<Class>, Option<ProcFn>)>> }
impl MethodSite { pub fn new(key: &'static str) -> MethodSite { MethodSite { key, name: s_shared(key), last: RefCell::new(None) } } }
#[macro_export]
macro_rules! method_at { ($k:literal, $v:expr, $a:expr, $l:expr, $o:expr, $t:expr) => {{
    static S: $crate::rt::SiteKey = $crate::rt::SiteKey::new($k);
    let v: &$crate::rt::V = $v; let a: &[$crate::rt::V] = $a;
    $crate::rt::method_call_at($crate::rt::method_site(&S), v, a, $l, $o, $t)
}} }
#[inline]
pub fn method_call_at(site: &MethodSite, v: &V, args: &[V], link: bool, opt_call: bool, text: &str) -> R {
    if let V::Obj(o) = v {
        let found = {
            let ob = o.borrow();
            match &ob.proto {
                // no own property of that name (the key list's answer is kept per list: a shared list never changes)
                Some(c) if !matches!(shape_place(&ob.keys, site.key), Some(Some(_))) => {
                    // (the class is held, so its address is never another class's)
                    let hit = match &*site.last.borrow() { Some((k, f)) if Rc::ptr_eq(k, c) => Some(*f), _ => None };
                    match hit { Some(f) => f, None => { let f = c.method(site.key); *site.last.borrow_mut() = Some((c.clone(), f)); f } }
                }
                _ => None,
            }
        };
        if let Some(f) = found {
            return match args.len() {
                0 => f(&[], &[v.clone()]),
                1 => f(&[], &[v.clone(), args[0].clone()]),
                2 => f(&[], &[v.clone(), args[0].clone(), args[1].clone()]),
                3 => f(&[], &[v.clone(), args[0].clone(), args[1].clone(), args[2].clone()]),
                _ => { let mut a = Vec::with_capacity(args.len() + 1); a.push(v.clone()); a.extend(args.iter().cloned()); f(&[], &a) }
            };
        }
    }
    method_call(v, &site.name, args, link, opt_call, text)
}
pub fn method_call(v: &V, name: &V, args: &[V], link: bool, opt_call: bool, text: &str) -> R {
    if link && matches!(v, V::Undef | V::Null) { return Ok(V::Undef); }
    // m.get(k) / m.has(k) on a JavaScript Map: its own key index, without finding the method by name
    if let (V::Host(_), V::Str(n)) = (v, name) {
        if let Some(m) = crate::adapters::js::as_map(v) {
            match &**n { "get" => return Ok(crate::adapters::js::map_get(m, &arg(args, 0))), "has" => return Ok(crate::adapters::js::map_has(m, &arg(args, 0))), _ => {} }
        }
        // c.get(k) / c.has(k) on the data library's collection, its kind found at run time: read in place (as im_get)
        if args.len() == 1 && matches!(&**n, "get" | "has") && crate::adapters::immutable::kind_of(v).is_some() { return if &**n == "get" { crate::adapters::im_get(v, &args[0], text) } else { crate::adapters::im_has(v, &args[0], text) }; }
    }
    let key = key_of(name)?;
    if let V::Obj(o) = v {
        let (own, proto) = { let ob = o.borrow(); (ob.get(&key), ob.proto.clone()) };
        if let Some(f) = own { if matches!(f, V::Undef | V::Null) && opt_call { return Ok(V::Undef); } return call_with_this(&f, v, args, text, &key); }
        if let Some(c) = proto { match c.member_of(&key) { Some(Member::Method(f)) => { let mut a = vec![v.clone()]; a.extend(args.iter().cloned()); return f(&[], &a); } Some(Member::Accessor(get, _)) => { let g = match get { Some(f) => f(&[], &[v.clone()])?, None => V::Undef }; return call_with_this(&g, v, args, text, &key); } None => {} } }
        if o.borrow().class.is_some() && key == "toString" && find_member(v, &key)?.map_or(true, |f| matches!(&f, V::Func(x) if matches!(&**x, Func::Builtin(_)))) { return Ok(s(&to_str(v)?)); }
        if let Some(f) = find_member(v, &key)? { if !(matches!(f, V::Undef | V::Null) && opt_call) { return call_with_this(&f, v, args, text, &key); } }
        if key == "hasOwnProperty" { return Ok(V::Bool(own_key(v, &key_of(&arg(args, 0))?))); }
        if opt_call { return Ok(V::Undef); }
        return Err(not_fn(text, &key));
    }
    match v {
        V::Undef | V::Null => Err(type_error(&format!("Cannot read properties of {} (reading '{}')", if matches!(v, V::Undef) { "undefined" } else { "null" }, key))),
        // an item or a named property holding a function (fs[0](), xs.custom()): called with the list as this
        V::Arr(_) if !is_array_method(&key) => match read(v, name)? { f @ V::Func(_) => call_with_this(&f, v, args, text, &key), V::Undef | V::Null if opt_call => Ok(V::Undef), _ => crate::adapters::list_method(v, &key, args).unwrap_or_else(|| Err(not_fn(text, &key))) },
        // a built-in method takes the whole list (and any list or object handed to it): read whole where reads are kept
        V::Arr(_) => { if crate::adapters::reads::active() { crate::adapters::reads::on_whole(v); for a in args { crate::adapters::reads::on_whole(a); } } array_method(v, &key, args, text) }
        V::Str(t) => { units_offer(t); string_method(t, &key, args, text) }
        V::Num(x) if key == "toString" => num_to_radix(*x, &arg(args, 0)),
        V::Num(x) if key == "toFixed" => to_fixed(*x, &arg(args, 0)),
        V::Num(x) if key == "toPrecision" => to_precision(*x, &arg(args, 0)),
        V::Num(x) if key == "toExponential" => to_exponential(*x, &arg(args, 0)),
        V::Num(x) if key == "valueOf" => Ok(n(*x)),
        V::Num(x) if key == "toLocaleString" => Ok(s(&num_text(*x))),
        V::Host(_) => crate::adapters::host_method(v, &key, args, text),
        // a function's own property that is a function (a global's method, a static helper set on a function): called
        // with the function as this
        V::Func(_) if fn_prop(v, &key).is_some() => { let f = fn_prop(v, &key).unwrap(); if matches!(f, V::Undef | V::Null) && opt_call { return Ok(V::Undef); } call_with_this(&f, v, args, text, &key) }
        V::Func(_) if key == "call" => { let rest = if args.is_empty() { vec![] } else { args[1..].to_vec() }; call_with_this(v, &arg(args, 0), &rest, text, &key) }
        V::Func(_) if key == "apply" => call_with_this(v, &arg(args, 0), &spread(&arg(args, 1)), text, &key),
        // f.bind(this, ...a): a function calling f with that this and those arguments first (a host function keeps its
        // this, as performance.now.bind(performance) needs)
        // a host function's own method (Date.now, Promise.resolve ...): called by the host on that function
        V::Func(fv) if matches!(&**fv, Func::Host(_)) && !["call", "apply", "bind"].contains(&&*key) => { let mut a = vec![v.clone(), s(&key)]; a.extend(args.iter().cloned()); crate::bridge::host_global("__fn.method", &a) }
        V::Func(_) if key == "bind" => {
            let (f, this, first) = (v.clone(), arg(args, 0), if args.is_empty() { vec![] } else { args[1..].to_vec() });
            Ok(V::Func(Rc::new(Func::Native(Rc::new(move |rest: &[V]| { let mut a = first.clone(); a.extend(rest.iter().cloned()); call_with_this(&f, &this, &a, "bound function", "bind") })))))
        }
        // a function's own property (Object.getOwnPropertySymbols, a static set on a plain function)
        V::Func(_) => match member(v, &s(&key))? { f @ V::Func(_) => call_with_this(&f, v, args, text, &key), f @ V::Obj(_) if matches!(&f, V::Obj(o) if o.borrow().class_of.is_some()) => call_with_this(&f, v, args, text, &key), _ if opt_call => Ok(V::Undef), _ => Err(not_fn(text, &key)) },
        _ => if opt_call { Ok(V::Undef) } else { Err(not_fn(text, &key)) },
    }
}
fn call_with_this(f: &V, this: &V, args: &[V], text: &str, key: &str) -> R {
    GC_CALLS.with(|c| c.set(c.get() + 1));
    if !stack_check() { return on_more_stack(|| call_with_this(f, this, args, text, key)); }
    match f {
        V::Func(fv) => match &**fv {
            Func::Proc { f, bound, method: true, .. } => { let mut a = vec![this.clone()]; a.extend(args.iter().cloned()); f(bound, &a) }
            // a host function called on a receiver: called there with that this (performance.now needs its performance)
            Func::Host(_) if !matches!(this, V::Undef) => { let mut a = vec![f.clone(), this.clone()]; a.extend(args.iter().cloned()); crate::bridge::host_global("__fn.call", &a) }
            // a built-in method read as a value, called on a receiver (Object.prototype.toString.call(x), xs.map read off)
            Func::Builtin(name) => builtin_on(name, this, args),
            _ => call(f, args)
        },
        V::Obj(o) if o.borrow().class_of.is_some() => call(f, args),
        _ => Err(not_fn(text, key)),
    }
}
/// a built-in method on a receiver: Object.prototype's own (toString, hasOwnProperty ...), Function.prototype's
/// (call, apply, bind), else the receiver's method of that name (Array.prototype.map on an array)
pub fn builtin_on(name: &str, this: &V, args: &[V]) -> R {
    let key = name.rsplit('.').next().unwrap_or(name);
    match name {
        "Object.prototype.hasOwnProperty" | "Object.prototype.propertyIsEnumerable" => has_own(this, &arg(args, 0)),
        "Object.prototype.isPrototypeOf" => Ok(V::Bool(matches!(this, V::Obj(_)) && in_chain(&arg(args, 0), this))),
        "Object.prototype.valueOf" => Ok(this.clone()),
        "Object.prototype.toLocaleString" => Ok(s(&to_str(this)?)),
        "Object.prototype.toString" => Ok(s(&object_tag(this))),
        "Iterator.prototype.@@self" => Ok(this.clone()),
        "String.prototype.@@iterator" => Ok(crate::adapters::js::iterator_over(to_str(this)?.chars().map(|c| s(&c.to_string())).collect())),
        // an Array method on something array-like (Array.prototype.map.call("ab", f), on {length, 0: ...}): on its items
        // as a list, as the generic algorithms read them through length and indexes
        _ if name.starts_with("Array.prototype.") && !matches!(this, V::Arr(_)) && !matches!(this, V::Undef | V::Null) => {
            let len = to_num(&read(this, &s("length"))?)?; let len = if len.is_nan() || len < 0.0 { 0 } else { len.min(4294967295.0) as usize };
            let mut items = Vec::with_capacity(len); for i in 0..len { items.push(read(this, &n(i as f64))?); }
            method_call(&arr(items), &s(key), args, false, false, name)
        }
        _ => method_call(this, &s(key), args, false, false, name),
    }
}
/// Object.prototype.toString's "[object Tag]"
pub fn object_tag(v: &V) -> String {
    match v {
        V::Undef => "[object Undefined]".into(), V::Null => "[object Null]".into(),
        V::Bool(_) => "[object Boolean]".into(), V::Num(_) => "[object Number]".into(), V::Str(_) => "[object String]".into(),
        V::Arr(_) => "[object Array]".into(), V::Func(_) => "[object Function]".into(),
        V::Obj(o) if o.borrow().class_of.is_some() => "[object Function]".into(),
        V::Obj(o) if o.borrow().class.is_some() => "[object Error]".into(),
        V::Obj(_) => match find_member(v, "\u{0}sym:Symbol.toStringTag") { Ok(Some(V::Str(t))) => format!("[object {}]", t), _ => "[object Object]".into() },
        V::Host(_) if crate::adapters::intl::date_of(v).is_some() => "[object Date]".into(),
        V::Host(_) => match crate::adapters::js::text_of(v) { Some(t) if t.starts_with("[object ") => t, _ => if crate::adapters::js::is_bigint(v) { "[object BigInt]".into() } else { "[object Object]".into() } },
    }
}
fn rel_index(x: &V, len: usize, dflt: f64) -> Result<usize, V> { let l = len as f64; let x = match x { V::Undef => dflt, _ => { let v = to_num(x)?; if v.is_nan() { 0.0 } else { v.trunc() } } }; Ok((if x < 0.0 { (l + x).max(0.0) } else { x.min(l) }) as usize) }
/// Array.prototype methods
pub fn array_method(v: &V, key: &str, args: &[V], text: &str) -> R {
    let xs = match v { V::Arr(xs) => xs.clone(), _ => unreachable!() };
    let a = |i| arg(args, i);
    let items = || xs.borrow().clone();
    let cb = |f: &V, x: &V, i: usize| call(f, &[x.clone(), n(i as f64), v.clone()]);
    // a walk with a callback reads each item as it stands when its turn comes, up to the length the list had when the
    // walk began (as JavaScript does: no copy of the list is made first); an item the callback took away is not visited
    let len0 = xs.borrow().len();
    let at = |i: usize| xs.borrow().get(i).cloned();
    match key {
        "push" => { if args.iter().any(gc_container) { gc_suspect(v); } let mut b = xs.borrow_mut(); b.extend(args.iter().cloned()); Ok(n(b.len() as f64)) }
        "pop" => Ok(xs.borrow_mut().pop().unwrap_or(V::Undef)),
        "shift" => { let mut b = xs.borrow_mut(); Ok(if b.is_empty() { V::Undef } else { b.remove(0) }) }
        "unshift" => { let mut b = xs.borrow_mut(); for (i, x) in args.iter().enumerate() { b.insert(i, x.clone()); } Ok(n(b.len() as f64)) }
        "indexOf" => { let b = xs.borrow(); let st = rel_index(&a(1), b.len(), 0.0)?; Ok(n(b.iter().enumerate().skip(st).find(|(_, x)| strict_eq(x, &a(0))).map(|(i, _)| i as f64).unwrap_or(-1.0))) }
        "lastIndexOf" => { let b = xs.borrow(); Ok(n(b.iter().rposition(|x| strict_eq(x, &a(0))).map(|i| i as f64).unwrap_or(-1.0))) }
        "includes" => Ok(V::Bool(xs.borrow().iter().any(|x| same_value_zero(x, &a(0))))),
        "slice" => { let b = xs.borrow(); let st = rel_index(&a(0), b.len(), 0.0)?; let en = rel_index(&a(1), b.len(), b.len() as f64)?; Ok(arr(if st < en { b[st..en].to_vec() } else { vec![] })) }
        "splice" => { let mut b = xs.borrow_mut(); let st = rel_index(&a(0), b.len(), 0.0)?; let del = if args.len() < 2 { b.len() - st } else { (to_num(&a(1))?.max(0.0) as usize).min(b.len() - st) }; let out: Vec<V> = b.splice(st..st + del, args.iter().skip(2).cloned()).collect(); Ok(arr(out)) }
        "reverse" => { xs.borrow_mut().reverse(); Ok(v.clone()) }
        // copyWithin(target, start, end?): the items of [start, end) copied to target, as if copied out first
        "copyWithin" => { let mut b = xs.borrow_mut(); let len = b.len(); let to = rel_index(&a(0), len, 0.0)?; let st = rel_index(&a(1), len, 0.0)?; let en = rel_index(&a(2), len, len as f64)?; let part: Vec<V> = b[st..en.max(st)].to_vec(); for (i, x) in part.into_iter().enumerate() { if to + i >= len { break; } b[to + i] = x; } drop(b); Ok(v.clone()) }
        "fill" => { let mut b = xs.borrow_mut(); let st = rel_index(&a(1), b.len(), 0.0)?; let en = rel_index(&a(2), b.len(), b.len() as f64)?; for i in st..en.max(st) { b[i] = a(0); } drop(b); Ok(v.clone()) }
        "concat" => { let mut out = items(); for x in args { match x { V::Arr(ys) => out.extend(ys.borrow().iter().cloned()), _ => out.push(x.clone()) } } Ok(arr(out)) }
        "join" => string_join(v, &match a(0) { V::Undef => s(","), x => x }),
        "map" => array_map(v, &a(0)),
        "forEach" => { let f = a(0); for i in 0..len0 { let Some(x) = at(i) else { break }; cb(&f, &x, i)?; } Ok(V::Undef) }
        "filter" => { let f = a(0); let mut out = vec![]; for i in 0..len0 { let Some(x) = at(i) else { break }; if truthy(&cb(&f, &x, i)?) { out.push(x); } } Ok(arr(out)) }
        "some" => { let f = a(0); for i in 0..len0 { let Some(x) = at(i) else { break }; if truthy(&cb(&f, &x, i)?) { return Ok(V::Bool(true)); } } Ok(V::Bool(false)) }
        "every" => { let f = a(0); for i in 0..len0 { let Some(x) = at(i) else { break }; if !truthy(&cb(&f, &x, i)?) { return Ok(V::Bool(false)); } } Ok(V::Bool(true)) }
        "find" => { let f = a(0); for i in 0..len0 { let x = at(i).unwrap_or(V::Undef); if truthy(&cb(&f, &x, i)?) { return Ok(x); } } Ok(V::Undef) }
        "findIndex" => { let f = a(0); for i in 0..len0 { let x = at(i).unwrap_or(V::Undef); if truthy(&cb(&f, &x, i)?) { return Ok(n(i as f64)); } } Ok(n(-1.0)) }
        "reduce" => { let f = a(0); let mut i0 = 0; let mut acc = if args.len() >= 2 { a(1) } else { let Some(x) = at(0) else { return Err(type_error("Reduce of empty array with no initial value")) }; i0 = 1; x }; for i in i0..len0 { let Some(x) = at(i) else { break }; acc = call(&f, &[acc, x, n(i as f64), v.clone()])?; } Ok(acc) }
        "fill" => { let len = xs.borrow().len(); let st = rel_index(&a(1), len, 0.0)?; let en = rel_index(&a(2), len, len as f64)?; let mut b = xs.borrow_mut(); for x in b.iter_mut().take(en).skip(st) { *x = a(0); } drop(b); Ok(v.clone()) }
        "flatMap" => { let mut out = vec![]; for (i, x) in items().iter().enumerate() { match cb(&a(0), x, i)? { V::Arr(ys) => out.extend(ys.borrow().iter().cloned()), y => out.push(y) } } Ok(arr(out)) }
        "reduceRight" => { let it = items(); let mut acc = if args.len() >= 2 { a(1) } else { match it.last() { Some(x) => x.clone(), None => return Err(type_error("Reduce of empty array with no initial value")) } }; let skip = if args.len() >= 2 { 0 } else { 1 }; for (i, x) in it.iter().enumerate().rev().skip(skip) { acc = call(&a(0), &[acc, x.clone(), n(i as f64), v.clone()])?; } Ok(acc) }
        "flat" => { let mut out = vec![]; for x in items() { match &x { V::Arr(ys) => out.extend(ys.borrow().iter().cloned()), _ => out.push(x) } } Ok(arr(out)) }
        "at" => { let b = xs.borrow(); let i = to_num(&a(0))?.trunc(); let i = if i < 0.0 { b.len() as f64 + i } else { i }; Ok(if i >= 0.0 && (i as usize) < b.len() { b[i as usize].clone() } else { V::Undef }) }
        "sort" => {
            let it = items(); let cmp = a(0); let mut err = None;
            let mut idx: Vec<usize> = (0..it.len()).collect();
            stable_sort_by(&mut idx, |&i, &j| { if err.is_some() { return std::cmp::Ordering::Equal; } let (x, y) = (&it[i], &it[j]);
                use std::cmp::Ordering::*;
                if matches!(x, V::Undef) || matches!(y, V::Undef) { return match (matches!(x, V::Undef), matches!(y, V::Undef)) { (true, true) => Equal, (true, false) => Greater, _ => Less }; }
                let r = if matches!(cmp, V::Undef) { (|| -> Result<std::cmp::Ordering, V> { Ok(u16s(&to_str(x)?).cmp(&u16s(&to_str(y)?))) })() } else { call(&cmp, &[x.clone(), y.clone()]).and_then(|r| to_num(&r)).map(|r| if r > 0.0 { Greater } else if r < 0.0 { Less } else { Equal }) };
                match r { Ok(o) => o, Err(e) => { err = Some(e); Equal } } });
            if let Some(e) = err { return Err(e); }
            *xs.borrow_mut() = idx.into_iter().map(|i| it[i].clone()).collect(); Ok(v.clone())
        }
        "keys" => Ok(crate::adapters::js::iterator_over((0..xs.borrow().len()).map(|i| n(i as f64)).collect())),
        "values" => Ok(crate::adapters::js::iterator_over(items())),
        "entries" => Ok(crate::adapters::js::iterator_over(items().into_iter().enumerate().map(|(i, x)| arr(vec![n(i as f64), x])).collect())),
        "toString" => Ok(s(&to_str(v)?)),
        // ES2023's from-the-end searches and copying methods (the list itself unchanged)
        "findLast" | "findLastIndex" => {
            let f = a(0); if !matches!(f, V::Func(_)) { return Err(type_error(&format!("{} is not a function", shown_value(&f)))); }
            let it = items();
            for i in (0..it.len()).rev() { if truthy(&cb(&f, &it[i], i)?) { return Ok(if key == "findLast" { it[i].clone() } else { n(i as f64) }); } }
            Ok(if key == "findLast" { V::Undef } else { n(-1.0) })
        }
        "toSorted" => {
            let f = a(0); if !matches!(f, V::Undef | V::Func(_)) { return Err(type_error(&format!("The comparison function must be either a function or undefined: {}", to_str(&f).unwrap_or_default()))); }
            let copy = arr(items()); array_method(&copy, "sort", args, text)
        }
        "toReversed" => { let mut it = items(); it.reverse(); Ok(arr(it)) }
        "toSpliced" => {
            let mut it = items(); let st = rel_index(&a(0), it.len(), 0.0)?;
            let del = match args.len() { 0 => 0, 1 => it.len() - st, _ => { let d = to_num(&a(1))?; (if d.is_nan() { 0.0 } else { d.trunc().max(0.0) }).min((it.len() - st) as f64) as usize } };
            it.splice(st..st + del, args.iter().skip(2).cloned()); Ok(arr(it))
        }
        "with" => {
            let mut it = items(); let r = to_num(&a(0))?; let r = if r.is_nan() { 0.0 } else { r.trunc() };
            let i = if r >= 0.0 { r } else { it.len() as f64 + r };
            if i < 0.0 || i >= it.len() as f64 { return Err(error("RangeError", &format!("Invalid index : {}", num_text(r)))); }
            it[i as usize] = a(1); Ok(arr(it))
        }
        _ => Err(not_fn(text, key)),
    }
}
/// a value as V8 names it in a TypeError ("number 3 is not a function", "#<Object>")
fn shown_value(v: &V) -> String {
    match v { V::Str(t) => format!("\"{}\"", t), V::Obj(_) => "#<Object>".into(), V::Arr(_) => to_str(v).unwrap_or_default(), V::Num(_) => format!("number {}", to_str(v).unwrap_or_default()), V::Bool(_) => format!("boolean {}", to_str(v).unwrap_or_default()), _ => to_str(v).unwrap_or_default() }
}
/// String.prototype methods
pub fn string_method(t: &str, key: &str, args: &[V], text: &str) -> R {
    let a = |i| arg(args, i);
    let u = || units(t);
    match key {
        "substring" => { let len = len16(t) as f64; let cl = |x: &V, d: f64| -> Result<f64, V> { Ok(match x { V::Undef => d, _ => { let v = to_num(x)?; if v.is_nan() { 0.0 } else { v.trunc().max(0.0).min(len) } } }) }; let (mut st, mut en) = (cl(&a(0), 0.0)?, cl(&a(1), len)?); if st > en { std::mem::swap(&mut st, &mut en); } Ok(s(&from_u16(&u()[st as usize..en as usize]))) }
        // String.prototype.substr (Annex B): from start (negative = from the end), length code units
        "substr" => { let len = len16(t) as f64; let int = |x: &V, d: f64| -> Result<f64, V> { Ok(match x { V::Undef => d, _ => { let v = to_num(x)?; if v.is_nan() { 0.0 } else { v.trunc() } } }) }; let st = int(&a(0), 0.0)?; let st = if st < 0.0 { (len + st).max(0.0) } else { st.min(len) }; let en = (st + int(&a(1), len)?.max(0.0)).min(len); Ok(s(&if st >= en { String::new() } else { from_u16(&u()[st as usize..en as usize]) })) }
        "slice" => Ok(s(&slice16(t, match a(0) { V::Undef => 0.0, x => to_num(&x)? }, match a(1) { V::Undef => None, x => Some(to_num(&x)?) }))),
        "indexOf" => { let h = u(); let nd = u16s(&to_str(&a(0))?); let st = match a(1) { V::Undef => 0, x => (to_num(&x)?.max(0.0) as usize).min(h.len()) }; Ok(n((st..=h.len().saturating_sub(nd.len())).find(|&i| h.len() >= nd.len() && h[i..i + nd.len()] == nd[..]).map(|i| i as f64).unwrap_or(-1.0))) }
        "lastIndexOf" => { let h = u(); let nd = u16s(&to_str(&a(0))?); Ok(n((0..=h.len().saturating_sub(nd.len())).rev().find(|&i| h.len() >= nd.len() && h[i..i + nd.len()] == nd[..]).map(|i| i as f64).unwrap_or(-1.0))) }
        "startsWith" => starts_with(&s(t), &a(0)), "endsWith" => ends_with(&s(t), &a(0)), "includes" => contains(&s(t), &a(0)),
        "toLowerCase" => Ok(s(&t.to_lowercase())), "toUpperCase" => Ok(s(&t.to_uppercase())),
        "trim" => Ok(s(t.trim())), "trimStart" => Ok(s(t.trim_start())), "trimEnd" => Ok(s(t.trim_end())),
        // split(sep, limit?): at most ToUint32(limit) pieces
        "split" => { let r = split(&s(t), &a(0))?; match a(1) { V::Undef => Ok(r), l => { let l = to_num(&l)?; let l = if l.is_finite() { l.trunc().rem_euclid(4294967296.0) as usize } else { 0 }; if let V::Arr(xs) = &r { xs.borrow_mut().truncate(l); } Ok(r) } } }
        "match" => crate::adapters::js::string_match(t, &a(0)),
        "charAt" => { let h = u(); let i = to_num(&a(0)).unwrap_or(0.0); Ok(s(&if i >= 0.0 && (i as usize) < h.len() { from_u16(&h[i as usize..i as usize + 1]) } else { String::new() })) }
        "charCodeAt" => { let h = u(); let i = match a(0) { V::Undef => 0.0, x => to_num(&x)? }; Ok(n(if i >= 0.0 && (i as usize) < h.len() { h[i as usize] as f64 } else { f64::NAN })) }
        "repeat" => Ok(s(&t.repeat(to_num(&a(0))?.max(0.0) as usize))),
        "padStart" | "padEnd" => { let w = to_num(&a(0))? as usize; let fill = match a(1) { V::Undef => " ".to_string(), x => to_str(&x)? }; let l = len16(t); if w <= l || fill.is_empty() { return Ok(s(t)); } let need = w - l; let pad: String = fill.chars().cycle().take(need).collect(); Ok(s(&if key == "padStart" { pad + t } else { t.to_string() + &pad })) }
        "localeCompare" => Ok(n(match locale_compare(t, &to_str(&a(0))?) { std::cmp::Ordering::Less => -1.0, std::cmp::Ordering::Equal => 0.0, _ => 1.0 })),
        "replace" | "replaceAll" => crate::adapters::js::string_replace(t, &a(0), &a(1), key == "replaceAll"),
        "toString" | "valueOf" => Ok(s(t)),
        "concat" => { let mut out = t.to_string(); for x in args { out.push_str(&to_str(x)?); } Ok(s(&out)) }
        "at" => { let h = u(); let r = to_num(&a(0))?; let r = if r.is_nan() { 0.0 } else { r.trunc() }; let i = if r >= 0.0 { r } else { h.len() as f64 + r }; Ok(if i >= 0.0 && i < h.len() as f64 { s(&from_u16(&h[i as usize..i as usize + 1])) } else { V::Undef }) }
        "codePointAt" => {
            let h = u(); let p = to_num(&a(0))?; let p = if p.is_nan() { 0.0 } else { p.trunc() };
            if p < 0.0 || p >= h.len() as f64 { return Ok(V::Undef); }
            let i = p as usize; let c = h[i];
            Ok(n(if (0xD800..0xDC00).contains(&c) && i + 1 < h.len() && (0xDC00..0xE000).contains(&h[i + 1]) { (((c as u32 - 0xD800) << 10) + (h[i + 1] as u32 - 0xDC00) + 0x10000) as f64 } else { c as f64 }))
        }
        "search" => crate::adapters::js::string_search(t, &a(0)),
        // Unicode normalization is the host's own (its tables are the engine's): asked of it, the form checked here
        "normalize" => {
            let f = match a(0) { V::Undef => "NFC".to_string(), x => to_str(&x)? };
            if !["NFC", "NFD", "NFKC", "NFKD"].contains(&f.as_str()) { return Err(error("RangeError", "The normalization form should be one of NFC, NFD, NFKC, NFKD.")); }
            if t.is_ascii() { return Ok(s(t)); }
            crate::bridge::host_global("__string.normalize", &[s(t), s(&f)])
        }
        _ => Err(not_fn(text, key)),
    }
}

/// JSON.stringify(value, replacer?, space?), as JavaScript writes it (toJSON first, undefined and functions left out)
pub fn json_stringify(v: &V, space: &V) -> R {
    let indent = match space { V::Num(x) => " ".repeat((*x).max(0.0).min(10.0) as usize), V::Str(t) => t.chars().take(10).collect(), _ => String::new() };
    // the text is written into one buffer as the value is walked (no text per part, joined afterwards); the objects
    // being written, outermost first, with the step that led into each, worked out as words only for a cycle's message
    #[derive(Clone)]
    enum Edge { Root, Index(usize), Prop(Rc<str>) }
    fn edge_text(e: &Edge) -> String { match e { Edge::Root => String::new(), Edge::Index(i) => format!("index {}", i), Edge::Prop(k) => format!("property '{}'", k) } }
    fn ctor_of(v: &V) -> String { match v { V::Obj(o) => { let ob = o.borrow(); ob.proto.as_ref().map(|c| c.name.to_string()).or_else(|| ob.class.clone()).unwrap_or_else(|| "Object".into()) } _ => "Array".into() } }
    // V8's message for a cycle: where it starts, each step inside it (past three: the first two, ..., the last), and the
    // key that closes it
    fn circular(seen: &[(usize, V, Edge)], at: usize, key: &str) -> V {
        let mut m = format!("Converting circular structure to JSON\n    --> starting at object with constructor '{}'", ctor_of(&seen[at].1));
        let inner = &seen[at + 1..];
        let line = |e: &(usize, V, Edge)| format!("\n    |     {} -> object with constructor '{}'", edge_text(&e.2), ctor_of(&e.1));
        if inner.len() > 3 { m.push_str(&line(&inner[0])); m.push_str(&line(&inner[1])); m.push_str("\n    |     ..."); m.push_str(&line(&inner[inner.len() - 1])); } else { for e in inner { m.push_str(&line(e)); } }
        m.push_str(&format!("\n    --- {} closes the circle", key));
        type_error(&m)
    }
    // a JSON string: text with nothing to escape is copied whole; text without stand-ins for lone surrogates is
    // escaped character by character; only text holding a stand-in is read as UTF-16 units
    fn quote(t: &str, b: &mut String) {
        b.push('"');
        let bytes = t.as_bytes();
        if !bytes.iter().any(|&c| c < 0x20 || c == b'"' || c == b'\\' || c == 0xF4) { b.push_str(t); b.push('"'); return; }
        if !bytes.contains(&0xF4) {
            for c in t.chars() {
                match c {
                    '"' => b.push_str("\\\""), '\\' => b.push_str("\\\\"), '\u{8}' => b.push_str("\\b"), '\u{c}' => b.push_str("\\f"), '\n' => b.push_str("\\n"), '\r' => b.push_str("\\r"), '\t' => b.push_str("\\t"),
                    c if (c as u32) < 0x20 => { use std::fmt::Write; let _ = write!(b, "\\u{:04x}", c as u32); }
                    c => b.push(c),
                }
            }
            b.push('"'); return;
        }
        let u: Vec<u16> = u16s(t); let mut i = 0;
        while i < u.len() {
            let c = u[i];
            match c {
                0x22 => b.push_str("\\\""), 0x5c => b.push_str("\\\\"), 0x08 => b.push_str("\\b"), 0x0c => b.push_str("\\f"), 0x0a => b.push_str("\\n"), 0x0d => b.push_str("\\r"), 0x09 => b.push_str("\\t"),
                c if c < 0x20 => b.push_str(&format!("\\u{:04x}", c)),
                c if (0xD800..0xDC00).contains(&c) && i + 1 < u.len() && (0xDC00..0xE000).contains(&u[i + 1]) => { b.push_str(&String::from_utf16_lossy(&u[i..i + 2])); i += 1; }
                c if (0xD800..0xE000).contains(&c) => b.push_str(&format!("\\u{:04x}", c)),
                c => b.push_str(&String::from_utf16_lossy(&[c])),
            }
            i += 1;
        }
        b.push('"');
    }
    fn nl(b: &mut String, ind: &str, depth: usize) { if !ind.is_empty() { b.push('\n'); for _ in 0..depth { b.push_str(ind); } } }
    // writes v at the given depth; false (nothing written) for undefined and functions
    fn go(v: &V, ind: &str, depth: usize, seen: &mut Vec<(usize, V, Edge)>, edge: Edge, b: &mut String) -> Result<bool, V> {
        let made;
        let v = if crate::adapters::immutable::is_imm(v) { made = crate::adapters::immutable::method(v, "toJSON", &[], "")?; &made }
            else if let V::Obj(o) = v { let f = o.borrow().get("toJSON"); if let Some(f @ V::Func(_)) = f { made = call_with_this(&f, v, &[], "toJSON", "toJSON")?; &made } else { v } }
            else { v };
        match v {
            V::Undef | V::Func(_) => return Ok(false),
            V::Null => b.push_str("null"), V::Bool(x) => b.push_str(if *x { "true" } else { "false" }),
            V::Num(x) => if x.is_finite() { push_num(b, *x) } else { b.push_str("null") },
            V::Str(t) => quote(t, b),
            V::Arr(xs) => {
                let p = Rc::as_ptr(xs) as usize; if let Some(i) = seen.iter().position(|e| e.0 == p) { return Err(circular(seen, i, &edge_text(&edge))); } seen.push((p, v.clone(), edge));
                // (the length read once, each item read as it is reached, as JavaScript does)
                let n = xs.borrow().len();
                if n == 0 { b.push_str("[]"); } else {
                    b.push('[');
                    for i in 0..n { if i > 0 { b.push(','); } nl(b, ind, depth + 1); let x = xs.borrow().get(i).cloned().unwrap_or(V::Undef); if !go(&x, ind, depth + 1, seen, Edge::Index(i), b)? { b.push_str("null"); } }
                    nl(b, ind, depth); b.push(']');
                }
                seen.pop();
            }
            V::Obj(o) => {
                let p = Rc::as_ptr(o) as usize; if let Some(i) = seen.iter().position(|e| e.0 == p) { return Err(circular(seen, i, &edge_text(&edge))); }
                seen.push((p, v.clone(), edge));
                let (keys, vals) = { let ob = o.borrow(); (ob.keys.clone(), ob.vals.clone()) };
                b.push('{');
                let mut any = false;
                for (k, x) in keys.iter().zip(vals.iter()) {
                    if k.starts_with(crate::adapters::js::SYM_KEY) { continue; }
                    let at = b.len();
                    if any { b.push(','); }
                    nl(b, ind, depth + 1); quote(k, b); b.push(':'); if !ind.is_empty() { b.push(' '); }
                    if go(x, ind, depth + 1, seen, Edge::Prop(k.clone()), b)? { any = true; } else { b.truncate(at); }
                }
                if any { nl(b, ind, depth); }
                b.push('}');
                seen.pop();
            }
            V::Host(_) if crate::adapters::js::is_bigint(v) => return Err(type_error("Do not know how to serialize a BigInt")),
            V::Host(_) => { match crate::adapters::js::host_json(v) { Some(t) => b.push_str(&t), None => b.push_str("{}") } }
        }
        Ok(true)
    }
    let mut seen: Vec<(usize, V, Edge)> = vec![];
    let mut b = String::new();
    Ok(if go(v, &indent, 0, &mut seen, Edge::Root, &mut b)? { s(&b) } else { V::Undef })
}

/// encodeURIComponent: every character but letters, digits and -_.!~*'() as %XX of its UTF-8 bytes (URIError on a lone surrogate)
pub fn encode_uri_component(v: &V) -> R {
    let t = to_str(v)?;
    let mut out = String::new();
    for b in t.bytes() { if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) { out.push(b as char); } else { out.push_str(&format!("%{:02X}", b)); } }
    Ok(s(&out))
}

/// String.prototype.localeCompare as ICU's root collation orders text (what V8 uses with no locale): spaces and
/// punctuation first in ICU's order, then digits, then letters; letters compare without case first, and lower case
/// sorts before upper case only when the texts are otherwise equal. Non-ASCII letters compare by their lower case.
pub fn locale_compare(a: &str, b: &str) -> std::cmp::Ordering {
    const PUNCT: &str = " _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";
    fn primary(c: char) -> (u8, u32) {
        if let Some(i) = PUNCT.find(c) { return (0, i as u32); }
        if c.is_whitespace() { return (0, 0); }
        if c.is_ascii_digit() { return (1, c as u32); }
        if c.is_alphabetic() { return (2, c.to_lowercase().next().unwrap_or(c) as u32); }
        (0, 1000 + c as u32)
    }
    let (pa, pb): (Vec<_>, Vec<_>) = (a.chars().map(primary).collect(), b.chars().map(primary).collect());
    match pa.cmp(&pb) {
        std::cmp::Ordering::Equal => {
            // tertiary: lower case before upper case, position by position
            let ta: Vec<bool> = a.chars().map(|c| c.is_uppercase()).collect();
            let tb: Vec<bool> = b.chars().map(|c| c.is_uppercase()).collect();
            ta.cmp(&tb)
        }
        o => o,
    }
}
/// A closure that names a variable not set yet when the function value is made (const register = {toJSON() { return f(register) }})
/// reads it when it runs, as JavaScript's closures do: the function value holds this cell, which each assignment of the
/// variable after that point fills; the closure's head reads through it (values already set are bound as they are)
pub struct LateCell(pub Marked<V>);
impl Host for LateCell { fn kind(&self) -> &'static str { "late" } fn as_any(&self) -> &dyn std::any::Any { self } }
pub fn late_cell() -> Rc<LateCell> { Rc::new(LateCell(Marked::new(V::Undef))) }
/// the bound value for a variable a function value captures: the cell while the variable is still unset, else its value
pub fn late_cap(v: &V, cell: &Rc<LateCell>) -> V { if matches!(v, V::Undef) { V::Host(cell.clone()) } else { v.clone() } }
pub fn late_set(cell: &Rc<LateCell>, v: &V) { *cell.0.borrow_mut() = v.clone(); }
/// a bound value as the closure reads it: through a late cell, else as it is
#[inline]
pub fn bound_arg(bound: &[V], i: usize) -> V {
    match bound.get(i) { Some(V::Host(h)) => match h.as_any().downcast_ref::<LateCell>() { Some(c) => c.0.borrow().clone(), None => V::Host(h.clone()) }, Some(v) => v.clone(), None => V::Undef }
}

/// a bound value lent for the length of the call: the value itself, or (bound late, or absent) what `hold` is given
#[inline]
pub fn bound_lent<'a>(bound: &'a [V], i: usize, hold: &'a mut V) -> &'a V {
    match bound.get(i) { Some(V::Host(_)) => { *hold = bound_arg(bound, i); hold }, Some(v) => v, None => hold }
}
/// a stable merge sort that never panics, whatever the comparator answers (Array.prototype.sort accepts an
/// inconsistent comparator, e.g. () => Math.random() - 0.5; Rust's slice sort may panic on one since 1.81)
pub fn stable_sort_by<T: Clone, F: FnMut(&T, &T) -> std::cmp::Ordering>(xs: &mut Vec<T>, mut cmp: F) {
    fn go<T: Clone, F: FnMut(&T, &T) -> std::cmp::Ordering>(xs: &[T], cmp: &mut F) -> Vec<T> {
        if xs.len() <= 1 { return xs.to_vec(); }
        let mid = xs.len() / 2;
        let (a, b) = (go(&xs[..mid], cmp), go(&xs[mid..], cmp));
        let (mut i, mut j, mut out) = (0, 0, Vec::with_capacity(xs.len()));
        while i < a.len() && j < b.len() { if cmp(&b[j], &a[i]) == std::cmp::Ordering::Less { out.push(b[j].clone()); j += 1; } else { out.push(a[i].clone()); i += 1; } }
        out.extend_from_slice(&a[i..]); out.extend_from_slice(&b[j..]); out
    }
    let sorted = go(xs, &mut cmp); *xs = sorted;
}

// properties set on a function value (validateValue.errors = ...), as JavaScript functions are objects: kept beside
// the function, by its address, with the function itself so the address stays its own
/// a value a side table is keyed by, held weakly: its allocation stays (so its address is not taken by another value)
/// but the value itself, and the table's entry for it, go once nothing else holds it
pub enum Held { A(std::rc::Weak<Marked<Vec<V>>>), F(std::rc::Weak<Func>), V(V) }
impl Held {
    pub fn of(v: &V) -> Held { match v { V::Arr(a) => Held::A(Rc::downgrade(a)), V::Func(f) => Held::F(Rc::downgrade(f)), x => Held::V(x.clone()) } }
    pub fn alive(&self) -> bool { match self { Held::A(w) => w.strong_count() > 0, Held::F(w) => w.strong_count() > 0, Held::V(_) => true } }
}
/// a side table's new entry, after sweeping out the entries of values dropped since (every 256 new entries)
fn held_entry<'a>(m: &'a mut std::collections::HashMap<usize, (Held, Obj), KeyHash>, a: usize, v: &V) -> &'a mut (Held, Obj) {
    if !m.contains_key(&a) && m.len() % 256 == 255 { m.retain(|_, (h, _)| h.alive()); }
    m.entry(a).or_insert_with(|| (Held::of(v), Obj::default()))
}
thread_local! { pub static ARR_PROPS: RefCell<std::collections::HashMap<usize, (Held, Obj), KeyHash>> = RefCell::new(Default::default()); }
fn arr_addr(v: &V) -> Option<usize> { if let V::Arr(r) = v { Some(Rc::as_ptr(r) as *const u8 as usize) } else { None } }
/// a named (not index) property of a list, as JavaScript arrays carry them
pub fn arr_prop(v: &V, k: &str) -> Option<V> { let a = arr_addr(v)?; ARR_PROPS.with(|m| m.borrow().get(&a).and_then(|(_, o)| o.get(k))) }
pub fn set_arr_prop(v: &V, k: &str, x: V) { if let Some(a) = arr_addr(v) { ARR_PROPS.with(|m| { let mut m = m.borrow_mut(); held_entry(&mut m, a, v).1.set(k, x); }); } }
pub fn arr_props(v: &V) -> Vec<(String, V)> { let Some(a) = arr_addr(v) else { return vec![] }; ARR_PROPS.with(|m| m.borrow().get(&a).map(|(_, o)| o.keys.iter().map(|k| k.to_string()).zip(o.vals.iter().cloned()).collect()).unwrap_or_default()) }
// functions whose properties changed since the bridge last looked (by address), so a call sends only those
thread_local! { static FN_PROPS_TOUCHED: RefCell<Vec<usize>> = RefCell::new(Vec::new()); }
#[inline] pub fn fn_props_touched(a: usize) { FN_PROPS_TOUCHED.with(|t| t.borrow_mut().push(a)); }
pub fn fn_props_take() -> Vec<usize> { FN_PROPS_TOUCHED.with(|t| { let mut t = t.borrow_mut(); t.sort_unstable(); t.dedup(); std::mem::take(&mut *t) }) }
thread_local! { pub static FN_PROPS: RefCell<std::collections::HashMap<usize, (Held, Obj), KeyHash>> = RefCell::new(Default::default()); }
pub fn fn_prop(f: &V, k: &str) -> Option<V> { if let V::Func(r) = f { let a = Rc::as_ptr(r) as *const u8 as usize; FN_PROPS.with(|m| m.borrow().get(&a).and_then(|(_, o)| o.get(k))) } else { None } }
pub fn fn_props(f: &V) -> Option<Vec<(String, V)>> { if let V::Func(r) = f { let a = Rc::as_ptr(r) as *const u8 as usize; FN_PROPS.with(|m| m.borrow().get(&a).map(|(_, o)| o.keys.iter().map(|k| k.to_string()).zip(o.vals.iter().cloned()).collect())) } else { None } }

/// calling a value a step names (fn.call): one that isn't a function throws "<the source> is not a function", as
/// JavaScript names the expression called
#[inline]
pub fn call_text(f: &V, args: &[V], text: &str) -> R {
    // a record type is callable as well (RecordType(values) is new RecordType(values), as call() does)
    if !text.is_empty() && !matches!(f, V::Func(_)) && !matches!(f, V::Obj(o) if o.borrow().class_of.is_some()) && crate::adapters::immutable::record_type_of(f).is_none() { return Err(type_error(&format!("{} is not a function", text))); }
    call(f, args)
}
/// a call whose result is only iterated at once: "a.b is not a function" reads "... or its return value is not iterable"
pub fn or_not_iterable(r: R) -> R {
    match r {
        Err(e) => { let m = to_str(&property(&e, &s("message")).unwrap_or(V::Undef)).unwrap_or_default();
            if m.ends_with(" is not a function") { Err(type_error(&format!("{} or its return value is not iterable", m))) } else { Err(e) } }
        r => r,
    }
}
/// decrement(value): a number or BigInt with one taken away, of the same kind (JavaScript's --)
pub fn decrement(v: &V) -> R { if crate::adapters::js::is_bigint(v) { if let Some(r) = crate::adapters::js::bigint_op("sub", v, &crate::adapters::js::bigint_from_i64(1)) { return r; } } Ok(n(to_num(v)? - 1.0)) }
/// values of(value): a map's values in order, as Object.values; none for null or undefined
pub fn values_of(v: &V) -> R {
    match v {
        V::Undef | V::Null => Ok(arr(vec![])),
        V::Arr(xs) => Ok(arr(xs.borrow().clone())),
        V::Str(_) => { let ks = keys_in(v)?; let ks = if let V::Arr(k) = &ks { k.borrow().clone() } else { vec![] }; let mut out = Vec::new(); for k in ks { out.push(get(v, &to_str(&k)?)?); } Ok(arr(out)) }
        V::Obj(_) => { let ks = keys_of(v)?; let ks = if let V::Arr(k) = &ks { k.borrow().clone() } else { vec![] }; let mut out = Vec::new(); for k in ks { out.push(property(v, &k)?); } Ok(arr(out)) }
        V::Host(_) if crate::adapters::js::js_ref_of(v).is_some() => Ok(arr(crate::adapters::js::ref_entries(v).unwrap()?.into_iter().map(|(_, x)| x).collect())),
        _ => Ok(arr(vec![])),
    }
}
/// a function value called as a method of `this` (a record's function field, store.getValues())
pub fn call_this(f: &V, this: &V, args: &[V]) -> R { call_with_this(f, this, args, "", "") }
/// Number.prototype.toFixed(digits): the integer n nearest to x * 10^digits written with digits decimals, the larger n
/// on an exact tie (so 2.5 -> "3", where Rust's formatting would round half to even); 1e21 and over as toString
pub fn to_fixed(x: f64, digits: &V) -> R {
    let d = match digits { V::Undef => 0.0, v => { let f = to_num(v)?; if f.is_nan() { 0.0 } else { f.trunc() } } };
    if !(0.0..=100.0).contains(&d) { return Err(error("RangeError", "toFixed() digits argument must be between 0 and 100")); }
    let d = d as usize;
    if x.is_nan() { return Ok(s("NaN")); }
    if x.abs() >= 1e21 || x.is_infinite() { return Ok(s(&num_text(x))); }
    let neg = x < 0.0; let ax = x.abs();
    // the exact decimal value of the double (every finite double has a finite one), then rounded half up by hand
    let exact = format!("{:.1100}", ax);
    let (int, frac) = exact.split_once('.').unwrap_or((&exact, ""));
    let mut digits_v: Vec<u8> = int.bytes().chain(frac.bytes().take(d)).map(|b| b - b'0').collect();
    let rest = frac.as_bytes().get(d..).unwrap_or(&[]);
    if rest.first().map(|b| *b >= b'5').unwrap_or(false) {
        let mut i = digits_v.len();
        loop { if i == 0 { digits_v.insert(0, 1); break; } i -= 1; if digits_v[i] == 9 { digits_v[i] = 0; } else { digits_v[i] += 1; break; } }
    }
    let txt: String = digits_v.iter().map(|b| (b + b'0') as char).collect();
    let (ip, fp) = txt.split_at(txt.len() - d);
    let ip = if ip.is_empty() { "0" } else { ip };
    let out = if d == 0 { ip.to_string() } else { format!("{}.{}", ip, fp) };
    // x < 0 keeps its sign even when the digits are all zero ((-0.0001).toFixed(2) is "-0.00"); -0 has none
    Ok(s(&if neg { format!("-{}", out) } else { out }))
}
/// the exact decimal digits of a finite double's magnitude (no leading or trailing zeros) and the power of ten of the
/// first one (1234.5 is ([1,2,3,4,5], 3)); zero is ([], 0)
fn exact_digits(ax: f64) -> (Vec<u8>, i32) {
    let t = format!("{:.1100}", ax);
    let (ip, fp) = t.split_once('.').unwrap_or((&t, ""));
    let all: Vec<u8> = ip.bytes().chain(fp.bytes()).map(|b| b - b'0').collect();
    let Some(k) = all.iter().position(|d| *d != 0) else { return (vec![], 0) };
    let mut ds = all[k..].to_vec(); while ds.last() == Some(&0) { ds.pop(); }
    (ds, ip.len() as i32 - 1 - k as i32)
}
/// those digits rounded to p significant ones, half up (as ECMAScript picks the larger n on a tie), and the power of
/// ten of the first after rounding
fn round_digits(ds: &[u8], e: i32, p: usize) -> (Vec<u8>, i32) {
    let mut out: Vec<u8> = (0..p).map(|i| ds.get(i).copied().unwrap_or(0)).collect();
    if ds.get(p).map(|d| *d >= 5).unwrap_or(false) {
        let mut i = p;
        loop { if i == 0 { out.insert(0, 1); out.truncate(p); return (out, e + 1); } i -= 1; if out[i] == 9 { out[i] = 0; } else { out[i] += 1; break; } }
    }
    (out, e)
}
fn exp_text(ds: &[u8], e: i32) -> String {
    let d: String = ds.iter().map(|b| (b + b'0') as char).collect();
    format!("{}{}{}e{}{}", &d[..1], if d.len() > 1 { "." } else { "" }, &d[1..], if e < 0 { "-" } else { "+" }, e.abs())
}
/// Number.prototype.toPrecision(precision), as ECMAScript words it
pub fn to_precision(x: f64, precision: &V) -> R {
    if matches!(precision, V::Undef) { return Ok(s(&num_text(x))); }
    let p = to_num(precision)?; let p = if p.is_nan() { 0.0 } else { p.trunc() };
    if !x.is_finite() { return Ok(s(&num_text(x))); }
    if !(1.0..=100.0).contains(&p) { return Err(error("RangeError", "toPrecision() argument must be between 1 and 100")); }
    let p = p as usize; let sign = if x < 0.0 { "-" } else { "" };
    let (ds, e) = if x == 0.0 { (vec![0; p], 0) } else { let (d, e) = exact_digits(x.abs()); round_digits(&d, e, p) };
    let d: String = ds.iter().map(|b| (b + b'0') as char).collect();
    let body = if e < -6 || e >= p as i32 { exp_text(&ds, e) }
        else if e >= 0 { let (a, b) = d.split_at(e as usize + 1); if b.is_empty() { a.to_string() } else { format!("{}.{}", a, b) } }
        else { format!("0.{}{}", "0".repeat((-e - 1) as usize), d) };
    Ok(s(&format!("{}{}", sign, body)))
}
/// Number.prototype.toExponential(fractionDigits), as ECMAScript words it (none: as many digits as the number needs)
pub fn to_exponential(x: f64, digits: &V) -> R {
    let f = match digits { V::Undef => None, v => { let f = to_num(v)?; Some(if f.is_nan() { 0.0 } else { f.trunc() }) } };
    if !x.is_finite() { return Ok(s(&num_text(x))); }
    if let Some(f) = f { if !(0.0..=100.0).contains(&f) { return Err(error("RangeError", "toExponential() argument must be between 0 and 100")); } }
    let sign = if x < 0.0 { "-" } else { "" };
    let (ds, e) = match f {
        _ if x == 0.0 => (vec![0; f.unwrap_or(0.0) as usize + 1], 0),
        // the shortest digits that read back as x (ryu-js's, as ToString writes them)
        None => { let t = format!("{:e}", x.abs()); let (m, e) = t.split_once('e').unwrap(); (m.bytes().filter(|b| b.is_ascii_digit()).map(|b| b - b'0').collect(), e.parse().unwrap()) }
        Some(f) => { let (d, e) = exact_digits(x.abs()); round_digits(&d, e, f as usize + 1) }
    };
    Ok(s(&format!("{}{}", sign, exp_text(&ds, e))))
}
/// Number.prototype.toString(radix): radix 10 (or none) as ToString; another radix 2..36 digit by digit as V8 writes
/// it (DoubleToRadixCString): fraction digits only up to the double's own precision, rounded half to even, then the
/// integer part, with digits past 2^53 written as zeros
pub fn num_to_radix(x: f64, radix: &V) -> R {
    let r = match radix { V::Undef => 10.0, v => to_num(v)?.trunc() };
    if !(2.0..=36.0).contains(&r) { return Err(error("RangeError", "toString() radix must be between 2 and 36")); }
    if r == 10.0 || x.is_nan() || x.is_infinite() { return Ok(s(&num_text(x))); }
    let radix = r as u32; let rf = r;
    const CH: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let neg = x < 0.0; let value = x.abs();
    let mut integer = value.floor(); let mut fraction = value - integer;
    let next_up = |v: f64| f64::from_bits(v.to_bits() + 1);
    let mut delta = (0.5 * (next_up(value) - value)).max(next_up(0.0));
    let mut frac: Vec<u8> = Vec::new();
    if fraction >= delta {
        loop {
            fraction *= rf; delta *= rf;
            let digit = fraction as u32; frac.push(CH[digit as usize]); fraction -= digit as f64;
            if fraction > 0.5 || (fraction == 0.5 && digit & 1 == 1) {
                if fraction + delta > 1.0 {
                    // carry back through the digits already written
                    loop {
                        match frac.pop() {
                            None => { integer += 1.0; break; }
                            Some(c) => { let d = if c > b'9' { (c - b'a' + 10) as u32 } else { (c - b'0') as u32 }; if d + 1 < radix { frac.push(CH[(d + 1) as usize]); break; } }
                        }
                    }
                    break;
                }
            }
            if fraction < delta { break; }
        }
    }
    let exponent = |v: f64| -> i64 { let e = ((v.to_bits() >> 52) & 0x7ff) as i64; if e == 0 { 1 - 1075 } else { e - 1075 } };
    let mut int: Vec<u8> = Vec::new();
    while exponent(integer / rf) > 0 { integer /= rf; int.push(b'0'); }
    loop { let rem = integer % rf; int.push(CH[rem as usize]); integer = (integer - rem) / rf; if integer <= 0.0 { break; } }
    if neg { int.push(b'-'); }
    int.reverse();
    let mut out = String::from_utf8(int).unwrap();
    if !frac.is_empty() { out.push('.'); out.push_str(std::str::from_utf8(&frac).unwrap()); }
    Ok(s(&out))
}
/// number of(v): JavaScript's unary + (ToNumber after ToPrimitive), a TypeError for a BigInt or a symbol
pub fn number_of(v: &V) -> R {
    let p = prim(v)?;
    if crate::adapters::js::is_bigint(&p) { return Err(type_error("Cannot convert a BigInt value to a number")); }
    if crate::adapters::js::is_symbol(&p) { return Err(type_error("Cannot convert a Symbol value to a number")); }
    Ok(n(to_num(&p)?))
}
/// loose equal(a, b): JavaScript's == (IsLooselyEqual): same kinds compare strictly, null equals undefined, numbers
/// against text, booleans as numbers, BigInts against numbers and text by value, an object by its primitive value
pub fn loose_equal(a: &V, b: &V) -> R {
    use crate::adapters::js::{is_bigint, is_symbol, big, parse_bigint};
    let is_obj = |v: &V| matches!(v, V::Arr(_) | V::Obj(_) | V::Func(_)) || (matches!(v, V::Host(_)) && !is_bigint(v) && !is_symbol(v));
    let kind = |v: &V| -> u8 { match v { V::Undef | V::Null => 0, V::Bool(_) => 1, V::Num(_) => 2, V::Str(_) => 3, _ if is_bigint(v) => 4, _ if is_symbol(v) => 5, _ => 6 } };
    let (ka, kb) = (kind(a), kind(b));
    if ka == 0 || kb == 0 { return Ok(V::Bool(ka == kb)); }
    if ka == kb { return Ok(V::Bool(strict_eq(a, b))); }
    if ka == 1 { return loose_equal(&n(to_num(a)?), b); }
    if kb == 1 { return loose_equal(a, &n(to_num(b)?)); }
    match (ka, kb) {
        (2, 3) => return Ok(V::Bool(match a { V::Num(x) => *x == to_num(b)?, _ => false })),
        (3, 2) => return loose_equal(b, a),
        (4, 3) | (3, 4) => { let (bi, t) = if ka == 4 { (a, b) } else { (b, a) }; let t = to_str(t)?; return Ok(V::Bool(parse_bigint(&t).map(|x| Some(&x) == big(bi)).unwrap_or(false))); }
        (4, 2) | (2, 4) => { let (bi, x) = if ka == 4 { (a, b) } else { (b, a) }; let x = to_num(x)?; if !x.is_finite() || x.fract() != 0.0 { return Ok(V::Bool(false)); } return Ok(V::Bool(parse_bigint(&format!("{:.0}", x)).as_ref() == big(bi))); }
        _ => {}
    }
    if is_obj(a) && !is_obj(b) { return loose_equal(&prim_text(a)?, b); }
    if is_obj(b) && !is_obj(a) { return loose_equal(a, &prim_text(b)?); }
    Ok(V::Bool(false))
}
/// sublist(list, start from 1 (negative from the end), length?) = the items from there, as many as length (or to the end)
pub fn sublist(xs: &V, start: &V, len: &V) -> R {
    let V::Arr(xs) = xs else { return Ok(V::Null) };
    let xs = xs.borrow(); let l = xs.len() as f64;
    let st = to_num(start)?; let from = if st < 0.0 { l + st } else { st - 1.0 };
    let from = if from.is_nan() { 0.0 } else { from.max(0.0).min(l) };
    let to = match len { V::Undef | V::Null => l, _ => { let k = to_num(len)?; if k.is_nan() { from } else { (from + k.trunc()).max(from).min(l) } } };
    Ok(arr(xs[from as usize..to as usize].to_vec()))
}
/// the key JavaScript makes of a value used as one ({[k]: v}, o[k]): a symbol as it is, anything else its text
/// time.now: milliseconds since 1970 (UTC), the host's clock in WebAssembly (Date.now, a test's fake one included)
#[cfg(all(target_arch = "wasm32", feature = "proof-bridge"))]
pub fn time_now() -> R { crate::bridge::host_global("Date.now", &[]) }
#[cfg(all(target_arch = "wasm32", target_os = "unknown", not(feature = "proof-bridge")))]
pub fn time_now() -> R { unsteady(); Ok(n(js_sys::Date::now().floor())) }
#[cfg(not(any(all(target_arch = "wasm32", feature = "proof-bridge"), all(target_arch = "wasm32", target_os = "unknown"))))]
pub fn time_now() -> R { unsteady(); Ok(n(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0))) }
/// format time(millis, layout): new Date(Number(millis)).toISOString(), with layout "rfc3339 nano" dropping the
/// fraction's trailing zeros (and its dot when nothing is left) and "rfc3339" dropping the fraction
pub fn format_time(ms: &V, layout: &V) -> R {
    let t = to_num(ms)?;
    if !t.is_finite() || t.abs() > 8.64e15 { return Err(error("RangeError", "Invalid time value")); }
    let t = t.trunc() as i64;
    let (days, rem) = (t.div_euclid(86_400_000), t.rem_euclid(86_400_000));
    // the civil date of a day count (Howard Hinnant's days_from_civil, inverted)
    let z = days + 719_468; let era = z.div_euclid(146_097); let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 }; let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    let year = if (0..=9999).contains(&y) { format!("{:04}", y) } else { format!("{}{:06}", if y < 0 { '-' } else { '+' }, y.abs()) };
    let iso = format!("{}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z", year, m, d, rem / 3_600_000, rem / 60_000 % 60, rem / 1000 % 60, rem % 1000);
    let layout = match layout { V::Str(l) => l.to_string(), _ => String::new() };
    Ok(s(&match layout.as_str() {
        "rfc3339 nano" => { let b = iso.trim_end_matches('Z').trim_end_matches('0'); format!("{}Z", b.strip_suffix('.').unwrap_or(b)) }
        "rfc3339" => format!("{}Z", &iso[..iso.rfind('.').unwrap()]),
        _ => iso,
    }))
}
pub fn property_key(k: &V) -> R {
    if crate::adapters::js::is_symbol(k) { return Ok(k.clone()); }
    match k { V::Str(_) => Ok(k.clone()), _ => Ok(s(&to_str(&prim_text(k)?)?)) }
}
/// text position(a, b) = a.indexOf(b): in a text, where b first comes in UTF-16 units (-1 when it doesn't); in a list,
/// the first item strictly equal to b; any other object's own indexOf
pub fn text_position(a: &V, b: &V) -> R {
    match a {
        V::Arr(xs) => Ok(n(xs.borrow().iter().position(|x| strict_eq(x, b)).map(|i| i as f64).unwrap_or(-1.0))),
        V::Str(t) => {
            let (h, f) = (u16s(t), u16s(&to_str(b)?));
            if f.is_empty() { return Ok(n(0.0)); }
            Ok(n(h.windows(f.len()).position(|w| w == &f[..]).map(|i| i as f64).unwrap_or(-1.0)))
        }
        _ => method_call(a, &s("indexOf"), &[b.clone()], false, false, "indexOf"),
    }
}

// ---- JavaScript's object model: prototypes, class values, accessors -----------------------------------------------
// A class used as a value is one object per class (class_value): new and calls make instances, its "prototype" is one
// object per class (proto_object) holding what the model writes onto it (a mixin's methods) besides the class's own
// methods, and its statics. Every object reads through its prototype chain: its own keys, then each prototype's.
thread_local! {
    static CLASS_VALUES: RefCell<std::collections::HashMap<&'static str, V, KeyHash>> = RefCell::new(Default::default());
    static PROTO_OBJS: RefCell<std::collections::HashMap<&'static str, V, KeyHash>> = RefCell::new(Default::default());
    static OBJECT_PROTO_V: V = V::Obj(Rc::new(Marked::new(Obj::with_more(ObjMore { pobj: Some(V::Null), ..Default::default() }))));
    static FUNCTION_PROTO: V = V::Obj(Rc::new(Marked::new(Obj::default())));
    static ARRAY_PROTO: V = V::Obj(Rc::new(Marked::new(Obj::default())));
    static INITED: std::cell::Cell<bool> = std::cell::Cell::new(false);
}
/// Object.prototype: the one prototype every plain object has
// each holds its built-in methods (read as values: Object.prototype.toString.call(x)), filled on first use
fn builtin_proto(p: &V, of: &str, keys: &[&str]) -> V {
    if let V::Obj(o) = p { if o.borrow().keys.is_empty() {
        let mut o = o.borrow_mut();
        for k in keys { o.set(k, V::Func(Rc::new(Func::Builtin(format!("{}.prototype.{}", of, k))))); }
    } }
    p.clone()
}
pub fn object_proto() -> V { OBJECT_PROTO_V.with(|v| builtin_proto(v, "Object", &["hasOwnProperty", "isPrototypeOf", "propertyIsEnumerable", "toString", "toLocaleString", "valueOf"])) }
pub fn function_proto() -> V { FUNCTION_PROTO.with(|v| builtin_proto(v, "Function", &["call", "apply", "bind", "toString"])) }
pub fn array_proto() -> V { ARRAY_PROTO.with(|v| builtin_proto(v, "Array", ARRAY_METHODS)) }
/// the class itself as a value, one per class
pub fn class_value(c: &Rc<Class>) -> V {
    if let Some(v) = CLASS_VALUES.with(|m| m.borrow().get(c.id).cloned()) { return v; }
    let v = V::Obj(Rc::new(Marked::new(Obj::with_more(ObjMore { class_of: Some(c.clone()), ..Default::default() }))));
    CLASS_VALUES.with(|m| m.borrow_mut().insert(c.id, v.clone()));
    // (registered first: a static field that reads the class, static INSTANCE = new C(), finds this one value)
    if let Some(f) = c.static_init { let _ = f(&[], &[v.clone()]); }
    v
}
/// a class by its model id as a value ({"@type": "class", class} in the model)
pub fn class_value_of(id: &V) -> V {
    let id = to_str(id).unwrap_or_default();
    match crate::model::class(&id) { Some(c) => class_value(&c), None => obj(vec![("@type", s("class")), ("class", s(&id))]) }
}
/// a class's prototype object, one per class: its [[Prototype]] its base's prototype object, else Object.prototype
pub fn proto_object(c: &Rc<Class>) -> V {
    if let Some(v) = PROTO_OBJS.with(|m| m.borrow().get(c.id).cloned()) { return v; }
    let up = match c.parent { Some(p) => proto_object(&p()), None => object_proto() };
    let v = V::Obj(Rc::new(Marked::new(Obj::with_more(ObjMore { proto_of: Some(c.clone()), pobj: Some(up), ..Default::default() }))));
    PROTO_OBJS.with(|m| m.borrow_mut().insert(c.id, v.clone()));
    v
}
/// Object.getPrototypeOf(v)
/// whether Object.prototype is on v's prototype chain (an object made with a null prototype has no constructor)
fn reaches_object_proto(v: &V) -> bool {
    let op = object_proto(); let mut cur = proto_of_value(v);
    for _ in 0..10_000 { match &cur { V::Obj(r) => { if let V::Obj(o) = &op { if Rc::ptr_eq(r, o) { return true; } } let next = proto_of_value(&cur); cur = next; } _ => return false } }
    false
}
pub fn proto_of_value(v: &V) -> V {
    match v {
        V::Obj(o) => {
            let ob = o.borrow();
            if let Some(p) = &ob.pobj { return p.clone(); }
            if let Some(c) = &ob.proto { return proto_object(c); }
            if let Some(c) = &ob.class_of { return match c.parent { Some(p) => class_value(&p()), None => function_proto() }; }
            if ob.class.is_some() { return object_proto(); }
            object_proto()
        }
        V::Arr(_) => array_proto(),
        // the host's own values: their prototypes as the host has them (a class's parent class, a node's prototype)
        V::Func(f) if matches!(&**f, Func::Host(_)) => crate::bridge::host_global("__fn.proto", &[v.clone()]).unwrap_or_else(|_| function_proto()),
        V::Host(_) if crate::adapters::js::js_ref_of(v).is_some() => crate::bridge::host_global("__ref.proto", &[n(crate::adapters::js::js_ref_of(v).unwrap() as f64)]).unwrap_or_else(|_| object_proto()),
        V::Func(_) => function_proto(),
        V::Undef | V::Null => V::Null,
        _ => object_proto(),
    }
}
/// p is on v's prototype chain (instanceof)
pub fn in_chain(v: &V, p: &V) -> bool {
    let live = |x: &V| crate::adapters::js::js_ref_of(x).is_some();
    if !matches!(v, V::Obj(_) | V::Arr(_) | V::Func(_)) && !live(v) { return false; }
    let mut cur = proto_of_value(v);
    for _ in 0..10_000 { if strict_eq(&cur, p) { return true; } if !matches!(cur, V::Obj(_)) && !live(&cur) { return false; } cur = proto_of_value(&cur); }
    false
}
/// what an object itself holds beyond its plain keys: an accessor (called with this), a class value's prototype, name
/// and statics, a prototype object's constructor and its class's methods
pub fn own_virtual(o: &V, key: &str, this: &V) -> Result<Option<V>, V> {
    let V::Obj(r) = o else { return Ok(None) };
    let (getter, class_of, proto_of) = { let ob = r.borrow(); (ob.getters.iter().find(|(k, _, _)| k == key).map(|(_, g, _)| g.clone()), ob.class_of.clone(), ob.proto_of.clone()) };
    if let Some(g) = getter { return if matches!(g, V::Undef) { Ok(Some(V::Undef)) } else { call_with_this(&g, this, &[], "", key).map(Some) }; }
    if let Some(c) = class_of {
        if key == "prototype" { return Ok(Some(proto_object(&c))); }
        if key == "name" { return Ok(Some(s(c.name))); }
        match c.static_of(key) {
            Some((Some((f, takes_this)), _, false)) => return Ok(Some(if takes_this { method_value(f, vec![], key) } else { proc_value(f, vec![], key) })),
            Some((get, _, true)) => return match get { Some((f, t)) => call_static(f, t, this, &[]).map(Some), None => Ok(Some(V::Undef)) },
            _ => {}
        }
    }
    if let Some(c) = proto_of {
        if key == "constructor" { return Ok(Some(class_value(&c))); }
        if let Some((_, f)) = c.methods.iter().find(|(m, _)| *m == key) { return Ok(Some(method_value(*f, vec![], key))); }
        // an accessor of the class (get key() {...}, kept among its methods as "get key"): run on this
        if let Some(f) = class_accessor(&c, "get ", key) { return f(&[], &[this.clone()]).map(Some); }
        // (a setter alone reads as undefined)
        if class_accessor(&c, "set ", key).is_some() { return Ok(Some(V::Undef)); }
    }
    Ok(None)
}
/// the class's own accessor half named key ("get key" or "set key" among its methods; its bases' are on the prototype
/// objects further up the chain)
fn class_accessor(c: &Rc<Class>, half: &str, key: &str) -> Option<ProcFn> {
    c.methods.iter().find(|(m, _)| m.len() == half.len() + key.len() && m.starts_with(half) && m.ends_with(key)).map(|(_, f)| *f)
}
/// v[key] past v's own plain keys: v's own virtual members, then each prototype's keys and members, this staying v
pub fn find_member(v: &V, key: &str) -> Result<Option<V>, V> {
    if let Some(x) = own_virtual(v, key, v)? { return Ok(Some(x)); }
    let mut cur = proto_of_value(v);
    for _ in 0..10_000 {
        let V::Obj(r) = &cur else { return Ok(None) };
        if let Some(x) = r.borrow().get(key) { return Ok(Some(x)); }
        if let Some(x) = own_virtual(&cur, key, v)? { return Ok(Some(x)); }
        cur = proto_of_value(&cur);
    }
    Ok(None)
}
/// the setter of an accessor on v or its chain
thread_local! {
    // a prototype object (a class's, or Object.prototype) was given an own key or accessor: setter_of walks the chain
    static PROTO_TOUCHED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static SETTER_MEMO: RefCell<std::collections::HashMap<(usize, usize), std::collections::HashMap<Box<str>, Option<ProcFn>, KeyHash>, KeyHash>> = RefCell::new(Default::default());
}
fn proto_touched(r: &Rc<Marked<Obj>>) { if r.borrow().proto_of.is_some() { PROTO_TOUCHED.with(|t| t.set(true)); } }
/// the nearest "set key" among a class's and its bases' methods, kept once looked up
fn class_setter(c: &Rc<Class>, key: &str) -> Option<ProcFn> {
    let id = (c.id.as_ptr() as usize, c.methods.as_ptr() as usize);
    if let Some(f) = SETTER_MEMO.with(|m| m.borrow().get(&id).and_then(|t| t.get(key).copied())) { return f; }
    let mut cur = Some(c.clone()); let mut f = None;
    while let Some(cl) = cur { if let Some(g) = class_accessor(&cl, "set ", key) { f = Some(g); break; } cur = cl.parent.map(|p| p()); }
    SETTER_MEMO.with(|m| { let mut m = m.borrow_mut(); let t = m.entry(id).or_default(); if t.len() < METHOD_MEMO_CAP { t.insert(key.into(), f); } });
    f
}
fn setter_of(v: &V, key: &str) -> Option<V> {
    // an instance of a class (its prototype the class's own, no accessors of its own) while no prototype object has
    // been changed: its own key, else the class chain's setter
    if let V::Obj(r) = v { if !PROTO_TOUCHED.with(|t| t.get()) {
        let ob = r.borrow();
        if let Some(c) = &ob.proto { if ob.pobj.is_none() && ob.getters.is_empty() && ob.proto_of.is_none() {
            if ob.get(key).is_some() { return None; }
            return class_setter(c, key).map(|f| method_value(f, vec![], key));
        } }
    } }
    let mut cur = v.clone();
    for _ in 0..10_000 {
        let V::Obj(r) = &cur else { return None };
        { let ob = r.borrow(); if ob.keys.iter().any(|k| &**k == key) { return None; } if let Some((_, _, set)) = ob.getters.iter().find(|(k, _, _)| k == key) { return if matches!(set, V::Undef) { None } else { Some(set.clone()) }; }
          // a class's accessor ("set key" among its methods; a getter alone takes no write, as in strict code it throws)
          if let Some(c) = &ob.proto_of { if let Some(f) = class_accessor(c, "set ", key) { return Some(method_value(f, vec![], key)); } } }
        cur = proto_of_value(&cur);
    }
    None
}
/// Object.create(proto, props?)
pub fn object_create(p: &V, props: &V) -> R {
    if !matches!(p, V::Obj(_) | V::Null | V::Arr(_) | V::Func(_)) { return Err(type_error(&format!("Object prototype may only be an Object or null: {}", to_str(p).unwrap_or_default()))); }
    let o = V::Obj(Rc::new(Marked::new(Obj::with_more(ObjMore { pobj: Some(p.clone()), ..Default::default() }))));
    if let V::Obj(ps) = props { let es: Vec<(String, V)> = { let b = ps.borrow(); b.keys.iter().map(|k| k.to_string()).zip(b.vals.iter().cloned()).collect() }; for (k, d) in es { define_property(&o, &s(&k), &d)?; } }
    Ok(o)
}
/// Object.setPrototypeOf(o, proto)
pub fn set_proto(o: &V, p: &V) -> R { if let V::Obj(r) = o { r.borrow_mut().pobj = Some(p.clone()); } Ok(o.clone()) }
/// Object.defineProperty(o, key, {value | get, set}): an accessor kept as one, a value set as a key
pub fn define_property(o: &V, k: &V, d: &V) -> R {
    let key = key_of(k)?;
    let (get, set, value) = (property(d, &s("get"))?, property(d, &s("set"))?, property(d, &s("value"))?);
    match o {
        V::Obj(r) => {
            proto_touched(r); if crate::rt::strict_eq(o, &object_proto()) { PROTO_TOUCHED.with(|t| t.set(true)); }
            if !matches!(get, V::Undef) || !matches!(set, V::Undef) { let mut ob = r.borrow_mut(); ob.remove(&key); ob.getters.retain(|(x, _, _)| *x != key); ob.getters.push((key.into_owned(), get, set)); }
            else { let mut ob = r.borrow_mut(); if !ob.getters.is_empty() { ob.getters.retain(|(x, _, _)| *x != key); } ob.set(&key, value); }
        }
        V::Func(_) => { put(o, &s(&key), value)?; }
        // an adapter's live value (a page element) takes an own value or accessor, as a browser's object does
        V::Host(_) if is_object(o) => {
            let done = if !matches!(get, V::Undef) || !matches!(set, V::Undef) { crate::adapters::live_define(o, &key, get, set) } else { crate::adapters::live_define_value(o, &key, value) };
            if done.is_none() { return Err(type_error(&format!("Cannot redefine property: {key}"))); }
        }
        _ => return Err(type_error("Object.defineProperty called on non-object")),
    }
    Ok(o.clone())
}
thread_local! {
    static INIT_THROW: RefCell<Option<V>> = RefCell::new(None);
    static MODULE_LOADS: std::cell::Cell<bool> = std::cell::Cell::new(false);
    static MODULE_INITS: RefCell<Vec<(String, Option<V>)>> = RefCell::new(Vec::new());
}
/// the face runs each module's top level when that module loads, as JavaScript does, instead of all before the first call
pub fn module_loads() { MODULE_LOADS.with(|c| c.set(true)); }
/// one module's top level, once: a throw there is answered again on each later load of the module
pub fn module_init(module: &str, steps: &[ProcFn]) -> Result<(), V> {
    if let Some(was) = MODULE_INITS.with(|m| m.borrow().iter().find(|(k, _)| k == module).map(|(_, e)| e.clone())) { return match was { Some(e) => Err(e), None => Ok(()) }; }
    MODULE_INITS.with(|m| m.borrow_mut().push((module.to_string(), None)));
    for f in steps { if let Err(e) = f(&[], &[]) { MODULE_INITS.with(|m| { if let Some(x) = m.borrow_mut().iter_mut().find(|(k, _)| k == module) { x.1 = Some(e.clone()); } }); return Err(e); } }
    Ok(())
}
/// forget that the top levels ran: the next library_init runs its steps (one model of several, each registered once)
pub fn library_init_reset() { INITED.with(|c| c.set(false)); INIT_THROW.with(|t| *t.borrow_mut() = None); }
/// the library's top levels, run once before its first call
pub fn library_init(steps: &[ProcFn]) -> Result<(), V> {
    // a face that loads module by module runs each module's top level itself (init:<module>)
    if MODULE_LOADS.with(|c| c.get()) { return Ok(()); }
    // once; a top level that threw answers that throw on every later call, as the JavaScript runtime does
    if INITED.with(|c| c.replace(true)) { return INIT_THROW.with(|t| match &*t.borrow() { Some(e) => Err(e.clone()), None => Ok(()) }); }
    for f in steps { if let Err(e) = f(&[], &[]) { INIT_THROW.with(|t| *t.borrow_mut() = Some(e.clone())); return Err(e); } }
    Ok(())
}

// The generated future owns its locals across suspension. Each poll yields
// one request to the JS host, which resumes with a value or thrown error.
#[derive(Clone, Default)]
pub struct Suspension {
    request: Rc<RefCell<Option<V>>>,
    answer: Rc<RefCell<Option<R>>>,
}

impl Suspension {
    pub async fn pause(&self, kind: &str, value: V) -> R {
        self.request.replace(Some(arr(vec![s(kind), value])));
        std::future::poll_fn(|_| match self.answer.take() {
            Some(answer) => std::task::Poll::Ready(answer),
            None => std::task::Poll::Pending,
        }).await
    }
}

pub fn resumable<F: std::future::Future<Output = R> + 'static>(
    start: impl FnOnce(Suspension) -> F,
) -> V {
    use std::task::{Context, Poll, Waker};
    let state = Suspension::default();
    let task = RefCell::new(Some(Box::pin(start(state.clone()))));
    native(move |args| {
        let mut slot = task.try_borrow_mut().map_err(|_| type_error("Already running"))?;
        let mut future = slot.take().ok_or_else(|| type_error("Already complete"))?;
        match args.first() {
            Some(V::Str(k)) if &**k == "close" => return Ok(V::Undef),
            Some(V::Str(k)) if &**k == "throw" => state.answer.replace(Some(Err(arg(args,1)))),
            Some(_) => state.answer.replace(Some(Ok(arg(args,1)))),
            None => None,
        };
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(result) => result.map(|v| arr(vec![s("return"),v])),
            Poll::Pending => {
                let request = state.request.take().ok_or_else(|| type_error("Missing suspension"))?;
                *slot = Some(future);
                Ok(request)
            }
        }
    })
}

#[cfg(test)]
mod typed_arithmetic {
    use super::*;

    #[test]
    fn fast_paths_preserve_js_semantics() {
        assert!(matches!(add(&n(1.0), &n(2.0)), Ok(V::Num(3.0))));
        assert!(matches!(add(&s("1"), &n(2.0)), Ok(V::Str(v)) if &*v == "12"));
        assert!(matches!(arith("mul", &n(-0.0), &n(2.0)), Ok(V::Num(v)) if v.is_sign_negative()));
        assert!(matches!(arith("div", &n(0.0), &n(0.0)), Ok(V::Num(v)) if v.is_nan()));
        assert!(matches!(compare("gt", &s("z"), &s("a")), Ok(V::Bool(true))));
        assert!(matches!(compare("lt", &s("\u{10000}"), &s("\u{e000}")), Ok(V::Bool(true))));
        for op in ["lt", "le", "gt", "ge"] {
            assert!(matches!(compare(op, &n(f64::NAN), &n(0.0)), Ok(V::Bool(false))));
        }
    }
}

/// a.push(...xs) for a list a and a list xs: xs's items appended in place, no argument list made (an empty xs does
/// nothing); anything else goes the way method_call takes it (an iterable xs read as items first)
pub fn push_items(a: &V, xs: &V, text: &str) -> R {
    if let (V::Arr(to), V::Arr(from)) = (a, xs) {
        if !Rc::ptr_eq(to, from) {
            let from = from.borrow();
            if from.is_empty() { return Ok(V::Num(to.borrow().len() as f64)); }
            let mut to = to.borrow_mut();
            to.extend(from.iter().cloned());
            return Ok(V::Num(to.len() as f64));
        }
    }
    method_call(a, &s("push"), &spread(&crate::adapters::loop_port("items", &[xs.clone()], "")?), false, false, text)
}

/// a.push(...(xs || [])): nothing done for a falsy xs, xs's items appended otherwise (push_items)
#[inline]
pub fn push_items_or(a: &V, xs: &V, text: &str) -> R {
    // the usual case, nothing to add to a list: answered where it is called
    if let (V::Undef | V::Null, V::Arr(to)) = (xs, a) { return Ok(V::Num(to.borrow().len() as f64)); }
    push_items_or_any(a, xs, text)
}
#[inline(never)]
fn push_items_or_any(a: &V, xs: &V, text: &str) -> R {
    if !truthy(xs) { return Ok(match a { V::Arr(to) => V::Num(to.borrow().len() as f64), _ => return push_items(a, &no_items(), text) }); }
    push_items(a, xs, text)
}

/// A test of an Immutable value alone (a function's early return on what its schema holds), answered once per value:
/// an Immutable value never changes, so the same value (the same pointer, held here so no other value can take its
/// address: a weak reference keeps the allocation, not the value) gives the same answer. Any other value is tested
/// each time. `site` names the test (its place in the code).
pub fn memo_test(site: usize, input: &V, test: impl FnOnce() -> Result<bool, V>) -> Result<bool, V> {
    let V::Host(h) = input else { return test() };
    if reads_tracked() || !crate::adapters::immutable::is_imm(input) { return test(); }
    thread_local! { static SEEN: RefCell<std::collections::HashMap<(usize, usize), (std::rc::Weak<dyn Host>, bool), KeyHash>> = RefCell::new(Default::default()); }
    let key = (site, Rc::as_ptr(h) as *const () as usize);
    if let Some(b) = SEEN.with(|m| m.borrow().get(&key).map(|x| x.1)) { return Ok(b); }
    let b = test()?;
    // answers of values dropped since are swept out as the store grows (a weak reference still holds its value's
    // allocation), so held memory follows the values alive, not every value ever tested
    thread_local! { static SEEN_SWEEP: std::cell::Cell<usize> = const { std::cell::Cell::new(4096) }; }
    SEEN.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() >= SEEN_SWEEP.with(|s| s.get()) { m.retain(|_, (w, _)| w.strong_count() > 0); SEEN_SWEEP.with(|s| s.set((m.len() * 2).max(4096))); }
        if m.len() >= 65_536 { m.clear(); }
        m.insert(key, (Rc::downgrade(h), b));
    });
    Ok(b)
}

/// Reuse of a call's answer when nothing it reads has changed.
/// The call's arguments and bound values are written down as a fingerprint: texts, numbers and booleans by value,
/// plain lists and objects by their contents, Immutable values and functions by identity (held weakly, so no other
/// value can take their address while the entry lives). A value of any other kind (a class instance, a host object
/// that can change) is not fingerprinted and the call just runs. One argument field, `out` of argument `out_arg`, is
/// where the call reports (an object it only adds to): its numbers' growth and its lists' new items are kept with the
/// answer and replayed on reuse; a call that changes it any other way, or fails, is not kept.
#[derive(PartialEq, Eq, Clone)]
// (L: a key written in the code, by its place and length: a 'static text's place names its bytes, so no shared
// key text is looked up for it)
enum Fp { U, Nl, B(bool), N(u64), S(Rc<str>), P(usize), A(usize), O(usize), K(Rc<str>), L(usize, usize) }
// a text is hashed by its length and its first and last 8 bytes, not read through on every try, and compared by all of
// its contents (texts alike at both ends only share a hash; a fingerprint still matches only the same texts)
#[inline] fn text_ends<H: std::hash::Hasher>(t: &str, h: &mut H) {
    let b = t.as_bytes(); let n = b.len(); h.write_usize(n);
    let w = |s: &[u8]| { let mut a = [0u8; 8]; a[..s.len()].copy_from_slice(s); u64::from_le_bytes(a) };
    if n <= 8 { h.write_u64(w(b)); } else { h.write_u64(w(&b[..8])); h.write_u64(w(&b[n - 8..])); }
}
impl std::hash::Hash for Fp {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        match self {
            Fp::U => h.write_u8(0), Fp::Nl => h.write_u8(1), Fp::B(b) => h.write_u8(2 + *b as u8), Fp::N(n) => h.write_u64(*n),
            Fp::S(t) => { h.write_u8(4); text_ends(t, h); } Fp::P(p) => { h.write_u8(5); h.write_usize(*p); }
            Fp::A(n) => { h.write_u8(6); h.write_usize(*n); } Fp::O(n) => { h.write_u8(7); h.write_usize(*n); }
            Fp::K(t) => { h.write_u8(8); text_ends(t, h); }
            Fp::L(p, n) => { h.write_u8(9); h.write_usize(*p); h.write_usize(*n); }
        }
    }
}
enum Pin { H(std::rc::Weak<dyn Host>), F(std::rc::Weak<Func>), O(std::rc::Weak<Marked<Obj>>), A(std::rc::Weak<Marked<Vec<V>>>) }
impl Pin { fn alive(&self) -> bool { match self { Pin::H(w) => w.strong_count() > 0, Pin::F(w) => w.strong_count() > 0, Pin::O(w) => w.strong_count() > 0, Pin::A(w) => w.strong_count() > 0 } } }
// a value by identity alone (a translated function's bound values: made once, read, not compared by contents)
fn identity(v: &V, fp: &mut Vec<Fp>, pins: &mut Vec<Pin>) -> bool {
    match v {
        V::Obj(o) => { fp.push(Fp::P(Rc::as_ptr(o) as *const u8 as usize)); pins.push(Pin::O(Rc::downgrade(o))); }
        V::Arr(a) => { fp.push(Fp::P(Rc::as_ptr(a) as *const u8 as usize)); pins.push(Pin::A(Rc::downgrade(a))); }
        V::Func(f) => return func_fp(f, fp, pins),
        V::Host(h) => { fp.push(Fp::P(Rc::as_ptr(h) as *const () as usize)); pins.push(Pin::H(Rc::downgrade(h))); }
        x => { let mut p = vec![]; return fingerprint(x, fp, &mut p, 0, None); }
    }
    true
}
// a translated function by what it runs and the identities of what it holds (two closures of one process over the
// same values are the same function to a call); any other function by identity
fn func_fp(f: &Rc<Func>, fp: &mut Vec<Fp>, pins: &mut Vec<Pin>) -> bool {
    if let Func::Proc { f: run, bound, method, .. } = &**f {
        fp.push(Fp::P(*run as usize)); fp.push(Fp::B(*method)); fp.push(Fp::A(bound.len()));
        for b in bound { if let V::Func(g) = b { fp.push(Fp::P(Rc::as_ptr(g) as *const () as usize)); pins.push(Pin::F(Rc::downgrade(g))); } else if !identity(b, fp, pins) { return false; } }
        // (and what it holds now: checked again before a kept answer is given back)
        return held_cached(bound).is_some();
    }
    // an app's closure or a host callback: its state and its effects can't be seen, so no answer is reused past it
    if matches!(&**f, Func::Native(_) | Func::Host(_)) { return false; }
    fp.push(Fp::P(Rc::as_ptr(f) as *const () as usize)); pins.push(Pin::F(Rc::downgrade(f))); true
}
fn fingerprint(v: &V, fp: &mut Vec<Fp>, pins: &mut Vec<Pin>, depth: usize, skip: Option<&str>) -> bool {
    if fp.len() > 512 || depth > 6 { return false; }
    match v {
        V::Undef => fp.push(Fp::U), V::Null => fp.push(Fp::Nl), V::Bool(b) => fp.push(Fp::B(*b)),
        V::Num(n) => fp.push(Fp::N(n.to_bits())), V::Str(t) => fp.push(Fp::S(t.clone())),
        V::Host(h) => { if !crate::adapters::immutable::is_imm(v) { return false; } fp.push(Fp::P(Rc::as_ptr(h) as *const () as usize)); pins.push(Pin::H(Rc::downgrade(h))); }
        V::Func(f) => { if !func_fp(f, fp, pins) { return false; } }
        V::Arr(xs) => { let xs = xs.borrow(); fp.push(Fp::A(xs.len())); for x in xs.iter() { if !fingerprint(x, fp, pins, depth + 1, None) { return false; } } }
        V::Obj(o) => {
            let o = o.borrow();
            if o.class.is_some() || o.proto.is_some() || o.pobj.is_some() || o.class_of.is_some() { return false; }
            fp.push(Fp::O(o.keys.len()));
            for (k, x) in o.keys.iter().zip(&o.vals) { fp.push(Fp::K(k.clone())); if Some(&**k) == skip { continue; } if !fingerprint(x, fp, pins, depth + 1, None) { return false; } }
        }
    }
    true
}
// an answer's own fields: keys, and values by identity (numbers, texts and booleans by value)
fn shallow(v: &V) -> Option<Vec<Fp>> {
    let id = |x: &V| match x {
        V::Undef => Fp::U, V::Null => Fp::Nl, V::Bool(b) => Fp::B(*b), V::Num(n) => Fp::N(n.to_bits()), V::Str(t) => Fp::S(t.clone()),
        V::Arr(r) => Fp::P(Rc::as_ptr(r) as *const u8 as usize), V::Obj(r) => Fp::P(Rc::as_ptr(r) as *const u8 as usize),
        V::Func(r) => Fp::P(Rc::as_ptr(r) as *const u8 as usize), V::Host(r) => Fp::P(Rc::as_ptr(r) as *const () as usize) };
    match v {
        V::Obj(o) => { let o = o.borrow(); let mut s = vec![Fp::O(o.keys.len())]; for (k, x) in o.keys.iter().zip(&o.vals) { s.push(Fp::K(k.clone())); s.push(id(x)); } Some(s) }
        V::Arr(xs) => { let xs = xs.borrow(); let mut s = vec![Fp::A(xs.len())]; s.extend(xs.iter().map(id)); Some(s) }
        x => Some(vec![id(x)]),
    }
}
// whether an answer's own fields are still those written down when it was kept (as shallow, without a list made)
fn same_shape(v: &V, shape: &[Fp]) -> bool {
    let id = |x: &V, f: &Fp| match (x, f) {
        (V::Undef, Fp::U) | (V::Null, Fp::Nl) => true, (V::Bool(b), Fp::B(c)) => b == c, (V::Num(n), Fp::N(m)) => n.to_bits() == *m,
        (V::Str(t), Fp::S(u)) => t == u, (V::Arr(r), Fp::P(p)) => Rc::as_ptr(r) as *const u8 as usize == *p,
        (V::Obj(r), Fp::P(p)) => Rc::as_ptr(r) as *const u8 as usize == *p, (V::Func(r), Fp::P(p)) => Rc::as_ptr(r) as *const u8 as usize == *p,
        (V::Host(r), Fp::P(p)) => Rc::as_ptr(r) as *const () as usize == *p, _ => false };
    match v {
        V::Obj(o) => { let o = o.borrow(); if shape.len() != 1 + 2 * o.keys.len() || shape[0] != Fp::O(o.keys.len()) { return false; }
            o.keys.iter().zip(&o.vals).enumerate().all(|(i, (k, x))| matches!(&shape[1 + 2 * i], Fp::K(j) if j == k) && id(x, &shape[2 + 2 * i])) }
        V::Arr(xs) => { let xs = xs.borrow(); shape.len() == 1 + xs.len() && shape[0] == Fp::A(xs.len()) && xs.iter().zip(&shape[1..]).all(|(x, f)| id(x, f)) }
        x => shape.len() == 1 && id(x, &shape[0]),
    }
}
// fingerprint lists used again from call to call (a call inside a call takes its own), so writing one down allocates
// only when an answer is kept with it
thread_local! { static FP_POOL: RefCell<Vec<(Vec<Fp>, Vec<Pin>)>> = const { RefCell::new(Vec::new()) }; }
fn fp_lists() -> (Vec<Fp>, Vec<Pin>) { FP_POOL.with(|p| p.borrow_mut().pop()).unwrap_or_else(|| (Vec::with_capacity(64), Vec::with_capacity(8))) }
// a scratch list of fingerprint parts, given back to a pool when dropped (no allocation per recorded call)
thread_local! { static FP_SCRATCH: RefCell<Vec<Vec<Fp>>> = const { RefCell::new(Vec::new()) }; }
struct Scratch(Vec<Fp>);
impl Drop for Scratch { fn drop(&mut self) { let mut v = std::mem::take(&mut self.0); v.clear(); FP_SCRATCH.with(|p| { let mut p = p.borrow_mut(); if p.len() < 16 { p.push(v); } }); } }
fn scratch() -> Scratch { Scratch(FP_SCRATCH.with(|p| p.borrow_mut().pop()).unwrap_or_else(|| Vec::with_capacity(64))) }
fn fp_return(mut fp: Vec<Fp>, mut pins: Vec<Pin>) { fp.clear(); pins.clear(); FP_POOL.with(|p| { let mut p = p.borrow_mut(); if p.len() < 16 { p.push((fp, pins)); } }); }
// what a caller could still see of an argument after the call: a list or object only the argument itself holds (an
// object written into the call, as {...p, context: {}}) may change, so only its parts held elsewhere too are written
// down (and compared before and after)
fn shared_parts(v: &V, fp: &mut Vec<Fp>, depth: usize, held: bool, skip: Option<&str>) -> bool { shared_parts_x(v, fp, depth, held, skip, 0, false) }
// extra: holders the caller can't reach (a lent record holds its view's parts once more); lent: v is such a view
fn shared_parts_x(v: &V, fp: &mut Vec<Fp>, depth: usize, held: bool, skip: Option<&str>, extra: usize, lent: bool) -> bool {
    if fp.len() > 512 || depth > 6 { return false; }
    match v {
        V::Arr(xs) => {
            let mine = !held && Rc::strong_count(xs) <= 1 + extra;
            let xs = xs.borrow(); if !mine { fp.push(Fp::A(xs.len())); } else { fp.push(Fp::U); }
            for x in xs.iter() { if !shared_parts(x, fp, depth + 1, !mine, None) { return false; } }
        }
        V::Obj(o) => {
            let mine = !held && Rc::strong_count(o) <= 1 + extra;
            let o = o.borrow();
            if o.class.is_some() || o.proto.is_some() || o.pobj.is_some() || o.class_of.is_some() { return false; }
            if mine { fp.push(Fp::U); for (k, x) in o.keys.iter().zip(&o.vals) { if Some(&**k) == skip { continue; } if let V::Host(h) = x { if Rc::strong_count(h) <= 1 + lent as usize { continue; } } if !shared_parts_x(x, fp, depth + 1, false, None, lent as usize, false) { return false; } } }
            else { fp.push(Fp::O(o.keys.len())); for (k, x) in o.keys.iter().zip(&o.vals) { fp.push(Fp::K(k.clone())); if Some(&**k) == skip { continue; } if !shared_parts(x, fp, depth + 1, true, None) { return false; } } }
        }
        V::Host(h) => { if !crate::adapters::immutable::is_imm(v) { return false; } fp.push(Fp::P(Rc::as_ptr(h) as *const () as usize)); }
        V::Undef => fp.push(Fp::U), V::Null => fp.push(Fp::Nl), V::Bool(b) => fp.push(Fp::B(*b)),
        V::Num(n) => fp.push(Fp::N(n.to_bits())), V::Str(t) => fp.push(Fp::S(t.clone())),
        V::Func(g) => fp.push(Fp::P(Rc::as_ptr(g) as *const () as usize)),
    }
    true
}
// kept answers by place in the code: each place keeps its last PER_SITE answers (512: one validation can meet a place
// once per field) (the newest inputs are the ones a
// recheck meets again), and an answer whose inputs have all been dropped goes when its place is next written to
// (keyed by the fingerprint's hash, worked out once per call; the fingerprint itself is kept to compare)
// All places together keep at most KEPT_CAP units of weight (a unit is one value or fingerprint part, some 40 to 80
// bytes: about 8 MB in all): past it, the place keeping the most loses its oldest answers until all of them are under
// seven eighths of the cap. A long session meeting ever new inputs (a form edited many ways) stays a few MB.
struct Site { map: std::collections::HashMap<u64, (Box<[Fp]>, Reused), KeyHash>, order: std::collections::VecDeque<u64>, puts: u32, weight: usize } // puts: the size that starts the next sweep
const PER_SITE: usize = 512;
const KEPT_CAP: usize = 1 << 17;
thread_local! { static KEPT: RefCell<std::collections::HashMap<usize, Site, KeyHash>> = RefCell::new(Default::default()); }
thread_local! { static KEPT_WEIGHT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
/// how many answers are kept now (at most 512 for each place in the code)
pub fn reused_kept() -> usize { KEPT.with(|m| m.borrow().values().map(|s| s.map.len()).sum()) }
/// the weight of all kept answers (values and fingerprint parts; at most 131,072)
pub fn reused_weight() -> usize { KEPT_WEIGHT.with(|w| w.get()) }
fn fp_hash(fp: &[Fp]) -> u64 { use std::hash::{Hash, Hasher}; let mut h = FxHasher(0); fp.hash(&mut h); h.finish() }
fn kept_put(site: usize, h: u64, fp: Box<[Fp]>, r: Reused) {
    KEPT.with(|m| {
        let mut m = m.borrow_mut();
        let total = |d: isize| KEPT_WEIGHT.with(|w| w.set((w.get() as isize + d).max(0) as usize));
        let s = m.entry(site).or_insert_with(|| Site { map: Default::default(), order: Default::default(), puts: 64, weight: 0 });
        // swept when it has doubled since the last sweep (so a sweep costs a constant share of the puts)
        if s.map.len() as u32 >= s.puts {
            let Site { map, order, weight, .. } = s;
            let mut gone = 0;
            map.retain(|_, (_, e)| { let keep = e.pins.iter().all(Pin::alive); if !keep { gone += e.weight; } keep });
            order.retain(|k| map.contains_key(k));
            *weight -= gone; total(-(gone as isize));
            s.puts = (s.map.len() as u32 * 2).max(64);
        }
        // an answer for the same fingerprint (hash) takes the old one's place, its turn in the order unchanged
        let w = r.weight;
        if let Some(e) = s.map.get_mut(&h) { let old = e.1.weight; *e = (fp, r); s.weight = s.weight - old + w; total(w as isize - old as isize); }
        else {
            while s.map.len() >= PER_SITE { match s.order.pop_front() { Some(old) => { if let Some((_, e)) = s.map.remove(&old) { s.weight -= e.weight; total(-(e.weight as isize)); } } None => break } }
            s.weight += w; total(w as isize);
            s.order.push_back(h);
            s.map.insert(h, (fp, r));
        }
        // over the cap: the heaviest place gives up its oldest answers, until all are under seven eighths of it
        while KEPT_WEIGHT.with(|w| w.get()) > KEPT_CAP {
            let Some((_, s)) = m.iter_mut().max_by_key(|(_, s)| s.weight) else { break };
            let goal = KEPT_WEIGHT.with(|w| w.get()).saturating_sub(KEPT_CAP / 8 * 7).min(s.weight);
            let mut freed = 0;
            while freed < goal { match s.order.pop_front() { Some(old) => { if let Some((_, e)) = s.map.remove(&old) { freed += e.weight; } } None => break } }
            if freed == 0 { break; }
            s.weight -= freed; total(-(freed as isize));
        }
    });
}
struct Reused { weight: usize, span: u64, pins: Vec<Pin>, answer: Kept, shape: Vec<Fp>, nums: Vec<(Rc<str>, f64)>, items: Vec<(Rc<str>, Vec<V>)>, held: u64, links: Vec<(Rc<str>, Rc<str>)>, module: Vec<(Rc<str>, V, u64)> }
thread_local! { static UNSTEADY: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }
/// a read of something outside the call's arguments that may answer differently next time (the clock, random
/// numbers, any host global): a call that made one keeps no answer
pub fn unsteady() { UNSTEADY.with(|c| c.set(c.get().wrapping_add(1))); }
fn unsteady_count() -> u64 { UNSTEADY.with(|c| c.get()) }
fn mix(h: u64, x: u64) -> u64 { (h ^ x).wrapping_mul(0x100000001b3).rotate_left(5) }
fn text_hash(t: &str) -> u64 { t.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }
// what a function holds, as far as an answer can depend on it: lists, maps and sets by length and items, records by
// their fields, translated functions by what they hold in turn, texts and numbers by value, Immutable values by
// identity (they don't change). false (keep and give nothing) for a function whose code isn't translated (an app's
// closure or a host callback: its own state and its effects can't be seen), a getter, or more than a bounded walk
fn held_sig(v: &V, depth: usize, h: &mut u64, budget: &mut u32, seen: &mut Seen) -> bool {
    if *budget == 0 || depth > 8 { return false; }
    *budget -= 1;
    // each container once (a closure holding itself, a record holding its parent, one record held twice): later
    // meetings by identity alone
    let at = match v { V::Arr(r) => Rc::as_ptr(r) as *const u8 as usize, V::Obj(r) => Rc::as_ptr(r) as *const u8 as usize,
        V::Func(r) => Rc::as_ptr(r) as *const u8 as usize, V::Host(r) => Rc::as_ptr(r) as *const () as *const u8 as usize, _ => 0 };
    if at != 0 && !seen.first(at) { *h = mix(*h, at as u64); return true; }
    match v {
        V::Undef => *h = mix(*h, 1), V::Null => *h = mix(*h, 2), V::Bool(b) => *h = mix(*h, 3 + *b as u64),
        V::Num(x) => *h = mix(*h, x.to_bits()), V::Str(t) => *h = mix(*h, t.as_ptr() as u64 ^ ((t.len() as u64) << 48)),
        V::Func(f) => match &**f {
            Func::Proc { f: run, bound, .. } => { *h = mix(*h, *run as usize as u64); for b in bound { if !held_sig(b, depth + 1, h, budget, seen) { return false; } } }
            Func::Builtin(name) => *h = mix(*h, text_hash(name)),
            Func::Native(_) | Func::Host(_) => return false,
        },
        V::Arr(a) => { a.hold(); *h = mix(*h, Rc::as_ptr(a) as *const u8 as u64); let a = a.borrow(); *h = mix(*h, a.len() as u64); for x in a.iter() { if !held_sig(x, depth + 1, h, budget, seen) { return false; } } }
        V::Obj(o) => {
            o.hold();
            *h = mix(*h, Rc::as_ptr(o) as *const u8 as u64);
            let o = o.borrow();
            if !o.getters.is_empty() { return false; }
            *h = mix(*h, o.keys.len() as u64);
            for (k, x) in o.keys.iter().zip(&o.vals) { *h = mix(*h, k.as_ptr() as u64 ^ ((k.len() as u64) << 48)); if !held_sig(x, depth + 1, h, budget, seen) { return false; } }
        }
        V::Host(r) => {
            *h = mix(*h, Rc::as_ptr(r) as *const () as *const u8 as u64);
            if crate::adapters::immutable::coll_raw(v).is_some() { return true; }
            let any = r.as_any();
            // a variable a closure captured before it was set: what it holds now
            if let Some(c) = any.downcast_ref::<LateCell>() { c.0.hold(); let x = c.0.borrow().clone(); return held_sig(&x, depth + 1, h, budget, seen); }
            if let Some(m) = any.downcast_ref::<crate::adapters::js::MapV>() { m.entries.hold(); let es = m.entries.borrow(); *h = mix(*h, es.len() as u64); for (k, x) in es.iter() { if !held_sig(k, depth + 1, h, budget, seen) || !held_sig(x, depth + 1, h, budget, seen) { return false; } } }
            else if let Some(st) = any.downcast_ref::<crate::adapters::js::SetV>() { st.items.hold(); let xs = st.items.borrow(); *h = mix(*h, xs.len() as u64); for x in xs.iter() { if !held_sig(x, depth + 1, h, budget, seen) { return false; } } }
            else if crate::adapters::js::big(v).is_none() && !crate::adapters::js::is_symbol(v) { return false; }
        }
    }
    true
}
// addresses met on one walk (open addressing, slots stamped with the walk's number so nothing is cleared; the walk's
// bound keeps it under half full)
struct Seen { slots: Vec<(usize, u32)>, walk: u32 }
impl Seen { fn first(&mut self, at: usize) -> bool { let mut i = (at >> 4).wrapping_mul(0x9E3779B1) & 2047; loop { let (a, w) = self.slots[i]; if w != self.walk { self.slots[i] = (at, self.walk); return true; } if a == at { return false; } i = (i + 1) & 2047; } } }
thread_local! { static SEEN: RefCell<Seen> = RefCell::new(Seen { slots: vec![(0, 0); 2048], walk: 0 }); }
fn held_of(bound: &[V]) -> Option<u64> {
    let (mut h, mut budget) = (0u64, 1024u32);
    SEEN.with(|sn| { let mut seen = sn.borrow_mut(); seen.walk = seen.walk.wrapping_add(1); if seen.walk == 0 { seen.slots.fill((0, 0)); seen.walk = 1; }
        for x in bound { if !held_sig(x, 0, &mut h, &mut budget, &mut seen) { return None; } } Some(()) })?;
    Some(h)
}
// a copy of a kept answer, so what a caller does to the answer it got (as JavaScript makes it fresh on each call)
// reaches neither the kept one nor the next caller's: plain records and lists copied, anything else shared
fn fresh(v: &V, depth: usize, budget: &mut u32) -> Option<V> {
    if *budget == 0 || depth > 8 { return None; }
    *budget -= 1;
    Some(match v {
        V::Arr(a) => { let a = a.borrow(); let mut xs = Vec::with_capacity(a.len()); for x in a.iter() { xs.push(fresh(x, depth + 1, budget)?); } arr(xs) }
        V::Obj(o) => {
            let ob = o.borrow();
            if ob.class.is_some() || ob.proto.is_some() || ob.pobj.is_some() || ob.class_of.is_some() || ob.proto_of.is_some() || !ob.getters.is_empty() { return None; }
            let mut c = Obj::default(); c.keys = ob.keys.clone(); c.vals = Vec::with_capacity(ob.vals.len());
            for x in ob.vals.iter() { c.vals.push(fresh(x, depth + 1, budget)?); }
            V::Obj(Rc::new(Marked::new(c)))
        }
        x => x.clone(),
    })
}
fn fresh_of(v: &V) -> Option<V> { let mut b = 4096u32; fresh(v, 0, &mut b) }
// the report object's fields as they stand: numbers by value, lists by identity and length, anything else by identity
fn report_state(out: &V) -> Option<Vec<(Rc<str>, V, usize)>> {
    let V::Obj(o) = out else { return None };
    Some(o.borrow().keys.iter().zip(&o.borrow().vals).map(|(k, x)| (k.clone(), x.clone(), if let V::Arr(xs) = x { xs.borrow().len() } else { 0 })).collect())
}
thread_local! { static REUSE_ON: std::cell::Cell<bool> = const { std::cell::Cell::new(true) }; }
/// answers reused (the default) or every call run (checks compare the two)
pub fn reuse_answers(on: bool) { REUSE_ON.with(|c| c.set(on)); }
// what a function holds, kept between calls: right while no held container has been written since the walk (the walk
// marks every container it reads as held, and Marked counts each write to one) and the bound values are the same live
// ones (pinned, so an address is not taken by a new value)
thread_local! { static HELD_KEPT: RefCell<std::collections::HashMap<u64, (Vec<Pin>, Option<u64>, u64), KeyHash>> = RefCell::new(Default::default()); }
fn bound_key(bound: &[V]) -> u64 { bound.iter().fold(bound.len() as u64, |h, x| mix(h, match x { V::Arr(r) => Rc::as_ptr(r) as *const u8 as u64, V::Obj(r) => Rc::as_ptr(r) as *const u8 as u64,
    V::Func(r) => Rc::as_ptr(r) as *const u8 as u64, V::Host(r) => Rc::as_ptr(r) as *const () as *const u8 as u64, V::Num(n) => n.to_bits(), V::Str(t) => t.as_ptr() as u64 ^ t.len() as u64, V::Bool(b) => 3 + *b as u64, V::Null => 2, V::Undef => 1 })) }
fn held_cached(bound: &[V]) -> Option<u64> {
    let key = bound_key(bound);
    let now = held_writes();
    if let Some(h) = HELD_KEPT.with(|c| c.borrow().get(&key).and_then(|(pins, h, at)| (*at == now && pins.iter().all(Pin::alive)).then_some(*h))) { return h; }
    let h = held_of(bound);
    let mut pins = vec![];
    for x in bound { match x { V::Obj(o) => pins.push(Pin::O(Rc::downgrade(o))), V::Arr(a) => pins.push(Pin::A(Rc::downgrade(a))), V::Func(f) => pins.push(Pin::F(Rc::downgrade(f))), V::Host(r) => pins.push(Pin::H(Rc::downgrade(r))), _ => {} } }
    HELD_KEPT.with(|c| { let mut c = c.borrow_mut(); if c.len() >= 4096 { c.clear(); } c.insert(key, (pins, h, now)); });
    h
}
/// reuse_call for a typed entry: its arguments as general values are made only when the answer may be reused (not
/// while reuse is off, nor on the calls a place with no reuse for a long run skips), the typed body runs otherwise
/// reuse_call_with for a typed entry answering a record (a closed copy's typed answers): the answer is written down as
/// the record's view and read back as the record (the view knows its record, so reading it back makes nothing); with
/// reuse off, or skipped at this place, the record is answered as it is made
pub fn reuse_call_rec<T: 'static, const N: usize>(site: usize, bound: &[V], args: impl FnOnce() -> [V; N], out_arg: usize, out: &'static str, lent: impl Fn() -> bool, run: impl Fn() -> Result<Rc<T>, V>, back: fn(&V) -> Option<Rc<T>>, to: fn(&Rc<T>) -> V) -> Result<Rc<T>, V> {
    if reads_tracked() || !REUSE_ON.with(|c| c.get()) || reuse_skipped(site) { return run(); }
    let a = args();
    let v = reuse_tried_x::<V, _>(site, bound, &a[..], out_arg, out, &lent, &(), || run().map(|r| to(&r)))?;
    back(&v).ok_or_else(|| error("TypeError", "a reused answer is not its record"))
}
/// How a typed record answer is kept and given again as the record itself (a closed copy's typed answers), with no
/// general view made and none read back: `lists` walks the fields that hold a general value (the report's lists an
/// answer names are found among them); `fresh` makes a new record like this one, each general value through `each`
/// (with its key at the record's own level; None for one inside a nested record)
/// (None: not copied, and the answer is not kept or given again), numbers, texts, booleans and nested records as
/// the record type copies them. The record kept is a copy only the reuse store holds, so it is never changed.
pub struct RecordWays<T> {
    pub lists: fn(&T, &mut dyn FnMut(&str, &V)),
    pub fresh: fn(&T, &mut dyn FnMut(Option<&str>, &V) -> Option<V>) -> Option<Rc<T>>,
}
/// An argument of a reused call: a general value, or a record read in place (ReuseArg): its fields are walked as its
/// view's would be, with no view made and no location list made (a record only this call holds: the wrappers pass one
/// only when it is lent; any other record goes as its view)
pub enum Arg<'a> { V(V), Rec(&'a dyn ReuseArg) }
/// a record field's key: one written in the code, or an extra key the record keeps
pub enum Key<'a> { Lit(&'static str), Rc(&'a Rc<str>) }
/// a record field's value: a general value, or a location list kept as its parent and keys (Loc)
pub enum Field<'a> { V(&'a V), Loc(&'a Loc) }
impl<'a> From<&'a V> for Field<'a> { #[inline] fn from(v: &'a V) -> Self { Field::V(v) } }
impl<'a> From<&'a Loc> for Field<'a> { #[inline] fn from(v: &'a Loc) -> Self { Field::Loc(v) } }
impl Key<'_> {
    #[inline] fn text(&self) -> &str { match self { Key::Lit(k) => k, Key::Rc(k) => k } }
}
/// A record a reused call reads in place (written for each record by the typed writer)
pub trait ReuseArg {
    /// each field present with its key, in the order its view lists them (the order they were set); `each` answering
    /// false stops the walk, which then answers false
    fn fields(&self, each: &mut dyn FnMut(Key<'_>, Field<'_>) -> bool) -> bool;
    /// the value at a key, as the view reads it (undefined when absent)
    fn member(&self, key: &str) -> V;
}
// a reused call's argument list: general values, or Args (records read in place)
trait Args {
    fn n(&self) -> usize;
    // the argument's fingerprint parts (as fingerprint gives them for the value it stands for)
    fn fp(&self, i: usize, fp: &mut Vec<Fp>, pins: &mut Vec<Pin>, skip: Option<&str>) -> bool;
    // what its caller can still see of it (as shared_parts_x)
    fn parts(&self, i: usize, sink: &mut Vec<Fp>, skip: Option<&str>, lent: bool) -> bool;
    fn member(&self, i: usize, key: &'static str) -> R;
}
impl Args for [V] {
    #[inline] fn n(&self) -> usize { self.len() }
    #[inline] fn fp(&self, i: usize, fp: &mut Vec<Fp>, pins: &mut Vec<Pin>, skip: Option<&str>) -> bool { fingerprint(&self[i], fp, pins, 0, skip) }
    #[inline] fn parts(&self, i: usize, sink: &mut Vec<Fp>, skip: Option<&str>, lent: bool) -> bool { shared_parts_x(&self[i], sink, 0, false, skip, 0, lent) }
    #[inline] fn member(&self, i: usize, key: &'static str) -> R { member_lit(&self[i], key) }
}
impl Args for [Arg<'_>] {
    #[inline] fn n(&self) -> usize { self.len() }
    fn fp(&self, i: usize, fp: &mut Vec<Fp>, pins: &mut Vec<Pin>, skip: Option<&str>) -> bool {
        match &self[i] { Arg::V(v) => fingerprint(v, fp, pins, 0, skip), Arg::Rec(r) => rec_fingerprint(*r, fp, pins, skip) }
    }
    fn parts(&self, i: usize, sink: &mut Vec<Fp>, skip: Option<&str>, lent: bool) -> bool {
        match &self[i] { Arg::V(v) => shared_parts_x(v, sink, 0, false, skip, 0, lent), Arg::Rec(r) => rec_parts(*r, sink, skip, lent) }
    }
    fn member(&self, i: usize, key: &'static str) -> R {
        match &self[i] { Arg::V(v) => member_lit(v, key), Arg::Rec(r) => Ok(r.member(key)) }
    }
}
// a record's fingerprint, the same parts as its view's: O(fields present), then each key and its value (none for skip)
fn rec_fingerprint(r: &dyn ReuseArg, fp: &mut Vec<Fp>, pins: &mut Vec<Pin>, skip: Option<&str>) -> bool {
    let at = fp.len(); fp.push(Fp::O(0));
    let mut n = 0usize;
    let ok = r.fields(&mut |k, x| {
        n += 1; fp.push(match k { Key::Lit(t) => Fp::L(t.as_ptr() as usize, t.len()), Key::Rc(t) => Fp::K((*t).clone()) });
        if Some(k.text()) == skip { return true; }
        match x { Field::V(v) => fingerprint(v, fp, pins, 1, None), Field::Loc(l) => loc_fingerprint(l, fp, pins, 1) }
    });
    fp[at] = Fp::O(n);
    ok
}
// what a caller can see of a record lent to the call, as shared_parts_x sees its fresh view (U, then each value but
// skip's): the view would hold each value once more, so a value only the record holds is the call's own when lent;
// a location list is the call's own whether made or not (loc_parts)
fn rec_parts(r: &dyn ReuseArg, sink: &mut Vec<Fp>, skip: Option<&str>, lent: bool) -> bool {
    if sink.len() > 512 { return false; }
    sink.push(Fp::U);
    r.fields(&mut |k, x| {
        if Some(k.text()) == skip { return true; }
        match x {
            Field::V(V::Host(h)) if lent && Rc::strong_count(h) <= 1 => true,
            Field::V(v) => if lent { shared_parts_x(v, sink, 1, false, None, 0, false) } else { shared_parts(v, sink, 1, true, None) },
            Field::Loc(l) => loc_parts(l, sink, 1, lent),
        }
    })
}
// a location's length and items, from its root list (a made list stands for its chain)
fn loc_len(l: &Loc) -> Option<usize> {
    match l { Loc::V(V::Arr(xs)) => Some(xs.borrow().len()), Loc::V(_) => None,
        Loc::Push(p) => match p.made.get() { Some(V::Arr(m)) => Some(m.borrow().len()), Some(_) => None, None => Some(loc_len(&p.parent)? + p.n as usize) } }
}
fn loc_items(l: &Loc, f: &mut dyn FnMut(&V) -> bool) -> bool {
    match l { Loc::V(V::Arr(xs)) => xs.borrow().iter().all(|x| f(x)), Loc::V(_) => false,
        Loc::Push(p) => match p.made.get() { Some(V::Arr(m)) => m.borrow().iter().all(|x| f(x)), Some(_) => false, None => loc_items(&p.parent, f) && p.keys[..p.n as usize].iter().all(|x| f(x)) } }
}
/// a location's fingerprint, the same parts as the list it stands for (A(len), then each item), with no list made
pub(crate) fn loc_fingerprint(l: &Loc, fp: &mut Vec<Fp>, pins: &mut Vec<Pin>, depth: usize) -> bool {
    match l {
        Loc::V(v) => fingerprint(v, fp, pins, depth, None),
        Loc::Push(_) => {
            if fp.len() > 512 || depth > 6 { return false; }
            let Some(n) = loc_len(l) else { return false };
            fp.push(Fp::A(n));
            loc_items(l, &mut |x| fingerprint(x, fp, pins, depth + 1, None))
        }
    }
}
/// what a caller can see of a location: a list given as itself as any value; a location kept as its parent and keys
/// is the call's own (U), made or not, as no one writes a location list or tells two apart (the closed copy's list
/// facts: written after made, identity seen, both false), then its items as held by others (its root list holds them)
pub(crate) fn loc_parts(l: &Loc, sink: &mut Vec<Fp>, depth: usize, lent: bool) -> bool {
    match l {
        Loc::V(v) => if lent { shared_parts_x(v, sink, depth, false, None, 0, false) } else { shared_parts(v, sink, depth, true, None) },
        Loc::Push(_) => {
            if sink.len() > 512 || depth > 6 { return false; }
            sink.push(Fp::U);
            loc_items(l, &mut |x| shared_parts(x, sink, depth + 1, true, None))
        }
    }
}
/// reuse_call_rec, the record kept and given again as itself (RecordWays): same place, fingerprint, held walk, report
/// replay and account as every reused call
pub fn reuse_call_record<'a, T: 'static, const N: usize>(site: usize, bound: &[V], args: impl FnOnce() -> [Arg<'a>; N], out_arg: usize, out: &'static str, lent: impl Fn() -> bool, run: impl Fn() -> Result<Rc<T>, V>, ways: &'static RecordWays<T>) -> Result<Rc<T>, V> {
    if reads_tracked() || !REUSE_ON.with(|c| c.get()) || reuse_skipped(site) { return run(); }
    let a = args();
    let _d = ReuseDepth::enter();
    if let [Arg::V(k), Arg::V(x), ..] = &a[..] { if node_first(site, k, x) { return run(); } }
    reuse_tried_x::<RecAnswer<T>, _>(site, bound, &a[..], out_arg, out, &lent, &ways, || run().map(RecAnswer)).map(|r| r.0)
}
pub fn reuse_call_with<'a, const N: usize>(site: usize, bound: &[V], args: impl FnOnce() -> [Arg<'a>; N], out_arg: usize, out: &'static str, lent: impl Fn() -> bool, f: impl Fn(&[V], &[V]) -> R) -> R {
    if reads_tracked() || !REUSE_ON.with(|c| c.get()) || reuse_skipped(site) { return f(bound, &[]); }
    let a = args();
    reuse_tried_x::<V, _>(site, bound, &a[..], out_arg, out, &lent, &(), || f(bound, &[]))
}
// Each place in the code keeps an account of what reuse costs and what it saves there, in units of work counted, not
// timed (so which calls reuse never depends on how busy the machine is, and the same run makes the same choices):
// - saved: a reused answer saves the calls the run it stands for made (counted when it was written down), each worth
//   SPAN_UNITS
// - cost: every try fingerprints its inputs; a reused answer is copied out; a run written down walks what its caller
//   can see before and after, and copies its answer in (one unit per value or fingerprint part; COPY_UNITS per value copied out)
// - every 256 tries the account is judged: where reuse cost more than it saved, the place runs plainly for its next
//   `rest` calls (4,096, doubling each time it is judged the same way, up to about a million), then tries again
// - a place with no reused answer in 1,024 tries in a row is tried on one call in 32 only, until one is reused
// - which verdict a window gets is the decision table docs/process/reuse-judge.dmn (reuse_place_judge), written into
//   judge_rest below the runtime by rust-js/reuse-judge.mjs: from its first reused answer a place also keeps a lifetime
//   account (what its reused answers and the runs it wrote down cost against what they saved); after enough windows a
//   place whose writing down never pays back rests (1,000 rows: a place wrote 110,000 runs down to reuse 8,000); a
//   place that never reused anything is judged the same way from its start (a place whose other inputs differ on every
//   call wrote 24,000 runs down and reused none)
// The judging is off by default (reuse_self_check(true) turns it on): on an edit chain it judged the busiest place by a
// first validation of misses and doubled the chain's work. Which calls
// reuse changes only how fast an answer comes, never the answer.
#[derive(Default)]
struct Run { windows: u32, windows_all: u32, cost_unreused: u64, life_saved: u64, life_cost: u64, hit_cost: u64, hit_once: bool, missed_in_row: u32, calls: u32, off_until: u32, rest: u32, tries: u32, saved: u64, cost: u64 }
const SPAN_UNITS: u64 = 64;
// a value copied out of a kept answer: a new allocation, read from memory the kept answers spread over (with many
// rows, or one keep per thread, mostly not in the cache), so it costs several units; at 1 unit a place
// whose reused answers only copy out small sub-answers (rows, a complex schema's first check) was judged to win
const COPY_UNITS: u64 = 4;
thread_local! { static REUSE_RUN: RefCell<std::collections::HashMap<usize, Run, KeyHash>> = RefCell::new(Default::default()); }
thread_local! { static REUSE_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; static REUSE_EPOCH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }
/// how deep in reused-call places this call is; each outermost one starts a new check
struct ReuseDepth;
impl ReuseDepth { #[inline] fn enter() -> Self { REUSE_DEPTH.with(|d| { if d.get() == 0 { REUSE_EPOCH.with(|e| e.set(e.get().wrapping_add(1))); } d.set(d.get() + 1); }); ReuseDepth } }
impl Drop for ReuseDepth { #[inline] fn drop(&mut self) { REUSE_DEPTH.with(|d| d.set(d.get() - 1)); } }
thread_local! { static KEY_MET: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
thread_local! { static LAST_MISSED: std::cell::Cell<bool> = const { std::cell::Cell::new(true) }; }
thread_local! { static ENTRIES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }
thread_local! { static SELF_CHECK: std::cell::Cell<bool> = const { std::cell::Cell::new(true) }; }
/// whether places that reuse judge their account and stop trying where reuse costs more than it saves (on by default: first sightings cost nothing, so a cold start no longer reads as a loss)
pub fn reuse_self_check(on: bool) { SELF_CHECK.with(|c| c.set(on)); }
/// whether this call at its place tries reuse (counts the call, and every call at any place)
fn reuse_skipped(site: usize) -> bool {
    ENTRIES.with(|c| c.set(c.get() + 1));
    REUSE_RUN.with(|r| {
        let mut r = r.borrow_mut(); let e = r.entry(site).or_default();
        e.calls = e.calls.wrapping_add(1);
        LAST_MISSED.with(|c| c.set(e.missed_in_row > 0));
        e.calls < e.off_until || (e.missed_in_row > 1024 && e.calls % 32 != 0)
    })
}
fn reuse_account(site: usize, saved: u64, cost: u64) {
    REUSE_RUN.with(|r| {
        let mut r = r.borrow_mut(); let Some(e) = r.get_mut(&site) else { return };
        e.saved += saved; e.cost += cost; e.tries += 1;
        if saved > 0 { e.hit_cost += cost; e.hit_once = true; }
        if e.hit_once { e.life_saved += saved; e.life_cost += cost; } else { e.cost_unreused += cost; }
        if e.tries < 256 { return; }
        // judged on its reused answers: a place stops trying when they cost more than they save, or when, having reused
        // before, in a whole window it reused nothing (a place that never reused is still on its first checks). Writing down inputs is what later reuse pays back, so a window of mostly first
        // checks (a cold start: new schema, edits to come) with some answers reused that pay is not a loss
        if e.hit_once { e.windows = e.windows.saturating_add(1); } else { e.windows_all = e.windows_all.saturating_add(1); }
        // a place that has reused something is judged from its first reused answer; one that never has, from its start
        // (what it wrote down against nothing saved)
        let (windows, life_more) = if e.hit_once { (e.windows, e.life_cost > e.life_saved) } else { (e.windows_all, e.cost_unreused > 0) };
        if SELF_CHECK.with(|c| c.get()) && judge_rest(e.hit_once, e.saved == 0, e.hit_cost > e.saved, windows, life_more) { e.rest = (e.rest.max(2048) * 2).min(1 << 20); e.off_until = e.calls.saturating_add(e.rest); } else { e.rest = 0; }
        if std::env::var_os("AO_REUSE_ACCOUNT").is_some() { eprintln!("reuse site {site:x}: saved {} cost {} -> rest {}", e.saved, e.cost, e.rest); }
        e.tries = 0; e.saved = 0; e.cost = 0; e.hit_cost = 0;
    });
}
pub fn reuse_call(site: usize, bound: &[V], args: &[V], out_arg: usize, out: &'static str, f: impl Fn(&[V], &[V]) -> R) -> R {
    if reads_tracked() || !REUSE_ON.with(|c| c.get()) || reuse_skipped(site) { return f(bound, args); }
    let _d = ReuseDepth::enter();
    if let [k, x, ..] = args { if node_first(site, k, x) { return f(bound, args); } }
    reuse_tried_x::<V, _>(site, bound, args, out_arg, out, &|| false, &(), || f(bound, args))
}
/// (on by default; AO_REUSE_NODE_KEY=0 turns it off) a place's first argument an unchanging data-library collection (a kept schema node) met there with
/// this second argument (by identity) for the first time: no answer was kept for the pair, so the call runs without
/// fingerprinting; met again, it goes the usual way. An identity that comes back after its value was freed only sends
/// the call the usual way, and a different value with the same content only misses a reuse
#[inline]
fn node_first(site: usize, k: &V, x: &V) -> bool {
    thread_local! { static ON: bool = std::env::var("AO_REUSE_NODE_KEY").map_or(true, |v| v != "0"); static MET: RefCell<std::collections::HashMap<u64, u32, KeyHash>> = RefCell::new(Default::default()); }
    // a place whose last try reused an answer is on known inputs: it goes the usual way
    KEY_MET.with(|c| c.set(false));
    if !ON.with(|o| *o) || !LAST_MISSED.with(|c| c.get()) { return false; }
    let V::Host(h) = k else { return false };
    if !crate::adapters::immutable::coll_ready(k).map_or(false, |c| !c.mutable.get()) { return false; }
    let xi: u64 = match x { V::Undef => 1, V::Null => 2, V::Bool(b) => 3 + *b as u64, V::Num(n) => n.to_bits() ^ 0x9e37_79b9_7f4a_7c15, V::Str(s) => s.as_ptr() as u64, V::Arr(a) => Rc::as_ptr(a) as *const u8 as u64, V::Obj(o) => Rc::as_ptr(o) as *const u8 as u64, V::Func(f) => Rc::as_ptr(f) as *const u8 as u64, V::Host(h) => Rc::as_ptr(h) as *const u8 as u64 };
    let key = ((Rc::as_ptr(h) as *const u8 as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ xi).wrapping_mul(0xff51_afd7_ed55_8ccd) ^ site as u64;
    // met in an earlier check (an outermost reused call), the pair is a recheck's: written down now, as its first
    // sight would have been noted; met again in the same check, it goes the usual way (noted, written down next time)
    let now = REUSE_EPOCH.with(|c| c.get());
    let before = MET.with(|m| { let mut m = m.borrow_mut(); if m.len() >= 1 << 16 { m.clear(); } m.insert(key, now) });
    KEY_MET.with(|c| c.set(before.map_or(false, |e| e != now)));
    before.is_none()
}
// lent(): args[out_arg] is the fresh view of a record only this call holds, which holds the view's parts once more
// (asked before the call and again after it, so a record the call hands on is the caller's to see again)
// the input hashes each place has met (up to SEEN_PER_SITE, then started afresh): an input is written down with its
// answer only when it comes a second time. reuse_keep_first(true) writes every input down at once (checks that count runs)
const SEEN_PER_SITE: usize = 4096;
thread_local! { static MET: RefCell<std::collections::HashMap<usize, std::collections::HashSet<u64, KeyHash>, KeyHash>> = RefCell::new(Default::default()); }
thread_local! { static KEEP_FIRST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
/// whether an answer is written down the first time its inputs are met (false, the default: the second time)
pub fn reuse_keep_first(on: bool) { KEEP_FIRST.with(|c| c.set(on)); }
fn seen_before(site: usize, h: u64) -> bool {
    if KEEP_FIRST.with(|c| c.get()) { return true; }
    MET.with(|m| { let mut m = m.borrow_mut(); let s = m.entry(site).or_default(); if s.contains(&h) { return true; } if s.len() >= SEEN_PER_SITE { s.clear(); } s.insert(h); false })
}
// an answer as the reuse store keeps it: a general value (a copy only the store holds) or a typed record (likewise)
enum Kept { V(V), Rec(Rc<dyn std::any::Any>) }
struct RecAnswer<T>(Rc<T>);
// what a reused call answers: how its copy is kept and given again
trait Answer: Sized {
    type Ways: ?Sized;
    // a plain value (text, number, boolean): the only answers kept for a call with no report
    fn plain(&self) -> bool;
    // the copy kept, its own fields' shape (checked before it is given again; none for a record copy, which only the
    // store holds) and the fields that were the report's lists (answer key, report key), with `budget` for copying
    fn keep(&self, ways: &Self::Ways, after: &[(Rc<str>, V, usize)], budget: &mut u32) -> Option<(Kept, Vec<Fp>, Vec<(Rc<str>, Rc<str>)>)>;
    // a fresh copy of what was kept, its fields that were the report's lists this call's report lists (`link`)
    fn again(kept: &Kept, ways: &Self::Ways, links: &[(Rc<str>, Rc<str>)], link: &dyn Fn(&str) -> Option<V>, budget: &mut u32) -> Option<Self>;
}
impl Answer for V {
    type Ways = ();
    fn plain(&self) -> bool { matches!(self, V::Undef | V::Null | V::Bool(_) | V::Num(_) | V::Str(_)) }
    fn keep(&self, _: &(), after: &[(Rc<str>, V, usize)], budget: &mut u32) -> Option<(Kept, Vec<Fp>, Vec<(Rc<str>, Rc<str>)>)> {
        let links: Vec<(Rc<str>, Rc<str>)> = match self { V::Obj(a) => a.borrow().keys.iter().zip(&a.borrow().vals).filter_map(|(k, x)| {
            let V::Arr(x) = x else { return None }; after.iter().find(|(_, r, _)| matches!(r, V::Arr(y) if Rc::ptr_eq(x, y))).map(|(rk, _, _)| (k.clone(), rk.clone())) }).collect(), _ => vec![] };
        let kept = fresh(self, 0, budget)?;
        let shape = shallow(&kept)?;
        Some((Kept::V(kept), shape, links))
    }
    fn again(kept: &Kept, _: &(), links: &[(Rc<str>, Rc<str>)], link: &dyn Fn(&str) -> Option<V>, budget: &mut u32) -> Option<V> {
        let Kept::V(k) = kept else { return None };
        let answer = fresh(k, 0, budget)?;
        if !links.is_empty() { if let V::Obj(a) = &answer { let mut a = a.borrow_mut();
            for (ak, _) in links { if let (Some(i), Some(r)) = (a.keys.iter().position(|x| x == ak), link(ak)) { a.vals[i] = r; } } } }
        Some(answer)
    }
}
impl<T: 'static> Answer for RecAnswer<T> {
    type Ways = &'static RecordWays<T>;
    fn plain(&self) -> bool { false }
    fn keep(&self, ways: &Self::Ways, after: &[(Rc<str>, V, usize)], budget: &mut u32) -> Option<(Kept, Vec<Fp>, Vec<(Rc<str>, Rc<str>)>)> {
        let mut links = vec![];
        (ways.lists)(&self.0, &mut |k, x| { if let V::Arr(x) = x { if let Some((rk, _, _)) = after.iter().find(|(_, r, _)| matches!(r, V::Arr(y) if Rc::ptr_eq(x, y))) { links.push((key_text(k), rk.clone())); } } });
        let kept = (ways.fresh)(&self.0, &mut |_, x| fresh(x, 0, budget))?;
        Some((Kept::Rec(kept), vec![], links))
    }
    fn again(kept: &Kept, ways: &Self::Ways, links: &[(Rc<str>, Rc<str>)], link: &dyn Fn(&str) -> Option<V>, budget: &mut u32) -> Option<Self> {
        let Kept::Rec(k) = kept else { return None };
        let k = k.clone().downcast::<T>().ok()?;
        if links.is_empty() { return (ways.fresh)(&*k, &mut |_, x| fresh(x, 0, budget)).map(RecAnswer); }
        (ways.fresh)(&*k, &mut |key, x| match key.and_then(link) { Some(r) => Some(r), None => fresh(x, 0, budget) }).map(RecAnswer)
    }
}
fn reuse_tried_x<A: Answer, L: Args + ?Sized>(site: usize, bound: &[V], args: &L, out_arg: usize, out: &'static str, lent: &dyn Fn() -> bool, ways: &A::Ways, f: impl FnOnce() -> Result<A, V>) -> Result<A, V> {
    let key_met = KEY_MET.with(|c| c.replace(false));
    let missed = |hit: bool| REUSE_RUN.with(|r| { if let Some(e) = r.borrow_mut().get_mut(&site) { e.missed_in_row = if hit { 0 } else { e.missed_in_row.saturating_add(1) }; } });
    let (mut fp, mut pins) = fp_lists();
    // the place in the code, then what the function holds (each bound value by identity)
    fp.push(Fp::P(site)); fp.push(Fp::A(bound.len()));
    let mut ok = true;
    for x in bound { if !identity(x, &mut fp, &mut pins) { ok = false; break; } }
    if ok { for i in 0..args.n() { if !args.fp(i, &mut fp, &mut pins, if i == out_arg { Some(out) } else { None }) { ok = false; break; } } }
    if !ok { fp_return(fp, pins); return f(); }
    // what the function holds now (its handler lists, records, closures): none when it holds a function whose code isn't
    // translated, as an app's closure may read state no argument shows and have effects a reused answer would skip
    let Some(held) = held_cached(bound) else { fp_return(fp, pins); return f() };
    let report = match if out_arg < args.n() { args.member(out_arg, out) } else { Ok(V::Undef) } { Ok(r) => r, Err(e) => { fp_return(fp, pins); return Err(e); } };
    // a kept answer whose own fields a caller has set since is not given again (its fields are compared by identity:
    // a list in it may be the report's own, which grows); the report's growth is replayed in place
    let fp_h = fp_hash(&fp);
    let hit = KEPT.with(|m| {
        let m = m.borrow();
        let Some(e) = m.get(&site).and_then(|s| s.map.get(&fp_h)).and_then(|(k, e)| (**k == *fp).then_some(e)) else { return None };
        if !e.pins.iter().all(Pin::alive) || matches!(&e.answer, Kept::V(a) if !same_shape(a, &e.shape)) || e.held != held { return None; }
        // the module state it read, as it is now
        if !module_same(&e.module) { return None; }
        // (a call not reused that this one runs inside depends on that state too)
        if !e.module.is_empty() { MODULE_READS.with(|m| { let mut m = m.borrow_mut(); if m.0 > 0 { for r in &e.module { if !m.1.iter().any(|(q, _, _)| *q == r.0) { m.1.push(r.clone()); } } } }); }
        // the answer handed out is a fresh copy (JavaScript makes it anew each call); its fields that were the report's
        // lists are this call's report lists, as the answer names them
        let mut budget = 4096u32;
        let span = e.span;
        match &report {
            V::Obj(o) => {
                let items: Vec<(Rc<str>, Vec<V>)> = e.items.iter().map(|(k, xs)| xs.iter().map(fresh_of).collect::<Option<Vec<V>>>().map(|xs| (k.clone(), xs))).collect::<Option<_>>()?;
                let answer = {
                    let mut o = o.borrow_mut();
                    for (k, d) in &e.nums { if let Some(i) = o.keys.iter().position(|x| x == k) { if let V::Num(n) = o.vals[i] { o.vals[i] = V::Num(n + d); } } }
                    for (k, xs) in items { if let Some(i) = o.keys.iter().position(|x| *x == k) { if let V::Arr(l) = &o.vals[i] { l.borrow_mut().extend(xs); } } }
                    let link = |ak: &str| e.links.iter().find(|(k, _)| &**k == ak).and_then(|(_, rk)| o.keys.iter().position(|x| x == rk).map(|j| o.vals[j].clone()));
                    A::again(&e.answer, ways, &e.links, &link, &mut budget)?
                };
                Some((answer, (4096 - budget) as u64, span))
            }
            V::Undef => { let answer = A::again(&e.answer, ways, &[], &|_| None, &mut budget)?; Some((answer, (4096 - budget) as u64, span)) }
            _ => None,
        }
    });
    missed(hit.is_some());
    if let Some((answer, spent, span)) = hit { reuse_account(site, span * SPAN_UNITS, fp.len() as u64 + COPY_UNITS * spent); fp_return(fp, pins); return Ok(answer); }
    // inputs met here for the first time are only noted (their hash): most never come back (a new schema's first check,
    // the path an edit changed), so writing their run down would be all cost; met again, the run is written down, and
    // from the third time on its answer is reused
    // (a schema node met before with this value counts as met: its first sight ran without fingerprinting)
    if !seen_before(site, fp_h) && !key_met { fp_return(fp, pins); return f(); }
    let cost = std::cell::Cell::new(fp.len() as u64);
    let r = reuse_miss(site, fp_h, fp, pins, bound, args, out_arg, out, lent, ways, report, &cost, f);
    reuse_account(site, 0, cost.get());
    r
}
#[allow(clippy::too_many_arguments)]
fn reuse_miss<A: Answer, L: Args + ?Sized>(site: usize, fp_h: u64, fp: Vec<Fp>, pins: Vec<Pin>, bound: &[V], args: &L, out_arg: usize, out: &'static str, lent: &dyn Fn() -> bool, ways: &A::Ways, report: V, cost: &std::cell::Cell<u64>, f: impl FnOnce() -> Result<A, V>) -> Result<A, V> {
    // each way out that keeps nothing gives the lists back
    macro_rules! give { ($e:expr) => {{ fp_return(fp, pins); return $e; }} }
    let seen_before = { let mut s = scratch(); for i in 0..args.n() { if !args.parts(i, &mut s.0, if i == out_arg { Some(out) } else { None }, i == out_arg && lent()) { give!(f()) } } s };
    let before = if matches!(report, V::Undef) { Some(vec![]) } else { report_state(&report) };
    let steady = unsteady_count();
    let from = MODULE_READS.with(|m| { let mut m = m.borrow_mut(); m.0 += 1; m.1.len() });
    cost.set(cost.get() + 2 * seen_before.0.len() as u64);
    let entries = ENTRIES.with(|c| c.get());
    let ran = f();
    let span = ENTRIES.with(|c| c.get()) - entries + 1;
    let module: Vec<(Rc<str>, V, u64)> = MODULE_READS.with(|m| { let mut m = m.borrow_mut(); m.0 -= 1; let r = m.1[from.min(m.1.len())..].to_vec(); if m.0 == 0 { m.1.clear(); } r });
    let answer = match ran { Ok(a) => a, Err(e) => give!(Err(e)) };
    if unsteady_count() != steady { give!(Ok(answer)) }
    // module state the call read and changed (a list it pushed to): an effect a reused answer would skip
    if !module_same(&module) { give!(Ok(answer)) }
    // with no report (a pure function's answers) only a plain answer (text, number, boolean) is kept: a value made
    // fresh each time stays fresh, as code may tell two of them apart
    if out_arg == usize::MAX && !answer.plain() { give!(Ok(answer)) }
    let Some(before) = before else { give!(Ok(answer)) };
    let after = if matches!(report, V::Undef) { Some(vec![]) } else { report_state(&report) };
    let Some(after) = after else { give!(Ok(answer)) };
    if after.len() != before.len() { give!(Ok(answer)) }
    let (mut nums, mut items) = (vec![], vec![]);
    for ((k, b, bl), (k2, a, al)) in before.iter().zip(&after) {
        if k != k2 { give!(Ok(answer)) }
        match (b, a) {
            (V::Num(x), V::Num(y)) => if x != y { nums.push((k.clone(), y - x)); },
            (V::Arr(x), V::Arr(y)) if Rc::ptr_eq(x, y) && al >= bl => if al > bl { items.push((k.clone(), y.borrow()[*bl..].to_vec())); },
            _ => if !strict_eq(b, a) { give!(Ok(answer)) },
        }
    }
    // the call left what its caller can still see of its arguments as it was (apart from what it reported)
    let mut a2 = scratch();
    for i in 0..args.n() { if !args.parts(i, &mut a2.0, if i == out_arg { Some(out) } else { None }, i == out_arg && lent()) { give!(Ok(answer)) } }
    if a2.0 != seen_before.0 { give!(Ok(answer)) }

    // (what the function holds now; the answer kept is a copy only this store sees, its report lists named by key)
    let Some(held) = held_cached(bound) else { give!(Ok(answer)) };
    let mut budget = 4096u32;
    let Some((kept, shape, links)) = answer.keep(ways, &after, &mut budget) else { give!(Ok(answer)) };
    let Some(items) = items.iter().map(|(k, xs)| xs.iter().map(|x| fresh(x, 0, &mut budget)).collect::<Option<Vec<V>>>().map(|xs| (k.clone(), xs))).collect::<Option<Vec<_>>>() else { give!(Ok(answer)) };
    let weight = 8 + fp.len() + shape.len() + module.len() + (4096 - budget) as usize;
    cost.set(cost.get() + weight as u64);
    let key: Box<[Fp]> = fp.as_slice().into(); fp_return(fp, Vec::new());
    kept_put(site, fp_h, key, Reused { weight, span, pins, answer: kept, shape, nums, items, held, links, module });
    Ok(answer)
}


impl<'a> IntoIterator for &'a Keys { type Item = &'a Rc<str>; type IntoIter = std::slice::Iter<'a, Rc<str>>; fn into_iter(self) -> Self::IntoIter { self.iter() } }

// reuse of a call's answer stays right when what the call can read changes in place (Dec 28 2026: published 0.3.0 gave
// old answers for the first four): a held app closure's own state, its effects, a held record changed, an answer its
// caller changed; also the clock, a captured variable set later, a held JS Map changed
#[cfg(test)]
mod reuse_in_place {
    use super::*;
    use std::cell::Cell;
    thread_local! { static RUNS: Cell<u32> = const { Cell::new(0) }; }
    // checks(value, params{output}) as a validator runs its handlers: each check answering true adds an error to the report
    fn checks(bound: &[V], args: &[V]) -> R {
        RUNS.with(|c| c.set(c.get() + 1));
        let out = member_lit(&args[1], "output")?;
        if let V::Arr(cs) = bound_arg(bound, 0) { for c in cs.borrow().iter().filter(|c| matches!(c, V::Func(_))) {
            if truthy(&call(c, &[args[0].clone()])?) {
                if let V::Arr(es) = member_lit(&out, "errors")? { es.borrow_mut().push(obj(vec![("error", s("bad"))])); }
                let k = to_num(&member_lit(&out, "errCount")?)?; put(&out, &s("errCount"), n(k + 1.0))?;
            } } }
        Ok(obj(vec![("valid", V::Bool(to_num(&member_lit(&out, "errCount")?)? == 0.0)), ("errors", member_lit(&out, "errors")?)]))
    }
    // (these checks count runs from the first call on, so every input is written down the first time it is met)
    fn site(i: usize) -> usize { reuse_keep_first(true); 0x5e7e_0000 + i }
    fn params() -> V { obj(vec![("output", obj(vec![("errors", arr(vec![])), ("errCount", n(0.0))]))]) }
    fn run(i: usize, list: &V, value: &V) -> V { reuse_call(site(i), &[list.clone()], &[value.clone(), params()], 1, "output", checks).unwrap_or_else(|_| panic!("threw")) }
    fn errs(a: &V) -> usize { if let Ok(V::Arr(es)) = member_lit(a, "errors") { es.borrow().len() } else { 99 } }
    fn proc_of(f: ProcFn, bound: Vec<V>) -> V { proc_value(f, bound, "check") }
    fn runs() -> u32 { RUNS.with(|c| c.get()) }
    fn deny(bound: &[V], args: &[V]) -> R { Ok(V::Bool(strict_eq(&args[0], &member_lit(&bound_arg(bound, 0), "deny")?))) }
    fn never(_: &[V], _: &[V]) -> R { Ok(V::Bool(false)) }
    fn late_check(bound: &[V], args: &[V]) -> R { let held = match bound_arg(bound, 0) { V::Host(h) => h.as_any().downcast_ref::<LateCell>().map(|c| c.0.borrow().clone()).unwrap_or(V::Undef), x => x }; Ok(V::Bool(strict_eq(&args[0], &member_lit(&held, "deny")?))) }
    fn clock_check(_: &[V], _: &[V]) -> R { let _ = time_now()?; Ok(V::Bool(false)) }

    #[test]
    fn unchanged_is_reused() {
        let list = arr(vec![proc_of(never, vec![])]);
        let r0 = runs(); run(0, &list, &s("x")); run(0, &list, &s("x"));
        assert_eq!(runs() - r0, 1, "a call with nothing changed runs once");
    }
    #[test]
    fn app_closure_state_and_effects() {
        let strict = Rc::new(Cell::new(false)); let calls = Rc::new(Cell::new(0));
        let (st, cl) = (strict.clone(), calls.clone());
        let f = V::Func(Rc::new(Func::Native(Rc::new(move |_| { cl.set(cl.get() + 1); Ok(V::Bool(st.get())) }))));
        let list = arr(vec![f]);
        assert_eq!(errs(&run(1, &list, &s("x"))), 0);
        strict.set(true);
        assert_eq!(errs(&run(1, &list, &s("x"))), 1, "an app closure's own state changed");
        run(1, &list, &s("x"));
        assert_eq!(calls.get(), 3, "an app closure is called every time, as its effects can't be skipped");
    }
    #[test]
    fn held_record_changed() {
        let cfg = obj(vec![("deny", s("zz"))]);
        let list = arr(vec![proc_of(deny, vec![cfg.clone()])]);
        assert_eq!(errs(&run(2, &list, &s("xy"))), 0);
        put(&cfg, &s("deny"), s("xy")).unwrap_or_else(|_| panic!("threw"));
        assert_eq!(errs(&run(2, &list, &s("xy"))), 1, "a record a held function holds changed in place");
        let more = arr(vec![]);
        let list2 = arr(vec![proc_of(never, vec![]), more.clone()]);
        let r0 = runs(); run(3, &list2, &s("q"));
        if let V::Arr(m) = &more { m.borrow_mut().push(n(1.0)); }
        run(3, &list2, &s("q"));
        assert_eq!(runs() - r0, 2, "a held list changed in place");
    }
    #[test]
    fn answer_changed_by_caller() {
        let list = arr(vec![proc_of(deny, vec![obj(vec![("deny", s("b"))])])]);
        let a1 = run(4, &list, &s("b"));
        if let Ok(V::Arr(es)) = member_lit(&a1, "errors") { es.borrow_mut().push(s("mine")); }
        if let Ok(V::Arr(es)) = member_lit(&a1, "errors") { if let Some(V::Obj(e)) = es.borrow().first() { e.borrow_mut().set("error", s("changed")); } }
        let a2 = run(4, &list, &s("b"));
        assert!(matches!(member_lit(&member_lit(&a2, "errors").unwrap_or_else(|_| panic!("threw")), "0"), Ok(V::Obj(e)) if matches!(e.borrow().get("error"), Some(V::Str(t)) if &*t == "bad")), "nor what it did to a record in it");
        assert_eq!(errs(&a2), 1, "what a caller did to an answer it got reaches no later caller");
        assert!(matches!(member_lit(&a2, "valid"), Ok(V::Bool(false))));
        assert!(!same_value(&a1, &a2), "each call answers a fresh object");
    }
    #[test]
    fn report_list_is_this_calls() {
        let list = arr(vec![proc_of(deny, vec![obj(vec![("deny", s("b"))])])]);
        run(5, &list, &s("b"));
        let p = params(); let out = member_lit(&p, "output").unwrap_or_else(|_| panic!("threw"));
        let a = reuse_call(site(5), &[list.clone()], &[s("b"), p.clone()], 1, "output", checks).unwrap_or_else(|_| panic!("threw"));
        assert!(same_value(&member_lit(&a, "errors").unwrap_or_else(|_| panic!("threw")), &member_lit(&out, "errors").unwrap_or_else(|_| panic!("threw"))), "the answer's errors are this call's report list");
        assert_eq!(errs(&a), 1);
    }
    #[test]
    fn clock_read_keeps_nothing() {
        let list = arr(vec![proc_of(clock_check, vec![])]);
        let r0 = runs(); run(6, &list, &s("x")); run(6, &list, &s("x"));
        assert_eq!(runs() - r0, 2, "a call that read the clock is run again");
    }
    #[test]
    fn captured_variable_set_later() {
        let cell = late_cell();
        let list = arr(vec![proc_of(late_check, vec![V::Host(cell.clone())])]);
        late_set(&cell, &obj(vec![("deny", s("zz"))]));
        assert_eq!(errs(&run(7, &list, &s("xy"))), 0);
        late_set(&cell, &obj(vec![("deny", s("xy"))]));
        assert_eq!(errs(&run(7, &list, &s("xy"))), 1, "a variable a held closure captured was set again");
    }
    fn module_check(_: &[V], args: &[V]) -> R { Ok(V::Bool(strict_eq(&args[0], &property(&app_state(), &s("t_deny_value"))?))) }
    fn module_push(_: &[V], _: &[V]) -> R { if let V::Arr(l) = property(&app_state(), &s("t_calls_value"))? { l.borrow_mut().push(n(1.0)); } Ok(V::Bool(false)) }
    #[test]
    fn module_variable_set_again() {
        put(&app_state(), &s("t_deny_value"), s("zz")).unwrap_or_else(|_| panic!("threw"));
        let list = arr(vec![proc_of(module_check, vec![])]);
        run(9, &list, &s("xy")); assert_eq!(errs(&run(9, &list, &s("xy"))), 0);
        put(&app_state(), &s("t_deny_value"), s("xy")).unwrap_or_else(|_| panic!("threw"));
        assert_eq!(errs(&run(9, &list, &s("xy"))), 1, "a module variable another function set");
    }
    #[test]
    fn module_list_pushed_by_the_call() {
        let calls = arr(vec![]);
        put(&app_state(), &s("t_calls_value"), calls.clone()).unwrap_or_else(|_| panic!("threw"));
        let list = arr(vec![proc_of(module_push, vec![])]);
        for _ in 0..3 { run(10, &list, &s("x")); }
        assert!(matches!(&calls, V::Arr(l) if l.borrow().len() == 3), "a call that changed module state is run every time");
    }
    #[test]
    fn held_js_map_changed() {
        let m = crate::adapters::port("js.new.Map", &[], "").unwrap_or_else(|_| panic!("threw"));
        let list = arr(vec![proc_of(never, vec![]), m.clone()]);
        let r0 = runs(); run(8, &list, &s("x"));
        method_call(&m, &s("set"), &[s("k"), n(1.0)], false, false, "m.set").unwrap_or_else(|_| panic!("threw"));
        run(8, &list, &s("x"));
        assert_eq!(runs() - r0, 2, "a held Map changed in place");
    }
    // a function answering an object that holds a list of `size` numbers for its input, with a report object
    thread_local! { static BIG_RUNS: Cell<u32> = const { Cell::new(0) }; }
    fn big(_: &[V], args: &[V]) -> R {
        BIG_RUNS.with(|c| c.set(c.get() + 1));
        let k = to_num(&args[0])?; let size = to_num(&member_lit(&args[1], "size")?)? as usize;
        Ok(obj(vec![("valid", V::Bool(true)), ("items", arr((0..size).map(|i| n(k + i as f64)).collect()))]))
    }
    fn big_call(site: usize, k: f64, size: usize) -> V {
        reuse_call(site, &[], &[n(k), obj(vec![("size", n(size as f64)), ("output", obj(vec![("errors", arr(vec![]))]))])], 1, "output", big).unwrap_or_else(|_| panic!("threw"))
    }
    #[test]
    fn kept_answers_stay_under_the_weight_cap() {
        // 4,000 different inputs, each answer 200 values: 800,000 units asked to be kept, at most KEPT_CAP stay
        for k in 0..4000 { let a = big_call(site(20 + k % 50), k as f64, 200); assert!(matches!(member_lit(&a, "items"), Ok(V::Arr(l)) if l.borrow().len() == 200)); }
        assert!(reused_weight() <= KEPT_CAP, "kept {} units", reused_weight());
        assert!(reused_weight() > KEPT_CAP / 2, "the cap is used, not emptied: {}", reused_weight());
        // the newest answers are still reused
        let r0 = BIG_RUNS.with(|c| c.get()); let a = big_call(site(20 + 3999 % 50), 3999.0, 200);
        assert_eq!(BIG_RUNS.with(|c| c.get()), r0, "the newest answer is kept");
        assert!(matches!(member_lit(&a, "items"), Ok(V::Arr(l)) if l.borrow().len() == 200));
    }
    #[test]
    fn a_place_where_reuse_loses_stops_trying_unless_told() {
        // the same input again and again: every call after the first is a reused answer, but each copies out 300 values
        // and saves only the one call it stands for (no calls inside it), so reuse costs more than it saves
        // (the judging is off unless asked for: turned on here, and off again for the second half)
        reuse_self_check(true);
        let r0 = BIG_RUNS.with(|c| c.get());
        for _ in 0..2000 { big_call(site(90), 1.0, 300); }
        let ran = BIG_RUNS.with(|c| c.get()) - r0;
        assert!(ran > 1000, "a losing place runs plainly after it is judged ({ran} runs)");
        reuse_self_check(false);
        let r1 = BIG_RUNS.with(|c| c.get());
        for _ in 0..2000 { big_call(site(91), 1.0, 300); }
        assert_eq!(BIG_RUNS.with(|c| c.get()) - r1, 1, "with the judging off, every call after the first is reused");
    }
    #[test]
    fn an_input_is_written_down_the_second_time_and_reused_the_third() {
        let list = arr(vec![proc_of(never, vec![])]);
        let at = site(30); reuse_keep_first(false);
        let call = || reuse_call(at, &[list.clone()], &[s("q"), params()], 1, "output", checks).unwrap_or_else(|_| panic!("threw"));
        let r0 = runs(); call(); call();
        assert_eq!(runs() - r0, 2, "met once, then written down");
        call(); call();
        assert_eq!(runs() - r0, 2, "reused from the third time");
        reuse_keep_first(true);
    }
}
/// x = v, with the old value's drop skipped where it holds nothing to free (no call for undefined, null, booleans, numbers)
#[inline(always)]
pub fn put_v(x: &mut V, v: V) { if matches!(x, V::Undef | V::Null | V::Bool(_) | V::Num(_)) { unsafe { std::ptr::write(x, v) } } else { *x = v } }

// ---- cycle collection: JavaScript frees objects that only reach each other (a parent and its children map, a child
// holding a function that answers its parent); counted references never do. A value that may close a cycle is noted
// when it is made or written to (a function holding values, a Map or Set, an object given a property holding a value):
// a collection walks everything those reach, subtracts the references they hold to each other from their counts, keeps
// what an outside holder still reaches, and empties the rest, which frees them. Anything it cannot look inside counts
// as an outside holder, so a value still in use is never emptied. Noted values that survive are looked at again in
// later collections (a cycle whose last outside holder lets go after the collection).
enum GcNode { Arr(std::rc::Weak<Marked<Vec<V>>>), Obj(std::rc::Weak<Marked<Obj>>), Host(std::rc::Weak<dyn Host>), Func(std::rc::Weak<Func>) }
thread_local! {
    static GC_NOTED: RefCell<Vec<GcNode>> = const { RefCell::new(Vec::new()) };
    static GC_NEXT: std::cell::Cell<usize> = const { std::cell::Cell::new(GC_FIRST) };
    static GC_OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    // young and old: values that lived through a collection are old. A young collection starts from the newly noted
    // values and stops at old ones (counted as held from outside, so an old value is never freed early); a full one
    // starts from the old values too. A list's or object's header holds the full collection count when it became old
    // (old while it equals GC_EPOCH, so a full collection makes every value young again at once); a host's or
    // function's address is in GC_OLD_ADDR (an address freed and reused may read as old: it waits for a full one)
    static GC_OLD: RefCell<Vec<GcNode>> = const { RefCell::new(Vec::new()) };
    static GC_OLD_ADDR: RefCell<std::collections::HashSet<usize, KeyHash>> = RefCell::new(Default::default());
    static GC_EPOCH: std::cell::Cell<u16> = const { std::cell::Cell::new(1) };
    // values alive after the last full collection, and values made old since (a full one falls due when they match)
    static GC_OLD_AT_FULL: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static GC_OLD_NEW: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static GC_FULL_DUE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    // every write that could close a cycle, counted (a host compares it across frames: unchanged = no script ran)
    static GC_MADE: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}
const GC_FIRST: usize = 4_096;
fn gc_same(a: &GcNode, b: &GcNode) -> bool { match (a, b) { (GcNode::Arr(x), GcNode::Arr(y)) => x.ptr_eq(y), (GcNode::Obj(x), GcNode::Obj(y)) => x.ptr_eq(y), (GcNode::Host(x), GcNode::Host(y)) => std::ptr::addr_eq(x.as_ptr(), y.as_ptr()), (GcNode::Func(x), GcNode::Func(y)) => x.ptr_eq(y), _ => false } }
/// a value that can hold others (the only kind a cycle runs through)
#[inline] pub fn gc_container(v: &V) -> bool { matches!(v, V::Obj(_) | V::Arr(_) | V::Func(_) | V::Host(_)) }
fn gc_note(n: GcNode) {
    let len = GC_NOTED.with(|g| { let mut g = g.borrow_mut(); if g.last().is_some_and(|l| gc_same(l, &n)) { return 0; } g.push(n); g.len() });
    // a collection that comes due waits for the host's idle moment (collect_when_idle), so an input or action doesn't
    // pay for it; past GC_YOUNG_WAIT times the mark it runs at once, so a host with no idle moment stays bounded
    if len > 0 && !GC_OFF.with(|c| c.get()) {
        let next = GC_NEXT.with(|c| c.get());
        if len >= GC_YOUNG_WAIT * next { collect_gen(None); } else if len >= next { GC_YOUNG_DUE.with(|c| c.set(true)); }
    }
}
const GC_YOUNG_WAIT: usize = 2;
thread_local! { static GC_YOUNG_DUE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
/// note a value that may now close a cycle
pub fn gc_suspect(v: &V) {
    GC_MADE.with(|c| c.set(c.get() + 1));
    // (an object or list already in the list is not noted again: a collection is due after as many new values as the
    // last one looked at warrants, and the same value written a thousand times is one value)
    match v { V::Obj(r) => if r.note_once() { gc_note(GcNode::Obj(Rc::downgrade(r))) }, V::Arr(r) => if r.note_once() { gc_note(GcNode::Arr(Rc::downgrade(r))) }, V::Host(r) => gc_note(GcNode::Host(Rc::downgrade(r))), V::Func(r) => gc_note(GcNode::Func(Rc::downgrade(r))), _ => {} }
}
pub fn tracked_func(rc: Rc<Func>) -> V { if let Func::Proc { bound, .. } = &*rc { if bound.iter().any(gc_container) { gc_note(GcNode::Func(Rc::downgrade(&rc))); } } V::Func(rc) }
pub fn tracked_host(rc: Rc<dyn Host>) -> V { gc_note(GcNode::Host(Rc::downgrade(&rc))); V::Host(rc) }
/// turn automatic collection off (true) or on; collect_cycles still runs when called
pub fn set_cycle_collection_off(off: bool) { GC_OFF.with(|c| c.set(off)); }
fn gc_addr(v: &V) -> Option<usize> { match v { V::Arr(r) => Some(Rc::as_ptr(r) as *const () as usize), V::Obj(r) => Some(Rc::as_ptr(r) as *const () as usize), V::Host(r) => Some(Rc::as_ptr(r) as *const () as usize), V::Func(r) => Some(Rc::as_ptr(r) as *const () as usize), _ => None } }
// a value's place among a collection's looked-at values (see collect_cycles)
#[inline] fn gc_ix_of(v: &V, index: &std::collections::HashMap<usize, usize, KeyHash>) -> Option<usize> {
    match v { V::Arr(r) => r.gc_ix.get().checked_sub(1).map(|i| i as usize), V::Obj(r) => r.gc_ix.get().checked_sub(1).map(|i| i as usize), V::Host(_) | V::Func(_) => gc_addr(v).and_then(|a| index.get(&a).copied()), _ => None }
}
fn gc_count(v: &V) -> isize { (match v { V::Arr(r) => Rc::strong_count(r), V::Obj(r) => Rc::strong_count(r), V::Host(r) => Rc::strong_count(r), V::Func(r) => Rc::strong_count(r), _ => 0 }) as isize }
// every value v holds; false when it can't be looked inside now (written to at this moment)
fn gc_trace(v: &V, f: &mut dyn FnMut(&V)) -> bool {
    match v {
        V::Arr(r) => match r.try_borrow() { Ok(xs) => { xs.iter().for_each(|x| f(x)); true } Err(_) => false },
        V::Obj(r) => match r.try_borrow() { Ok(o) => { o.vals.iter().for_each(|x| f(x)); if let Some(p) = &o.pobj { f(p); } for (_, g, s) in &o.getters { f(g); f(s); } true } Err(_) => false },
        V::Host(h) => { h.trace(f); true }
        V::Func(p) => { if let Func::Proc { bound, .. } = &**p { bound.iter().for_each(|x| f(x)); } true }
        _ => true,
    }
}
/// how many writes that could close a cycle so far (a host compares it across frames: unchanged means no script ran)
pub fn gc_noted_len() -> u64 { GC_MADE.with(|c| c.get()) }
/// a host's idle moment (a frame in which no script ran): the full collection that fell due during work, if any
pub fn collect_when_idle() -> usize {
    if GC_OFF.with(|c| c.get()) { return 0; }
    // a young collection that waited for this moment first (it is small; a full one walks over the next moments)
    if GC_YOUNG_DUE.with(|c| c.get()) { return collect_gen(None); }
    // a walk begun at an earlier idle moment goes on only while nothing has run since
    let going = GC_PASS.with(|g| g.borrow_mut().take());
    let mut pass = match going {
        Some((p, at)) if at == gc_moment() => p,
        Some((p, _)) => { p.drop_unfinished(); if !GC_FULL_DUE.with(|c| c.get()) { return 0; } GcPass::start(true) }
        None => { if !GC_FULL_DUE.with(|c| c.get()) { return 0; } GcPass::start(true) }
    };
    if pass.walk(GC_IDLE_SLICE) { pass.finish() } else { let at = gc_moment(); GC_PASS.with(|g| *g.borrow_mut() = Some((pass, at))); 0 }
}
/// whether a collection (young or full) fell due during work and waits for an idle moment
pub fn gc_full_due() -> bool { GC_FULL_DUE.with(|c| c.get()) || GC_YOUNG_DUE.with(|c| c.get()) }
/// free every value only unreachable values hold, among those the noted and old values reach (a full collection);
/// answers how many were freed
pub fn collect_cycles() -> usize { collect_gen(Some(true)) }
// young (Some(false)), full (Some(true)) or as due (None): a full collection falls due once as many values have
// become old since the last one as it left alive (the old values doubled); it then waits for the host's idle moment
// (collect_when_idle), unless four times as many have, when it runs at once (the limit when no idle moment comes:
// Dockview at 100 panels, split p99 15 ms at 4x against 28 at 3x; 60 rounds of reset+open level at 56 MB against 50)
fn collect_gen(full: Option<bool>) -> usize {
    // (a full collection going on over idle moments stops first: this one reads the same headers)
    gc_drop_pass();
    GC_YOUNG_DUE.with(|c| c.set(false));
    let (made_old, base) = (GC_OLD_NEW.with(|c| c.get()), GC_OLD_AT_FULL.with(|c| c.get()).max(GC_FIRST));
    let full = full.unwrap_or_else(|| { if made_old >= base { GC_FULL_DUE.with(|c| c.set(true)); } made_old >= 4 * base });
    let mut pass = GcPass::start(full);
    pass.walk(usize::MAX);
    pass.finish()
}
/// one collection: the values looked at (the roots first), the references they hold to each other, and how far the
/// walk has come. A full collection at an idle moment is walked a part at a time over idle moments (collect_when_idle):
/// nothing runs in between, and anything that ran (a write to a list or object, a cycle noted, a call) throws the
/// walk away, so its counts are always those of one moment
struct GcPass {
    full: bool,
    nodes: Vec<V>,
    // where each looked-at value is in nodes: a list's or object's own header holds it (its place + 1, 0 when not in a
    // pass; every header is set back to 0 when the pass ends or is dropped), a host's or function's this map
    index: std::collections::HashMap<usize, usize, KeyHash>,
    // the references the looked-at values hold to each one, counted in the same walk that finds them
    inner: Vec<isize>,
    opaque: Vec<bool>,
    roots: usize,
    // the roots that were noted (the rest came from the old list), and which roots were old already
    noted_roots: usize,
    root_old: Vec<bool>,
    epoch: u16,
    old_addr: std::collections::HashSet<usize, KeyHash>,
    at: usize,
}
impl GcPass {
    fn start(full: bool) -> GcPass {
        let mut noted = GC_NOTED.with(|g| std::mem::take(&mut *g.borrow_mut()));
        let noted_len = noted.len();
        if full { noted.extend(GC_OLD.with(|g| std::mem::take(&mut *g.borrow_mut()))); }
        let epoch = GC_EPOCH.with(|e| e.get());
        // (a full collection looks at old values too: none counts as old until it ends)
        let old_addr = if full { Default::default() } else { GC_OLD_ADDR.with(|g| std::mem::take(&mut *g.borrow_mut())) };
        let mut p = GcPass { full, nodes: Vec::new(), index: Default::default(), inner: Vec::new(), opaque: Vec::new(), roots: 0, noted_roots: 0, root_old: Vec::new(), epoch, old_addr, at: 0 };
        for (k, n) in noted.iter().enumerate() {
            let v = match n { GcNode::Arr(w) => w.upgrade().map(V::Arr), GcNode::Obj(w) => w.upgrade().map(V::Obj), GcNode::Host(w) => w.upgrade().map(V::Host), GcNode::Func(w) => w.upgrade().map(V::Func) };
            if let Some(v) = v { let before = p.nodes.len(); p.add(&v); if k < noted_len && p.nodes.len() > before { p.noted_roots = p.nodes.len(); } }
        }
        p.roots = p.nodes.len();
        // (a root that is old already is in the old list: it isn't put there twice)
        p.root_old = p.nodes.iter().map(|v| p.is_old(v)).collect();
        p
    }
    fn is_old(&self, v: &V) -> bool { gc_is_old(self.full, self.epoch, &self.old_addr, v) }
    // a value's place, added when new
    fn add(&mut self, v: &V) -> Option<usize> { gc_pass_add(&mut self.nodes, &mut self.inner, &mut self.index, v) }
    /// walk up to budget more values; true when every value reached has been walked
    fn walk(&mut self, budget: usize) -> bool {
        let end = self.at.saturating_add(budget);
        // (each reference is counted as the trace hands it over: no copy of it kept)
        let GcPass { full, epoch, old_addr, nodes, index, inner, opaque, at, .. } = self;
        while *at < nodes.len() && *at < end {
            let v = nodes[*at].clone();
            let seen = gc_trace(&v, &mut |x| if gc_container(x) && (gc_ix_of(x, index).is_some() || !gc_is_old(*full, *epoch, old_addr, x)) { if let Some(j) = gc_pass_add(nodes, inner, index, x) { inner[j] += 1; } });
            opaque.push(!seen);
            *at += 1;
        }
        self.at >= self.nodes.len()
    }
    /// a pass not finished: its headers back to 0, and its roots back in their lists (as they were)
    fn drop_unfinished(self) {
        for v in &self.nodes { match v { V::Arr(r) => r.gc_ix.set(0), V::Obj(r) => r.gc_ix.set(0), _ => {} } }
        let node = |v: &V| match v { V::Arr(r) => GcNode::Arr(Rc::downgrade(r)), V::Obj(r) => GcNode::Obj(Rc::downgrade(r)), V::Host(r) => GcNode::Host(Rc::downgrade(r)), V::Func(r) => GcNode::Func(Rc::downgrade(r)), _ => unreachable!() };
        GC_NOTED.with(|g| { let mut g = g.borrow_mut(); let later = std::mem::take(&mut *g); g.extend(self.nodes[..self.noted_roots].iter().map(node)); g.extend(later); });
        if self.full { GC_OLD.with(|g| g.borrow_mut().extend(self.nodes[self.noted_roots..self.roots].iter().map(node))); }
        else { GC_OLD_ADDR.with(|g| *g.borrow_mut() = self.old_addr); }
    }
    fn finish(self) -> usize {
        let GcPass { full, nodes, index, inner, opaque, roots, root_old, old_addr, .. } = self;
        let epoch = if full { GC_EPOCH.with(|e| { let x = match e.get().wrapping_add(1) { 0 => 1, x => x }; e.set(x); x }) } else { self.epoch };
        if full { GC_FULL_DUE.with(|c| c.set(false)); }
        // outside references: the count less this pass's own copy and the references the looked-at values hold
        let mut refs: Vec<isize> = inner.iter().zip(nodes.iter()).map(|(r, v)| gc_count(v) - 1 - *r - match v { V::Host(h) => h.registry_refs(), _ => 0 }).collect();
        let mut reach = vec![false; nodes.len()];
        // groups: a group some of whose values this collection doesn't see is held from outside; one value reached
        // reaches the whole group
        let mut groups: std::collections::HashMap<usize, (usize, Vec<usize>), KeyHash> = Default::default();
        for (i, v) in nodes.iter().enumerate() { if let V::Host(h) = v { if let Some((g, size)) = h.group() { let e = groups.entry(g).or_insert((size, Vec::new())); e.1.push(i); } } }
        let mut group_of: std::collections::HashMap<usize, usize, KeyHash> = Default::default();
        for (g, (size, members)) in &groups { for &i in members { group_of.insert(i, *g); if members.len() < *size { refs[i] = refs[i].max(1); } } }
        let mut stack: Vec<usize> = (0..nodes.len()).filter(|&i| refs[i] > 0 || opaque[i]).collect();
        for &i in &stack { reach[i] = true; }
        while let Some(i) = stack.pop() {
            gc_trace(&nodes[i], &mut |x| if let Some(j) = gc_ix_of(x, &index) { if !reach[j] { reach[j] = true; stack.push(j); } });
            if let Some(g) = group_of.get(&i) { for &j in &groups[g].1 { if !reach[j] { reach[j] = true; stack.push(j); } } }
        }
        let mut freed = 0; let mut junk: Vec<V> = Vec::new(); let mut junk_objs: Vec<Obj> = Vec::new();
        for (i, v) in nodes.iter().enumerate() {
            if reach[i] { continue; }
            freed += 1;
            match v {
                V::Arr(r) => if let Ok(mut xs) = r.try_borrow_mut() { junk.extend(std::mem::take(&mut *xs)); },
                V::Obj(r) => if let Ok(mut o) = r.try_borrow_mut() { junk_objs.push(std::mem::take(&mut *o)); },
                V::Host(h) => h.clear(),
                _ => {}
            }
        }
        // the noted values that live on are old now, and so is everything else that lived (a young collection stops at it)
        let kept: Vec<GcNode> = (0..roots).filter(|&i| reach[i] && !root_old[i]).map(|i| match &nodes[i] { V::Arr(r) => GcNode::Arr(Rc::downgrade(r)), V::Obj(r) => GcNode::Obj(Rc::downgrade(r)), V::Host(r) => GcNode::Host(Rc::downgrade(r)), V::Func(r) => GcNode::Func(Rc::downgrade(r)), _ => unreachable!() }).collect();
        let seen = nodes.len() - freed;
        let mut old_addr = old_addr;
        for (i, v) in nodes.iter().enumerate() {
            match v { V::Arr(r) => { r.gc_ix.set(0); if reach[i] { r.gc_old.set(epoch); } } V::Obj(r) => { r.gc_ix.set(0); if reach[i] { r.gc_old.set(epoch); } } _ => if reach[i] { if let Some(a) = gc_addr(v) { old_addr.insert(a); } } }
            // (an old root is noted again when written to: it may close a new cycle)
            if i < roots && reach[i] { match v { V::Arr(r) => r.noted.set(false), V::Obj(r) => r.noted.set(false), _ => {} } }
        }
        drop(nodes); drop(junk); drop(junk_objs);
        GC_OLD_ADDR.with(|g| *g.borrow_mut() = old_addr);
        GC_OLD.with(|g| g.borrow_mut().extend(kept));
        if full { GC_OLD_AT_FULL.with(|c| c.set(seen)); GC_OLD_NEW.with(|c| c.set(0)); } else { GC_OLD_NEW.with(|c| c.set(c.get() + seen)); }
        // the next collection once as many new notes as this one's work warrants
        GC_NEXT.with(|c| c.set((seen / 2).max(GC_FIRST)));
        freed
    }
}
#[inline]
fn gc_is_old(full: bool, epoch: u16, old_addr: &std::collections::HashSet<usize, KeyHash>, v: &V) -> bool {
    if full { return false; }
    match v { V::Arr(r) => r.gc_old.get() == epoch, V::Obj(r) => r.gc_old.get() == epoch, _ => gc_addr(v).is_some_and(|a| old_addr.contains(&a)) }
}
#[inline]
fn gc_pass_add(nodes: &mut Vec<V>, inner: &mut Vec<isize>, index: &mut std::collections::HashMap<usize, usize, KeyHash>, v: &V) -> Option<usize> {
    match v {
        V::Arr(r) => match r.gc_ix.get() { 0 => r.gc_ix.set(nodes.len() as u32 + 1), k => return Some(k as usize - 1) },
        V::Obj(r) => match r.gc_ix.get() { 0 => r.gc_ix.set(nodes.len() as u32 + 1), k => return Some(k as usize - 1) },
        _ => { let a = gc_addr(v)?; if let Some(&j) = index.get(&a) { return Some(j); } index.insert(a, nodes.len()); }
    }
    nodes.push(v.clone()); inner.push(0); Some(nodes.len() - 1)
}
thread_local! {
    // a full collection walked over idle moments, and what had run when its walk began
    static GC_PASS: RefCell<Option<(GcPass, (u64, u64, u64))>> = const { RefCell::new(None) };
    // every write to a list or object, and every call (a full collection walked over idle moments is thrown away when
    // either moved: its counts would no longer be those of one moment)
    static GC_WRITES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static GC_CALLS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}
fn gc_moment() -> (u64, u64, u64) { (GC_WRITES.with(|c| c.get()), GC_CALLS.with(|c| c.get()), GC_MADE.with(|c| c.get())) }
fn gc_drop_pass() { if let Some((p, _)) = GC_PASS.with(|g| g.borrow_mut().take()) { p.drop_unfinished(); } }
/// how many values a full collection walks per idle moment (the rest at the next ones)
const GC_IDLE_SLICE: usize = 6_000;
#[cfg(test)]
mod cycles {
    use super::*;
    fn answer_bound(bound: &[V], _: &[V]) -> R { Ok(bound_arg(bound, 0)) }
    fn map_set(m: &V, k: &V, x: V) { let _ = method_call(m, &s("set"), &[k.clone(), x], false, false, ""); }
    // a parent holding its children in a Map, each child holding a function that answers the parent (walkBranch's shape)
    fn family() -> (V, std::rc::Weak<Marked<Obj>>, std::rc::Weak<Marked<Obj>>) {
        let parent = obj(vec![("name", s("root"))]);
        let kids = crate::adapters::js::port_globals("new.Map", &[]).unwrap().ok().unwrap();
        put(&parent, &s("children"), kids.clone()).ok().unwrap();
        let child = obj(vec![("ancestor", proc_value(answer_bound, vec![parent.clone()], "ancestor"))]);
        map_set(&kids, &s("a"), child.clone());
        let (V::Obj(p), V::Obj(c)) = (&parent, &child) else { unreachable!() };
        (parent.clone(), Rc::downgrade(p), Rc::downgrade(c))
    }
    // young and old: a cycle of values that lived through a collection waits for a full one (never freed early);
    // a young cycle holding an old value is freed by a young one, and the old value lives on
    #[test]
    fn old_cycles_wait_for_a_full_collection() {
        let (parent, p, c) = family();
        collect_gen(Some(false));
        assert!(p.upgrade().is_some(), "held from outside: lives, and is old now");
        drop(parent);
        collect_gen(Some(false));
        assert!(p.upgrade().is_none() || c.upgrade().is_some(), "a young collection never frees a part of an old cycle alone");
        collect_cycles();
        assert!(p.upgrade().is_none() && c.upgrade().is_none(), "the full collection frees the old cycle");
        let keep = obj(vec![("k", n(1.0))]); gc_suspect(&keep); collect_gen(Some(false));
        let (young, yp, _) = family();
        put(&young, &s("old"), keep.clone()).ok().unwrap();
        drop(young);
        collect_gen(Some(false));
        assert!(yp.upgrade().is_none(), "a young cycle is freed by a young collection");
        assert!(matches!(member(&keep, &s("k")), Ok(V::Num(x)) if x == 1.0), "the old value it held lives on");
    }
    // a host whose trace hands over a copy made for the moment (a handle built from what it keeps): the copy is not an
    // outside holder
    struct Temp { held: RefCell<Option<Rc<Marked<Obj>>>> }
    impl Host for Temp {
        fn kind(&self) -> &'static str { "temp" } fn as_any(&self) -> &dyn std::any::Any { self }
        fn trace(&self, f: &mut dyn FnMut(&V)) { if let Some(o) = &*self.held.borrow() { let v = V::Obj(o.clone()); f(&v); } }
        fn clear(&self) { self.held.borrow_mut().take(); }
    }
    #[test]
    fn a_host_tracing_copies_is_freed() {
        let h = tracked_host(Rc::new(Temp { held: RefCell::new(None) }));
        let o = obj(vec![("host", h.clone())]);
        let V::Obj(rc) = &o else { unreachable!() }; let w = Rc::downgrade(rc);
        if let V::Host(x) = &h { *x.as_any().downcast_ref::<Temp>().unwrap().held.borrow_mut() = Some(rc.clone()); }
        drop(o); drop(h);
        collect_cycles();
        assert!(w.upgrade().is_none(), "the cycle through the host is freed");
    }
    // a full collection at idle moments walks a part at a time; anything that runs in between throws the walk away
    #[test]
    fn idle_collection_walks_in_parts() {
        let fams: Vec<_> = (0..3_000).map(|_| family()).collect();
        let mut kept = Vec::new(); let mut gone = Vec::new();
        for (i, (parent, p, c)) in fams.into_iter().enumerate() { if i % 2 == 0 { kept.push((parent, p, c)); } else { gone.push((p, c)); drop(parent); } }
        // (only the full collection waits here: a young one that came due would free the dropped cycles at once)
        GC_YOUNG_DUE.with(|c| c.set(false));
        GC_FULL_DUE.with(|c| c.set(true));
        assert_eq!(collect_when_idle(), 0, "the first idle moment walks only a part");
        // something runs: the walk is thrown away, and begins again at the next idle moment
        put(&kept[0].0, &s("x"), n(1.0)).ok().unwrap();
        let mut rounds = 0; let mut freed = 0;
        while freed == 0 && rounds < 100 { freed = collect_when_idle(); rounds += 1; }
        assert!(rounds > 1 && freed > 0, "the walk finished over several idle moments");
        assert!(gone.iter().all(|(p, c)| p.upgrade().is_none() && c.upgrade().is_none()), "the cycles nothing holds are freed");
        assert!(kept.iter().all(|(_, p, c)| p.upgrade().is_some() && c.upgrade().is_some()), "the ones held live on");
        drop(kept); collect_cycles();
    }
    // a young collection that comes due waits for the idle moment, up to its limit
    #[test]
    fn young_collection_waits_for_the_idle_moment() {
        collect_cycles();
        // (families made until the mark is passed: each notes a few values)
        let mut gone = Vec::new();
        while !gc_full_due() { let (parent, p, c) = family(); drop(parent); gone.push((p, c)); }
        assert!(gone.iter().any(|(p, _)| p.upgrade().is_some()), "nothing collected inside the work");
        collect_when_idle();
        assert!(gone.iter().all(|(p, c)| p.upgrade().is_none() && c.upgrade().is_none()), "collected at the idle moment");
        // past the limit it runs at once
        let more: Vec<_> = (0..GC_YOUNG_WAIT * GC_NEXT.with(|c| c.get()) + 10).map(|_| { let (parent, p, _) = family(); drop(parent); p }).collect();
        assert!(more.iter().any(|p| p.upgrade().is_none()), "bounded without an idle moment");
        collect_cycles();
    }
    #[test]
    fn unreachable_cycle_is_freed() {
        let (parent, p, c) = family();
        drop(parent);
        assert!(p.upgrade().is_some(), "a cycle outlives its last outside holder under counted references");
        collect_cycles();
        assert!(p.upgrade().is_none() && c.upgrade().is_none(), "the collection frees it");
    }
    // an element of a removed tree, as the page layer gives it: a table holds every one (not counted as holding it),
    // the elements of one tree live together, and each holds what was hung on it (a listener closing over its owner)
    struct Elem { tree: usize, size: usize, held: RefCell<V> }
    impl Host for Elem {
        fn kind(&self) -> &'static str { "elem" } fn as_any(&self) -> &dyn std::any::Any { self }
        fn trace(&self, f: &mut dyn FnMut(&V)) { f(&self.held.borrow()); }
        fn clear(&self) { let x = std::mem::replace(&mut *self.held.borrow_mut(), V::Undef); drop(x); }
        fn registry_refs(&self) -> isize { 1 }
        fn group(&self) -> Option<(usize, usize)> { Some((self.tree, self.size)) }
    }
    fn tree(id: usize) -> (V, V, Vec<V>) {
        let a = tracked_host(Rc::new(Elem { tree: id, size: 2, held: RefCell::new(V::Undef) }));
        let b = tracked_host(Rc::new(Elem { tree: id, size: 2, held: RefCell::new(V::Undef) }));
        // an owner object holding both elements; each element holds the owner (its listener's closure)
        let owner = obj(vec![("a", a.clone()), ("b", b.clone())]); gc_suspect(&owner);
        for e in [&a, &b] { if let V::Host(h) = e { *h.as_any().downcast_ref::<Elem>().unwrap().held.borrow_mut() = owner.clone(); } }
        let table = vec![a.clone(), b.clone()];
        (a, b, table)
    }
    fn holds(e: &V) -> bool { if let V::Host(h) = e { !matches!(*h.as_any().downcast_ref::<Elem>().unwrap().held.borrow(), V::Undef) } else { false } }
    #[test]
    fn element_trees_live_and_die_together() {
        // nothing but the table: both emptied
        let (a, b, table) = tree(1);
        drop(a); drop(b); collect_cycles();
        assert!(!holds(&table[0]) && !holds(&table[1]), "a removed tree nothing reaches lets go of its listeners");
        // one element held from outside: the other keeps what it holds too
        let (a, b, table) = tree(2);
        drop(b); collect_cycles();
        assert!(holds(&table[0]) && holds(&table[1]), "an element held keeps its whole tree");
        drop(a);
        // one element of the tree the collection doesn't see (size 2, one looked at): the tree lives
        let lone = tracked_host(Rc::new(Elem { tree: 3, size: 2, held: RefCell::new(obj(vec![])) }));
        let keep = vec![lone.clone()]; drop(lone); collect_cycles();
        assert!(holds(&keep[0]), "a tree with elements out of sight is held");
        drop(table);
    }
    #[test]
    fn held_cycle_is_kept_whole() {
        let (parent, _, c) = family();
        collect_cycles();
        let child = c.upgrade().expect("held through the parent");
        assert!(strict_eq(&call(&member_lit(&V::Obj(child), "ancestor").ok().unwrap(), &[]).ok().unwrap(), &parent), "its contents are untouched");
        // its last holder lets go after a collection that kept it: a later one still frees it
        drop(parent); collect_cycles();
        assert!(c.upgrade().is_none());
    }
    #[test]
    fn a_value_read_right_now_is_never_emptied() {
        let (parent, p, _) = family();
        let V::Obj(r) = &parent else { unreachable!() };
        let held = r.clone(); drop(parent);
        let reading = held.borrow();
        collect_cycles();
        assert!(reading.keys.len() == 2, "a borrowed object counts as held");
        drop(reading); drop(held); collect_cycles();
        assert!(p.upgrade().is_none());
    }
}
/// A local of written code: a value whose free is answered where it goes out of scope when it holds nothing to free
/// (undefined, null, a boolean or a number), so only a value holding something calls the general free
pub struct Lv(std::mem::ManuallyDrop<V>);
impl Lv { #[inline(always)] pub fn undef() -> Lv { Lv(std::mem::ManuallyDrop::new(V::Undef)) } #[inline(always)] pub fn of(v: V) -> Lv { Lv(std::mem::ManuallyDrop::new(v)) } }
impl std::ops::Deref for Lv { type Target = V; #[inline(always)] fn deref(&self) -> &V { &self.0 } }
impl std::ops::DerefMut for Lv { #[inline(always)] fn deref_mut(&mut self) -> &mut V { &mut self.0 } }
impl Drop for Lv { #[inline(always)] fn drop(&mut self) { if !matches!(*self.0, V::Undef | V::Null | V::Bool(_) | V::Num(_)) { unsafe { std::mem::ManuallyDrop::drop(&mut self.0) } } } }
// a record lent for one call from the caller's stack: the caller marks its address around the call, so the callee's
// answer reuse can count the record's parts as the call's own (no one else can hold a record that lives on the stack)
thread_local! { static LENT_AT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
/// run `f` with the record at `at` marked as lent from the stack (the mark before it is put back after)
#[inline(always)]
pub fn lent_call<T>(at: *const u8, f: impl FnOnce() -> T) -> T {
    let before = LENT_AT.with(|c| c.replace(at as usize));
    let r = f();
    LENT_AT.with(|c| c.set(before));
    r
}
/// whether the record at `at` is the one its caller lent from the stack
#[inline(always)]
pub fn lent_is(at: *const u8) -> bool { LENT_AT.with(|c| c.get() == at as usize) }

/// Whether a value has exactly the shape of a constant a factory knows (the closed copies of a known world,
/// rust-js/variants.mjs): the same lists, object keys in order, texts, numbers, booleans and the same functions
/// (closing over nothing) as a fresh copy made by the constant's own maker (made once per maker), compared item by
/// item. Anything else, or anything changed since, is not the constant.
pub fn known_same(v: &V, maker: ProcFn) -> bool {
    fn same(a: &V, b: &V, depth: u32) -> bool {
        if depth > 24 { return false; }
        match (a, b) {
            (V::Undef, V::Undef) | (V::Null, V::Null) => true,
            (V::Bool(x), V::Bool(y)) => x == y,
            (V::Num(x), V::Num(y)) => x.to_bits() == y.to_bits(),
            (V::Str(x), V::Str(y)) => x == y,
            (V::Arr(x), V::Arr(y)) => { let (Ok(x), Ok(y)) = (x.try_borrow(), y.try_borrow()) else { return false }; x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| same(p, q, depth + 1)) }
            (V::Obj(x), V::Obj(y)) => { let (Ok(x), Ok(y)) = (x.try_borrow(), y.try_borrow()) else { return false };
                x.more.is_none() && y.more.is_none() && x.keys.len() == y.keys.len() && x.keys.iter().zip(y.keys.iter()).all(|(p, q)| p == q) && x.vals.iter().zip(y.vals.iter()).all(|(p, q)| same(p, q, depth + 1)) }
            (V::Func(x), V::Func(y)) => match (&**x, &**y) {
                (Func::Proc { f: f1, bound: b1, method: m1, .. }, Func::Proc { f: f2, bound: b2, method: m2, .. }) => b1.is_empty() && b2.is_empty() && m1 == m2 && *f1 as usize == *f2 as usize,
                _ => false },
            _ => false,
        }
    }
    thread_local! { static KNOWN: RefCell<Vec<(usize, Option<V>)>> = const { RefCell::new(Vec::new()) }; }
    let key = maker as usize;
    let known = KNOWN.with(|k| k.borrow().iter().find(|(m, _)| *m == key).map(|(_, c)| c.clone()));
    let known = match known { Some(c) => c, None => { let c = maker(&[], &[]).ok(); KNOWN.with(|k| k.borrow_mut().push((key, c.clone()))); c } };
    match known { Some(c) => same(v, &c, 0), None => false }
}
/// A typed entry inside a closed copy (rust-js/variants.mjs): a function value of the general code whose general entry
/// is in the copy's table is called through the copy's typed entry of the same process (same signature number);
/// any other value by its own mark, as typed_entry
#[inline]
/// a closed copy's table of typed entries (general entry's address, the copy's signature number, its typed entry),
/// laid out for typed_entry_in: open addressing by the general entry's address, twice as many places as entries
pub fn entry_table(raw: Vec<(usize, u32, usize)>) -> Vec<(usize, u32, usize)> {
    let n = (raw.len() * 2).max(2).next_power_of_two();
    let mut t = vec![(0usize, 0u32, 0usize); n];
    for e in raw { let mut i = (e.0 >> 4) & (n - 1); while t[i].0 != 0 && t[i].0 != e.0 { i = (i + 1) & (n - 1); } t[i] = e; }
    t
}
/// a function value's typed entry in a closed copy: the copy's own entry for a general function of the constant (by
/// the table entry_table made), else the value's own typed mark
#[inline]
pub fn typed_entry_in<'a>(table: &[(usize, u32, usize)], v: &'a V, sig: u32) -> Option<(usize, &'a [V])> {
    if let V::Func(f) = v { if let Func::Proc { f: g, bound, method: false, .. } = &**f {
        let g = *g as usize; let n = table.len() - 1; let mut i = (g >> 4) & n;
        loop {
            let (p, s, e) = table[i];
            if p == g { if s == sig && !tracing() { return Some((e, bound.as_slice())); } break; }
            if p == 0 { break; }
            i = (i + 1) & n;
        }
    } }
    typed_entry(v, sig)
}

// Writes into a bag nobody sees (closed copy, rust-js/bags.mjs): each frame that makes its own scoped record pushes
// whether its bag is its own (nobody else holds the record or the bag; a frame with none makes it). A write asks
// whether its key counts as seen: always when the bag isn't the frame's own; else when a member that may read the key
// can run on this node, which the frame's own test works out once, on the first write that asks. With no frame
// running, every write runs.
struct BagF { own: bool, mask: std::cell::Cell<Option<u64>>, a0: *const V, a1: *const V, f: fn(&V, &V) -> u64 }
thread_local! { static BAG_SEEN: RefCell<Vec<BagF>> = const { RefCell::new(Vec::new()) }; }
pub struct BagFrame;
impl Drop for BagFrame { fn drop(&mut self) { BAG_SEEN.with(|s| { s.borrow_mut().pop(); }); } }
fn never(_: &V, _: &V) -> u64 { !0 }
/// a frame starts: `rec` the record it was handed, `bag` that record's bag field, `a0`/`a1` its first two arguments
/// (alive while the frame runs: the frame's guard is dropped before it returns), `f` its test of which keys a member
/// that may read them can run for
pub fn bag_enter<T>(rec: &Rc<T>, bag: Option<&V>, a0: &V, a1: &V, f: fn(&V, &V) -> u64) -> BagFrame {
    let own = match bag { None => true, Some(b) if !truthy(b) => true, Some(V::Obj(o)) => Rc::strong_count(rec) == 1 && Rc::strong_count(o) == 1, Some(_) => false };
    let own = own && !TRACE.with(|t| t.get()) && !reads_tracked();
    BAG_SEEN.with(|s| s.borrow_mut().push(BagF { own, mask: std::cell::Cell::new(None), a0, a1, f }));
    BagFrame
}
/// a frame whose record is general (no typed record to ask): every key counts as seen
pub fn bag_enter_seen() -> BagFrame { BAG_SEEN.with(|s| s.borrow_mut().push(BagF { own: false, mask: std::cell::Cell::new(None), a0: std::ptr::null(), a1: std::ptr::null(), f: never })); BagFrame }
pub fn bag_seen(bit: u32) -> bool {
    let (own, mask, a0, a1, f) = match BAG_SEEN.with(|s| s.borrow().last().map(|t| (t.own, t.mask.get(), t.a0, t.a1, t.f))) { Some(x) => x, None => return true };
    if !own { return true; }
    let m = match mask { Some(m) => m, None => {
        // SAFETY: a0/a1 point at the frame's arguments, which outlive its guard (see bag_enter)
        let m = f(unsafe { &*a0 }, unsafe { &*a1 });
        BAG_SEEN.with(|s| if let Some(t) = s.borrow().last() { t.mask.set(Some(m)); });
        m } };
    m >> bit & 1 != 0
}
/// what a frame's test knows of its first argument's keys: None when it can't tell (not a data-library map, a record,
/// or reads being tracked), so every key may be there; else the map's held-slot bits, if it has its prepared form
pub fn bag_held_of(first: &V) -> Option<Option<(u128, u8)>> {
    if !matches!(first, V::Host(_)) || reads_tracked() || crate::adapters::immutable::reads_active_any() { return None; }
    let c = crate::adapters::immutable::coll_ready(first)?;
    if c.kind == crate::adapters::immutable::Kind::Record { return None; }
    Some(crate::adapters::immutable::held_and_known(c))
}
fn keys_held(h: &Option<Option<(u128, u8)>>, first: &V, keys: &[(u8, &str)], all: bool) -> bool {
    let Some(held) = h else { return true };
    let has = |&(i, k): &(u8, &str)| match held { Some((b, known)) if i != 255 && i < *known => b & (1u128 << i) != 0, _ => crate::adapters::im_has(first, &s_shared(k), "").map_or(true, |x| truthy(&x)) };
    if all { keys.iter().all(has) } else { keys.iter().any(has) }
}
/// whether a collection may hold every one of these keys (slot, text): false only when one is known to be absent
pub fn may_hold_all(h: &Option<Option<(u128, u8)>>, first: &V, keys: &[(u8, &str)]) -> bool { keys_held(h, first, keys, true) }
/// whether a collection may hold one of these keys (a member's guard keys)
pub fn may_hold_any(h: &Option<Option<(u128, u8)>>, first: &V, keys: &[(u8, &str)]) -> bool { keys_held(h, first, keys, false) }

// written from docs/process/reuse-judge.dmn (reuse_place_judge) by convert/src/steps/writers/rust-js/reuse-judge.mjs
const JUDGE_REST: [[bool; 33]; 16] = [[false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false],
    [false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false],
    [false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false],
    [true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true],
    [false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false],
    [true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true],
    [false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false],
    [true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true],
    [false, false, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true],
    [false, false, false, false, false, false, false, false, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true],
    [false, false, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true],
    [true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true],
    [false, false, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true],
    [true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true],
    [false, false, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true],
    [true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true]];
fn judge_rest(reused: bool, window_none: bool, hits_cost_more: bool, windows: u32, life_cost_more: bool) -> bool {
    JUDGE_REST[reused as usize | (window_none as usize) << 1 | (hits_cost_more as usize) << 2 | (life_cost_more as usize) << 3][(windows as usize).min(32)]
}
