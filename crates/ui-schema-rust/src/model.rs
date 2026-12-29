// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/json-pointer@0.5.0-alpha.2 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust_json_pointer::model::*;

// typed record R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation {
/// the library's own record ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation {
    pub f_error: Option<V>,
    pub f_keywordLocation: Option<V>,
    pub f_instanceLocation: Option<V>,
    pub f_context: Option<V>,
    pub f_output: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 5), an extra key by 5 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation { f_error: None, f_keywordLocation: None, f_instanceLocation: None, f_context: None, f_output: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation {
    pub const KEYS: [&'static str; 5] = ["error", "keywordLocation", "instanceLocation", "context", "output"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_error.as_ref().map(|x| (*x).clone()),
            1 => self.f_keywordLocation.as_ref().map(|x| (*x).clone()),
            2 => self.f_instanceLocation.as_ref().map(|x| (*x).clone()),
            3 => self.f_context.as_ref().map(|x| (*x).clone()),
            4 => self.f_output.as_ref().map(|x| (*x).clone()),
            _ => None,
        }
    }
    /// a key read by its text (a key the code computes, or one the types don't declare)
    pub fn get_dyn(&self, k: &str) -> V {
        if let Some(i) = Self::KEYS.iter().position(|x| *x == k) { return self.field_v(i).unwrap_or(V::Undef); }
        self.extra.iter().find(|(x, _)| &**x == k).map_or(V::Undef, |(_, v)| v.clone())
    }
    pub fn set_extra(&mut self, k: &str, v: V) {
        if let Some(i) = self.extra.iter().position(|(x, _)| &**x == k) { self.extra[i].1 = v; return; }
        self.extra.push((crate::rt::key_text(k), v));
        self.order = crate::rt::order_add(&self.order, &[(5 + self.extra.len() - 1) as u16]);
    }
    /// the record as a plain object, its keys in the order they were set (a new object each time: the model proved
    /// its identity is never seen)
    pub fn to_v(self: &std::rc::Rc<Self>) -> V {
        if let Some(v) = self.view.get() { return v.clone(); }
        let v = self.view.get_or_init(|| self.make_view()).clone();
        crate::rt::view_back_put(&v, self.clone());
        v
    }
    pub fn make_view(&self) -> V {
        // the keys of one order are one shared list (objects of one shape share their keys, as the runtime's spreads do)
        if self.extra.is_empty() {
            thread_local! { static K: std::cell::RefCell<Option<(std::rc::Rc<[u16]>, Vec<u16>, std::rc::Rc<Vec<std::rc::Rc<str>>>)>> = std::cell::RefCell::new(None); }
            let mut vals: Vec<V> = Vec::with_capacity(self.order.len()); let mut have: Vec<u16> = Vec::with_capacity(self.order.len());
            for &c in self.order.iter() { if let Some(v) = self.field_v(c as usize) { vals.push(v); have.push(c); } }
            let keys = K.with(|k| {
                let mut k = k.borrow_mut();
                if let Some((o, h, ks)) = &*k { if std::rc::Rc::ptr_eq(o, &self.order) && *h == have { return ks.clone(); } }
                let ks: std::rc::Rc<Vec<std::rc::Rc<str>>> = std::rc::Rc::new(have.iter().map(|&c| crate::rt::lit_key(Self::KEYS[c as usize])).collect());
                *k = Some((self.order.clone(), have.clone(), ks.clone()));
                ks
            });
            return crate::rt::obj_shared(&keys, vals);
        }
        let mut kv: Vec<(std::rc::Rc<str>, V)> = Vec::with_capacity(self.order.len());
        for &c in self.order.iter() {
            let c = c as usize;
            if c < 5 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 5) { kv.push((k.clone(), v.clone())); }
        }
        crate::rt::obj_of(kv)
    }
    /// a plain object read as this record: None for anything else (a class instance, an object with accessors or a
    /// prototype, a declared key holding a value of another kind), which takes the general path
    pub fn from_v(v: &V) -> Option<std::rc::Rc<Self>> {
        // a view this record (or one like it) made, read back: the record itself
        if let Some(r) = crate::rt::view_back_get::<Self>(v) { return Some(r); }
        let V::Obj(o) = v else { return None };
        let o = o.try_borrow().ok()?;
        if o.class.is_some() || o.proto.is_some() || o.pobj.is_some() || !o.getters.is_empty() || o.class_of.is_some() || o.proto_of.is_some() { return None; }
        let mut r = Self::default();
        // one key list read before: its field codes and order are kept (objects of one shape share their key list)
        thread_local! { static LAST: std::cell::RefCell<Vec<Option<(std::rc::Rc<Vec<std::rc::Rc<str>>>, std::rc::Rc<[u16]>, std::rc::Rc<[u16]>)>>> = std::cell::RefCell::new(vec![None; 64]); }
        let slot = |kr: &std::rc::Rc<Vec<std::rc::Rc<str>>>| (std::rc::Rc::as_ptr(kr) as usize >> 4) & 63;
        let known = o.keys.rc().and_then(|kr| LAST.with(|l| l.borrow()[slot(kr)].as_ref().filter(|(k, _, _)| std::rc::Rc::ptr_eq(k, kr)).map(|(_, c, ord)| (c.clone(), ord.clone()))));
        if let Some((codes, ord)) = known {
            for (&c, x) in codes.iter().zip(&o.vals) {
                match c {
                    0 => { r.f_error = Some(x.clone()); }
                    1 => { r.f_keywordLocation = Some(x.clone()); }
                    2 => { r.f_instanceLocation = Some(x.clone()); }
                    3 => { r.f_context = Some(x.clone()); }
                    4 => { r.f_output = Some(x.clone()); }
                    _ => {}
                }
            }
            r.order = ord;
            let _ = r.view.set(v.clone());
            let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone());
            return Some(r);
        }
        let mut order: Vec<u16> = Vec::with_capacity(o.keys.len());
        for (k, x) in o.keys.iter().zip(&o.vals) {
            match Self::KEYS.iter().position(|y| *y == &**k) {
                Some(0) => { r.f_error = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_keywordLocation = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_instanceLocation = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_context = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_output = Some(x.clone()); order.push(4); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((5 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation }
// typed record R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey {
/// the library's own record ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey {
    pub f_keywordLocation: Option<V>,
    pub f_instanceLocation: Option<V>,
    pub f_instanceKey: Option<V>,
    pub f_output: Option<V>,
    pub f_context: Option<V>,
    pub f_validate: Option<V>,
    pub f_recursive: Option<V>,
    pub f_parentSchema: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 8), an extra key by 8 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey { f_keywordLocation: None, f_instanceLocation: None, f_instanceKey: None, f_output: None, f_context: None, f_validate: None, f_recursive: None, f_parentSchema: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey {
    pub const KEYS: [&'static str; 8] = ["keywordLocation", "instanceLocation", "instanceKey", "output", "context", "validate", "recursive", "parentSchema"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_keywordLocation.as_ref().map(|x| (*x).clone()),
            1 => self.f_instanceLocation.as_ref().map(|x| (*x).clone()),
            2 => self.f_instanceKey.as_ref().map(|x| (*x).clone()),
            3 => self.f_output.as_ref().map(|x| (*x).clone()),
            4 => self.f_context.as_ref().map(|x| (*x).clone()),
            5 => self.f_validate.as_ref().map(|x| (*x).clone()),
            6 => self.f_recursive.as_ref().map(|x| (*x).clone()),
            7 => self.f_parentSchema.as_ref().map(|x| (*x).clone()),
            _ => None,
        }
    }
    /// a key read by its text (a key the code computes, or one the types don't declare)
    pub fn get_dyn(&self, k: &str) -> V {
        if let Some(i) = Self::KEYS.iter().position(|x| *x == k) { return self.field_v(i).unwrap_or(V::Undef); }
        self.extra.iter().find(|(x, _)| &**x == k).map_or(V::Undef, |(_, v)| v.clone())
    }
    pub fn set_extra(&mut self, k: &str, v: V) {
        if let Some(i) = self.extra.iter().position(|(x, _)| &**x == k) { self.extra[i].1 = v; return; }
        self.extra.push((crate::rt::key_text(k), v));
        self.order = crate::rt::order_add(&self.order, &[(8 + self.extra.len() - 1) as u16]);
    }
    /// the record as a plain object, its keys in the order they were set (a new object each time: the model proved
    /// its identity is never seen)
    pub fn to_v(self: &std::rc::Rc<Self>) -> V {
        if let Some(v) = self.view.get() { return v.clone(); }
        let v = self.view.get_or_init(|| self.make_view()).clone();
        crate::rt::view_back_put(&v, self.clone());
        v
    }
    pub fn make_view(&self) -> V {
        // the keys of one order are one shared list (objects of one shape share their keys, as the runtime's spreads do)
        if self.extra.is_empty() {
            thread_local! { static K: std::cell::RefCell<Option<(std::rc::Rc<[u16]>, Vec<u16>, std::rc::Rc<Vec<std::rc::Rc<str>>>)>> = std::cell::RefCell::new(None); }
            let mut vals: Vec<V> = Vec::with_capacity(self.order.len()); let mut have: Vec<u16> = Vec::with_capacity(self.order.len());
            for &c in self.order.iter() { if let Some(v) = self.field_v(c as usize) { vals.push(v); have.push(c); } }
            let keys = K.with(|k| {
                let mut k = k.borrow_mut();
                if let Some((o, h, ks)) = &*k { if std::rc::Rc::ptr_eq(o, &self.order) && *h == have { return ks.clone(); } }
                let ks: std::rc::Rc<Vec<std::rc::Rc<str>>> = std::rc::Rc::new(have.iter().map(|&c| crate::rt::lit_key(Self::KEYS[c as usize])).collect());
                *k = Some((self.order.clone(), have.clone(), ks.clone()));
                ks
            });
            return crate::rt::obj_shared(&keys, vals);
        }
        let mut kv: Vec<(std::rc::Rc<str>, V)> = Vec::with_capacity(self.order.len());
        for &c in self.order.iter() {
            let c = c as usize;
            if c < 8 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 8) { kv.push((k.clone(), v.clone())); }
        }
        crate::rt::obj_of(kv)
    }
    /// a plain object read as this record: None for anything else (a class instance, an object with accessors or a
    /// prototype, a declared key holding a value of another kind), which takes the general path
    pub fn from_v(v: &V) -> Option<std::rc::Rc<Self>> {
        // a view this record (or one like it) made, read back: the record itself
        if let Some(r) = crate::rt::view_back_get::<Self>(v) { return Some(r); }
        let V::Obj(o) = v else { return None };
        let o = o.try_borrow().ok()?;
        if o.class.is_some() || o.proto.is_some() || o.pobj.is_some() || !o.getters.is_empty() || o.class_of.is_some() || o.proto_of.is_some() { return None; }
        let mut r = Self::default();
        // one key list read before: its field codes and order are kept (objects of one shape share their key list)
        thread_local! { static LAST: std::cell::RefCell<Vec<Option<(std::rc::Rc<Vec<std::rc::Rc<str>>>, std::rc::Rc<[u16]>, std::rc::Rc<[u16]>)>>> = std::cell::RefCell::new(vec![None; 64]); }
        let slot = |kr: &std::rc::Rc<Vec<std::rc::Rc<str>>>| (std::rc::Rc::as_ptr(kr) as usize >> 4) & 63;
        let known = o.keys.rc().and_then(|kr| LAST.with(|l| l.borrow()[slot(kr)].as_ref().filter(|(k, _, _)| std::rc::Rc::ptr_eq(k, kr)).map(|(_, c, ord)| (c.clone(), ord.clone()))));
        if let Some((codes, ord)) = known {
            for (&c, x) in codes.iter().zip(&o.vals) {
                match c {
                    0 => { r.f_keywordLocation = Some(x.clone()); }
                    1 => { r.f_instanceLocation = Some(x.clone()); }
                    2 => { r.f_instanceKey = Some(x.clone()); }
                    3 => { r.f_output = Some(x.clone()); }
                    4 => { r.f_context = Some(x.clone()); }
                    5 => { r.f_validate = Some(x.clone()); }
                    6 => { r.f_recursive = Some(x.clone()); }
                    7 => { r.f_parentSchema = Some(x.clone()); }
                    _ => {}
                }
            }
            r.order = ord;
            let _ = r.view.set(v.clone());
            let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone());
            return Some(r);
        }
        let mut order: Vec<u16> = Vec::with_capacity(o.keys.len());
        for (k, x) in o.keys.iter().zip(&o.vals) {
            match Self::KEYS.iter().position(|y| *y == &**k) {
                Some(0) => { r.f_keywordLocation = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_instanceLocation = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_instanceKey = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_output = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_context = Some(x.clone()); order.push(4); }
                Some(5) => { r.f_validate = Some(x.clone()); order.push(5); }
                Some(6) => { r.f_recursive = Some(x.clone()); order.push(6); }
                Some(7) => { r.f_parentSchema = Some(x.clone()); order.push(7); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((8 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey }
// typed record R_CanonicalmakeCanonical_ParentLocationRetrievalUri {
/// the library's own record CanonicalmakeCanonical_ParentLocationRetrievalUri (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_CanonicalmakeCanonical_ParentLocationRetrievalUri {
    pub f_parent: Option<V>,
    pub f_location: Option<V>,
    pub f_retrievalUri: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 3), an extra key by 3 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_CanonicalmakeCanonical_ParentLocationRetrievalUri {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_CanonicalmakeCanonical_ParentLocationRetrievalUri { f_parent: None, f_location: None, f_retrievalUri: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_CanonicalmakeCanonical_ParentLocationRetrievalUri {
    pub const KEYS: [&'static str; 3] = ["parent", "location", "retrievalUri"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_parent.as_ref().map(|x| (*x).clone()),
            1 => self.f_location.as_ref().map(|x| (*x).clone()),
            2 => self.f_retrievalUri.as_ref().map(|x| (*x).clone()),
            _ => None,
        }
    }
    /// a key read by its text (a key the code computes, or one the types don't declare)
    pub fn get_dyn(&self, k: &str) -> V {
        if let Some(i) = Self::KEYS.iter().position(|x| *x == k) { return self.field_v(i).unwrap_or(V::Undef); }
        self.extra.iter().find(|(x, _)| &**x == k).map_or(V::Undef, |(_, v)| v.clone())
    }
    pub fn set_extra(&mut self, k: &str, v: V) {
        if let Some(i) = self.extra.iter().position(|(x, _)| &**x == k) { self.extra[i].1 = v; return; }
        self.extra.push((crate::rt::key_text(k), v));
        self.order = crate::rt::order_add(&self.order, &[(3 + self.extra.len() - 1) as u16]);
    }
    /// the record as a plain object, its keys in the order they were set (a new object each time: the model proved
    /// its identity is never seen)
    pub fn to_v(self: &std::rc::Rc<Self>) -> V {
        if let Some(v) = self.view.get() { return v.clone(); }
        let v = self.view.get_or_init(|| self.make_view()).clone();
        crate::rt::view_back_put(&v, self.clone());
        v
    }
    pub fn make_view(&self) -> V {
        // the keys of one order are one shared list (objects of one shape share their keys, as the runtime's spreads do)
        if self.extra.is_empty() {
            thread_local! { static K: std::cell::RefCell<Option<(std::rc::Rc<[u16]>, Vec<u16>, std::rc::Rc<Vec<std::rc::Rc<str>>>)>> = std::cell::RefCell::new(None); }
            let mut vals: Vec<V> = Vec::with_capacity(self.order.len()); let mut have: Vec<u16> = Vec::with_capacity(self.order.len());
            for &c in self.order.iter() { if let Some(v) = self.field_v(c as usize) { vals.push(v); have.push(c); } }
            let keys = K.with(|k| {
                let mut k = k.borrow_mut();
                if let Some((o, h, ks)) = &*k { if std::rc::Rc::ptr_eq(o, &self.order) && *h == have { return ks.clone(); } }
                let ks: std::rc::Rc<Vec<std::rc::Rc<str>>> = std::rc::Rc::new(have.iter().map(|&c| crate::rt::lit_key(Self::KEYS[c as usize])).collect());
                *k = Some((self.order.clone(), have.clone(), ks.clone()));
                ks
            });
            return crate::rt::obj_shared(&keys, vals);
        }
        let mut kv: Vec<(std::rc::Rc<str>, V)> = Vec::with_capacity(self.order.len());
        for &c in self.order.iter() {
            let c = c as usize;
            if c < 3 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 3) { kv.push((k.clone(), v.clone())); }
        }
        crate::rt::obj_of(kv)
    }
    /// a plain object read as this record: None for anything else (a class instance, an object with accessors or a
    /// prototype, a declared key holding a value of another kind), which takes the general path
    pub fn from_v(v: &V) -> Option<std::rc::Rc<Self>> {
        // a view this record (or one like it) made, read back: the record itself
        if let Some(r) = crate::rt::view_back_get::<Self>(v) { return Some(r); }
        let V::Obj(o) = v else { return None };
        let o = o.try_borrow().ok()?;
        if o.class.is_some() || o.proto.is_some() || o.pobj.is_some() || !o.getters.is_empty() || o.class_of.is_some() || o.proto_of.is_some() { return None; }
        let mut r = Self::default();
        // one key list read before: its field codes and order are kept (objects of one shape share their key list)
        thread_local! { static LAST: std::cell::RefCell<Vec<Option<(std::rc::Rc<Vec<std::rc::Rc<str>>>, std::rc::Rc<[u16]>, std::rc::Rc<[u16]>)>>> = std::cell::RefCell::new(vec![None; 64]); }
        let slot = |kr: &std::rc::Rc<Vec<std::rc::Rc<str>>>| (std::rc::Rc::as_ptr(kr) as usize >> 4) & 63;
        let known = o.keys.rc().and_then(|kr| LAST.with(|l| l.borrow()[slot(kr)].as_ref().filter(|(k, _, _)| std::rc::Rc::ptr_eq(k, kr)).map(|(_, c, ord)| (c.clone(), ord.clone()))));
        if let Some((codes, ord)) = known {
            for (&c, x) in codes.iter().zip(&o.vals) {
                match c {
                    0 => { r.f_parent = Some(x.clone()); }
                    1 => { r.f_location = Some(x.clone()); }
                    2 => { r.f_retrievalUri = Some(x.clone()); }
                    _ => {}
                }
            }
            r.order = ord;
            let _ = r.view.set(v.clone());
            let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone());
            return Some(r);
        }
        let mut order: Vec<u16> = Vec::with_capacity(o.keys.len());
        for (k, x) in o.keys.iter().zip(&o.vals) {
            match Self::KEYS.iter().position(|y| *y == &**k) {
                Some(0) => { r.f_parent = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_location = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_retrievalUri = Some(x.clone()); order.push(2); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((3 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_CanonicalmakeCanonical_ParentLocationRetrievalUri }
// typed record R_CanonicalmakeCanonical_IdParentRetrievalUri {
/// the library's own record CanonicalmakeCanonical_IdParentRetrievalUri (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_CanonicalmakeCanonical_IdParentRetrievalUri {
    pub f_id: Option<V>,
    pub f_parent: Option<V>,
    pub f_retrievalUri: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 3), an extra key by 3 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_CanonicalmakeCanonical_IdParentRetrievalUri {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_CanonicalmakeCanonical_IdParentRetrievalUri { f_id: None, f_parent: None, f_retrievalUri: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_CanonicalmakeCanonical_IdParentRetrievalUri {
    pub const KEYS: [&'static str; 3] = ["id", "parent", "retrievalUri"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_id.as_ref().map(|x| (*x).clone()),
            1 => self.f_parent.as_ref().map(|x| (*x).clone()),
            2 => self.f_retrievalUri.as_ref().map(|x| (*x).clone()),
            _ => None,
        }
    }
    /// a key read by its text (a key the code computes, or one the types don't declare)
    pub fn get_dyn(&self, k: &str) -> V {
        if let Some(i) = Self::KEYS.iter().position(|x| *x == k) { return self.field_v(i).unwrap_or(V::Undef); }
        self.extra.iter().find(|(x, _)| &**x == k).map_or(V::Undef, |(_, v)| v.clone())
    }
    pub fn set_extra(&mut self, k: &str, v: V) {
        if let Some(i) = self.extra.iter().position(|(x, _)| &**x == k) { self.extra[i].1 = v; return; }
        self.extra.push((crate::rt::key_text(k), v));
        self.order = crate::rt::order_add(&self.order, &[(3 + self.extra.len() - 1) as u16]);
    }
    /// the record as a plain object, its keys in the order they were set (a new object each time: the model proved
    /// its identity is never seen)
    pub fn to_v(self: &std::rc::Rc<Self>) -> V {
        if let Some(v) = self.view.get() { return v.clone(); }
        let v = self.view.get_or_init(|| self.make_view()).clone();
        crate::rt::view_back_put(&v, self.clone());
        v
    }
    pub fn make_view(&self) -> V {
        // the keys of one order are one shared list (objects of one shape share their keys, as the runtime's spreads do)
        if self.extra.is_empty() {
            thread_local! { static K: std::cell::RefCell<Option<(std::rc::Rc<[u16]>, Vec<u16>, std::rc::Rc<Vec<std::rc::Rc<str>>>)>> = std::cell::RefCell::new(None); }
            let mut vals: Vec<V> = Vec::with_capacity(self.order.len()); let mut have: Vec<u16> = Vec::with_capacity(self.order.len());
            for &c in self.order.iter() { if let Some(v) = self.field_v(c as usize) { vals.push(v); have.push(c); } }
            let keys = K.with(|k| {
                let mut k = k.borrow_mut();
                if let Some((o, h, ks)) = &*k { if std::rc::Rc::ptr_eq(o, &self.order) && *h == have { return ks.clone(); } }
                let ks: std::rc::Rc<Vec<std::rc::Rc<str>>> = std::rc::Rc::new(have.iter().map(|&c| crate::rt::lit_key(Self::KEYS[c as usize])).collect());
                *k = Some((self.order.clone(), have.clone(), ks.clone()));
                ks
            });
            return crate::rt::obj_shared(&keys, vals);
        }
        let mut kv: Vec<(std::rc::Rc<str>, V)> = Vec::with_capacity(self.order.len());
        for &c in self.order.iter() {
            let c = c as usize;
            if c < 3 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 3) { kv.push((k.clone(), v.clone())); }
        }
        crate::rt::obj_of(kv)
    }
    /// a plain object read as this record: None for anything else (a class instance, an object with accessors or a
    /// prototype, a declared key holding a value of another kind), which takes the general path
    pub fn from_v(v: &V) -> Option<std::rc::Rc<Self>> {
        // a view this record (or one like it) made, read back: the record itself
        if let Some(r) = crate::rt::view_back_get::<Self>(v) { return Some(r); }
        let V::Obj(o) = v else { return None };
        let o = o.try_borrow().ok()?;
        if o.class.is_some() || o.proto.is_some() || o.pobj.is_some() || !o.getters.is_empty() || o.class_of.is_some() || o.proto_of.is_some() { return None; }
        let mut r = Self::default();
        // one key list read before: its field codes and order are kept (objects of one shape share their key list)
        thread_local! { static LAST: std::cell::RefCell<Vec<Option<(std::rc::Rc<Vec<std::rc::Rc<str>>>, std::rc::Rc<[u16]>, std::rc::Rc<[u16]>)>>> = std::cell::RefCell::new(vec![None; 64]); }
        let slot = |kr: &std::rc::Rc<Vec<std::rc::Rc<str>>>| (std::rc::Rc::as_ptr(kr) as usize >> 4) & 63;
        let known = o.keys.rc().and_then(|kr| LAST.with(|l| l.borrow()[slot(kr)].as_ref().filter(|(k, _, _)| std::rc::Rc::ptr_eq(k, kr)).map(|(_, c, ord)| (c.clone(), ord.clone()))));
        if let Some((codes, ord)) = known {
            for (&c, x) in codes.iter().zip(&o.vals) {
                match c {
                    0 => { r.f_id = Some(x.clone()); }
                    1 => { r.f_parent = Some(x.clone()); }
                    2 => { r.f_retrievalUri = Some(x.clone()); }
                    _ => {}
                }
            }
            r.order = ord;
            let _ = r.view.set(v.clone());
            let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone());
            return Some(r);
        }
        let mut order: Vec<u16> = Vec::with_capacity(o.keys.len());
        for (k, x) in o.keys.iter().zip(&o.vals) {
            match Self::KEYS.iter().position(|y| *y == &**k) {
                Some(0) => { r.f_id = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_parent = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_retrievalUri = Some(x.clone()); order.push(2); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((3 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_CanonicalmakeCanonical_IdParentRetrievalUri }
// typed record R_SchemaResourceresourceFromSchema_LocationAncestorCanonicalAncestorLocation {
/// the library's own record SchemaResourceresourceFromSchema_LocationAncestorCanonicalAncestorLocation (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_SchemaResourceresourceFromSchema_LocationAncestorCanonicalAncestorLocation {
    pub f_location: Option<V>,
    pub f_ancestorCanonical: Option<V>,
    pub f_ancestorLocation: Option<V>,
    pub f_retrievalUri: Option<V>,
    pub f_schema: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 5), an extra key by 5 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_SchemaResourceresourceFromSchema_LocationAncestorCanonicalAncestorLocation {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_SchemaResourceresourceFromSchema_LocationAncestorCanonicalAncestorLocation { f_location: None, f_ancestorCanonical: None, f_ancestorLocation: None, f_retrievalUri: None, f_schema: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_SchemaResourceresourceFromSchema_LocationAncestorCanonicalAncestorLocation {
    pub const KEYS: [&'static str; 5] = ["location", "ancestorCanonical", "ancestorLocation", "retrievalUri", "schema"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_location.as_ref().map(|x| (*x).clone()),
            1 => self.f_ancestorCanonical.as_ref().map(|x| (*x).clone()),
            2 => self.f_ancestorLocation.as_ref().map(|x| (*x).clone()),
            3 => self.f_retrievalUri.as_ref().map(|x| (*x).clone()),
            4 => self.f_schema.as_ref().map(|x| (*x).clone()),
            _ => None,
        }
    }
    /// a key read by its text (a key the code computes, or one the types don't declare)
    pub fn get_dyn(&self, k: &str) -> V {
        if let Some(i) = Self::KEYS.iter().position(|x| *x == k) { return self.field_v(i).unwrap_or(V::Undef); }
        self.extra.iter().find(|(x, _)| &**x == k).map_or(V::Undef, |(_, v)| v.clone())
    }
    pub fn set_extra(&mut self, k: &str, v: V) {
        if let Some(i) = self.extra.iter().position(|(x, _)| &**x == k) { self.extra[i].1 = v; return; }
        self.extra.push((crate::rt::key_text(k), v));
        self.order = crate::rt::order_add(&self.order, &[(5 + self.extra.len() - 1) as u16]);
    }
    /// the record as a plain object, its keys in the order they were set (a new object each time: the model proved
    /// its identity is never seen)
    pub fn to_v(self: &std::rc::Rc<Self>) -> V {
        if let Some(v) = self.view.get() { return v.clone(); }
        let v = self.view.get_or_init(|| self.make_view()).clone();
        crate::rt::view_back_put(&v, self.clone());
        v
    }
    pub fn make_view(&self) -> V {
        // the keys of one order are one shared list (objects of one shape share their keys, as the runtime's spreads do)
        if self.extra.is_empty() {
            thread_local! { static K: std::cell::RefCell<Option<(std::rc::Rc<[u16]>, Vec<u16>, std::rc::Rc<Vec<std::rc::Rc<str>>>)>> = std::cell::RefCell::new(None); }
            let mut vals: Vec<V> = Vec::with_capacity(self.order.len()); let mut have: Vec<u16> = Vec::with_capacity(self.order.len());
            for &c in self.order.iter() { if let Some(v) = self.field_v(c as usize) { vals.push(v); have.push(c); } }
            let keys = K.with(|k| {
                let mut k = k.borrow_mut();
                if let Some((o, h, ks)) = &*k { if std::rc::Rc::ptr_eq(o, &self.order) && *h == have { return ks.clone(); } }
                let ks: std::rc::Rc<Vec<std::rc::Rc<str>>> = std::rc::Rc::new(have.iter().map(|&c| crate::rt::lit_key(Self::KEYS[c as usize])).collect());
                *k = Some((self.order.clone(), have.clone(), ks.clone()));
                ks
            });
            return crate::rt::obj_shared(&keys, vals);
        }
        let mut kv: Vec<(std::rc::Rc<str>, V)> = Vec::with_capacity(self.order.len());
        for &c in self.order.iter() {
            let c = c as usize;
            if c < 5 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 5) { kv.push((k.clone(), v.clone())); }
        }
        crate::rt::obj_of(kv)
    }
    /// a plain object read as this record: None for anything else (a class instance, an object with accessors or a
    /// prototype, a declared key holding a value of another kind), which takes the general path
    pub fn from_v(v: &V) -> Option<std::rc::Rc<Self>> {
        // a view this record (or one like it) made, read back: the record itself
        if let Some(r) = crate::rt::view_back_get::<Self>(v) { return Some(r); }
        let V::Obj(o) = v else { return None };
        let o = o.try_borrow().ok()?;
        if o.class.is_some() || o.proto.is_some() || o.pobj.is_some() || !o.getters.is_empty() || o.class_of.is_some() || o.proto_of.is_some() { return None; }
        let mut r = Self::default();
        // one key list read before: its field codes and order are kept (objects of one shape share their key list)
        thread_local! { static LAST: std::cell::RefCell<Vec<Option<(std::rc::Rc<Vec<std::rc::Rc<str>>>, std::rc::Rc<[u16]>, std::rc::Rc<[u16]>)>>> = std::cell::RefCell::new(vec![None; 64]); }
        let slot = |kr: &std::rc::Rc<Vec<std::rc::Rc<str>>>| (std::rc::Rc::as_ptr(kr) as usize >> 4) & 63;
        let known = o.keys.rc().and_then(|kr| LAST.with(|l| l.borrow()[slot(kr)].as_ref().filter(|(k, _, _)| std::rc::Rc::ptr_eq(k, kr)).map(|(_, c, ord)| (c.clone(), ord.clone()))));
        if let Some((codes, ord)) = known {
            for (&c, x) in codes.iter().zip(&o.vals) {
                match c {
                    0 => { r.f_location = Some(x.clone()); }
                    1 => { r.f_ancestorCanonical = Some(x.clone()); }
                    2 => { r.f_ancestorLocation = Some(x.clone()); }
                    3 => { r.f_retrievalUri = Some(x.clone()); }
                    4 => { r.f_schema = Some(x.clone()); }
                    _ => {}
                }
            }
            r.order = ord;
            let _ = r.view.set(v.clone());
            let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone());
            return Some(r);
        }
        let mut order: Vec<u16> = Vec::with_capacity(o.keys.len());
        for (k, x) in o.keys.iter().zip(&o.vals) {
            match Self::KEYS.iter().position(|y| *y == &**k) {
                Some(0) => { r.f_location = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_ancestorCanonical = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_ancestorLocation = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_retrievalUri = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_schema = Some(x.clone()); order.push(4); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((5 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_SchemaResourceresourceFromSchema_LocationAncestorCanonicalAncestorLocation }
// typed record R_SchemaResourceresourceFromSchema_Dialect {
/// the library's own record SchemaResourceresourceFromSchema_Dialect (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_SchemaResourceresourceFromSchema_Dialect {
    pub f_dialect: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 1), an extra key by 1 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_SchemaResourceresourceFromSchema_Dialect {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_SchemaResourceresourceFromSchema_Dialect { f_dialect: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_SchemaResourceresourceFromSchema_Dialect {
    pub const KEYS: [&'static str; 1] = ["dialect"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_dialect.as_ref().map(|x| (*x).clone()),
            _ => None,
        }
    }
    /// a key read by its text (a key the code computes, or one the types don't declare)
    pub fn get_dyn(&self, k: &str) -> V {
        if let Some(i) = Self::KEYS.iter().position(|x| *x == k) { return self.field_v(i).unwrap_or(V::Undef); }
        self.extra.iter().find(|(x, _)| &**x == k).map_or(V::Undef, |(_, v)| v.clone())
    }
    pub fn set_extra(&mut self, k: &str, v: V) {
        if let Some(i) = self.extra.iter().position(|(x, _)| &**x == k) { self.extra[i].1 = v; return; }
        self.extra.push((crate::rt::key_text(k), v));
        self.order = crate::rt::order_add(&self.order, &[(1 + self.extra.len() - 1) as u16]);
    }
    /// the record as a plain object, its keys in the order they were set (a new object each time: the model proved
    /// its identity is never seen)
    pub fn to_v(self: &std::rc::Rc<Self>) -> V {
        if let Some(v) = self.view.get() { return v.clone(); }
        let v = self.view.get_or_init(|| self.make_view()).clone();
        crate::rt::view_back_put(&v, self.clone());
        v
    }
    pub fn make_view(&self) -> V {
        // the keys of one order are one shared list (objects of one shape share their keys, as the runtime's spreads do)
        if self.extra.is_empty() {
            thread_local! { static K: std::cell::RefCell<Option<(std::rc::Rc<[u16]>, Vec<u16>, std::rc::Rc<Vec<std::rc::Rc<str>>>)>> = std::cell::RefCell::new(None); }
            let mut vals: Vec<V> = Vec::with_capacity(self.order.len()); let mut have: Vec<u16> = Vec::with_capacity(self.order.len());
            for &c in self.order.iter() { if let Some(v) = self.field_v(c as usize) { vals.push(v); have.push(c); } }
            let keys = K.with(|k| {
                let mut k = k.borrow_mut();
                if let Some((o, h, ks)) = &*k { if std::rc::Rc::ptr_eq(o, &self.order) && *h == have { return ks.clone(); } }
                let ks: std::rc::Rc<Vec<std::rc::Rc<str>>> = std::rc::Rc::new(have.iter().map(|&c| crate::rt::lit_key(Self::KEYS[c as usize])).collect());
                *k = Some((self.order.clone(), have.clone(), ks.clone()));
                ks
            });
            return crate::rt::obj_shared(&keys, vals);
        }
        let mut kv: Vec<(std::rc::Rc<str>, V)> = Vec::with_capacity(self.order.len());
        for &c in self.order.iter() {
            let c = c as usize;
            if c < 1 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 1) { kv.push((k.clone(), v.clone())); }
        }
        crate::rt::obj_of(kv)
    }
    /// a plain object read as this record: None for anything else (a class instance, an object with accessors or a
    /// prototype, a declared key holding a value of another kind), which takes the general path
    pub fn from_v(v: &V) -> Option<std::rc::Rc<Self>> {
        // a view this record (or one like it) made, read back: the record itself
        if let Some(r) = crate::rt::view_back_get::<Self>(v) { return Some(r); }
        let V::Obj(o) = v else { return None };
        let o = o.try_borrow().ok()?;
        if o.class.is_some() || o.proto.is_some() || o.pobj.is_some() || !o.getters.is_empty() || o.class_of.is_some() || o.proto_of.is_some() { return None; }
        let mut r = Self::default();
        // one key list read before: its field codes and order are kept (objects of one shape share their key list)
        thread_local! { static LAST: std::cell::RefCell<Vec<Option<(std::rc::Rc<Vec<std::rc::Rc<str>>>, std::rc::Rc<[u16]>, std::rc::Rc<[u16]>)>>> = std::cell::RefCell::new(vec![None; 64]); }
        let slot = |kr: &std::rc::Rc<Vec<std::rc::Rc<str>>>| (std::rc::Rc::as_ptr(kr) as usize >> 4) & 63;
        let known = o.keys.rc().and_then(|kr| LAST.with(|l| l.borrow()[slot(kr)].as_ref().filter(|(k, _, _)| std::rc::Rc::ptr_eq(k, kr)).map(|(_, c, ord)| (c.clone(), ord.clone()))));
        if let Some((codes, ord)) = known {
            for (&c, x) in codes.iter().zip(&o.vals) {
                match c {
                    0 => { r.f_dialect = Some(x.clone()); }
                    _ => {}
                }
            }
            r.order = ord;
            let _ = r.view.set(v.clone());
            let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone());
            return Some(r);
        }
        let mut order: Vec<u16> = Vec::with_capacity(o.keys.len());
        for (k, x) in o.keys.iter().zip(&o.vals) {
            match Self::KEYS.iter().position(|y| *y == &**k) {
                Some(0) => { r.f_dialect = Some(x.clone()); order.push(0); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((1 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_SchemaResourceresourceFromSchema_Dialect }
// typed record R_SchemaResourceresourceFromSchema_OnSchemaOnRef {
/// the library's own record SchemaResourceresourceFromSchema_OnSchemaOnRef (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_SchemaResourceresourceFromSchema_OnSchemaOnRef {
    pub f_onSchema: Option<V>,
    pub f_onRef: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 2), an extra key by 2 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_SchemaResourceresourceFromSchema_OnSchemaOnRef {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_SchemaResourceresourceFromSchema_OnSchemaOnRef { f_onSchema: None, f_onRef: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_SchemaResourceresourceFromSchema_OnSchemaOnRef {
    pub const KEYS: [&'static str; 2] = ["onSchema", "onRef"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_onSchema.as_ref().map(|x| (*x).clone()),
            1 => self.f_onRef.as_ref().map(|x| (*x).clone()),
            _ => None,
        }
    }
    /// a key read by its text (a key the code computes, or one the types don't declare)
    pub fn get_dyn(&self, k: &str) -> V {
        if let Some(i) = Self::KEYS.iter().position(|x| *x == k) { return self.field_v(i).unwrap_or(V::Undef); }
        self.extra.iter().find(|(x, _)| &**x == k).map_or(V::Undef, |(_, v)| v.clone())
    }
    pub fn set_extra(&mut self, k: &str, v: V) {
        if let Some(i) = self.extra.iter().position(|(x, _)| &**x == k) { self.extra[i].1 = v; return; }
        self.extra.push((crate::rt::key_text(k), v));
        self.order = crate::rt::order_add(&self.order, &[(2 + self.extra.len() - 1) as u16]);
    }
    /// the record as a plain object, its keys in the order they were set (a new object each time: the model proved
    /// its identity is never seen)
    pub fn to_v(self: &std::rc::Rc<Self>) -> V {
        if let Some(v) = self.view.get() { return v.clone(); }
        let v = self.view.get_or_init(|| self.make_view()).clone();
        crate::rt::view_back_put(&v, self.clone());
        v
    }
    pub fn make_view(&self) -> V {
        // the keys of one order are one shared list (objects of one shape share their keys, as the runtime's spreads do)
        if self.extra.is_empty() {
            thread_local! { static K: std::cell::RefCell<Option<(std::rc::Rc<[u16]>, Vec<u16>, std::rc::Rc<Vec<std::rc::Rc<str>>>)>> = std::cell::RefCell::new(None); }
            let mut vals: Vec<V> = Vec::with_capacity(self.order.len()); let mut have: Vec<u16> = Vec::with_capacity(self.order.len());
            for &c in self.order.iter() { if let Some(v) = self.field_v(c as usize) { vals.push(v); have.push(c); } }
            let keys = K.with(|k| {
                let mut k = k.borrow_mut();
                if let Some((o, h, ks)) = &*k { if std::rc::Rc::ptr_eq(o, &self.order) && *h == have { return ks.clone(); } }
                let ks: std::rc::Rc<Vec<std::rc::Rc<str>>> = std::rc::Rc::new(have.iter().map(|&c| crate::rt::lit_key(Self::KEYS[c as usize])).collect());
                *k = Some((self.order.clone(), have.clone(), ks.clone()));
                ks
            });
            return crate::rt::obj_shared(&keys, vals);
        }
        let mut kv: Vec<(std::rc::Rc<str>, V)> = Vec::with_capacity(self.order.len());
        for &c in self.order.iter() {
            let c = c as usize;
            if c < 2 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 2) { kv.push((k.clone(), v.clone())); }
        }
        crate::rt::obj_of(kv)
    }
    /// a plain object read as this record: None for anything else (a class instance, an object with accessors or a
    /// prototype, a declared key holding a value of another kind), which takes the general path
    pub fn from_v(v: &V) -> Option<std::rc::Rc<Self>> {
        // a view this record (or one like it) made, read back: the record itself
        if let Some(r) = crate::rt::view_back_get::<Self>(v) { return Some(r); }
        let V::Obj(o) = v else { return None };
        let o = o.try_borrow().ok()?;
        if o.class.is_some() || o.proto.is_some() || o.pobj.is_some() || !o.getters.is_empty() || o.class_of.is_some() || o.proto_of.is_some() { return None; }
        let mut r = Self::default();
        // one key list read before: its field codes and order are kept (objects of one shape share their key list)
        thread_local! { static LAST: std::cell::RefCell<Vec<Option<(std::rc::Rc<Vec<std::rc::Rc<str>>>, std::rc::Rc<[u16]>, std::rc::Rc<[u16]>)>>> = std::cell::RefCell::new(vec![None; 64]); }
        let slot = |kr: &std::rc::Rc<Vec<std::rc::Rc<str>>>| (std::rc::Rc::as_ptr(kr) as usize >> 4) & 63;
        let known = o.keys.rc().and_then(|kr| LAST.with(|l| l.borrow()[slot(kr)].as_ref().filter(|(k, _, _)| std::rc::Rc::ptr_eq(k, kr)).map(|(_, c, ord)| (c.clone(), ord.clone()))));
        if let Some((codes, ord)) = known {
            for (&c, x) in codes.iter().zip(&o.vals) {
                match c {
                    0 => { r.f_onSchema = Some(x.clone()); }
                    1 => { r.f_onRef = Some(x.clone()); }
                    _ => {}
                }
            }
            r.order = ord;
            let _ = r.view.set(v.clone());
            let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone());
            return Some(r);
        }
        let mut order: Vec<u16> = Vec::with_capacity(o.keys.len());
        for (k, x) in o.keys.iter().zip(&o.vals) {
            match Self::KEYS.iter().position(|y| *y == &**k) {
                Some(0) => { r.f_onSchema = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_onRef = Some(x.clone()); order.push(1); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((2 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_SchemaResourceresourceFromSchema_OnSchemaOnRef }

/// typed entry of CommonTypings_isSomeSchema (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_CommonTypings_isSomeSchema(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_CommonTypings_isSomeSchema(bound, a_0)); }
    let v_schema: &V = a_0;
    return Ok((adapters::is_map_of(&(*v_schema))?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// isSomeSchema (packages/ui-schema/src/CommonTypings/CommonTypings.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/CommonTypings/CommonTypings.ts:23#isSomeSchema
pub fn p_CommonTypings_isSomeSchema(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_CommonTypings_isSomeSchema(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    return Ok((adapters::is_map_of(&(*v_schema))?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// fromJSOrderedStrict (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:27#fromJSOrderedStrict
pub fn p_createMap_fromJSOrderedStrict(bound: &[V], args: &[V]) -> R {
    let v_js = args.get(0).unwrap_or(&V::Undef);
    return Ok((traced("createMap_fromJSOrdered", &[(*v_js).clone()], p_createMap_fromJSOrdered)?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createOrderedStrict (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:39#createOrderedStrict
pub fn p_createMap_createOrderedStrict(bound: &[V], args: &[V]) -> R {
    let v_data = args.get(0).unwrap_or(&V::Undef);
    return Ok((traced("createMap_createOrdered", &[(*v_data).clone()], p_createMap_createOrdered)?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createOrderedMapStrict (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:45#createOrderedMapStrict
pub fn p_createMap_createOrderedMapStrict(bound: &[V], args: &[V]) -> R {
    let v_data = args.get(0).unwrap_or(&V::Undef);
    return Ok((traced("createMap_createOrderedMap", &[(*v_data).clone()], p_createMap_createOrderedMap)?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createMapStrict (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:51#createMapStrict
pub fn p_createMap_createMapStrict(bound: &[V], args: &[V]) -> R {
    let v_data = args.get(0).unwrap_or(&V::Undef);
    return Ok((traced("createMap_createMap", &[(*v_data).clone()], p_createMap_createMap)?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of createMap_fromJSOrdered (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_createMap_fromJSOrdered(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_createMap_fromJSOrdered(bound, a_0)); }
    let v_js: &V = a_0;
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    if (!(type_is(v_js, "object")) || (strict_eq(v_js, &V::Null))) {
        crate::rt::put_v(&mut *v_t_8, (*v_js).clone());
    } else {
        if (kind_is(v_js, "list")) {
            crate::rt::put_v(&mut *v_t_7, (adapters::lib_method("immutable.toList", &[(adapters::lib_method("immutable.map", &[(adapters::port("immutable.Seq", &[(*v_js).clone()], "Seq")?), declared_value(crate::rt::with_typed(export_value(p_createMap_fromJSOrdered, "fromJSOrdered", "createMap_fromJSOrdered"), 2209869151, t_createMap_fromJSOrdered as usize), p_createMap_fromJSOrdered as ProcFn)], "")?)], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_7, (adapters::lib_method("immutable.toOrderedMap", &[(adapters::lib_method("immutable.map", &[(adapters::port("immutable.Seq", &[(*v_js).clone()], "Seq")?), declared_value(crate::rt::with_typed(export_value(p_createMap_fromJSOrdered, "fromJSOrdered", "createMap_fromJSOrdered"), 2209869151, t_createMap_fromJSOrdered as usize), p_createMap_fromJSOrdered as ProcFn)], "")?)], "")?));
        }
        crate::rt::put_v(&mut *v_t_8, v_t_7.clone());
    }
    return Ok(v_t_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// fromJSOrdered (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:58#fromJSOrdered
pub fn p_createMap_fromJSOrdered(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_createMap_fromJSOrdered(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_js = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    if (!(type_is(v_js, "object")) || (strict_eq(v_js, &V::Null))) {
        crate::rt::put_v(&mut *v_t_8, (*v_js).clone());
    } else {
        if (kind_is(v_js, "list")) {
            crate::rt::put_v(&mut *v_t_7, (adapters::lib_method("immutable.toList", &[(adapters::lib_method("immutable.map", &[(adapters::port("immutable.Seq", &[(*v_js).clone()], "Seq")?), declared_value(crate::rt::with_typed(export_value(p_createMap_fromJSOrdered, "fromJSOrdered", "createMap_fromJSOrdered"), 2209869151, t_createMap_fromJSOrdered as usize), p_createMap_fromJSOrdered as ProcFn)], "")?)], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_7, (adapters::lib_method("immutable.toOrderedMap", &[(adapters::lib_method("immutable.map", &[(adapters::port("immutable.Seq", &[(*v_js).clone()], "Seq")?), declared_value(crate::rt::with_typed(export_value(p_createMap_fromJSOrdered, "fromJSOrdered", "createMap_fromJSOrdered"), 2209869151, t_createMap_fromJSOrdered as usize), p_createMap_fromJSOrdered as ProcFn)], "")?)], "")?));
        }
        crate::rt::put_v(&mut *v_t_8, v_t_7.clone());
    }
    return Ok(v_t_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createOrdered (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:67#createOrdered
pub fn p_createMap_createOrdered(bound: &[V], args: &[V]) -> R {
    let v_data = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_5 = crate::rt::Lv::undef();
    if (kind_is(v_data, "list")) {
        crate::rt::put_v(&mut *v_t_5, (adapters::port("immutable.List", &[(traced("createMap_fromJSOrdered", &[(*v_data).clone()], p_createMap_fromJSOrdered)?)], "List")?));
    } else {
        crate::rt::put_v(&mut *v_t_5, (adapters::port("immutable.OrderedMap", &[(traced("createMap_fromJSOrdered", &[(*v_data).clone()], p_createMap_fromJSOrdered)?)], "OrderedMap")?));
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createOrderedMap (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:73#createOrderedMap
pub fn p_createMap_createOrderedMap(bound: &[V], args: &[V]) -> R {
    let v_data = args.get(0).unwrap_or(&V::Undef);
    return Ok((adapters::port("immutable.OrderedMap", &[(traced("createMap_fromJSOrdered", &[(*v_data).clone()], p_createMap_fromJSOrdered)?)], "OrderedMap")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createMap (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:76#createMap
pub fn p_createMap_createMap(bound: &[V], args: &[V]) -> R {
    crate::rt::reuse_call({ static SITE: u8 = 0; &SITE as *const u8 as usize }, bound, args, usize::MAX, "", p_createMap_createMap_run)
}
fn p_createMap_createMap_run(bound: &[V], args: &[V]) -> R {
    let v_data = args.get(0).unwrap_or(&V::Undef);
    return Ok((adapters::port("immutable.Map", &[(adapters::port("immutable.fromJS", &[(*v_data).clone()], "fromJS")?)], "Map")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getTranslatableEnum (packages/ui-schema/src/getTranslatableEnum/getTranslatableEnum.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getTranslatableEnum/getTranslatableEnum.ts:9#getTranslatableEnum
pub fn p_getTranslatableEnum_getTranslatableEnum(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    return Ok((if (type_is(v_value, "boolean")) { (if (truthy(v_value)) { crate::lit!("yes") } else { crate::lit!("no") }) } else { (if (strict_eq(v_value, &V::Null)) { crate::lit!("null") } else { (*v_value).clone() }) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// matchWidget (packages/ui-schema/src/matchWidget/matchWidget.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/matchWidget/matchWidget.ts:12#matchWidget
pub fn p_matchWidget_matchWidget(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_distinctInputType = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("widgetName"), &V::Null)?);
    let mut v_widgetName = crate::rt::Lv::of((member_lit(v_arg_0, "widgetName")?));
    let mut v_schemaType = crate::rt::Lv::of((member_lit(v_arg_0, "schemaType")?));
    let mut v_widgets = crate::rt::Lv::of((member_lit(v_arg_0, "widgets")?));
    let mut v_widgetMatch = crate::rt::Lv::of(V::Null);
    if (truthy(&*v_widgetName)) {
        if ((truthy(&*v_widgets)) && (truthy(&member(&*v_widgets, &*v_widgetName)?))) {
            crate::rt::put_v(&mut *v_widgetMatch, obj_lit(vec![("Widget", member(&*v_widgets, &*v_widgetName)?), ("id", v_widgetName.clone()), ("scope", crate::lit!("custom"))]));
        } else {
            return Err((class_new(class_ErrorNoWidgetMatches_ErrorNoWidgetMatches(), &[crate::lit!("custom"), v_widgetName.clone()])?));
        }
    } else if (truthy(&*v_schemaType)) {
        crate::rt::put_v(&mut *v_distinctInputType, (traced("schemaTypeToDistinct_schemaTypeToDistinct", &[v_schemaType.clone(), V::Undef], p_schemaTypeToDistinct_schemaTypeToDistinct)?));
        if (truthy(&*v_distinctInputType)) {
            if (truthy(&(if ((strict_eq(&*v_widgets, &V::Null)) || matches!(*v_widgets, V::Undef)) { V::Undef } else { member(&*v_widgets, &*v_distinctInputType)? }))) {
                crate::rt::put_v(&mut *v_widgetMatch, obj_lit(vec![("Widget", member(&*v_widgets, &*v_distinctInputType)?), ("id", v_distinctInputType.clone()), ("scope", crate::lit!("type"))]));
            } else if (strict_eq(&*v_distinctInputType, &crate::lit!("null"))) {
                crate::rt::put_v(&mut *v_widgetMatch, obj_lit(vec![("Widget", V::Null), ("scope", crate::lit!("type")), ("id", v_distinctInputType.clone())]));
            } else {
                return Err((class_new(class_ErrorNoWidgetMatches_ErrorNoWidgetMatches(), &[crate::lit!("type"), v_distinctInputType.clone()])?));
            }
        }
    }
    return Ok(v_widgetMatch.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ErrorNoWidgetMatches (its base's arguments)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/matchWidget/ErrorNoWidgetMatches.ts:5#ErrorNoWidgetMatches (its base's arguments)
pub fn p_ErrorNoWidgetMatches_ErrorNoWidgetMatches_super(bound: &[V], args: &[V]) -> R {
    let v_scope = args.get(0).unwrap_or(&V::Undef);
    let v_widgetId = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("js.JSON.stringify", &[(*v_scope).clone()], "JSON.stringify")?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::port("js.JSON.stringify", &[(*v_widgetId).clone()], "JSON.stringify")?);
    return Ok(arr(vec![add(&add(&add(&crate::lit!("No widget matches for scope: "), &string_of(&*v_port_1)?)?, &crate::lit!(" and id: "))?, &string_of(&*v_port_2)?)?]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ErrorNoWidgetMatches_ErrorNoWidgetMatches_init (&V, &std::rc::Rc<str>, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ErrorNoWidgetMatches_ErrorNoWidgetMatches_init(bound: &[V], a_0: &V, a_1: &std::rc::Rc<str>, a_2: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ErrorNoWidgetMatches_ErrorNoWidgetMatches_init(bound, a_0, a_1, a_2)); }
    let ao_typed_args = [a_0.clone(), V::Str(a_1.clone()), a_2.clone()];
    let args: &[V] = &ao_typed_args;
    let v_this = args.get(0).unwrap_or(&V::Undef);
    let v_scope = args.get(1).unwrap_or(&V::Undef);
    let v_widgetId = args.get(2).unwrap_or(&V::Undef);
    let _ = put(v_this, &crate::lit!("scope"), V::Undef).map(|_| V::Null)?;
    let _ = put(v_this, &crate::lit!("widgetId"), V::Undef).map(|_| V::Null)?;
    let _ = put(v_this, &crate::lit!("scope"), (*v_scope).clone()).map(|_| V::Null)?;
    let _ = put(v_this, &crate::lit!("widgetId"), (*v_widgetId).clone()).map(|_| V::Null)?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ErrorNoWidgetMatches (a new one)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/matchWidget/ErrorNoWidgetMatches.ts:5#ErrorNoWidgetMatches (a new one)
pub fn p_ErrorNoWidgetMatches_ErrorNoWidgetMatches_init(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    let v_scope = args.get(1).unwrap_or(&V::Undef);
    let v_widgetId = args.get(2).unwrap_or(&V::Undef);
    let _ = put(v_this, &crate::lit!("scope"), V::Undef).map(|_| V::Null)?;
    let _ = put(v_this, &crate::lit!("widgetId"), V::Undef).map(|_| V::Null)?;
    let _ = put(v_this, &crate::lit!("scope"), (*v_scope).clone()).map(|_| V::Null)?;
    let _ = put(v_this, &crate::lit!("widgetId"), (*v_widgetId).clone()).map(|_| V::Null)?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaPluginStack (packages/ui-schema/src/SchemaPluginStack/SchemaPluginStack.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaPluginStack/SchemaPluginStack.ts:3#SchemaPluginStack
pub fn p_SchemaPluginStack_SchemaPluginStack(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let v_schemaPlugins = args.get(1).unwrap_or(&V::Undef);
    let mut v_acc_3 = crate::rt::Lv::undef();
    let mut v_i_2 = crate::rt::Lv::undef();
    let mut v_propsPlugin = crate::rt::Lv::undef();
    let mut v_ret_5 = crate::rt::Lv::undef();
    let mut v_called_7 = crate::rt::Lv::undef();
    let mut v_called_8 = crate::rt::Lv::undef();
    let mut v_partialProps = crate::rt::Lv::undef();
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_1, &crate::lit!("props"), (*v_props).clone()).map(|_| V::Null)?;
    if (!(kind_is(v_schemaPlugins, "list")) && !(kind_is(&property(v_schemaPlugins, &crate::lit!("forEach"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("schemaPlugins.forEach is not a function")], "schemaPlugins.forEach")?));
    } else {
        crate::rt::put_v(&mut *v_acc_3, V::Null);
        crate::rt::put_v(&mut *v_i_2, n(1.0_f64));
        while truthy(&compare("le", &*v_i_2, &count(&coalesce(v_schemaPlugins, &arr(vec![])))?)?) {
            crate::rt::put_v(&mut *v_propsPlugin, at(v_schemaPlugins, &*v_i_2)?);
            crate::rt::put_v(&mut *v_ret_5, V::Null);
            if (true) {
                if !(type_is(&member_lit(&*v_propsPlugin, "handle")?, "function")) {
                    crate::rt::put_v(&mut *v_ret_5, V::Undef);
                } else if (type_is(&member_lit(&*v_propsPlugin, "should")?, "function")) {
                    if !(truthy(&(method_call(&*v_propsPlugin, &crate::lit!("should"), &[member_lit(&*v_scope_1, "props")?], false, false, "propsPlugin.should")?))) {
                        if (type_is(&member_lit(&*v_propsPlugin, "noHandle")?, "function")) {
                            crate::rt::put_v(&mut *v_called_7, method_call(&*v_propsPlugin, &crate::lit!("noHandle"), &[member_lit(&*v_scope_1, "props")?], false, false, "propsPlugin.noHandle")?);
                            let _ = put(&*v_scope_1, &crate::lit!("props"), merge_list(&[member_lit(&*v_scope_1, "props")?, v_called_7.clone()])?).map(|_| V::Null)?;
                        }
                        crate::rt::put_v(&mut *v_ret_5, V::Undef);
                    } else {
                        crate::rt::put_v(&mut *v_called_8, method_call(&*v_propsPlugin, &crate::lit!("handle"), &[member_lit(&*v_scope_1, "props")?], false, false, "propsPlugin.handle")?);
                        crate::rt::put_v(&mut *v_partialProps, v_called_8.clone());
                        if (truthy(&*v_partialProps)) {
                            let _ = put(&*v_scope_1, &crate::lit!("props"), merge_list(&[member_lit(&*v_scope_1, "props")?, v_partialProps.clone()])?).map(|_| V::Null)?;
                        }
                    }
                } else {
                    crate::rt::put_v(&mut *v_called_8, method_call(&*v_propsPlugin, &crate::lit!("handle"), &[member_lit(&*v_scope_1, "props")?], false, false, "propsPlugin.handle")?);
                    crate::rt::put_v(&mut *v_partialProps, v_called_8.clone());
                    if (truthy(&*v_partialProps)) {
                        let _ = put(&*v_scope_1, &crate::lit!("props"), merge_list(&[member_lit(&*v_scope_1, "props")?, v_partialProps.clone()])?).map(|_| V::Null)?;
                    }
                }
            }
            *v_i_2 = add(&*v_i_2, &n(1.0_f64))?;
        }
        return Ok(member_lit(&*v_scope_1, "props")?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// findBranch (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:46#findBranch
pub fn p_SchemaResource_findBranch(bound: &[V], args: &[V]) -> R {
    let v_schemaLocationPointer = args.get(0).unwrap_or(&V::Undef);
    let v_branch = args.get(1).unwrap_or(&V::Undef);
    return Ok((traced("walkPointer_walkPointer", &[(*v_schemaLocationPointer).clone(), (*v_branch).clone(), crate::rt::with_typed(proc_value(p_SchemaResource_findBranch_lambda_1, vec![], ""), 591552515, t_SchemaResource_findBranch_lambda_1 as usize)], p_walkPointer_walkPointer)?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// resourceFromSchema (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:79#resourceFromSchema
pub fn p_SchemaResource_resourceFromSchema(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let mut v_context = arg(args, 1);
    let mut v_getSchema = crate::rt::Lv::undef();
    let mut v_open = crate::rt::Lv::undef();
    let mut v_currentBranch = crate::rt::Lv::undef();
    let mut v_r_5 = crate::rt::Lv::undef();
    let mut v_obj_7 = crate::rt::Lv::undef();
    let mut v_key_8 = crate::rt::Lv::undef();
    let mut v_keys_9 = crate::rt::Lv::undef();
    let mut v_i_10 = crate::rt::Lv::undef();
    let mut v_canonicalRef = crate::rt::Lv::undef();
    let mut v_called_11 = crate::rt::Lv::undef();
    let mut v_obj_12 = crate::rt::Lv::undef();
    let mut v_was_13 = crate::rt::Lv::undef();
    let mut v_called_14 = crate::rt::Lv::undef();
    let mut v_obj_15 = crate::rt::Lv::undef();
    let mut v_was_16 = crate::rt::Lv::undef();
    let mut v_obj_17 = crate::rt::Lv::undef();
    if matches!(v_context, V::Undef) {
        crate::rt::put_v(&mut v_context, obj(vec![]));
    }
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let mut v_refs = crate::rt::Lv::of(obj(vec![]));
    let mut v_rootSchema = crate::rt::Lv::of((*v_schema).clone());
    let mut v_called_2 = crate::rt::Lv::of(method_call(&*v_rootSchema, &crate::lit!("get"), &[crate::lit!("$schema")], false, false, "rootSchema.get")?);
    let mut v_r_3 = crate::rt::Lv::of(traced("Canonical_makeCanonical", &[obj_lit(vec![("schema", v_rootSchema.clone()), ("location", arr(vec![])), ("ancestorCanonical", V::Undef), ("ancestorLocation", V::Undef), ("retrievalUri", (if ((strict_eq(&v_context, &V::Null)) || matches!(v_context, V::Undef)) { V::Undef } else { member_lit(&v_context, "retrievalUri")? }))])], p_Canonical_makeCanonical)?);
    if (kind_is(&*v_r_3, "error")) {
        return Ok(v_r_3.clone());
    } else {
        let _ = put(&*v_scope_1, &crate::lit!("schemaBranch"), obj_lit(vec![("type", crate::lit!("schema")), ("value", proc_value(p_SchemaResource_resourceFromSchema_lambda_2, vec![v_rootSchema.clone()], "value")), ("ancestor", V::Undef), ("dialect", (if (truthy(&*v_called_2)) { v_called_2.clone() } else { (if ((strict_eq(&v_context, &V::Null)) || matches!(v_context, V::Undef)) { V::Undef } else { member_lit(&v_context, "dialect")? }) })), ("location", arr(vec![])), ("instanceLocation", arr(vec![])), ("root", proc_value(p_SchemaResource_resourceFromSchema_lambda_3, vec![v_scope_1.clone()], "root")), ("canonical", v_r_3.clone())])).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_getSchema, crate::rt::with_typed(proc_value(p_SchemaResource_resourceFromSchema_lambda_4, vec![v_context.clone(), v_scope_1.clone()], "getSchema"), 2209869151, t_SchemaResource_resourceFromSchema_lambda_4 as usize));
        let _ = put(&*v_scope_1, &crate::lit!("resource"), obj_lit(vec![("branch", member_lit(&*v_scope_1, "schemaBranch")?), ("schemas", obj(vec![])), ("refs", obj(vec![])), ("findRef", proc_value(p_SchemaResource_resourceFromSchema_lambda_5, vec![v_getSchema.clone(), v_scope_1.clone()], "findRef"))])).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_open, arr(vec![member_lit(&*v_scope_1, "schemaBranch")?]));
        while (true) {
            if !(truthy(&length_of(&*v_open))) {
            } else {
                crate::rt::put_v(&mut *v_currentBranch, (method_call(&*v_open, &crate::lit!("pop"), &[], false, false, "open.pop")?));
                crate::rt::put_v(&mut *v_r_5, traced("walkBranch_walkBranch", &[v_currentBranch.clone(), merge_then(&[v_context.clone()], vec![("dialect", member_lit(&*v_currentBranch, "dialect")?)])?, obj_lit(vec![("onSchema", proc_value(p_SchemaResource_resourceFromSchema_lambda_6, vec![v_open.clone()], "onSchema")), ("onRef", proc_value(p_SchemaResource_resourceFromSchema_lambda_7, vec![v_currentBranch.clone(), v_refs.clone()], "onRef"))])], p_walkBranch_walkBranch)?);
                if (kind_is(&*v_r_5, "error")) {
                } else {
                    if (truthy(&member(&member_lit(&member_lit(&*v_scope_1, "resource")?, "schemas")?, &member_lit(&member_lit(&*v_currentBranch, "canonical")?, "canonical")?)?)) {
                    } else {
                        crate::rt::put_v(&mut *v_obj_7, member_lit(&member_lit(&*v_scope_1, "resource")?, "schemas")?);
                        crate::rt::put_v(&mut *v_key_8, member_lit(&member_lit(&*v_currentBranch, "canonical")?, "canonical")?);
                        let _ = put(&*v_obj_7, &*v_key_8, v_currentBranch.clone()).map(|_| V::Null)?;
                        continue;
                    }
                    return Err((adapters::port("js.new.Error", &[add(&add(&add(&add(&add(&crate::lit!("Duplicate schema resource with canonical: "), &string_of(&member_lit(&member_lit(&*v_currentBranch, "canonical")?, "canonical")?)?)?, &crate::lit!("\nfound in: "))?, &string_of(&member_lit(&member_lit(&*v_currentBranch, "canonical")?, "canonicalLocation")?)?)?, &crate::lit!("\nalready found in: "))?, &string_of(&member_lit(&member_lit(&member(&member_lit(&member_lit(&*v_scope_1, "resource")?, "schemas")?, &member_lit(&member_lit(&*v_currentBranch, "canonical")?, "canonical")?)?, "canonical")?, "canonicalLocation")?)?)?], "")?));
                }
                return Ok(v_r_5.clone());
            }
            break;
        }
        crate::rt::put_v(&mut *v_keys_9, keys_in(&*v_refs)?);
        crate::rt::put_v(&mut *v_i_10, n(1.0_f64));
        while truthy(&compare("le", &*v_i_10, &count(&*v_keys_9)?)?) {
            crate::rt::put_v(&mut *v_canonicalRef, at(&*v_keys_9, &*v_i_10)?);
            crate::rt::put_v(&mut *v_called_11, method_call(&member_lit(&*v_scope_1, "resource")?, &crate::lit!("findRef"), &[v_canonicalRef.clone()], false, false, "resource.findRef")?);
            let _ = put(&*v_scope_1, &crate::lit!("refBranch"), v_called_11.clone()).map(|_| V::Null)?;
            if (truthy(&member_lit(&*v_scope_1, "refBranch")?)) {
                crate::rt::put_v(&mut *v_obj_12, member_lit(&member_lit(&*v_scope_1, "resource")?, "refs")?);
                crate::rt::put_v(&mut *v_was_13, member(&*v_obj_12, &*v_canonicalRef)?);
                if !(truthy(&*v_was_13)) {
                    crate::rt::put_v(&mut *v_was_13, arr(vec![]));
                    let _ = put(&*v_obj_12, &*v_canonicalRef, v_was_13.clone()).map(|_| V::Null)?;
                }
                crate::rt::put_v(&mut *v_called_14, method_call(&member(&*v_refs, &*v_canonicalRef)?, &crate::lit!("forEach"), &[proc_value(p_SchemaResource_resourceFromSchema_lambda_8, vec![v_canonicalRef.clone(), v_scope_1.clone()], "")], false, false, "")?);
            } else {
                crate::rt::put_v(&mut *v_obj_15, member_lit(&*v_scope_1, "resource")?);
                crate::rt::put_v(&mut *v_was_16, member_lit(&*v_obj_15, "unresolved")?);
                if !(truthy(&*v_was_16)) {
                    crate::rt::put_v(&mut *v_was_16, obj(vec![]));
                    let _ = put(&*v_obj_15, &crate::lit!("unresolved"), v_was_16.clone()).map(|_| V::Null)?;
                }
                crate::rt::put_v(&mut *v_obj_17, member_lit(&member_lit(&*v_scope_1, "resource")?, "unresolved")?);
                let _ = put(&*v_obj_17, &*v_canonicalRef, member(&*v_refs, &*v_canonicalRef)?).map(|_| V::Null)?;
            }
            *v_i_10 = add(&*v_i_10, &n(1.0_f64))?;
        }
        return Ok(member_lit(&*v_scope_1, "resource")?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getBaseUrl (packages/ui-schema/src/SchemaResource/Canonical.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/Canonical.ts:53#getBaseUrl
pub fn p_Canonical_getBaseUrl(bound: &[V], args: &[V]) -> R {
    let v_url = args.get(0).unwrap_or(&V::Undef);
    let mut v_caught_2 = crate::rt::Lv::undef();
    let mut v_exit_3 = crate::rt::Lv::undef();
    let mut v_returned_4 = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_currentRootUrl = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_e = crate::rt::Lv::undef();
    let mut v_t_1 = crate::rt::Lv::of(V::Bool(strict_eq(v_url, &crate::lit!(""))));
    if (truthy(&v_t_1.clone()) || (truthy(&starts_with(v_url, &crate::lit!("#"))?))) {
        return Ok(crate::lit!(""));
    } else {
        crate::rt::put_v(&mut *v_caught_2, V::Null);
        crate::rt::put_v(&mut *v_exit_3, V::Null);
        crate::rt::put_v(&mut *v_returned_4, V::Undef);
        if (true) {
            match adapters::port("js.new.URL", &[(*v_url).clone()], "") { Ok(x) => { *v_port_5 = x; } Err(e) => { *v_caught_2 = e; } }
            if (!strict_eq(&*v_caught_2, &V::Null)) {
            } else {
                crate::rt::put_v(&mut *v_currentRootUrl, v_port_5.clone());
                match adapters::port("js.origin", &[v_currentRootUrl.clone()], "") { Ok(x) => { *v_port_6 = x; } Err(e) => { *v_caught_2 = e; } }
                if (!strict_eq(&*v_caught_2, &V::Null)) {
                } else {
                    match adapters::port("js.pathname", &[v_currentRootUrl.clone()], "") { Ok(x) => { *v_port_7 = x; } Err(e) => { *v_caught_2 = e; } }
                    if (!strict_eq(&*v_caught_2, &V::Null)) {
                    } else {
                        crate::rt::put_v(&mut *v_exit_3, crate::lit!("return"));
                        crate::rt::put_v(&mut *v_returned_4, add(&*v_port_6, &*v_port_7)?);
                    }
                }
            }
        }
        if (!strict_eq(&*v_caught_2, &V::Null)) {
            crate::rt::put_v(&mut *v_e, (if (kind_is(&*v_caught_2, "error")) { get(&*v_caught_2, "value")? } else { v_caught_2.clone() }));
            return Ok(add(&(if (truthy(&starts_with(v_url, &crate::lit!("/"))?)) { crate::lit!("") } else { crate::lit!("/") }), &member(&split(v_url, &crate::lit!("[?#]"))?, &n(0.0_f64))?)?);
        } else if (strict_eq(&*v_exit_3, &crate::lit!("return"))) {
            return Ok(v_returned_4.clone());
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Canonical_resolveCanonicalId (&std::rc::Rc<R_CanonicalmakeCanonical_IdParentRetrievalUri>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Canonical_resolveCanonicalId(bound: &[V], a_0: &std::rc::Rc<R_CanonicalmakeCanonical_IdParentRetrievalUri>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Canonical_resolveCanonicalId(bound, a_0)); }
    let mut t_arg_0: Option<std::rc::Rc<R_CanonicalmakeCanonical_IdParentRetrievalUri>> = Some(a_0.clone());
    let mut g_arg_0 = crate::rt::Lv::undef();
    let mut v_left_7 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&(match &t_arg_0 { Some(r) => r.to_v(), None => g_arg_0.clone() }), &crate::lit!("id"), &V::Null)?);
    let mut v_id = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_id.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "id")? })));
    let mut v_parent = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_parent.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "parent")? })));
    let mut v_retrievalUri = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_retrievalUri.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "retrievalUri")? })));
    let mut v_canonical = crate::rt::Lv::undef();
    let mut v_protoPos = crate::rt::Lv::of((method_call(&*v_id, &crate::lit!("indexOf"), &[crate::lit!("://")], false, false, "id.indexOf")?));
    let mut v_t_8 = crate::rt::Lv::of((match (&*v_protoPos,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) != -1.0_f64)), _ => V::Bool(!strict_eq(&*v_protoPos, &n(-1.0_f64))) }));
    if truthy(&*v_t_8) {
        crate::rt::put_v(&mut *v_left_7, v_protoPos.clone());
        crate::rt::put_v(&mut *v_called_6, method_call(&*v_id, &crate::lit!("indexOf"), &[crate::lit!("/")], false, false, "id.indexOf")?);
        crate::rt::put_v(&mut *v_t_8, (match (&*v_left_7, &*v_called_6,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", &*v_left_7, &*v_called_6)? }));
    }
    if (truthy(&*v_t_8)) {
        crate::rt::put_v(&mut *v_canonical, v_id.clone());
    } else {
        if (truthy(&(if ((strict_eq(&*v_parent, &V::Null)) || matches!(*v_parent, V::Undef)) { V::Undef } else { member_lit(&*v_parent, "canonical")? }))) {
            crate::rt::put_v(&mut *v_t_12, (p_Canonical_resolveUri(&[], &[member_lit(&*v_parent, "canonical")?, v_id.clone()])?));
        } else {
            if (truthy(&*v_retrievalUri)) {
                crate::rt::put_v(&mut *v_t_11, (p_Canonical_resolveUri(&[], &[v_retrievalUri.clone(), v_id.clone()])?));
            } else {
                crate::rt::put_v(&mut *v_t_11, v_id.clone());
            }
            crate::rt::put_v(&mut *v_t_12, v_t_11.clone());
        }
        crate::rt::put_v(&mut *v_canonical, v_t_12.clone());
    }
    return Ok(v_canonical.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// resolveCanonicalId (packages/ui-schema/src/SchemaResource/Canonical.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/Canonical.ts:104#resolveCanonicalId
pub fn p_Canonical_resolveCanonicalId(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_CanonicalmakeCanonical_IdParentRetrievalUri::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Canonical_resolveCanonicalId(bound, &a_0);
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_left_7 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("id"), &V::Null)?);
    let mut v_id = crate::rt::Lv::of((member_lit(v_arg_0, "id")?));
    let mut v_parent = crate::rt::Lv::of((member_lit(v_arg_0, "parent")?));
    let mut v_retrievalUri = crate::rt::Lv::of((member_lit(v_arg_0, "retrievalUri")?));
    let mut v_canonical = crate::rt::Lv::undef();
    let mut v_protoPos = crate::rt::Lv::of((method_call(&*v_id, &crate::lit!("indexOf"), &[crate::lit!("://")], false, false, "id.indexOf")?));
    let mut v_t_8 = crate::rt::Lv::of((match (&*v_protoPos,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) != -1.0_f64)), _ => V::Bool(!strict_eq(&*v_protoPos, &n(-1.0_f64))) }));
    if truthy(&*v_t_8) {
        crate::rt::put_v(&mut *v_left_7, v_protoPos.clone());
        crate::rt::put_v(&mut *v_called_6, method_call(&*v_id, &crate::lit!("indexOf"), &[crate::lit!("/")], false, false, "id.indexOf")?);
        crate::rt::put_v(&mut *v_t_8, (match (&*v_left_7, &*v_called_6,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", &*v_left_7, &*v_called_6)? }));
    }
    if (truthy(&*v_t_8)) {
        crate::rt::put_v(&mut *v_canonical, v_id.clone());
    } else {
        if (truthy(&(if ((strict_eq(&*v_parent, &V::Null)) || matches!(*v_parent, V::Undef)) { V::Undef } else { member_lit(&*v_parent, "canonical")? }))) {
            crate::rt::put_v(&mut *v_t_12, (p_Canonical_resolveUri(&[], &[member_lit(&*v_parent, "canonical")?, v_id.clone()])?));
        } else {
            if (truthy(&*v_retrievalUri)) {
                crate::rt::put_v(&mut *v_t_11, (p_Canonical_resolveUri(&[], &[v_retrievalUri.clone(), v_id.clone()])?));
            } else {
                crate::rt::put_v(&mut *v_t_11, v_id.clone());
            }
            crate::rt::put_v(&mut *v_t_12, v_t_11.clone());
        }
        crate::rt::put_v(&mut *v_canonical, v_t_12.clone());
    }
    return Ok(v_canonical.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Canonical_makeCanonical (&std::rc::Rc<R_SchemaResourceresourceFromSchema_LocationAncestorCanonicalAncestorLocation>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Canonical_makeCanonical(bound: &[V], a_0: &std::rc::Rc<R_SchemaResourceresourceFromSchema_LocationAncestorCanonicalAncestorLocation>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Canonical_makeCanonical(bound, a_0)); }
    let mut t_arg_0: Option<std::rc::Rc<R_SchemaResourceresourceFromSchema_LocationAncestorCanonicalAncestorLocation>> = Some(a_0.clone());
    let mut g_arg_0 = crate::rt::Lv::undef();
    let mut v_called_8 = crate::rt::Lv::undef();
    let mut v_relId = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_r_13 = crate::rt::Lv::undef();
    let mut v_called_18 = crate::rt::Lv::undef();
    let mut v_t_24 = crate::rt::Lv::undef();
    let mut v_r_21 = crate::rt::Lv::undef();
    let mut v_r_22 = crate::rt::Lv::undef();
    let mut v_r_25 = crate::rt::Lv::undef();
    let mut v_port_26 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_r_28 = crate::rt::Lv::undef();
    let mut v_r_29 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&(match &t_arg_0 { Some(r) => r.to_v(), None => g_arg_0.clone() }), &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_schema.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "schema")? })));
    let mut v_ancestorCanonical = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_ancestorCanonical.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "ancestorCanonical")? })));
    let mut v_part_4 = crate::rt::Lv::of((match &t_arg_0 { Some(r) => r.f_ancestorLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "ancestorLocation")? }));
    if matches!(*v_part_4, V::Undef) {
        crate::rt::put_v(&mut *v_part_4, arr(vec![]));
    }
    let mut v_ancestorLocation = crate::rt::Lv::of(v_part_4.clone());
    let mut v_location = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_location.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "location")? })));
    let mut v_retrievalUri = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_retrievalUri.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "retrievalUri")? })));
    let mut v_canonical = crate::rt::Lv::undef();
    let mut v_canonicalLocation = crate::rt::Lv::undef();
    let mut v_anchor = crate::rt::Lv::undef();
    if (truthy(&(method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("$id")], false, false, "schema.get")?))) {
        crate::rt::put_v(&mut *v_called_8, method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("$id")], false, false, "schema.get")?);
        crate::rt::put_v(&mut *v_canonical, ((if crate::rt::TRACE.with(|t| t.get()) { traced("Canonical_resolveCanonicalId", &[obj_lit(vec![("id", v_called_8.clone()), ("parent", v_ancestorCanonical.clone()), ("retrievalUri", v_retrievalUri.clone())])], p_Canonical_resolveCanonicalId) } else { t_Canonical_resolveCanonicalId(&[], &{ let s0 = v_called_8.clone(); let s1 = v_ancestorCanonical.clone(); let s2 = v_retrievalUri.clone(); let mut r: R_CanonicalmakeCanonical_IdParentRetrievalUri = R_CanonicalmakeCanonical_IdParentRetrievalUri { f_id: Some(s0), f_parent: Some(s1), f_retrievalUri: Some(s2), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2]), ..Default::default() }; std::rc::Rc::new(r) }) })?));
        crate::rt::put_v(&mut *v_relId, (p_Canonical_getHashPortion(&[], &[v_canonical.clone()])?));
        if (truthy(&*v_relId)) {
            crate::rt::put_v(&mut *v_anchor, v_relId.clone());
        }
    } else {
        crate::rt::put_v(&mut *v_port_11, adapters::loop_port("items", &[v_ancestorLocation.clone()], "ancestorLocation")?);
        crate::rt::put_v(&mut *v_port_12, adapters::loop_port("items", &[v_location.clone()], "location")?);
        crate::rt::put_v(&mut *v_r_13, t_Canonical_resolveCanonicalLocation(&[], &{ let s0 = v_ancestorCanonical.clone(); let s1 = concatenate(&[v_port_11.clone(), v_port_12.clone()]); let s2 = v_retrievalUri.clone(); let mut r: R_CanonicalmakeCanonical_ParentLocationRetrievalUri = R_CanonicalmakeCanonical_ParentLocationRetrievalUri { f_parent: Some(s0), f_location: Some(s1), f_retrievalUri: Some(s2), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2]), ..Default::default() }; std::rc::Rc::new(r) })?);
        if (kind_is(&*v_r_13, "error")) {
            return Ok(v_r_13.clone());
        } else {
            crate::rt::put_v(&mut *v_canonicalLocation, v_r_13.clone());
            crate::rt::put_v(&mut *v_canonical, v_canonicalLocation.clone());
        }
    }
    if (truthy(&(method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("$anchor")], false, false, "schema.get")?))) {
        if (truthy(&starts_with(&(method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("$anchor")], false, false, "schema.get")?), &crate::lit!("#"))?)) {
            return Err((adapters::port("js.new.Error", &[add(&crate::lit!("Invalid $anchor, must not start with hashtag: "), &string_of(&(method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("$anchor")], false, false, "schema.get")?))?)?], "")?));
        } else {
            crate::rt::put_v(&mut *v_called_18, method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("$anchor")], false, false, "schema.get")?);
            *v_canonical = ((if crate::rt::TRACE.with(|t| t.get()) { traced("Canonical_resolveCanonicalId", &[obj_lit(vec![("id", add(&crate::lit!("#"), &*v_called_18)?), ("parent", obj_lit(vec![("canonical", v_canonical.clone())])), ("retrievalUri", v_retrievalUri.clone())])], p_Canonical_resolveCanonicalId) } else { t_Canonical_resolveCanonicalId(&[], &{ let s0 = add(&crate::lit!("#"), &*v_called_18)?; let s1 = obj_lit(vec![("canonical", v_canonical.clone())]); let s2 = v_retrievalUri.clone(); let mut r: R_CanonicalmakeCanonical_IdParentRetrievalUri = R_CanonicalmakeCanonical_IdParentRetrievalUri { f_id: Some(s0), f_parent: Some(s1), f_retrievalUri: Some(s2), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2]), ..Default::default() }; std::rc::Rc::new(r) }) })?);
            crate::rt::put_v(&mut *v_anchor, (method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("$anchor")], false, false, "schema.get")?));
        }
    }
    let mut v_isRoot = crate::rt::Lv::undef();
    if (truthy(&(if ((strict_eq(&*v_ancestorCanonical, &V::Null)) || matches!(*v_ancestorCanonical, V::Undef)) { V::Undef } else { member_lit(&*v_ancestorCanonical, "canonical")? }))) {
        crate::rt::put_v(&mut *v_t_24, V::Bool(strict_eq(&*v_canonical, &member_lit(&*v_ancestorCanonical, "canonical")?)));
        if truthy(&not(&*v_t_24)) {
            crate::rt::put_v(&mut *v_r_21, traced("Canonical_getBaseUrl", &[member_lit(&*v_ancestorCanonical, "canonical")?], p_Canonical_getBaseUrl)?);
            crate::rt::put_v(&mut *v_r_22, traced("Canonical_getBaseUrl", &[v_canonical.clone()], p_Canonical_getBaseUrl)?);
            crate::rt::put_v(&mut *v_t_24, not(&V::Bool(truthy(&(p_Canonical_areSameBase(&[], &[v_r_21.clone(), v_r_22.clone()])?)))));
        }
        if (truthy(&*v_t_24)) {
            crate::rt::put_v(&mut *v_isRoot, V::Bool(true));
            crate::rt::put_v(&mut *v_r_25, t_Canonical_resolveCanonicalLocation(&[], &{ let s0 = obj_lit(vec![("canonical", v_canonical.clone())]); let s1 = arr(vec![]); let s2 = v_retrievalUri.clone(); let mut r: R_CanonicalmakeCanonical_ParentLocationRetrievalUri = R_CanonicalmakeCanonical_ParentLocationRetrievalUri { f_parent: Some(s0), f_location: Some(s1), f_retrievalUri: Some(s2), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2]), ..Default::default() }; std::rc::Rc::new(r) })?);
            if (kind_is(&*v_r_25, "error")) {
                return Ok(v_r_25.clone());
            } else {
                crate::rt::put_v(&mut *v_canonicalLocation, v_r_25.clone());
            }
        } else {
            crate::rt::put_v(&mut *v_port_26, adapters::loop_port("items", &[v_ancestorLocation.clone()], "ancestorLocation")?);
            crate::rt::put_v(&mut *v_port_27, adapters::loop_port("items", &[v_location.clone()], "location")?);
            crate::rt::put_v(&mut *v_r_28, t_Canonical_resolveCanonicalLocation(&[], &{ let s0 = v_ancestorCanonical.clone(); let s1 = concatenate(&[v_port_26.clone(), v_port_27.clone()]); let s2 = v_retrievalUri.clone(); let mut r: R_CanonicalmakeCanonical_ParentLocationRetrievalUri = R_CanonicalmakeCanonical_ParentLocationRetrievalUri { f_parent: Some(s0), f_location: Some(s1), f_retrievalUri: Some(s2), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2]), ..Default::default() }; std::rc::Rc::new(r) })?);
            if (kind_is(&*v_r_28, "error")) {
                return Ok(v_r_28.clone());
            } else {
                crate::rt::put_v(&mut *v_canonicalLocation, v_r_28.clone());
            }
        }
    } else {
        crate::rt::put_v(&mut *v_isRoot, V::Bool(true));
        crate::rt::put_v(&mut *v_r_29, t_Canonical_resolveCanonicalLocation(&[], &{ let s0 = obj_lit(vec![("canonical", v_canonical.clone())]); let s1 = arr(vec![]); let s2 = v_retrievalUri.clone(); let mut r: R_CanonicalmakeCanonical_ParentLocationRetrievalUri = R_CanonicalmakeCanonical_ParentLocationRetrievalUri { f_parent: Some(s0), f_location: Some(s1), f_retrievalUri: Some(s2), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2]), ..Default::default() }; std::rc::Rc::new(r) })?);
        if (kind_is(&*v_r_29, "error")) {
            return Ok(v_r_29.clone());
        } else {
            crate::rt::put_v(&mut *v_canonicalLocation, v_r_29.clone());
        }
    }
    return Ok(obj_lit(vec![("canonical", v_canonical.clone()), ("canonicalLocation", v_canonicalLocation.clone()), ("anchor", v_anchor.clone()), ("isRoot", v_isRoot.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// makeCanonical (packages/ui-schema/src/SchemaResource/Canonical.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/Canonical.ts:131#makeCanonical
pub fn p_Canonical_makeCanonical(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_SchemaResourceresourceFromSchema_LocationAncestorCanonicalAncestorLocation::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Canonical_makeCanonical(bound, &a_0);
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_relId = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_r_13 = crate::rt::Lv::undef();
    let mut v_t_24 = crate::rt::Lv::undef();
    let mut v_r_21 = crate::rt::Lv::undef();
    let mut v_r_22 = crate::rt::Lv::undef();
    let mut v_r_25 = crate::rt::Lv::undef();
    let mut v_port_26 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_r_28 = crate::rt::Lv::undef();
    let mut v_r_29 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_ancestorCanonical = crate::rt::Lv::of((member_lit(v_arg_0, "ancestorCanonical")?));
    let mut v_part_4 = crate::rt::Lv::of(member_lit(v_arg_0, "ancestorLocation")?);
    if matches!(*v_part_4, V::Undef) {
        crate::rt::put_v(&mut *v_part_4, arr(vec![]));
    }
    let mut v_ancestorLocation = crate::rt::Lv::of(v_part_4.clone());
    let mut v_location = crate::rt::Lv::of((member_lit(v_arg_0, "location")?));
    let mut v_retrievalUri = crate::rt::Lv::of((member_lit(v_arg_0, "retrievalUri")?));
    let mut v_canonical = crate::rt::Lv::undef();
    let mut v_canonicalLocation = crate::rt::Lv::undef();
    let mut v_anchor = crate::rt::Lv::undef();
    if (truthy(&(method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("$id")], false, false, "schema.get")?))) {
        crate::rt::put_v(&mut *v_canonical, (traced("Canonical_resolveCanonicalId", &[obj_lit(vec![("id", (method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("$id")], false, false, "schema.get")?)), ("parent", v_ancestorCanonical.clone()), ("retrievalUri", v_retrievalUri.clone())])], p_Canonical_resolveCanonicalId)?));
        crate::rt::put_v(&mut *v_relId, (p_Canonical_getHashPortion(&[], &[v_canonical.clone()])?));
        if (truthy(&*v_relId)) {
            crate::rt::put_v(&mut *v_anchor, v_relId.clone());
        }
    } else {
        crate::rt::put_v(&mut *v_port_11, adapters::loop_port("items", &[v_ancestorLocation.clone()], "ancestorLocation")?);
        crate::rt::put_v(&mut *v_port_12, adapters::loop_port("items", &[v_location.clone()], "location")?);
        crate::rt::put_v(&mut *v_r_13, p_Canonical_resolveCanonicalLocation(&[], &[obj_lit(vec![("parent", v_ancestorCanonical.clone()), ("location", concatenate(&[v_port_11.clone(), v_port_12.clone()])), ("retrievalUri", v_retrievalUri.clone())])])?);
        if (kind_is(&*v_r_13, "error")) {
            return Ok(v_r_13.clone());
        } else {
            crate::rt::put_v(&mut *v_canonicalLocation, v_r_13.clone());
            crate::rt::put_v(&mut *v_canonical, v_canonicalLocation.clone());
        }
    }
    if (truthy(&(method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("$anchor")], false, false, "schema.get")?))) {
        if (truthy(&starts_with(&(method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("$anchor")], false, false, "schema.get")?), &crate::lit!("#"))?)) {
            return Err((adapters::port("js.new.Error", &[add(&crate::lit!("Invalid $anchor, must not start with hashtag: "), &string_of(&(method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("$anchor")], false, false, "schema.get")?))?)?], "")?));
        } else {
            *v_canonical = (traced("Canonical_resolveCanonicalId", &[obj_lit(vec![("id", add(&crate::lit!("#"), &(method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("$anchor")], false, false, "schema.get")?))?), ("parent", obj_lit(vec![("canonical", v_canonical.clone())])), ("retrievalUri", v_retrievalUri.clone())])], p_Canonical_resolveCanonicalId)?);
            crate::rt::put_v(&mut *v_anchor, (method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("$anchor")], false, false, "schema.get")?));
        }
    }
    let mut v_isRoot = crate::rt::Lv::undef();
    if (truthy(&(if ((strict_eq(&*v_ancestorCanonical, &V::Null)) || matches!(*v_ancestorCanonical, V::Undef)) { V::Undef } else { member_lit(&*v_ancestorCanonical, "canonical")? }))) {
        crate::rt::put_v(&mut *v_t_24, V::Bool(strict_eq(&*v_canonical, &member_lit(&*v_ancestorCanonical, "canonical")?)));
        if truthy(&not(&*v_t_24)) {
            crate::rt::put_v(&mut *v_r_21, traced("Canonical_getBaseUrl", &[member_lit(&*v_ancestorCanonical, "canonical")?], p_Canonical_getBaseUrl)?);
            crate::rt::put_v(&mut *v_r_22, traced("Canonical_getBaseUrl", &[v_canonical.clone()], p_Canonical_getBaseUrl)?);
            crate::rt::put_v(&mut *v_t_24, not(&V::Bool(truthy(&(p_Canonical_areSameBase(&[], &[v_r_21.clone(), v_r_22.clone()])?)))));
        }
        if (truthy(&*v_t_24)) {
            crate::rt::put_v(&mut *v_isRoot, V::Bool(true));
            crate::rt::put_v(&mut *v_r_25, p_Canonical_resolveCanonicalLocation(&[], &[obj_lit(vec![("parent", obj_lit(vec![("canonical", v_canonical.clone())])), ("location", arr(vec![])), ("retrievalUri", v_retrievalUri.clone())])])?);
            if (kind_is(&*v_r_25, "error")) {
                return Ok(v_r_25.clone());
            } else {
                crate::rt::put_v(&mut *v_canonicalLocation, v_r_25.clone());
            }
        } else {
            crate::rt::put_v(&mut *v_port_26, adapters::loop_port("items", &[v_ancestorLocation.clone()], "ancestorLocation")?);
            crate::rt::put_v(&mut *v_port_27, adapters::loop_port("items", &[v_location.clone()], "location")?);
            crate::rt::put_v(&mut *v_r_28, p_Canonical_resolveCanonicalLocation(&[], &[obj_lit(vec![("parent", v_ancestorCanonical.clone()), ("location", concatenate(&[v_port_26.clone(), v_port_27.clone()])), ("retrievalUri", v_retrievalUri.clone())])])?);
            if (kind_is(&*v_r_28, "error")) {
                return Ok(v_r_28.clone());
            } else {
                crate::rt::put_v(&mut *v_canonicalLocation, v_r_28.clone());
            }
        }
    } else {
        crate::rt::put_v(&mut *v_isRoot, V::Bool(true));
        crate::rt::put_v(&mut *v_r_29, p_Canonical_resolveCanonicalLocation(&[], &[obj_lit(vec![("parent", obj_lit(vec![("canonical", v_canonical.clone())])), ("location", arr(vec![])), ("retrievalUri", v_retrievalUri.clone())])])?);
        if (kind_is(&*v_r_29, "error")) {
            return Ok(v_r_29.clone());
        } else {
            crate::rt::put_v(&mut *v_canonicalLocation, v_r_29.clone());
        }
    }
    return Ok(obj_lit(vec![("canonical", v_canonical.clone()), ("canonicalLocation", v_canonicalLocation.clone()), ("anchor", v_anchor.clone()), ("isRoot", v_isRoot.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of schemaTypeIs_schemaTypeIs (&V, &std::rc::Rc<str>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_schemaTypeIs_schemaTypeIs(bound: &[V], a_0: &V, a_1: &std::rc::Rc<str>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_schemaTypeIs_schemaTypeIs(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), V::Str(a_1.clone())];
    let args: &[V] = &ao_typed_args;
    let v_isType = args.get(0).unwrap_or(&V::Undef);
    let v_expectedType = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_2 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::of(not(&is_undefined(v_isType)));
    if truthy(&*v_t_3) {
        if (type_is(v_isType, "string")) {
            crate::rt::put_v(&mut *v_t_2, V::Bool(strict_eq(v_isType, v_expectedType)));
        } else {
            crate::rt::put_v(&mut *v_t_2, (adapters::lib_method("immutable.includes", &[(*v_isType).clone(), (*v_expectedType).clone()], "isType.includes")?));
        }
        crate::rt::put_v(&mut *v_t_3, v_t_2.clone());
    }
    return Ok(V::Bool(truthy(&*v_t_3)));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// schemaTypeIs (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaTypeIs/schemaTypeIs.ts:13#schemaTypeIs
pub fn p_schemaTypeIs_schemaTypeIs(bound: &[V], args: &[V]) -> R {
    let v_isType = args.get(0).unwrap_or(&V::Undef);
    let v_expectedType = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_2 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::of(not(&is_undefined(v_isType)));
    if truthy(&*v_t_3) {
        if (type_is(v_isType, "string")) {
            crate::rt::put_v(&mut *v_t_2, V::Bool(strict_eq(v_isType, v_expectedType)));
        } else {
            crate::rt::put_v(&mut *v_t_2, (adapters::lib_method("immutable.includes", &[(*v_isType).clone(), (*v_expectedType).clone()], "isType.includes")?));
        }
        crate::rt::put_v(&mut *v_t_3, v_t_2.clone());
    }
    return Ok(V::Bool(truthy(&*v_t_3)));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaTypeIsNumeric (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaTypeIs/schemaTypeIs.ts:24#schemaTypeIsNumeric
pub fn p_schemaTypeIs_schemaTypeIsNumeric(bound: &[V], args: &[V]) -> R {
    let v_type = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_3 = crate::rt::Lv::of((traced("schemaTypeIs_schemaTypeIs", &[(*v_type).clone(), crate::lit!("number")], p_schemaTypeIs_schemaTypeIs)?));
    if !(truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, (traced("schemaTypeIs_schemaTypeIs", &[(*v_type).clone(), crate::lit!("integer")], p_schemaTypeIs_schemaTypeIs)?));
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaTypeIsAny (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaTypeIs/schemaTypeIs.ts:36#schemaTypeIsAny
pub fn p_schemaTypeIs_schemaTypeIsAny(bound: &[V], args: &[V]) -> R {
    let v_isType = args.get(0).unwrap_or(&V::Undef);
    let v_expectedTypes = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_c = crate::rt::Lv::undef();
    let mut v_i_4 = crate::rt::Lv::undef();
    let mut v_v = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    if truthy(&is_undefined(v_isType)) {
        return Ok(V::Bool(false));
    } else if (type_is(v_isType, "string")) {
        return Ok((method_call(v_expectedTypes, &crate::lit!("includes"), &[(*v_isType).clone()], false, false, "expectedTypes.includes")?));
    } else {
        crate::rt::put_v(&mut *v_t_3, V::Bool(kind_is(v_isType, "list")));
        if truthy(&not(&*v_t_3)) {
            crate::rt::put_v(&mut *v_t_3, (adapters::is_list_of(&(*v_isType))?));
        }
        if (truthy(&*v_t_3)) {
            crate::rt::put_v(&mut *v_c, V::Bool(false));
            crate::rt::put_v(&mut *v_i_4, n(1.0_f64));
            while truthy(&compare("le", &*v_i_4, &count(&coalesce(v_expectedTypes, &arr(vec![])))?)?) {
                crate::rt::put_v(&mut *v_v, at(v_expectedTypes, &*v_i_4)?);
                crate::rt::put_v(&mut *v_t_6, v_c.clone());
                if !(truthy(&*v_t_6)) {
                    crate::rt::put_v(&mut *v_t_6, (adapters::lib_method("immutable.includes", &[(*v_isType).clone(), v_v.clone()], "")?));
                }
                crate::rt::put_v(&mut *v_c, v_t_6.clone());
                *v_i_4 = add(&*v_i_4, &n(1.0_f64))?;
            }
            return Ok(v_c.clone());
        } else {
            return Ok(V::Bool(false));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaTypeIsDistinct (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaTypeIsDistinct/schemaTypeIsDistinct.ts:17#schemaTypeIsDistinct
pub fn p_schemaTypeIsDistinct_schemaTypeIsDistinct(bound: &[V], args: &[V]) -> R {
    let v_isType = args.get(0).unwrap_or(&V::Undef);
    let v_expectedType = args.get(1).unwrap_or(&V::Undef);
    let mut v_ignoreTypes = arg(args, 2);
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_foundExpectedType = crate::rt::Lv::undef();
    let mut v_type = crate::rt::Lv::undef();
    let mut v_opt_7 = crate::rt::Lv::undef();
    if matches!(v_ignoreTypes, V::Undef) {
        crate::rt::put_v(&mut v_ignoreTypes, (p_schemaTypeIsDistinct_ignoreTypesDefault_value(&[], &[])?));
    }
    if (type_is(v_isType, "string")) {
        return Ok(V::Bool(strict_eq(v_isType, v_expectedType)));
    } else {
        crate::rt::put_v(&mut *v_t_3, V::Bool(kind_is(v_isType, "list")));
        if truthy(&not(&*v_t_3)) {
            crate::rt::put_v(&mut *v_t_3, (adapters::is_list_of(&(*v_isType))?));
        }
        if (truthy(&*v_t_3)) {
            crate::rt::put_v(&mut *v_foundExpectedType, V::Bool(false));
            let mut ao_it_port_4 = adapters::for_of(&[(*v_isType).clone()], "isType")?;
            while let Some(ao_x) = ao_it_port_4.next_value()? {
                crate::rt::put_v(&mut *v_type, ao_x);
                if (match (&*v_type, v_expectedType,) { (V::Str(scalar_0), V::Str(scalar_1),) => (scalar_0 == scalar_1), _ => (strict_eq(&*v_type, v_expectedType)) }) {
                    crate::rt::put_v(&mut *v_foundExpectedType, V::Bool(true));
                    continue;
                }
                if ((strict_eq(&v_ignoreTypes, &V::Null)) || matches!(v_ignoreTypes, V::Undef)) {
                    crate::rt::put_v(&mut *v_opt_7, V::Undef);
                } else {
                    crate::rt::put_v(&mut *v_opt_7, (adapters::im_has(&v_ignoreTypes, &*v_type, "ignoreTypes?.has")?));
                }
                if !(truthy(&*v_opt_7)) {
                } else {
                    continue;
                }
                return Ok(V::Bool(false));
                break;
            }
            return Ok(v_foundExpectedType.clone());
        } else {
            return Ok(V::Bool(false));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of schemaTypeToDistinct_schemaTypeToDistinct (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_schemaTypeToDistinct_schemaTypeToDistinct(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_schemaTypeToDistinct_schemaTypeToDistinct(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_schemaType = args.get(0).unwrap_or(&V::Undef);
    let mut v_noInputTypes = arg(args, 1);
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_port_4 = crate::rt::Lv::undef();
    if matches!(v_noInputTypes, V::Undef) {
        crate::rt::put_v(&mut v_noInputTypes, arr(vec![crate::lit!("null")]));
    }
    let mut v_distinctInputType = crate::rt::Lv::undef();
    if !(truthy(v_schemaType)) {
        return Ok(v_distinctInputType.clone());
    } else {
        if (type_is(v_schemaType, "string")) {
            crate::rt::put_v(&mut *v_distinctInputType, (*v_schemaType).clone());
        } else if ((kind_is(v_schemaType, "list")) && (strict_eq(&member_lit(v_schemaType, "length")?, &n(1.0_f64)))) {
            crate::rt::put_v(&mut *v_distinctInputType, member(v_schemaType, &n(0.0_f64))?);
        } else {
            if ((truthy(&(adapters::is_list_of(&(*v_schemaType))?))) && (strict_eq(&member_lit(v_schemaType, "size")?, &n(1.0_f64)))) {
                crate::rt::put_v(&mut *v_distinctInputType, (adapters::im_get(&(*v_schemaType), &(n(0.0_f64)), "")?));
            } else {
                crate::rt::put_v(&mut *v_t_3, V::Bool(kind_is(v_schemaType, "list")));
                crate::rt::put_v(&mut *v_t_5, (if truthy(&*v_t_3) { member_lit(v_schemaType, "length")? } else { v_t_3.clone() }));
                if !(truthy(&*v_t_5)) {
                    crate::rt::put_v(&mut *v_port_4, adapters::is_list_of(&(*v_schemaType))?);
                    crate::rt::put_v(&mut *v_t_5, (if (truthy(&*v_port_4)) { member_lit(v_schemaType, "size")? } else { v_port_4.clone() }));
                }
                if (truthy(&*v_t_5)) {
                    crate::rt::put_v(&mut *v_distinctInputType, (adapters::lib_method("immutable.join", &[(adapters::lib_method("immutable.sort", &[((adapters::walk_direct("immutable.reduce", &(*v_schemaType).clone(), p_schemaTypeToDistinct_schemaTypeToDistinct_lambda_9, &[v_noInputTypes.clone()], &[arr(vec![])], "")?))], "reducedTypes.sort")?), crate::lit!("+")], "")?));
                }
            }
        }
        return Ok(v_distinctInputType.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// schemaTypeToDistinct (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaTypeToDistinct/schemaTypeToDistinct.ts:44#schemaTypeToDistinct
pub fn p_schemaTypeToDistinct_schemaTypeToDistinct(bound: &[V], args: &[V]) -> R {
    let v_schemaType = args.get(0).unwrap_or(&V::Undef);
    let mut v_noInputTypes = arg(args, 1);
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_port_4 = crate::rt::Lv::undef();
    if matches!(v_noInputTypes, V::Undef) {
        crate::rt::put_v(&mut v_noInputTypes, arr(vec![crate::lit!("null")]));
    }
    let mut v_distinctInputType = crate::rt::Lv::undef();
    if !(truthy(v_schemaType)) {
        return Ok(v_distinctInputType.clone());
    } else {
        if (type_is(v_schemaType, "string")) {
            crate::rt::put_v(&mut *v_distinctInputType, (*v_schemaType).clone());
        } else if ((kind_is(v_schemaType, "list")) && (strict_eq(&member_lit(v_schemaType, "length")?, &n(1.0_f64)))) {
            crate::rt::put_v(&mut *v_distinctInputType, member(v_schemaType, &n(0.0_f64))?);
        } else {
            if ((truthy(&(adapters::is_list_of(&(*v_schemaType))?))) && (strict_eq(&member_lit(v_schemaType, "size")?, &n(1.0_f64)))) {
                crate::rt::put_v(&mut *v_distinctInputType, (adapters::im_get(&(*v_schemaType), &(n(0.0_f64)), "")?));
            } else {
                crate::rt::put_v(&mut *v_t_3, V::Bool(kind_is(v_schemaType, "list")));
                crate::rt::put_v(&mut *v_t_5, (if truthy(&*v_t_3) { member_lit(v_schemaType, "length")? } else { v_t_3.clone() }));
                if !(truthy(&*v_t_5)) {
                    crate::rt::put_v(&mut *v_port_4, adapters::is_list_of(&(*v_schemaType))?);
                    crate::rt::put_v(&mut *v_t_5, (if (truthy(&*v_port_4)) { member_lit(v_schemaType, "size")? } else { v_port_4.clone() }));
                }
                if (truthy(&*v_t_5)) {
                    crate::rt::put_v(&mut *v_distinctInputType, (adapters::lib_method("immutable.join", &[(adapters::lib_method("immutable.sort", &[((adapters::walk_direct("immutable.reduce", &(*v_schemaType).clone(), p_schemaTypeToDistinct_schemaTypeToDistinct_lambda_9, &[v_noInputTypes.clone()], &[arr(vec![])], "")?))], "reducedTypes.sort")?), crate::lit!("+")], "")?));
                }
            }
        }
        return Ok(v_distinctInputType.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// makeTranslator (packages/ui-schema/src/Translator/makeTranslator.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Translator/makeTranslator.ts:15#makeTranslator
pub fn p_makeTranslator_makeTranslator(bound: &[V], args: &[V]) -> R {
    let v_dictionary = args.get(0).unwrap_or(&V::Undef);
    let mut v_locale = arg(args, 1);
    if matches!(v_locale, V::Undef) {
        crate::rt::put_v(&mut v_locale, crate::lit!(""));
    }
    return Ok(crate::rt::with_typed(proc_value(p_makeTranslator_makeTranslator_lambda_10, vec![v_locale.clone(), (*v_dictionary).clone()], ""), 3009818340, t_makeTranslator_makeTranslator_lambda_10 as usize));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of TranslatorRelative_getSchemaTranslationRelative (&V, &V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_TranslatorRelative_getSchemaTranslationRelative(bound: &[V], a_0: &V, a_1: &V, a_2: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_TranslatorRelative_getSchemaTranslationRelative(bound, a_0, a_1, a_2)); }
    let ao_typed_args = [V::Undef, a_1.clone(), a_2.clone()];
    let args: &[V] = &ao_typed_args;
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_context = args.get(1).unwrap_or(&V::Undef);
    let v_locale = args.get(2).unwrap_or(&V::Undef);
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_relSchema = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_schemaT = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::is_map_of(&(*v_schema))?);
    let mut v_t_3 = crate::rt::Lv::of((if (truthy(&*v_port_1)) { (*v_context).clone() } else { v_port_1.clone() }));
    if (truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, (adapters::im_get_slot(&(*v_context), crate::slot!("relative"), &crate::lit!("relative"), "context.get")?));
    }
    if (truthy(&*v_t_3)) {
        if (truthy(v_locale)) {
            crate::rt::put_v(&mut *v_t_5, (adapters::im_get(&(*v_schema), &(*v_locale), "schema.get")?));
        } else {
            crate::rt::put_v(&mut *v_t_5, (*v_schema).clone());
        }
        crate::rt::put_v(&mut *v_relSchema, v_t_5.clone());
        if (truthy(&(adapters::is_map_of(&*v_relSchema)?))) {
            crate::rt::put_v(&mut *v_port_7, adapters::im_get_slot(&(*v_context), crate::slot!("relative"), &crate::lit!("relative"), "context.get")?);
            crate::rt::put_v(&mut *v_schemaT, (adapters::lib_method("immutable.getIn", &[v_relSchema.clone(), v_port_7.clone()], "relSchema.getIn")?));
            if (truthy(&not(&is_undefined(&*v_schemaT))) && (!strict_eq(&*v_schemaT, &V::Null))) {
                return Ok(v_schemaT.clone());
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// getSchemaTranslationRelative (packages/ui-schema/src/TranslatorRelative/TranslatorRelative.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/TranslatorRelative/TranslatorRelative.ts:4#getSchemaTranslationRelative
pub fn p_TranslatorRelative_getSchemaTranslationRelative(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_context = args.get(1).unwrap_or(&V::Undef);
    let v_locale = args.get(2).unwrap_or(&V::Undef);
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_relSchema = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_schemaT = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::is_map_of(&(*v_schema))?);
    let mut v_t_3 = crate::rt::Lv::of((if (truthy(&*v_port_1)) { (*v_context).clone() } else { v_port_1.clone() }));
    if (truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, (adapters::im_get_slot(&(*v_context), crate::slot!("relative"), &crate::lit!("relative"), "context.get")?));
    }
    if (truthy(&*v_t_3)) {
        if (truthy(v_locale)) {
            crate::rt::put_v(&mut *v_t_5, (adapters::im_get(&(*v_schema), &(*v_locale), "schema.get")?));
        } else {
            crate::rt::put_v(&mut *v_t_5, (*v_schema).clone());
        }
        crate::rt::put_v(&mut *v_relSchema, v_t_5.clone());
        if (truthy(&(adapters::is_map_of(&*v_relSchema)?))) {
            crate::rt::put_v(&mut *v_port_7, adapters::im_get_slot(&(*v_context), crate::slot!("relative"), &crate::lit!("relative"), "context.get")?);
            crate::rt::put_v(&mut *v_schemaT, (adapters::lib_method("immutable.getIn", &[v_relSchema.clone(), v_port_7.clone()], "relSchema.getIn")?));
            if (truthy(&not(&is_undefined(&*v_schemaT))) && (!strict_eq(&*v_schemaT, &V::Null))) {
                return Ok(v_schemaT.clone());
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// translatorRelative (packages/ui-schema/src/TranslatorRelative/TranslatorRelative.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/TranslatorRelative/TranslatorRelative.ts:20#translatorRelative
pub fn p_TranslatorRelative_translatorRelative(bound: &[V], args: &[V]) -> R {
    let v__text = args.get(0).unwrap_or(&V::Undef);
    let v_context = args.get(1).unwrap_or(&V::Undef);
    let mut v_schema = arg(args, 2);
    if matches!(v_schema, V::Undef) {
        crate::rt::put_v(&mut v_schema, V::Undef);
    }
    return Ok((traced("TranslatorRelative_getSchemaTranslationRelative", &[v_schema.clone(), (*v_context).clone(), V::Undef], p_TranslatorRelative_getSchemaTranslationRelative)?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// beautifyKey (packages/ui-schema/src/Utils/beautify/beautify.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/beautify/beautify.ts:62#beautifyKey
pub fn p_beautify_beautifyKey(bound: &[V], args: &[V]) -> R {
    let v_name = args.get(0).unwrap_or(&V::Undef);
    let mut v_tt = arg(args, 1);
    let mut v_t_2 = crate::rt::Lv::undef();
    if matches!(v_tt, V::Undef) {
        crate::rt::put_v(&mut v_tt, V::Bool(true));
    }
    if !(truthy(&v_tt)) {
        if (type_is(v_name, "number")) {
            crate::rt::put_v(&mut *v_t_2, (adapters::port("js.String", &[(*v_name).clone()], "String")?));
        } else {
            crate::rt::put_v(&mut *v_t_2, (*v_name).clone());
        }
        return Ok(v_t_2.clone());
    } else if (type_is(&v_tt, "string")) {
        return Ok((p_beautify_textTransform(&[], &[(*v_name).clone(), v_tt.clone()])?));
    } else {
        return Ok((p_beautify_beauty(&[], &[(*v_name).clone(), V::Undef])?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getSchemaId (packages/ui-schema/src/Utils/getSchema/getSchema.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/getSchema/getSchema.ts:3#getSchemaId
pub fn p_getSchema_getSchemaId(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_opt_4 = crate::rt::Lv::undef();
    if ((strict_eq(v_schema, &V::Null)) || truthy(&is_undefined(v_schema))) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (adapters::im_get_slot(&(*v_schema), crate::slot!("$id"), &crate::lit!("$id"), "schema?.get")?));
    }
    let mut v_t_5 = crate::rt::Lv::of(v_opt_2.clone());
    if !(truthy(&*v_t_5)) {
        if ((strict_eq(v_schema, &V::Null)) || truthy(&is_undefined(v_schema))) {
            crate::rt::put_v(&mut *v_opt_4, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_4, (adapters::im_get_slot(&(*v_schema), crate::slot!("id"), &crate::lit!("id"), "schema?.get")?));
        }
        crate::rt::put_v(&mut *v_t_5, v_opt_4.clone());
    }
    let mut v_id = crate::rt::Lv::of(v_t_5.clone());
    return Ok((if (type_is(&*v_id, "string")) { v_id.clone() } else { V::Undef }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isEqual (packages/ui-schema/src/Utils/isEqual/isEqual.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isEqual/isEqual.ts:6#isEqual
pub fn p_isEqual_isEqual(bound: &[V], args: &[V]) -> R {
    let v_a = args.get(0).unwrap_or(&V::Undef);
    let v_b = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_3 = crate::rt::Lv::of((adapters::port("immutable.isImmutable", &[(*v_b).clone()], "isImmutable")?));
    if !(truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, (adapters::is_record_of(&(*v_b))?));
    }
    if (truthy(&*v_t_3)) {
        return Ok((adapters::lib_method("immutable.equals", &[(*v_b).clone(), (*v_a).clone()], "b.equals")?));
    } else if (kind_is(v_b, "list")) {
        return Ok(V::Bool(strict_eq(v_a, v_b)));
    } else if (type_is(v_b, "object")) {
        return Ok(V::Bool(same_value(v_a, v_b)));
    } else {
        return Ok(V::Bool(strict_eq(v_a, v_b)));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isEqualObject (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isEqualObject/isEqualObject.ts:6#isEqualObject
pub fn p_isEqualObject_isEqualObject(bound: &[V], args: &[V]) -> R {
    let v_a = args.get(0).unwrap_or(&V::Undef);
    let v_b = args.get(1).unwrap_or(&V::Undef);
    let mut v_holds_2 = crate::rt::Lv::undef();
    let mut v_i_1 = crate::rt::Lv::undef();
    let mut v_keys_6 = crate::rt::Lv::undef();
    let mut v_i_7 = crate::rt::Lv::undef();
    let mut v_next = crate::rt::Lv::undef();
    let mut v_prevKeys = crate::rt::Lv::of(keys_of(v_a)?);
    let mut v_nextKeys = crate::rt::Lv::of(keys_of(v_b)?);
    let mut v_t_5 = crate::rt::Lv::of(V::Bool(!strict_eq(&length_of(&*v_prevKeys), &length_of(&*v_nextKeys))));
    if truthy(&not(&*v_t_5)) {
        if (!(kind_is(&*v_prevKeys, "list")) && !(kind_is(&property(&*v_prevKeys, &crate::lit!("every"))?, "function"))) {
            return Err((adapters::port("js.new.TypeError", &[crate::lit!("prevKeys.every is not a function")], "prevKeys.every")?));
        } else {
            crate::rt::put_v(&mut *v_holds_2, V::Bool(true));
            crate::rt::put_v(&mut *v_i_1, n(1.0_f64));
            while truthy(&compare("le", &*v_i_1, &count(&coalesce(&*v_prevKeys, &arr(vec![])))?)?) {
                if !(truthy(&(method_call(&*v_nextKeys, &crate::lit!("includes"), &[(at(&*v_prevKeys, &*v_i_1)?)], false, false, "nextKeys.includes")?))) {
                    crate::rt::put_v(&mut *v_holds_2, V::Bool(false));
                } else {
                    *v_i_1 = add(&*v_i_1, &n(1.0_f64))?;
                    continue;
                }
                break;
            }
            crate::rt::put_v(&mut *v_t_5, not(&*v_holds_2));
        }
    }
    if (truthy(&*v_t_5)) {
        return Ok(V::Bool(false));
    } else {
        crate::rt::put_v(&mut *v_keys_6, keys_in(v_b)?);
        crate::rt::put_v(&mut *v_i_7, n(1.0_f64));
        while truthy(&compare("le", &*v_i_7, &count(&*v_keys_6)?)?) {
            crate::rt::put_v(&mut *v_next, at(&*v_keys_6, &*v_i_7)?);
            if !(truthy(&(traced("isEqual_isEqual", &[member(v_a, &*v_next)?, member(v_b, &*v_next)?], p_isEqual_isEqual)?))) {
            } else {
                *v_i_7 = add(&*v_i_7, &n(1.0_f64))?;
                continue;
            }
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(true));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of isImmutableDeep_isImmutableDeep (&V, bool) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_isImmutableDeep_isImmutableDeep(bound: &[V], a_0: &V, a_1: bool) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_isImmutableDeep_isImmutableDeep(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), V::Bool(a_1)];
    let args: &[V] = &ao_typed_args;
    let v_maybeImmutable = args.get(0).unwrap_or(&V::Undef);
    let mut v_curr = arg(args, 1);
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    if matches!(v_curr, V::Undef) {
        crate::rt::put_v(&mut v_curr, V::Bool(true));
    }
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_1, &crate::lit!("curr"), v_curr.clone()).map(|_| V::Null)?;
    if (!(type_is(v_maybeImmutable, "object")) || (strict_eq(v_maybeImmutable, &V::Null))) {
        if truthy(&{ let t = { let t = not(&V::Bool(type_is(v_maybeImmutable, "string"))); if truthy(&t) { not(&V::Bool(type_is(v_maybeImmutable, "boolean"))) } else { t } }; if truthy(&t) { not(&V::Bool(type_is(v_maybeImmutable, "number"))) } else { t } }) {
            if (strict_eq(&(crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?), &crate::lit!("development"))) {
                crate::rt::put_v(&mut *v_port_3, adapters::port("js.console.warn", &[crate::lit!("is immutable, non convertible found"), (*v_maybeImmutable).clone()], "console.warn")?);
            }
            let _ = put(&*v_scope_1, &crate::lit!("curr"), V::Bool(false)).map(|_| V::Null)?;
        }
    } else {
        if (truthy(&(adapters::is_list_of(&(*v_maybeImmutable))?))) {
            crate::rt::put_v(&mut *v_port_6, adapters::walk_direct("immutable.forEach", &(adapters::port("immutable.Seq", &[(*v_maybeImmutable).clone()], "Seq")?), p_isImmutableDeep_isImmutableDeep_lambda_11, &[v_scope_1.clone()], &[], "")?);
        } else {
            if (truthy(&(adapters::is_map_of(&(*v_maybeImmutable))?))) {
                crate::rt::put_v(&mut *v_port_9, adapters::walk_direct("immutable.forEach", &(adapters::port("immutable.Seq", &[(*v_maybeImmutable).clone()], "Seq")?), p_isImmutableDeep_isImmutableDeep_lambda_12, &[v_scope_1.clone()], &[], "")?);
            } else {
                if (truthy(&(adapters::is_record_of(&(*v_maybeImmutable))?))) {
                    crate::rt::put_v(&mut *v_port_12, adapters::walk_direct("immutable.forEach", &(adapters::port("immutable.Seq", &[(*v_maybeImmutable).clone()], "Seq")?), p_isImmutableDeep_isImmutableDeep_lambda_13, &[v_scope_1.clone()], &[], "")?);
                } else {
                    if (strict_eq(&(crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?), &crate::lit!("development"))) {
                        crate::rt::put_v(&mut *v_port_14, adapters::port("js.console.warn", &[crate::lit!("is immutable, not converted found"), (*v_maybeImmutable).clone()], "console.warn")?);
                    }
                    let _ = put(&*v_scope_1, &crate::lit!("curr"), V::Bool(false)).map(|_| V::Null)?;
                }
            }
        }
    }
    return Ok(member_lit(&*v_scope_1, "curr")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// isImmutableDeep (packages/ui-schema/src/Utils/isImmutableDeep/isImmutableDeep.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isImmutableDeep/isImmutableDeep.ts:3#isImmutableDeep
pub fn p_isImmutableDeep_isImmutableDeep(bound: &[V], args: &[V]) -> R {
    let v_maybeImmutable = args.get(0).unwrap_or(&V::Undef);
    let mut v_curr = arg(args, 1);
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    if matches!(v_curr, V::Undef) {
        crate::rt::put_v(&mut v_curr, V::Bool(true));
    }
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_1, &crate::lit!("curr"), v_curr.clone()).map(|_| V::Null)?;
    if (!(type_is(v_maybeImmutable, "object")) || (strict_eq(v_maybeImmutable, &V::Null))) {
        if truthy(&{ let t = { let t = not(&V::Bool(type_is(v_maybeImmutable, "string"))); if truthy(&t) { not(&V::Bool(type_is(v_maybeImmutable, "boolean"))) } else { t } }; if truthy(&t) { not(&V::Bool(type_is(v_maybeImmutable, "number"))) } else { t } }) {
            if (strict_eq(&(crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?), &crate::lit!("development"))) {
                crate::rt::put_v(&mut *v_port_3, adapters::port("js.console.warn", &[crate::lit!("is immutable, non convertible found"), (*v_maybeImmutable).clone()], "console.warn")?);
            }
            let _ = put(&*v_scope_1, &crate::lit!("curr"), V::Bool(false)).map(|_| V::Null)?;
        }
    } else {
        if (truthy(&(adapters::is_list_of(&(*v_maybeImmutable))?))) {
            crate::rt::put_v(&mut *v_port_6, adapters::walk_direct("immutable.forEach", &(adapters::port("immutable.Seq", &[(*v_maybeImmutable).clone()], "Seq")?), p_isImmutableDeep_isImmutableDeep_lambda_11, &[v_scope_1.clone()], &[], "")?);
        } else {
            if (truthy(&(adapters::is_map_of(&(*v_maybeImmutable))?))) {
                crate::rt::put_v(&mut *v_port_9, adapters::walk_direct("immutable.forEach", &(adapters::port("immutable.Seq", &[(*v_maybeImmutable).clone()], "Seq")?), p_isImmutableDeep_isImmutableDeep_lambda_12, &[v_scope_1.clone()], &[], "")?);
            } else {
                if (truthy(&(adapters::is_record_of(&(*v_maybeImmutable))?))) {
                    crate::rt::put_v(&mut *v_port_12, adapters::walk_direct("immutable.forEach", &(adapters::port("immutable.Seq", &[(*v_maybeImmutable).clone()], "Seq")?), p_isImmutableDeep_isImmutableDeep_lambda_13, &[v_scope_1.clone()], &[], "")?);
                } else {
                    if (strict_eq(&(crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?), &crate::lit!("development"))) {
                        crate::rt::put_v(&mut *v_port_14, adapters::port("js.console.warn", &[crate::lit!("is immutable, not converted found"), (*v_maybeImmutable).clone()], "console.warn")?);
                    }
                    let _ = put(&*v_scope_1, &crate::lit!("curr"), V::Bool(false)).map(|_| V::Null)?;
                }
            }
        }
    }
    return Ok(member_lit(&*v_scope_1, "curr")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// keysToName (packages/ui-schema/src/Utils/keysToName/keysToName.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/keysToName/keysToName.ts:8#keysToName
pub fn p_keysToName_keysToName(bound: &[V], args: &[V]) -> R {
    let v_keys = args.get(0).unwrap_or(&V::Undef);
    let mut v_rootName = arg(args, 1);
    let mut v_t_2 = crate::rt::Lv::undef();
    let mut v_name = crate::rt::Lv::undef();
    let mut v_k = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_encoded = crate::rt::Lv::undef();
    if matches!(v_rootName, V::Undef) {
        crate::rt::put_v(&mut v_rootName, crate::lit!("__root"));
    }
    if (kind_is(v_keys, "list")) {
        crate::rt::put_v(&mut *v_t_2, not(&V::Bool(truthy(&length_of(v_keys)))));
    } else {
        crate::rt::put_v(&mut *v_t_2, not(&V::Bool(truthy(&(adapters::port("immutable.size", &[(*v_keys).clone()], "")?)))));
    }
    if (truthy(&*v_t_2)) {
        return Ok(v_rootName.clone());
    } else {
        crate::rt::put_v(&mut *v_name, crate::lit!(""));
        let mut ao_it_port_3 = adapters::for_of(&[(*v_keys).clone()], "keys")?;
        while let Some(ao_x) = ao_it_port_3.next_value()? {
            crate::rt::put_v(&mut *v_k, ao_x);
            if (type_is(&*v_k, "string")) {
                crate::rt::put_v(&mut *v_t_6, encode_uri_component(&*v_k)?);
            } else {
                crate::rt::put_v(&mut *v_t_6, (adapters::port("js.String", &[v_k.clone()], "String")?));
            }
            crate::rt::put_v(&mut *v_encoded, v_t_6.clone());
            if (truthy(&*v_name)) {
                *v_name = add(&*v_name, &add(&add(&crate::lit!("["), &string_of(&*v_encoded)?)?, &crate::lit!("]"))?)?;
            } else {
                *v_name = add(&*v_name, &*v_encoded)?;
            }
            continue;
        }
        return Ok(v_name.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// mergeSchema (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/mergeSchema/mergeSchema.ts:6#mergeSchema
pub fn p_mergeSchema_mergeSchema(bound: &[V], args: &[V]) -> R {
    let mut v_aSchema = arg(args, 0);
    let mut v_bSchema = arg(args, 1);
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_r_11 = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_port_17 = crate::rt::Lv::undef();
    let mut v_r_18 = crate::rt::Lv::undef();
    let mut v_aOneOf = crate::rt::Lv::undef();
    let mut v_bOneOf = crate::rt::Lv::undef();
    let mut v_opt_25 = crate::rt::Lv::undef();
    let mut v_t_26 = crate::rt::Lv::undef();
    if matches!(v_bSchema, V::Undef) {
        crate::rt::put_v(&mut v_bSchema, (adapters::port("immutable.Map", &[], "Map")?));
    }
    if (truthy(&(adapters::im_get_slot(&v_bSchema, crate::slot!("properties"), &crate::lit!("properties"), "bSchema.get")?))) {
        if (truthy(&(adapters::im_get_slot(&v_aSchema, crate::slot!("properties"), &crate::lit!("properties"), "aSchema.get")?))) {
            v_aSchema = (adapters::lib_method("immutable.update", &[v_aSchema.clone(), crate::lit!("properties"), proc_value(p_mergeSchema_mergeSchema_lambda_14, vec![v_bSchema.clone()], "")], "aSchema.update")?);
        } else {
            crate::rt::put_v(&mut *v_port_5, adapters::im_get_slot(&v_bSchema, crate::slot!("properties"), &crate::lit!("properties"), "bSchema.get")?);
            v_aSchema = (adapters::lib_method("immutable.set", &[v_aSchema.clone(), crate::lit!("properties"), v_port_5.clone()], "aSchema.set")?);
        }
    }
    if (truthy(&(adapters::im_get_slot(&v_bSchema, crate::slot!("required"), &crate::lit!("required"), "bSchema.get")?))) {
        if (truthy(&(adapters::im_get_slot(&v_aSchema, crate::slot!("required"), &crate::lit!("required"), "aSchema.get")?))) {
            crate::rt::put_v(&mut *v_port_9, adapters::im_get_slot(&v_aSchema, crate::slot!("required"), &crate::lit!("required"), "aSchema.get")?);
            crate::rt::put_v(&mut *v_port_10, adapters::im_get_slot(&v_bSchema, crate::slot!("required"), &crate::lit!("required"), "bSchema.get")?);
            crate::rt::put_v(&mut *v_r_11, p_mergeSchema_mergeListUnique(&[], &[v_port_9.clone(), v_port_10.clone()])?);
            v_aSchema = (adapters::lib_method("immutable.set", &[v_aSchema.clone(), crate::lit!("required"), v_r_11.clone()], "aSchema.set")?);
        } else {
            crate::rt::put_v(&mut *v_port_13, adapters::im_get_slot(&v_bSchema, crate::slot!("required"), &crate::lit!("required"), "bSchema.get")?);
            v_aSchema = (adapters::lib_method("immutable.set", &[v_aSchema.clone(), crate::lit!("required"), v_port_13.clone()], "aSchema.set")?);
        }
    }
    if (truthy(&(adapters::im_get_slot(&v_bSchema, crate::slot!("enum"), &crate::lit!("enum"), "bSchema.get")?))) {
        crate::rt::put_v(&mut *v_port_16, adapters::im_get_slot(&v_aSchema, crate::slot!("enum"), &crate::lit!("enum"), "aSchema.get")?);
        crate::rt::put_v(&mut *v_port_17, adapters::im_get_slot(&v_bSchema, crate::slot!("enum"), &crate::lit!("enum"), "bSchema.get")?);
        crate::rt::put_v(&mut *v_r_18, p_mergeSchema_mergeListUnique(&[], &[v_port_16.clone(), v_port_17.clone()])?);
        v_aSchema = (adapters::lib_method("immutable.set", &[v_aSchema.clone(), crate::lit!("enum"), v_r_18.clone()], "aSchema.set")?);
    }
    if (truthy(&(adapters::im_get_slot(&v_bSchema, crate::slot!("oneOf"), &crate::lit!("oneOf"), "bSchema.get")?))) {
        crate::rt::put_v(&mut *v_aOneOf, (adapters::im_get_slot(&v_aSchema, crate::slot!("oneOf"), &crate::lit!("oneOf"), "aSchema.get")?));
        crate::rt::put_v(&mut *v_bOneOf, (adapters::im_get_slot(&v_bSchema, crate::slot!("oneOf"), &crate::lit!("oneOf"), "bSchema.get")?));
        if (truthy(&(adapters::is_list_of(&*v_aOneOf)?))) {
            if ((strict_eq(&*v_aOneOf, &V::Null)) || matches!(*v_aOneOf, V::Undef)) {
                crate::rt::put_v(&mut *v_opt_25, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_opt_25, (adapters::lib_method("immutable.concat", &[v_aOneOf.clone(), v_bOneOf.clone()], "aOneOf?.concat")?));
            }
            crate::rt::put_v(&mut *v_t_26, v_opt_25.clone());
        } else {
            crate::rt::put_v(&mut *v_t_26, v_bOneOf.clone());
        }
        v_aSchema = (adapters::lib_method("immutable.set", &[v_aSchema.clone(), crate::lit!("oneOf"), v_t_26.clone()], "aSchema.set")?);
    }
    let mut v_bSchemaTmp = crate::rt::Lv::of(v_bSchema.clone());
    *v_bSchemaTmp = (adapters::lib_method("immutable.deleteAll", &[v_bSchemaTmp.clone(), arr(vec![crate::lit!("properties"), crate::lit!("required"), crate::lit!("enum"), crate::lit!("oneOf")])], "bSchemaTmp.deleteAll")?);
    v_aSchema = (adapters::lib_method("immutable.mergeDeep", &[v_aSchema.clone(), v_bSchemaTmp.clone()], "aSchema.mergeDeep")?);
    return Ok(v_aSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// moveItem (packages/ui-schema/src/Utils/moveItem/moveItem.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/moveItem/moveItem.ts:6#moveItem
pub fn p_moveItem_moveItem(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let v_oldI = args.get(1).unwrap_or(&V::Undef);
    let v_newI = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_srcItem = crate::rt::Lv::undef();
    let mut v_t_2 = crate::rt::Lv::of({ let t = not(&V::Bool(truthy(v_value))); if truthy(&t) { t } else { (match (v_newI,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) < 0.0_f64)), _ => compare("lt", v_newI, &n(0.0_f64))? }) } });
    if truthy(&not(&*v_t_2)) {
        crate::rt::put_v(&mut *v_port_1, adapters::port("immutable.size", &[(*v_value).clone()], "")?);
        crate::rt::put_v(&mut *v_t_2, (match (&*v_port_1, v_newI,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) <= (*scalar_1))), _ => compare("le", &*v_port_1, v_newI)? }));
    }
    let mut v_t_4 = crate::rt::Lv::of((if (truthy(&*v_t_2)) { v_t_2.clone() } else { (match (v_oldI,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) < 0.0_f64)), _ => compare("lt", v_oldI, &n(0.0_f64))? }) }));
    if !(truthy(&*v_t_4)) {
        crate::rt::put_v(&mut *v_port_3, adapters::port("immutable.size", &[(*v_value).clone()], "")?);
        crate::rt::put_v(&mut *v_t_4, (match (&*v_port_3, v_oldI,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) <= (*scalar_1))), _ => compare("le", &*v_port_3, v_oldI)? }));
    }
    if (truthy(&*v_t_4)) {
        return Ok((*v_value).clone());
    } else {
        if (truthy(&(adapters::is_list_of(&(*v_value))?))) {
            crate::rt::put_v(&mut *v_srcItem, (adapters::im_get(&(*v_value), &(*v_oldI), "value.get")?));
            return Ok((adapters::lib_method("immutable.splice", &[(adapters::lib_method("immutable.splice", &[(*v_value).clone(), (*v_oldI).clone(), n(1.0_f64)], "value.splice")?), (*v_newI).clone(), n(0.0_f64), v_srcItem.clone()], "")?));
        } else {
            return Ok((*v_value).clone());
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// sortScalarList (packages/ui-schema/src/Utils/sortScalarList/sortScalarList.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/sortScalarList/sortScalarList.ts:3#sortScalarList
pub fn p_sortScalarList_sortScalarList(bound: &[V], args: &[V]) -> R {
    let v_list = args.get(0).unwrap_or(&V::Undef);
    return Ok((adapters::lib_method("immutable.sort", &[(*v_list).clone(), proc_value(p_sortScalarList_sortScalarList_lambda_15, vec![], "")], "list.sort")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidatorOutput.addError (packages/ui-schema/src/ValidatorOutput/ValidatorOutput.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/ValidatorOutput/ValidatorOutput.ts:62#ValidatorOutput.addError
pub fn p_ValidatorOutput_ValidatorOutput_addError(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    let v_error_ = args.get(1).unwrap_or(&V::Undef);
    let mut v_called_1 = crate::rt::Lv::of(method_call(&member_lit(v_this, "errors")?, &crate::lit!("push"), &[(if (type_is(v_error_, "string")) { obj_lit(vec![("error", (*v_error_).clone())]) } else { (*v_error_).clone() })], false, false, "this.errors.push")?);
    let _ = put(v_this, &crate::lit!("errCount"), increment(&to_numeric(&member_lit(v_this, "errCount")?)?)?).map(|_| V::Null)?;
    return Ok((*v_this).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidatorOutput (a new one)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/ValidatorOutput/ValidatorOutput.ts:57#ValidatorOutput (a new one)
pub fn p_ValidatorOutput_ValidatorOutput_init(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    let _ = put(v_this, &crate::lit!("errCount"), n(0.0_f64)).map(|_| V::Null)?;
    let _ = put(v_this, &crate::lit!("errors"), arr(vec![])).map(|_| V::Null)?;
    let _ = put(v_this, &crate::lit!("annotations"), arr(vec![])).map(|_| V::Null)?;
    return Ok((*v_this).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of walkBranch_walkBranch (&V, &std::rc::Rc<R_SchemaResourceresourceFromSchema_Dialect>, &std::rc::Rc<R_SchemaResourceresourceFromSchema_OnSchemaOnRef>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_walkBranch_walkBranch(bound: &[V], a_0: &V, a_1: &std::rc::Rc<R_SchemaResourceresourceFromSchema_Dialect>, a_2: &std::rc::Rc<R_SchemaResourceresourceFromSchema_OnSchemaOnRef>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_walkBranch_walkBranch(bound, a_0, a_1, a_2)); }
    let v_branch: &V = a_0;
    let mut t_context: Option<std::rc::Rc<R_SchemaResourceresourceFromSchema_Dialect>> = Some(a_1.clone());
    let mut g_context = crate::rt::Lv::undef();
    let mut t_arg_2: Option<std::rc::Rc<R_SchemaResourceresourceFromSchema_OnSchemaOnRef>> = Some(a_2.clone());
    let mut g_arg_2 = crate::rt::Lv::undef();
    let mut v_collectionBranch = crate::rt::Lv::undef();
    let mut v_was_7 = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_done_14 = crate::rt::Lv::undef();
    let mut v_part_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_nestedKey = crate::rt::Lv::undef();
    let mut v_part_17 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    let mut v_nestedSchema = crate::rt::Lv::undef();
    let mut v_port_19 = crate::rt::Lv::undef();
    let mut v_r_20 = crate::rt::Lv::undef();
    let mut v_childBranch = crate::rt::Lv::undef();
    let mut v_called_21 = crate::rt::Lv::undef();
    let mut v_was_24 = crate::rt::Lv::undef();
    let mut v_port_30 = crate::rt::Lv::undef();
    let mut v_done_31 = crate::rt::Lv::undef();
    let mut v_part_32 = crate::rt::Lv::undef();
    let mut v_port_33 = crate::rt::Lv::undef();
    let mut v_part_34 = crate::rt::Lv::undef();
    let mut v_port_35 = crate::rt::Lv::undef();
    let mut v_port_36 = crate::rt::Lv::undef();
    let mut v_r_37 = crate::rt::Lv::undef();
    let mut v_called_38 = crate::rt::Lv::undef();
    let mut v_port_40 = crate::rt::Lv::undef();
    let mut v_canonicalRef = crate::rt::Lv::undef();
    let mut v_called_42 = crate::rt::Lv::undef();
    let mut v_was_45 = crate::rt::Lv::undef();
    let mut v_port_51 = crate::rt::Lv::undef();
    let mut v_done_52 = crate::rt::Lv::undef();
    let mut v_part_53 = crate::rt::Lv::undef();
    let mut v_port_54 = crate::rt::Lv::undef();
    let mut v_part_55 = crate::rt::Lv::undef();
    let mut v_port_56 = crate::rt::Lv::undef();
    let mut v_port_57 = crate::rt::Lv::undef();
    let mut v_r_58 = crate::rt::Lv::undef();
    let mut v_called_59 = crate::rt::Lv::undef();
    let mut v_was_62 = crate::rt::Lv::undef();
    let mut v_port_68 = crate::rt::Lv::undef();
    let mut v_done_69 = crate::rt::Lv::undef();
    let mut v_part_70 = crate::rt::Lv::undef();
    let mut v_port_71 = crate::rt::Lv::undef();
    let mut v_part_72 = crate::rt::Lv::undef();
    let mut v_port_73 = crate::rt::Lv::undef();
    let mut v_port_74 = crate::rt::Lv::undef();
    let mut v_r_75 = crate::rt::Lv::undef();
    let mut v_called_76 = crate::rt::Lv::undef();
    let mut v_was_81 = crate::rt::Lv::undef();
    let mut v_port_88 = crate::rt::Lv::undef();
    let mut v_done_89 = crate::rt::Lv::undef();
    let mut v_part_90 = crate::rt::Lv::undef();
    let mut v_port_91 = crate::rt::Lv::undef();
    let mut v_part_92 = crate::rt::Lv::undef();
    let mut v_port_93 = crate::rt::Lv::undef();
    let mut v_port_94 = crate::rt::Lv::undef();
    let mut v_r_95 = crate::rt::Lv::undef();
    let mut v_called_96 = crate::rt::Lv::undef();
    let mut v_was_97 = crate::rt::Lv::undef();
    let mut v_port_99 = crate::rt::Lv::undef();
    let mut v_r_100 = crate::rt::Lv::undef();
    let mut v_called_101 = crate::rt::Lv::undef();
    let mut v_was_104 = crate::rt::Lv::undef();
    let mut v_port_111 = crate::rt::Lv::undef();
    let mut v_done_112 = crate::rt::Lv::undef();
    let mut v_part_113 = crate::rt::Lv::undef();
    let mut v_port_114 = crate::rt::Lv::undef();
    let mut v_part_115 = crate::rt::Lv::undef();
    let mut v_port_116 = crate::rt::Lv::undef();
    let mut v_port_117 = crate::rt::Lv::undef();
    let mut v_r_118 = crate::rt::Lv::undef();
    let mut v_called_119 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&(match &t_arg_2 { Some(r) => r.to_v(), None => g_arg_2.clone() }), &crate::lit!("onSchema"), &V::Null)?);
    let mut v_onSchema = crate::rt::Lv::of(((match &t_arg_2 { Some(r) => r.f_onSchema.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_2, "onSchema")? })));
    let mut v_onRef = crate::rt::Lv::of(((match &t_arg_2 { Some(r) => r.f_onRef.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_2, "onRef")? })));
    let mut v_schema = crate::rt::Lv::of((method_call(&v_branch, &crate::lit!("value"), &[], false, false, "branch.value")?));
    if (truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("$defs"), &crate::lit!("$defs"), "schema.get")?))) {
        crate::rt::put_v(&mut *v_collectionBranch, (t_walkBranch_addBranch(&[], &v_branch, &crate::lit!("$defs"), &arr(vec![]))?));
        crate::rt::put_v(&mut *v_was_7, member_lit(&*v_collectionBranch, "children")?);
        if !(truthy(&*v_was_7)) {
            crate::rt::put_v(&mut *v_was_7, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(&*v_collectionBranch, &crate::lit!("children"), v_was_7.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_10 = adapters::for_of(&[(adapters::im_get_slot(&*v_schema, crate::slot!("$defs"), &crate::lit!("$defs"), "schema.get")?)], "schema.get")?;
        while let Some(ao_x) = ao_it_port_10.next_value()? {
            crate::rt::put_v(&mut *v_port_13, adapters::loop_port("iterator", &[(ao_x)], "")?);
            crate::rt::put_v(&mut *v_done_14, V::Bool(false));
            crate::rt::put_v(&mut *v_part_15, V::Undef);
            if truthy(&not(&*v_done_14)) {
                crate::rt::put_v(&mut *v_port_16, adapters::loop_port("next", &[v_port_13.clone()], "")?);
                if truthy(&member_lit(&*v_port_16, "done")?) {
                    crate::rt::put_v(&mut *v_done_14, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_15, member_lit(&*v_port_16, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedKey, v_part_15.clone());
            crate::rt::put_v(&mut *v_part_17, V::Undef);
            if truthy(&not(&*v_done_14)) {
                crate::rt::put_v(&mut *v_port_18, adapters::loop_port("next", &[v_port_13.clone()], "")?);
                if truthy(&member_lit(&*v_port_18, "done")?) {
                    crate::rt::put_v(&mut *v_done_14, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_17, member_lit(&*v_port_18, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedSchema, v_part_17.clone());
            if truthy(&not(&*v_done_14)) {
                crate::rt::put_v(&mut *v_port_19, adapters::port("js.iteratorClose", &[v_port_13.clone()], "")?);
            }
            crate::rt::put_v(&mut *v_r_20, t_walkBranch_addSchemaBranch(&[], &*v_collectionBranch, &member_lit(&v_branch, "canonical")?, &*v_nestedKey, &arr(vec![]), &*v_nestedSchema, &(match &t_context { Some(r) => r.to_v(), None => g_context.clone() }))?);
            if (kind_is(&*v_r_20, "error")) {
            } else {
                crate::rt::put_v(&mut *v_childBranch, v_r_20.clone());
                crate::rt::put_v(&mut *v_called_21, call_text(&*v_onSchema, &[v_childBranch.clone()], "onSchema")?);
                continue;
            }
            return Ok(v_r_20.clone());
            break;
        }
    }
    if (truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("definitions"), &crate::lit!("definitions"), "schema.get")?))) {
        crate::rt::put_v(&mut *v_collectionBranch, (t_walkBranch_addBranch(&[], &v_branch, &crate::lit!("definitions"), &arr(vec![]))?));
        crate::rt::put_v(&mut *v_was_24, member_lit(&*v_collectionBranch, "children")?);
        if !(truthy(&*v_was_24)) {
            crate::rt::put_v(&mut *v_was_24, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(&*v_collectionBranch, &crate::lit!("children"), v_was_24.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_27 = adapters::for_of(&[(adapters::im_get_slot(&*v_schema, crate::slot!("definitions"), &crate::lit!("definitions"), "schema.get")?)], "schema.get")?;
        while let Some(ao_x) = ao_it_port_27.next_value()? {
            crate::rt::put_v(&mut *v_port_30, adapters::loop_port("iterator", &[(ao_x)], "")?);
            crate::rt::put_v(&mut *v_done_31, V::Bool(false));
            crate::rt::put_v(&mut *v_part_32, V::Undef);
            if truthy(&not(&*v_done_31)) {
                crate::rt::put_v(&mut *v_port_33, adapters::loop_port("next", &[v_port_30.clone()], "")?);
                if truthy(&member_lit(&*v_port_33, "done")?) {
                    crate::rt::put_v(&mut *v_done_31, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_32, member_lit(&*v_port_33, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedKey, v_part_32.clone());
            crate::rt::put_v(&mut *v_part_34, V::Undef);
            if truthy(&not(&*v_done_31)) {
                crate::rt::put_v(&mut *v_port_35, adapters::loop_port("next", &[v_port_30.clone()], "")?);
                if truthy(&member_lit(&*v_port_35, "done")?) {
                    crate::rt::put_v(&mut *v_done_31, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_34, member_lit(&*v_port_35, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedSchema, v_part_34.clone());
            if truthy(&not(&*v_done_31)) {
                crate::rt::put_v(&mut *v_port_36, adapters::port("js.iteratorClose", &[v_port_30.clone()], "")?);
            }
            crate::rt::put_v(&mut *v_r_37, t_walkBranch_addSchemaBranch(&[], &*v_collectionBranch, &member_lit(&v_branch, "canonical")?, &*v_nestedKey, &arr(vec![]), &*v_nestedSchema, &(match &t_context { Some(r) => r.to_v(), None => g_context.clone() }))?);
            if (kind_is(&*v_r_37, "error")) {
            } else {
                crate::rt::put_v(&mut *v_childBranch, v_r_37.clone());
                crate::rt::put_v(&mut *v_called_38, call_text(&*v_onSchema, &[v_childBranch.clone()], "onSchema")?);
                continue;
            }
            return Ok(v_r_37.clone());
            break;
        }
    }
    if (truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("$ref"), &crate::lit!("$ref"), "schema.get")?))) {
        crate::rt::put_v(&mut *v_port_40, adapters::im_get_slot(&*v_schema, crate::slot!("$ref"), &crate::lit!("$ref"), "schema.get")?);
        crate::rt::put_v(&mut *v_canonicalRef, ((if crate::rt::TRACE.with(|t| t.get()) { traced("Canonical_resolveCanonicalId", &[obj_lit(vec![("id", v_port_40.clone()), ("parent", member_lit(&v_branch, "canonical")?), ("retrievalUri", (if ((strict_eq(&(match &t_context { Some(r) => r.to_v(), None => g_context.clone() }), &V::Null)) || (t_context.is_none() && matches!(*g_context, V::Undef))) { V::Undef } else { (match &t_context { Some(r) => r.get_dyn("retrievalUri"), None => member_lit(&*g_context, "retrievalUri")? }) }))])], p_Canonical_resolveCanonicalId) } else { t_Canonical_resolveCanonicalId(&[], &{ let s0 = v_port_40.clone(); let s1 = member_lit(&v_branch, "canonical")?; let s2 = (if ((strict_eq(&(match &t_context { Some(r) => r.to_v(), None => g_context.clone() }), &V::Null)) || (t_context.is_none() && matches!(*g_context, V::Undef))) { V::Undef } else { (match &t_context { Some(r) => r.get_dyn("retrievalUri"), None => member_lit(&*g_context, "retrievalUri")? }) }); let mut r: R_CanonicalmakeCanonical_IdParentRetrievalUri = R_CanonicalmakeCanonical_IdParentRetrievalUri { f_id: Some(s0), f_parent: Some(s1), f_retrievalUri: Some(s2), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2]), ..Default::default() }; std::rc::Rc::new(r) }) })?));
        crate::rt::put_v(&mut *v_called_42, call_text(&*v_onRef, &[v_canonicalRef.clone()], "onRef")?);
        let _ = put(&v_branch, &crate::lit!("value"), proc_value(p_walkBranch_walkBranch_lambda_16, vec![v_schema.clone(), v_canonicalRef.clone()], "")).map(|_| V::Null)?;
    }
    if (truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("properties"), &crate::lit!("properties"), "schema.get")?))) {
        crate::rt::put_v(&mut *v_collectionBranch, (t_walkBranch_addBranch(&[], &v_branch, &crate::lit!("properties"), &arr(vec![]))?));
        crate::rt::put_v(&mut *v_was_45, member_lit(&*v_collectionBranch, "children")?);
        if !(truthy(&*v_was_45)) {
            crate::rt::put_v(&mut *v_was_45, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(&*v_collectionBranch, &crate::lit!("children"), v_was_45.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_48 = adapters::for_of(&[(adapters::im_get_slot(&*v_schema, crate::slot!("properties"), &crate::lit!("properties"), "schema.get")?)], "schema.get")?;
        while let Some(ao_x) = ao_it_port_48.next_value()? {
            crate::rt::put_v(&mut *v_port_51, adapters::loop_port("iterator", &[(ao_x)], "")?);
            crate::rt::put_v(&mut *v_done_52, V::Bool(false));
            crate::rt::put_v(&mut *v_part_53, V::Undef);
            if truthy(&not(&*v_done_52)) {
                crate::rt::put_v(&mut *v_port_54, adapters::loop_port("next", &[v_port_51.clone()], "")?);
                if truthy(&member_lit(&*v_port_54, "done")?) {
                    crate::rt::put_v(&mut *v_done_52, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_53, member_lit(&*v_port_54, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedKey, v_part_53.clone());
            crate::rt::put_v(&mut *v_part_55, V::Undef);
            if truthy(&not(&*v_done_52)) {
                crate::rt::put_v(&mut *v_port_56, adapters::loop_port("next", &[v_port_51.clone()], "")?);
                if truthy(&member_lit(&*v_port_56, "done")?) {
                    crate::rt::put_v(&mut *v_done_52, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_55, member_lit(&*v_port_56, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedSchema, v_part_55.clone());
            if truthy(&not(&*v_done_52)) {
                crate::rt::put_v(&mut *v_port_57, adapters::port("js.iteratorClose", &[v_port_51.clone()], "")?);
            }
            crate::rt::put_v(&mut *v_r_58, t_walkBranch_addSchemaBranch(&[], &*v_collectionBranch, &member_lit(&v_branch, "canonical")?, &*v_nestedKey, &arr(vec![obj_lit(vec![("type", crate::lit!("property")), ("key", v_nestedKey.clone())])]), &*v_nestedSchema, &(match &t_context { Some(r) => r.to_v(), None => g_context.clone() }))?);
            if (kind_is(&*v_r_58, "error")) {
            } else {
                crate::rt::put_v(&mut *v_childBranch, v_r_58.clone());
                crate::rt::put_v(&mut *v_called_59, call_text(&*v_onSchema, &[v_childBranch.clone()], "onSchema")?);
                continue;
            }
            return Ok(v_r_58.clone());
            break;
        }
    }
    if (truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("patternProperties"), &crate::lit!("patternProperties"), "schema.get")?))) {
        crate::rt::put_v(&mut *v_collectionBranch, (t_walkBranch_addBranch(&[], &v_branch, &crate::lit!("patternProperties"), &arr(vec![]))?));
        crate::rt::put_v(&mut *v_was_62, member_lit(&*v_collectionBranch, "children")?);
        if !(truthy(&*v_was_62)) {
            crate::rt::put_v(&mut *v_was_62, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(&*v_collectionBranch, &crate::lit!("children"), v_was_62.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_65 = adapters::for_of(&[(adapters::im_get_slot(&*v_schema, crate::slot!("patternProperties"), &crate::lit!("patternProperties"), "schema.get")?)], "schema.get")?;
        while let Some(ao_x) = ao_it_port_65.next_value()? {
            crate::rt::put_v(&mut *v_port_68, adapters::loop_port("iterator", &[(ao_x)], "")?);
            crate::rt::put_v(&mut *v_done_69, V::Bool(false));
            crate::rt::put_v(&mut *v_part_70, V::Undef);
            if truthy(&not(&*v_done_69)) {
                crate::rt::put_v(&mut *v_port_71, adapters::loop_port("next", &[v_port_68.clone()], "")?);
                if truthy(&member_lit(&*v_port_71, "done")?) {
                    crate::rt::put_v(&mut *v_done_69, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_70, member_lit(&*v_port_71, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedKey, v_part_70.clone());
            crate::rt::put_v(&mut *v_part_72, V::Undef);
            if truthy(&not(&*v_done_69)) {
                crate::rt::put_v(&mut *v_port_73, adapters::loop_port("next", &[v_port_68.clone()], "")?);
                if truthy(&member_lit(&*v_port_73, "done")?) {
                    crate::rt::put_v(&mut *v_done_69, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_72, member_lit(&*v_port_73, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedSchema, v_part_72.clone());
            if truthy(&not(&*v_done_69)) {
                crate::rt::put_v(&mut *v_port_74, adapters::port("js.iteratorClose", &[v_port_68.clone()], "")?);
            }
            crate::rt::put_v(&mut *v_r_75, t_walkBranch_addSchemaBranch(&[], &*v_collectionBranch, &member_lit(&v_branch, "canonical")?, &*v_nestedKey, &arr(vec![obj_lit(vec![("type", crate::lit!("patternProperty")), ("key", v_nestedKey.clone())])]), &*v_nestedSchema, &(match &t_context { Some(r) => r.to_v(), None => g_context.clone() }))?);
            if (kind_is(&*v_r_75, "error")) {
            } else {
                crate::rt::put_v(&mut *v_childBranch, v_r_75.clone());
                crate::rt::put_v(&mut *v_called_76, call_text(&*v_onSchema, &[v_childBranch.clone()], "onSchema")?);
                continue;
            }
            return Ok(v_r_75.clone());
            break;
        }
    }
    if (truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("items"), &crate::lit!("items"), "schema.get")?))) {
        if (truthy(&(adapters::is_list_of(&((adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema.get")?)))?))) {
            crate::rt::put_v(&mut *v_collectionBranch, (t_walkBranch_addBranch(&[], &v_branch, &crate::lit!("items"), &arr(vec![]))?));
            crate::rt::put_v(&mut *v_was_81, member_lit(&*v_collectionBranch, "children")?);
            if !(truthy(&*v_was_81)) {
                crate::rt::put_v(&mut *v_was_81, (adapters::port("js.new.Map", &[], "")?));
                let _ = put(&*v_collectionBranch, &crate::lit!("children"), v_was_81.clone()).map(|_| V::Null)?;
            }
            let mut ao_it_port_85 = adapters::for_of(&[(or_not_iterable(adapters::lib_method("immutable.entries", &[(adapters::im_get_slot(&*v_schema, crate::slot!("items"), &crate::lit!("items"), "schema.get")?)], ""))?)], "")?;
            while let Some(ao_x) = ao_it_port_85.next_value()? {
                crate::rt::put_v(&mut *v_port_88, adapters::loop_port("iterator", &[(ao_x)], "")?);
                crate::rt::put_v(&mut *v_done_89, V::Bool(false));
                crate::rt::put_v(&mut *v_part_90, V::Undef);
                if truthy(&not(&*v_done_89)) {
                    crate::rt::put_v(&mut *v_port_91, adapters::loop_port("next", &[v_port_88.clone()], "")?);
                    if truthy(&member_lit(&*v_port_91, "done")?) {
                        crate::rt::put_v(&mut *v_done_89, V::Bool(true));
                    } else {
                        crate::rt::put_v(&mut *v_part_90, member_lit(&*v_port_91, "value")?);
                    }
                }
                crate::rt::put_v(&mut *v_nestedKey, v_part_90.clone());
                crate::rt::put_v(&mut *v_part_92, V::Undef);
                if truthy(&not(&*v_done_89)) {
                    crate::rt::put_v(&mut *v_port_93, adapters::loop_port("next", &[v_port_88.clone()], "")?);
                    if truthy(&member_lit(&*v_port_93, "done")?) {
                        crate::rt::put_v(&mut *v_done_89, V::Bool(true));
                    } else {
                        crate::rt::put_v(&mut *v_part_92, member_lit(&*v_port_93, "value")?);
                    }
                }
                crate::rt::put_v(&mut *v_nestedSchema, v_part_92.clone());
                if truthy(&not(&*v_done_89)) {
                    crate::rt::put_v(&mut *v_port_94, adapters::port("js.iteratorClose", &[v_port_88.clone()], "")?);
                }
                crate::rt::put_v(&mut *v_r_95, t_walkBranch_addSchemaBranch(&[], &*v_collectionBranch, &member_lit(&v_branch, "canonical")?, &*v_nestedKey, &arr(vec![obj_lit(vec![("type", crate::lit!("prefixItem")), ("key", v_nestedKey.clone())])]), &*v_nestedSchema, &(match &t_context { Some(r) => r.to_v(), None => g_context.clone() }))?);
                if (kind_is(&*v_r_95, "error")) {
                } else {
                    crate::rt::put_v(&mut *v_childBranch, v_r_95.clone());
                    crate::rt::put_v(&mut *v_called_96, call_text(&*v_onSchema, &[v_childBranch.clone()], "onSchema")?);
                    continue;
                }
                return Ok(v_r_95.clone());
                break;
            }
        } else {
            crate::rt::put_v(&mut *v_was_97, member_lit(&v_branch, "children")?);
            if !(truthy(&*v_was_97)) {
                crate::rt::put_v(&mut *v_was_97, (adapters::port("js.new.Map", &[], "")?));
                let _ = put(&v_branch, &crate::lit!("children"), v_was_97.clone()).map(|_| V::Null)?;
            }
            crate::rt::put_v(&mut *v_port_99, adapters::im_get_slot(&*v_schema, crate::slot!("items"), &crate::lit!("items"), "schema.get")?);
            crate::rt::put_v(&mut *v_r_100, t_walkBranch_addSchemaBranch(&[], &v_branch, &member_lit(&v_branch, "canonical")?, &crate::lit!("items"), &arr(vec![obj_lit(vec![("type", crate::lit!("item"))])]), &*v_port_99, &(match &t_context { Some(r) => r.to_v(), None => g_context.clone() }))?);
            if (kind_is(&*v_r_100, "error")) {
                return Ok(v_r_100.clone());
            } else {
                crate::rt::put_v(&mut *v_childBranch, v_r_100.clone());
                crate::rt::put_v(&mut *v_called_101, call_text(&*v_onSchema, &[v_childBranch.clone()], "onSchema")?);
            }
        }
    }
    if (truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("prefixItems"), &crate::lit!("prefixItems"), "schema.get")?))) {
        crate::rt::put_v(&mut *v_collectionBranch, (t_walkBranch_addBranch(&[], &v_branch, &crate::lit!("prefixItems"), &arr(vec![]))?));
        crate::rt::put_v(&mut *v_was_104, member_lit(&*v_collectionBranch, "children")?);
        if !(truthy(&*v_was_104)) {
            crate::rt::put_v(&mut *v_was_104, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(&*v_collectionBranch, &crate::lit!("children"), v_was_104.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_108 = adapters::for_of(&[(or_not_iterable(adapters::lib_method("immutable.entries", &[(adapters::im_get_slot(&*v_schema, crate::slot!("prefixItems"), &crate::lit!("prefixItems"), "schema.get")?)], ""))?)], "")?;
        while let Some(ao_x) = ao_it_port_108.next_value()? {
            crate::rt::put_v(&mut *v_port_111, adapters::loop_port("iterator", &[(ao_x)], "")?);
            crate::rt::put_v(&mut *v_done_112, V::Bool(false));
            crate::rt::put_v(&mut *v_part_113, V::Undef);
            if truthy(&not(&*v_done_112)) {
                crate::rt::put_v(&mut *v_port_114, adapters::loop_port("next", &[v_port_111.clone()], "")?);
                if truthy(&member_lit(&*v_port_114, "done")?) {
                    crate::rt::put_v(&mut *v_done_112, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_113, member_lit(&*v_port_114, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedKey, v_part_113.clone());
            crate::rt::put_v(&mut *v_part_115, V::Undef);
            if truthy(&not(&*v_done_112)) {
                crate::rt::put_v(&mut *v_port_116, adapters::loop_port("next", &[v_port_111.clone()], "")?);
                if truthy(&member_lit(&*v_port_116, "done")?) {
                    crate::rt::put_v(&mut *v_done_112, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_115, member_lit(&*v_port_116, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedSchema, v_part_115.clone());
            if truthy(&not(&*v_done_112)) {
                crate::rt::put_v(&mut *v_port_117, adapters::port("js.iteratorClose", &[v_port_111.clone()], "")?);
            }
            crate::rt::put_v(&mut *v_r_118, t_walkBranch_addSchemaBranch(&[], &*v_collectionBranch, &member_lit(&v_branch, "canonical")?, &*v_nestedKey, &arr(vec![obj_lit(vec![("type", crate::lit!("prefixItem")), ("key", v_nestedKey.clone())])]), &*v_nestedSchema, &(match &t_context { Some(r) => r.to_v(), None => g_context.clone() }))?);
            if (kind_is(&*v_r_118, "error")) {
            } else {
                crate::rt::put_v(&mut *v_childBranch, v_r_118.clone());
                crate::rt::put_v(&mut *v_called_119, call_text(&*v_onSchema, &[v_childBranch.clone()], "onSchema")?);
                continue;
            }
            return Ok(v_r_118.clone());
            break;
        }
    }
    let mut v_port_120 = crate::rt::Lv::of(adapters::lib_method("immutable.forEach", &[(arr(vec![crate::lit!("oneOf"), crate::lit!("anyOf"), crate::lit!("allOf")])), crate::rt::with_typed(proc_value(p_walkBranch_walkBranch_lambda_17, vec![v_schema.clone(), v_branch.clone(), (match &t_context { Some(r) => r.to_v(), None => g_context.clone() }), v_onSchema.clone()], ""), 2209869151, t_walkBranch_walkBranch_lambda_17 as usize)], "compositionKeywords.forEach")?);
    let mut v_port_121 = crate::rt::Lv::of(adapters::lib_method("immutable.forEach", &[(arr(vec![crate::lit!("if"), crate::lit!("then"), crate::lit!("else"), crate::lit!("not"), crate::lit!("propertyNames"), crate::lit!("additionalProperties"), crate::lit!("additionalItems")])), crate::rt::with_typed(proc_value(p_walkBranch_walkBranch_lambda_18, vec![v_schema.clone(), v_branch.clone(), (match &t_context { Some(r) => r.to_v(), None => g_context.clone() }), v_onSchema.clone()], ""), 2209869151, t_walkBranch_walkBranch_lambda_18 as usize)], "nestedSchemaKeyword.forEach")?);
    return Ok(v_branch.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// walkBranch (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:83#walkBranch
pub fn p_walkBranch_walkBranch(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_1) = R_SchemaResourceresourceFromSchema_Dialect::from_v(args.get(1).unwrap_or(&V::Undef)) else { break 'typed; };
            let Some(a_2) = R_SchemaResourceresourceFromSchema_OnSchemaOnRef::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_walkBranch_walkBranch(bound, args.get(0).unwrap_or(&V::Undef), &a_1, &a_2);
        }
    }
    let v_branch = args.get(0).unwrap_or(&V::Undef);
    let v_context = args.get(1).unwrap_or(&V::Undef);
    let v_arg_2 = args.get(2).unwrap_or(&V::Undef);
    let mut v_collectionBranch = crate::rt::Lv::undef();
    let mut v_was_7 = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_done_14 = crate::rt::Lv::undef();
    let mut v_part_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_nestedKey = crate::rt::Lv::undef();
    let mut v_part_17 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    let mut v_nestedSchema = crate::rt::Lv::undef();
    let mut v_port_19 = crate::rt::Lv::undef();
    let mut v_r_20 = crate::rt::Lv::undef();
    let mut v_childBranch = crate::rt::Lv::undef();
    let mut v_called_21 = crate::rt::Lv::undef();
    let mut v_was_24 = crate::rt::Lv::undef();
    let mut v_port_30 = crate::rt::Lv::undef();
    let mut v_done_31 = crate::rt::Lv::undef();
    let mut v_part_32 = crate::rt::Lv::undef();
    let mut v_port_33 = crate::rt::Lv::undef();
    let mut v_part_34 = crate::rt::Lv::undef();
    let mut v_port_35 = crate::rt::Lv::undef();
    let mut v_port_36 = crate::rt::Lv::undef();
    let mut v_r_37 = crate::rt::Lv::undef();
    let mut v_called_38 = crate::rt::Lv::undef();
    let mut v_port_40 = crate::rt::Lv::undef();
    let mut v_canonicalRef = crate::rt::Lv::undef();
    let mut v_called_42 = crate::rt::Lv::undef();
    let mut v_was_45 = crate::rt::Lv::undef();
    let mut v_port_51 = crate::rt::Lv::undef();
    let mut v_done_52 = crate::rt::Lv::undef();
    let mut v_part_53 = crate::rt::Lv::undef();
    let mut v_port_54 = crate::rt::Lv::undef();
    let mut v_part_55 = crate::rt::Lv::undef();
    let mut v_port_56 = crate::rt::Lv::undef();
    let mut v_port_57 = crate::rt::Lv::undef();
    let mut v_r_58 = crate::rt::Lv::undef();
    let mut v_called_59 = crate::rt::Lv::undef();
    let mut v_was_62 = crate::rt::Lv::undef();
    let mut v_port_68 = crate::rt::Lv::undef();
    let mut v_done_69 = crate::rt::Lv::undef();
    let mut v_part_70 = crate::rt::Lv::undef();
    let mut v_port_71 = crate::rt::Lv::undef();
    let mut v_part_72 = crate::rt::Lv::undef();
    let mut v_port_73 = crate::rt::Lv::undef();
    let mut v_port_74 = crate::rt::Lv::undef();
    let mut v_r_75 = crate::rt::Lv::undef();
    let mut v_called_76 = crate::rt::Lv::undef();
    let mut v_was_81 = crate::rt::Lv::undef();
    let mut v_port_88 = crate::rt::Lv::undef();
    let mut v_done_89 = crate::rt::Lv::undef();
    let mut v_part_90 = crate::rt::Lv::undef();
    let mut v_port_91 = crate::rt::Lv::undef();
    let mut v_part_92 = crate::rt::Lv::undef();
    let mut v_port_93 = crate::rt::Lv::undef();
    let mut v_port_94 = crate::rt::Lv::undef();
    let mut v_r_95 = crate::rt::Lv::undef();
    let mut v_called_96 = crate::rt::Lv::undef();
    let mut v_was_97 = crate::rt::Lv::undef();
    let mut v_port_99 = crate::rt::Lv::undef();
    let mut v_r_100 = crate::rt::Lv::undef();
    let mut v_called_101 = crate::rt::Lv::undef();
    let mut v_was_104 = crate::rt::Lv::undef();
    let mut v_port_111 = crate::rt::Lv::undef();
    let mut v_done_112 = crate::rt::Lv::undef();
    let mut v_part_113 = crate::rt::Lv::undef();
    let mut v_port_114 = crate::rt::Lv::undef();
    let mut v_part_115 = crate::rt::Lv::undef();
    let mut v_port_116 = crate::rt::Lv::undef();
    let mut v_port_117 = crate::rt::Lv::undef();
    let mut v_r_118 = crate::rt::Lv::undef();
    let mut v_called_119 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_2, &crate::lit!("onSchema"), &V::Null)?);
    let mut v_onSchema = crate::rt::Lv::of((member_lit(v_arg_2, "onSchema")?));
    let mut v_onRef = crate::rt::Lv::of((member_lit(v_arg_2, "onRef")?));
    let mut v_schema = crate::rt::Lv::of((method_call(v_branch, &crate::lit!("value"), &[], false, false, "branch.value")?));
    if (truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("$defs"), &crate::lit!("$defs"), "schema.get")?))) {
        crate::rt::put_v(&mut *v_collectionBranch, (p_walkBranch_addBranch(&[], &[(*v_branch).clone(), crate::lit!("$defs"), arr(vec![])])?));
        crate::rt::put_v(&mut *v_was_7, member_lit(&*v_collectionBranch, "children")?);
        if !(truthy(&*v_was_7)) {
            crate::rt::put_v(&mut *v_was_7, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(&*v_collectionBranch, &crate::lit!("children"), v_was_7.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_10 = adapters::for_of(&[(adapters::im_get_slot(&*v_schema, crate::slot!("$defs"), &crate::lit!("$defs"), "schema.get")?)], "schema.get")?;
        while let Some(ao_x) = ao_it_port_10.next_value()? {
            crate::rt::put_v(&mut *v_port_13, adapters::loop_port("iterator", &[(ao_x)], "")?);
            crate::rt::put_v(&mut *v_done_14, V::Bool(false));
            crate::rt::put_v(&mut *v_part_15, V::Undef);
            if truthy(&not(&*v_done_14)) {
                crate::rt::put_v(&mut *v_port_16, adapters::loop_port("next", &[v_port_13.clone()], "")?);
                if truthy(&member_lit(&*v_port_16, "done")?) {
                    crate::rt::put_v(&mut *v_done_14, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_15, member_lit(&*v_port_16, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedKey, v_part_15.clone());
            crate::rt::put_v(&mut *v_part_17, V::Undef);
            if truthy(&not(&*v_done_14)) {
                crate::rt::put_v(&mut *v_port_18, adapters::loop_port("next", &[v_port_13.clone()], "")?);
                if truthy(&member_lit(&*v_port_18, "done")?) {
                    crate::rt::put_v(&mut *v_done_14, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_17, member_lit(&*v_port_18, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedSchema, v_part_17.clone());
            if truthy(&not(&*v_done_14)) {
                crate::rt::put_v(&mut *v_port_19, adapters::port("js.iteratorClose", &[v_port_13.clone()], "")?);
            }
            crate::rt::put_v(&mut *v_r_20, p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member_lit(v_branch, "canonical")?, v_nestedKey.clone(), arr(vec![]), v_nestedSchema.clone(), (*v_context).clone()])?);
            if (kind_is(&*v_r_20, "error")) {
            } else {
                crate::rt::put_v(&mut *v_childBranch, v_r_20.clone());
                crate::rt::put_v(&mut *v_called_21, call_text(&*v_onSchema, &[v_childBranch.clone()], "onSchema")?);
                continue;
            }
            return Ok(v_r_20.clone());
            break;
        }
    }
    if (truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("definitions"), &crate::lit!("definitions"), "schema.get")?))) {
        crate::rt::put_v(&mut *v_collectionBranch, (p_walkBranch_addBranch(&[], &[(*v_branch).clone(), crate::lit!("definitions"), arr(vec![])])?));
        crate::rt::put_v(&mut *v_was_24, member_lit(&*v_collectionBranch, "children")?);
        if !(truthy(&*v_was_24)) {
            crate::rt::put_v(&mut *v_was_24, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(&*v_collectionBranch, &crate::lit!("children"), v_was_24.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_27 = adapters::for_of(&[(adapters::im_get_slot(&*v_schema, crate::slot!("definitions"), &crate::lit!("definitions"), "schema.get")?)], "schema.get")?;
        while let Some(ao_x) = ao_it_port_27.next_value()? {
            crate::rt::put_v(&mut *v_port_30, adapters::loop_port("iterator", &[(ao_x)], "")?);
            crate::rt::put_v(&mut *v_done_31, V::Bool(false));
            crate::rt::put_v(&mut *v_part_32, V::Undef);
            if truthy(&not(&*v_done_31)) {
                crate::rt::put_v(&mut *v_port_33, adapters::loop_port("next", &[v_port_30.clone()], "")?);
                if truthy(&member_lit(&*v_port_33, "done")?) {
                    crate::rt::put_v(&mut *v_done_31, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_32, member_lit(&*v_port_33, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedKey, v_part_32.clone());
            crate::rt::put_v(&mut *v_part_34, V::Undef);
            if truthy(&not(&*v_done_31)) {
                crate::rt::put_v(&mut *v_port_35, adapters::loop_port("next", &[v_port_30.clone()], "")?);
                if truthy(&member_lit(&*v_port_35, "done")?) {
                    crate::rt::put_v(&mut *v_done_31, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_34, member_lit(&*v_port_35, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedSchema, v_part_34.clone());
            if truthy(&not(&*v_done_31)) {
                crate::rt::put_v(&mut *v_port_36, adapters::port("js.iteratorClose", &[v_port_30.clone()], "")?);
            }
            crate::rt::put_v(&mut *v_r_37, p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member_lit(v_branch, "canonical")?, v_nestedKey.clone(), arr(vec![]), v_nestedSchema.clone(), (*v_context).clone()])?);
            if (kind_is(&*v_r_37, "error")) {
            } else {
                crate::rt::put_v(&mut *v_childBranch, v_r_37.clone());
                crate::rt::put_v(&mut *v_called_38, call_text(&*v_onSchema, &[v_childBranch.clone()], "onSchema")?);
                continue;
            }
            return Ok(v_r_37.clone());
            break;
        }
    }
    if (truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("$ref"), &crate::lit!("$ref"), "schema.get")?))) {
        crate::rt::put_v(&mut *v_port_40, adapters::im_get_slot(&*v_schema, crate::slot!("$ref"), &crate::lit!("$ref"), "schema.get")?);
        crate::rt::put_v(&mut *v_canonicalRef, (traced("Canonical_resolveCanonicalId", &[obj_lit(vec![("id", v_port_40.clone()), ("parent", member_lit(v_branch, "canonical")?), ("retrievalUri", (if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) { V::Undef } else { member_lit(v_context, "retrievalUri")? }))])], p_Canonical_resolveCanonicalId)?));
        crate::rt::put_v(&mut *v_called_42, call_text(&*v_onRef, &[v_canonicalRef.clone()], "onRef")?);
        let _ = put(v_branch, &crate::lit!("value"), proc_value(p_walkBranch_walkBranch_lambda_16, vec![v_schema.clone(), v_canonicalRef.clone()], "")).map(|_| V::Null)?;
    }
    if (truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("properties"), &crate::lit!("properties"), "schema.get")?))) {
        crate::rt::put_v(&mut *v_collectionBranch, (p_walkBranch_addBranch(&[], &[(*v_branch).clone(), crate::lit!("properties"), arr(vec![])])?));
        crate::rt::put_v(&mut *v_was_45, member_lit(&*v_collectionBranch, "children")?);
        if !(truthy(&*v_was_45)) {
            crate::rt::put_v(&mut *v_was_45, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(&*v_collectionBranch, &crate::lit!("children"), v_was_45.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_48 = adapters::for_of(&[(adapters::im_get_slot(&*v_schema, crate::slot!("properties"), &crate::lit!("properties"), "schema.get")?)], "schema.get")?;
        while let Some(ao_x) = ao_it_port_48.next_value()? {
            crate::rt::put_v(&mut *v_port_51, adapters::loop_port("iterator", &[(ao_x)], "")?);
            crate::rt::put_v(&mut *v_done_52, V::Bool(false));
            crate::rt::put_v(&mut *v_part_53, V::Undef);
            if truthy(&not(&*v_done_52)) {
                crate::rt::put_v(&mut *v_port_54, adapters::loop_port("next", &[v_port_51.clone()], "")?);
                if truthy(&member_lit(&*v_port_54, "done")?) {
                    crate::rt::put_v(&mut *v_done_52, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_53, member_lit(&*v_port_54, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedKey, v_part_53.clone());
            crate::rt::put_v(&mut *v_part_55, V::Undef);
            if truthy(&not(&*v_done_52)) {
                crate::rt::put_v(&mut *v_port_56, adapters::loop_port("next", &[v_port_51.clone()], "")?);
                if truthy(&member_lit(&*v_port_56, "done")?) {
                    crate::rt::put_v(&mut *v_done_52, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_55, member_lit(&*v_port_56, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedSchema, v_part_55.clone());
            if truthy(&not(&*v_done_52)) {
                crate::rt::put_v(&mut *v_port_57, adapters::port("js.iteratorClose", &[v_port_51.clone()], "")?);
            }
            crate::rt::put_v(&mut *v_r_58, p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member_lit(v_branch, "canonical")?, v_nestedKey.clone(), arr(vec![obj_lit(vec![("type", crate::lit!("property")), ("key", v_nestedKey.clone())])]), v_nestedSchema.clone(), (*v_context).clone()])?);
            if (kind_is(&*v_r_58, "error")) {
            } else {
                crate::rt::put_v(&mut *v_childBranch, v_r_58.clone());
                crate::rt::put_v(&mut *v_called_59, call_text(&*v_onSchema, &[v_childBranch.clone()], "onSchema")?);
                continue;
            }
            return Ok(v_r_58.clone());
            break;
        }
    }
    if (truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("patternProperties"), &crate::lit!("patternProperties"), "schema.get")?))) {
        crate::rt::put_v(&mut *v_collectionBranch, (p_walkBranch_addBranch(&[], &[(*v_branch).clone(), crate::lit!("patternProperties"), arr(vec![])])?));
        crate::rt::put_v(&mut *v_was_62, member_lit(&*v_collectionBranch, "children")?);
        if !(truthy(&*v_was_62)) {
            crate::rt::put_v(&mut *v_was_62, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(&*v_collectionBranch, &crate::lit!("children"), v_was_62.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_65 = adapters::for_of(&[(adapters::im_get_slot(&*v_schema, crate::slot!("patternProperties"), &crate::lit!("patternProperties"), "schema.get")?)], "schema.get")?;
        while let Some(ao_x) = ao_it_port_65.next_value()? {
            crate::rt::put_v(&mut *v_port_68, adapters::loop_port("iterator", &[(ao_x)], "")?);
            crate::rt::put_v(&mut *v_done_69, V::Bool(false));
            crate::rt::put_v(&mut *v_part_70, V::Undef);
            if truthy(&not(&*v_done_69)) {
                crate::rt::put_v(&mut *v_port_71, adapters::loop_port("next", &[v_port_68.clone()], "")?);
                if truthy(&member_lit(&*v_port_71, "done")?) {
                    crate::rt::put_v(&mut *v_done_69, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_70, member_lit(&*v_port_71, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedKey, v_part_70.clone());
            crate::rt::put_v(&mut *v_part_72, V::Undef);
            if truthy(&not(&*v_done_69)) {
                crate::rt::put_v(&mut *v_port_73, adapters::loop_port("next", &[v_port_68.clone()], "")?);
                if truthy(&member_lit(&*v_port_73, "done")?) {
                    crate::rt::put_v(&mut *v_done_69, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_72, member_lit(&*v_port_73, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedSchema, v_part_72.clone());
            if truthy(&not(&*v_done_69)) {
                crate::rt::put_v(&mut *v_port_74, adapters::port("js.iteratorClose", &[v_port_68.clone()], "")?);
            }
            crate::rt::put_v(&mut *v_r_75, p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member_lit(v_branch, "canonical")?, v_nestedKey.clone(), arr(vec![obj_lit(vec![("type", crate::lit!("patternProperty")), ("key", v_nestedKey.clone())])]), v_nestedSchema.clone(), (*v_context).clone()])?);
            if (kind_is(&*v_r_75, "error")) {
            } else {
                crate::rt::put_v(&mut *v_childBranch, v_r_75.clone());
                crate::rt::put_v(&mut *v_called_76, call_text(&*v_onSchema, &[v_childBranch.clone()], "onSchema")?);
                continue;
            }
            return Ok(v_r_75.clone());
            break;
        }
    }
    if (truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("items"), &crate::lit!("items"), "schema.get")?))) {
        if (truthy(&(adapters::is_list_of(&((adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema.get")?)))?))) {
            crate::rt::put_v(&mut *v_collectionBranch, (p_walkBranch_addBranch(&[], &[(*v_branch).clone(), crate::lit!("items"), arr(vec![])])?));
            crate::rt::put_v(&mut *v_was_81, member_lit(&*v_collectionBranch, "children")?);
            if !(truthy(&*v_was_81)) {
                crate::rt::put_v(&mut *v_was_81, (adapters::port("js.new.Map", &[], "")?));
                let _ = put(&*v_collectionBranch, &crate::lit!("children"), v_was_81.clone()).map(|_| V::Null)?;
            }
            let mut ao_it_port_85 = adapters::for_of(&[(or_not_iterable(adapters::lib_method("immutable.entries", &[(adapters::im_get_slot(&*v_schema, crate::slot!("items"), &crate::lit!("items"), "schema.get")?)], ""))?)], "")?;
            while let Some(ao_x) = ao_it_port_85.next_value()? {
                crate::rt::put_v(&mut *v_port_88, adapters::loop_port("iterator", &[(ao_x)], "")?);
                crate::rt::put_v(&mut *v_done_89, V::Bool(false));
                crate::rt::put_v(&mut *v_part_90, V::Undef);
                if truthy(&not(&*v_done_89)) {
                    crate::rt::put_v(&mut *v_port_91, adapters::loop_port("next", &[v_port_88.clone()], "")?);
                    if truthy(&member_lit(&*v_port_91, "done")?) {
                        crate::rt::put_v(&mut *v_done_89, V::Bool(true));
                    } else {
                        crate::rt::put_v(&mut *v_part_90, member_lit(&*v_port_91, "value")?);
                    }
                }
                crate::rt::put_v(&mut *v_nestedKey, v_part_90.clone());
                crate::rt::put_v(&mut *v_part_92, V::Undef);
                if truthy(&not(&*v_done_89)) {
                    crate::rt::put_v(&mut *v_port_93, adapters::loop_port("next", &[v_port_88.clone()], "")?);
                    if truthy(&member_lit(&*v_port_93, "done")?) {
                        crate::rt::put_v(&mut *v_done_89, V::Bool(true));
                    } else {
                        crate::rt::put_v(&mut *v_part_92, member_lit(&*v_port_93, "value")?);
                    }
                }
                crate::rt::put_v(&mut *v_nestedSchema, v_part_92.clone());
                if truthy(&not(&*v_done_89)) {
                    crate::rt::put_v(&mut *v_port_94, adapters::port("js.iteratorClose", &[v_port_88.clone()], "")?);
                }
                crate::rt::put_v(&mut *v_r_95, p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member_lit(v_branch, "canonical")?, v_nestedKey.clone(), arr(vec![obj_lit(vec![("type", crate::lit!("prefixItem")), ("key", v_nestedKey.clone())])]), v_nestedSchema.clone(), (*v_context).clone()])?);
                if (kind_is(&*v_r_95, "error")) {
                } else {
                    crate::rt::put_v(&mut *v_childBranch, v_r_95.clone());
                    crate::rt::put_v(&mut *v_called_96, call_text(&*v_onSchema, &[v_childBranch.clone()], "onSchema")?);
                    continue;
                }
                return Ok(v_r_95.clone());
                break;
            }
        } else {
            crate::rt::put_v(&mut *v_was_97, member_lit(v_branch, "children")?);
            if !(truthy(&*v_was_97)) {
                crate::rt::put_v(&mut *v_was_97, (adapters::port("js.new.Map", &[], "")?));
                let _ = put(v_branch, &crate::lit!("children"), v_was_97.clone()).map(|_| V::Null)?;
            }
            crate::rt::put_v(&mut *v_port_99, adapters::im_get_slot(&*v_schema, crate::slot!("items"), &crate::lit!("items"), "schema.get")?);
            crate::rt::put_v(&mut *v_r_100, p_walkBranch_addSchemaBranch(&[], &[(*v_branch).clone(), member_lit(v_branch, "canonical")?, crate::lit!("items"), arr(vec![obj_lit(vec![("type", crate::lit!("item"))])]), v_port_99.clone(), (*v_context).clone()])?);
            if (kind_is(&*v_r_100, "error")) {
                return Ok(v_r_100.clone());
            } else {
                crate::rt::put_v(&mut *v_childBranch, v_r_100.clone());
                crate::rt::put_v(&mut *v_called_101, call_text(&*v_onSchema, &[v_childBranch.clone()], "onSchema")?);
            }
        }
    }
    if (truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("prefixItems"), &crate::lit!("prefixItems"), "schema.get")?))) {
        crate::rt::put_v(&mut *v_collectionBranch, (p_walkBranch_addBranch(&[], &[(*v_branch).clone(), crate::lit!("prefixItems"), arr(vec![])])?));
        crate::rt::put_v(&mut *v_was_104, member_lit(&*v_collectionBranch, "children")?);
        if !(truthy(&*v_was_104)) {
            crate::rt::put_v(&mut *v_was_104, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(&*v_collectionBranch, &crate::lit!("children"), v_was_104.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_108 = adapters::for_of(&[(or_not_iterable(adapters::lib_method("immutable.entries", &[(adapters::im_get_slot(&*v_schema, crate::slot!("prefixItems"), &crate::lit!("prefixItems"), "schema.get")?)], ""))?)], "")?;
        while let Some(ao_x) = ao_it_port_108.next_value()? {
            crate::rt::put_v(&mut *v_port_111, adapters::loop_port("iterator", &[(ao_x)], "")?);
            crate::rt::put_v(&mut *v_done_112, V::Bool(false));
            crate::rt::put_v(&mut *v_part_113, V::Undef);
            if truthy(&not(&*v_done_112)) {
                crate::rt::put_v(&mut *v_port_114, adapters::loop_port("next", &[v_port_111.clone()], "")?);
                if truthy(&member_lit(&*v_port_114, "done")?) {
                    crate::rt::put_v(&mut *v_done_112, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_113, member_lit(&*v_port_114, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedKey, v_part_113.clone());
            crate::rt::put_v(&mut *v_part_115, V::Undef);
            if truthy(&not(&*v_done_112)) {
                crate::rt::put_v(&mut *v_port_116, adapters::loop_port("next", &[v_port_111.clone()], "")?);
                if truthy(&member_lit(&*v_port_116, "done")?) {
                    crate::rt::put_v(&mut *v_done_112, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_115, member_lit(&*v_port_116, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedSchema, v_part_115.clone());
            if truthy(&not(&*v_done_112)) {
                crate::rt::put_v(&mut *v_port_117, adapters::port("js.iteratorClose", &[v_port_111.clone()], "")?);
            }
            crate::rt::put_v(&mut *v_r_118, p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member_lit(v_branch, "canonical")?, v_nestedKey.clone(), arr(vec![obj_lit(vec![("type", crate::lit!("prefixItem")), ("key", v_nestedKey.clone())])]), v_nestedSchema.clone(), (*v_context).clone()])?);
            if (kind_is(&*v_r_118, "error")) {
            } else {
                crate::rt::put_v(&mut *v_childBranch, v_r_118.clone());
                crate::rt::put_v(&mut *v_called_119, call_text(&*v_onSchema, &[v_childBranch.clone()], "onSchema")?);
                continue;
            }
            return Ok(v_r_118.clone());
            break;
        }
    }
    let mut v_port_120 = crate::rt::Lv::of(adapters::lib_method("immutable.forEach", &[(arr(vec![crate::lit!("oneOf"), crate::lit!("anyOf"), crate::lit!("allOf")])), crate::rt::with_typed(proc_value(p_walkBranch_walkBranch_lambda_17, vec![v_schema.clone(), (*v_branch).clone(), (*v_context).clone(), v_onSchema.clone()], ""), 2209869151, t_walkBranch_walkBranch_lambda_17 as usize)], "compositionKeywords.forEach")?);
    let mut v_port_121 = crate::rt::Lv::of(adapters::lib_method("immutable.forEach", &[(arr(vec![crate::lit!("if"), crate::lit!("then"), crate::lit!("else"), crate::lit!("not"), crate::lit!("propertyNames"), crate::lit!("additionalProperties"), crate::lit!("additionalItems")])), crate::rt::with_typed(proc_value(p_walkBranch_walkBranch_lambda_18, vec![v_schema.clone(), (*v_branch).clone(), (*v_context).clone(), v_onSchema.clone()], ""), 2209869151, t_walkBranch_walkBranch_lambda_18 as usize)], "nestedSchemaKeyword.forEach")?);
    return Ok((*v_branch).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isEqualObjectContents (packages/ui-schema/src/Utils/isEqualObjectContents/isEqualObjectContents.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isEqualObjectContents/isEqualObjectContents.ts:4#isEqualObjectContents
pub fn p_isEqualObjectContents_isEqualObjectContents(bound: &[V], args: &[V]) -> R {
    let v_lastObject = args.get(0).unwrap_or(&V::Undef);
    let v_currentObject = args.get(1).unwrap_or(&V::Undef);
    let mut v_isEqual = arg(args, 2);
    let mut v_key = crate::rt::Lv::undef();
    if matches!(v_isEqual, V::Undef) {
        crate::rt::put_v(&mut v_isEqual, crate::rt::with_typed(proc_value(p_isEqualObjectContents_isEqualObjectContents_lambda_19, vec![], ""), 591552515, t_isEqualObjectContents_isEqualObjectContents_lambda_19 as usize));
    }
    let mut v_keys_1 = crate::rt::Lv::of(keys_in(v_currentObject)?);
    let mut v_i_2 = crate::rt::Lv::of(n(1.0_f64));
    while truthy(&compare("le", &*v_i_2, &count(&*v_keys_1)?)?) {
        crate::rt::put_v(&mut *v_key, at(&*v_keys_1, &*v_i_2)?);
        if !(truthy(&(call_text(&v_isEqual, &[member(v_currentObject, &*v_key)?, member(v_lastObject, &*v_key)?], "isEqual")?))) {
        } else {
            *v_i_2 = add(&*v_i_2, &n(1.0_f64))?;
            continue;
        }
        return Ok(V::Bool(false));
    }
    let mut v_keys_4 = crate::rt::Lv::of(keys_in(v_lastObject)?);
    let mut v_i_5 = crate::rt::Lv::of(n(1.0_f64));
    while truthy(&compare("le", &*v_i_5, &count(&*v_keys_4)?)?) {
        crate::rt::put_v(&mut *v_key, at(&*v_keys_4, &*v_i_5)?);
        if truthy(&not(&has_own(v_currentObject, &*v_key)?)) {
        } else {
            *v_i_5 = add(&*v_i_5, &n(1.0_f64))?;
            continue;
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:9#getFields
pub fn p_getFields_getFields(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_options = args.get(1).unwrap_or(&V::Undef);
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let mut v_itemsTmp = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("items"), &crate::lit!("items"), "schema.get")?));
    let mut v_prefixItemsTmp = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("prefixItems"), &crate::lit!("prefixItems"), "schema.get")?));
    let mut v_additionalItemsTmp = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("additionalItems"), &crate::lit!("additionalItems"), "schema.get")?));
    let mut v_propertiesTmp = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("properties"), &crate::lit!("properties"), "schema.get")?));
    let mut v_patternPropertiesTmp = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("patternProperties"), &crate::lit!("patternProperties"), "schema.get")?));
    let mut v_additionalPropertiesTmp = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("additionalProperties"), &crate::lit!("additionalProperties"), "schema.get")?));
    let mut v_propertyNamesTmp = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("propertyNames"), &crate::lit!("propertyNames"), "schema.get")?));
    let _ = put(&*v_scope_1, &crate::lit!("prefixItems"), V::Undef).map(|_| V::Null)?;
    let _ = put(&*v_scope_1, &crate::lit!("items"), V::Undef).map(|_| V::Null)?;
    let _ = put(&*v_scope_1, &crate::lit!("additionalItems"), V::Bool(true)).map(|_| V::Null)?;
    if truthy(&not(&is_undefined(&*v_prefixItemsTmp))) {
        let _ = put(&*v_scope_1, &crate::lit!("prefixItems"), v_prefixItemsTmp.clone()).map(|_| V::Null)?;
        if (strict_eq(&*v_itemsTmp, &V::Bool(false))) {
            let _ = put(&*v_scope_1, &crate::lit!("additionalItems"), V::Bool(false)).map(|_| V::Null)?;
        } else {
            if (truthy(&(adapters::is_map_of(&*v_itemsTmp)?))) {
                let _ = put(&*v_scope_1, &crate::lit!("items"), v_itemsTmp.clone()).map(|_| V::Null)?;
            }
        }
    } else {
        if (truthy(&(adapters::is_list_of(&*v_itemsTmp)?))) {
            let _ = put(&*v_scope_1, &crate::lit!("prefixItems"), v_itemsTmp.clone()).map(|_| V::Null)?;
            if (strict_eq(&*v_additionalItemsTmp, &V::Bool(false))) {
                let _ = put(&*v_scope_1, &crate::lit!("additionalItems"), V::Bool(false)).map(|_| V::Null)?;
            } else {
                if (truthy(&(adapters::is_map_of(&*v_additionalItemsTmp)?))) {
                    let _ = put(&*v_scope_1, &crate::lit!("items"), v_additionalItemsTmp.clone()).map(|_| V::Null)?;
                }
            }
        } else if (strict_eq(&*v_itemsTmp, &V::Bool(false))) {
            let _ = put(&*v_scope_1, &crate::lit!("additionalItems"), V::Bool(false)).map(|_| V::Null)?;
        } else {
            if (truthy(&(adapters::is_map_of(&*v_itemsTmp)?))) {
                let _ = put(&*v_scope_1, &crate::lit!("items"), v_itemsTmp.clone()).map(|_| V::Null)?;
            }
        }
    }
    let _ = put(&*v_scope_1, &crate::lit!("properties"), V::Undef).map(|_| V::Null)?;
    let _ = put(&*v_scope_1, &crate::lit!("patternProperties"), V::Undef).map(|_| V::Null)?;
    let _ = put(&*v_scope_1, &crate::lit!("propertyNames"), V::Undef).map(|_| V::Null)?;
    let _ = put(&*v_scope_1, &crate::lit!("additionalProperties"), V::Bool(true)).map(|_| V::Null)?;
    let _ = put(&*v_scope_1, &crate::lit!("additionalPropertiesSchema"), V::Undef).map(|_| V::Null)?;
    if (truthy(&(adapters::is_map_of(&*v_propertiesTmp)?))) {
        let _ = put(&*v_scope_1, &crate::lit!("properties"), v_propertiesTmp.clone()).map(|_| V::Null)?;
    }
    if (strict_eq(&*v_additionalPropertiesTmp, &V::Bool(false))) {
        let _ = put(&*v_scope_1, &crate::lit!("additionalProperties"), V::Bool(false)).map(|_| V::Null)?;
    } else {
        if (truthy(&(adapters::is_map_of(&*v_additionalPropertiesTmp)?))) {
            let _ = put(&*v_scope_1, &crate::lit!("additionalPropertiesSchema"), v_additionalPropertiesTmp.clone()).map(|_| V::Null)?;
        }
    }
    if (truthy(&(adapters::is_map_of(&*v_patternPropertiesTmp)?))) {
        let _ = put(&*v_scope_1, &crate::lit!("patternProperties"), v_patternPropertiesTmp.clone()).map(|_| V::Null)?;
    }
    if (truthy(&(adapters::is_map_of(&*v_propertyNamesTmp)?))) {
        let _ = put(&*v_scope_1, &crate::lit!("propertyNames"), v_propertyNamesTmp.clone()).map(|_| V::Null)?;
    }
    let mut v_field_17 = crate::rt::Lv::of(crate::rt::with_typed(proc_value(p_getFields_getFields_lambda_21, vec![(*v_options).clone(), (*v_schema).clone(), v_scope_1.clone()], "getStaticChildren"), 2530606009, t_getFields_getFields_lambda_21 as usize));
    return Ok(obj_lit(vec![("items", member_lit(&*v_scope_1, "items")?), ("prefixItems", member_lit(&*v_scope_1, "prefixItems")?), ("additionalItems", member_lit(&*v_scope_1, "additionalItems")?), ("properties", member_lit(&*v_scope_1, "properties")?), ("patternProperties", member_lit(&*v_scope_1, "patternProperties")?), ("additionalProperties", member_lit(&*v_scope_1, "additionalProperties")?), ("additionalPropertiesSchema", member_lit(&*v_scope_1, "additionalPropertiesSchema")?), ("propertyNames", member_lit(&*v_scope_1, "propertyNames")?), ("getStaticSchema", proc_value(p_getFields_getFields_lambda_20, vec![(*v_schema).clone(), (*v_options).clone(), v_scope_1.clone()], "getStaticSchema")), ("getStaticChildren", v_field_17.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// resolveSchema (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:252#resolveSchema
pub fn p_getFields_resolveSchema(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_options = args.get(1).unwrap_or(&V::Undef);
    let mut v_allOfSchemas = crate::rt::Lv::undef();
    let mut v_port_4 = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_opt_10 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_refSchema = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_r_13 = crate::rt::Lv::undef();
    let mut v_resolvedRefSchema = crate::rt::Lv::undef();
    let mut v_r_14 = crate::rt::Lv::undef();
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_1, &crate::lit!("schema"), (*v_schema).clone()).map(|_| V::Null)?;
    if (truthy(&(adapters::im_has_slot(&(member_lit(&*v_scope_1, "schema")?), crate::slot!("allOf"), &crate::lit!("allOf"), "schema.has")?))) {
        crate::rt::put_v(&mut *v_allOfSchemas, (adapters::im_get_slot(&(member_lit(&*v_scope_1, "schema")?), crate::slot!("allOf"), &crate::lit!("allOf"), "schema.get")?));
        crate::rt::put_v(&mut *v_port_4, adapters::lib_method("immutable.delete", &[member_lit(&*v_scope_1, "schema")?, crate::lit!("allOf")], "schema.delete")?);
        let _ = put(&*v_scope_1, &crate::lit!("schema"), v_port_4.clone()).map(|_| V::Null)?;
        if (truthy(&(adapters::is_list_of(&*v_allOfSchemas)?))) {
            crate::rt::put_v(&mut *v_port_6, adapters::walk_direct("immutable.forEach", &v_allOfSchemas.clone(), p_getFields_resolveSchema_lambda_22, &[(*v_options).clone(), v_scope_1.clone()], &[], "allOfSchemas.forEach")?);
        }
    }
    if (truthy(&(adapters::im_has_slot(&(member_lit(&*v_scope_1, "schema")?), crate::slot!("$ref"), &crate::lit!("$ref"), "schema.has")?))) {
        if ((strict_eq(v_options, &V::Null)) || truthy(&is_undefined(v_options))) {
            crate::rt::put_v(&mut *v_opt_10, V::Undef);
        } else if ((strict_eq(&member_lit(v_options, "resource")?, &V::Null)) || matches!(member_lit(v_options, "resource")?, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_10, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_port_9, adapters::im_get_slot(&(member_lit(&*v_scope_1, "schema")?), crate::slot!("$ref"), &crate::lit!("$ref"), "schema.get")?);
            crate::rt::put_v(&mut *v_opt_10, (method_call(&member_lit(v_options, "resource")?, &crate::lit!("findRef"), &[v_port_9.clone()], true, false, "options?.resource?.findRef")?));
        }
        crate::rt::put_v(&mut *v_refSchema, v_opt_10.clone());
        crate::rt::put_v(&mut *v_port_11, adapters::lib_method("immutable.delete", &[member_lit(&*v_scope_1, "schema")?, crate::lit!("$ref")], "schema.delete")?);
        let _ = put(&*v_scope_1, &crate::lit!("schema"), v_port_11.clone()).map(|_| V::Null)?;
        if (truthy(&*v_refSchema)) {
            crate::rt::put_v(&mut *v_r_13, traced("getFields_resolveSchema", &[(method_call(&*v_refSchema, &crate::lit!("value"), &[], false, false, "refSchema.value")?), (*v_options).clone()], p_getFields_resolveSchema)?);
            if (kind_is(&*v_r_13, "error")) {
                return Ok(v_r_13.clone());
            } else {
                crate::rt::put_v(&mut *v_resolvedRefSchema, v_r_13.clone());
                crate::rt::put_v(&mut *v_r_14, traced("getFields_combineSchema", &[member_lit(&*v_scope_1, "schema")?, v_resolvedRefSchema.clone(), V::Undef, V::Bool(true)], p_getFields_combineSchema)?);
                let _ = put(&*v_scope_1, &crate::lit!("schema"), v_r_14.clone()).map(|_| V::Null)?;
            }
        }
    }
    return Ok(member_lit(&*v_scope_1, "schema")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of getFields_combineSchema (&V, &V, &V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_getFields_combineSchema(bound: &[V], a_0: &V, a_1: &V, a_2: &V, a_3: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_getFields_combineSchema(bound, a_0, a_1, a_2, a_3)); }
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef, a_3.clone()];
    let args: &[V] = &ao_typed_args;
    let v_baseSchema = args.get(0).unwrap_or(&V::Undef);
    let v_subSchema = args.get(1).unwrap_or(&V::Undef);
    let mut v_hoistKeywords = arg(args, 2);
    let mut v_fallback = arg(args, 3);
    let mut v_port_7 = crate::rt::Lv::undef();
    if matches!(v_hoistKeywords, V::Undef) {
        crate::rt::put_v(&mut v_hoistKeywords, (p_getFields_defaultHoistKeywords_value(&[], &[])?));
    }
    if matches!(v_fallback, V::Undef) {
        crate::rt::put_v(&mut v_fallback, V::Bool(false));
    }
    let mut v_scope_2 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_2, &crate::lit!("mergedSchema"), (*v_baseSchema).clone()).map(|_| V::Null)?;
    let mut v_allOfPart = crate::rt::Lv::of((adapters::lib_method("immutable.asMutable", &[(adapters::port("immutable.OrderedMap", &[], "OrderedMap")?)], "")?));
    let mut v_port_5 = crate::rt::Lv::of(adapters::walk_direct("immutable.forEach", &(*v_subSchema).clone(), p_getFields_combineSchema_lambda_23, &[v_allOfPart.clone(), v_hoistKeywords.clone(), v_fallback.clone(), v_scope_2.clone()], &[], "subSchema.forEach")?);
    if (truthy(&(adapters::port("immutable.size", &[v_allOfPart.clone()], "")?))) {
        crate::rt::put_v(&mut *v_port_7, adapters::lib_method("immutable.update", &[member_lit(&*v_scope_2, "mergedSchema")?, crate::lit!("allOf"), proc_value(p_getFields_combineSchema_lambda_24, vec![v_allOfPart.clone()], "")], "mergedSchema.update")?);
        let _ = put(&*v_scope_2, &crate::lit!("mergedSchema"), v_port_7.clone()).map(|_| V::Null)?;
    }
    return Ok(member_lit(&*v_scope_2, "mergedSchema")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// combineSchema (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:308#combineSchema
pub fn p_getFields_combineSchema(bound: &[V], args: &[V]) -> R {
    let v_baseSchema = args.get(0).unwrap_or(&V::Undef);
    let v_subSchema = args.get(1).unwrap_or(&V::Undef);
    let mut v_hoistKeywords = arg(args, 2);
    let mut v_fallback = arg(args, 3);
    let mut v_port_7 = crate::rt::Lv::undef();
    if matches!(v_hoistKeywords, V::Undef) {
        crate::rt::put_v(&mut v_hoistKeywords, (p_getFields_defaultHoistKeywords_value(&[], &[])?));
    }
    if matches!(v_fallback, V::Undef) {
        crate::rt::put_v(&mut v_fallback, V::Bool(false));
    }
    let mut v_scope_2 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_2, &crate::lit!("mergedSchema"), (*v_baseSchema).clone()).map(|_| V::Null)?;
    let mut v_allOfPart = crate::rt::Lv::of((adapters::lib_method("immutable.asMutable", &[(adapters::port("immutable.OrderedMap", &[], "OrderedMap")?)], "")?));
    let mut v_port_5 = crate::rt::Lv::of(adapters::walk_direct("immutable.forEach", &(*v_subSchema).clone(), p_getFields_combineSchema_lambda_23, &[v_allOfPart.clone(), v_hoistKeywords.clone(), v_fallback.clone(), v_scope_2.clone()], &[], "subSchema.forEach")?);
    if (truthy(&(adapters::port("immutable.size", &[v_allOfPart.clone()], "")?))) {
        crate::rt::put_v(&mut *v_port_7, adapters::lib_method("immutable.update", &[member_lit(&*v_scope_2, "mergedSchema")?, crate::lit!("allOf"), proc_value(p_getFields_combineSchema_lambda_24, vec![v_allOfPart.clone()], "")], "mergedSchema.update")?);
        let _ = put(&*v_scope_2, &crate::lit!("mergedSchema"), v_port_7.clone()).map(|_| V::Null)?;
    }
    return Ok(member_lit(&*v_scope_2, "mergedSchema")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaRulesToNative (packages/ui-schema/src/schemaRulesToNative/schemaRulesToNative.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaRulesToNative/schemaRulesToNative.ts:20#schemaRulesToNative
pub fn p_schemaRulesToNative_schemaRulesToNative(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let mut v_key_2 = crate::rt::Lv::undef();
    let mut v_called_3 = crate::rt::Lv::undef();
    let mut v_key_5 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_key_11 = crate::rt::Lv::undef();
    let mut v_called_12 = crate::rt::Lv::undef();
    let mut v_key_13 = crate::rt::Lv::undef();
    let mut v_called_14 = crate::rt::Lv::undef();
    let mut v_key_16 = crate::rt::Lv::undef();
    let mut v_called_17 = crate::rt::Lv::undef();
    let mut v_t_21 = crate::rt::Lv::undef();
    let mut v_key_22 = crate::rt::Lv::undef();
    let mut v_called_23 = crate::rt::Lv::undef();
    let mut v_port_24 = crate::rt::Lv::undef();
    let mut v_key_25 = crate::rt::Lv::undef();
    let mut v_called_26 = crate::rt::Lv::undef();
    let mut v_key_28 = crate::rt::Lv::undef();
    let mut v_called_29 = crate::rt::Lv::undef();
    let mut v_key_31 = crate::rt::Lv::undef();
    let mut v_called_32 = crate::rt::Lv::undef();
    let mut v_key_34 = crate::rt::Lv::undef();
    let mut v_called_35 = crate::rt::Lv::undef();
    let mut v_inputProps = crate::rt::Lv::of(obj(vec![]));
    if (type_is(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("minLength")], false, false, "schema.get")?), "number")) {
        crate::rt::put_v(&mut *v_key_2, crate::lit!("minLength"));
        crate::rt::put_v(&mut *v_called_3, method_call(v_schema, &crate::lit!("get"), &[crate::lit!("minLength")], false, false, "schema.get")?);
        let _ = put(&*v_inputProps, &*v_key_2, v_called_3.clone()).map(|_| V::Null)?;
    }
    if (type_is(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("maxLength")], false, false, "schema.get")?), "number")) {
        crate::rt::put_v(&mut *v_key_5, crate::lit!("maxLength"));
        crate::rt::put_v(&mut *v_called_6, method_call(v_schema, &crate::lit!("get"), &[crate::lit!("maxLength")], false, false, "schema.get")?);
        let _ = put(&*v_inputProps, &*v_key_5, v_called_6.clone()).map(|_| V::Null)?;
    }
    if (type_is(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("minimum")], false, false, "schema.get")?), "number")) {
        crate::rt::put_v(&mut *v_t_10, V::Bool(type_is(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMinimum")], false, false, "schema.get")?), "boolean")));
        if truthy(&*v_t_10) {
            crate::rt::put_v(&mut *v_t_10, (method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMinimum")], false, false, "schema.get")?));
        }
        if (truthy(&*v_t_10)) {
            crate::rt::put_v(&mut *v_key_11, crate::lit!("min"));
            crate::rt::put_v(&mut *v_called_12, method_call(v_schema, &crate::lit!("get"), &[crate::lit!("minimum")], false, false, "schema.get")?);
            let _ = put(&*v_inputProps, &*v_key_11, add(&*v_called_12, &n(1.0_f64))?).map(|_| V::Null)?;
        } else {
            crate::rt::put_v(&mut *v_key_13, crate::lit!("min"));
            crate::rt::put_v(&mut *v_called_14, method_call(v_schema, &crate::lit!("get"), &[crate::lit!("minimum")], false, false, "schema.get")?);
            let _ = put(&*v_inputProps, &*v_key_13, v_called_14.clone()).map(|_| V::Null)?;
        }
    } else {
        if (type_is(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMinimum")], false, false, "schema.get")?), "number")) {
            crate::rt::put_v(&mut *v_key_16, crate::lit!("min"));
            crate::rt::put_v(&mut *v_called_17, method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMinimum")], false, false, "schema.get")?);
            let _ = put(&*v_inputProps, &*v_key_16, add(&*v_called_17, &n(1.0_f64))?).map(|_| V::Null)?;
        }
    }
    if (type_is(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("maximum")], false, false, "schema.get")?), "number")) {
        crate::rt::put_v(&mut *v_t_21, V::Bool(type_is(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMaximum")], false, false, "schema.get")?), "boolean")));
        if truthy(&*v_t_21) {
            crate::rt::put_v(&mut *v_t_21, (method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMaximum")], false, false, "schema.get")?));
        }
        if (truthy(&*v_t_21)) {
            crate::rt::put_v(&mut *v_key_22, crate::lit!("max"));
            crate::rt::put_v(&mut *v_called_23, method_call(v_schema, &crate::lit!("get"), &[crate::lit!("maximum")], false, false, "schema.get")?);
            crate::rt::put_v(&mut *v_port_24, adapters::port("js.String", &[(match (&*v_called_23,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &*v_called_23, &n(1.0_f64))? })], "String")?);
            let _ = put(&*v_inputProps, &*v_key_22, v_port_24.clone()).map(|_| V::Null)?;
        } else {
            crate::rt::put_v(&mut *v_key_25, crate::lit!("max"));
            crate::rt::put_v(&mut *v_called_26, method_call(v_schema, &crate::lit!("get"), &[crate::lit!("maximum")], false, false, "schema.get")?);
            let _ = put(&*v_inputProps, &*v_key_25, v_called_26.clone()).map(|_| V::Null)?;
        }
    } else {
        if (type_is(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMaximum")], false, false, "schema.get")?), "number")) {
            crate::rt::put_v(&mut *v_key_28, crate::lit!("max"));
            crate::rt::put_v(&mut *v_called_29, method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMaximum")], false, false, "schema.get")?);
            let _ = put(&*v_inputProps, &*v_key_28, (match (&*v_called_29,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &*v_called_29, &n(1.0_f64))? })).map(|_| V::Null)?;
        }
    }
    if (type_is(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("multipleOf")], false, false, "schema.get")?), "number")) {
        crate::rt::put_v(&mut *v_key_31, crate::lit!("step"));
        crate::rt::put_v(&mut *v_called_32, method_call(v_schema, &crate::lit!("get"), &[crate::lit!("multipleOf")], false, false, "schema.get")?);
        let _ = put(&*v_inputProps, &*v_key_31, v_called_32.clone()).map(|_| V::Null)?;
    }
    if (truthy(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("pattern")], false, false, "schema.get")?))) {
        crate::rt::put_v(&mut *v_key_34, crate::lit!("pattern"));
        crate::rt::put_v(&mut *v_called_35, method_call(v_schema, &crate::lit!("get"), &[crate::lit!("pattern")], false, false, "schema.get")?);
        let _ = put(&*v_inputProps, &*v_key_34, v_called_35.clone()).map(|_| V::Null)?;
    }
    return Ok(v_inputProps.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaResource_findBranch_lambda_1 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaResource_findBranch_lambda_1(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaResource_findBranch_lambda_1(bound, a_0, a_1)); }
    let v_branch: &V = a_0;
    let v_key: &V = a_1;
    let mut v_b = crate::rt::Lv::of((*v_branch).clone());
    if (!(type_is(&*v_b, "object")) || !(truthy(&(if ((strict_eq(&*v_b, &V::Null)) || matches!(*v_b, V::Undef)) { V::Undef } else { member_lit(&*v_b, "children")? })))) {
        return Ok(V::Undef);
    } else {
        return Ok((method_call(&member_lit(&*v_b, "children")?, &crate::lit!("get"), &[(*v_key).clone()], false, false, "b.children.get")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaResource_findBranch_lambda_1 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:52#SchemaResource_findBranch_lambda_1
pub fn p_SchemaResource_findBranch_lambda_1(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_SchemaResource_findBranch_lambda_1(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_branch = args.get(0).unwrap_or(&V::Undef);
    let v_key = args.get(1).unwrap_or(&V::Undef);
    let mut v_b = crate::rt::Lv::of((*v_branch).clone());
    if (!(type_is(&*v_b, "object")) || !(truthy(&(if ((strict_eq(&*v_b, &V::Null)) || matches!(*v_b, V::Undef)) { V::Undef } else { member_lit(&*v_b, "children")? })))) {
        return Ok(V::Undef);
    } else {
        return Ok((method_call(&member_lit(&*v_b, "children")?, &crate::lit!("get"), &[(*v_key).clone()], false, false, "b.children.get")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaResource_resourceFromSchema_lambda_2 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaResource_resourceFromSchema_lambda_2(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaResource_resourceFromSchema_lambda_2(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_rootSchema = V::Undef;
    let v_rootSchema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_rootSchema) };
    return Ok(v_rootSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaResource_resourceFromSchema_lambda_2 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:92#SchemaResource_resourceFromSchema_lambda_2
pub fn p_SchemaResource_resourceFromSchema_lambda_2(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_rootSchema = V::Undef;
    let v_rootSchema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_rootSchema) };
    return Ok(v_rootSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaResource_resourceFromSchema_lambda_3 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaResource_resourceFromSchema_lambda_3(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaResource_resourceFromSchema_lambda_3(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_1) };
    return Ok(member_lit(&v_scope_1, "schemaBranch")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaResource_resourceFromSchema_lambda_3 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:97#SchemaResource_resourceFromSchema_lambda_3
pub fn p_SchemaResource_resourceFromSchema_lambda_3(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_1) };
    return Ok(member_lit(&v_scope_1, "schemaBranch")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaResource_resourceFromSchema_lambda_4 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaResource_resourceFromSchema_lambda_4(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaResource_resourceFromSchema_lambda_4(bound, a_0)); }
    let v_canonical: &V = a_0;
    let mut t_context: Option<std::rc::Rc<R_SchemaResourceresourceFromSchema_Dialect>> = None;
    let mut g_context = crate::rt::Lv::undef();
    { let x = bound_arg(bound, 0); match R_SchemaResourceresourceFromSchema_Dialect::from_v(&x) { Some(r) => { t_context = Some(r); } None => { t_context = None; *g_context = x; } } }
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = bound_lent(bound, 1, &mut ao_h_scope_1);
    let mut v_opt_2 = crate::rt::Lv::undef();
    if truthy(&has_property(&member_lit(&member_lit(&v_scope_1, "resource")?, "schemas")?, &v_canonical)?) {
        return Ok(member(&member_lit(&member_lit(&v_scope_1, "resource")?, "schemas")?, &v_canonical)?);
    } else {
        if ((truthy(&((match &t_context { Some(r) => r.get_dyn("resources"), None => member_lit(&*g_context, "resources")? })))) && truthy(&has_property(&(match &t_context { Some(r) => r.get_dyn("resources"), None => member_lit(&*g_context, "resources")? }), &v_canonical)?)) {
            crate::rt::put_v(&mut *v_opt_2, member(&(match &t_context { Some(r) => r.get_dyn("resources"), None => member_lit(&*g_context, "resources")? }), &v_canonical)?);
            return Ok((if ((strict_eq(&*v_opt_2, &V::Null)) || matches!(*v_opt_2, V::Undef)) { V::Undef } else { member_lit(&*v_opt_2, "branch")? }));
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaResource_resourceFromSchema_lambda_4 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:107#SchemaResource_resourceFromSchema_lambda_4
pub fn p_SchemaResource_resourceFromSchema_lambda_4(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_SchemaResource_resourceFromSchema_lambda_4(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_canonical: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_context = V::Undef;
    let v_context: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_context) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_scope_1) };
    let mut v_opt_2 = crate::rt::Lv::undef();
    if truthy(&has_property(&member_lit(&member_lit(&v_scope_1, "resource")?, "schemas")?, &v_canonical)?) {
        return Ok(member(&member_lit(&member_lit(&v_scope_1, "resource")?, "schemas")?, &v_canonical)?);
    } else {
        if ((truthy(&(member_lit(&v_context, "resources")?))) && truthy(&has_property(&member_lit(&v_context, "resources")?, &v_canonical)?)) {
            crate::rt::put_v(&mut *v_opt_2, member(&member_lit(&v_context, "resources")?, &v_canonical)?);
            return Ok((if ((strict_eq(&*v_opt_2, &V::Null)) || matches!(*v_opt_2, V::Undef)) { V::Undef } else { member_lit(&*v_opt_2, "branch")? }));
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaResource_resourceFromSchema_lambda_5 (&std::rc::Rc<str>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaResource_resourceFromSchema_lambda_5(bound: &[V], a_0: &std::rc::Rc<str>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaResource_resourceFromSchema_lambda_5(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Str(a_0.clone()), V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_canonicalRef: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_getSchema = V::Undef;
    let v_getSchema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_getSchema) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_scope_1) };
    let mut v_r_3 = crate::rt::Lv::undef();
    let mut v_baseBranch = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_refBranch_1 = crate::rt::Lv::of((call_text(&v_getSchema, &[v_canonicalRef.clone()], "getSchema")?));
    if !(truthy(&*v_refBranch_1)) {
        crate::rt::put_v(&mut *v_r_3, traced("Canonical_getBaseUrl", &[v_canonicalRef.clone()], p_Canonical_getBaseUrl)?);
        crate::rt::put_v(&mut *v_baseBranch, (call_text(&v_getSchema, &[((if (truthy(&*v_r_3)) { v_r_3.clone() } else { crate::lit!("#") }))], "getSchema")?));
        if (truthy(&*v_baseBranch)) {
            crate::rt::put_v(&mut *v_t_5, (if ((strict_eq(&split(&v_canonicalRef, &crate::lit!("#"))?, &V::Null)) || matches!(split(&v_canonicalRef, &crate::lit!("#"))?, V::Undef)) { V::Undef } else { (if ((strict_eq(&member(&split(&v_canonicalRef, &crate::lit!("#"))?, &n(1.0_f64))?, &V::Null)) || matches!(member(&split(&v_canonicalRef, &crate::lit!("#"))?, &n(1.0_f64))?, V::Undef)) { V::Undef } else { member(&split(&member(&split(&v_canonicalRef, &crate::lit!("#"))?, &n(1.0_f64))?, &crate::lit!("\\?"))?, &n(0.0_f64))? }) }));
            crate::rt::put_v(&mut *v_refBranch_1, (traced("SchemaResource_findBranch", &[((if (truthy(&*v_t_5)) { v_t_5.clone() } else { crate::lit!("") })), v_baseBranch.clone()], p_SchemaResource_findBranch)?));
        }
    }
    return Ok(v_refBranch_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaResource_resourceFromSchema_lambda_5 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:121#SchemaResource_resourceFromSchema_lambda_5
pub fn p_SchemaResource_resourceFromSchema_lambda_5(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_canonicalRef: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_getSchema = V::Undef;
    let v_getSchema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_getSchema) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_scope_1) };
    let mut v_r_3 = crate::rt::Lv::undef();
    let mut v_baseBranch = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_refBranch_1 = crate::rt::Lv::of((call_text(&v_getSchema, &[v_canonicalRef.clone()], "getSchema")?));
    if !(truthy(&*v_refBranch_1)) {
        crate::rt::put_v(&mut *v_r_3, traced("Canonical_getBaseUrl", &[v_canonicalRef.clone()], p_Canonical_getBaseUrl)?);
        crate::rt::put_v(&mut *v_baseBranch, (call_text(&v_getSchema, &[((if (truthy(&*v_r_3)) { v_r_3.clone() } else { crate::lit!("#") }))], "getSchema")?));
        if (truthy(&*v_baseBranch)) {
            crate::rt::put_v(&mut *v_t_5, (if ((strict_eq(&split(&v_canonicalRef, &crate::lit!("#"))?, &V::Null)) || matches!(split(&v_canonicalRef, &crate::lit!("#"))?, V::Undef)) { V::Undef } else { (if ((strict_eq(&member(&split(&v_canonicalRef, &crate::lit!("#"))?, &n(1.0_f64))?, &V::Null)) || matches!(member(&split(&v_canonicalRef, &crate::lit!("#"))?, &n(1.0_f64))?, V::Undef)) { V::Undef } else { member(&split(&member(&split(&v_canonicalRef, &crate::lit!("#"))?, &n(1.0_f64))?, &crate::lit!("\\?"))?, &n(0.0_f64))? }) }));
            crate::rt::put_v(&mut *v_refBranch_1, (traced("SchemaResource_findBranch", &[((if (truthy(&*v_t_5)) { v_t_5.clone() } else { crate::lit!("") })), v_baseBranch.clone()], p_SchemaResource_findBranch)?));
        }
    }
    return Ok(v_refBranch_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaResource_resourceFromSchema_lambda_6 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaResource_resourceFromSchema_lambda_6(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaResource_resourceFromSchema_lambda_6(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_locBranch: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_open = V::Undef;
    let v_open: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_open) };
    let mut v_called_1 = crate::rt::Lv::of(method_call(&v_open, &crate::lit!("push"), &[v_locBranch.clone()], false, false, "open.push")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaResource_resourceFromSchema_lambda_6 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:149#SchemaResource_resourceFromSchema_lambda_6
pub fn p_SchemaResource_resourceFromSchema_lambda_6(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_locBranch: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_open = V::Undef;
    let v_open: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_open) };
    let mut v_called_1 = crate::rt::Lv::of(method_call(&v_open, &crate::lit!("push"), &[v_locBranch.clone()], false, false, "open.push")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaResource_resourceFromSchema_lambda_7 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaResource_resourceFromSchema_lambda_7(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaResource_resourceFromSchema_lambda_7(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_canonicalRef: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_currentBranch = V::Undef;
    let v_currentBranch: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_currentBranch) };
    let mut ao_h_refs = V::Undef;
    let v_refs: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_refs) };
    let mut v_called_3 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_called_7 = crate::rt::Lv::undef();
    let mut v_opt_12 = crate::rt::Lv::undef();
    let mut v_ancestorSchema = crate::rt::Lv::undef();
    let mut v_opt_14 = crate::rt::Lv::undef();
    let mut v_called_13 = crate::rt::Lv::undef();
    let mut v_reverseKeys = crate::rt::Lv::of((method_call(&(method_call(&member_lit(&v_currentBranch, "location")?, &crate::lit!("slice"), &[], false, false, "currentBranch.location.slice")?), &crate::lit!("reverse"), &[], false, false, "")?));
    let mut v_keys = crate::rt::Lv::of(arr(vec![]));
    if ((strict_eq(&member_lit(&v_currentBranch, "ancestor")?, &V::Null)) || matches!(member_lit(&v_currentBranch, "ancestor")?, V::Undef)) {
        crate::rt::put_v(&mut *v_called_3, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_3, method_call(&v_currentBranch, &crate::lit!("ancestor"), &[], false, true, "currentBranch.ancestor")?);
    }
    let mut v_selfBranch = crate::rt::Lv::of(v_called_3.clone());
    let mut ao_it_port_4 = adapters::for_of(&[v_reverseKeys.clone()], "reverseKeys")?;
    while let Some(ao_x) = ao_it_port_4.next_value()? {
        crate::rt::put_v(&mut *v_called_6, method_call(&*v_keys, &crate::lit!("push"), &[(ao_x)], false, false, "keys.push")?);
        if (strict_eq(&(if ((strict_eq(&*v_selfBranch, &V::Null)) || matches!(*v_selfBranch, V::Undef)) { V::Undef } else { member_lit(&*v_selfBranch, "type")? }), &crate::lit!("schema"))) {
            if ((strict_eq(&member_lit(&*v_selfBranch, "value")?, &V::Null)) || matches!(member_lit(&*v_selfBranch, "value")?, V::Undef)) {
                crate::rt::put_v(&mut *v_called_7, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_called_7, method_call(&*v_selfBranch, &crate::lit!("value"), &[], false, true, "selfBranch.value")?);
            }
            if ((strict_eq(&*v_called_7, &V::Null)) || matches!(*v_called_7, V::Undef)) {
                crate::rt::put_v(&mut *v_opt_12, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_opt_12, (method_call(&*v_called_7, &crate::lit!("setIn"), &[concat_then(&[(adapters::spread_src(&[(or_not_iterable(method_call(&(method_call(&*v_keys, &crate::lit!("slice"), &[], false, false, "keys.slice")?), &crate::lit!("reverse"), &[], false, false, ""))?)], "")?)], [crate::lit!("$ref")]), v_canonicalRef.clone()], true, false, "")?));
            }
            crate::rt::put_v(&mut *v_ancestorSchema, v_opt_12.clone());
            if (truthy(&*v_ancestorSchema)) {
                let _ = put(&*v_selfBranch, &crate::lit!("value"), proc_value(p_SchemaResource_resourceFromSchema_lambda_7_lambda_27, vec![v_ancestorSchema.clone()], "")).map(|_| V::Null)?;
            }
        }
        if ((strict_eq(&*v_selfBranch, &V::Null)) || matches!(*v_selfBranch, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_14, V::Undef);
        } else {
            if ((strict_eq(&member_lit(&*v_selfBranch, "ancestor")?, &V::Null)) || matches!(member_lit(&*v_selfBranch, "ancestor")?, V::Undef)) {
                crate::rt::put_v(&mut *v_called_13, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_called_13, method_call(&*v_selfBranch, &crate::lit!("ancestor"), &[], true, true, "selfBranch?.ancestor")?);
            }
            crate::rt::put_v(&mut *v_opt_14, v_called_13.clone());
        }
        crate::rt::put_v(&mut *v_selfBranch, v_opt_14.clone());
        continue;
    }
    let mut v_was_15 = crate::rt::Lv::of(member(&v_refs, &v_canonicalRef)?);
    if !(truthy(&*v_was_15)) {
        crate::rt::put_v(&mut *v_was_15, arr(vec![]));
        let _ = put(&v_refs, &v_canonicalRef, v_was_15.clone()).map(|_| V::Null)?;
    }
    let mut v_called_16 = crate::rt::Lv::of(method_call(&member(&v_refs, &v_canonicalRef)?, &crate::lit!("push"), &[v_currentBranch.clone()], false, false, "")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaResource_resourceFromSchema_lambda_7 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:152#SchemaResource_resourceFromSchema_lambda_7
pub fn p_SchemaResource_resourceFromSchema_lambda_7(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_canonicalRef: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_currentBranch = V::Undef;
    let v_currentBranch: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_currentBranch) };
    let mut ao_h_refs = V::Undef;
    let v_refs: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_refs) };
    let mut v_called_3 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_called_7 = crate::rt::Lv::undef();
    let mut v_opt_12 = crate::rt::Lv::undef();
    let mut v_ancestorSchema = crate::rt::Lv::undef();
    let mut v_opt_14 = crate::rt::Lv::undef();
    let mut v_called_13 = crate::rt::Lv::undef();
    let mut v_reverseKeys = crate::rt::Lv::of((method_call(&(method_call(&member_lit(&v_currentBranch, "location")?, &crate::lit!("slice"), &[], false, false, "currentBranch.location.slice")?), &crate::lit!("reverse"), &[], false, false, "")?));
    let mut v_keys = crate::rt::Lv::of(arr(vec![]));
    if ((strict_eq(&member_lit(&v_currentBranch, "ancestor")?, &V::Null)) || matches!(member_lit(&v_currentBranch, "ancestor")?, V::Undef)) {
        crate::rt::put_v(&mut *v_called_3, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_3, method_call(&v_currentBranch, &crate::lit!("ancestor"), &[], false, true, "currentBranch.ancestor")?);
    }
    let mut v_selfBranch = crate::rt::Lv::of(v_called_3.clone());
    let mut ao_it_port_4 = adapters::for_of(&[v_reverseKeys.clone()], "reverseKeys")?;
    while let Some(ao_x) = ao_it_port_4.next_value()? {
        crate::rt::put_v(&mut *v_called_6, method_call(&*v_keys, &crate::lit!("push"), &[(ao_x)], false, false, "keys.push")?);
        if (strict_eq(&(if ((strict_eq(&*v_selfBranch, &V::Null)) || matches!(*v_selfBranch, V::Undef)) { V::Undef } else { member_lit(&*v_selfBranch, "type")? }), &crate::lit!("schema"))) {
            if ((strict_eq(&member_lit(&*v_selfBranch, "value")?, &V::Null)) || matches!(member_lit(&*v_selfBranch, "value")?, V::Undef)) {
                crate::rt::put_v(&mut *v_called_7, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_called_7, method_call(&*v_selfBranch, &crate::lit!("value"), &[], false, true, "selfBranch.value")?);
            }
            if ((strict_eq(&*v_called_7, &V::Null)) || matches!(*v_called_7, V::Undef)) {
                crate::rt::put_v(&mut *v_opt_12, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_opt_12, (method_call(&*v_called_7, &crate::lit!("setIn"), &[concat_then(&[(adapters::spread_src(&[(or_not_iterable(method_call(&(method_call(&*v_keys, &crate::lit!("slice"), &[], false, false, "keys.slice")?), &crate::lit!("reverse"), &[], false, false, ""))?)], "")?)], [crate::lit!("$ref")]), v_canonicalRef.clone()], true, false, "")?));
            }
            crate::rt::put_v(&mut *v_ancestorSchema, v_opt_12.clone());
            if (truthy(&*v_ancestorSchema)) {
                let _ = put(&*v_selfBranch, &crate::lit!("value"), proc_value(p_SchemaResource_resourceFromSchema_lambda_7_lambda_27, vec![v_ancestorSchema.clone()], "")).map(|_| V::Null)?;
            }
        }
        if ((strict_eq(&*v_selfBranch, &V::Null)) || matches!(*v_selfBranch, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_14, V::Undef);
        } else {
            if ((strict_eq(&member_lit(&*v_selfBranch, "ancestor")?, &V::Null)) || matches!(member_lit(&*v_selfBranch, "ancestor")?, V::Undef)) {
                crate::rt::put_v(&mut *v_called_13, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_called_13, method_call(&*v_selfBranch, &crate::lit!("ancestor"), &[], true, true, "selfBranch?.ancestor")?);
            }
            crate::rt::put_v(&mut *v_opt_14, v_called_13.clone());
        }
        crate::rt::put_v(&mut *v_selfBranch, v_opt_14.clone());
        continue;
    }
    let mut v_was_15 = crate::rt::Lv::of(member(&v_refs, &v_canonicalRef)?);
    if !(truthy(&*v_was_15)) {
        crate::rt::put_v(&mut *v_was_15, arr(vec![]));
        let _ = put(&v_refs, &v_canonicalRef, v_was_15.clone()).map(|_| V::Null)?;
    }
    let mut v_called_16 = crate::rt::Lv::of(method_call(&member(&v_refs, &v_canonicalRef)?, &crate::lit!("push"), &[v_currentBranch.clone()], false, false, "")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaResource_resourceFromSchema_lambda_8 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaResource_resourceFromSchema_lambda_8(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaResource_resourceFromSchema_lambda_8(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_dependentBranch: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_canonicalRef = V::Undef;
    let v_canonicalRef: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_canonicalRef) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_scope_1) };
    let _ = put(&v_dependentBranch, &crate::lit!("reference"), proc_value(p_SchemaResource_resourceFromSchema_lambda_8_lambda_28, vec![v_scope_1.clone()], "")).map(|_| V::Null)?;
    let mut v_called_1 = crate::rt::Lv::of(method_call(&member(&member_lit(&member_lit(&v_scope_1, "resource")?, "refs")?, &v_canonicalRef)?, &crate::lit!("push"), &[v_dependentBranch.clone()], false, false, "")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaResource_resourceFromSchema_lambda_8 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:193#SchemaResource_resourceFromSchema_lambda_8
pub fn p_SchemaResource_resourceFromSchema_lambda_8(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_dependentBranch: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_canonicalRef = V::Undef;
    let v_canonicalRef: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_canonicalRef) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_scope_1) };
    let _ = put(&v_dependentBranch, &crate::lit!("reference"), proc_value(p_SchemaResource_resourceFromSchema_lambda_8_lambda_28, vec![v_scope_1.clone()], "")).map(|_| V::Null)?;
    let mut v_called_1 = crate::rt::Lv::of(method_call(&member(&member_lit(&member_lit(&v_scope_1, "resource")?, "refs")?, &v_canonicalRef)?, &crate::lit!("push"), &[v_dependentBranch.clone()], false, false, "")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// resolveUri (packages/ui-schema/src/SchemaResource/Canonical.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/Canonical.ts:8#resolveUri
pub fn p_Canonical_resolveUri(bound: &[V], args: &[V]) -> R {
    let mut v_base = arg(args, 0);
    let v_relative = args.get(1).unwrap_or(&V::Undef);
    let mut v_pathPos = crate::rt::Lv::undef();
    let mut v_hashPos = crate::rt::Lv::undef();
    let mut v_origin = crate::rt::Lv::undef();
    let mut v_path = crate::rt::Lv::undef();
    let mut v_relativeParts = crate::rt::Lv::undef();
    let mut v_called_7 = crate::rt::Lv::undef();
    let mut v_called_8 = crate::rt::Lv::undef();
    let mut v_nextPath = crate::rt::Lv::undef();
    if (truthy(&ends_with(&v_base, &crate::lit!("/"))?)) {
        v_base = (method_call(&v_base, &crate::lit!("slice"), &[n(0.0_f64), n(-1.0_f64)], false, false, "base.slice")?);
    }
    if truthy(&matches_re(v_relative, &crate::lit!("^[a-zA-Z][a-zA-Z\\d+\\-.]*:"), &V::Undef)?) {
        return Ok((*v_relative).clone());
    } else if (truthy(&starts_with(&v_base, &crate::lit!("#"))?)) {
        return Ok((*v_relative).clone());
    } else {
        crate::rt::put_v(&mut *v_pathPos, (method_call(&v_base, &crate::lit!("indexOf"), &[crate::lit!("/"), add(&(method_call(&v_base, &crate::lit!("indexOf"), &[crate::lit!("://")], false, false, "base.indexOf")?), &n(3.0_f64))?], false, false, "base.indexOf")?));
        crate::rt::put_v(&mut *v_hashPos, (method_call(&v_base, &crate::lit!("indexOf"), &[crate::lit!("#"), (if truthy(&(match (&*v_pathPos,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) == -1.0_f64)), _ => V::Bool(strict_eq(&*v_pathPos, &n(-1.0_f64))) })) { V::Undef } else { v_pathPos.clone() })], false, false, "base.indexOf")?));
        crate::rt::put_v(&mut *v_origin, (method_call(&v_base, &crate::lit!("slice"), &[n(0.0_f64), (if truthy(&(match (&*v_pathPos,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) == -1.0_f64)), _ => V::Bool(strict_eq(&*v_pathPos, &n(-1.0_f64))) })) { (if truthy(&(match (&*v_hashPos,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) == -1.0_f64)), _ => V::Bool(strict_eq(&*v_hashPos, &n(-1.0_f64))) })) { V::Undef } else { v_hashPos.clone() }) } else { v_pathPos.clone() })], false, false, "base.slice")?));
        crate::rt::put_v(&mut *v_path, (method_call(&v_base, &crate::lit!("slice"), &[(if truthy(&(match (&*v_pathPos,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) == -1.0_f64)), _ => V::Bool(strict_eq(&*v_pathPos, &n(-1.0_f64))) })) { member_lit(&*v_origin, "length")? } else { v_pathPos.clone() }), (if truthy(&(match (&*v_hashPos,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) == -1.0_f64)), _ => V::Bool(strict_eq(&*v_hashPos, &n(-1.0_f64))) })) { V::Undef } else { v_hashPos.clone() })], false, false, "base.slice")?));
        if (truthy(&starts_with(v_relative, &crate::lit!("#"))?)) {
            return Ok(add(&add(&string_of(&*v_origin)?, &string_of(&*v_path)?)?, &string_of(&(if (strict_eq(v_relative, &crate::lit!("#"))) { crate::lit!("") } else { (*v_relative).clone() }))?)?);
        } else {
            crate::rt::put_v(&mut *v_relativeParts, split(&(if (truthy(&starts_with(v_relative, &crate::lit!("/"))?)) { substring(v_relative, &n(2.0_f64), &V::Undef)? } else { (*v_relative).clone() }), &crate::lit!("/"))?);
            while (true) {
                if !(strict_eq(&member(&*v_relativeParts, &n(0.0_f64))?, &crate::lit!(".."))) {
                } else {
                    crate::rt::put_v(&mut *v_called_7, method_call(&*v_relativeParts, &crate::lit!("shift"), &[], false, false, "relativeParts.shift")?);
                    continue;
                }
                break;
            }
            while (true) {
                if !(strict_eq(&member(&*v_relativeParts, &n(0.0_f64))?, &crate::lit!("."))) {
                } else {
                    crate::rt::put_v(&mut *v_called_8, method_call(&*v_relativeParts, &crate::lit!("shift"), &[], false, false, "relativeParts.shift")?);
                    continue;
                }
                break;
            }
            crate::rt::put_v(&mut *v_nextPath, string_join(&*v_relativeParts, &crate::lit!("/"))?);
            return Ok(add(&string_of(&*v_origin)?, &string_of(&(if (truthy(&starts_with(&*v_nextPath, &crate::lit!("/"))?)) { v_nextPath.clone() } else { add(&crate::lit!("/"), &*v_nextPath)? }))?)?);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getHashPortion (packages/ui-schema/src/SchemaResource/Canonical.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/Canonical.ts:95#getHashPortion
pub fn p_Canonical_getHashPortion(bound: &[V], args: &[V]) -> R {
    let v_testUri = args.get(0).unwrap_or(&V::Undef);
    let mut v_hashPart = crate::rt::Lv::undef();
    let mut v_hashIndex = crate::rt::Lv::of((method_call(v_testUri, &crate::lit!("indexOf"), &[crate::lit!("#")], false, false, "testUri.indexOf")?));
    if (match (&*v_hashIndex,) { (V::Num(scalar_0),) => ((*scalar_0) == -1.0_f64), _ => (strict_eq(&*v_hashIndex, &n(-1.0_f64))) }) {
        return Ok(V::Null);
    } else {
        crate::rt::put_v(&mut *v_hashPart, (method_call(v_testUri, &crate::lit!("substring"), &[(match (&*v_hashIndex,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) + 1.0_f64)), _ => add(&*v_hashIndex, &n(1.0_f64))? })], false, false, "testUri.substring")?));
        return Ok((if (truthy(&*v_hashPart)) { v_hashPart.clone() } else { crate::lit!("") }));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Canonical_resolveCanonicalLocation (&std::rc::Rc<R_CanonicalmakeCanonical_ParentLocationRetrievalUri>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Canonical_resolveCanonicalLocation(bound: &[V], a_0: &std::rc::Rc<R_CanonicalmakeCanonical_ParentLocationRetrievalUri>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Canonical_resolveCanonicalLocation(bound, a_0)); }
    let mut t_arg_0: Option<std::rc::Rc<R_CanonicalmakeCanonical_ParentLocationRetrievalUri>> = Some(a_0.clone());
    let mut g_arg_0 = crate::rt::Lv::undef();
    let mut v_r_5 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_r_7 = crate::rt::Lv::undef();
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_r_9 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&(match &t_arg_0 { Some(r) => r.to_v(), None => g_arg_0.clone() }), &crate::lit!("parent"), &V::Null)?);
    let mut v_parent = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_parent.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "parent")? })));
    let mut v_location = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_location.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "location")? })));
    let mut v_retrievalUri = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_retrievalUri.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "retrievalUri")? })));
    if (truthy(&(if ((strict_eq(&*v_parent, &V::Null)) || matches!(*v_parent, V::Undef)) { V::Undef } else { member_lit(&*v_parent, "canonical")? }))) {
        crate::rt::put_v(&mut *v_r_5, traced("toPointer_toPointer", &[v_location.clone()], p_toPointer_toPointer)?);
        if (kind_is(&*v_r_5, "error")) {
            return Ok(v_r_5.clone());
        } else {
            crate::rt::put_v(&mut *v_t_11, (p_Canonical_resolveUri(&[], &[member_lit(&*v_parent, "canonical")?, add(&crate::lit!("#"), &*v_r_5)?])?));
        }
    } else {
        if (truthy(&*v_retrievalUri)) {
            crate::rt::put_v(&mut *v_r_7, traced("toPointer_toPointer", &[v_location.clone()], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_7, "error")) {
                return Ok(v_r_7.clone());
            } else {
                crate::rt::put_v(&mut *v_t_10, (p_Canonical_resolveUri(&[], &[v_retrievalUri.clone(), add(&crate::lit!("#"), &*v_r_7)?])?));
            }
        } else {
            crate::rt::put_v(&mut *v_r_9, traced("toPointer_toPointer", &[v_location.clone()], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_9, "error")) {
                return Ok(v_r_9.clone());
            } else {
                crate::rt::put_v(&mut *v_t_10, add(&crate::lit!("#"), &*v_r_9)?);
            }
        }
        crate::rt::put_v(&mut *v_t_11, v_t_10.clone());
    }
    return Ok(v_t_11.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// resolveCanonicalLocation (packages/ui-schema/src/SchemaResource/Canonical.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/Canonical.ts:74#resolveCanonicalLocation
pub fn p_Canonical_resolveCanonicalLocation(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_CanonicalmakeCanonical_ParentLocationRetrievalUri::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Canonical_resolveCanonicalLocation(bound, &a_0);
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_r_5 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_r_7 = crate::rt::Lv::undef();
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_r_9 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("parent"), &V::Null)?);
    let mut v_parent = crate::rt::Lv::of((member_lit(v_arg_0, "parent")?));
    let mut v_location = crate::rt::Lv::of((member_lit(v_arg_0, "location")?));
    let mut v_retrievalUri = crate::rt::Lv::of((member_lit(v_arg_0, "retrievalUri")?));
    if (truthy(&(if ((strict_eq(&*v_parent, &V::Null)) || matches!(*v_parent, V::Undef)) { V::Undef } else { member_lit(&*v_parent, "canonical")? }))) {
        crate::rt::put_v(&mut *v_r_5, traced("toPointer_toPointer", &[v_location.clone()], p_toPointer_toPointer)?);
        if (kind_is(&*v_r_5, "error")) {
            return Ok(v_r_5.clone());
        } else {
            crate::rt::put_v(&mut *v_t_11, (p_Canonical_resolveUri(&[], &[member_lit(&*v_parent, "canonical")?, add(&crate::lit!("#"), &*v_r_5)?])?));
        }
    } else {
        if (truthy(&*v_retrievalUri)) {
            crate::rt::put_v(&mut *v_r_7, traced("toPointer_toPointer", &[v_location.clone()], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_7, "error")) {
                return Ok(v_r_7.clone());
            } else {
                crate::rt::put_v(&mut *v_t_10, (p_Canonical_resolveUri(&[], &[v_retrievalUri.clone(), add(&crate::lit!("#"), &*v_r_7)?])?));
            }
        } else {
            crate::rt::put_v(&mut *v_r_9, traced("toPointer_toPointer", &[v_location.clone()], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_9, "error")) {
                return Ok(v_r_9.clone());
            } else {
                crate::rt::put_v(&mut *v_t_10, add(&crate::lit!("#"), &*v_r_9)?);
            }
        }
        crate::rt::put_v(&mut *v_t_11, v_t_10.clone());
    }
    return Ok(v_t_11.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// areSameBase (packages/ui-schema/src/SchemaResource/Canonical.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/Canonical.ts:68#areSameBase
pub fn p_Canonical_areSameBase(bound: &[V], args: &[V]) -> R {
    let v_branchUri = args.get(0).unwrap_or(&V::Undef);
    let v_testUri = args.get(1).unwrap_or(&V::Undef);
    let mut v_currentRoot = crate::rt::Lv::of((traced("Canonical_getBaseUrl", &[(*v_branchUri).clone()], p_Canonical_getBaseUrl)?));
    let mut v_nextRoot = crate::rt::Lv::of((traced("Canonical_getBaseUrl", &[(*v_testUri).clone()], p_Canonical_getBaseUrl)?));
    return Ok((match (&*v_currentRoot, &*v_nextRoot,) { (V::Str(scalar_0), V::Str(scalar_1),) => V::Bool((scalar_0 == scalar_1)), _ => V::Bool(strict_eq(&*v_currentRoot, &*v_nextRoot)) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ignoreTypesDefault (made once)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaTypeIsDistinct/schemaTypeIsDistinct.ts:43#ignoreTypesDefault (made once)
pub fn p_schemaTypeIsDistinct_ignoreTypesDefault_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("schemaTypeIsDistinct_ignoreTypesDefault_value"))?) {
        return Ok(property(&v_app, &crate::lit!("schemaTypeIsDistinct_ignoreTypesDefault_value"))?);
    } else {
        crate::rt::put_v(&mut *v_port_1, adapters::port("js.new.Set", &[arr(vec![crate::lit!("null")])], "")?);
        let _ = put(&v_app, &crate::lit!("schemaTypeIsDistinct_ignoreTypesDefault_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("schemaTypeIsDistinct_ignoreTypesDefault_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of schemaTypeToDistinct_schemaTypeToDistinct_lambda_9 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_schemaTypeToDistinct_schemaTypeToDistinct_lambda_9(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_schemaTypeToDistinct_schemaTypeToDistinct_lambda_9(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_c: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_v: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_noInputTypes = V::Undef;
    let v_noInputTypes: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_noInputTypes) };
    let mut v_port_2 = crate::rt::Lv::undef();
    if (truthy(&(method_call(&v_noInputTypes, &crate::lit!("includes"), &[v_v.clone()], false, false, "noInputTypes.includes")?))) {
        return Ok(v_c.clone());
    } else {
        crate::rt::put_v(&mut *v_port_2, adapters::lib_method("immutable.push", &[v_c.clone(), v_v.clone()], "c.push")?);
        return Ok(v_c.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// schemaTypeToDistinct_schemaTypeToDistinct_lambda_9 (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaTypeToDistinct/schemaTypeToDistinct.ts:62#schemaTypeToDistinct_schemaTypeToDistinct_lambda_9
pub fn p_schemaTypeToDistinct_schemaTypeToDistinct_lambda_9(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_c: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_v: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_noInputTypes = V::Undef;
    let v_noInputTypes: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_noInputTypes) };
    let mut v_port_2 = crate::rt::Lv::undef();
    if (truthy(&(method_call(&v_noInputTypes, &crate::lit!("includes"), &[v_v.clone()], false, false, "noInputTypes.includes")?))) {
        return Ok(v_c.clone());
    } else {
        crate::rt::put_v(&mut *v_port_2, adapters::lib_method("immutable.push", &[v_c.clone(), v_v.clone()], "c.push")?);
        return Ok(v_c.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of makeTranslator_makeTranslator_lambda_10 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_makeTranslator_makeTranslator_lambda_10(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_makeTranslator_makeTranslator_lambda_10(bound, a_0, a_1, a_2)); }
    let v_text: &V = a_0;
    let mut v_context = if bound.is_empty() { a_1.clone() } else { a_1.clone() };
    let mut t_schema: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_schema = crate::rt::Lv::undef();
    let mut ao_h_locale = V::Undef;
    let v_locale: &V = bound_lent(bound, 0, &mut ao_h_locale);
    let mut ao_h_dictionary = V::Undef;
    let v_dictionary: &V = bound_lent(bound, 1, &mut ao_h_dictionary);
    let mut v_translation = crate::rt::Lv::undef();
    if matches!(v_context, V::Undef) {
        crate::rt::put_v(&mut v_context, (adapters::port("immutable.Map", &[], "Map")?));
    }
    if (t_schema.is_none() && matches!(*g_schema, V::Undef)) {
        { let x = V::Undef; match R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(&x) { Some(r) => { t_schema = Some(r); } None => { t_schema = None; *g_schema = x; } } }
    }
    let mut v_schemaT = crate::rt::Lv::of((traced("TranslatorRelative_getSchemaTranslationRelative", &[(match &t_schema { Some(r) => r.to_v(), None => g_schema.clone() }), v_context.clone(), v_locale.clone()], p_TranslatorRelative_getSchemaTranslationRelative)?));
    if (truthy(&not(&is_undefined(&*v_schemaT))) && (!strict_eq(&*v_schemaT, &V::Null))) {
        return Ok(v_schemaT.clone());
    } else if !(type_is(&v_text, "string")) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_translation, (adapters::lib_method("immutable.getIn", &[v_dictionary.clone(), split(&v_text, &crate::lit!("\\."))?], "dictionary.getIn")?));
        if (type_is(&*v_translation, "function")) {
            return Ok((call_text(&*v_translation, &[v_context.clone(), v_locale.clone()], "translation")?));
        } else {
            return Ok(v_translation.clone());
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// makeTranslator_makeTranslator_lambda_10 (packages/ui-schema/src/Translator/makeTranslator.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Translator/makeTranslator.ts:22#makeTranslator_makeTranslator_lambda_10
pub fn p_makeTranslator_makeTranslator_lambda_10(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_makeTranslator_makeTranslator_lambda_10(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_text: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_context = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { arg(args, 2) };
    let mut ao_h_locale = V::Undef;
    let v_locale: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_locale) };
    let mut ao_h_dictionary = V::Undef;
    let v_dictionary: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_dictionary) };
    let mut v_translation = crate::rt::Lv::undef();
    if matches!(v_context, V::Undef) {
        crate::rt::put_v(&mut v_context, (adapters::port("immutable.Map", &[], "Map")?));
    }
    if matches!(v_schema, V::Undef) {
        crate::rt::put_v(&mut v_schema, V::Undef);
    }
    let mut v_schemaT = crate::rt::Lv::of((traced("TranslatorRelative_getSchemaTranslationRelative", &[v_schema.clone(), v_context.clone(), v_locale.clone()], p_TranslatorRelative_getSchemaTranslationRelative)?));
    if (truthy(&not(&is_undefined(&*v_schemaT))) && (!strict_eq(&*v_schemaT, &V::Null))) {
        return Ok(v_schemaT.clone());
    } else if !(type_is(&v_text, "string")) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_translation, (adapters::lib_method("immutable.getIn", &[v_dictionary.clone(), split(&v_text, &crate::lit!("\\."))?], "dictionary.getIn")?));
        if (type_is(&*v_translation, "function")) {
            return Ok((call_text(&*v_translation, &[v_context.clone(), v_locale.clone()], "translation")?));
        } else {
            return Ok(v_translation.clone());
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of beautify_textTransform (&V, bool) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_beautify_textTransform(bound: &[V], a_0: &V, a_1: bool) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_beautify_textTransform(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), V::Bool(a_1)];
    let args: &[V] = &ao_typed_args;
    let v_name = args.get(0).unwrap_or(&V::Undef);
    let v_tt = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_lastIndex = crate::rt::Lv::undef();
    if (strict_eq(v_tt, &crate::lit!("ol"))) {
        if (type_is(v_name, "number")) {
            return Ok(add(&add(v_name, &n(1.0_f64))?, &crate::lit!("."))?);
        }
    } else if (strict_eq(v_tt, &crate::lit!("upper"))) {
        if (type_is(v_name, "string")) {
            return Ok(upper(v_name)?);
        }
    } else if (strict_eq(v_tt, &crate::lit!("lower"))) {
        if (type_is(v_name, "string")) {
            return Ok(lower(v_name)?);
        }
    } else if (strict_eq(v_tt, &crate::lit!("upper-beauty"))) {
        if (type_is(v_name, "string")) {
            return Ok(upper(&(p_beautify_beauty(&[], &[(*v_name).clone(), V::Undef])?))?);
        }
    } else if (strict_eq(v_tt, &crate::lit!("lower-beauty"))) {
        if (type_is(v_name, "string")) {
            return Ok(lower(&(p_beautify_beauty(&[], &[(*v_name).clone(), V::Undef])?))?);
        }
    } else if (strict_eq(v_tt, &crate::lit!("beauty-text"))) {
        crate::rt::put_v(&mut *v_t_5, V::Bool(type_is(v_name, "string")));
        if truthy(&*v_t_5) {
            crate::rt::put_v(&mut *v_t_5, (adapters::port("js.isNaN", &[(adapters::port("js.Number", &[(*v_name).clone()], "Number")?)], "isNaN")?));
        }
        if (truthy(&*v_t_5)) {
            return Ok((p_beautify_beauty(&[], &[(*v_name).clone(), V::Undef])?));
        }
    } else if (strict_eq(v_tt, &crate::lit!("beauty-igno-lead"))) {
        if (type_is(v_name, "string")) {
            crate::rt::put_v(&mut *v_lastIndex, n(0.0_f64));
            while (true) {
                if (strict_eq(&(adapters::port("js.exec", &[(adapters::port("js.new.RegExp", &[(adapters::port("js.new.RegExp", &[crate::lit!("[.\\-_]"), crate::lit!("g")], "")?)], "")?), member(v_name, &*v_lastIndex)?], "")?), &V::Null)) {
                } else {
                    *v_lastIndex = increment(&to_numeric(&*v_lastIndex)?)?;
                    if truthy(&not(&compare("lt", &*v_lastIndex, &member_lit(v_name, "length")?)?)) {
                    } else {
                        continue;
                    }
                }
                break;
            }
            return Ok(add(&(method_call(v_name, &crate::lit!("slice"), &[n(0.0_f64), v_lastIndex.clone()], false, false, "name.slice")?), &(p_beautify_beauty(&[], &[(method_call(v_name, &crate::lit!("slice"), &[v_lastIndex.clone()], false, false, "name.slice")?), V::Undef])?))?);
        }
    }
    return Ok((*v_name).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// textTransform (packages/ui-schema/src/Utils/beautify/beautify.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/beautify/beautify.ts:3#textTransform
pub fn p_beautify_textTransform(bound: &[V], args: &[V]) -> R {
    let v_name = args.get(0).unwrap_or(&V::Undef);
    let v_tt = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_lastIndex = crate::rt::Lv::undef();
    if (strict_eq(v_tt, &crate::lit!("ol"))) {
        if (type_is(v_name, "number")) {
            return Ok(add(&add(v_name, &n(1.0_f64))?, &crate::lit!("."))?);
        }
    } else if (strict_eq(v_tt, &crate::lit!("upper"))) {
        if (type_is(v_name, "string")) {
            return Ok(upper(v_name)?);
        }
    } else if (strict_eq(v_tt, &crate::lit!("lower"))) {
        if (type_is(v_name, "string")) {
            return Ok(lower(v_name)?);
        }
    } else if (strict_eq(v_tt, &crate::lit!("upper-beauty"))) {
        if (type_is(v_name, "string")) {
            return Ok(upper(&(p_beautify_beauty(&[], &[(*v_name).clone(), V::Undef])?))?);
        }
    } else if (strict_eq(v_tt, &crate::lit!("lower-beauty"))) {
        if (type_is(v_name, "string")) {
            return Ok(lower(&(p_beautify_beauty(&[], &[(*v_name).clone(), V::Undef])?))?);
        }
    } else if (strict_eq(v_tt, &crate::lit!("beauty-text"))) {
        crate::rt::put_v(&mut *v_t_5, V::Bool(type_is(v_name, "string")));
        if truthy(&*v_t_5) {
            crate::rt::put_v(&mut *v_t_5, (adapters::port("js.isNaN", &[(adapters::port("js.Number", &[(*v_name).clone()], "Number")?)], "isNaN")?));
        }
        if (truthy(&*v_t_5)) {
            return Ok((p_beautify_beauty(&[], &[(*v_name).clone(), V::Undef])?));
        }
    } else if (strict_eq(v_tt, &crate::lit!("beauty-igno-lead"))) {
        if (type_is(v_name, "string")) {
            crate::rt::put_v(&mut *v_lastIndex, n(0.0_f64));
            while (true) {
                if (strict_eq(&(adapters::port("js.exec", &[(adapters::port("js.new.RegExp", &[(adapters::port("js.new.RegExp", &[crate::lit!("[.\\-_]"), crate::lit!("g")], "")?)], "")?), member(v_name, &*v_lastIndex)?], "")?), &V::Null)) {
                } else {
                    *v_lastIndex = increment(&to_numeric(&*v_lastIndex)?)?;
                    if truthy(&not(&compare("lt", &*v_lastIndex, &member_lit(v_name, "length")?)?)) {
                    } else {
                        continue;
                    }
                }
                break;
            }
            return Ok(add(&(method_call(v_name, &crate::lit!("slice"), &[n(0.0_f64), v_lastIndex.clone()], false, false, "name.slice")?), &(p_beautify_beauty(&[], &[(method_call(v_name, &crate::lit!("slice"), &[v_lastIndex.clone()], false, false, "name.slice")?), V::Undef])?))?);
        }
    }
    return Ok((*v_name).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of beautify_beauty (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_beautify_beauty(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_beautify_beauty(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_name = args.get(0).unwrap_or(&V::Undef);
    let v_beautified = args.get(1).unwrap_or(&V::Undef);
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_tmp = crate::rt::Lv::undef();
    let mut v_beauty = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    if !(type_is(v_name, "string")) {
        return Ok((*v_name).clone());
    } else {
        if ((strict_eq(v_beautified, &V::Null)) || truthy(&is_undefined(v_beautified))) {
            crate::rt::put_v(&mut *v_opt_2, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_2, (method_call(v_beautified, &crate::lit!("get"), &[(*v_name).clone()], true, false, "beautified?.get")?));
        }
        crate::rt::put_v(&mut *v_tmp, v_opt_2.clone());
        if truthy(&not(&is_undefined(&*v_tmp))) {
            return Ok(v_tmp.clone());
        } else {
            crate::rt::put_v(&mut *v_beauty, string_join(&(method_call(&split(&regex_replace(v_name, &crate::lit!("[_.\\-\\s]+"), &crate::lit!(" "))?, &crate::lit!(" "))?, &crate::lit!("map"), &[proc_value(p_beautify_beauty_lambda_29, vec![], "")], false, false, "")?), &crate::lit!(" "))?);
            if (truthy(v_beautified)) {
                crate::rt::put_v(&mut *v_called_4, method_call(v_beautified, &crate::lit!("set"), &[(*v_name).clone(), v_beauty.clone()], false, false, "beautified.set")?);
            }
            return Ok(v_beauty.clone());
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// beauty (packages/ui-schema/src/Utils/beautify/beautify.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/beautify/beautify.ts:40#beauty
pub fn p_beautify_beauty(bound: &[V], args: &[V]) -> R {
    let v_name = args.get(0).unwrap_or(&V::Undef);
    let v_beautified = args.get(1).unwrap_or(&V::Undef);
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_tmp = crate::rt::Lv::undef();
    let mut v_beauty = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    if !(type_is(v_name, "string")) {
        return Ok((*v_name).clone());
    } else {
        if ((strict_eq(v_beautified, &V::Null)) || truthy(&is_undefined(v_beautified))) {
            crate::rt::put_v(&mut *v_opt_2, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_2, (method_call(v_beautified, &crate::lit!("get"), &[(*v_name).clone()], true, false, "beautified?.get")?));
        }
        crate::rt::put_v(&mut *v_tmp, v_opt_2.clone());
        if truthy(&not(&is_undefined(&*v_tmp))) {
            return Ok(v_tmp.clone());
        } else {
            crate::rt::put_v(&mut *v_beauty, string_join(&(method_call(&split(&regex_replace(v_name, &crate::lit!("[_.\\-\\s]+"), &crate::lit!(" "))?, &crate::lit!(" "))?, &crate::lit!("map"), &[proc_value(p_beautify_beauty_lambda_29, vec![], "")], false, false, "")?), &crate::lit!(" "))?);
            if (truthy(v_beautified)) {
                crate::rt::put_v(&mut *v_called_4, method_call(v_beautified, &crate::lit!("set"), &[(*v_name).clone(), v_beauty.clone()], false, false, "beautified.set")?);
            }
            return Ok(v_beauty.clone());
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of isImmutableDeep_isImmutableDeep_lambda_11 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_isImmutableDeep_isImmutableDeep_lambda_11(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_isImmutableDeep_isImmutableDeep_lambda_11(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_1) };
    let mut v_r_1 = crate::rt::Lv::of(traced("isImmutableDeep_isImmutableDeep", &[v_e.clone(), member_lit(&v_scope_1, "curr")?], p_isImmutableDeep_isImmutableDeep)?);
    let _ = put(&v_scope_1, &crate::lit!("curr"), v_r_1.clone()).map(|_| V::Null)?;
    return Ok(property(&v_scope_1, &crate::lit!("curr"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// isImmutableDeep_isImmutableDeep_lambda_11 (packages/ui-schema/src/Utils/isImmutableDeep/isImmutableDeep.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isImmutableDeep/isImmutableDeep.ts:13#isImmutableDeep_isImmutableDeep_lambda_11
pub fn p_isImmutableDeep_isImmutableDeep_lambda_11(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_1) };
    let mut v_r_1 = crate::rt::Lv::of(traced("isImmutableDeep_isImmutableDeep", &[v_e.clone(), member_lit(&v_scope_1, "curr")?], p_isImmutableDeep_isImmutableDeep)?);
    let _ = put(&v_scope_1, &crate::lit!("curr"), v_r_1.clone()).map(|_| V::Null)?;
    return Ok(property(&v_scope_1, &crate::lit!("curr"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of isImmutableDeep_isImmutableDeep_lambda_12 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_isImmutableDeep_isImmutableDeep_lambda_12(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_isImmutableDeep_isImmutableDeep_lambda_12(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_1) };
    let mut v_r_1 = crate::rt::Lv::of(traced("isImmutableDeep_isImmutableDeep", &[v_e.clone(), member_lit(&v_scope_1, "curr")?], p_isImmutableDeep_isImmutableDeep)?);
    let _ = put(&v_scope_1, &crate::lit!("curr"), v_r_1.clone()).map(|_| V::Null)?;
    return Ok(property(&v_scope_1, &crate::lit!("curr"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// isImmutableDeep_isImmutableDeep_lambda_12 (packages/ui-schema/src/Utils/isImmutableDeep/isImmutableDeep.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isImmutableDeep/isImmutableDeep.ts:15#isImmutableDeep_isImmutableDeep_lambda_12
pub fn p_isImmutableDeep_isImmutableDeep_lambda_12(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_1) };
    let mut v_r_1 = crate::rt::Lv::of(traced("isImmutableDeep_isImmutableDeep", &[v_e.clone(), member_lit(&v_scope_1, "curr")?], p_isImmutableDeep_isImmutableDeep)?);
    let _ = put(&v_scope_1, &crate::lit!("curr"), v_r_1.clone()).map(|_| V::Null)?;
    return Ok(property(&v_scope_1, &crate::lit!("curr"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of isImmutableDeep_isImmutableDeep_lambda_13 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_isImmutableDeep_isImmutableDeep_lambda_13(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_isImmutableDeep_isImmutableDeep_lambda_13(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_1) };
    let mut v_r_1 = crate::rt::Lv::of(traced("isImmutableDeep_isImmutableDeep", &[v_e.clone(), member_lit(&v_scope_1, "curr")?], p_isImmutableDeep_isImmutableDeep)?);
    let _ = put(&v_scope_1, &crate::lit!("curr"), v_r_1.clone()).map(|_| V::Null)?;
    return Ok(property(&v_scope_1, &crate::lit!("curr"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// isImmutableDeep_isImmutableDeep_lambda_13 (packages/ui-schema/src/Utils/isImmutableDeep/isImmutableDeep.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isImmutableDeep/isImmutableDeep.ts:17#isImmutableDeep_isImmutableDeep_lambda_13
pub fn p_isImmutableDeep_isImmutableDeep_lambda_13(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_1) };
    let mut v_r_1 = crate::rt::Lv::of(traced("isImmutableDeep_isImmutableDeep", &[v_e.clone(), member_lit(&v_scope_1, "curr")?], p_isImmutableDeep_isImmutableDeep)?);
    let _ = put(&v_scope_1, &crate::lit!("curr"), v_r_1.clone()).map(|_| V::Null)?;
    return Ok(property(&v_scope_1, &crate::lit!("curr"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of mergeSchema_mergeSchema_lambda_14 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_mergeSchema_mergeSchema_lambda_14(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_mergeSchema_mergeSchema_lambda_14(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_properties: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_bSchema = V::Undef;
    let v_bSchema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_bSchema) };
    let mut v_aProperties = crate::rt::Lv::undef();
    let mut v_opt_6 = crate::rt::Lv::undef();
    let mut v_bProperties = crate::rt::Lv::of((adapters::im_get_slot(&v_bSchema, crate::slot!("properties"), &crate::lit!("properties"), "bSchema.get")?));
    let mut v_t_4 = crate::rt::Lv::of(not(&V::Bool(truthy(&(adapters::is_map_of(&v_properties)?)))));
    if truthy(&not(&*v_t_4)) {
        crate::rt::put_v(&mut *v_t_4, not(&V::Bool(truthy(&(adapters::is_map_of(&*v_bProperties)?)))));
    }
    if (truthy(&*v_t_4)) {
        return Ok(v_properties.clone());
    } else {
        crate::rt::put_v(&mut *v_aProperties, v_properties.clone());
        if ((strict_eq(&*v_bProperties, &V::Null)) || matches!(*v_bProperties, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_6, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_6, (adapters::lib_method("immutable.map", &[v_bProperties.clone(), proc_value(p_mergeSchema_mergeSchema_lambda_14_lambda_30, vec![v_aProperties.clone()], "")], "bProperties?.map")?));
        }
        return Ok((adapters::lib_method("immutable.merge", &[v_aProperties.clone(), v_opt_6.clone()], "aProperties.merge")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// mergeSchema_mergeSchema_lambda_14 (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/mergeSchema/mergeSchema.ts:13#mergeSchema_mergeSchema_lambda_14
pub fn p_mergeSchema_mergeSchema_lambda_14(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_properties: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_bSchema = V::Undef;
    let v_bSchema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_bSchema) };
    let mut v_aProperties = crate::rt::Lv::undef();
    let mut v_opt_6 = crate::rt::Lv::undef();
    let mut v_bProperties = crate::rt::Lv::of((adapters::im_get_slot(&v_bSchema, crate::slot!("properties"), &crate::lit!("properties"), "bSchema.get")?));
    let mut v_t_4 = crate::rt::Lv::of(not(&V::Bool(truthy(&(adapters::is_map_of(&v_properties)?)))));
    if truthy(&not(&*v_t_4)) {
        crate::rt::put_v(&mut *v_t_4, not(&V::Bool(truthy(&(adapters::is_map_of(&*v_bProperties)?)))));
    }
    if (truthy(&*v_t_4)) {
        return Ok(v_properties.clone());
    } else {
        crate::rt::put_v(&mut *v_aProperties, v_properties.clone());
        if ((strict_eq(&*v_bProperties, &V::Null)) || matches!(*v_bProperties, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_6, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_6, (adapters::lib_method("immutable.map", &[v_bProperties.clone(), proc_value(p_mergeSchema_mergeSchema_lambda_14_lambda_30, vec![v_aProperties.clone()], "")], "bProperties?.map")?));
        }
        return Ok((adapters::lib_method("immutable.merge", &[v_aProperties.clone(), v_opt_6.clone()], "aProperties.merge")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// mergeListUnique (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/mergeSchema/mergeSchema.ts:70#mergeListUnique
pub fn p_mergeSchema_mergeListUnique(bound: &[V], args: &[V]) -> R {
    let v_a = args.get(0).unwrap_or(&V::Undef);
    let v_b = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_3 = crate::rt::Lv::of(not(&V::Bool(truthy(&(adapters::is_list_of(&(*v_a))?)))));
    if truthy(&not(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, not(&V::Bool(truthy(&(adapters::is_list_of(&(*v_b))?)))));
    }
    if (truthy(&*v_t_3)) {
        return Ok((*v_b).clone());
    } else {
        return Ok((adapters::lib_method("immutable.toList", &[(adapters::lib_method("immutable.toSet", &[(adapters::lib_method("immutable.concat", &[(*v_a).clone(), (*v_b).clone()], "a.concat")?)], "")?)], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of sortScalarList_sortScalarList_lambda_15 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_sortScalarList_sortScalarList_lambda_15(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_sortScalarList_sortScalarList_lambda_15(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), a_1.clone()];
    let args: &[V] = &ao_typed_args;
    let v_a = args.get(0).unwrap_or(&V::Undef);
    let mut v_b = arg(args, 1);
    let mut v_t_2 = crate::rt::Lv::undef();
    if matches!(v_b, V::Undef) {
        crate::rt::put_v(&mut v_b, crate::lit!(""));
    }
    if (type_is(v_a, "string")) {
        crate::rt::put_v(&mut *v_t_2, (method_call(v_a, &crate::lit!("localeCompare"), &[v_b.clone()], false, false, "a.localeCompare")?));
    } else {
        crate::rt::put_v(&mut *v_t_2, (if (type_is(v_a, "number")) { (if truthy(&(match (v_a, &v_b,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) > (*scalar_1))), _ => compare("gt", v_a, &v_b)? })) { n(1.0_f64) } else { (if truthy(&(match (v_a, &v_b,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", v_a, &v_b)? })) { n(-1.0_f64) } else { n(0.0_f64) }) }) } else { n(1.0_f64) }));
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// sortScalarList_sortScalarList_lambda_15 (packages/ui-schema/src/Utils/sortScalarList/sortScalarList.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/sortScalarList/sortScalarList.ts:5#sortScalarList_sortScalarList_lambda_15
pub fn p_sortScalarList_sortScalarList_lambda_15(bound: &[V], args: &[V]) -> R {
    let v_a = args.get(0).unwrap_or(&V::Undef);
    let mut v_b = arg(args, 1);
    let mut v_t_2 = crate::rt::Lv::undef();
    if matches!(v_b, V::Undef) {
        crate::rt::put_v(&mut v_b, crate::lit!(""));
    }
    if (type_is(v_a, "string")) {
        crate::rt::put_v(&mut *v_t_2, (method_call(v_a, &crate::lit!("localeCompare"), &[v_b.clone()], false, false, "a.localeCompare")?));
    } else {
        crate::rt::put_v(&mut *v_t_2, (if (type_is(v_a, "number")) { (if truthy(&(match (v_a, &v_b,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) > (*scalar_1))), _ => compare("gt", v_a, &v_b)? })) { n(1.0_f64) } else { (if truthy(&(match (v_a, &v_b,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", v_a, &v_b)? })) { n(-1.0_f64) } else { n(0.0_f64) }) }) } else { n(1.0_f64) }));
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of walkBranch_addBranch (&V, &V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_walkBranch_addBranch(bound: &[V], a_0: &V, a_1: &V, a_2: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_walkBranch_addBranch(bound, a_0, a_1, a_2)); }
    let ao_typed_args = [a_0.clone(), a_1.clone(), a_2.clone()];
    let args: &[V] = &ao_typed_args;
    let v_ancestor = args.get(0).unwrap_or(&V::Undef);
    let v_nestedKey = args.get(1).unwrap_or(&V::Undef);
    let v_instanceLocation = args.get(2).unwrap_or(&V::Undef);
    let mut v_childBranch = crate::rt::Lv::of((p_walkBranch_makeBranch(&[], &[(*v_ancestor).clone(), (*v_nestedKey).clone(), (*v_instanceLocation).clone()])?));
    let mut v_was_2 = crate::rt::Lv::of(member_lit(v_ancestor, "children")?);
    if !(truthy(&*v_was_2)) {
        crate::rt::put_v(&mut *v_was_2, (adapters::port("js.new.Map", &[], "")?));
        let _ = put(v_ancestor, &crate::lit!("children"), v_was_2.clone()).map(|_| V::Null)?;
    }
    let mut v_port_4 = crate::rt::Lv::of(adapters::lib_method("immutable.set", &[member_lit(v_ancestor, "children")?, (*v_nestedKey).clone(), v_childBranch.clone()], "ancestor.children.set")?);
    return Ok(v_childBranch.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// addBranch (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:28#addBranch
pub fn p_walkBranch_addBranch(bound: &[V], args: &[V]) -> R {
    let v_ancestor = args.get(0).unwrap_or(&V::Undef);
    let v_nestedKey = args.get(1).unwrap_or(&V::Undef);
    let v_instanceLocation = args.get(2).unwrap_or(&V::Undef);
    let mut v_childBranch = crate::rt::Lv::of((p_walkBranch_makeBranch(&[], &[(*v_ancestor).clone(), (*v_nestedKey).clone(), (*v_instanceLocation).clone()])?));
    let mut v_was_2 = crate::rt::Lv::of(member_lit(v_ancestor, "children")?);
    if !(truthy(&*v_was_2)) {
        crate::rt::put_v(&mut *v_was_2, (adapters::port("js.new.Map", &[], "")?));
        let _ = put(v_ancestor, &crate::lit!("children"), v_was_2.clone()).map(|_| V::Null)?;
    }
    let mut v_port_4 = crate::rt::Lv::of(adapters::lib_method("immutable.set", &[member_lit(v_ancestor, "children")?, (*v_nestedKey).clone(), v_childBranch.clone()], "ancestor.children.set")?);
    return Ok(v_childBranch.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of walkBranch_addSchemaBranch (&V, &V, &V, &V, &V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_walkBranch_addSchemaBranch(bound: &[V], a_0: &V, a_1: &V, a_2: &V, a_3: &V, a_4: &V, a_5: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_walkBranch_addSchemaBranch(bound, a_0, a_1, a_2, a_3, a_4, a_5)); }
    let ao_typed_args = [a_0.clone(), a_1.clone(), a_2.clone(), a_3.clone(), a_4.clone(), a_5.clone()];
    let args: &[V] = &ao_typed_args;
    let v_ancestor = args.get(0).unwrap_or(&V::Undef);
    let v_ancestorCanonical = args.get(1).unwrap_or(&V::Undef);
    let v_nestedKey = args.get(2).unwrap_or(&V::Undef);
    let v_instanceLocation = args.get(3).unwrap_or(&V::Undef);
    let v_schema = args.get(4).unwrap_or(&V::Undef);
    let v_context = args.get(5).unwrap_or(&V::Undef);
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_port_4 = crate::rt::Lv::undef();
    let mut v_childBranch = crate::rt::Lv::of((p_walkBranch_makeBranch(&[], &[(*v_ancestor).clone(), (*v_nestedKey).clone(), (*v_instanceLocation).clone()])?));
    let _ = put(&*v_childBranch, &crate::lit!("type"), crate::lit!("schema")).map(|_| V::Null)?;
    let _ = put(&*v_childBranch, &crate::lit!("value"), proc_value(p_walkBranch_addSchemaBranch_lambda_31, vec![(*v_schema).clone()], "")).map(|_| V::Null)?;
    let mut v_r_2 = crate::rt::Lv::of(traced("Canonical_makeCanonical", &[obj_lit(vec![("schema", (*v_schema).clone()), ("location", arr(vec![(*v_nestedKey).clone()])), ("ancestorLocation", member_lit(v_ancestor, "location")?), ("ancestorCanonical", (*v_ancestorCanonical).clone()), ("retrievalUri", (if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) { V::Undef } else { member_lit(v_context, "retrievalUri")? }))])], p_Canonical_makeCanonical)?);
    if (kind_is(&*v_r_2, "error")) {
        return Ok(v_r_2.clone());
    } else {
        let _ = put(&*v_childBranch, &crate::lit!("canonical"), v_r_2.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_port_3, adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("$schema"), (if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) { V::Undef } else { member_lit(v_context, "dialect")? })], "schema.get")?);
        let _ = put(&*v_childBranch, &crate::lit!("dialect"), v_port_3.clone()).map(|_| V::Null)?;
        if (truthy(&member_lit(&member_lit(&*v_childBranch, "canonical")?, "isRoot")?)) {
            let _ = put(&*v_childBranch, &crate::lit!("location"), arr(vec![])).map(|_| V::Null)?;
        }
        crate::rt::put_v(&mut *v_port_4, adapters::lib_method("immutable.set", &[member_lit(v_ancestor, "children")?, (*v_nestedKey).clone(), v_childBranch.clone()], "")?);
        return Ok(v_childBranch.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// addSchemaBranch (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:39#addSchemaBranch
pub fn p_walkBranch_addSchemaBranch(bound: &[V], args: &[V]) -> R {
    let v_ancestor = args.get(0).unwrap_or(&V::Undef);
    let v_ancestorCanonical = args.get(1).unwrap_or(&V::Undef);
    let v_nestedKey = args.get(2).unwrap_or(&V::Undef);
    let v_instanceLocation = args.get(3).unwrap_or(&V::Undef);
    let v_schema = args.get(4).unwrap_or(&V::Undef);
    let v_context = args.get(5).unwrap_or(&V::Undef);
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_port_4 = crate::rt::Lv::undef();
    let mut v_childBranch = crate::rt::Lv::of((p_walkBranch_makeBranch(&[], &[(*v_ancestor).clone(), (*v_nestedKey).clone(), (*v_instanceLocation).clone()])?));
    let _ = put(&*v_childBranch, &crate::lit!("type"), crate::lit!("schema")).map(|_| V::Null)?;
    let _ = put(&*v_childBranch, &crate::lit!("value"), proc_value(p_walkBranch_addSchemaBranch_lambda_31, vec![(*v_schema).clone()], "")).map(|_| V::Null)?;
    let mut v_r_2 = crate::rt::Lv::of(traced("Canonical_makeCanonical", &[obj_lit(vec![("schema", (*v_schema).clone()), ("location", arr(vec![(*v_nestedKey).clone()])), ("ancestorLocation", member_lit(v_ancestor, "location")?), ("ancestorCanonical", (*v_ancestorCanonical).clone()), ("retrievalUri", (if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) { V::Undef } else { member_lit(v_context, "retrievalUri")? }))])], p_Canonical_makeCanonical)?);
    if (kind_is(&*v_r_2, "error")) {
        return Ok(v_r_2.clone());
    } else {
        let _ = put(&*v_childBranch, &crate::lit!("canonical"), v_r_2.clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_port_3, adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("$schema"), (if ((strict_eq(v_context, &V::Null)) || truthy(&is_undefined(v_context))) { V::Undef } else { member_lit(v_context, "dialect")? })], "schema.get")?);
        let _ = put(&*v_childBranch, &crate::lit!("dialect"), v_port_3.clone()).map(|_| V::Null)?;
        if (truthy(&member_lit(&member_lit(&*v_childBranch, "canonical")?, "isRoot")?)) {
            let _ = put(&*v_childBranch, &crate::lit!("location"), arr(vec![])).map(|_| V::Null)?;
        }
        crate::rt::put_v(&mut *v_port_4, adapters::lib_method("immutable.set", &[member_lit(v_ancestor, "children")?, (*v_nestedKey).clone(), v_childBranch.clone()], "")?);
        return Ok(v_childBranch.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of walkBranch_walkBranch_lambda_16 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_walkBranch_walkBranch_lambda_16(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_walkBranch_walkBranch_lambda_16(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    let mut ao_h_canonicalRef = V::Undef;
    let v_canonicalRef: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_canonicalRef) };
    return Ok((adapters::lib_method("immutable.set", &[v_schema.clone(), crate::lit!("$ref"), v_canonicalRef.clone()], "schema.set")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// walkBranch_walkBranch_lambda_16 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:140#walkBranch_walkBranch_lambda_16
pub fn p_walkBranch_walkBranch_lambda_16(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    let mut ao_h_canonicalRef = V::Undef;
    let v_canonicalRef: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_canonicalRef) };
    return Ok((adapters::lib_method("immutable.set", &[v_schema.clone(), crate::lit!("$ref"), v_canonicalRef.clone()], "schema.set")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of walkBranch_walkBranch_lambda_17 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_walkBranch_walkBranch_lambda_17(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_walkBranch_walkBranch_lambda_17(bound, a_0)); }
    let v_keyword: &V = a_0;
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = bound_lent(bound, 0, &mut ao_h_schema);
    let mut ao_h_branch = V::Undef;
    let v_branch: &V = bound_lent(bound, 1, &mut ao_h_branch);
    let mut t_context: Option<std::rc::Rc<R_SchemaResourceresourceFromSchema_Dialect>> = None;
    let mut g_context = crate::rt::Lv::undef();
    { let x = bound_arg(bound, 2); match R_SchemaResourceresourceFromSchema_Dialect::from_v(&x) { Some(r) => { t_context = Some(r); } None => { t_context = None; *g_context = x; } } }
    let mut ao_h_onSchema = V::Undef;
    let v_onSchema: &V = bound_lent(bound, 3, &mut ao_h_onSchema);
    let mut v_collectionBranch = crate::rt::Lv::undef();
    let mut v_was_3 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_done_11 = crate::rt::Lv::undef();
    let mut v_part_12 = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_nestedKey = crate::rt::Lv::undef();
    let mut v_part_14 = crate::rt::Lv::undef();
    let mut v_port_15 = crate::rt::Lv::undef();
    let mut v_nestedSchema = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_r_17 = crate::rt::Lv::undef();
    let mut v_called_18 = crate::rt::Lv::undef();
    if (truthy(&(adapters::im_get(&v_schema, &v_keyword, "schema.get")?))) {
        crate::rt::put_v(&mut *v_collectionBranch, (t_walkBranch_addBranch(&[], &v_branch, &v_keyword, &arr(vec![]))?));
        crate::rt::put_v(&mut *v_was_3, member_lit(&*v_collectionBranch, "children")?);
        if !(truthy(&*v_was_3)) {
            crate::rt::put_v(&mut *v_was_3, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(&*v_collectionBranch, &crate::lit!("children"), v_was_3.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_7 = adapters::for_of(&[(or_not_iterable(adapters::lib_method("immutable.entries", &[(adapters::im_get(&v_schema, &v_keyword, "schema.get")?)], ""))?)], "")?;
        while let Some(ao_x) = ao_it_port_7.next_value()? {
            crate::rt::put_v(&mut *v_port_10, adapters::loop_port("iterator", &[(ao_x)], "")?);
            crate::rt::put_v(&mut *v_done_11, V::Bool(false));
            crate::rt::put_v(&mut *v_part_12, V::Undef);
            if truthy(&not(&*v_done_11)) {
                crate::rt::put_v(&mut *v_port_13, adapters::loop_port("next", &[v_port_10.clone()], "")?);
                if truthy(&member_lit(&*v_port_13, "done")?) {
                    crate::rt::put_v(&mut *v_done_11, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_12, member_lit(&*v_port_13, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedKey, v_part_12.clone());
            crate::rt::put_v(&mut *v_part_14, V::Undef);
            if truthy(&not(&*v_done_11)) {
                crate::rt::put_v(&mut *v_port_15, adapters::loop_port("next", &[v_port_10.clone()], "")?);
                if truthy(&member_lit(&*v_port_15, "done")?) {
                    crate::rt::put_v(&mut *v_done_11, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_14, member_lit(&*v_port_15, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedSchema, v_part_14.clone());
            if truthy(&not(&*v_done_11)) {
                crate::rt::put_v(&mut *v_port_16, adapters::port("js.iteratorClose", &[v_port_10.clone()], "")?);
            }
            crate::rt::put_v(&mut *v_r_17, t_walkBranch_addSchemaBranch(&[], &*v_collectionBranch, &member_lit(&v_branch, "canonical")?, &*v_nestedKey, &arr(vec![]), &*v_nestedSchema, &(match &t_context { Some(r) => r.to_v(), None => g_context.clone() }))?);
            if (kind_is(&*v_r_17, "error")) {
            } else {
                crate::rt::put_v(&mut *v_called_18, call_text(&v_onSchema, &[(v_r_17.clone())], "onSchema")?);
                continue;
            }
            return Ok(v_r_17.clone());
            break;
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// walkBranch_walkBranch_lambda_17 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:222#walkBranch_walkBranch_lambda_17
pub fn p_walkBranch_walkBranch_lambda_17(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_walkBranch_walkBranch_lambda_17(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_keyword: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    let mut ao_h_branch = V::Undef;
    let v_branch: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_branch) };
    let mut ao_h_context = V::Undef;
    let v_context: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_context) };
    let mut ao_h_onSchema = V::Undef;
    let v_onSchema: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_onSchema) };
    let mut v_collectionBranch = crate::rt::Lv::undef();
    let mut v_was_3 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_done_11 = crate::rt::Lv::undef();
    let mut v_part_12 = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_nestedKey = crate::rt::Lv::undef();
    let mut v_part_14 = crate::rt::Lv::undef();
    let mut v_port_15 = crate::rt::Lv::undef();
    let mut v_nestedSchema = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_r_17 = crate::rt::Lv::undef();
    let mut v_called_18 = crate::rt::Lv::undef();
    if (truthy(&(adapters::im_get(&v_schema, &v_keyword, "schema.get")?))) {
        crate::rt::put_v(&mut *v_collectionBranch, (p_walkBranch_addBranch(&[], &[v_branch.clone(), v_keyword.clone(), arr(vec![])])?));
        crate::rt::put_v(&mut *v_was_3, member_lit(&*v_collectionBranch, "children")?);
        if !(truthy(&*v_was_3)) {
            crate::rt::put_v(&mut *v_was_3, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(&*v_collectionBranch, &crate::lit!("children"), v_was_3.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_7 = adapters::for_of(&[(or_not_iterable(adapters::lib_method("immutable.entries", &[(adapters::im_get(&v_schema, &v_keyword, "schema.get")?)], ""))?)], "")?;
        while let Some(ao_x) = ao_it_port_7.next_value()? {
            crate::rt::put_v(&mut *v_port_10, adapters::loop_port("iterator", &[(ao_x)], "")?);
            crate::rt::put_v(&mut *v_done_11, V::Bool(false));
            crate::rt::put_v(&mut *v_part_12, V::Undef);
            if truthy(&not(&*v_done_11)) {
                crate::rt::put_v(&mut *v_port_13, adapters::loop_port("next", &[v_port_10.clone()], "")?);
                if truthy(&member_lit(&*v_port_13, "done")?) {
                    crate::rt::put_v(&mut *v_done_11, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_12, member_lit(&*v_port_13, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedKey, v_part_12.clone());
            crate::rt::put_v(&mut *v_part_14, V::Undef);
            if truthy(&not(&*v_done_11)) {
                crate::rt::put_v(&mut *v_port_15, adapters::loop_port("next", &[v_port_10.clone()], "")?);
                if truthy(&member_lit(&*v_port_15, "done")?) {
                    crate::rt::put_v(&mut *v_done_11, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_14, member_lit(&*v_port_15, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedSchema, v_part_14.clone());
            if truthy(&not(&*v_done_11)) {
                crate::rt::put_v(&mut *v_port_16, adapters::port("js.iteratorClose", &[v_port_10.clone()], "")?);
            }
            crate::rt::put_v(&mut *v_r_17, p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member_lit(&v_branch, "canonical")?, v_nestedKey.clone(), arr(vec![]), v_nestedSchema.clone(), v_context.clone()])?);
            if (kind_is(&*v_r_17, "error")) {
            } else {
                crate::rt::put_v(&mut *v_called_18, call_text(&v_onSchema, &[(v_r_17.clone())], "onSchema")?);
                continue;
            }
            return Ok(v_r_17.clone());
            break;
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of walkBranch_walkBranch_lambda_18 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_walkBranch_walkBranch_lambda_18(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_walkBranch_walkBranch_lambda_18(bound, a_0)); }
    let v_keyword: &V = a_0;
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = bound_lent(bound, 0, &mut ao_h_schema);
    let mut ao_h_branch = V::Undef;
    let v_branch: &V = bound_lent(bound, 1, &mut ao_h_branch);
    let mut t_context: Option<std::rc::Rc<R_SchemaResourceresourceFromSchema_Dialect>> = None;
    let mut g_context = crate::rt::Lv::undef();
    { let x = bound_arg(bound, 2); match R_SchemaResourceresourceFromSchema_Dialect::from_v(&x) { Some(r) => { t_context = Some(r); } None => { t_context = None; *g_context = x; } } }
    let mut ao_h_onSchema = V::Undef;
    let v_onSchema: &V = bound_lent(bound, 3, &mut ao_h_onSchema);
    let mut v_was_2 = crate::rt::Lv::undef();
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_called_5 = crate::rt::Lv::undef();
    let mut v_keywordSchema = crate::rt::Lv::of((adapters::im_get(&v_schema, &v_keyword, "schema.get")?));
    if ((truthy(&*v_keywordSchema)) && (type_is(&*v_keywordSchema, "object"))) {
        crate::rt::put_v(&mut *v_was_2, member_lit(&v_branch, "children")?);
        if !(truthy(&*v_was_2)) {
            crate::rt::put_v(&mut *v_was_2, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(&v_branch, &crate::lit!("children"), v_was_2.clone()).map(|_| V::Null)?;
        }
        crate::rt::put_v(&mut *v_r_4, t_walkBranch_addSchemaBranch(&[], &v_branch, &member_lit(&v_branch, "canonical")?, &v_keyword, &arr(vec![]), &*v_keywordSchema, &(match &t_context { Some(r) => r.to_v(), None => g_context.clone() }))?);
        if (kind_is(&*v_r_4, "error")) {
            return Ok(v_r_4.clone());
        } else {
            crate::rt::put_v(&mut *v_called_5, call_text(&v_onSchema, &[(v_r_4.clone())], "onSchema")?);
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// walkBranch_walkBranch_lambda_18 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:247#walkBranch_walkBranch_lambda_18
pub fn p_walkBranch_walkBranch_lambda_18(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_walkBranch_walkBranch_lambda_18(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_keyword: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    let mut ao_h_branch = V::Undef;
    let v_branch: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_branch) };
    let mut ao_h_context = V::Undef;
    let v_context: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_context) };
    let mut ao_h_onSchema = V::Undef;
    let v_onSchema: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_onSchema) };
    let mut v_was_2 = crate::rt::Lv::undef();
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_called_5 = crate::rt::Lv::undef();
    let mut v_keywordSchema = crate::rt::Lv::of((adapters::im_get(&v_schema, &v_keyword, "schema.get")?));
    if ((truthy(&*v_keywordSchema)) && (type_is(&*v_keywordSchema, "object"))) {
        crate::rt::put_v(&mut *v_was_2, member_lit(&v_branch, "children")?);
        if !(truthy(&*v_was_2)) {
            crate::rt::put_v(&mut *v_was_2, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(&v_branch, &crate::lit!("children"), v_was_2.clone()).map(|_| V::Null)?;
        }
        crate::rt::put_v(&mut *v_r_4, p_walkBranch_addSchemaBranch(&[], &[v_branch.clone(), member_lit(&v_branch, "canonical")?, v_keyword.clone(), arr(vec![]), v_keywordSchema.clone(), v_context.clone()])?);
        if (kind_is(&*v_r_4, "error")) {
            return Ok(v_r_4.clone());
        } else {
            crate::rt::put_v(&mut *v_called_5, call_text(&v_onSchema, &[(v_r_4.clone())], "onSchema")?);
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of isEqualObjectContents_isEqualObjectContents_lambda_19 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_isEqualObjectContents_isEqualObjectContents_lambda_19(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_isEqualObjectContents_isEqualObjectContents_lambda_19(bound, a_0, a_1)); }
    let v_a: &V = a_0;
    let v_b: &V = a_1;
    return Ok(V::Bool(strict_eq(v_a, v_b)));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// isEqualObjectContents_isEqualObjectContents_lambda_19 (packages/ui-schema/src/Utils/isEqualObjectContents/isEqualObjectContents.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isEqualObjectContents/isEqualObjectContents.ts:7#isEqualObjectContents_isEqualObjectContents_lambda_19
pub fn p_isEqualObjectContents_isEqualObjectContents_lambda_19(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_isEqualObjectContents_isEqualObjectContents_lambda_19(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_a = args.get(0).unwrap_or(&V::Undef);
    let v_b = args.get(1).unwrap_or(&V::Undef);
    return Ok(V::Bool(strict_eq(v_a, v_b)));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of getFields_getFields_lambda_20 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_getFields_getFields_lambda_20(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_getFields_getFields_lambda_20(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    let mut ao_h_options = V::Undef;
    let v_options: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_options) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_scope_1) };
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_r_17 = crate::rt::Lv::undef();
    let mut v_port_22 = crate::rt::Lv::undef();
    let mut v_port_23 = crate::rt::Lv::undef();
    let mut v_r_26 = crate::rt::Lv::undef();
    let mut v_newSchema = crate::rt::Lv::of(v_schema.clone());
    let mut v_opt_1 = crate::rt::Lv::of(member_lit(&v_scope_1, "prefixItems")?);
    if (truthy(&(if ((strict_eq(&*v_opt_1, &V::Null)) || matches!(*v_opt_1, V::Undef)) { V::Undef } else { member_lit(&*v_opt_1, "size")? }))) {
        crate::rt::put_v(&mut *v_port_2, adapters::port("immutable.List", &[], "List")?);
        crate::rt::put_v(&mut *v_port_3, adapters::walk_direct("immutable.reduce", &member_lit(&v_scope_1, "prefixItems")?, p_getFields_getFields_lambda_20_lambda_32, &[v_options.clone()], &[v_port_2.clone()], "prefixItems.reduce")?);
        *v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("prefixItems"), v_port_3.clone()], "newSchema.set")?);
    } else {
        *v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("prefixItems")], "newSchema.delete")?);
    }
    if (truthy(&member_lit(&v_scope_1, "items")?)) {
        crate::rt::put_v(&mut *v_r_6, traced("getFields_resolveSchema", &[member_lit(&v_scope_1, "items")?, v_options.clone()], p_getFields_resolveSchema)?);
        if (kind_is(&*v_r_6, "error")) {
            return Ok(v_r_6.clone());
        } else {
            *v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("items"), v_r_6.clone()], "newSchema.set")?);
        }
    } else if !(truthy(&member_lit(&v_scope_1, "additionalItems")?)) {
        *v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("items"), V::Bool(false)], "newSchema.set")?);
    } else {
        *v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("items")], "newSchema.delete")?);
    }
    if (truthy(&(adapters::im_has_slot(&*v_newSchema, crate::slot!("additionalItems"), &crate::lit!("additionalItems"), "newSchema.has")?))) {
        *v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("additionalItems")], "newSchema.delete")?);
    }
    let mut v_opt_12 = crate::rt::Lv::of(member_lit(&v_scope_1, "properties")?);
    if (truthy(&(if ((strict_eq(&*v_opt_12, &V::Null)) || matches!(*v_opt_12, V::Undef)) { V::Undef } else { member_lit(&*v_opt_12, "size")? }))) {
        crate::rt::put_v(&mut *v_port_13, adapters::port("immutable.OrderedMap", &[], "OrderedMap")?);
        crate::rt::put_v(&mut *v_port_14, adapters::walk_direct("immutable.reduce", &member_lit(&v_scope_1, "properties")?, p_getFields_getFields_lambda_20_lambda_33, &[v_options.clone()], &[v_port_13.clone()], "properties.reduce")?);
        *v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("properties"), v_port_14.clone()], "newSchema.set")?);
    } else {
        *v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("properties")], "newSchema.delete")?);
    }
    if (truthy(&member_lit(&v_scope_1, "additionalPropertiesSchema")?)) {
        crate::rt::put_v(&mut *v_r_17, traced("getFields_resolveSchema", &[member_lit(&v_scope_1, "additionalPropertiesSchema")?, v_options.clone()], p_getFields_resolveSchema)?);
        if (kind_is(&*v_r_17, "error")) {
            return Ok(v_r_17.clone());
        } else {
            *v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("additionalProperties"), v_r_17.clone()], "newSchema.set")?);
        }
    } else if !(truthy(&member_lit(&v_scope_1, "additionalProperties")?)) {
        *v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("additionalProperties"), V::Bool(false)], "newSchema.set")?);
    } else {
        *v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("additionalProperties")], "newSchema.delete")?);
    }
    let mut v_opt_21 = crate::rt::Lv::of(member_lit(&v_scope_1, "patternProperties")?);
    if (truthy(&(if ((strict_eq(&*v_opt_21, &V::Null)) || matches!(*v_opt_21, V::Undef)) { V::Undef } else { member_lit(&*v_opt_21, "size")? }))) {
        crate::rt::put_v(&mut *v_port_22, adapters::port("immutable.OrderedMap", &[], "OrderedMap")?);
        crate::rt::put_v(&mut *v_port_23, adapters::walk_direct("immutable.reduce", &member_lit(&v_scope_1, "patternProperties")?, p_getFields_getFields_lambda_20_lambda_34, &[v_options.clone()], &[v_port_22.clone()], "patternProperties.reduce")?);
        *v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("patternProperties"), v_port_23.clone()], "newSchema.set")?);
    } else {
        *v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("patternProperties")], "newSchema.delete")?);
    }
    if (truthy(&member_lit(&v_scope_1, "propertyNames")?)) {
        crate::rt::put_v(&mut *v_r_26, traced("getFields_resolveSchema", &[member_lit(&v_scope_1, "propertyNames")?, v_options.clone()], p_getFields_resolveSchema)?);
        if (kind_is(&*v_r_26, "error")) {
            return Ok(v_r_26.clone());
        } else {
            *v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("propertyNames"), v_r_26.clone()], "newSchema.set")?);
        }
    } else {
        *v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("propertyNames")], "newSchema.delete")?);
    }
    return Ok(v_newSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// getFields_getFields_lambda_20 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:101#getFields_getFields_lambda_20
pub fn p_getFields_getFields_lambda_20(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    let mut ao_h_options = V::Undef;
    let v_options: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_options) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_scope_1) };
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_r_17 = crate::rt::Lv::undef();
    let mut v_port_22 = crate::rt::Lv::undef();
    let mut v_port_23 = crate::rt::Lv::undef();
    let mut v_r_26 = crate::rt::Lv::undef();
    let mut v_newSchema = crate::rt::Lv::of(v_schema.clone());
    let mut v_opt_1 = crate::rt::Lv::of(member_lit(&v_scope_1, "prefixItems")?);
    if (truthy(&(if ((strict_eq(&*v_opt_1, &V::Null)) || matches!(*v_opt_1, V::Undef)) { V::Undef } else { member_lit(&*v_opt_1, "size")? }))) {
        crate::rt::put_v(&mut *v_port_2, adapters::port("immutable.List", &[], "List")?);
        crate::rt::put_v(&mut *v_port_3, adapters::walk_direct("immutable.reduce", &member_lit(&v_scope_1, "prefixItems")?, p_getFields_getFields_lambda_20_lambda_32, &[v_options.clone()], &[v_port_2.clone()], "prefixItems.reduce")?);
        *v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("prefixItems"), v_port_3.clone()], "newSchema.set")?);
    } else {
        *v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("prefixItems")], "newSchema.delete")?);
    }
    if (truthy(&member_lit(&v_scope_1, "items")?)) {
        crate::rt::put_v(&mut *v_r_6, traced("getFields_resolveSchema", &[member_lit(&v_scope_1, "items")?, v_options.clone()], p_getFields_resolveSchema)?);
        if (kind_is(&*v_r_6, "error")) {
            return Ok(v_r_6.clone());
        } else {
            *v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("items"), v_r_6.clone()], "newSchema.set")?);
        }
    } else if !(truthy(&member_lit(&v_scope_1, "additionalItems")?)) {
        *v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("items"), V::Bool(false)], "newSchema.set")?);
    } else {
        *v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("items")], "newSchema.delete")?);
    }
    if (truthy(&(adapters::im_has_slot(&*v_newSchema, crate::slot!("additionalItems"), &crate::lit!("additionalItems"), "newSchema.has")?))) {
        *v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("additionalItems")], "newSchema.delete")?);
    }
    let mut v_opt_12 = crate::rt::Lv::of(member_lit(&v_scope_1, "properties")?);
    if (truthy(&(if ((strict_eq(&*v_opt_12, &V::Null)) || matches!(*v_opt_12, V::Undef)) { V::Undef } else { member_lit(&*v_opt_12, "size")? }))) {
        crate::rt::put_v(&mut *v_port_13, adapters::port("immutable.OrderedMap", &[], "OrderedMap")?);
        crate::rt::put_v(&mut *v_port_14, adapters::walk_direct("immutable.reduce", &member_lit(&v_scope_1, "properties")?, p_getFields_getFields_lambda_20_lambda_33, &[v_options.clone()], &[v_port_13.clone()], "properties.reduce")?);
        *v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("properties"), v_port_14.clone()], "newSchema.set")?);
    } else {
        *v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("properties")], "newSchema.delete")?);
    }
    if (truthy(&member_lit(&v_scope_1, "additionalPropertiesSchema")?)) {
        crate::rt::put_v(&mut *v_r_17, traced("getFields_resolveSchema", &[member_lit(&v_scope_1, "additionalPropertiesSchema")?, v_options.clone()], p_getFields_resolveSchema)?);
        if (kind_is(&*v_r_17, "error")) {
            return Ok(v_r_17.clone());
        } else {
            *v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("additionalProperties"), v_r_17.clone()], "newSchema.set")?);
        }
    } else if !(truthy(&member_lit(&v_scope_1, "additionalProperties")?)) {
        *v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("additionalProperties"), V::Bool(false)], "newSchema.set")?);
    } else {
        *v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("additionalProperties")], "newSchema.delete")?);
    }
    let mut v_opt_21 = crate::rt::Lv::of(member_lit(&v_scope_1, "patternProperties")?);
    if (truthy(&(if ((strict_eq(&*v_opt_21, &V::Null)) || matches!(*v_opt_21, V::Undef)) { V::Undef } else { member_lit(&*v_opt_21, "size")? }))) {
        crate::rt::put_v(&mut *v_port_22, adapters::port("immutable.OrderedMap", &[], "OrderedMap")?);
        crate::rt::put_v(&mut *v_port_23, adapters::walk_direct("immutable.reduce", &member_lit(&v_scope_1, "patternProperties")?, p_getFields_getFields_lambda_20_lambda_34, &[v_options.clone()], &[v_port_22.clone()], "patternProperties.reduce")?);
        *v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("patternProperties"), v_port_23.clone()], "newSchema.set")?);
    } else {
        *v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("patternProperties")], "newSchema.delete")?);
    }
    if (truthy(&member_lit(&v_scope_1, "propertyNames")?)) {
        crate::rt::put_v(&mut *v_r_26, traced("getFields_resolveSchema", &[member_lit(&v_scope_1, "propertyNames")?, v_options.clone()], p_getFields_resolveSchema)?);
        if (kind_is(&*v_r_26, "error")) {
            return Ok(v_r_26.clone());
        } else {
            *v_newSchema = (adapters::lib_method("immutable.set", &[v_newSchema.clone(), crate::lit!("propertyNames"), v_r_26.clone()], "newSchema.set")?);
        }
    } else {
        *v_newSchema = (adapters::lib_method("immutable.delete", &[v_newSchema.clone(), crate::lit!("propertyNames")], "newSchema.delete")?);
    }
    return Ok(v_newSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of getFields_getFields_lambda_21 (&std::rc::Rc<R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_getFields_getFields_lambda_21(bound: &[V], a_0: &std::rc::Rc<R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_getFields_getFields_lambda_21(bound, a_0)); }
    let mut t_prefer: Option<std::rc::Rc<R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation>> = Some(a_0.clone());
    let mut g_prefer = crate::rt::Lv::undef();
    let mut ao_h_options = V::Undef;
    let v_options: &V = bound_lent(bound, 0, &mut ao_h_options);
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = bound_lent(bound, 1, &mut ao_h_schema);
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = bound_lent(bound, 2, &mut ao_h_scope_1);
    let mut v_r_3 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_opt_5 = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_r_11 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_opt_13 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_t_16 = crate::rt::Lv::undef();
    if (t_prefer.is_none() && matches!(*g_prefer, V::Undef)) {
        { let x = crate::lit!("properties"); match R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation::from_v(&x) { Some(r) => { t_prefer = Some(r); } None => { t_prefer = None; *g_prefer = x; } } }
    }
    let mut v_t_1 = crate::rt::Lv::of(member_lit(&v_scope_1, "items")?);
    if truthy(&{ let t = V::Bool(truthy(&((if (truthy(&*v_t_1)) { v_t_1.clone() } else { member_lit(&v_scope_1, "prefixItems")? })))); if truthy(&t) { { let t = V::Bool(strict_eq(&(match &t_prefer { Some(r) => r.to_v(), None => g_prefer.clone() }), &crate::lit!("items"))); if truthy(&t) { t } else { not(&V::Bool(truthy(&member_lit(&v_scope_1, "properties")?))) } } } else { t } }) {
        if (truthy(&member_lit(&v_scope_1, "items")?)) {
            crate::rt::put_v(&mut *v_r_3, traced("getFields_resolveSchema", &[member_lit(&v_scope_1, "items")?, v_options.clone()], p_getFields_resolveSchema)?);
            if (kind_is(&*v_r_3, "error")) {
                return Ok(v_r_3.clone());
            } else {
                crate::rt::put_v(&mut *v_t_4, v_r_3.clone());
            }
        } else {
            crate::rt::put_v(&mut *v_t_4, V::Null);
        }
        crate::rt::put_v(&mut *v_opt_5, member_lit(&v_scope_1, "prefixItems")?);
        if (truthy(&(if ((strict_eq(&*v_opt_5, &V::Null)) || matches!(*v_opt_5, V::Undef)) { V::Undef } else { member_lit(&*v_opt_5, "size")? }))) {
            crate::rt::put_v(&mut *v_port_6, adapters::port("immutable.OrderedMap", &[], "OrderedMap")?);
            crate::rt::put_v(&mut *v_t_8, (adapters::walk_direct("immutable.reduce", &member_lit(&v_scope_1, "prefixItems")?, p_getFields_getFields_lambda_21_lambda_35, &[v_options.clone()], &[v_port_6.clone()], "prefixItems.reduce")?));
        } else {
            crate::rt::put_v(&mut *v_t_8, V::Null);
        }
        return Ok(obj_lit(vec![("kind", crate::lit!("items")), ("additional", member_lit(&v_scope_1, "additionalItems")?), ("schema", v_t_4.clone()), ("children", v_t_8.clone())]));
    } else {
        crate::rt::put_v(&mut *v_t_9, member_lit(&v_scope_1, "properties")?);
        if truthy(&{ let t = V::Bool(truthy(&((if (truthy(&*v_t_9)) { v_t_9.clone() } else { member_lit(&v_scope_1, "additionalPropertiesSchema")? })))); if truthy(&t) { { let t = V::Bool(strict_eq(&(match &t_prefer { Some(r) => r.to_v(), None => g_prefer.clone() }), &crate::lit!("properties"))); if truthy(&t) { t } else { not(&V::Bool(truthy(&member_lit(&v_scope_1, "items")?))) } } } else { t } }) {
            if (truthy(&member_lit(&v_scope_1, "additionalPropertiesSchema")?)) {
                crate::rt::put_v(&mut *v_r_11, traced("getFields_resolveSchema", &[member_lit(&v_scope_1, "additionalPropertiesSchema")?, v_options.clone()], p_getFields_resolveSchema)?);
                if (kind_is(&*v_r_11, "error")) {
                    return Ok(v_r_11.clone());
                } else {
                    crate::rt::put_v(&mut *v_t_12, v_r_11.clone());
                }
            } else {
                crate::rt::put_v(&mut *v_t_12, V::Null);
            }
            crate::rt::put_v(&mut *v_opt_13, member_lit(&v_scope_1, "properties")?);
            if (truthy(&(if ((strict_eq(&*v_opt_13, &V::Null)) || matches!(*v_opt_13, V::Undef)) { V::Undef } else { member_lit(&*v_opt_13, "size")? }))) {
                crate::rt::put_v(&mut *v_port_14, adapters::port("immutable.OrderedMap", &[], "OrderedMap")?);
                crate::rt::put_v(&mut *v_t_16, (adapters::walk_direct("immutable.reduce", &member_lit(&v_scope_1, "properties")?, p_getFields_getFields_lambda_21_lambda_36, &[v_options.clone()], &[v_port_14.clone()], "properties.reduce")?));
            } else {
                crate::rt::put_v(&mut *v_t_16, V::Null);
            }
            return Ok(obj_lit(vec![("kind", crate::lit!("properties")), ("additional", member_lit(&v_scope_1, "additionalProperties")?), ("schema", v_t_12.clone()), ("children", v_t_16.clone())]));
        } else {
            return Ok(V::Null);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// getFields_getFields_lambda_21 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:187#getFields_getFields_lambda_21
pub fn p_getFields_getFields_lambda_21(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            let Some(a_0) = R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_getFields_getFields_lambda_21(bound, &a_0);
        }
    }
    let mut v_prefer = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_options = V::Undef;
    let v_options: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_options) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_schema) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_scope_1) };
    let mut v_r_3 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_opt_5 = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_r_11 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_opt_13 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_t_16 = crate::rt::Lv::undef();
    if matches!(v_prefer, V::Undef) {
        crate::rt::put_v(&mut v_prefer, crate::lit!("properties"));
    }
    let mut v_t_1 = crate::rt::Lv::of(member_lit(&v_scope_1, "items")?);
    if truthy(&{ let t = V::Bool(truthy(&((if (truthy(&*v_t_1)) { v_t_1.clone() } else { member_lit(&v_scope_1, "prefixItems")? })))); if truthy(&t) { { let t = (match &v_prefer { V::Str(value) => V::Bool(value.as_ref() == "items"), _ => V::Bool(strict_eq(&v_prefer, &crate::lit!("items"))) }); if truthy(&t) { t } else { not(&V::Bool(truthy(&member_lit(&v_scope_1, "properties")?))) } } } else { t } }) {
        if (truthy(&member_lit(&v_scope_1, "items")?)) {
            crate::rt::put_v(&mut *v_r_3, traced("getFields_resolveSchema", &[member_lit(&v_scope_1, "items")?, v_options.clone()], p_getFields_resolveSchema)?);
            if (kind_is(&*v_r_3, "error")) {
                return Ok(v_r_3.clone());
            } else {
                crate::rt::put_v(&mut *v_t_4, v_r_3.clone());
            }
        } else {
            crate::rt::put_v(&mut *v_t_4, V::Null);
        }
        crate::rt::put_v(&mut *v_opt_5, member_lit(&v_scope_1, "prefixItems")?);
        if (truthy(&(if ((strict_eq(&*v_opt_5, &V::Null)) || matches!(*v_opt_5, V::Undef)) { V::Undef } else { member_lit(&*v_opt_5, "size")? }))) {
            crate::rt::put_v(&mut *v_port_6, adapters::port("immutable.OrderedMap", &[], "OrderedMap")?);
            crate::rt::put_v(&mut *v_t_8, (adapters::walk_direct("immutable.reduce", &member_lit(&v_scope_1, "prefixItems")?, p_getFields_getFields_lambda_21_lambda_35, &[v_options.clone()], &[v_port_6.clone()], "prefixItems.reduce")?));
        } else {
            crate::rt::put_v(&mut *v_t_8, V::Null);
        }
        return Ok(obj_lit(vec![("kind", crate::lit!("items")), ("additional", member_lit(&v_scope_1, "additionalItems")?), ("schema", v_t_4.clone()), ("children", v_t_8.clone())]));
    } else {
        crate::rt::put_v(&mut *v_t_9, member_lit(&v_scope_1, "properties")?);
        if truthy(&{ let t = V::Bool(truthy(&((if (truthy(&*v_t_9)) { v_t_9.clone() } else { member_lit(&v_scope_1, "additionalPropertiesSchema")? })))); if truthy(&t) { { let t = (match &v_prefer { V::Str(value) => V::Bool(value.as_ref() == "properties"), _ => V::Bool(strict_eq(&v_prefer, &crate::lit!("properties"))) }); if truthy(&t) { t } else { not(&V::Bool(truthy(&member_lit(&v_scope_1, "items")?))) } } } else { t } }) {
            if (truthy(&member_lit(&v_scope_1, "additionalPropertiesSchema")?)) {
                crate::rt::put_v(&mut *v_r_11, traced("getFields_resolveSchema", &[member_lit(&v_scope_1, "additionalPropertiesSchema")?, v_options.clone()], p_getFields_resolveSchema)?);
                if (kind_is(&*v_r_11, "error")) {
                    return Ok(v_r_11.clone());
                } else {
                    crate::rt::put_v(&mut *v_t_12, v_r_11.clone());
                }
            } else {
                crate::rt::put_v(&mut *v_t_12, V::Null);
            }
            crate::rt::put_v(&mut *v_opt_13, member_lit(&v_scope_1, "properties")?);
            if (truthy(&(if ((strict_eq(&*v_opt_13, &V::Null)) || matches!(*v_opt_13, V::Undef)) { V::Undef } else { member_lit(&*v_opt_13, "size")? }))) {
                crate::rt::put_v(&mut *v_port_14, adapters::port("immutable.OrderedMap", &[], "OrderedMap")?);
                crate::rt::put_v(&mut *v_t_16, (adapters::walk_direct("immutable.reduce", &member_lit(&v_scope_1, "properties")?, p_getFields_getFields_lambda_21_lambda_36, &[v_options.clone()], &[v_port_14.clone()], "properties.reduce")?));
            } else {
                crate::rt::put_v(&mut *v_t_16, V::Null);
            }
            return Ok(obj_lit(vec![("kind", crate::lit!("properties")), ("additional", member_lit(&v_scope_1, "additionalProperties")?), ("schema", v_t_12.clone()), ("children", v_t_16.clone())]));
        } else {
            return Ok(V::Null);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of getFields_resolveSchema_lambda_22 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_getFields_resolveSchema_lambda_22(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_getFields_resolveSchema_lambda_22(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_subSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_options = V::Undef;
    let v_options: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_options) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_scope_1) };
    let mut v_r_2 = crate::rt::Lv::undef();
    let mut v_resolvedSubSchema = crate::rt::Lv::undef();
    let mut v_r_3 = crate::rt::Lv::undef();
    if !(truthy(&(traced("CommonTypings_isSomeSchema", &[v_subSchema.clone()], p_CommonTypings_isSomeSchema)?))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_r_2, traced("getFields_resolveSchema", &[v_subSchema.clone(), v_options.clone()], p_getFields_resolveSchema)?);
        if (kind_is(&*v_r_2, "error")) {
            return Ok(v_r_2.clone());
        } else {
            crate::rt::put_v(&mut *v_resolvedSubSchema, v_r_2.clone());
            crate::rt::put_v(&mut *v_r_3, traced("getFields_combineSchema", &[member_lit(&v_scope_1, "schema")?, v_resolvedSubSchema.clone(), V::Undef, V::Undef], p_getFields_combineSchema)?);
            let _ = put(&v_scope_1, &crate::lit!("schema"), v_r_3.clone()).map(|_| V::Null)?;
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// getFields_resolveSchema_lambda_22 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:267#getFields_resolveSchema_lambda_22
pub fn p_getFields_resolveSchema_lambda_22(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_subSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_options = V::Undef;
    let v_options: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_options) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_scope_1) };
    let mut v_r_2 = crate::rt::Lv::undef();
    let mut v_resolvedSubSchema = crate::rt::Lv::undef();
    let mut v_r_3 = crate::rt::Lv::undef();
    if !(truthy(&(traced("CommonTypings_isSomeSchema", &[v_subSchema.clone()], p_CommonTypings_isSomeSchema)?))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_r_2, traced("getFields_resolveSchema", &[v_subSchema.clone(), v_options.clone()], p_getFields_resolveSchema)?);
        if (kind_is(&*v_r_2, "error")) {
            return Ok(v_r_2.clone());
        } else {
            crate::rt::put_v(&mut *v_resolvedSubSchema, v_r_2.clone());
            crate::rt::put_v(&mut *v_r_3, traced("getFields_combineSchema", &[member_lit(&v_scope_1, "schema")?, v_resolvedSubSchema.clone(), V::Undef, V::Undef], p_getFields_combineSchema)?);
            let _ = put(&v_scope_1, &crate::lit!("schema"), v_r_3.clone()).map(|_| V::Null)?;
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// defaultHoistKeywords (made once)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:291#defaultHoistKeywords (made once)
pub fn p_getFields_defaultHoistKeywords_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_getFields_defaultHoistKeywords_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_getFields_defaultHoistKeywords_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("getFields_defaultHoistKeywords_value"))?) {
        return Ok(property(&v_app, &crate::lit!("getFields_defaultHoistKeywords_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("getFields_defaultHoistKeywords_value"), arr(vec![crate::lit!("type"), crate::lit!("title"), crate::lit!("description"), crate::lit!("view"), crate::lit!("t")])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("getFields_defaultHoistKeywords_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of getFields_combineSchema_lambda_23 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_getFields_combineSchema_lambda_23(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_getFields_combineSchema_lambda_23(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_value: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_allOfPart = V::Undef;
    let v_allOfPart: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_allOfPart) };
    let mut ao_h_hoistKeywords = V::Undef;
    let v_hoistKeywords: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_hoistKeywords) };
    let mut ao_h_fallback = V::Undef;
    let v_fallback: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_fallback) };
    let mut ao_h_scope_2 = V::Undef;
    let v_scope_2: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_scope_2) };
    let mut v_baseProperties = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_mergedProperties = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_baseItems = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_allOfPartItems = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    let mut v_port_20 = crate::rt::Lv::undef();
    let mut v_port_21 = crate::rt::Lv::undef();
    let mut v_baseType = crate::rt::Lv::undef();
    let mut v_subType = crate::rt::Lv::undef();
    let mut v_t_29 = crate::rt::Lv::undef();
    let mut v_t_28 = crate::rt::Lv::undef();
    let mut v_baseTypes = crate::rt::Lv::undef();
    let mut v_t_35 = crate::rt::Lv::undef();
    let mut v_t_34 = crate::rt::Lv::undef();
    let mut v_subTypes = crate::rt::Lv::undef();
    let mut v_intersectedTypes = crate::rt::Lv::undef();
    let mut v_port_38 = crate::rt::Lv::undef();
    let mut v_port_39 = crate::rt::Lv::undef();
    let mut v_port_40 = crate::rt::Lv::undef();
    let mut v_port_41 = crate::rt::Lv::undef();
    let mut v_port_42 = crate::rt::Lv::undef();
    let mut v_t_45 = crate::rt::Lv::undef();
    let mut v_port_46 = crate::rt::Lv::undef();
    let mut v_t_49 = crate::rt::Lv::undef();
    let mut v_port_50 = crate::rt::Lv::undef();
    let mut v_t_52 = crate::rt::Lv::undef();
    let mut v_port_53 = crate::rt::Lv::undef();
    let mut v_port_54 = crate::rt::Lv::undef();
    let mut v_existingValue = crate::rt::Lv::undef();
    let mut v_t_60 = crate::rt::Lv::undef();
    let mut v_t_59 = crate::rt::Lv::undef();
    let mut v_port_61 = crate::rt::Lv::undef();
    let mut v_port_63 = crate::rt::Lv::undef();
    let mut v_t_67 = crate::rt::Lv::undef();
    let mut v_port_68 = crate::rt::Lv::undef();
    let mut v_port_69 = crate::rt::Lv::undef();
    let mut v_t_71 = crate::rt::Lv::undef();
    let mut v_port_72 = crate::rt::Lv::undef();
    let mut v_port_73 = crate::rt::Lv::undef();
    let mut v_port_75 = crate::rt::Lv::undef();
    let mut v_port_76 = crate::rt::Lv::undef();
    if (strict_eq(&v_key, &crate::lit!("properties"))) {
        crate::rt::put_v(&mut *v_baseProperties, (adapters::im_get_slot(&(member_lit(&v_scope_2, "mergedSchema")?), crate::slot!("properties"), &crate::lit!("properties"), "mergedSchema.get")?));
        crate::rt::put_v(&mut *v_t_4, (adapters::is_map_of(&*v_baseProperties)?));
        if (truthy(&*v_t_4)) {
            crate::rt::put_v(&mut *v_t_4, (adapters::is_map_of(&v_value)?));
        }
        if (truthy(&*v_t_4)) {
            crate::rt::put_v(&mut *v_mergedProperties, (adapters::lib_method("immutable.withMutations", &[v_baseProperties.clone(), proc_value(p_getFields_combineSchema_lambda_23_lambda_37, vec![v_value.clone(), v_key.clone(), v_allOfPart.clone()], "")], "baseProperties.withMutations")?));
            crate::rt::put_v(&mut *v_port_6, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, crate::lit!("properties"), v_mergedProperties.clone()], "mergedSchema.set")?);
            let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_6.clone()).map(|_| V::Null)?;
        } else {
            if !(truthy(&(adapters::im_has(&(member_lit(&v_scope_2, "mergedSchema")?), &v_key, "mergedSchema.has")?))) {
                crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?);
                let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_8.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_port_9, adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?);
            }
        }
    } else if (strict_eq(&v_key, &crate::lit!("items"))) {
        crate::rt::put_v(&mut *v_baseItems, (adapters::im_get_slot(&(member_lit(&v_scope_2, "mergedSchema")?), crate::slot!("items"), &crate::lit!("items"), "mergedSchema.get")?));
        crate::rt::put_v(&mut *v_t_13, (adapters::is_map_of(&*v_baseItems)?));
        if (truthy(&*v_t_13)) {
            crate::rt::put_v(&mut *v_t_13, (adapters::is_map_of(&v_value)?));
        }
        if (truthy(&*v_t_13)) {
            crate::rt::put_v(&mut *v_allOfPartItems, (adapters::lib_method("immutable.asMutable", &[(adapters::port("immutable.OrderedMap", &[], "OrderedMap")?)], "")?));
            crate::rt::put_v(&mut *v_port_16, adapters::walk_direct("immutable.forEach", &v_value.clone(), p_getFields_combineSchema_lambda_23_lambda_38, &[v_baseItems.clone(), v_allOfPartItems.clone(), v_scope_2.clone()], &[], "value.forEach")?);
            if (truthy(&(adapters::port("immutable.size", &[v_allOfPartItems.clone()], "")?))) {
                crate::rt::put_v(&mut *v_port_18, adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_allOfPartItems.clone()], "allOfPart.set")?);
            }
        } else {
            if !(truthy(&(adapters::im_has(&(member_lit(&v_scope_2, "mergedSchema")?), &v_key, "mergedSchema.has")?))) {
                crate::rt::put_v(&mut *v_port_20, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?);
                let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_20.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_port_21, adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?);
            }
        }
    } else {
        if (truthy(&(adapters::lib_method("immutable.includes", &[v_hoistKeywords.clone(), v_key.clone()], "hoistKeywords.includes")?))) {
            if (strict_eq(&v_key, &crate::lit!("type"))) {
                crate::rt::put_v(&mut *v_baseType, (adapters::im_get_slot(&(member_lit(&v_scope_2, "mergedSchema")?), crate::slot!("type"), &crate::lit!("type"), "mergedSchema.get")?));
                crate::rt::put_v(&mut *v_subType, v_value.clone());
                if (truthy(&(adapters::is_list_of(&*v_baseType)?))) {
                    crate::rt::put_v(&mut *v_t_29, (adapters::lib_method("immutable.toSet", &[v_baseType.clone()], "baseType.toSet")?));
                } else {
                    if (truthy(&*v_baseType)) {
                        crate::rt::put_v(&mut *v_t_28, (adapters::port("immutable.Set", &[arr(vec![v_baseType.clone()])], "Set")?));
                    } else {
                        crate::rt::put_v(&mut *v_t_28, (adapters::port("immutable.Set", &[], "Set")?));
                    }
                    crate::rt::put_v(&mut *v_t_29, v_t_28.clone());
                }
                crate::rt::put_v(&mut *v_baseTypes, v_t_29.clone());
                if (truthy(&(adapters::is_list_of(&*v_subType)?))) {
                    crate::rt::put_v(&mut *v_t_35, (adapters::lib_method("immutable.toSet", &[v_subType.clone()], "subType.toSet")?));
                } else {
                    if (truthy(&*v_subType)) {
                        crate::rt::put_v(&mut *v_t_34, (adapters::port("immutable.Set", &[arr(vec![v_subType.clone()])], "Set")?));
                    } else {
                        crate::rt::put_v(&mut *v_t_34, (adapters::port("immutable.Set", &[], "Set")?));
                    }
                    crate::rt::put_v(&mut *v_t_35, v_t_34.clone());
                }
                crate::rt::put_v(&mut *v_subTypes, v_t_35.clone());
                crate::rt::put_v(&mut *v_intersectedTypes, (adapters::lib_method("immutable.intersect", &[v_baseTypes.clone(), v_subTypes.clone()], "baseTypes.intersect")?));
                if (strict_eq(&(adapters::port("immutable.size", &[v_intersectedTypes.clone()], "")?), &n(1.0_f64))) {
                    crate::rt::put_v(&mut *v_port_38, adapters::lib_method("immutable.first", &[v_intersectedTypes.clone()], "intersectedTypes.first")?);
                    crate::rt::put_v(&mut *v_port_39, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, crate::lit!("type"), v_port_38.clone()], "mergedSchema.set")?);
                    let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_39.clone()).map(|_| V::Null)?;
                } else {
                    crate::rt::put_v(&mut *v_port_40, adapters::port("immutable.size", &[v_intersectedTypes.clone()], "")?);
                    if (match (&*v_port_40,) { (V::Num(scalar_0),) => ((*scalar_0) > 1.0_f64), _ => truthy(&compare("gt", &*v_port_40, &n(1.0_f64))?) }) {
                        crate::rt::put_v(&mut *v_port_41, adapters::lib_method("immutable.toList", &[v_intersectedTypes.clone()], "intersectedTypes.toList")?);
                        crate::rt::put_v(&mut *v_port_42, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, crate::lit!("type"), v_port_41.clone()], "mergedSchema.set")?);
                        let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_42.clone()).map(|_| V::Null)?;
                    } else {
                        crate::rt::put_v(&mut *v_t_45, (adapters::lib_method("immutable.isEmpty", &[v_baseTypes.clone()], "baseTypes.isEmpty")?));
                        if (truthy(&*v_t_45)) {
                            crate::rt::put_v(&mut *v_t_45, not(&V::Bool(truthy(&(adapters::lib_method("immutable.isEmpty", &[v_subTypes.clone()], "subTypes.isEmpty")?)))));
                        }
                        if (truthy(&*v_t_45)) {
                            crate::rt::put_v(&mut *v_port_46, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, crate::lit!("type"), v_subType.clone()], "mergedSchema.set")?);
                            let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_46.clone()).map(|_| V::Null)?;
                        } else {
                            crate::rt::put_v(&mut *v_t_49, not(&V::Bool(truthy(&(adapters::lib_method("immutable.isEmpty", &[v_baseTypes.clone()], "baseTypes.isEmpty")?)))));
                            if truthy(&*v_t_49) {
                                crate::rt::put_v(&mut *v_t_49, (adapters::lib_method("immutable.isEmpty", &[v_subTypes.clone()], "subTypes.isEmpty")?));
                            }
                            if (truthy(&*v_t_49)) {
                            } else {
                                crate::rt::put_v(&mut *v_port_50, adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?);
                            }
                        }
                    }
                }
            } else if ((strict_eq(&v_key, &crate::lit!("title"))) || (strict_eq(&v_key, &crate::lit!("description")))) {
                crate::rt::put_v(&mut *v_t_52, not(&V::Bool(truthy(&v_fallback))));
                if truthy(&not(&*v_t_52)) {
                    crate::rt::put_v(&mut *v_t_52, not(&V::Bool(truthy(&(adapters::im_has(&(member_lit(&v_scope_2, "mergedSchema")?), &v_key, "mergedSchema.has")?)))));
                }
                if (truthy(&*v_t_52)) {
                    crate::rt::put_v(&mut *v_port_53, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?);
                    let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_53.clone()).map(|_| V::Null)?;
                } else {
                    crate::rt::put_v(&mut *v_port_54, adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?);
                }
            } else if truthy(&{ let t = V::Bool(strict_eq(&v_key, &crate::lit!("t"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("view"))) } }) {
                crate::rt::put_v(&mut *v_existingValue, (adapters::im_get(&(member_lit(&v_scope_2, "mergedSchema")?), &v_key, "mergedSchema.get")?));
                if (truthy(&v_fallback)) {
                    if (truthy(&(adapters::is_map_of(&v_value)?))) {
                        if matches!(*v_existingValue, V::Undef) {
                            crate::rt::put_v(&mut *v_t_60, v_value.clone());
                        } else {
                            if (truthy(&(adapters::is_map_of(&*v_existingValue)?))) {
                                crate::rt::put_v(&mut *v_t_59, (adapters::lib_method("immutable.mergeDeep", &[v_value.clone(), v_existingValue.clone()], "value.mergeDeep")?));
                            } else {
                                crate::rt::put_v(&mut *v_t_59, v_existingValue.clone());
                            }
                            crate::rt::put_v(&mut *v_t_60, v_t_59.clone());
                        }
                        crate::rt::put_v(&mut *v_port_61, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_t_60.clone()], "mergedSchema.set")?);
                        let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_61.clone()).map(|_| V::Null)?;
                    } else {
                        if !(truthy(&(adapters::im_has(&(member_lit(&v_scope_2, "mergedSchema")?), &v_key, "mergedSchema.has")?))) {
                            crate::rt::put_v(&mut *v_port_63, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?);
                            let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_63.clone()).map(|_| V::Null)?;
                        }
                    }
                } else {
                    if (truthy(&(adapters::is_map_of(&v_value)?))) {
                        if (truthy(&(adapters::is_map_of(&*v_existingValue)?))) {
                            crate::rt::put_v(&mut *v_t_67, (adapters::lib_method("immutable.mergeDeep", &[v_existingValue.clone(), v_value.clone()], "existingValue.mergeDeep")?));
                        } else {
                            crate::rt::put_v(&mut *v_t_67, v_value.clone());
                        }
                        crate::rt::put_v(&mut *v_port_68, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_t_67.clone()], "mergedSchema.set")?);
                        let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_68.clone()).map(|_| V::Null)?;
                    } else {
                        crate::rt::put_v(&mut *v_port_69, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?);
                        let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_69.clone()).map(|_| V::Null)?;
                    }
                }
            } else {
                crate::rt::put_v(&mut *v_t_71, not(&V::Bool(truthy(&v_fallback))));
                if truthy(&not(&*v_t_71)) {
                    crate::rt::put_v(&mut *v_t_71, not(&V::Bool(truthy(&(adapters::im_has(&(member_lit(&v_scope_2, "mergedSchema")?), &v_key, "mergedSchema.has")?)))));
                }
                if (truthy(&*v_t_71)) {
                    crate::rt::put_v(&mut *v_port_72, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?);
                    let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_72.clone()).map(|_| V::Null)?;
                } else {
                    crate::rt::put_v(&mut *v_port_73, adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?);
                }
            }
        } else {
            if !(truthy(&(adapters::im_has(&(member_lit(&v_scope_2, "mergedSchema")?), &v_key, "mergedSchema.has")?))) {
                crate::rt::put_v(&mut *v_port_75, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?);
                let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_75.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_port_76, adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?);
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// getFields_combineSchema_lambda_23 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:318#getFields_combineSchema_lambda_23
pub fn p_getFields_combineSchema_lambda_23(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_value: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_allOfPart = V::Undef;
    let v_allOfPart: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_allOfPart) };
    let mut ao_h_hoistKeywords = V::Undef;
    let v_hoistKeywords: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_hoistKeywords) };
    let mut ao_h_fallback = V::Undef;
    let v_fallback: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_fallback) };
    let mut ao_h_scope_2 = V::Undef;
    let v_scope_2: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_scope_2) };
    let mut v_baseProperties = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_mergedProperties = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_baseItems = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_allOfPartItems = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    let mut v_port_20 = crate::rt::Lv::undef();
    let mut v_port_21 = crate::rt::Lv::undef();
    let mut v_baseType = crate::rt::Lv::undef();
    let mut v_subType = crate::rt::Lv::undef();
    let mut v_t_29 = crate::rt::Lv::undef();
    let mut v_t_28 = crate::rt::Lv::undef();
    let mut v_baseTypes = crate::rt::Lv::undef();
    let mut v_t_35 = crate::rt::Lv::undef();
    let mut v_t_34 = crate::rt::Lv::undef();
    let mut v_subTypes = crate::rt::Lv::undef();
    let mut v_intersectedTypes = crate::rt::Lv::undef();
    let mut v_port_38 = crate::rt::Lv::undef();
    let mut v_port_39 = crate::rt::Lv::undef();
    let mut v_port_40 = crate::rt::Lv::undef();
    let mut v_port_41 = crate::rt::Lv::undef();
    let mut v_port_42 = crate::rt::Lv::undef();
    let mut v_t_45 = crate::rt::Lv::undef();
    let mut v_port_46 = crate::rt::Lv::undef();
    let mut v_t_49 = crate::rt::Lv::undef();
    let mut v_port_50 = crate::rt::Lv::undef();
    let mut v_t_52 = crate::rt::Lv::undef();
    let mut v_port_53 = crate::rt::Lv::undef();
    let mut v_port_54 = crate::rt::Lv::undef();
    let mut v_existingValue = crate::rt::Lv::undef();
    let mut v_t_60 = crate::rt::Lv::undef();
    let mut v_t_59 = crate::rt::Lv::undef();
    let mut v_port_61 = crate::rt::Lv::undef();
    let mut v_port_63 = crate::rt::Lv::undef();
    let mut v_t_67 = crate::rt::Lv::undef();
    let mut v_port_68 = crate::rt::Lv::undef();
    let mut v_port_69 = crate::rt::Lv::undef();
    let mut v_t_71 = crate::rt::Lv::undef();
    let mut v_port_72 = crate::rt::Lv::undef();
    let mut v_port_73 = crate::rt::Lv::undef();
    let mut v_port_75 = crate::rt::Lv::undef();
    let mut v_port_76 = crate::rt::Lv::undef();
    if (strict_eq(&v_key, &crate::lit!("properties"))) {
        crate::rt::put_v(&mut *v_baseProperties, (adapters::im_get_slot(&(member_lit(&v_scope_2, "mergedSchema")?), crate::slot!("properties"), &crate::lit!("properties"), "mergedSchema.get")?));
        crate::rt::put_v(&mut *v_t_4, (adapters::is_map_of(&*v_baseProperties)?));
        if (truthy(&*v_t_4)) {
            crate::rt::put_v(&mut *v_t_4, (adapters::is_map_of(&v_value)?));
        }
        if (truthy(&*v_t_4)) {
            crate::rt::put_v(&mut *v_mergedProperties, (adapters::lib_method("immutable.withMutations", &[v_baseProperties.clone(), proc_value(p_getFields_combineSchema_lambda_23_lambda_37, vec![v_value.clone(), v_key.clone(), v_allOfPart.clone()], "")], "baseProperties.withMutations")?));
            crate::rt::put_v(&mut *v_port_6, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, crate::lit!("properties"), v_mergedProperties.clone()], "mergedSchema.set")?);
            let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_6.clone()).map(|_| V::Null)?;
        } else {
            if !(truthy(&(adapters::im_has(&(member_lit(&v_scope_2, "mergedSchema")?), &v_key, "mergedSchema.has")?))) {
                crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?);
                let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_8.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_port_9, adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?);
            }
        }
    } else if (strict_eq(&v_key, &crate::lit!("items"))) {
        crate::rt::put_v(&mut *v_baseItems, (adapters::im_get_slot(&(member_lit(&v_scope_2, "mergedSchema")?), crate::slot!("items"), &crate::lit!("items"), "mergedSchema.get")?));
        crate::rt::put_v(&mut *v_t_13, (adapters::is_map_of(&*v_baseItems)?));
        if (truthy(&*v_t_13)) {
            crate::rt::put_v(&mut *v_t_13, (adapters::is_map_of(&v_value)?));
        }
        if (truthy(&*v_t_13)) {
            crate::rt::put_v(&mut *v_allOfPartItems, (adapters::lib_method("immutable.asMutable", &[(adapters::port("immutable.OrderedMap", &[], "OrderedMap")?)], "")?));
            crate::rt::put_v(&mut *v_port_16, adapters::walk_direct("immutable.forEach", &v_value.clone(), p_getFields_combineSchema_lambda_23_lambda_38, &[v_baseItems.clone(), v_allOfPartItems.clone(), v_scope_2.clone()], &[], "value.forEach")?);
            if (truthy(&(adapters::port("immutable.size", &[v_allOfPartItems.clone()], "")?))) {
                crate::rt::put_v(&mut *v_port_18, adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_allOfPartItems.clone()], "allOfPart.set")?);
            }
        } else {
            if !(truthy(&(adapters::im_has(&(member_lit(&v_scope_2, "mergedSchema")?), &v_key, "mergedSchema.has")?))) {
                crate::rt::put_v(&mut *v_port_20, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?);
                let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_20.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_port_21, adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?);
            }
        }
    } else {
        if (truthy(&(adapters::lib_method("immutable.includes", &[v_hoistKeywords.clone(), v_key.clone()], "hoistKeywords.includes")?))) {
            if (strict_eq(&v_key, &crate::lit!("type"))) {
                crate::rt::put_v(&mut *v_baseType, (adapters::im_get_slot(&(member_lit(&v_scope_2, "mergedSchema")?), crate::slot!("type"), &crate::lit!("type"), "mergedSchema.get")?));
                crate::rt::put_v(&mut *v_subType, v_value.clone());
                if (truthy(&(adapters::is_list_of(&*v_baseType)?))) {
                    crate::rt::put_v(&mut *v_t_29, (adapters::lib_method("immutable.toSet", &[v_baseType.clone()], "baseType.toSet")?));
                } else {
                    if (truthy(&*v_baseType)) {
                        crate::rt::put_v(&mut *v_t_28, (adapters::port("immutable.Set", &[arr(vec![v_baseType.clone()])], "Set")?));
                    } else {
                        crate::rt::put_v(&mut *v_t_28, (adapters::port("immutable.Set", &[], "Set")?));
                    }
                    crate::rt::put_v(&mut *v_t_29, v_t_28.clone());
                }
                crate::rt::put_v(&mut *v_baseTypes, v_t_29.clone());
                if (truthy(&(adapters::is_list_of(&*v_subType)?))) {
                    crate::rt::put_v(&mut *v_t_35, (adapters::lib_method("immutable.toSet", &[v_subType.clone()], "subType.toSet")?));
                } else {
                    if (truthy(&*v_subType)) {
                        crate::rt::put_v(&mut *v_t_34, (adapters::port("immutable.Set", &[arr(vec![v_subType.clone()])], "Set")?));
                    } else {
                        crate::rt::put_v(&mut *v_t_34, (adapters::port("immutable.Set", &[], "Set")?));
                    }
                    crate::rt::put_v(&mut *v_t_35, v_t_34.clone());
                }
                crate::rt::put_v(&mut *v_subTypes, v_t_35.clone());
                crate::rt::put_v(&mut *v_intersectedTypes, (adapters::lib_method("immutable.intersect", &[v_baseTypes.clone(), v_subTypes.clone()], "baseTypes.intersect")?));
                if (strict_eq(&(adapters::port("immutable.size", &[v_intersectedTypes.clone()], "")?), &n(1.0_f64))) {
                    crate::rt::put_v(&mut *v_port_38, adapters::lib_method("immutable.first", &[v_intersectedTypes.clone()], "intersectedTypes.first")?);
                    crate::rt::put_v(&mut *v_port_39, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, crate::lit!("type"), v_port_38.clone()], "mergedSchema.set")?);
                    let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_39.clone()).map(|_| V::Null)?;
                } else {
                    crate::rt::put_v(&mut *v_port_40, adapters::port("immutable.size", &[v_intersectedTypes.clone()], "")?);
                    if (match (&*v_port_40,) { (V::Num(scalar_0),) => ((*scalar_0) > 1.0_f64), _ => truthy(&compare("gt", &*v_port_40, &n(1.0_f64))?) }) {
                        crate::rt::put_v(&mut *v_port_41, adapters::lib_method("immutable.toList", &[v_intersectedTypes.clone()], "intersectedTypes.toList")?);
                        crate::rt::put_v(&mut *v_port_42, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, crate::lit!("type"), v_port_41.clone()], "mergedSchema.set")?);
                        let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_42.clone()).map(|_| V::Null)?;
                    } else {
                        crate::rt::put_v(&mut *v_t_45, (adapters::lib_method("immutable.isEmpty", &[v_baseTypes.clone()], "baseTypes.isEmpty")?));
                        if (truthy(&*v_t_45)) {
                            crate::rt::put_v(&mut *v_t_45, not(&V::Bool(truthy(&(adapters::lib_method("immutable.isEmpty", &[v_subTypes.clone()], "subTypes.isEmpty")?)))));
                        }
                        if (truthy(&*v_t_45)) {
                            crate::rt::put_v(&mut *v_port_46, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, crate::lit!("type"), v_subType.clone()], "mergedSchema.set")?);
                            let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_46.clone()).map(|_| V::Null)?;
                        } else {
                            crate::rt::put_v(&mut *v_t_49, not(&V::Bool(truthy(&(adapters::lib_method("immutable.isEmpty", &[v_baseTypes.clone()], "baseTypes.isEmpty")?)))));
                            if truthy(&*v_t_49) {
                                crate::rt::put_v(&mut *v_t_49, (adapters::lib_method("immutable.isEmpty", &[v_subTypes.clone()], "subTypes.isEmpty")?));
                            }
                            if (truthy(&*v_t_49)) {
                            } else {
                                crate::rt::put_v(&mut *v_port_50, adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?);
                            }
                        }
                    }
                }
            } else if ((strict_eq(&v_key, &crate::lit!("title"))) || (strict_eq(&v_key, &crate::lit!("description")))) {
                crate::rt::put_v(&mut *v_t_52, not(&V::Bool(truthy(&v_fallback))));
                if truthy(&not(&*v_t_52)) {
                    crate::rt::put_v(&mut *v_t_52, not(&V::Bool(truthy(&(adapters::im_has(&(member_lit(&v_scope_2, "mergedSchema")?), &v_key, "mergedSchema.has")?)))));
                }
                if (truthy(&*v_t_52)) {
                    crate::rt::put_v(&mut *v_port_53, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?);
                    let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_53.clone()).map(|_| V::Null)?;
                } else {
                    crate::rt::put_v(&mut *v_port_54, adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?);
                }
            } else if truthy(&{ let t = V::Bool(strict_eq(&v_key, &crate::lit!("t"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("view"))) } }) {
                crate::rt::put_v(&mut *v_existingValue, (adapters::im_get(&(member_lit(&v_scope_2, "mergedSchema")?), &v_key, "mergedSchema.get")?));
                if (truthy(&v_fallback)) {
                    if (truthy(&(adapters::is_map_of(&v_value)?))) {
                        if matches!(*v_existingValue, V::Undef) {
                            crate::rt::put_v(&mut *v_t_60, v_value.clone());
                        } else {
                            if (truthy(&(adapters::is_map_of(&*v_existingValue)?))) {
                                crate::rt::put_v(&mut *v_t_59, (adapters::lib_method("immutable.mergeDeep", &[v_value.clone(), v_existingValue.clone()], "value.mergeDeep")?));
                            } else {
                                crate::rt::put_v(&mut *v_t_59, v_existingValue.clone());
                            }
                            crate::rt::put_v(&mut *v_t_60, v_t_59.clone());
                        }
                        crate::rt::put_v(&mut *v_port_61, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_t_60.clone()], "mergedSchema.set")?);
                        let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_61.clone()).map(|_| V::Null)?;
                    } else {
                        if !(truthy(&(adapters::im_has(&(member_lit(&v_scope_2, "mergedSchema")?), &v_key, "mergedSchema.has")?))) {
                            crate::rt::put_v(&mut *v_port_63, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?);
                            let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_63.clone()).map(|_| V::Null)?;
                        }
                    }
                } else {
                    if (truthy(&(adapters::is_map_of(&v_value)?))) {
                        if (truthy(&(adapters::is_map_of(&*v_existingValue)?))) {
                            crate::rt::put_v(&mut *v_t_67, (adapters::lib_method("immutable.mergeDeep", &[v_existingValue.clone(), v_value.clone()], "existingValue.mergeDeep")?));
                        } else {
                            crate::rt::put_v(&mut *v_t_67, v_value.clone());
                        }
                        crate::rt::put_v(&mut *v_port_68, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_t_67.clone()], "mergedSchema.set")?);
                        let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_68.clone()).map(|_| V::Null)?;
                    } else {
                        crate::rt::put_v(&mut *v_port_69, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?);
                        let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_69.clone()).map(|_| V::Null)?;
                    }
                }
            } else {
                crate::rt::put_v(&mut *v_t_71, not(&V::Bool(truthy(&v_fallback))));
                if truthy(&not(&*v_t_71)) {
                    crate::rt::put_v(&mut *v_t_71, not(&V::Bool(truthy(&(adapters::im_has(&(member_lit(&v_scope_2, "mergedSchema")?), &v_key, "mergedSchema.has")?)))));
                }
                if (truthy(&*v_t_71)) {
                    crate::rt::put_v(&mut *v_port_72, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?);
                    let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_72.clone()).map(|_| V::Null)?;
                } else {
                    crate::rt::put_v(&mut *v_port_73, adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?);
                }
            }
        } else {
            if !(truthy(&(adapters::im_has(&(member_lit(&v_scope_2, "mergedSchema")?), &v_key, "mergedSchema.has")?))) {
                crate::rt::put_v(&mut *v_port_75, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "mergedSchema")?, v_key.clone(), v_value.clone()], "mergedSchema.set")?);
                let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_75.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_port_76, adapters::lib_method("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?);
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of getFields_combineSchema_lambda_24 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_getFields_combineSchema_lambda_24(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_getFields_combineSchema_lambda_24(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_allOf = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_allOfPart = V::Undef;
    let v_allOfPart: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_allOfPart) };
    if matches!(v_allOf, V::Undef) {
        crate::rt::put_v(&mut v_allOf, (adapters::port("immutable.List", &[], "List")?));
    }
    let mut v_port_2 = crate::rt::Lv::of(adapters::lib_method("immutable.asImmutable", &[v_allOfPart.clone()], "allOfPart.asImmutable")?);
    return Ok((adapters::lib_method("immutable.push", &[v_allOf.clone(), v_port_2.clone()], "allOf.push")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// getFields_combineSchema_lambda_24 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:458#getFields_combineSchema_lambda_24
pub fn p_getFields_combineSchema_lambda_24(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut v_allOf = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_allOfPart = V::Undef;
    let v_allOfPart: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_allOfPart) };
    if matches!(v_allOf, V::Undef) {
        crate::rt::put_v(&mut v_allOf, (adapters::port("immutable.List", &[], "List")?));
    }
    let mut v_port_2 = crate::rt::Lv::of(adapters::lib_method("immutable.asImmutable", &[v_allOfPart.clone()], "allOfPart.asImmutable")?);
    return Ok((adapters::lib_method("immutable.push", &[v_allOf.clone(), v_port_2.clone()], "allOf.push")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaResource_resourceFromSchema_lambda_7_lambda_27 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaResource_resourceFromSchema_lambda_7_lambda_27(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaResource_resourceFromSchema_lambda_7_lambda_27(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_ancestorSchema = V::Undef;
    let v_ancestorSchema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_ancestorSchema) };
    return Ok(v_ancestorSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaResource_resourceFromSchema_lambda_7_lambda_27 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:165#SchemaResource_resourceFromSchema_lambda_7_lambda_27
pub fn p_SchemaResource_resourceFromSchema_lambda_7_lambda_27(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_ancestorSchema = V::Undef;
    let v_ancestorSchema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_ancestorSchema) };
    return Ok(v_ancestorSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaResource_resourceFromSchema_lambda_8_lambda_28 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaResource_resourceFromSchema_lambda_8_lambda_28(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaResource_resourceFromSchema_lambda_8_lambda_28(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_1) };
    return Ok(member_lit(&v_scope_1, "refBranch")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaResource_resourceFromSchema_lambda_8_lambda_28 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:194#SchemaResource_resourceFromSchema_lambda_8_lambda_28
pub fn p_SchemaResource_resourceFromSchema_lambda_8_lambda_28(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_1) };
    return Ok(member_lit(&v_scope_1, "refBranch")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of beautify_beauty_lambda_29 (&std::rc::Rc<str>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_beautify_beauty_lambda_29(bound: &[V], a_0: &std::rc::Rc<str>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_beautify_beauty_lambda_29(bound, a_0)); }
    let ao_typed_args = [V::Str(a_0.clone())];
    let args: &[V] = &ao_typed_args;
    let v_s = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&(upper(&substring(v_s, &add(&n(0.0_f64), &n(1.0_f64))?, &n(1.0_f64))?)?), &(method_call(v_s, &crate::lit!("slice"), &[n(1.0_f64)], false, false, "s.slice")?))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// beautify_beauty_lambda_29 (packages/ui-schema/src/Utils/beautify/beautify.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/beautify/beautify.ts:52#beautify_beauty_lambda_29
pub fn p_beautify_beauty_lambda_29(bound: &[V], args: &[V]) -> R {
    let v_s = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&(upper(&substring(v_s, &add(&n(0.0_f64), &n(1.0_f64))?, &n(1.0_f64))?)?), &(method_call(v_s, &crate::lit!("slice"), &[n(1.0_f64)], false, false, "s.slice")?))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of mergeSchema_mergeSchema_lambda_14_lambda_30 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_mergeSchema_mergeSchema_lambda_14_lambda_30(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_mergeSchema_mergeSchema_lambda_14_lambda_30(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_prop: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_aProperties = V::Undef;
    let v_aProperties: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_aProperties) };
    let mut v_aProperty = crate::rt::Lv::of((adapters::im_get(&v_aProperties, &v_key, "aProperties.get")?));
    let mut v_t_4 = crate::rt::Lv::of((adapters::is_map_of(&*v_aProperty)?));
    if (truthy(&*v_t_4)) {
        crate::rt::put_v(&mut *v_t_4, (adapters::is_map_of(&v_prop)?));
    }
    if (truthy(&*v_t_4)) {
        return Ok((traced("mergeSchema_mergeSchema", &[v_aProperty.clone(), v_prop.clone()], p_mergeSchema_mergeSchema)?));
    } else {
        return Ok(v_prop.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// mergeSchema_mergeSchema_lambda_14_lambda_30 (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/mergeSchema/mergeSchema.ts:22#mergeSchema_mergeSchema_lambda_14_lambda_30
pub fn p_mergeSchema_mergeSchema_lambda_14_lambda_30(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_prop: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_aProperties = V::Undef;
    let v_aProperties: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_aProperties) };
    let mut v_aProperty = crate::rt::Lv::of((adapters::im_get(&v_aProperties, &v_key, "aProperties.get")?));
    let mut v_t_4 = crate::rt::Lv::of((adapters::is_map_of(&*v_aProperty)?));
    if (truthy(&*v_t_4)) {
        crate::rt::put_v(&mut *v_t_4, (adapters::is_map_of(&v_prop)?));
    }
    if (truthy(&*v_t_4)) {
        return Ok((traced("mergeSchema_mergeSchema", &[v_aProperty.clone(), v_prop.clone()], p_mergeSchema_mergeSchema)?));
    } else {
        return Ok(v_prop.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of walkBranch_makeBranch (&V, &V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_walkBranch_makeBranch(bound: &[V], a_0: &V, a_1: &V, a_2: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_walkBranch_makeBranch(bound, a_0, a_1, a_2)); }
    let ao_typed_args = [a_0.clone(), a_1.clone(), a_2.clone()];
    let args: &[V] = &ao_typed_args;
    let v_ancestor = args.get(0).unwrap_or(&V::Undef);
    let v_nestedLocKey = args.get(1).unwrap_or(&V::Undef);
    let v_nestedInstanceLocation = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::spread_src(&[member_lit(v_ancestor, "location")?], "ancestor.location")?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::loop_port("items", &[member_lit(v_ancestor, "instanceLocation")?], "ancestor.instanceLocation")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::loop_port("items", &[(*v_nestedInstanceLocation).clone()], "nestedInstanceLocation")?);
    return Ok(obj_lit(vec![("ancestor", proc_value(p_walkBranch_makeBranch_lambda_39, vec![(*v_ancestor).clone()], "ancestor")), ("dialect", member_lit(v_ancestor, "dialect")?), ("location", concat_then(&[v_port_1.clone()], [(*v_nestedLocKey).clone()])), ("instanceLocation", concatenate(&[v_port_2.clone(), v_port_3.clone()])), ("root", member_lit(v_ancestor, "root")?)]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// makeBranch (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:14#makeBranch
pub fn p_walkBranch_makeBranch(bound: &[V], args: &[V]) -> R {
    let v_ancestor = args.get(0).unwrap_or(&V::Undef);
    let v_nestedLocKey = args.get(1).unwrap_or(&V::Undef);
    let v_nestedInstanceLocation = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::spread_src(&[member_lit(v_ancestor, "location")?], "ancestor.location")?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::loop_port("items", &[member_lit(v_ancestor, "instanceLocation")?], "ancestor.instanceLocation")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::loop_port("items", &[(*v_nestedInstanceLocation).clone()], "nestedInstanceLocation")?);
    return Ok(obj_lit(vec![("ancestor", proc_value(p_walkBranch_makeBranch_lambda_39, vec![(*v_ancestor).clone()], "ancestor")), ("dialect", member_lit(v_ancestor, "dialect")?), ("location", concat_then(&[v_port_1.clone()], [(*v_nestedLocKey).clone()])), ("instanceLocation", concatenate(&[v_port_2.clone(), v_port_3.clone()])), ("root", member_lit(v_ancestor, "root")?)]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of walkBranch_addSchemaBranch_lambda_31 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_walkBranch_addSchemaBranch_lambda_31(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_walkBranch_addSchemaBranch_lambda_31(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    return Ok(v_schema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// walkBranch_addSchemaBranch_lambda_31 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:49#walkBranch_addSchemaBranch_lambda_31
pub fn p_walkBranch_addSchemaBranch_lambda_31(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    return Ok(v_schema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_getFields_lambda_20_lambda_32 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:107#getFields_getFields_lambda_20_lambda_32
pub fn p_getFields_getFields_lambda_20_lambda_32(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_acc: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_schema: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let v_i: &V = (if bound.is_empty() { args.get(2) } else { args.get(2) }).unwrap_or(&ao_undef);
    let mut ao_h_options = V::Undef;
    let v_options: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_options) };
    let mut v_r_1 = crate::rt::Lv::of(traced("getFields_resolveSchema", &[v_schema.clone(), v_options.clone()], p_getFields_resolveSchema)?);
    if (kind_is(&*v_r_1, "error")) {
        return Ok(v_r_1.clone());
    } else {
        return Ok((adapters::lib_method("immutable.set", &[v_acc.clone(), v_i.clone(), v_r_1.clone()], "acc.set")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_getFields_lambda_20_lambda_33 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:132#getFields_getFields_lambda_20_lambda_33
pub fn p_getFields_getFields_lambda_20_lambda_33(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_acc: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_schema: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(2) } else { args.get(2) }).unwrap_or(&ao_undef);
    let mut ao_h_options = V::Undef;
    let v_options: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_options) };
    let mut v_r_1 = crate::rt::Lv::of(traced("getFields_resolveSchema", &[v_schema.clone(), v_options.clone()], p_getFields_resolveSchema)?);
    if (kind_is(&*v_r_1, "error")) {
        return Ok(v_r_1.clone());
    } else {
        return Ok((adapters::lib_method("immutable.set", &[v_acc.clone(), v_key.clone(), v_r_1.clone()], "acc.set")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_getFields_lambda_20_lambda_34 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:151#getFields_getFields_lambda_20_lambda_34
pub fn p_getFields_getFields_lambda_20_lambda_34(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_acc: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_schema: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(2) } else { args.get(2) }).unwrap_or(&ao_undef);
    let mut ao_h_options = V::Undef;
    let v_options: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_options) };
    let mut v_r_1 = crate::rt::Lv::of(traced("getFields_resolveSchema", &[v_schema.clone(), v_options.clone()], p_getFields_resolveSchema)?);
    if (kind_is(&*v_r_1, "error")) {
        return Ok(v_r_1.clone());
    } else {
        return Ok((adapters::lib_method("immutable.set", &[v_acc.clone(), v_key.clone(), v_r_1.clone()], "acc.set")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_getFields_lambda_21_lambda_35 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:207#getFields_getFields_lambda_21_lambda_35
pub fn p_getFields_getFields_lambda_21_lambda_35(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_acc: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_schema: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let v_i: &V = (if bound.is_empty() { args.get(2) } else { args.get(2) }).unwrap_or(&ao_undef);
    let mut ao_h_options = V::Undef;
    let v_options: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_options) };
    let mut v_r_1 = crate::rt::Lv::of(traced("getFields_resolveSchema", &[v_schema.clone(), v_options.clone()], p_getFields_resolveSchema)?);
    if (kind_is(&*v_r_1, "error")) {
        return Ok(v_r_1.clone());
    } else {
        return Ok((adapters::lib_method("immutable.set", &[v_acc.clone(), v_i.clone(), v_r_1.clone()], "acc.set")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_getFields_lambda_21_lambda_36 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:222#getFields_getFields_lambda_21_lambda_36
pub fn p_getFields_getFields_lambda_21_lambda_36(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_acc: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_schema: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(2) } else { args.get(2) }).unwrap_or(&ao_undef);
    let mut ao_h_options = V::Undef;
    let v_options: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_options) };
    let mut v_r_1 = crate::rt::Lv::of(traced("getFields_resolveSchema", &[v_schema.clone(), v_options.clone()], p_getFields_resolveSchema)?);
    if (kind_is(&*v_r_1, "error")) {
        return Ok(v_r_1.clone());
    } else {
        return Ok((adapters::lib_method("immutable.set", &[v_acc.clone(), v_key.clone(), v_r_1.clone()], "acc.set")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of getFields_combineSchema_lambda_23_lambda_37 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_getFields_combineSchema_lambda_23_lambda_37(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_getFields_combineSchema_lambda_23_lambda_37(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_mutableProperties: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_value) };
    let mut ao_h_key = V::Undef;
    let v_key: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_key) };
    let mut ao_h_allOfPart = V::Undef;
    let v_allOfPart: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_allOfPart) };
    let mut v_port_1 = crate::rt::Lv::of(adapters::walk_direct("immutable.forEach", &v_value.clone(), p_getFields_combineSchema_lambda_23_lambda_37_lambda_40, &[v_mutableProperties.clone(), v_key.clone(), v_allOfPart.clone()], &[], "value.forEach")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// getFields_combineSchema_lambda_23_lambda_37 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:327#getFields_combineSchema_lambda_23_lambda_37
pub fn p_getFields_combineSchema_lambda_23_lambda_37(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_mutableProperties: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_value) };
    let mut ao_h_key = V::Undef;
    let v_key: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_key) };
    let mut ao_h_allOfPart = V::Undef;
    let v_allOfPart: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_allOfPart) };
    let mut v_port_1 = crate::rt::Lv::of(adapters::walk_direct("immutable.forEach", &v_value.clone(), p_getFields_combineSchema_lambda_23_lambda_37_lambda_40, &[v_mutableProperties.clone(), v_key.clone(), v_allOfPart.clone()], &[], "value.forEach")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of getFields_combineSchema_lambda_23_lambda_38 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_getFields_combineSchema_lambda_23_lambda_38(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_getFields_combineSchema_lambda_23_lambda_38(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_subValue: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_subKeyword: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_baseItems = V::Undef;
    let v_baseItems: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_baseItems) };
    let mut ao_h_allOfPartItems = V::Undef;
    let v_allOfPartItems: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_allOfPartItems) };
    let mut ao_h_scope_2 = V::Undef;
    let v_scope_2: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_scope_2) };
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::im_has(&v_baseItems, &v_subKeyword, "baseItems.has")?))) {
        crate::rt::put_v(&mut *v_port_2, adapters::lib_method("immutable.setIn", &[member_lit(&v_scope_2, "mergedSchema")?, arr(vec![crate::lit!("items"), v_subKeyword.clone()]), v_subValue.clone()], "mergedSchema.setIn")?);
        let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_2.clone()).map(|_| V::Null)?;
    } else {
        crate::rt::put_v(&mut *v_port_3, adapters::lib_method("immutable.set", &[v_allOfPartItems.clone(), v_subKeyword.clone(), v_subValue.clone()], "allOfPartItems.set")?);
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// getFields_combineSchema_lambda_23_lambda_38 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:364#getFields_combineSchema_lambda_23_lambda_38
pub fn p_getFields_combineSchema_lambda_23_lambda_38(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_subValue: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_subKeyword: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_baseItems = V::Undef;
    let v_baseItems: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_baseItems) };
    let mut ao_h_allOfPartItems = V::Undef;
    let v_allOfPartItems: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_allOfPartItems) };
    let mut ao_h_scope_2 = V::Undef;
    let v_scope_2: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_scope_2) };
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::im_has(&v_baseItems, &v_subKeyword, "baseItems.has")?))) {
        crate::rt::put_v(&mut *v_port_2, adapters::lib_method("immutable.setIn", &[member_lit(&v_scope_2, "mergedSchema")?, arr(vec![crate::lit!("items"), v_subKeyword.clone()]), v_subValue.clone()], "mergedSchema.setIn")?);
        let _ = put(&v_scope_2, &crate::lit!("mergedSchema"), v_port_2.clone()).map(|_| V::Null)?;
    } else {
        crate::rt::put_v(&mut *v_port_3, adapters::lib_method("immutable.set", &[v_allOfPartItems.clone(), v_subKeyword.clone(), v_subValue.clone()], "allOfPartItems.set")?);
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of walkBranch_makeBranch_lambda_39 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_walkBranch_makeBranch_lambda_39(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_walkBranch_makeBranch_lambda_39(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_ancestor = V::Undef;
    let v_ancestor: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_ancestor) };
    return Ok(v_ancestor.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// walkBranch_makeBranch_lambda_39 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:20#walkBranch_makeBranch_lambda_39
pub fn p_walkBranch_makeBranch_lambda_39(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_ancestor = V::Undef;
    let v_ancestor: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_ancestor) };
    return Ok(v_ancestor.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of getFields_combineSchema_lambda_23_lambda_37_lambda_40 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_getFields_combineSchema_lambda_23_lambda_37_lambda_40(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_getFields_combineSchema_lambda_23_lambda_37_lambda_40(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_propValue: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_propKey: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_mutableProperties = V::Undef;
    let v_mutableProperties: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_mutableProperties) };
    let mut ao_h_key = V::Undef;
    let v_key: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_key) };
    let mut ao_h_allOfPart = V::Undef;
    let v_allOfPart: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_allOfPart) };
    let mut v_existingProp = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::is_map_of(&v_propValue)?))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_existingProp, (adapters::im_get(&v_mutableProperties, &v_propKey, "mutableProperties.get")?));
        crate::rt::put_v(&mut *v_t_4, not(&V::Bool(truthy(&*v_existingProp))));
        if truthy(&not(&*v_t_4)) {
            crate::rt::put_v(&mut *v_t_4, not(&V::Bool(truthy(&(adapters::is_map_of(&*v_existingProp)?)))));
        }
        if (truthy(&*v_t_4)) {
            crate::rt::put_v(&mut *v_port_5, adapters::lib_method("immutable.set", &[v_mutableProperties.clone(), v_propKey.clone(), v_propValue.clone()], "mutableProperties.set")?);
        } else {
            if !(truthy(&(adapters::walk_direct("immutable.some", &(adapters::lib_method("immutable.keySeq", &[v_propValue.clone()], "propValue.keySeq")?), p_getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_41, &[v_existingProp.clone()], &[], "")?))) {
                crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.merge", &[v_existingProp.clone(), v_propValue.clone()], "existingProp.merge")?);
                crate::rt::put_v(&mut *v_port_9, adapters::lib_method("immutable.set", &[v_mutableProperties.clone(), v_propKey.clone(), v_port_8.clone()], "mutableProperties.set")?);
            } else {
                crate::rt::put_v(&mut *v_port_10, adapters::lib_method("immutable.update", &[v_allOfPart.clone(), crate::lit!("properties"), proc_value(p_getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_42, vec![v_propKey.clone(), v_propValue.clone()], "")], "allOfPart.update")?);
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// getFields_combineSchema_lambda_23_lambda_37_lambda_40 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:328#getFields_combineSchema_lambda_23_lambda_37_lambda_40
pub fn p_getFields_combineSchema_lambda_23_lambda_37_lambda_40(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_propValue: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_propKey: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_mutableProperties = V::Undef;
    let v_mutableProperties: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_mutableProperties) };
    let mut ao_h_key = V::Undef;
    let v_key: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_key) };
    let mut ao_h_allOfPart = V::Undef;
    let v_allOfPart: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_allOfPart) };
    let mut v_existingProp = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::is_map_of(&v_propValue)?))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_existingProp, (adapters::im_get(&v_mutableProperties, &v_propKey, "mutableProperties.get")?));
        crate::rt::put_v(&mut *v_t_4, not(&V::Bool(truthy(&*v_existingProp))));
        if truthy(&not(&*v_t_4)) {
            crate::rt::put_v(&mut *v_t_4, not(&V::Bool(truthy(&(adapters::is_map_of(&*v_existingProp)?)))));
        }
        if (truthy(&*v_t_4)) {
            crate::rt::put_v(&mut *v_port_5, adapters::lib_method("immutable.set", &[v_mutableProperties.clone(), v_propKey.clone(), v_propValue.clone()], "mutableProperties.set")?);
        } else {
            if !(truthy(&(adapters::walk_direct("immutable.some", &(adapters::lib_method("immutable.keySeq", &[v_propValue.clone()], "propValue.keySeq")?), p_getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_41, &[v_existingProp.clone()], &[], "")?))) {
                crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.merge", &[v_existingProp.clone(), v_propValue.clone()], "existingProp.merge")?);
                crate::rt::put_v(&mut *v_port_9, adapters::lib_method("immutable.set", &[v_mutableProperties.clone(), v_propKey.clone(), v_port_8.clone()], "mutableProperties.set")?);
            } else {
                crate::rt::put_v(&mut *v_port_10, adapters::lib_method("immutable.update", &[v_allOfPart.clone(), crate::lit!("properties"), proc_value(p_getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_42, vec![v_propKey.clone(), v_propValue.clone()], "")], "allOfPart.update")?);
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_41 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_41(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_41(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_key: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_existingProp = V::Undef;
    let v_existingProp: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_existingProp) };
    return Ok((adapters::im_has(&v_existingProp, &v_key, "existingProp.has")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_41 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:338#getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_41
pub fn p_getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_41(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_key: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_existingProp = V::Undef;
    let v_existingProp: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_existingProp) };
    return Ok((adapters::im_has(&v_existingProp, &v_key, "existingProp.has")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_42 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_42(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_42(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_properties: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_propKey = V::Undef;
    let v_propKey: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_propKey) };
    let mut ao_h_propValue = V::Undef;
    let v_propValue: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_propValue) };
    let mut v_t_3 = crate::rt::Lv::undef();
    if (truthy(&(adapters::is_map_of(&v_properties)?))) {
        crate::rt::put_v(&mut *v_t_3, v_properties.clone());
    } else {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.OrderedMap", &[], "OrderedMap")?));
    }
    return Ok((adapters::lib_method("immutable.set", &[v_t_3.clone(), v_propKey.clone(), v_propValue.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_42 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:345#getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_42
pub fn p_getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_42(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_properties: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_propKey = V::Undef;
    let v_propKey: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_propKey) };
    let mut ao_h_propValue = V::Undef;
    let v_propValue: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_propValue) };
    let mut v_t_3 = crate::rt::Lv::undef();
    if (truthy(&(adapters::is_map_of(&v_properties)?))) {
        crate::rt::put_v(&mut *v_t_3, v_properties.clone());
    } else {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.OrderedMap", &[], "OrderedMap")?));
    }
    return Ok((adapters::lib_method("immutable.set", &[v_t_3.clone(), v_propKey.clone(), v_propValue.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_findBranch_lambda_43 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:52#SchemaResource_findBranch_lambda_43
pub fn p_SchemaResource_findBranch_lambda_43(bound: &[V], args: &[V]) -> R {
    let v_branch = args.get(0).unwrap_or(&V::Undef);
    let v_key = args.get(1).unwrap_or(&V::Undef);
    let mut v_b = crate::rt::Lv::of((*v_branch).clone());
    if (!(type_is(&*v_b, "object")) || !(truthy(&(if ((strict_eq(&*v_b, &V::Null)) || matches!(*v_b, V::Undef)) { V::Undef } else { member_lit(&*v_b, "children")? })))) {
        return Ok(V::Undef);
    } else {
        return Ok((method_call(&member_lit(&*v_b, "children")?, &crate::lit!("get"), &[(*v_key).clone()], false, false, "b.children.get")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_44 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:92#SchemaResource_resourceFromSchema_lambda_44
pub fn p_SchemaResource_resourceFromSchema_lambda_44(bound: &[V], args: &[V]) -> R {
    let v_rootSchema = args.get(0).unwrap_or(&V::Undef);
    return Ok((*v_rootSchema).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_45 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:97#SchemaResource_resourceFromSchema_lambda_45
pub fn p_SchemaResource_resourceFromSchema_lambda_45(bound: &[V], args: &[V]) -> R {
    let v_scope_1 = args.get(0).unwrap_or(&V::Undef);
    return Ok(member_lit(v_scope_1, "schemaBranch")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_46 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:107#SchemaResource_resourceFromSchema_lambda_46
pub fn p_SchemaResource_resourceFromSchema_lambda_46(bound: &[V], args: &[V]) -> R {
    let v_canonical = args.get(0).unwrap_or(&V::Undef);
    let v_context = args.get(1).unwrap_or(&V::Undef);
    let v_scope_1 = args.get(2).unwrap_or(&V::Undef);
    let mut v_opt_2 = crate::rt::Lv::undef();
    if truthy(&has_property(&member_lit(&member_lit(v_scope_1, "resource")?, "schemas")?, v_canonical)?) {
        return Ok(member(&member_lit(&member_lit(v_scope_1, "resource")?, "schemas")?, v_canonical)?);
    } else {
        if ((truthy(&(member_lit(v_context, "resources")?))) && truthy(&has_property(&member_lit(v_context, "resources")?, v_canonical)?)) {
            crate::rt::put_v(&mut *v_opt_2, member(&member_lit(v_context, "resources")?, v_canonical)?);
            return Ok((if ((strict_eq(&*v_opt_2, &V::Null)) || matches!(*v_opt_2, V::Undef)) { V::Undef } else { member_lit(&*v_opt_2, "branch")? }));
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_47 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:121#SchemaResource_resourceFromSchema_lambda_47
pub fn p_SchemaResource_resourceFromSchema_lambda_47(bound: &[V], args: &[V]) -> R {
    let v_canonicalRef = args.get(0).unwrap_or(&V::Undef);
    let v_getSchema = args.get(1).unwrap_or(&V::Undef);
    let v_scope_1 = args.get(2).unwrap_or(&V::Undef);
    let mut v_r_3 = crate::rt::Lv::undef();
    let mut v_baseBranch = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_refBranch_1 = crate::rt::Lv::of((call_text(v_getSchema, &[(*v_canonicalRef).clone()], "getSchema")?));
    if !(truthy(&*v_refBranch_1)) {
        crate::rt::put_v(&mut *v_r_3, traced("Canonical_getBaseUrl", &[(*v_canonicalRef).clone()], p_Canonical_getBaseUrl)?);
        crate::rt::put_v(&mut *v_baseBranch, (call_text(v_getSchema, &[((if (truthy(&*v_r_3)) { v_r_3.clone() } else { crate::lit!("#") }))], "getSchema")?));
        if (truthy(&*v_baseBranch)) {
            crate::rt::put_v(&mut *v_t_5, (if ((strict_eq(&split(v_canonicalRef, &crate::lit!("#"))?, &V::Null)) || matches!(split(v_canonicalRef, &crate::lit!("#"))?, V::Undef)) { V::Undef } else { (if ((strict_eq(&member(&split(v_canonicalRef, &crate::lit!("#"))?, &n(1.0_f64))?, &V::Null)) || matches!(member(&split(v_canonicalRef, &crate::lit!("#"))?, &n(1.0_f64))?, V::Undef)) { V::Undef } else { member(&split(&member(&split(v_canonicalRef, &crate::lit!("#"))?, &n(1.0_f64))?, &crate::lit!("\\?"))?, &n(0.0_f64))? }) }));
            crate::rt::put_v(&mut *v_refBranch_1, (traced("SchemaResource_findBranch", &[((if (truthy(&*v_t_5)) { v_t_5.clone() } else { crate::lit!("") })), v_baseBranch.clone()], p_SchemaResource_findBranch)?));
        }
    }
    return Ok(v_refBranch_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_48 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:149#SchemaResource_resourceFromSchema_lambda_48
pub fn p_SchemaResource_resourceFromSchema_lambda_48(bound: &[V], args: &[V]) -> R {
    let v_locBranch = args.get(0).unwrap_or(&V::Undef);
    let v_open = args.get(1).unwrap_or(&V::Undef);
    let mut v_called_1 = crate::rt::Lv::of(method_call(v_open, &crate::lit!("push"), &[(*v_locBranch).clone()], false, false, "open.push")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_49 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:152#SchemaResource_resourceFromSchema_lambda_49
pub fn p_SchemaResource_resourceFromSchema_lambda_49(bound: &[V], args: &[V]) -> R {
    let v_canonicalRef = args.get(0).unwrap_or(&V::Undef);
    let v_currentBranch = args.get(1).unwrap_or(&V::Undef);
    let v_refs = args.get(2).unwrap_or(&V::Undef);
    let mut v_called_3 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_called_7 = crate::rt::Lv::undef();
    let mut v_opt_12 = crate::rt::Lv::undef();
    let mut v_ancestorSchema = crate::rt::Lv::undef();
    let mut v_opt_14 = crate::rt::Lv::undef();
    let mut v_called_13 = crate::rt::Lv::undef();
    let mut v_reverseKeys = crate::rt::Lv::of((method_call(&(method_call(&member_lit(v_currentBranch, "location")?, &crate::lit!("slice"), &[], false, false, "currentBranch.location.slice")?), &crate::lit!("reverse"), &[], false, false, "")?));
    let mut v_keys = crate::rt::Lv::of(arr(vec![]));
    if ((strict_eq(&member_lit(v_currentBranch, "ancestor")?, &V::Null)) || matches!(member_lit(v_currentBranch, "ancestor")?, V::Undef)) {
        crate::rt::put_v(&mut *v_called_3, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_3, method_call(v_currentBranch, &crate::lit!("ancestor"), &[], false, true, "currentBranch.ancestor")?);
    }
    let mut v_selfBranch = crate::rt::Lv::of(v_called_3.clone());
    let mut ao_it_port_4 = adapters::for_of(&[v_reverseKeys.clone()], "reverseKeys")?;
    while let Some(ao_x) = ao_it_port_4.next_value()? {
        crate::rt::put_v(&mut *v_called_6, method_call(&*v_keys, &crate::lit!("push"), &[(ao_x)], false, false, "keys.push")?);
        if (strict_eq(&(if ((strict_eq(&*v_selfBranch, &V::Null)) || matches!(*v_selfBranch, V::Undef)) { V::Undef } else { member_lit(&*v_selfBranch, "type")? }), &crate::lit!("schema"))) {
            if ((strict_eq(&member_lit(&*v_selfBranch, "value")?, &V::Null)) || matches!(member_lit(&*v_selfBranch, "value")?, V::Undef)) {
                crate::rt::put_v(&mut *v_called_7, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_called_7, method_call(&*v_selfBranch, &crate::lit!("value"), &[], false, true, "selfBranch.value")?);
            }
            if ((strict_eq(&*v_called_7, &V::Null)) || matches!(*v_called_7, V::Undef)) {
                crate::rt::put_v(&mut *v_opt_12, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_opt_12, (method_call(&*v_called_7, &crate::lit!("setIn"), &[concat_then(&[(adapters::spread_src(&[(or_not_iterable(method_call(&(method_call(&*v_keys, &crate::lit!("slice"), &[], false, false, "keys.slice")?), &crate::lit!("reverse"), &[], false, false, ""))?)], "")?)], [crate::lit!("$ref")]), (*v_canonicalRef).clone()], true, false, "")?));
            }
            crate::rt::put_v(&mut *v_ancestorSchema, v_opt_12.clone());
            if (truthy(&*v_ancestorSchema)) {
                let _ = put(&*v_selfBranch, &crate::lit!("value"), proc_value(p_SchemaResource_resourceFromSchema_lambda_49_lambda_77, vec![v_ancestorSchema.clone()], "")).map(|_| V::Null)?;
            }
        }
        if ((strict_eq(&*v_selfBranch, &V::Null)) || matches!(*v_selfBranch, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_14, V::Undef);
        } else {
            if ((strict_eq(&member_lit(&*v_selfBranch, "ancestor")?, &V::Null)) || matches!(member_lit(&*v_selfBranch, "ancestor")?, V::Undef)) {
                crate::rt::put_v(&mut *v_called_13, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_called_13, method_call(&*v_selfBranch, &crate::lit!("ancestor"), &[], true, true, "selfBranch?.ancestor")?);
            }
            crate::rt::put_v(&mut *v_opt_14, v_called_13.clone());
        }
        crate::rt::put_v(&mut *v_selfBranch, v_opt_14.clone());
        continue;
    }
    let mut v_was_15 = crate::rt::Lv::of(member(v_refs, v_canonicalRef)?);
    if !(truthy(&*v_was_15)) {
        crate::rt::put_v(&mut *v_was_15, arr(vec![]));
        let _ = put(v_refs, v_canonicalRef, v_was_15.clone()).map(|_| V::Null)?;
    }
    let mut v_called_16 = crate::rt::Lv::of(method_call(&member(v_refs, v_canonicalRef)?, &crate::lit!("push"), &[(*v_currentBranch).clone()], false, false, "")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_50 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:193#SchemaResource_resourceFromSchema_lambda_50
pub fn p_SchemaResource_resourceFromSchema_lambda_50(bound: &[V], args: &[V]) -> R {
    let v_dependentBranch = args.get(0).unwrap_or(&V::Undef);
    let v_canonicalRef = args.get(1).unwrap_or(&V::Undef);
    let v_scope_1 = args.get(2).unwrap_or(&V::Undef);
    let _ = put(v_dependentBranch, &crate::lit!("reference"), proc_value(p_SchemaResource_resourceFromSchema_lambda_50_lambda_78, vec![(*v_scope_1).clone()], "")).map(|_| V::Null)?;
    let mut v_called_1 = crate::rt::Lv::of(method_call(&member(&member_lit(&member_lit(v_scope_1, "resource")?, "refs")?, v_canonicalRef)?, &crate::lit!("push"), &[(*v_dependentBranch).clone()], false, false, "")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_walkBranch_lambda_74 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:140#walkBranch_walkBranch_lambda_74
pub fn p_walkBranch_walkBranch_lambda_74(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_canonicalRef = args.get(1).unwrap_or(&V::Undef);
    return Ok((adapters::lib_method("immutable.set", &[(*v_schema).clone(), crate::lit!("$ref"), (*v_canonicalRef).clone()], "schema.set")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_walkBranch_lambda_75 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:222#walkBranch_walkBranch_lambda_75
pub fn p_walkBranch_walkBranch_lambda_75(bound: &[V], args: &[V]) -> R {
    let v_keyword = args.get(0).unwrap_or(&V::Undef);
    let v_schema = args.get(1).unwrap_or(&V::Undef);
    let v_branch = args.get(2).unwrap_or(&V::Undef);
    let v_context = args.get(3).unwrap_or(&V::Undef);
    let v_onSchema = args.get(4).unwrap_or(&V::Undef);
    let mut v_collectionBranch = crate::rt::Lv::undef();
    let mut v_was_3 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_done_11 = crate::rt::Lv::undef();
    let mut v_part_12 = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_nestedKey = crate::rt::Lv::undef();
    let mut v_part_14 = crate::rt::Lv::undef();
    let mut v_port_15 = crate::rt::Lv::undef();
    let mut v_nestedSchema = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_r_17 = crate::rt::Lv::undef();
    let mut v_called_18 = crate::rt::Lv::undef();
    if (truthy(&(adapters::im_get(&(*v_schema), &(*v_keyword), "schema.get")?))) {
        crate::rt::put_v(&mut *v_collectionBranch, (p_walkBranch_addBranch(&[], &[(*v_branch).clone(), (*v_keyword).clone(), arr(vec![])])?));
        crate::rt::put_v(&mut *v_was_3, member_lit(&*v_collectionBranch, "children")?);
        if !(truthy(&*v_was_3)) {
            crate::rt::put_v(&mut *v_was_3, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(&*v_collectionBranch, &crate::lit!("children"), v_was_3.clone()).map(|_| V::Null)?;
        }
        let mut ao_it_port_7 = adapters::for_of(&[(or_not_iterable(adapters::lib_method("immutable.entries", &[(adapters::im_get(&(*v_schema), &(*v_keyword), "schema.get")?)], ""))?)], "")?;
        while let Some(ao_x) = ao_it_port_7.next_value()? {
            crate::rt::put_v(&mut *v_port_10, adapters::loop_port("iterator", &[(ao_x)], "")?);
            crate::rt::put_v(&mut *v_done_11, V::Bool(false));
            crate::rt::put_v(&mut *v_part_12, V::Undef);
            if truthy(&not(&*v_done_11)) {
                crate::rt::put_v(&mut *v_port_13, adapters::loop_port("next", &[v_port_10.clone()], "")?);
                if truthy(&member_lit(&*v_port_13, "done")?) {
                    crate::rt::put_v(&mut *v_done_11, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_12, member_lit(&*v_port_13, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedKey, v_part_12.clone());
            crate::rt::put_v(&mut *v_part_14, V::Undef);
            if truthy(&not(&*v_done_11)) {
                crate::rt::put_v(&mut *v_port_15, adapters::loop_port("next", &[v_port_10.clone()], "")?);
                if truthy(&member_lit(&*v_port_15, "done")?) {
                    crate::rt::put_v(&mut *v_done_11, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_part_14, member_lit(&*v_port_15, "value")?);
                }
            }
            crate::rt::put_v(&mut *v_nestedSchema, v_part_14.clone());
            if truthy(&not(&*v_done_11)) {
                crate::rt::put_v(&mut *v_port_16, adapters::port("js.iteratorClose", &[v_port_10.clone()], "")?);
            }
            crate::rt::put_v(&mut *v_r_17, p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member_lit(v_branch, "canonical")?, v_nestedKey.clone(), arr(vec![]), v_nestedSchema.clone(), (*v_context).clone()])?);
            if (kind_is(&*v_r_17, "error")) {
            } else {
                crate::rt::put_v(&mut *v_called_18, call_text(v_onSchema, &[(v_r_17.clone())], "onSchema")?);
                continue;
            }
            return Ok(v_r_17.clone());
            break;
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_walkBranch_lambda_76 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:247#walkBranch_walkBranch_lambda_76
pub fn p_walkBranch_walkBranch_lambda_76(bound: &[V], args: &[V]) -> R {
    let v_keyword = args.get(0).unwrap_or(&V::Undef);
    let v_schema = args.get(1).unwrap_or(&V::Undef);
    let v_branch = args.get(2).unwrap_or(&V::Undef);
    let v_context = args.get(3).unwrap_or(&V::Undef);
    let v_onSchema = args.get(4).unwrap_or(&V::Undef);
    let mut v_was_2 = crate::rt::Lv::undef();
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_called_5 = crate::rt::Lv::undef();
    let mut v_keywordSchema = crate::rt::Lv::of((adapters::im_get(&(*v_schema), &(*v_keyword), "schema.get")?));
    if ((truthy(&*v_keywordSchema)) && (type_is(&*v_keywordSchema, "object"))) {
        crate::rt::put_v(&mut *v_was_2, member_lit(v_branch, "children")?);
        if !(truthy(&*v_was_2)) {
            crate::rt::put_v(&mut *v_was_2, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(v_branch, &crate::lit!("children"), v_was_2.clone()).map(|_| V::Null)?;
        }
        crate::rt::put_v(&mut *v_r_4, p_walkBranch_addSchemaBranch(&[], &[(*v_branch).clone(), member_lit(v_branch, "canonical")?, (*v_keyword).clone(), arr(vec![]), v_keywordSchema.clone(), (*v_context).clone()])?);
        if (kind_is(&*v_r_4, "error")) {
            return Ok(v_r_4.clone());
        } else {
            crate::rt::put_v(&mut *v_called_5, call_text(v_onSchema, &[(v_r_4.clone())], "onSchema")?);
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaResource_resourceFromSchema_lambda_49_lambda_77 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaResource_resourceFromSchema_lambda_49_lambda_77(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaResource_resourceFromSchema_lambda_49_lambda_77(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_ancestorSchema = V::Undef;
    let v_ancestorSchema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_ancestorSchema) };
    return Ok(v_ancestorSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaResource_resourceFromSchema_lambda_49_lambda_77 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:165#SchemaResource_resourceFromSchema_lambda_49_lambda_77
pub fn p_SchemaResource_resourceFromSchema_lambda_49_lambda_77(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_ancestorSchema = V::Undef;
    let v_ancestorSchema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_ancestorSchema) };
    return Ok(v_ancestorSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaResource_resourceFromSchema_lambda_50_lambda_78 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaResource_resourceFromSchema_lambda_50_lambda_78(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaResource_resourceFromSchema_lambda_50_lambda_78(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_1) };
    return Ok(member_lit(&v_scope_1, "refBranch")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaResource_resourceFromSchema_lambda_50_lambda_78 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:194#SchemaResource_resourceFromSchema_lambda_50_lambda_78
pub fn p_SchemaResource_resourceFromSchema_lambda_50_lambda_78(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_1) };
    return Ok(member_lit(&v_scope_1, "refBranch")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_addSchemaBranch_lambda_82 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:49#walkBranch_addSchemaBranch_lambda_82
pub fn p_walkBranch_addSchemaBranch_lambda_82(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    return Ok((*v_schema).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_makeBranch_lambda_84 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:20#walkBranch_makeBranch_lambda_84
pub fn p_walkBranch_makeBranch_lambda_84(bound: &[V], args: &[V]) -> R {
    let v_ancestor = args.get(0).unwrap_or(&V::Undef);
    return Ok((*v_ancestor).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {

        _ => crate::by_name!(process_by_name(id), None),
    }
}
/// every other process by its model id (the runtime's "by-name" feature)
fn process_by_name(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "CommonTypings_isSomeSchema" => Some((p_CommonTypings_isSomeSchema as ProcFn, &["schema"])),
        "createMap_fromJSOrderedStrict" => Some((p_createMap_fromJSOrderedStrict as ProcFn, &["js"])),
        "createMap_createOrderedStrict" => Some((p_createMap_createOrderedStrict as ProcFn, &["data"])),
        "createMap_createOrderedMapStrict" => Some((p_createMap_createOrderedMapStrict as ProcFn, &["data"])),
        "createMap_createMapStrict" => Some((p_createMap_createMapStrict as ProcFn, &["data"])),
        "createMap_fromJSOrdered" => Some((p_createMap_fromJSOrdered as ProcFn, &["js"])),
        "createMap_createOrdered" => Some((p_createMap_createOrdered as ProcFn, &["data"])),
        "createMap_createOrderedMap" => Some((p_createMap_createOrderedMap as ProcFn, &["data"])),
        "createMap_createMap" => Some((p_createMap_createMap as ProcFn, &["data"])),
        "getTranslatableEnum_getTranslatableEnum" => Some((p_getTranslatableEnum_getTranslatableEnum as ProcFn, &["value"])),
        "matchWidget_matchWidget" => Some((p_matchWidget_matchWidget as ProcFn, &["arg_0"])),
        "ErrorNoWidgetMatches_ErrorNoWidgetMatches_super" => Some((p_ErrorNoWidgetMatches_ErrorNoWidgetMatches_super as ProcFn, &["scope", "widgetId"])),
        "ErrorNoWidgetMatches_ErrorNoWidgetMatches_init" => Some((p_ErrorNoWidgetMatches_ErrorNoWidgetMatches_init as ProcFn, &["this", "scope", "widgetId"])),
        "SchemaPluginStack_SchemaPluginStack" => Some((p_SchemaPluginStack_SchemaPluginStack as ProcFn, &["props", "schemaPlugins"])),
        "SchemaResource_findBranch" => Some((p_SchemaResource_findBranch as ProcFn, &["schemaLocationPointer", "branch"])),
        "SchemaResource_resourceFromSchema" => Some((p_SchemaResource_resourceFromSchema as ProcFn, &["schema", "context"])),
        "Canonical_getBaseUrl" => Some((p_Canonical_getBaseUrl as ProcFn, &["url"])),
        "Canonical_resolveCanonicalId" => Some((p_Canonical_resolveCanonicalId as ProcFn, &["arg_0"])),
        "Canonical_makeCanonical" => Some((p_Canonical_makeCanonical as ProcFn, &["arg_0"])),
        "schemaTypeIs_schemaTypeIs" => Some((p_schemaTypeIs_schemaTypeIs as ProcFn, &["isType", "expectedType"])),
        "schemaTypeIs_schemaTypeIsNumeric" => Some((p_schemaTypeIs_schemaTypeIsNumeric as ProcFn, &["type"])),
        "schemaTypeIs_schemaTypeIsAny" => Some((p_schemaTypeIs_schemaTypeIsAny as ProcFn, &["isType", "expectedTypes"])),
        "schemaTypeIsDistinct_schemaTypeIsDistinct" => Some((p_schemaTypeIsDistinct_schemaTypeIsDistinct as ProcFn, &["isType", "expectedType", "ignoreTypes"])),
        "schemaTypeToDistinct_schemaTypeToDistinct" => Some((p_schemaTypeToDistinct_schemaTypeToDistinct as ProcFn, &["schemaType", "noInputTypes"])),
        "makeTranslator_makeTranslator" => Some((p_makeTranslator_makeTranslator as ProcFn, &["dictionary", "locale"])),
        "TranslatorRelative_getSchemaTranslationRelative" => Some((p_TranslatorRelative_getSchemaTranslationRelative as ProcFn, &["schema", "context", "locale"])),
        "TranslatorRelative_translatorRelative" => Some((p_TranslatorRelative_translatorRelative as ProcFn, &["_text", "context", "schema"])),
        "beautify_beautifyKey" => Some((p_beautify_beautifyKey as ProcFn, &["name", "tt"])),
        "getSchema_getSchemaId" => Some((p_getSchema_getSchemaId as ProcFn, &["schema"])),
        "isEqual_isEqual" => Some((p_isEqual_isEqual as ProcFn, &["a", "b"])),
        "isEqualObject_isEqualObject" => Some((p_isEqualObject_isEqualObject as ProcFn, &["a", "b"])),
        "isImmutableDeep_isImmutableDeep" => Some((p_isImmutableDeep_isImmutableDeep as ProcFn, &["maybeImmutable", "curr"])),
        "keysToName_keysToName" => Some((p_keysToName_keysToName as ProcFn, &["keys", "rootName"])),
        "mergeSchema_mergeSchema" => Some((p_mergeSchema_mergeSchema as ProcFn, &["aSchema", "bSchema"])),
        "moveItem_moveItem" => Some((p_moveItem_moveItem as ProcFn, &["value", "oldI", "newI"])),
        "sortScalarList_sortScalarList" => Some((p_sortScalarList_sortScalarList as ProcFn, &["list"])),
        "ValidatorOutput_ValidatorOutput_addError" => Some((p_ValidatorOutput_ValidatorOutput_addError as ProcFn, &["this", "error_"])),
        "ValidatorOutput_ValidatorOutput_init" => Some((p_ValidatorOutput_ValidatorOutput_init as ProcFn, &["this"])),
        "walkBranch_walkBranch" => Some((p_walkBranch_walkBranch as ProcFn, &["branch", "context", "arg_2"])),
        "isEqualObjectContents_isEqualObjectContents" => Some((p_isEqualObjectContents_isEqualObjectContents as ProcFn, &["lastObject", "currentObject", "isEqual"])),
        "getFields_getFields" => Some((p_getFields_getFields as ProcFn, &["schema", "options"])),
        "getFields_resolveSchema" => Some((p_getFields_resolveSchema as ProcFn, &["schema", "options"])),
        "getFields_combineSchema" => Some((p_getFields_combineSchema as ProcFn, &["baseSchema", "subSchema", "hoistKeywords", "fallback"])),
        "schemaRulesToNative_schemaRulesToNative" => Some((p_schemaRulesToNative_schemaRulesToNative as ProcFn, &["schema"])),
        "SchemaResource_findBranch_lambda_1" => Some((p_SchemaResource_findBranch_lambda_1 as ProcFn, &["branch", "key"])),
        "SchemaResource_resourceFromSchema_lambda_2" => Some((p_SchemaResource_resourceFromSchema_lambda_2 as ProcFn, &["rootSchema"])),
        "SchemaResource_resourceFromSchema_lambda_3" => Some((p_SchemaResource_resourceFromSchema_lambda_3 as ProcFn, &["scope_1"])),
        "SchemaResource_resourceFromSchema_lambda_4" => Some((p_SchemaResource_resourceFromSchema_lambda_4 as ProcFn, &["canonical", "context", "scope_1"])),
        "SchemaResource_resourceFromSchema_lambda_5" => Some((p_SchemaResource_resourceFromSchema_lambda_5 as ProcFn, &["canonicalRef", "getSchema", "scope_1"])),
        "SchemaResource_resourceFromSchema_lambda_6" => Some((p_SchemaResource_resourceFromSchema_lambda_6 as ProcFn, &["locBranch", "open"])),
        "SchemaResource_resourceFromSchema_lambda_7" => Some((p_SchemaResource_resourceFromSchema_lambda_7 as ProcFn, &["canonicalRef", "currentBranch", "refs"])),
        "SchemaResource_resourceFromSchema_lambda_8" => Some((p_SchemaResource_resourceFromSchema_lambda_8 as ProcFn, &["dependentBranch", "canonicalRef", "scope_1"])),
        "Canonical_resolveUri" => Some((p_Canonical_resolveUri as ProcFn, &["base", "relative"])),
        "Canonical_getHashPortion" => Some((p_Canonical_getHashPortion as ProcFn, &["testUri"])),
        "Canonical_resolveCanonicalLocation" => Some((p_Canonical_resolveCanonicalLocation as ProcFn, &["arg_0"])),
        "Canonical_areSameBase" => Some((p_Canonical_areSameBase as ProcFn, &["branchUri", "testUri"])),
        "schemaTypeIsDistinct_ignoreTypesDefault_value" => Some((p_schemaTypeIsDistinct_ignoreTypesDefault_value as ProcFn, &[])),
        "schemaTypeToDistinct_schemaTypeToDistinct_lambda_9" => Some((p_schemaTypeToDistinct_schemaTypeToDistinct_lambda_9 as ProcFn, &["c", "v", "noInputTypes"])),
        "makeTranslator_makeTranslator_lambda_10" => Some((p_makeTranslator_makeTranslator_lambda_10 as ProcFn, &["text", "context", "schema", "locale", "dictionary"])),
        "beautify_textTransform" => Some((p_beautify_textTransform as ProcFn, &["name", "tt"])),
        "beautify_beauty" => Some((p_beautify_beauty as ProcFn, &["name", "beautified"])),
        "isImmutableDeep_isImmutableDeep_lambda_11" => Some((p_isImmutableDeep_isImmutableDeep_lambda_11 as ProcFn, &["e", "scope_1"])),
        "isImmutableDeep_isImmutableDeep_lambda_12" => Some((p_isImmutableDeep_isImmutableDeep_lambda_12 as ProcFn, &["e", "scope_1"])),
        "isImmutableDeep_isImmutableDeep_lambda_13" => Some((p_isImmutableDeep_isImmutableDeep_lambda_13 as ProcFn, &["e", "scope_1"])),
        "mergeSchema_mergeSchema_lambda_14" => Some((p_mergeSchema_mergeSchema_lambda_14 as ProcFn, &["properties", "bSchema"])),
        "mergeSchema_mergeListUnique" => Some((p_mergeSchema_mergeListUnique as ProcFn, &["a", "b"])),
        "sortScalarList_sortScalarList_lambda_15" => Some((p_sortScalarList_sortScalarList_lambda_15 as ProcFn, &["a", "b"])),
        "walkBranch_addBranch" => Some((p_walkBranch_addBranch as ProcFn, &["ancestor", "nestedKey", "instanceLocation"])),
        "walkBranch_addSchemaBranch" => Some((p_walkBranch_addSchemaBranch as ProcFn, &["ancestor", "ancestorCanonical", "nestedKey", "instanceLocation", "schema", "context"])),
        "walkBranch_walkBranch_lambda_16" => Some((p_walkBranch_walkBranch_lambda_16 as ProcFn, &["schema", "canonicalRef"])),
        "walkBranch_walkBranch_lambda_17" => Some((p_walkBranch_walkBranch_lambda_17 as ProcFn, &["keyword", "schema", "branch", "context", "onSchema"])),
        "walkBranch_walkBranch_lambda_18" => Some((p_walkBranch_walkBranch_lambda_18 as ProcFn, &["keyword", "schema", "branch", "context", "onSchema"])),
        "isEqualObjectContents_isEqualObjectContents_lambda_19" => Some((p_isEqualObjectContents_isEqualObjectContents_lambda_19 as ProcFn, &["a", "b"])),
        "getFields_getFields_lambda_20" => Some((p_getFields_getFields_lambda_20 as ProcFn, &["schema", "options", "scope_1"])),
        "getFields_getFields_lambda_21" => Some((p_getFields_getFields_lambda_21 as ProcFn, &["prefer", "options", "schema", "scope_1"])),
        "getFields_resolveSchema_lambda_22" => Some((p_getFields_resolveSchema_lambda_22 as ProcFn, &["subSchema", "options", "scope_1"])),
        "getFields_defaultHoistKeywords_value" => Some((p_getFields_defaultHoistKeywords_value as ProcFn, &[])),
        "getFields_combineSchema_lambda_23" => Some((p_getFields_combineSchema_lambda_23 as ProcFn, &["value", "key", "allOfPart", "hoistKeywords", "fallback", "scope_2"])),
        "getFields_combineSchema_lambda_24" => Some((p_getFields_combineSchema_lambda_24 as ProcFn, &["allOf", "allOfPart"])),
        "SchemaResource_resourceFromSchema_lambda_7_lambda_27" => Some((p_SchemaResource_resourceFromSchema_lambda_7_lambda_27 as ProcFn, &["ancestorSchema"])),
        "SchemaResource_resourceFromSchema_lambda_8_lambda_28" => Some((p_SchemaResource_resourceFromSchema_lambda_8_lambda_28 as ProcFn, &["scope_1"])),
        "beautify_beauty_lambda_29" => Some((p_beautify_beauty_lambda_29 as ProcFn, &["s"])),
        "mergeSchema_mergeSchema_lambda_14_lambda_30" => Some((p_mergeSchema_mergeSchema_lambda_14_lambda_30 as ProcFn, &["prop", "key", "aProperties"])),
        "walkBranch_makeBranch" => Some((p_walkBranch_makeBranch as ProcFn, &["ancestor", "nestedLocKey", "nestedInstanceLocation"])),
        "walkBranch_addSchemaBranch_lambda_31" => Some((p_walkBranch_addSchemaBranch_lambda_31 as ProcFn, &["schema"])),
        "getFields_getFields_lambda_20_lambda_32" => Some((p_getFields_getFields_lambda_20_lambda_32 as ProcFn, &["acc", "schema", "i", "options"])),
        "getFields_getFields_lambda_20_lambda_33" => Some((p_getFields_getFields_lambda_20_lambda_33 as ProcFn, &["acc", "schema", "key", "options"])),
        "getFields_getFields_lambda_20_lambda_34" => Some((p_getFields_getFields_lambda_20_lambda_34 as ProcFn, &["acc", "schema", "key", "options"])),
        "getFields_getFields_lambda_21_lambda_35" => Some((p_getFields_getFields_lambda_21_lambda_35 as ProcFn, &["acc", "schema", "i", "options"])),
        "getFields_getFields_lambda_21_lambda_36" => Some((p_getFields_getFields_lambda_21_lambda_36 as ProcFn, &["acc", "schema", "key", "options"])),
        "getFields_combineSchema_lambda_23_lambda_37" => Some((p_getFields_combineSchema_lambda_23_lambda_37 as ProcFn, &["mutableProperties", "value", "key", "allOfPart"])),
        "getFields_combineSchema_lambda_23_lambda_38" => Some((p_getFields_combineSchema_lambda_23_lambda_38 as ProcFn, &["subValue", "subKeyword", "baseItems", "allOfPartItems", "scope_2"])),
        "walkBranch_makeBranch_lambda_39" => Some((p_walkBranch_makeBranch_lambda_39 as ProcFn, &["ancestor"])),
        "getFields_combineSchema_lambda_23_lambda_37_lambda_40" => Some((p_getFields_combineSchema_lambda_23_lambda_37_lambda_40 as ProcFn, &["propValue", "propKey", "mutableProperties", "key", "allOfPart"])),
        "getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_41" => Some((p_getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_41 as ProcFn, &["key", "existingProp"])),
        "getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_42" => Some((p_getFields_combineSchema_lambda_23_lambda_37_lambda_40_lambda_42 as ProcFn, &["properties", "propKey", "propValue"])),
        "SchemaResource_findBranch_lambda_43" => Some((p_SchemaResource_findBranch_lambda_43 as ProcFn, &["branch", "key"])),
        "SchemaResource_resourceFromSchema_lambda_44" => Some((p_SchemaResource_resourceFromSchema_lambda_44 as ProcFn, &["rootSchema"])),
        "SchemaResource_resourceFromSchema_lambda_45" => Some((p_SchemaResource_resourceFromSchema_lambda_45 as ProcFn, &["scope_1"])),
        "SchemaResource_resourceFromSchema_lambda_46" => Some((p_SchemaResource_resourceFromSchema_lambda_46 as ProcFn, &["canonical", "context", "scope_1"])),
        "SchemaResource_resourceFromSchema_lambda_47" => Some((p_SchemaResource_resourceFromSchema_lambda_47 as ProcFn, &["canonicalRef", "getSchema", "scope_1"])),
        "SchemaResource_resourceFromSchema_lambda_48" => Some((p_SchemaResource_resourceFromSchema_lambda_48 as ProcFn, &["locBranch", "open"])),
        "SchemaResource_resourceFromSchema_lambda_49" => Some((p_SchemaResource_resourceFromSchema_lambda_49 as ProcFn, &["canonicalRef", "currentBranch", "refs"])),
        "SchemaResource_resourceFromSchema_lambda_50" => Some((p_SchemaResource_resourceFromSchema_lambda_50 as ProcFn, &["dependentBranch", "canonicalRef", "scope_1"])),
        "walkBranch_walkBranch_lambda_74" => Some((p_walkBranch_walkBranch_lambda_74 as ProcFn, &["schema", "canonicalRef"])),
        "walkBranch_walkBranch_lambda_75" => Some((p_walkBranch_walkBranch_lambda_75 as ProcFn, &["keyword", "schema", "branch", "context", "onSchema"])),
        "walkBranch_walkBranch_lambda_76" => Some((p_walkBranch_walkBranch_lambda_76 as ProcFn, &["keyword", "schema", "branch", "context", "onSchema"])),
        "SchemaResource_resourceFromSchema_lambda_49_lambda_77" => Some((p_SchemaResource_resourceFromSchema_lambda_49_lambda_77 as ProcFn, &["ancestorSchema"])),
        "SchemaResource_resourceFromSchema_lambda_50_lambda_78" => Some((p_SchemaResource_resourceFromSchema_lambda_50_lambda_78 as ProcFn, &["scope_1"])),
        "walkBranch_addSchemaBranch_lambda_82" => Some((p_walkBranch_addSchemaBranch_lambda_82 as ProcFn, &["schema"])),
        "walkBranch_makeBranch_lambda_84" => Some((p_walkBranch_makeBranch_lambda_84 as ProcFn, &["ancestor"])),
        _ => None,
    }
}

/// class ErrorNoWidgetMatches
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/matchWidget/ErrorNoWidgetMatches.ts:1#ErrorNoWidgetMatches
pub fn class_ErrorNoWidgetMatches_ErrorNoWidgetMatches() -> std::rc::Rc<Class> {
    thread_local! { static C: std::rc::Rc<Class> = std::rc::Rc::new(Class { id: "ErrorNoWidgetMatches_ErrorNoWidgetMatches", name: "ErrorNoWidgetMatches", extends: Some("js.Error"), parent: None, super_args: Some(p_ErrorNoWidgetMatches_ErrorNoWidgetMatches_super as ProcFn), init: Some(p_ErrorNoWidgetMatches_ErrorNoWidgetMatches_init as ProcFn), methods: &[], callable: false, no_super: false, statics: &[] }); }
    C.with(|c| c.clone())
}

/// class ValidatorOutput
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/ValidatorOutput/ValidatorOutput.ts:57#ValidatorOutput
pub fn class_ValidatorOutput_ValidatorOutput() -> std::rc::Rc<Class> {
    thread_local! { static C: std::rc::Rc<Class> = std::rc::Rc::new(Class { id: "ValidatorOutput_ValidatorOutput", name: "ValidatorOutput", extends: None, parent: None, super_args: None, init: Some(p_ValidatorOutput_ValidatorOutput_init as ProcFn), methods: &[("addError", p_ValidatorOutput_ValidatorOutput_addError as ProcFn)], callable: false, no_super: false, statics: &[] }); }
    C.with(|c| c.clone())
}

/// the error boundary handler (static getDerivedStateFromError) of a React class component, by its model id
pub fn react_error_handler(id: &str) -> Option<ProcFn> {
    match id {

        _ => None,
    }
}

/// the library's module top levels (biz:init: a mixin onto a class's prototype, caches), run once, in module order,
/// whether class instances and prototypes cross the bridge live
pub const LIVE_OBJECTS: bool = false;

/// before anything else is called
pub fn init_library() -> Result<(), V> {
    library_init(&[])
}

/// one module's top level, run when the face loads that module
pub fn init_module(module: &str) -> Result<(), V> {
    match module {

        _ => Ok(()),
    }
}

/// every class by its model id
pub fn class(id: &str) -> Option<std::rc::Rc<Class>> {
    match id {
        "ErrorNoWidgetMatches_ErrorNoWidgetMatches" => Some(class_ErrorNoWidgetMatches_ErrorNoWidgetMatches()),
        "ValidatorOutput_ValidatorOutput" => Some(class_ValidatorOutput_ValidatorOutput()),
        _ => None,
    }
}
