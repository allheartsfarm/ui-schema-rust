// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/json-pointer@0.5.0-alpha.2 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust_json_pointer::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust::model::*;

/// the library's own record ArrayValidatornormalizeArraySchema_PrefixItemsItemsAdditionalItemsAllowed (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_ArrayValidatornormalizeArraySchema_PrefixItemsItemsAdditionalItemsAllowed {
    pub f_prefixItems: Option<V>,
    pub f_items: Option<V>,
    pub f_additionalItemsAllowed: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 3), an extra key by 3 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_ArrayValidatornormalizeArraySchema_PrefixItemsItemsAdditionalItemsAllowed {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_ArrayValidatornormalizeArraySchema_PrefixItemsItemsAdditionalItemsAllowed { f_prefixItems: None, f_items: None, f_additionalItemsAllowed: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_ArrayValidatornormalizeArraySchema_PrefixItemsItemsAdditionalItemsAllowed {
    pub const KEYS: [&'static str; 3] = ["prefixItems", "items", "additionalItemsAllowed"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_prefixItems.as_ref().map(|x| (*x).clone()),
            1 => self.f_items.as_ref().map(|x| (*x).clone()),
            2 => self.f_additionalItemsAllowed.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_prefixItems = Some(x.clone()); }
                    1 => { r.f_items = Some(x.clone()); }
                    2 => { r.f_additionalItemsAllowed = Some(x.clone()); }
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
                Some(0) => { r.f_prefixItems = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_items = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_additionalItemsAllowed = Some(x.clone()); order.push(2); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((3 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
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
/// the library's own record ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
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
/// the library's own record ArrayValidatorvalidateItemsAgainstSchema_Found (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_ArrayValidatorvalidateItemsAgainstSchema_Found {
    pub f_found: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 1), an extra key by 1 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_ArrayValidatorvalidateItemsAgainstSchema_Found {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_ArrayValidatorvalidateItemsAgainstSchema_Found { f_found: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_ArrayValidatorvalidateItemsAgainstSchema_Found {
    pub const KEYS: [&'static str; 1] = ["found"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_found.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_found = Some(x.clone()); }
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
                Some(0) => { r.f_found = Some(x.clone()); order.push(0); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((1 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record OneOfValidatorvalidateOneOf_ErrorCount (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_OneOfValidatorvalidateOneOf_ErrorCount {
    pub f_errorCount: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 1), an extra key by 1 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_OneOfValidatorvalidateOneOf_ErrorCount {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_OneOfValidatorvalidateOneOf_ErrorCount { f_errorCount: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_OneOfValidatorvalidateOneOf_ErrorCount {
    pub const KEYS: [&'static str; 1] = ["errorCount"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_errorCount.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_errorCount = Some(x.clone()); }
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
                Some(0) => { r.f_errorCount = Some(x.clone()); order.push(0); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((1 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record ValidatorValidator_ValidErrorsApplied (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_ValidatorValidator_ValidErrorsApplied {
    pub f_valid: Option<V>,
    pub f_errors: Option<V>,
    pub f_applied: Option<V>,
    pub f_value: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 4), an extra key by 4 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_ValidatorValidator_ValidErrorsApplied {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_ValidatorValidator_ValidErrorsApplied { f_valid: None, f_errors: None, f_applied: None, f_value: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_ValidatorValidator_ValidErrorsApplied {
    pub const KEYS: [&'static str; 4] = ["valid", "errors", "applied", "value"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_valid.as_ref().map(|x| (*x).clone()),
            1 => self.f_errors.as_ref().map(|x| (*x).clone()),
            2 => self.f_applied.as_ref().map(|x| (*x).clone()),
            3 => self.f_value.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(4 + self.extra.len() - 1) as u16]);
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
            if c < 4 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 4) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_valid = Some(x.clone()); }
                    1 => { r.f_errors = Some(x.clone()); }
                    2 => { r.f_applied = Some(x.clone()); }
                    3 => { r.f_value = Some(x.clone()); }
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
                Some(0) => { r.f_valid = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_errors = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_applied = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_value = Some(x.clone()); order.push(3); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((4 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record ValidatorcreateRegister (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_ValidatorcreateRegister {

    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 0), an extra key by 0 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_ValidatorcreateRegister {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_ValidatorcreateRegister { extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_ValidatorcreateRegister {
    pub const KEYS: [&'static str; 0] = [];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {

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
        self.order = crate::rt::order_add(&self.order, &[(0 + self.extra.len() - 1) as u16]);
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
            if c < 0 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 0) { kv.push((k.clone(), v.clone())); }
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

                _ => { r.extra.push((k.clone(), x.clone())); order.push((0 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record ValidatormapToObject (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_ValidatormapToObject {

    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 0), an extra key by 0 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_ValidatormapToObject {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_ValidatormapToObject { extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_ValidatormapToObject {
    pub const KEYS: [&'static str; 0] = [];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {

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
        self.order = crate::rt::order_add(&self.order, &[(0 + self.extra.len() - 1) as u16]);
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
            if c < 0 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 0) { kv.push((k.clone(), v.clone())); }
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

                _ => { r.extra.push((k.clone(), x.clone())); order.push((0 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record ValidatorregisterToJSON_ValueHandlersHandlers (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_ValidatorregisterToJSON_ValueHandlersHandlers {
    pub f_valueHandlers: Option<V>,
    pub f_handlers: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 2), an extra key by 2 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_ValidatorregisterToJSON_ValueHandlersHandlers {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_ValidatorregisterToJSON_ValueHandlersHandlers { f_valueHandlers: None, f_handlers: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_ValidatorregisterToJSON_ValueHandlersHandlers {
    pub const KEYS: [&'static str; 2] = ["valueHandlers", "handlers"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_valueHandlers.as_ref().map(|x| (*x).clone()),
            1 => self.f_handlers.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_valueHandlers = Some(x.clone()); }
                    1 => { r.f_handlers = Some(x.clone()); }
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
                Some(0) => { r.f_valueHandlers = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_handlers = Some(x.clone()); order.push(1); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((2 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}

/// InheritKeywords (packages/json-schema/src/InheritKeywords/InheritKeywords.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/InheritKeywords/InheritKeywords.ts:5#InheritKeywords
pub fn p_InheritKeywords_InheritKeywords(bound: &[V], args: &[V]) -> R {
    let v_keywords = args.get(0).unwrap_or(&V::Undef);
    let v_should = args.get(1).unwrap_or(&V::Undef);
    return Ok(obj_lit(vec![("handle", proc_value(p_InheritKeywords_InheritKeywords_lambda_1, vec![(*v_should).clone(), (*v_keywords).clone()], "handle"))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// requiredPlugin (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/RequiredPlugin/RequiredPlugin.ts:11#requiredPlugin (made once)
pub fn p_RequiredPlugin_requiredPlugin_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_RequiredPlugin_requiredPlugin_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_RequiredPlugin_requiredPlugin_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("RequiredPlugin_requiredPlugin_value"))?) {
        return Ok(property(&v_app, &crate::lit!("RequiredPlugin_requiredPlugin_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("RequiredPlugin_requiredPlugin_value"), obj_lit(vec![("handle", crate::rt::with_typed(export_value(p_RequiredPlugin_requiredPlugin_value_lambda_2, "handle", "RequiredPlugin_requiredPlugin_value_lambda_2"), 2209869151, t_RequiredPlugin_requiredPlugin_value_lambda_2 as usize))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("RequiredPlugin_requiredPlugin_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortPlugin (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/SortPlugin/SortPlugin.ts:5#SortPlugin (made once)
pub fn p_SortPlugin_SortPlugin_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_SortPlugin_SortPlugin_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_SortPlugin_SortPlugin_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("SortPlugin_SortPlugin_value"))?) {
        return Ok(property(&v_app, &crate::lit!("SortPlugin_SortPlugin_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("SortPlugin_SortPlugin_value"), obj_lit(vec![("handle", crate::rt::with_typed(export_value(p_SortPlugin_SortPlugin_value_lambda_3, "handle", "SortPlugin_SortPlugin_value_lambda_3"), 2209869151, t_SortPlugin_SortPlugin_value_lambda_3 as usize))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("SortPlugin_SortPlugin_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// standardValidators (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:23#standardValidators (made once)
pub fn p_StandardValidators_standardValidators_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = crate::rt::Lv::undef();
    let mut v_value_2 = crate::rt::Lv::undef();
    let mut v_value_3 = crate::rt::Lv::undef();
    let mut v_value_4 = crate::rt::Lv::undef();
    let mut v_value_5 = crate::rt::Lv::undef();
    let mut v_item_6 = crate::rt::Lv::undef();
    let mut v_item_7 = crate::rt::Lv::undef();
    let mut v_item_8 = crate::rt::Lv::undef();
    let mut v_item_9 = crate::rt::Lv::undef();
    let mut v_item_10 = crate::rt::Lv::undef();
    let mut v_item_11 = crate::rt::Lv::undef();
    let mut v_item_12 = crate::rt::Lv::undef();
    let mut v_item_13 = crate::rt::Lv::undef();
    let mut v_item_14 = crate::rt::Lv::undef();
    let mut v_item_15 = crate::rt::Lv::undef();
    let mut v_item_16 = crate::rt::Lv::undef();
    let mut v_item_17 = crate::rt::Lv::undef();
    let mut v_item_18 = crate::rt::Lv::undef();
    let mut v_item_19 = crate::rt::Lv::undef();
    let mut v_item_20 = crate::rt::Lv::undef();
    let mut v_item_21 = crate::rt::Lv::undef();
    let mut v_item_22 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("StandardValidators_standardValidators_value"))?) {
        return Ok(property(&v_app, &crate::lit!("StandardValidators_standardValidators_value"))?);
    } else {
        crate::rt::put_v(&mut *v_value_1, p_ObjectValidator_objectValidator_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_2, p_ArrayValidator_arrayItemsValidator_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_3, p_ArrayValidator_arrayContainsValidator_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_4, p_ArrayValidator_arrayUniqueValidator_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_5, p_OneOfValidator_oneOfValidator_value(&[], &[])?);
        crate::rt::put_v(&mut *v_item_6, obj_lit(vec![("id", crate::lit!("ref")), ("validate", crate::rt::with_typed(export_value(p_StandardValidators_standardValidators_value_lambda_4, "validate", "StandardValidators_standardValidators_value_lambda_4"), 3009818340, t_StandardValidators_standardValidators_value_lambda_4 as usize))]));
        crate::rt::put_v(&mut *v_item_7, obj_lit(vec![("id", crate::lit!("type")), ("validate", crate::rt::with_typed(export_value(p_StandardValidators_standardValidators_value_lambda_5, "validate", "StandardValidators_standardValidators_value_lambda_5"), 3009818340, t_StandardValidators_standardValidators_value_lambda_5 as usize))]));
        crate::rt::put_v(&mut *v_item_8, obj_lit(vec![("validate", crate::rt::with_typed(export_value(p_StandardValidators_standardValidators_value_lambda_6, "validate", "StandardValidators_standardValidators_value_lambda_6"), 3009818340, t_StandardValidators_standardValidators_value_lambda_6 as usize))]));
        crate::rt::put_v(&mut *v_item_9, obj_lit(vec![("types", arr(vec![crate::lit!("string")])), ("validate", crate::rt::with_typed(export_value(p_StandardValidators_standardValidators_value_lambda_7, "validate", "StandardValidators_standardValidators_value_lambda_7"), 3009818340, t_StandardValidators_standardValidators_value_lambda_7 as usize))]));
        crate::rt::put_v(&mut *v_item_10, obj_lit(vec![("validate", crate::rt::with_typed(export_value(p_StandardValidators_standardValidators_value_lambda_8, "validate", "StandardValidators_standardValidators_value_lambda_8"), 3009818340, t_StandardValidators_standardValidators_value_lambda_8 as usize))]));
        crate::rt::put_v(&mut *v_item_11, obj_lit(vec![("validate", crate::rt::with_typed(export_value(p_StandardValidators_standardValidators_value_lambda_9, "validate", "StandardValidators_standardValidators_value_lambda_9"), 3009818340, t_StandardValidators_standardValidators_value_lambda_9 as usize))]));
        crate::rt::put_v(&mut *v_item_12, obj_lit(vec![("types", arr(vec![crate::lit!("number")])), ("validate", crate::rt::with_typed(export_value(p_StandardValidators_standardValidators_value_lambda_10, "validate", "StandardValidators_standardValidators_value_lambda_10"), 3009818340, t_StandardValidators_standardValidators_value_lambda_10 as usize))]));
        crate::rt::put_v(&mut *v_item_13, obj_lit(vec![("types", arr(vec![crate::lit!("string")])), ("validate", crate::rt::with_typed(export_value(p_StandardValidators_standardValidators_value_lambda_11, "validate", "StandardValidators_standardValidators_value_lambda_11"), 3009818340, t_StandardValidators_standardValidators_value_lambda_11 as usize))]));
        crate::rt::put_v(&mut *v_item_14, obj_lit(vec![("types", arr(vec![crate::lit!("number")])), ("validate", crate::rt::with_typed(export_value(p_StandardValidators_standardValidators_value_lambda_12, "validate", "StandardValidators_standardValidators_value_lambda_12"), 3009818340, t_StandardValidators_standardValidators_value_lambda_12 as usize))]));
        crate::rt::put_v(&mut *v_item_15, obj_lit(vec![("types", arr(vec![crate::lit!("array")])), ("validate", crate::rt::with_typed(export_value(p_StandardValidators_standardValidators_value_lambda_13, "validate", "StandardValidators_standardValidators_value_lambda_13"), 3009818340, t_StandardValidators_standardValidators_value_lambda_13 as usize))]));
        crate::rt::put_v(&mut *v_item_16, obj_lit(vec![("types", arr(vec![crate::lit!("object")])), ("validate", crate::rt::with_typed(export_value(p_StandardValidators_standardValidators_value_lambda_14, "validate", "StandardValidators_standardValidators_value_lambda_14"), 3009818340, t_StandardValidators_standardValidators_value_lambda_14 as usize))]));
        crate::rt::put_v(&mut *v_item_17, obj_lit(vec![("id", crate::lit!("required")), ("validate", crate::rt::with_typed(export_value(p_StandardValidators_standardValidators_value_lambda_15, "validate", "StandardValidators_standardValidators_value_lambda_15"), 3009818340, t_StandardValidators_standardValidators_value_lambda_15 as usize))]));
        crate::rt::put_v(&mut *v_item_18, obj_lit(vec![("id", crate::lit!("unevaluatedProperties")), ("types", arr(vec![crate::lit!("object")])), ("validate", crate::rt::with_typed(export_value(p_StandardValidators_standardValidators_value_lambda_16, "validate", "StandardValidators_standardValidators_value_lambda_16"), 3009818340, t_StandardValidators_standardValidators_value_lambda_16 as usize))]));
        crate::rt::put_v(&mut *v_item_19, obj_lit(vec![("id", crate::lit!("if")), ("validate", crate::rt::with_typed(export_value(p_StandardValidators_standardValidators_value_lambda_17, "validate", "StandardValidators_standardValidators_value_lambda_17"), 3009818340, t_StandardValidators_standardValidators_value_lambda_17 as usize))]));
        crate::rt::put_v(&mut *v_item_20, obj_lit(vec![("id", crate::lit!("allOf")), ("validate", crate::rt::with_typed(export_value(p_StandardValidators_standardValidators_value_lambda_18, "validate", "StandardValidators_standardValidators_value_lambda_18"), 3009818340, t_StandardValidators_standardValidators_value_lambda_18 as usize))]));
        crate::rt::put_v(&mut *v_item_21, obj_lit(vec![("id", crate::lit!("anyOf")), ("validate", crate::rt::with_typed(export_value(p_StandardValidators_standardValidators_value_lambda_19, "validate", "StandardValidators_standardValidators_value_lambda_19"), 3009818340, t_StandardValidators_standardValidators_value_lambda_19 as usize))]));
        crate::rt::put_v(&mut *v_item_22, obj_lit(vec![("id", crate::lit!("dependent")), ("validate", crate::rt::with_typed(export_value(p_StandardValidators_standardValidators_value_lambda_20, "validate", "StandardValidators_standardValidators_value_lambda_20"), 3009818340, t_StandardValidators_standardValidators_value_lambda_20 as usize))]));
        let _ = put(&v_app, &crate::lit!("StandardValidators_standardValidators_value"), arr(vec![v_item_6.clone(), v_item_7.clone(), v_item_8.clone(), v_item_9.clone(), v_item_10.clone(), v_item_11.clone(), v_item_12.clone(), v_item_13.clone(), v_item_14.clone(), v_item_15.clone(), v_item_16.clone(), v_item_17.clone(), v_value_1.clone(), v_item_18.clone(), v_value_2.clone(), v_value_3.clone(), v_value_4.clone(), v_item_19.clone(), v_value_5.clone(), v_item_20.clone(), v_item_21.clone(), v_item_22.clone()])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("StandardValidators_standardValidators_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getValueType (packages/json-schema/src/Validator/getValueType.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/getValueType.ts:10#getValueType
pub fn p_getValueType_getValueType(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_type = crate::rt::Lv::undef();
    let mut v_left_6 = crate::rt::Lv::undef();
    if (strict_eq(v_value, &V::Null)) {
        return Ok(crate::lit!("null"));
    } else {
        if (truthy(&(adapters::is_list_of(&(*v_value))?))) {
            return Ok(crate::lit!("array"));
        } else {
            crate::rt::put_v(&mut *v_t_4, (adapters::is_map_of(&(*v_value))?));
            if !(truthy(&*v_t_4)) {
                crate::rt::put_v(&mut *v_t_4, (adapters::is_record_of(&(*v_value))?));
            }
            if (truthy(&*v_t_4)) {
                return Ok(crate::lit!("object"));
            } else if (type_is(v_value, "object")) {
                return Ok((if (kind_is(v_value, "list")) { crate::lit!("array") } else { crate::lit!("object") }));
            } else {
                crate::rt::put_v(&mut *v_type, type_of(v_value));
                crate::rt::put_v(&mut *v_left_6, v_type.clone());
                if truthy(&has_property(&(p_getValueType_jsonTypes_value(&[], &[])?), &*v_left_6)?) {
                    return Ok(member(&(p_getValueType_jsonTypes_value(&[], &[])?), &*v_type)?);
                } else {
                    return Ok(V::Undef);
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Validator_createRegister (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Validator_createRegister(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Validator_createRegister(bound, a_0)); }
    let v_validators: &V = a_0;
    let mut v_register = crate::rt::Lv::undef();
    let mut v_validator = crate::rt::Lv::undef();
    let mut v_ret_6 = crate::rt::Lv::undef();
    let mut v_opt_8 = crate::rt::Lv::undef();
    let mut v_called_9 = crate::rt::Lv::undef();
    let mut t_scope_1: Option<std::rc::Rc<R_ValidatorcreateRegister>> = None;
    let mut g_scope_1 = crate::rt::Lv::undef();
    let late_v_register = late_cell();
    t_scope_1 = Some({ let mut r: R_ValidatorcreateRegister = R_ValidatorcreateRegister { ..Default::default() }; std::rc::Rc::new(r) });
    let mut v_r_2 = crate::rt::Lv::of(t_Validator_deduplicateByLast(&[], &v_validators)?);
    let mut v_port_4 = crate::rt::Lv::of(adapters::port("js.new.Map", &[], "")?);
    let mut v_method_5 = crate::rt::Lv::of(crate::rt::with_typed(proc_value(p_Validator_createRegister_lambda_21, vec![late_cap(&*v_register, &late_v_register), v_validators.clone()], "toJSON"), 2876370679, t_Validator_createRegister_lambda_21 as usize));
    crate::rt::put_v(&mut *v_register, obj_lit(vec![("valueHandlers", v_port_4.clone()), ("handlers", arr(vec![])), ("toJSON", v_method_5.clone())]));
    late_set(&late_v_register, &*v_register);
    let mut v_i_3 = crate::rt::Lv::of(n(1.0_f64));
    while truthy(&compare("le", &*v_i_3, &count(&coalesce(&*v_r_2, &arr(vec![])))?)?) {
        crate::rt::put_v(&mut *v_validator, at(&*v_r_2, &*v_i_3)?);
        crate::rt::put_v(&mut *v_ret_6, V::Null);
        if (true) {
            if (truthy(&member_lit(&*v_validator, "types")?)) {
                if ((strict_eq(&member_lit(&*v_validator, "types")?, &V::Null)) || matches!(member_lit(&*v_validator, "types")?, V::Undef)) {
                    crate::rt::put_v(&mut *v_opt_8, V::Undef);
                } else {
                    crate::rt::put_v(&mut *v_opt_8, (method_call(&member_lit(&*v_validator, "types")?, &crate::lit!("forEach"), &[proc_value(p_Validator_createRegister_lambda_22, vec![v_register.clone(), v_validator.clone()], "")], true, false, "validator.types?.forEach")?));
                }
            } else {
                crate::rt::put_v(&mut *v_called_9, method_call(&member_lit(&*v_register, "handlers")?, &crate::lit!("push"), &[member_lit(&*v_validator, "validate")?], false, false, "register.handlers.push")?);
            }
            crate::rt::put_v(&mut *v_ret_6, v_register.clone());
        }
        crate::rt::put_v(&mut *v_register, v_ret_6.clone());
        late_set(&late_v_register, &*v_register);
        *v_i_3 = add(&*v_i_3, &n(1.0_f64))?;
    }
    *v_register = v_register.clone();
    late_set(&late_v_register, &*v_register);
    return Ok(v_register.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// createRegister (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:75#createRegister
pub fn p_Validator_createRegister(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = Some(args.get(0).unwrap_or(&V::Undef).clone()) else { break 'typed; };
            return t_Validator_createRegister(bound, &a_0);
        }
    }
    let v_validators = args.get(0).unwrap_or(&V::Undef);
    let mut v_register = crate::rt::Lv::undef();
    let mut v_validator = crate::rt::Lv::undef();
    let mut v_ret_6 = crate::rt::Lv::undef();
    let mut v_opt_8 = crate::rt::Lv::undef();
    let mut v_called_9 = crate::rt::Lv::undef();
    let late_v_register = late_cell();
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let mut v_r_2 = crate::rt::Lv::of(p_Validator_deduplicateByLast(&[], &[(*v_validators).clone()])?);
    let mut v_port_4 = crate::rt::Lv::of(adapters::port("js.new.Map", &[], "")?);
    let mut v_method_5 = crate::rt::Lv::of(crate::rt::with_typed(proc_value(p_Validator_createRegister_lambda_21, vec![late_cap(&*v_register, &late_v_register), (*v_validators).clone()], "toJSON"), 2876370679, t_Validator_createRegister_lambda_21 as usize));
    crate::rt::put_v(&mut *v_register, obj_lit(vec![("valueHandlers", v_port_4.clone()), ("handlers", arr(vec![])), ("toJSON", v_method_5.clone())]));
    late_set(&late_v_register, &*v_register);
    let mut v_i_3 = crate::rt::Lv::of(n(1.0_f64));
    while truthy(&compare("le", &*v_i_3, &count(&coalesce(&*v_r_2, &arr(vec![])))?)?) {
        crate::rt::put_v(&mut *v_validator, at(&*v_r_2, &*v_i_3)?);
        crate::rt::put_v(&mut *v_ret_6, V::Null);
        if (true) {
            if (truthy(&member_lit(&*v_validator, "types")?)) {
                if ((strict_eq(&member_lit(&*v_validator, "types")?, &V::Null)) || matches!(member_lit(&*v_validator, "types")?, V::Undef)) {
                    crate::rt::put_v(&mut *v_opt_8, V::Undef);
                } else {
                    crate::rt::put_v(&mut *v_opt_8, (method_call(&member_lit(&*v_validator, "types")?, &crate::lit!("forEach"), &[proc_value(p_Validator_createRegister_lambda_22, vec![v_register.clone(), v_validator.clone()], "")], true, false, "validator.types?.forEach")?));
                }
            } else {
                crate::rt::put_v(&mut *v_called_9, method_call(&member_lit(&*v_register, "handlers")?, &crate::lit!("push"), &[member_lit(&*v_validator, "validate")?], false, false, "register.handlers.push")?);
            }
            crate::rt::put_v(&mut *v_ret_6, v_register.clone());
        }
        crate::rt::put_v(&mut *v_register, v_ret_6.clone());
        late_set(&late_v_register, &*v_register);
        *v_i_3 = add(&*v_i_3, &n(1.0_f64))?;
    }
    *v_register = v_register.clone();
    late_set(&late_v_register, &*v_register);
    return Ok(v_register.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// makeParams (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:103#makeParams
pub fn p_Validator_makeParams(bound: &[V], args: &[V]) -> R {
    return Ok(obj_lit(vec![("instanceLocation", arr(vec![])), ("keywordLocation", arr(vec![]))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Validator_Validator (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Validator_Validator(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Validator_Validator(bound, a_0)); }
    let ao_typed_args = [a_0.clone()];
    let args: &[V] = &ao_typed_args;
    let v_validators = args.get(0).unwrap_or(&V::Undef);
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let mut v_register = crate::rt::Lv::of((traced("Validator_createRegister", &[(*v_validators).clone()], p_Validator_createRegister)?));
    let _ = put(&*v_scope_1, &crate::lit!("validate"), crate::rt::with_typed(proc_value(p_Validator_Validator_lambda_23, vec![v_register.clone(), (*v_validators).clone(), v_scope_1.clone()], "validate"), 3009818340, t_Validator_Validator_lambda_23 as usize)).map(|_| V::Null)?;
    let _ = put(&*v_scope_1, &crate::lit!("validateValue"), proc_value(p_Validator_Validator_lambda_24, vec![v_scope_1.clone()], "validateValue")).map(|_| V::Null)?;
    let mut v_obj_3 = crate::rt::Lv::of(member_lit(&*v_scope_1, "validateValue")?);
    let _ = put(&*v_obj_3, &crate::lit!("errors"), arr(vec![])).map(|_| V::Null)?;
    let mut v_obj_4 = crate::rt::Lv::of(member_lit(&*v_scope_1, "validateValue")?);
    let _ = put(&*v_obj_4, &crate::lit!("annotations"), arr(vec![])).map(|_| V::Null)?;
    return Ok(obj_lit(vec![("validateValue", member_lit(&*v_scope_1, "validateValue")?), ("validate", member_lit(&*v_scope_1, "validate")?)]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// Validator (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:124#Validator
pub fn p_Validator_Validator(bound: &[V], args: &[V]) -> R {
    let v_validators = args.get(0).unwrap_or(&V::Undef);
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let mut v_register = crate::rt::Lv::of((traced("Validator_createRegister", &[(*v_validators).clone()], p_Validator_createRegister)?));
    let _ = put(&*v_scope_1, &crate::lit!("validate"), crate::rt::with_typed(proc_value(p_Validator_Validator_lambda_23, vec![v_register.clone(), (*v_validators).clone(), v_scope_1.clone()], "validate"), 3009818340, t_Validator_Validator_lambda_23 as usize)).map(|_| V::Null)?;
    let _ = put(&*v_scope_1, &crate::lit!("validateValue"), proc_value(p_Validator_Validator_lambda_24, vec![v_scope_1.clone()], "validateValue")).map(|_| V::Null)?;
    let mut v_obj_3 = crate::rt::Lv::of(member_lit(&*v_scope_1, "validateValue")?);
    let _ = put(&*v_obj_3, &crate::lit!("errors"), arr(vec![])).map(|_| V::Null)?;
    let mut v_obj_4 = crate::rt::Lv::of(member_lit(&*v_scope_1, "validateValue")?);
    let _ = put(&*v_obj_4, &crate::lit!("annotations"), arr(vec![])).map(|_| V::Null)?;
    return Ok(obj_lit(vec![("validateValue", member_lit(&*v_scope_1, "validateValue")?), ("validate", member_lit(&*v_scope_1, "validate")?)]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ValidatorPlugin_findLeastCommonMultiple (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ValidatorPlugin_findLeastCommonMultiple(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ValidatorPlugin_findLeastCommonMultiple(bound, a_0)); }
    let ao_typed_args = [a_0.clone()];
    let args: &[V] = &ao_typed_args;
    let mut v_values = arr(args.get(0..).map(|a| a.to_vec()).unwrap_or_default());
    let mut v_holds_2 = crate::rt::Lv::undef();
    let mut v_i_1 = crate::rt::Lv::undef();
    let mut v_acc_9 = crate::rt::Lv::undef();
    let mut v_i_8 = crate::rt::Lv::undef();
    let mut v_scaleFactors = crate::rt::Lv::undef();
    let mut v_a = crate::rt::Lv::undef();
    let mut v_i_13 = crate::rt::Lv::undef();
    let mut v_b = crate::rt::Lv::undef();
    let mut v_overallScale = crate::rt::Lv::undef();
    let mut v_acc_15 = crate::rt::Lv::undef();
    let mut v_i_14 = crate::rt::Lv::undef();
    let mut v_v = crate::rt::Lv::undef();
    let mut v_port_20 = crate::rt::Lv::undef();
    if (!(kind_is(&v_values, "list")) && !(kind_is(&property(&v_values, &crate::lit!("every"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("values.every is not a function")], "values.every")?));
    } else {
        crate::rt::put_v(&mut *v_holds_2, V::Bool(true));
        crate::rt::put_v(&mut *v_i_1, n(1.0_f64));
        while truthy(&compare("le", &*v_i_1, &count(&coalesce(&v_values, &arr(vec![])))?)?) {
            if !(truthy(&(p_ValidatorPlugin_isFiniteNumber(&[], &[(at(&v_values, &*v_i_1)?)])?))) {
                crate::rt::put_v(&mut *v_holds_2, V::Bool(false));
            } else {
                *v_i_1 = add(&*v_i_1, &n(1.0_f64))?;
                continue;
            }
            break;
        }
        if truthy(&not(&*v_holds_2)) {
            return Err((adapters::port("js.new.Error", &[crate::lit!("Non-finite input")], "")?));
        } else {
            if (truthy(&(method_call(&v_values, &crate::lit!("includes"), &[n(0.0_f64)], false, false, "values.includes")?))) {
                return Ok(n(0.0_f64));
            } else if (!(kind_is(&v_values, "list")) && !(kind_is(&property(&v_values, &crate::lit!("map"))?, "function"))) {
                return Err((adapters::port("js.new.TypeError", &[crate::lit!("values.map is not a function")], "values.map")?));
            } else {
                crate::rt::put_v(&mut *v_acc_9, arr(vec![]));
                crate::rt::put_v(&mut *v_i_8, n(1.0_f64));
                while truthy(&compare("le", &*v_i_8, &count(&coalesce(&v_values, &arr(vec![])))?)?) {
                    append_in_place(&mut *v_acc_9, &[(p_ValidatorPlugin_getScale(&[], &[(at(&v_values, &*v_i_8)?)])?)])?;
                    *v_i_8 = add(&*v_i_8, &n(1.0_f64))?;
                }
                crate::rt::put_v(&mut *v_scaleFactors, v_acc_9.clone());
                crate::rt::put_v(&mut *v_a, n(1.0_f64));
                crate::rt::put_v(&mut *v_i_13, n(1.0_f64));
                while truthy(&compare("le", &*v_i_13, &count(&coalesce(&*v_scaleFactors, &arr(vec![])))?)?) {
                    crate::rt::put_v(&mut *v_b, at(&*v_scaleFactors, &*v_i_13)?);
                    *v_a = (match (&*v_a, &*v_b,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) * (*scalar_1))), _ => arith("mul", &*v_a, &*v_b)? });
                    *v_i_13 = add(&*v_i_13, &n(1.0_f64))?;
                }
                crate::rt::put_v(&mut *v_overallScale, v_a.clone());
                if (!(kind_is(&v_values, "list")) && !(kind_is(&property(&v_values, &crate::lit!("map"))?, "function"))) {
                    return Err((adapters::port("js.new.TypeError", &[crate::lit!("values.map is not a function")], "values.map")?));
                } else {
                    crate::rt::put_v(&mut *v_acc_15, arr(vec![]));
                    crate::rt::put_v(&mut *v_i_14, n(1.0_f64));
                    while truthy(&compare("le", &*v_i_14, &count(&coalesce(&v_values, &arr(vec![])))?)?) {
                        crate::rt::put_v(&mut *v_v, at(&v_values, &*v_i_14)?);
                        append_in_place(&mut *v_acc_15, &[(adapters::port("js.BigInt", &[(adapters::port("js.Math.round", &[(match (&*v_v, &*v_overallScale,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) * (*scalar_1))), _ => arith("mul", &*v_v, &*v_overallScale)? })], "Math.round")?)], "BigInt")?)])?;
                        *v_i_14 = add(&*v_i_14, &n(1.0_f64))?;
                    }
                    crate::rt::put_v(&mut *v_port_20, adapters::port("js.Number", &[(adapters::lib_method("immutable.reduce", &[(v_acc_15.clone()), crate::rt::with_typed(proc_value(p_ValidatorPlugin_findLeastCommonMultiple_lambda_25, vec![], ""), 591552515, t_ValidatorPlugin_findLeastCommonMultiple_lambda_25 as usize)], "intValues.reduce")?)], "Number")?);
                    return Ok((match (&*v_port_20, &*v_overallScale,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) / (*scalar_1))), _ => arith("div", &*v_port_20, &*v_overallScale)? }));
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// findLeastCommonMultiple (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:40#findLeastCommonMultiple
pub fn p_ValidatorPlugin_findLeastCommonMultiple(bound: &[V], args: &[V]) -> R {
    let mut v_values = arr(args.get(0..).map(|a| a.to_vec()).unwrap_or_default());
    let mut v_holds_2 = crate::rt::Lv::undef();
    let mut v_i_1 = crate::rt::Lv::undef();
    let mut v_acc_9 = crate::rt::Lv::undef();
    let mut v_i_8 = crate::rt::Lv::undef();
    let mut v_scaleFactors = crate::rt::Lv::undef();
    let mut v_a = crate::rt::Lv::undef();
    let mut v_i_13 = crate::rt::Lv::undef();
    let mut v_b = crate::rt::Lv::undef();
    let mut v_overallScale = crate::rt::Lv::undef();
    let mut v_acc_15 = crate::rt::Lv::undef();
    let mut v_i_14 = crate::rt::Lv::undef();
    let mut v_v = crate::rt::Lv::undef();
    let mut v_port_20 = crate::rt::Lv::undef();
    if (!(kind_is(&v_values, "list")) && !(kind_is(&property(&v_values, &crate::lit!("every"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("values.every is not a function")], "values.every")?));
    } else {
        crate::rt::put_v(&mut *v_holds_2, V::Bool(true));
        crate::rt::put_v(&mut *v_i_1, n(1.0_f64));
        while truthy(&compare("le", &*v_i_1, &count(&coalesce(&v_values, &arr(vec![])))?)?) {
            if !(truthy(&(p_ValidatorPlugin_isFiniteNumber(&[], &[(at(&v_values, &*v_i_1)?)])?))) {
                crate::rt::put_v(&mut *v_holds_2, V::Bool(false));
            } else {
                *v_i_1 = add(&*v_i_1, &n(1.0_f64))?;
                continue;
            }
            break;
        }
        if truthy(&not(&*v_holds_2)) {
            return Err((adapters::port("js.new.Error", &[crate::lit!("Non-finite input")], "")?));
        } else {
            if (truthy(&(method_call(&v_values, &crate::lit!("includes"), &[n(0.0_f64)], false, false, "values.includes")?))) {
                return Ok(n(0.0_f64));
            } else if (!(kind_is(&v_values, "list")) && !(kind_is(&property(&v_values, &crate::lit!("map"))?, "function"))) {
                return Err((adapters::port("js.new.TypeError", &[crate::lit!("values.map is not a function")], "values.map")?));
            } else {
                crate::rt::put_v(&mut *v_acc_9, arr(vec![]));
                crate::rt::put_v(&mut *v_i_8, n(1.0_f64));
                while truthy(&compare("le", &*v_i_8, &count(&coalesce(&v_values, &arr(vec![])))?)?) {
                    append_in_place(&mut *v_acc_9, &[(p_ValidatorPlugin_getScale(&[], &[(at(&v_values, &*v_i_8)?)])?)])?;
                    *v_i_8 = add(&*v_i_8, &n(1.0_f64))?;
                }
                crate::rt::put_v(&mut *v_scaleFactors, v_acc_9.clone());
                crate::rt::put_v(&mut *v_a, n(1.0_f64));
                crate::rt::put_v(&mut *v_i_13, n(1.0_f64));
                while truthy(&compare("le", &*v_i_13, &count(&coalesce(&*v_scaleFactors, &arr(vec![])))?)?) {
                    crate::rt::put_v(&mut *v_b, at(&*v_scaleFactors, &*v_i_13)?);
                    *v_a = (match (&*v_a, &*v_b,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) * (*scalar_1))), _ => arith("mul", &*v_a, &*v_b)? });
                    *v_i_13 = add(&*v_i_13, &n(1.0_f64))?;
                }
                crate::rt::put_v(&mut *v_overallScale, v_a.clone());
                if (!(kind_is(&v_values, "list")) && !(kind_is(&property(&v_values, &crate::lit!("map"))?, "function"))) {
                    return Err((adapters::port("js.new.TypeError", &[crate::lit!("values.map is not a function")], "values.map")?));
                } else {
                    crate::rt::put_v(&mut *v_acc_15, arr(vec![]));
                    crate::rt::put_v(&mut *v_i_14, n(1.0_f64));
                    while truthy(&compare("le", &*v_i_14, &count(&coalesce(&v_values, &arr(vec![])))?)?) {
                        crate::rt::put_v(&mut *v_v, at(&v_values, &*v_i_14)?);
                        append_in_place(&mut *v_acc_15, &[(adapters::port("js.BigInt", &[(adapters::port("js.Math.round", &[(match (&*v_v, &*v_overallScale,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) * (*scalar_1))), _ => arith("mul", &*v_v, &*v_overallScale)? })], "Math.round")?)], "BigInt")?)])?;
                        *v_i_14 = add(&*v_i_14, &n(1.0_f64))?;
                    }
                    crate::rt::put_v(&mut *v_port_20, adapters::port("js.Number", &[(adapters::lib_method("immutable.reduce", &[(v_acc_15.clone()), crate::rt::with_typed(proc_value(p_ValidatorPlugin_findLeastCommonMultiple_lambda_25, vec![], ""), 591552515, t_ValidatorPlugin_findLeastCommonMultiple_lambda_25 as usize)], "intValues.reduce")?)], "Number")?);
                    return Ok((match (&*v_port_20, &*v_overallScale,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) / (*scalar_1))), _ => arith("div", &*v_port_20, &*v_overallScale)? }));
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ValidatorPlugin_mergeSchemas (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ValidatorPlugin_mergeSchemas(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ValidatorPlugin_mergeSchemas(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), a_1.clone()];
    let args: &[V] = &ao_typed_args;
    let v_baseSchema = args.get(0).unwrap_or(&V::Undef);
    let mut v_appliedSchemas = arr(args.get(1..).map(|a| a.to_vec()).unwrap_or_default());
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_appliedSchema = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let mut v_mergedSchema = crate::rt::Lv::undef();
    if truthy(&(adapters::port("immutable.instanceof.Map", &[(*v_baseSchema).clone()], "")?)) {
        crate::rt::put_v(&mut *v_mergedSchema, (*v_baseSchema).clone());
    } else {
        if (truthy(&(if (truthy(v_baseSchema)) { V::Bool(type_is(v_baseSchema, "object")) } else { (*v_baseSchema).clone() }))) {
            crate::rt::put_v(&mut *v_t_4, (traced("createMap_fromJSOrdered", &[(*v_baseSchema).clone()], p_createMap_fromJSOrdered)?));
        } else {
            crate::rt::put_v(&mut *v_t_4, V::Undef);
        }
        crate::rt::put_v(&mut *v_mergedSchema, v_t_4.clone());
    }
    if (truthy(&(adapters::im_has_slot(&*v_mergedSchema, crate::slot!("allOf"), &crate::lit!("allOf"), "mergedSchema.has")?))) {
        *v_mergedSchema = (adapters::lib_method("immutable.remove", &[v_mergedSchema.clone(), crate::lit!("allOf")], "mergedSchema.remove")?);
    }
    let _ = put(&*v_scope_1, &crate::lit!("typeConflict"), V::Bool(false)).map(|_| V::Null)?;
    let mut v_i_7 = crate::rt::Lv::of(n(1.0_f64));
    while truthy(&compare("le", &*v_i_7, &count(&v_appliedSchemas)?)?) {
        crate::rt::put_v(&mut *v_appliedSchema, at(&v_appliedSchemas, &*v_i_7)?);
        crate::rt::put_v(&mut *v_t_9, not(&V::Bool(truthy(&*v_appliedSchema))));
        if truthy(&not(&*v_t_9)) {
            crate::rt::put_v(&mut *v_t_9, not(&V::Bool(truthy(&(traced("CommonTypings_isSomeSchema", &[v_appliedSchema.clone()], p_CommonTypings_isSomeSchema)?)))));
        }
        if (truthy(&*v_t_9)) {
        } else {
            let _ = put(&*v_scope_1, &crate::lit!("tmpSchema"), v_mergedSchema.clone()).map(|_| V::Null)?;
            crate::rt::put_v(&mut *v_port_10, adapters::lib_method("immutable.forEach", &[v_appliedSchema.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26, vec![v_scope_1.clone()], "")], "appliedSchema.forEach")?);
            crate::rt::put_v(&mut *v_mergedSchema, member_lit(&*v_scope_1, "tmpSchema")?);
        }
        *v_i_7 = add(&*v_i_7, &n(1.0_f64))?;
    }
    return Ok(v_mergedSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// mergeSchemas (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:81#mergeSchemas
pub fn p_ValidatorPlugin_mergeSchemas(bound: &[V], args: &[V]) -> R {
    let v_baseSchema = args.get(0).unwrap_or(&V::Undef);
    let mut v_appliedSchemas = arr(args.get(1..).map(|a| a.to_vec()).unwrap_or_default());
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_appliedSchema = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let mut v_mergedSchema = crate::rt::Lv::undef();
    if truthy(&(adapters::port("immutable.instanceof.Map", &[(*v_baseSchema).clone()], "")?)) {
        crate::rt::put_v(&mut *v_mergedSchema, (*v_baseSchema).clone());
    } else {
        if (truthy(&(if (truthy(v_baseSchema)) { V::Bool(type_is(v_baseSchema, "object")) } else { (*v_baseSchema).clone() }))) {
            crate::rt::put_v(&mut *v_t_4, (traced("createMap_fromJSOrdered", &[(*v_baseSchema).clone()], p_createMap_fromJSOrdered)?));
        } else {
            crate::rt::put_v(&mut *v_t_4, V::Undef);
        }
        crate::rt::put_v(&mut *v_mergedSchema, v_t_4.clone());
    }
    if (truthy(&(adapters::im_has_slot(&*v_mergedSchema, crate::slot!("allOf"), &crate::lit!("allOf"), "mergedSchema.has")?))) {
        *v_mergedSchema = (adapters::lib_method("immutable.remove", &[v_mergedSchema.clone(), crate::lit!("allOf")], "mergedSchema.remove")?);
    }
    let _ = put(&*v_scope_1, &crate::lit!("typeConflict"), V::Bool(false)).map(|_| V::Null)?;
    let mut v_i_7 = crate::rt::Lv::of(n(1.0_f64));
    while truthy(&compare("le", &*v_i_7, &count(&v_appliedSchemas)?)?) {
        crate::rt::put_v(&mut *v_appliedSchema, at(&v_appliedSchemas, &*v_i_7)?);
        crate::rt::put_v(&mut *v_t_9, not(&V::Bool(truthy(&*v_appliedSchema))));
        if truthy(&not(&*v_t_9)) {
            crate::rt::put_v(&mut *v_t_9, not(&V::Bool(truthy(&(traced("CommonTypings_isSomeSchema", &[v_appliedSchema.clone()], p_CommonTypings_isSomeSchema)?)))));
        }
        if (truthy(&*v_t_9)) {
        } else {
            let _ = put(&*v_scope_1, &crate::lit!("tmpSchema"), v_mergedSchema.clone()).map(|_| V::Null)?;
            crate::rt::put_v(&mut *v_port_10, adapters::lib_method("immutable.forEach", &[v_appliedSchema.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26, vec![v_scope_1.clone()], "")], "appliedSchema.forEach")?);
            crate::rt::put_v(&mut *v_mergedSchema, member_lit(&*v_scope_1, "tmpSchema")?);
        }
        *v_i_7 = add(&*v_i_7, &n(1.0_f64))?;
    }
    return Ok(v_mergedSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validatorPlugin (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:379#validatorPlugin (made once)
pub fn p_ValidatorPlugin_validatorPlugin_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_ValidatorPlugin_validatorPlugin_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_ValidatorPlugin_validatorPlugin_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ValidatorPlugin_validatorPlugin_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ValidatorPlugin_validatorPlugin_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ValidatorPlugin_validatorPlugin_value"), obj_lit(vec![("handle", crate::rt::with_typed(export_value(p_ValidatorPlugin_validatorPlugin_value_lambda_27, "handle", "ValidatorPlugin_validatorPlugin_value_lambda_27"), 2209869151, t_ValidatorPlugin_validatorPlugin_value_lambda_27 as usize))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ValidatorPlugin_validatorPlugin_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_DUPLICATE_ITEMS (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:7#ERROR_DUPLICATE_ITEMS (made once)
pub fn p_ArrayValidator_ERROR_DUPLICATE_ITEMS_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_ArrayValidator_ERROR_DUPLICATE_ITEMS_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_ArrayValidator_ERROR_DUPLICATE_ITEMS_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ArrayValidator_ERROR_DUPLICATE_ITEMS_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_DUPLICATE_ITEMS_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ArrayValidator_ERROR_DUPLICATE_ITEMS_value"), crate::lit!("duplicate-items")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_DUPLICATE_ITEMS_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_NOT_FOUND_CONTAINS (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:8#ERROR_NOT_FOUND_CONTAINS (made once)
pub fn p_ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value"), crate::lit!("not-found-contains")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_MIN_CONTAINS (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:9#ERROR_MIN_CONTAINS (made once)
pub fn p_ArrayValidator_ERROR_MIN_CONTAINS_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_ArrayValidator_ERROR_MIN_CONTAINS_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_ArrayValidator_ERROR_MIN_CONTAINS_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ArrayValidator_ERROR_MIN_CONTAINS_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_MIN_CONTAINS_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ArrayValidator_ERROR_MIN_CONTAINS_value"), crate::lit!("min-contains")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_MIN_CONTAINS_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_MAX_CONTAINS (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:10#ERROR_MAX_CONTAINS (made once)
pub fn p_ArrayValidator_ERROR_MAX_CONTAINS_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_ArrayValidator_ERROR_MAX_CONTAINS_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_ArrayValidator_ERROR_MAX_CONTAINS_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ArrayValidator_ERROR_MAX_CONTAINS_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_MAX_CONTAINS_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ArrayValidator_ERROR_MAX_CONTAINS_value"), crate::lit!("max-contains")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_MAX_CONTAINS_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_ADDITIONAL_ITEMS (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:11#ERROR_ADDITIONAL_ITEMS (made once)
pub fn p_ArrayValidator_ERROR_ADDITIONAL_ITEMS_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_ArrayValidator_ERROR_ADDITIONAL_ITEMS_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_ArrayValidator_ERROR_ADDITIONAL_ITEMS_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ArrayValidator_ERROR_ADDITIONAL_ITEMS_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_ADDITIONAL_ITEMS_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ArrayValidator_ERROR_ADDITIONAL_ITEMS_value"), crate::lit!("additional-items")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_ADDITIONAL_ITEMS_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ArrayValidator_validateUniqueItems (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ArrayValidator_validateUniqueItems(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ArrayValidator_validateUniqueItems(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_r_3 = crate::rt::Lv::undef();
    let mut v_duplicates = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_r_7 = crate::rt::Lv::undef();
    let mut v_r_8 = crate::rt::Lv::undef();
    let mut v_acc_10 = crate::rt::Lv::undef();
    let mut v_i_9 = crate::rt::Lv::undef();
    let mut v_d = crate::rt::Lv::undef();
    let mut v_called_5 = crate::rt::Lv::undef();
    if !(truthy(&((adapters::im_get_slot(&v_schema, crate::slot!("uniqueItems"), &crate::lit!("uniqueItems"), "schema.get")?)))) {
        return Ok(V::Bool(true));
    } else {
        crate::rt::put_v(&mut *v_port_2, adapters::port("immutable.value.is", &[], "")?);
        crate::rt::put_v(&mut *v_r_3, p_ArrayValidator_findDuplicates(&[], &[v_value.clone(), v_port_2.clone()])?);
        if (kind_is(&*v_r_3, "error")) {
            return Ok(v_r_3.clone());
        } else {
            crate::rt::put_v(&mut *v_duplicates, v_r_3.clone());
            crate::rt::put_v(&mut *v_t_4, compare("gt", &length_of(&*v_duplicates), &n(0.0_f64))?);
            if (truthy(&v_t_4.clone()) && (t_params.is_some() || truthy(&*g_params))) {
                crate::rt::put_v(&mut *v_r_7, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?)], [crate::lit!("uniqueItems")])], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_7, "error")) {
                    return Ok(v_r_7.clone());
                } else {
                    crate::rt::put_v(&mut *v_r_8, traced("toPointer_toPointer", &[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], p_toPointer_toPointer)?);
                    if (kind_is(&*v_r_8, "error")) {
                        return Ok(v_r_8.clone());
                    } else if (!(kind_is(&*v_duplicates, "list")) && !(kind_is(&property(&*v_duplicates, &crate::lit!("map"))?, "function"))) {
                        return Err((adapters::port("js.new.TypeError", &[crate::lit!("duplicates.map is not a function")], "duplicates.map")?));
                    } else {
                        crate::rt::put_v(&mut *v_acc_10, arr(vec![]));
                        crate::rt::put_v(&mut *v_i_9, n(1.0_f64));
                        while truthy(&compare("le", &*v_i_9, &count(&coalesce(&*v_duplicates, &arr(vec![])))?)?) {
                            crate::rt::put_v(&mut *v_d, at(&*v_duplicates, &*v_i_9)?);
                            append_in_place(&mut *v_acc_10, &[obj_lit(vec![("value", member_lit(&*v_d, "value")?), ("indexes", member_lit(&*v_d, "indexes")?)])])?;
                            *v_i_9 = add(&*v_i_9, &n(1.0_f64))?;
                        }
                        crate::rt::put_v(&mut *v_called_5, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("duplicate-items")), ("keywordLocation", v_r_7.clone()), ("instanceLocation", v_r_8.clone()), ("context", obj_lit(vec![("duplicates", v_acc_10.clone())]))])], false, false, "params.output.addError")?);
                    }
                }
            }
            return Ok(V::Bool(strict_eq(&length_of(&*v_duplicates), &n(0.0_f64))));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// validateUniqueItems (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:52#validateUniqueItems
pub fn p_ArrayValidator_validateUniqueItems(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ArrayValidator_validateUniqueItems(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_r_3 = crate::rt::Lv::undef();
    let mut v_duplicates = crate::rt::Lv::undef();
    let mut v_r_7 = crate::rt::Lv::undef();
    let mut v_r_8 = crate::rt::Lv::undef();
    let mut v_acc_10 = crate::rt::Lv::undef();
    let mut v_i_9 = crate::rt::Lv::undef();
    let mut v_d = crate::rt::Lv::undef();
    let mut v_called_5 = crate::rt::Lv::undef();
    if !(truthy(&((adapters::im_get_slot(&(*v_schema), crate::slot!("uniqueItems"), &crate::lit!("uniqueItems"), "schema.get")?)))) {
        return Ok(V::Bool(true));
    } else {
        crate::rt::put_v(&mut *v_port_2, adapters::port("immutable.value.is", &[], "")?);
        crate::rt::put_v(&mut *v_r_3, p_ArrayValidator_findDuplicates(&[], &[(*v_value).clone(), v_port_2.clone()])?);
        if (kind_is(&*v_r_3, "error")) {
            return Ok(v_r_3.clone());
        } else {
            crate::rt::put_v(&mut *v_duplicates, v_r_3.clone());
            if (truthy(&(compare("gt", &length_of(&*v_duplicates), &n(0.0_f64))?)) && (truthy(v_params))) {
                crate::rt::put_v(&mut *v_r_7, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?)], [crate::lit!("uniqueItems")])], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_7, "error")) {
                    return Ok(v_r_7.clone());
                } else {
                    crate::rt::put_v(&mut *v_r_8, traced("toPointer_toPointer", &[member_lit(v_params, "instanceLocation")?], p_toPointer_toPointer)?);
                    if (kind_is(&*v_r_8, "error")) {
                        return Ok(v_r_8.clone());
                    } else if (!(kind_is(&*v_duplicates, "list")) && !(kind_is(&property(&*v_duplicates, &crate::lit!("map"))?, "function"))) {
                        return Err((adapters::port("js.new.TypeError", &[crate::lit!("duplicates.map is not a function")], "duplicates.map")?));
                    } else {
                        crate::rt::put_v(&mut *v_acc_10, arr(vec![]));
                        crate::rt::put_v(&mut *v_i_9, n(1.0_f64));
                        while truthy(&compare("le", &*v_i_9, &count(&coalesce(&*v_duplicates, &arr(vec![])))?)?) {
                            crate::rt::put_v(&mut *v_d, at(&*v_duplicates, &*v_i_9)?);
                            append_in_place(&mut *v_acc_10, &[obj_lit(vec![("value", member_lit(&*v_d, "value")?), ("indexes", member_lit(&*v_d, "indexes")?)])])?;
                            *v_i_9 = add(&*v_i_9, &n(1.0_f64))?;
                        }
                        crate::rt::put_v(&mut *v_called_5, method_call(&member_lit(v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("duplicate-items")), ("keywordLocation", v_r_7.clone()), ("instanceLocation", v_r_8.clone()), ("context", obj_lit(vec![("duplicates", v_acc_10.clone())]))])], false, false, "params.output.addError")?);
                    }
                }
            }
            return Ok(V::Bool(strict_eq(&length_of(&*v_duplicates), &n(0.0_f64))));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ArrayValidator_validateItemsAgainstSchema (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ArrayValidator_validateItemsAgainstSchema(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ArrayValidator_validateItemsAgainstSchema(bound, a_0, a_1, a_2)); }
    let v_itemsToValidate: &V = a_0;
    let v_schemaToValidate: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_val = crate::rt::Lv::undef();
    let mut v_port_4 = crate::rt::Lv::undef();
    let mut v_made_5 = crate::rt::Lv::undef();
    let mut t_called_3: Option<std::rc::Rc<R_ValidatorValidator_ValidErrorsApplied>> = None;
    let mut g_called_3 = crate::rt::Lv::undef();
    let mut t_result: Option<std::rc::Rc<R_ValidatorValidator_ValidErrorsApplied>> = None;
    let mut g_result = crate::rt::Lv::undef();
    let mut v_found = crate::rt::Lv::of(n(0.0_f64));
    let mut v_i = crate::rt::Lv::of(n(0.0_f64));
    let mut ao_it_port_1 = adapters::for_of(&[v_itemsToValidate.clone()], "itemsToValidate")?;
    while let Some(ao_x) = ao_it_port_1.next_value()? {
        crate::rt::put_v(&mut *v_val, ao_x);
        crate::rt::put_v(&mut *v_port_4, adapters::spread_src(&[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], "params.instanceLocation")?);
        crate::rt::put_v(&mut *v_made_5, class_new(class_ValidatorOutput_ValidatorOutput(), &[])?);
        { let x = (match &t_params { Some(rb2) => (match crate::rt::typed_entry(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), 3009818340) { Some((e, b)) => { let ao_a0: &V = &v_schemaToValidate; if crate::rt::typed_skips(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R>(e) }; t(b, ao_a0, &*v_val, &{ let s0 = concat_then(&[v_port_4.clone()], [v_i.clone()]); let s1 = v_i.clone(); let s2 = v_made_5.clone(); let s3 = obj(vec![]); let mut r: R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey { f_keywordLocation: (*rb2).f_keywordLocation.clone(), f_instanceLocation: Some(s0), f_instanceKey: Some(s1), f_output: Some(s2), f_context: Some(s3), f_validate: (*rb2).f_validate.clone(), f_recursive: (*rb2).f_recursive.clone(), f_parentSchema: (*rb2).f_parentSchema.clone(), extra: (*rb2).extra.clone(), order: crate::rt::order_add(&(*rb2).order, &[1, 2, 3, 4]), ..Default::default() }; std::rc::Rc::new(r) }) } } None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_schemaToValidate.clone(), v_val.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("instanceLocation", concat_then(&[v_port_4.clone()], [v_i.clone()])), ("instanceKey", v_i.clone()), ("output", v_made_5.clone()), ("context", obj(vec![]))])?], false, false, "params.validate") }), None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_schemaToValidate.clone(), v_val.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("instanceLocation", concat_then(&[v_port_4.clone()], [v_i.clone()])), ("instanceKey", v_i.clone()), ("output", v_made_5.clone()), ("context", obj(vec![]))])?], false, false, "params.validate") })?; match R_ValidatorValidator_ValidErrorsApplied::from_v(&x) { Some(r) => { t_called_3 = Some(r); } None => { t_called_3 = None; *g_called_3 = x; } } }
        t_result = t_called_3.clone(); *g_result = g_called_3.clone();
        if (truthy(&(match &t_result { Some(r) => r.f_valid.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_result, "valid")? }))) {
            *v_found = increment(&to_numeric(&*v_found)?)?;
        }
        *v_i = increment(&to_numeric(&*v_i)?)?;
        continue;
    }
    return Ok(obj_lit(vec![("found", v_found.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// validateItemsAgainstSchema (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:86#validateItemsAgainstSchema
pub fn p_ArrayValidator_validateItemsAgainstSchema(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ArrayValidator_validateItemsAgainstSchema(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_itemsToValidate = args.get(0).unwrap_or(&V::Undef);
    let v_schemaToValidate = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_val = crate::rt::Lv::undef();
    let mut v_port_4 = crate::rt::Lv::undef();
    let mut v_made_5 = crate::rt::Lv::undef();
    let mut v_found = crate::rt::Lv::of(n(0.0_f64));
    let mut v_i = crate::rt::Lv::of(n(0.0_f64));
    let mut ao_it_port_1 = adapters::for_of(&[(*v_itemsToValidate).clone()], "itemsToValidate")?;
    let ao_args_1 = [(*v_params).clone()];
    while let Some(ao_x) = ao_it_port_1.next_value()? {
        crate::rt::put_v(&mut *v_val, ao_x);
        crate::rt::put_v(&mut *v_port_4, adapters::spread_src(&[member_lit(v_params, "instanceLocation")?], "params.instanceLocation")?);
        crate::rt::put_v(&mut *v_made_5, class_new(class_ValidatorOutput_ValidatorOutput(), &[])?);
        if (truthy(&member_lit(&((method_call(v_params, &crate::lit!("validate"), &[(*v_schemaToValidate).clone(), v_val.clone(), merge_then(&ao_args_1, vec![("instanceLocation", concat_then(&[v_port_4.clone()], [v_i.clone()])), ("instanceKey", v_i.clone()), ("output", v_made_5.clone()), ("context", obj(vec![]))])?], false, false, "params.validate")?)), "valid")?)) {
            *v_found = increment(&to_numeric(&*v_found)?)?;
        }
        *v_i = increment(&to_numeric(&*v_i)?)?;
        continue;
    }
    return Ok(obj_lit(vec![("found", v_found.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ArrayValidator_validateItems (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ArrayValidator_validateItems(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ArrayValidator_validateItems(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_val = crate::rt::Lv::undef();
    let mut v_itemSchema = crate::rt::Lv::undef();
    let mut v_keyword = crate::rt::Lv::undef();
    let mut v_opt_19 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    let mut v_port_20 = crate::rt::Lv::undef();
    let mut v_t_22 = crate::rt::Lv::undef();
    let mut v_port_21 = crate::rt::Lv::undef();
    let mut v_port_23 = crate::rt::Lv::undef();
    let mut v_called_17 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_r_14 = crate::rt::Lv::undef();
    let mut v_r_16 = crate::rt::Lv::undef();
    let mut v_called_11 = crate::rt::Lv::undef();
    let mut t_r_1: Option<std::rc::Rc<R_ArrayValidatornormalizeArraySchema_PrefixItemsItemsAdditionalItemsAllowed>> = None;
    let mut g_r_1 = crate::rt::Lv::undef();
    { let x = p_ArrayValidator_normalizeArraySchema(&[], &[v_schema.clone()])?; match R_ArrayValidatornormalizeArraySchema_PrefixItemsItemsAdditionalItemsAllowed::from_v(&x) { Some(r) => { t_r_1 = Some(r); } None => { t_r_1 = None; *g_r_1 = x; } } }
    let mut v_check_2 = crate::rt::Lv::of(destructure(&(match &t_r_1 { Some(r) => r.to_v(), None => g_r_1.clone() }), &crate::lit!("prefixItems"), &V::Null)?);
    let mut v_prefixItems = crate::rt::Lv::of(((match &t_r_1 { Some(r) => r.f_prefixItems.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_1, "prefixItems")? })));
    let mut v_items = crate::rt::Lv::of(((match &t_r_1 { Some(r) => r.f_items.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_1, "items")? })));
    let mut v_additionalItemsAllowed = crate::rt::Lv::of(((match &t_r_1 { Some(r) => r.f_additionalItemsAllowed.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_1, "additionalItemsAllowed")? })));
    let mut v_t_6 = crate::rt::Lv::of((if ((strict_eq(&*v_prefixItems, &V::Null)) || matches!(*v_prefixItems, V::Undef)) { V::Undef } else { member_lit(&*v_prefixItems, "size")? }));
    let mut v_prefixItemsCount = crate::rt::Lv::of((if (truthy(&*v_t_6)) { v_t_6.clone() } else { n(0.0_f64) }));
    let mut v_i = crate::rt::Lv::of(n(0.0_f64));
    let mut ao_it_port_7 = adapters::for_of(&[v_value.clone()], "value")?;
    while let Some(ao_x) = ao_it_port_7.next_value()? {
        crate::rt::put_v(&mut *v_val, ao_x);
        crate::rt::put_v(&mut *v_itemSchema, V::Undef);
        crate::rt::put_v(&mut *v_keyword, V::Undef);
        if (match (&*v_i, &*v_prefixItemsCount,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &*v_i, &*v_prefixItemsCount)?) }) {
            crate::rt::put_v(&mut *v_itemSchema, (adapters::im_get(&*v_prefixItems, &*v_i, "")?));
            crate::rt::put_v(&mut *v_keyword, (if (truthy(&(adapters::im_has_slot(&v_schema, crate::slot!("prefixItems"), &crate::lit!("prefixItems"), "schema.has")?))) { crate::lit!("prefixItems") } else { crate::lit!("items") }));
            if (truthy(&*v_itemSchema)) {
                if ((strict_eq(&*v_prefixItems, &V::Null)) || matches!(*v_prefixItems, V::Undef)) {
                    crate::rt::put_v(&mut *v_opt_19, V::Undef);
                } else {
                    crate::rt::put_v(&mut *v_port_18, adapters::im_has(&*v_prefixItems, &*v_i, "prefixItems?.has")?);
                    crate::rt::put_v(&mut *v_opt_19, v_port_18.clone());
                }
                if (truthy(&*v_opt_19)) {
                    crate::rt::put_v(&mut *v_port_20, adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?);
                    crate::rt::put_v(&mut *v_t_22, concat_then(&[v_port_20.clone()], [v_keyword.clone(), v_i.clone()]));
                } else {
                    crate::rt::put_v(&mut *v_port_21, adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?);
                    crate::rt::put_v(&mut *v_t_22, concat_then(&[v_port_21.clone()], [v_keyword.clone()]));
                }
                crate::rt::put_v(&mut *v_port_23, adapters::spread_src(&[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], "params.instanceLocation")?);
                crate::rt::put_v(&mut *v_called_17, (match &t_params { Some(rb2) => (match crate::rt::typed_entry(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), 3009818340) { Some((e, b)) => { let ao_a0: &V = &*v_itemSchema; if crate::rt::typed_skips(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R>(e) }; t(b, ao_a0, &*v_val, &{ let s0 = v_t_22.clone(); let s1 = concat_then(&[v_port_23.clone()], [v_i.clone()]); let s2 = v_i.clone(); let mut r: R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey { f_keywordLocation: Some(s0), f_instanceLocation: Some(s1), f_instanceKey: Some(s2), f_output: (*rb2).f_output.clone(), f_context: (*rb2).f_context.clone(), f_validate: (*rb2).f_validate.clone(), f_recursive: (*rb2).f_recursive.clone(), f_parentSchema: (*rb2).f_parentSchema.clone(), extra: (*rb2).extra.clone(), order: crate::rt::order_add(&(*rb2).order, &[0, 1, 2]), ..Default::default() }; std::rc::Rc::new(r) }) } } None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_itemSchema.clone(), v_val.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", v_t_22.clone()), ("instanceLocation", concat_then(&[v_port_23.clone()], [v_i.clone()])), ("instanceKey", v_i.clone())])?], false, false, "params.validate") }), None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_itemSchema.clone(), v_val.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", v_t_22.clone()), ("instanceLocation", concat_then(&[v_port_23.clone()], [v_i.clone()])), ("instanceKey", v_i.clone())])?], false, false, "params.validate") })?);
            }
            *v_i = increment(&to_numeric(&*v_i)?)?;
            continue;
        }
        if !(truthy(&*v_additionalItemsAllowed)) {
            crate::rt::put_v(&mut *v_port_12, adapters::items_shared(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?);
            crate::rt::put_v(&mut *v_port_13, adapters::im_get_slot(&v_schema, crate::slot!("items"), &crate::lit!("items"), "schema.get")?);
            crate::rt::put_v(&mut *v_r_14, traced("toPointer_toPointer", &[concat_then(&[v_port_12.clone()], [(if (strict_eq(&*v_port_13, &V::Bool(false))) { crate::lit!("items") } else { crate::lit!("additionalItems") })])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_14, "error")) {
            } else {
                crate::rt::put_v(&mut *v_r_16, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], "params.instanceLocation")?)], [v_i.clone()])], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_16, "error")) {
                } else {
                    crate::rt::put_v(&mut *v_called_11, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("additional-items")), ("keywordLocation", v_r_14.clone()), ("instanceLocation", v_r_16.clone())])], false, false, "params.output.addError")?);
                    *v_i = increment(&to_numeric(&*v_i)?)?;
                    continue;
                }
                return Ok(v_r_16.clone());
            }
            return Ok(v_r_14.clone());
        }
        crate::rt::put_v(&mut *v_itemSchema, v_items.clone());
        crate::rt::put_v(&mut *v_keyword, crate::lit!("items"));
        if (truthy(&*v_itemSchema)) {
            if ((strict_eq(&*v_prefixItems, &V::Null)) || matches!(*v_prefixItems, V::Undef)) {
                crate::rt::put_v(&mut *v_opt_19, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_port_18, adapters::im_has(&*v_prefixItems, &*v_i, "prefixItems?.has")?);
                crate::rt::put_v(&mut *v_opt_19, v_port_18.clone());
            }
            if (truthy(&*v_opt_19)) {
                crate::rt::put_v(&mut *v_port_20, adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?);
                crate::rt::put_v(&mut *v_t_22, concat_then(&[v_port_20.clone()], [v_keyword.clone(), v_i.clone()]));
            } else {
                crate::rt::put_v(&mut *v_port_21, adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?);
                crate::rt::put_v(&mut *v_t_22, concat_then(&[v_port_21.clone()], [v_keyword.clone()]));
            }
            crate::rt::put_v(&mut *v_port_23, adapters::spread_src(&[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], "params.instanceLocation")?);
            crate::rt::put_v(&mut *v_called_17, (match &t_params { Some(rb2) => (match crate::rt::typed_entry(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), 3009818340) { Some((e, b)) => { let ao_a0: &V = &*v_itemSchema; if crate::rt::typed_skips(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R>(e) }; t(b, ao_a0, &*v_val, &{ let s0 = v_t_22.clone(); let s1 = concat_then(&[v_port_23.clone()], [v_i.clone()]); let s2 = v_i.clone(); let mut r: R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey { f_keywordLocation: Some(s0), f_instanceLocation: Some(s1), f_instanceKey: Some(s2), f_output: (*rb2).f_output.clone(), f_context: (*rb2).f_context.clone(), f_validate: (*rb2).f_validate.clone(), f_recursive: (*rb2).f_recursive.clone(), f_parentSchema: (*rb2).f_parentSchema.clone(), extra: (*rb2).extra.clone(), order: crate::rt::order_add(&(*rb2).order, &[0, 1, 2]), ..Default::default() }; std::rc::Rc::new(r) }) } } None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_itemSchema.clone(), v_val.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", v_t_22.clone()), ("instanceLocation", concat_then(&[v_port_23.clone()], [v_i.clone()])), ("instanceKey", v_i.clone())])?], false, false, "params.validate") }), None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_itemSchema.clone(), v_val.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", v_t_22.clone()), ("instanceLocation", concat_then(&[v_port_23.clone()], [v_i.clone()])), ("instanceKey", v_i.clone())])?], false, false, "params.validate") })?);
        }
        *v_i = increment(&to_numeric(&*v_i)?)?;
        continue;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// validateItems (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:159#validateItems
pub fn p_ArrayValidator_validateItems(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ArrayValidator_validateItems(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_val = crate::rt::Lv::undef();
    let mut v_itemSchema = crate::rt::Lv::undef();
    let mut v_keyword = crate::rt::Lv::undef();
    let mut v_opt_19 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    let mut v_port_20 = crate::rt::Lv::undef();
    let mut v_t_22 = crate::rt::Lv::undef();
    let mut v_port_21 = crate::rt::Lv::undef();
    let mut v_port_23 = crate::rt::Lv::undef();
    let mut v_called_17 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_r_14 = crate::rt::Lv::undef();
    let mut v_r_16 = crate::rt::Lv::undef();
    let mut v_called_11 = crate::rt::Lv::undef();
    let mut v_r_1 = crate::rt::Lv::of(p_ArrayValidator_normalizeArraySchema(&[], &[(*v_schema).clone()])?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_r_1, &crate::lit!("prefixItems"), &V::Null)?);
    let mut v_prefixItems = crate::rt::Lv::of((member_lit(&*v_r_1, "prefixItems")?));
    let mut v_items = crate::rt::Lv::of((member_lit(&*v_r_1, "items")?));
    let mut v_additionalItemsAllowed = crate::rt::Lv::of((member_lit(&*v_r_1, "additionalItemsAllowed")?));
    let mut v_t_6 = crate::rt::Lv::of((if ((strict_eq(&*v_prefixItems, &V::Null)) || matches!(*v_prefixItems, V::Undef)) { V::Undef } else { member_lit(&*v_prefixItems, "size")? }));
    let mut v_prefixItemsCount = crate::rt::Lv::of((if (truthy(&*v_t_6)) { v_t_6.clone() } else { n(0.0_f64) }));
    let mut v_i = crate::rt::Lv::of(n(0.0_f64));
    let mut ao_it_port_7 = adapters::for_of(&[(*v_value).clone()], "value")?;
    let ao_args_2 = [(*v_params).clone()];
    while let Some(ao_x) = ao_it_port_7.next_value()? {
        crate::rt::put_v(&mut *v_val, ao_x);
        crate::rt::put_v(&mut *v_itemSchema, V::Undef);
        crate::rt::put_v(&mut *v_keyword, V::Undef);
        if (match (&*v_i, &*v_prefixItemsCount,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &*v_i, &*v_prefixItemsCount)?) }) {
            crate::rt::put_v(&mut *v_itemSchema, (adapters::im_get(&*v_prefixItems, &*v_i, "")?));
            crate::rt::put_v(&mut *v_keyword, (if (truthy(&(adapters::im_has_slot(&(*v_schema), crate::slot!("prefixItems"), &crate::lit!("prefixItems"), "schema.has")?))) { crate::lit!("prefixItems") } else { crate::lit!("items") }));
            if (truthy(&*v_itemSchema)) {
                if ((strict_eq(&*v_prefixItems, &V::Null)) || matches!(*v_prefixItems, V::Undef)) {
                    crate::rt::put_v(&mut *v_opt_19, V::Undef);
                } else {
                    crate::rt::put_v(&mut *v_port_18, adapters::im_has(&*v_prefixItems, &*v_i, "prefixItems?.has")?);
                    crate::rt::put_v(&mut *v_opt_19, v_port_18.clone());
                }
                if (truthy(&*v_opt_19)) {
                    crate::rt::put_v(&mut *v_port_20, adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?);
                    crate::rt::put_v(&mut *v_t_22, concat_then(&[v_port_20.clone()], [v_keyword.clone(), v_i.clone()]));
                } else {
                    crate::rt::put_v(&mut *v_port_21, adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?);
                    crate::rt::put_v(&mut *v_t_22, concat_then(&[v_port_21.clone()], [v_keyword.clone()]));
                }
                crate::rt::put_v(&mut *v_port_23, adapters::spread_src(&[member_lit(v_params, "instanceLocation")?], "params.instanceLocation")?);
                crate::rt::put_v(&mut *v_called_17, method_call(v_params, &crate::lit!("validate"), &[v_itemSchema.clone(), v_val.clone(), merge_then(&ao_args_2, vec![("keywordLocation", v_t_22.clone()), ("instanceLocation", concat_then(&[v_port_23.clone()], [v_i.clone()])), ("instanceKey", v_i.clone())])?], false, false, "params.validate")?);
            }
            *v_i = increment(&to_numeric(&*v_i)?)?;
            continue;
        }
        if !(truthy(&*v_additionalItemsAllowed)) {
            crate::rt::put_v(&mut *v_port_12, adapters::loop_port("items", &[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?);
            crate::rt::put_v(&mut *v_port_13, adapters::im_get_slot(&(*v_schema), crate::slot!("items"), &crate::lit!("items"), "schema.get")?);
            crate::rt::put_v(&mut *v_r_14, traced("toPointer_toPointer", &[concat_then(&[v_port_12.clone()], [(if (strict_eq(&*v_port_13, &V::Bool(false))) { crate::lit!("items") } else { crate::lit!("additionalItems") })])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_14, "error")) {
            } else {
                crate::rt::put_v(&mut *v_r_16, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[member_lit(v_params, "instanceLocation")?], "params.instanceLocation")?)], [v_i.clone()])], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_16, "error")) {
                } else {
                    crate::rt::put_v(&mut *v_called_11, method_call(&member_lit(v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("additional-items")), ("keywordLocation", v_r_14.clone()), ("instanceLocation", v_r_16.clone())])], false, false, "params.output.addError")?);
                    *v_i = increment(&to_numeric(&*v_i)?)?;
                    continue;
                }
                return Ok(v_r_16.clone());
            }
            return Ok(v_r_14.clone());
        }
        crate::rt::put_v(&mut *v_itemSchema, v_items.clone());
        crate::rt::put_v(&mut *v_keyword, crate::lit!("items"));
        if (truthy(&*v_itemSchema)) {
            if ((strict_eq(&*v_prefixItems, &V::Null)) || matches!(*v_prefixItems, V::Undef)) {
                crate::rt::put_v(&mut *v_opt_19, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_port_18, adapters::im_has(&*v_prefixItems, &*v_i, "prefixItems?.has")?);
                crate::rt::put_v(&mut *v_opt_19, v_port_18.clone());
            }
            if (truthy(&*v_opt_19)) {
                crate::rt::put_v(&mut *v_port_20, adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?);
                crate::rt::put_v(&mut *v_t_22, concat_then(&[v_port_20.clone()], [v_keyword.clone(), v_i.clone()]));
            } else {
                crate::rt::put_v(&mut *v_port_21, adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?);
                crate::rt::put_v(&mut *v_t_22, concat_then(&[v_port_21.clone()], [v_keyword.clone()]));
            }
            crate::rt::put_v(&mut *v_port_23, adapters::spread_src(&[member_lit(v_params, "instanceLocation")?], "params.instanceLocation")?);
            crate::rt::put_v(&mut *v_called_17, method_call(v_params, &crate::lit!("validate"), &[v_itemSchema.clone(), v_val.clone(), merge_then(&ao_args_2, vec![("keywordLocation", v_t_22.clone()), ("instanceLocation", concat_then(&[v_port_23.clone()], [v_i.clone()])), ("instanceKey", v_i.clone())])?], false, false, "params.validate")?);
        }
        *v_i = increment(&to_numeric(&*v_i)?)?;
        continue;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ArrayValidator_validateContains (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ArrayValidator_validateContains(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ArrayValidator_validateContains(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_minContains = crate::rt::Lv::undef();
    let mut v_maxContains = crate::rt::Lv::undef();
    let mut v_check_5 = crate::rt::Lv::undef();
    let mut v_found = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_isDefaultMinContains = crate::rt::Lv::undef();
    let mut v_r_11 = crate::rt::Lv::undef();
    let mut v_r_12 = crate::rt::Lv::undef();
    let mut v_called_9 = crate::rt::Lv::undef();
    let mut v_r_15 = crate::rt::Lv::undef();
    let mut v_r_16 = crate::rt::Lv::undef();
    let mut v_called_13 = crate::rt::Lv::undef();
    let mut t_r_4: Option<std::rc::Rc<R_ArrayValidatorvalidateItemsAgainstSchema_Found>> = None;
    let mut g_r_4 = crate::rt::Lv::undef();
    let mut v_containsSchema = crate::rt::Lv::of((adapters::im_get_slot(&v_schema, crate::slot!("contains"), &crate::lit!("contains"), "schema.get")?));
    if (!(type_is(&*v_containsSchema, "object")) || (strict_eq(&*v_containsSchema, &V::Null))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_port_2, adapters::im_get_slot(&v_schema, crate::slot!("minContains"), &crate::lit!("minContains"), "schema.get")?);
        crate::rt::put_v(&mut *v_minContains, (if ((strict_eq(&*v_port_2, &V::Null)) || matches!(*v_port_2, V::Undef)) { n(1.0_f64) } else { v_port_2.clone() }));
        crate::rt::put_v(&mut *v_maxContains, (adapters::im_get_slot(&v_schema, crate::slot!("maxContains"), &crate::lit!("maxContains"), "schema.get")?));
        { let x = (match &t_params { Some(ra2) => (if crate::rt::TRACE.with(|t| t.get()) { traced("ArrayValidator_validateItemsAgainstSchema", &[v_value.clone(), v_containsSchema.clone(), (match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], p_ArrayValidator_validateItemsAgainstSchema) } else { t_ArrayValidator_validateItemsAgainstSchema(&[], &v_value, &*v_containsSchema, ra2) }), None => traced("ArrayValidator_validateItemsAgainstSchema", &[v_value.clone(), v_containsSchema.clone(), (match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], p_ArrayValidator_validateItemsAgainstSchema) })?; match R_ArrayValidatorvalidateItemsAgainstSchema_Found::from_v(&x) { Some(r) => { t_r_4 = Some(r); } None => { t_r_4 = None; *g_r_4 = x; } } }
        crate::rt::put_v(&mut *v_check_5, destructure(&(match &t_r_4 { Some(r) => r.to_v(), None => g_r_4.clone() }), &crate::lit!("found"), &V::Null)?);
        crate::rt::put_v(&mut *v_found, ((match &t_r_4 { Some(r) => r.f_found.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_4, "found")? })));
        if (match (&*v_found, &*v_minContains,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &*v_found, &*v_minContains)?) }) {
            crate::rt::put_v(&mut *v_t_8, (match (&*v_minContains,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) == 1.0_f64)), _ => V::Bool(strict_eq(&*v_minContains, &n(1.0_f64))) }));
            if truthy(&*v_t_8) {
                crate::rt::put_v(&mut *v_t_8, not(&V::Bool(truthy(&(adapters::im_has_slot(&v_schema, crate::slot!("minContains"), &crate::lit!("minContains"), "schema.has")?)))));
            }
            crate::rt::put_v(&mut *v_isDefaultMinContains, v_t_8.clone());
            crate::rt::put_v(&mut *v_r_11, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?)], [(if (truthy(&*v_isDefaultMinContains)) { crate::lit!("contains") } else { crate::lit!("minContains") })])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_11, "error")) {
                return Ok(v_r_11.clone());
            } else {
                crate::rt::put_v(&mut *v_r_12, traced("toPointer_toPointer", &[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_12, "error")) {
                    return Ok(v_r_12.clone());
                } else {
                    crate::rt::put_v(&mut *v_called_9, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[obj_lit(vec![("error", (if (truthy(&*v_isDefaultMinContains)) { crate::lit!("not-found-contains") } else { crate::lit!("min-contains") })), ("keywordLocation", v_r_11.clone()), ("instanceLocation", v_r_12.clone()), ("context", obj_lit(vec![("minContains", v_minContains.clone()), ("found", v_found.clone())]))])], false, false, "params.output.addError")?);
                }
            }
        }
        if ((type_is(&*v_maxContains, "number")) && truthy(&(match (&*v_found, &*v_maxContains,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) > (*scalar_1))), _ => compare("gt", &*v_found, &*v_maxContains)? }))) {
            crate::rt::put_v(&mut *v_r_15, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?)], [crate::lit!("maxContains")])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_15, "error")) {
                return Ok(v_r_15.clone());
            } else {
                crate::rt::put_v(&mut *v_r_16, traced("toPointer_toPointer", &[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_16, "error")) {
                    return Ok(v_r_16.clone());
                } else {
                    crate::rt::put_v(&mut *v_called_13, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-contains")), ("keywordLocation", v_r_15.clone()), ("instanceLocation", v_r_16.clone()), ("context", obj_lit(vec![("maxContains", v_maxContains.clone()), ("found", v_found.clone())]))])], false, false, "params.output.addError")?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// validateContains (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:220#validateContains
pub fn p_ArrayValidator_validateContains(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ArrayValidator_validateContains(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_minContains = crate::rt::Lv::undef();
    let mut v_maxContains = crate::rt::Lv::undef();
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_check_5 = crate::rt::Lv::undef();
    let mut v_found = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_isDefaultMinContains = crate::rt::Lv::undef();
    let mut v_r_11 = crate::rt::Lv::undef();
    let mut v_r_12 = crate::rt::Lv::undef();
    let mut v_called_9 = crate::rt::Lv::undef();
    let mut v_r_15 = crate::rt::Lv::undef();
    let mut v_r_16 = crate::rt::Lv::undef();
    let mut v_called_13 = crate::rt::Lv::undef();
    let mut v_containsSchema = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("contains"), &crate::lit!("contains"), "schema.get")?));
    if (!(type_is(&*v_containsSchema, "object")) || (strict_eq(&*v_containsSchema, &V::Null))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_port_2, adapters::im_get_slot(&(*v_schema), crate::slot!("minContains"), &crate::lit!("minContains"), "schema.get")?);
        crate::rt::put_v(&mut *v_minContains, (if ((strict_eq(&*v_port_2, &V::Null)) || matches!(*v_port_2, V::Undef)) { n(1.0_f64) } else { v_port_2.clone() }));
        crate::rt::put_v(&mut *v_maxContains, (adapters::im_get_slot(&(*v_schema), crate::slot!("maxContains"), &crate::lit!("maxContains"), "schema.get")?));
        crate::rt::put_v(&mut *v_r_4, traced("ArrayValidator_validateItemsAgainstSchema", &[(*v_value).clone(), v_containsSchema.clone(), (*v_params).clone()], p_ArrayValidator_validateItemsAgainstSchema)?);
        crate::rt::put_v(&mut *v_check_5, destructure(&*v_r_4, &crate::lit!("found"), &V::Null)?);
        crate::rt::put_v(&mut *v_found, (member_lit(&*v_r_4, "found")?));
        if (match (&*v_found, &*v_minContains,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &*v_found, &*v_minContains)?) }) {
            crate::rt::put_v(&mut *v_t_8, (match (&*v_minContains,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) == 1.0_f64)), _ => V::Bool(strict_eq(&*v_minContains, &n(1.0_f64))) }));
            if truthy(&*v_t_8) {
                crate::rt::put_v(&mut *v_t_8, not(&V::Bool(truthy(&(adapters::im_has_slot(&(*v_schema), crate::slot!("minContains"), &crate::lit!("minContains"), "schema.has")?)))));
            }
            crate::rt::put_v(&mut *v_isDefaultMinContains, v_t_8.clone());
            crate::rt::put_v(&mut *v_r_11, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?)], [(if (truthy(&*v_isDefaultMinContains)) { crate::lit!("contains") } else { crate::lit!("minContains") })])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_11, "error")) {
                return Ok(v_r_11.clone());
            } else {
                crate::rt::put_v(&mut *v_r_12, traced("toPointer_toPointer", &[member_lit(v_params, "instanceLocation")?], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_12, "error")) {
                    return Ok(v_r_12.clone());
                } else {
                    crate::rt::put_v(&mut *v_called_9, method_call(&member_lit(v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", (if (truthy(&*v_isDefaultMinContains)) { crate::lit!("not-found-contains") } else { crate::lit!("min-contains") })), ("keywordLocation", v_r_11.clone()), ("instanceLocation", v_r_12.clone()), ("context", obj_lit(vec![("minContains", v_minContains.clone()), ("found", v_found.clone())]))])], false, false, "params.output.addError")?);
                }
            }
        }
        if ((type_is(&*v_maxContains, "number")) && truthy(&(match (&*v_found, &*v_maxContains,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) > (*scalar_1))), _ => compare("gt", &*v_found, &*v_maxContains)? }))) {
            crate::rt::put_v(&mut *v_r_15, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?)], [crate::lit!("maxContains")])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_15, "error")) {
                return Ok(v_r_15.clone());
            } else {
                crate::rt::put_v(&mut *v_r_16, traced("toPointer_toPointer", &[member_lit(v_params, "instanceLocation")?], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_16, "error")) {
                    return Ok(v_r_16.clone());
                } else {
                    crate::rt::put_v(&mut *v_called_13, method_call(&member_lit(v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-contains")), ("keywordLocation", v_r_15.clone()), ("instanceLocation", v_r_16.clone()), ("context", obj_lit(vec![("maxContains", v_maxContains.clone()), ("found", v_found.clone())]))])], false, false, "params.output.addError")?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// arrayItemsValidator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:263#arrayItemsValidator (made once)
pub fn p_ArrayValidator_arrayItemsValidator_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_ArrayValidator_arrayItemsValidator_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_ArrayValidator_arrayItemsValidator_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ArrayValidator_arrayItemsValidator_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_arrayItemsValidator_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ArrayValidator_arrayItemsValidator_value"), obj_lit(vec![("id", crate::lit!("arrayItems")), ("types", arr(vec![crate::lit!("array")])), ("validate", crate::rt::with_typed(export_value(p_ArrayValidator_arrayItemsValidator_value_lambda_28, "validate", "ArrayValidator_arrayItemsValidator_value_lambda_28"), 3009818340, t_ArrayValidator_arrayItemsValidator_value_lambda_28 as usize))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_arrayItemsValidator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// arrayContainsValidator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:283#arrayContainsValidator (made once)
pub fn p_ArrayValidator_arrayContainsValidator_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_ArrayValidator_arrayContainsValidator_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_ArrayValidator_arrayContainsValidator_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ArrayValidator_arrayContainsValidator_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_arrayContainsValidator_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ArrayValidator_arrayContainsValidator_value"), obj_lit(vec![("id", crate::lit!("arrayContains")), ("types", arr(vec![crate::lit!("array")])), ("validate", crate::rt::with_typed(export_value(p_ArrayValidator_arrayContainsValidator_value_lambda_29, "validate", "ArrayValidator_arrayContainsValidator_value_lambda_29"), 3009818340, t_ArrayValidator_arrayContainsValidator_value_lambda_29 as usize))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_arrayContainsValidator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// arrayUniqueValidator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:295#arrayUniqueValidator (made once)
pub fn p_ArrayValidator_arrayUniqueValidator_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_ArrayValidator_arrayUniqueValidator_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_ArrayValidator_arrayUniqueValidator_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ArrayValidator_arrayUniqueValidator_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_arrayUniqueValidator_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ArrayValidator_arrayUniqueValidator_value"), obj_lit(vec![("id", crate::lit!("arrayUnique")), ("types", arr(vec![crate::lit!("array")])), ("validate", crate::rt::with_typed(export_value(p_ArrayValidator_arrayUniqueValidator_value_lambda_30, "validate", "ArrayValidator_arrayUniqueValidator_value_lambda_30"), 3009818340, t_ArrayValidator_arrayUniqueValidator_value_lambda_30 as usize))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_arrayUniqueValidator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_EMAIL_INVALID (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/EmailValidator/EmailValidator.ts:3#ERROR_EMAIL_INVALID (made once)
pub fn p_EmailValidator_ERROR_EMAIL_INVALID_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_EmailValidator_ERROR_EMAIL_INVALID_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_EmailValidator_ERROR_EMAIL_INVALID_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("EmailValidator_ERROR_EMAIL_INVALID_value"))?) {
        return Ok(property(&v_app, &crate::lit!("EmailValidator_ERROR_EMAIL_INVALID_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("EmailValidator_ERROR_EMAIL_INVALID_value"), crate::lit!("email-invalid")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("EmailValidator_ERROR_EMAIL_INVALID_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateEmail (packages/json-schema/src/Validators/EmailValidator/EmailValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/EmailValidator/EmailValidator.ts:5#validateEmail
pub fn p_EmailValidator_validateEmail(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_3 = crate::rt::Lv::of(V::Bool(type_is(v_value, "string")));
    if truthy(&*v_t_3) {
        crate::rt::put_v(&mut *v_t_3, not(&V::Bool(truthy(&(adapters::port("js.test", &[(adapters::port("js.new.RegExp", &[crate::lit!("^(([^<>()[\\]\\\\.,;:\\s@\"]+(\\.[^<>()[\\]\\\\.,;:\\s@\"]+)*)|(\".+\"))@((\\[[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}])|(([a-zA-Z\\-0-9]+\\.)+[a-zA-Z]{2,}))$"), crate::lit!("")], "")?), (*v_value).clone()], "")?)))));
    }
    if (truthy(&*v_t_3)) {
        return Ok(V::Bool(false));
    } else {
        return Ok(V::Bool(true));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// emailValidator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/EmailValidator/EmailValidator.ts:18#emailValidator (made once)
pub fn p_EmailValidator_emailValidator_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_EmailValidator_emailValidator_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_EmailValidator_emailValidator_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("EmailValidator_emailValidator_value"))?) {
        return Ok(property(&v_app, &crate::lit!("EmailValidator_emailValidator_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("EmailValidator_emailValidator_value"), obj_lit(vec![("id", crate::lit!("format:email")), ("types", arr(vec![crate::lit!("string")])), ("validate", crate::rt::with_typed(export_value(p_EmailValidator_emailValidator_value_lambda_31, "validate", "EmailValidator_emailValidator_value_lambda_31"), 3009818340, t_EmailValidator_emailValidator_value_lambda_31 as usize))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("EmailValidator_emailValidator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_MIN_LENGTH (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MinMaxValidator/MinMaxValidatorErrorCodes.ts:1#ERROR_MIN_LENGTH (made once)
pub fn p_MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value"))?) {
        return Ok(property(&v_app, &crate::lit!("MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value"), crate::lit!("min-length")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_MAX_LENGTH (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MinMaxValidator/MinMaxValidatorErrorCodes.ts:2#ERROR_MAX_LENGTH (made once)
pub fn p_MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value"))?) {
        return Ok(property(&v_app, &crate::lit!("MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value"), crate::lit!("max-length")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateMinMaxArray (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidatorArray.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MinMaxValidator/MinMaxValidatorArray.ts:6#validateMinMaxArray
pub fn p_MinMaxValidatorArray_validateMinMaxArray(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_output = args.get(2).unwrap_or(&V::Undef);
    if truthy(&is_undefined(v_value)) {
        return Ok(V::Undef);
    }
    let mut v_minItems = crate::rt::Lv::undef();
    let mut v_maxItems = crate::rt::Lv::undef();
    let mut v_port_4 = crate::rt::Lv::undef();
    let mut v_called_5 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_called_9 = crate::rt::Lv::undef();
    let mut v_called_10 = crate::rt::Lv::undef();
    {
        crate::rt::put_v(&mut *v_minItems, (adapters::im_get_slot(&(*v_schema), crate::slot!("minItems"), &crate::lit!("minItems"), "schema.get")?));
        crate::rt::put_v(&mut *v_maxItems, (adapters::im_get_slot(&(*v_schema), crate::slot!("maxItems"), &crate::lit!("maxItems"), "schema.get")?));
        if (truthy(&*v_minItems)) {
            if (truthy(&(adapters::is_list_of(&(*v_value))?))) {
                crate::rt::put_v(&mut *v_port_4, adapters::port("immutable.size", &[(*v_value).clone()], "")?);
                if (match (&*v_port_4, &*v_minItems,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &*v_port_4, &*v_minItems)?) }) {
                    crate::rt::put_v(&mut *v_called_5, method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("min-length")), ("context", obj_lit(vec![("min", v_minItems.clone())]))])], false, false, "output.addError")?);
                }
            } else if (kind_is(v_value, "list")) {
                if truthy(&compare("lt", &length_of(v_value), &*v_minItems)?) {
                    crate::rt::put_v(&mut *v_called_6, method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("min-length")), ("context", obj_lit(vec![("min", v_minItems.clone())]))])], false, false, "output.addError")?);
                }
            }
        }
        if (truthy(&*v_maxItems)) {
            if (truthy(&(adapters::is_list_of(&(*v_value))?))) {
                crate::rt::put_v(&mut *v_port_8, adapters::port("immutable.size", &[(*v_value).clone()], "")?);
                if (match (&*v_port_8, &*v_maxItems,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) > (*scalar_1)), _ => truthy(&compare("gt", &*v_port_8, &*v_maxItems)?) }) {
                    crate::rt::put_v(&mut *v_called_9, method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-length")), ("context", obj_lit(vec![("max", v_maxItems.clone())]))])], false, false, "output.addError")?);
                }
            } else if (kind_is(v_value, "list")) {
                if truthy(&compare("gt", &length_of(v_value), &*v_maxItems)?) {
                    crate::rt::put_v(&mut *v_called_10, method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-length")), ("context", obj_lit(vec![("max", v_maxItems.clone())]))])], false, false, "output.addError")?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateMinMaxNumber (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidatorNumber.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MinMaxValidator/MinMaxValidatorNumber.ts:5#validateMinMaxNumber
pub fn p_MinMaxValidatorNumber_validateMinMaxNumber(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_output = args.get(2).unwrap_or(&V::Undef);
    if truthy(&is_undefined(v_value)) {
        return Ok(V::Undef);
    }
    let mut v_minimum = crate::rt::Lv::undef();
    let mut v_exclusiveMinimum = crate::rt::Lv::undef();
    let mut v_maximum = crate::rt::Lv::undef();
    let mut v_exclusiveMaximum = crate::rt::Lv::undef();
    let mut v_called_5 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_called_7 = crate::rt::Lv::undef();
    let mut v_called_8 = crate::rt::Lv::undef();
    let mut v_called_9 = crate::rt::Lv::undef();
    let mut v_called_10 = crate::rt::Lv::undef();
    let mut v_called_11 = crate::rt::Lv::undef();
    let mut v_called_12 = crate::rt::Lv::undef();
    {
        crate::rt::put_v(&mut *v_minimum, (method_call(v_schema, &crate::lit!("get"), &[crate::lit!("minimum")], false, false, "schema.get")?));
        crate::rt::put_v(&mut *v_exclusiveMinimum, (method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMinimum")], false, false, "schema.get")?));
        crate::rt::put_v(&mut *v_maximum, (method_call(v_schema, &crate::lit!("get"), &[crate::lit!("maximum")], false, false, "schema.get")?));
        crate::rt::put_v(&mut *v_exclusiveMaximum, (method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMaximum")], false, false, "schema.get")?));
        if (type_is(v_value, "number")) {
            if (type_is(&*v_minimum, "number")) {
                if (type_is(&*v_exclusiveMinimum, "boolean")) {
                    if ((truthy(&*v_exclusiveMinimum)) && truthy(&(match (v_value, &*v_minimum,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) <= (*scalar_1))), _ => compare("le", v_value, &*v_minimum)? }))) {
                        crate::rt::put_v(&mut *v_called_5, method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("min-length")), ("context", obj_lit(vec![("exclMin", v_minimum.clone())]))])], false, false, "output.addError")?);
                    } else if (!(truthy(&*v_exclusiveMinimum)) && truthy(&(match (v_value, &*v_minimum,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", v_value, &*v_minimum)? }))) {
                        crate::rt::put_v(&mut *v_called_6, method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("min-length")), ("context", obj_lit(vec![("min", v_minimum.clone())]))])], false, false, "output.addError")?);
                    }
                } else if (match (v_value, &*v_minimum,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", v_value, &*v_minimum)?) }) {
                    crate::rt::put_v(&mut *v_called_7, method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("min-length")), ("context", obj_lit(vec![("min", v_minimum.clone())]))])], false, false, "output.addError")?);
                }
            }
            if (type_is(&*v_exclusiveMinimum, "number")) {
                if (match (v_value, &*v_exclusiveMinimum,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) <= (*scalar_1)), _ => truthy(&compare("le", v_value, &*v_exclusiveMinimum)?) }) {
                    crate::rt::put_v(&mut *v_called_8, method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("min-length")), ("context", obj_lit(vec![("exclMin", v_exclusiveMinimum.clone())]))])], false, false, "output.addError")?);
                }
            }
            if (type_is(&*v_maximum, "number")) {
                if (type_is(&*v_exclusiveMaximum, "boolean")) {
                    if ((truthy(&*v_exclusiveMaximum)) && truthy(&(match (v_value, &*v_maximum,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) >= (*scalar_1))), _ => compare("ge", v_value, &*v_maximum)? }))) {
                        crate::rt::put_v(&mut *v_called_9, method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-length")), ("context", obj_lit(vec![("exclMax", v_maximum.clone())]))])], false, false, "output.addError")?);
                    } else if (!(truthy(&*v_exclusiveMaximum)) && truthy(&(match (v_value, &*v_maximum,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) > (*scalar_1))), _ => compare("gt", v_value, &*v_maximum)? }))) {
                        crate::rt::put_v(&mut *v_called_10, method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-length")), ("context", obj_lit(vec![("max", v_maximum.clone())]))])], false, false, "output.addError")?);
                    }
                } else if (match (v_value, &*v_maximum,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) > (*scalar_1)), _ => truthy(&compare("gt", v_value, &*v_maximum)?) }) {
                    crate::rt::put_v(&mut *v_called_11, method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-length")), ("context", obj_lit(vec![("max", v_maximum.clone())]))])], false, false, "output.addError")?);
                }
            }
            if (type_is(&*v_exclusiveMaximum, "number")) {
                if (match (v_value, &*v_exclusiveMaximum,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) >= (*scalar_1)), _ => truthy(&compare("ge", v_value, &*v_exclusiveMaximum)?) }) {
                    crate::rt::put_v(&mut *v_called_12, method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-length")), ("context", obj_lit(vec![("exclMax", v_exclusiveMaximum.clone())]))])], false, false, "output.addError")?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateMinMaxString (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidatorString.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MinMaxValidator/MinMaxValidatorString.ts:5#validateMinMaxString
pub fn p_MinMaxValidatorString_validateMinMaxString(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_output = args.get(2).unwrap_or(&V::Undef);
    if truthy(&is_undefined(v_value)) {
        return Ok(V::Undef);
    }
    let mut v_minLength = crate::rt::Lv::undef();
    let mut v_maxLength = crate::rt::Lv::undef();
    let mut v_called_3 = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    {
        if (type_is(v_value, "string")) {
            crate::rt::put_v(&mut *v_minLength, (method_call(v_schema, &crate::lit!("get"), &[crate::lit!("minLength")], false, false, "schema.get")?));
            crate::rt::put_v(&mut *v_maxLength, (method_call(v_schema, &crate::lit!("get"), &[crate::lit!("maxLength")], false, false, "schema.get")?));
            if ((truthy(&*v_minLength)) && truthy(&(match (&*v_minLength,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) > 0.0_f64)), _ => compare("gt", &*v_minLength, &n(0.0_f64))? }))) {
                if truthy(&compare("lt", &member_lit(v_value, "length")?, &*v_minLength)?) {
                    crate::rt::put_v(&mut *v_called_3, method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("min-length")), ("context", obj_lit(vec![("min", v_minLength.clone())]))])], false, false, "output.addError")?);
                }
            }
            if ((truthy(&*v_maxLength)) && truthy(&(match (&*v_maxLength,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) > 0.0_f64)), _ => compare("gt", &*v_maxLength, &n(0.0_f64))? }))) {
                if truthy(&compare("gt", &member_lit(v_value, "length")?, &*v_maxLength)?) {
                    crate::rt::put_v(&mut *v_called_4, method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-length")), ("context", obj_lit(vec![("max", v_maxLength.clone())]))])], false, false, "output.addError")?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateMinMaxObject (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidatorObject.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MinMaxValidator/MinMaxValidatorObject.ts:6#validateMinMaxObject
pub fn p_MinMaxValidatorObject_validateMinMaxObject(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_output = args.get(2).unwrap_or(&V::Undef);
    if truthy(&is_undefined(v_value)) {
        return Ok(V::Undef);
    }
    let mut v_minProperties = crate::rt::Lv::undef();
    let mut v_maxProperties = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_called_9 = crate::rt::Lv::undef();
    let mut v_called_10 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_called_17 = crate::rt::Lv::undef();
    let mut v_called_18 = crate::rt::Lv::undef();
    {
        crate::rt::put_v(&mut *v_minProperties, (adapters::im_get_slot(&(*v_schema), crate::slot!("minProperties"), &crate::lit!("minProperties"), "schema.get")?));
        crate::rt::put_v(&mut *v_maxProperties, (adapters::im_get_slot(&(*v_schema), crate::slot!("maxProperties"), &crate::lit!("maxProperties"), "schema.get")?));
        if (truthy(&*v_minProperties)) {
            crate::rt::put_v(&mut *v_t_5, (adapters::is_map_of(&(*v_value))?));
            if !(truthy(&*v_t_5)) {
                crate::rt::put_v(&mut *v_t_5, (adapters::is_record_of(&(*v_value))?));
            }
            if (truthy(&*v_t_5)) {
                crate::rt::put_v(&mut *v_port_8, adapters::port("immutable.size", &[(adapters::lib_method("immutable.keySeq", &[(adapters::lib_method("immutable.toSeq", &[(*v_value).clone()], "value.toSeq")?)], "")?)], "")?);
                if truthy(&compare("lt", &(if (truthy(&*v_port_8)) { v_port_8.clone() } else { n(0.0_f64) }), &*v_minProperties)?) {
                    crate::rt::put_v(&mut *v_called_9, method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("min-length")), ("context", obj_lit(vec![("min", v_minProperties.clone())]))])], false, false, "output.addError")?);
                }
            } else if (type_is(v_value, "object")) {
                if truthy(&compare("lt", &length_of(&keys_of(v_value)?), &*v_minProperties)?) {
                    crate::rt::put_v(&mut *v_called_10, method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("min-length")), ("context", obj_lit(vec![("min", v_minProperties.clone())]))])], false, false, "output.addError")?);
                }
            }
        }
        if (truthy(&*v_maxProperties)) {
            crate::rt::put_v(&mut *v_t_13, (adapters::is_map_of(&(*v_value))?));
            if !(truthy(&*v_t_13)) {
                crate::rt::put_v(&mut *v_t_13, (adapters::is_record_of(&(*v_value))?));
            }
            if (truthy(&*v_t_13)) {
                crate::rt::put_v(&mut *v_port_16, adapters::port("immutable.size", &[(adapters::lib_method("immutable.keySeq", &[(adapters::lib_method("immutable.toSeq", &[(*v_value).clone()], "value.toSeq")?)], "")?)], "")?);
                if truthy(&compare("gt", &(if (truthy(&*v_port_16)) { v_port_16.clone() } else { n(0.0_f64) }), &*v_maxProperties)?) {
                    crate::rt::put_v(&mut *v_called_17, method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-length")), ("context", obj_lit(vec![("max", v_maxProperties.clone())]))])], false, false, "output.addError")?);
                }
            } else if (type_is(v_value, "object")) {
                if truthy(&compare("gt", &length_of(&keys_of(v_value)?), &*v_maxProperties)?) {
                    crate::rt::put_v(&mut *v_called_18, method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-length")), ("context", obj_lit(vec![("max", v_maxProperties.clone())]))])], false, false, "output.addError")?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_MULTIPLE_OF (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MultipleOfValidator/MultipleOfValidator.ts:1#ERROR_MULTIPLE_OF (made once)
pub fn p_MultipleOfValidator_ERROR_MULTIPLE_OF_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_MultipleOfValidator_ERROR_MULTIPLE_OF_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_MultipleOfValidator_ERROR_MULTIPLE_OF_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("MultipleOfValidator_ERROR_MULTIPLE_OF_value"))?) {
        return Ok(property(&v_app, &crate::lit!("MultipleOfValidator_ERROR_MULTIPLE_OF_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("MultipleOfValidator_ERROR_MULTIPLE_OF_value"), crate::lit!("multiple-of")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("MultipleOfValidator_ERROR_MULTIPLE_OF_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateMultipleOf (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MultipleOfValidator/MultipleOfValidator.ts:8#validateMultipleOf
pub fn p_MultipleOfValidator_validateMultipleOf(bound: &[V], args: &[V]) -> R {
    let v_multipleOf = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_r_5 = crate::rt::Lv::undef();
    let mut v_scale = crate::rt::Lv::undef();
    if ((type_is(v_value, "number")) && (type_is(v_multipleOf, "number"))) {
        crate::rt::put_v(&mut *v_t_3, not(&V::Bool(truthy(&(adapters::port("js.Number.isFinite", &[(*v_value).clone()], "Number.isFinite")?)))));
        if truthy(&not(&*v_t_3)) {
            crate::rt::put_v(&mut *v_t_3, not(&V::Bool(truthy(&(adapters::port("js.Number.isFinite", &[(*v_multipleOf).clone()], "Number.isFinite")?)))));
        }
        if ((truthy(&*v_t_3)) || (strict_eq(v_multipleOf, &n(0.0_f64)))) {
            return Ok(V::Bool(false));
        } else {
            crate::rt::put_v(&mut *v_r_4, p_MultipleOfValidator_getScale(&[], &[(*v_value).clone()])?);
            crate::rt::put_v(&mut *v_r_5, p_MultipleOfValidator_getScale(&[], &[(*v_multipleOf).clone()])?);
            crate::rt::put_v(&mut *v_scale, (adapters::port("js.Math.max", &[v_r_4.clone(), v_r_5.clone()], "Math.max")?));
            return Ok(V::Bool(strict_eq(&(remainder(&((adapters::port("js.BigInt", &[(adapters::port("js.Math.round", &[(match (v_value, &*v_scale,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) * (*scalar_1))), _ => arith("mul", v_value, &*v_scale)? })], "Math.round")?)], "BigInt")?)), &((adapters::port("js.BigInt", &[(adapters::port("js.Math.round", &[arith("mul", v_multipleOf, &*v_scale)?], "Math.round")?)], "BigInt")?)))?), &(adapters::port("js.BigInt", &[crate::lit!("0")], "")?))));
        }
    } else {
        return Ok(V::Bool(true));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_ADDITIONAL_PROPERTIES (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:6#ERROR_ADDITIONAL_PROPERTIES (made once)
pub fn p_ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value"), crate::lit!("additional-properties")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ObjectValidator_validateObject (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ObjectValidator_validateObject(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ObjectValidator_validateObject(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_t_15 = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_valueProperties = crate::rt::Lv::undef();
    let mut v_schemaProperties = crate::rt::Lv::undef();
    let mut v_port_20 = crate::rt::Lv::undef();
    let mut v_r_23 = crate::rt::Lv::undef();
    let mut v_r_24 = crate::rt::Lv::undef();
    let mut v_called_21 = crate::rt::Lv::undef();
    let mut v_t_28 = crate::rt::Lv::undef();
    let mut v_t_31 = crate::rt::Lv::undef();
    let mut v_port_32 = crate::rt::Lv::undef();
    let mut v_port_34 = crate::rt::Lv::undef();
    let mut v_opt_36 = crate::rt::Lv::undef();
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let mut v_t_6 = crate::rt::Lv::of(not(&is_undefined(&v_value)));
    if truthy(&*v_t_6) {
        crate::rt::put_v(&mut *v_t_3, { let t = V::Bool(type_is(&v_value, "object")); if truthy(&t) { V::Bool(!strict_eq(&v_value, &V::Null)) } else { t } });
        if truthy(&not(&*v_t_3)) {
            crate::rt::put_v(&mut *v_t_3, (adapters::is_map_of(&v_value)?));
        }
        crate::rt::put_v(&mut *v_t_5, v_t_3.clone());
        if !(truthy(&*v_t_5)) {
            crate::rt::put_v(&mut *v_t_5, (adapters::is_record_of(&v_value)?));
        }
        crate::rt::put_v(&mut *v_t_6, v_t_5.clone());
    }
    let mut v_t_8 = crate::rt::Lv::of(v_t_6.clone());
    if (truthy(&*v_t_8)) {
        crate::rt::put_v(&mut *v_port_7, adapters::is_list_of(&v_value)?);
        crate::rt::put_v(&mut *v_t_8, not(&V::Bool(truthy(&(if (truthy(&*v_port_7)) { v_port_7.clone() } else { V::Bool(kind_is(&v_value, "list")) })))));
    }
    let mut v_isRealObject = crate::rt::Lv::of(v_t_8.clone());
    let mut v_properties = crate::rt::Lv::of((adapters::im_get_slot(&v_schema, crate::slot!("properties"), &crate::lit!("properties"), "schema.get")?));
    let mut v_t_11 = crate::rt::Lv::of(V::Bool(strict_eq(&(adapters::im_get_slot(&v_schema, crate::slot!("additionalProperties"), &crate::lit!("additionalProperties"), "schema.get")?), &V::Bool(false))));
    if ((truthy(&((if truthy(&*v_t_11) { v_properties.clone() } else { v_t_11.clone() })))) && (truthy(&*v_isRealObject))) {
        let _ = put(&*v_scope_1, &crate::lit!("hasAdditional"), V::Bool(false)).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_t_15, (adapters::is_map_of(&v_value)?));
        if !(truthy(&*v_t_15)) {
            crate::rt::put_v(&mut *v_t_15, (adapters::is_record_of(&v_value)?));
        }
        if (truthy(&*v_t_15)) {
            crate::rt::put_v(&mut *v_t_18, (adapters::lib_method("immutable.keySeq", &[(adapters::lib_method("immutable.toSeq", &[v_value.clone()], "value.toSeq")?)], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_18, keys_of(&v_value)?);
        }
        crate::rt::put_v(&mut *v_valueProperties, v_t_18.clone());
        crate::rt::put_v(&mut *v_schemaProperties, (adapters::lib_method("immutable.keySeq", &[v_properties.clone()], "properties.keySeq")?));
        crate::rt::put_v(&mut *v_port_20, adapters::lib_method("immutable.forEach", &[v_valueProperties.clone(), proc_value(p_ObjectValidator_validateObject_lambda_32, vec![v_schemaProperties.clone(), v_scope_1.clone()], "")], "valueProperties.forEach")?);
        if (truthy(&member_lit(&*v_scope_1, "hasAdditional")?)) {
            crate::rt::put_v(&mut *v_r_23, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?)], [crate::lit!("additionalProperties")])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_23, "error")) {
                return Ok(v_r_23.clone());
            } else {
                crate::rt::put_v(&mut *v_r_24, traced("toPointer_toPointer", &[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_24, "error")) {
                    return Ok(v_r_24.clone());
                } else {
                    crate::rt::put_v(&mut *v_called_21, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("additional-properties")), ("keywordLocation", v_r_23.clone()), ("instanceLocation", v_r_24.clone())])], false, false, "params.output.addError")?);
                }
            }
        }
    }
    let mut v_propertyNames = crate::rt::Lv::of((adapters::im_get_slot(&v_schema, crate::slot!("propertyNames"), &crate::lit!("propertyNames"), "schema.get")?));
    if ((truthy(&*v_propertyNames)) && (truthy(&*v_isRealObject))) {
        crate::rt::put_v(&mut *v_t_28, (adapters::is_map_of(&v_value)?));
        if !(truthy(&*v_t_28)) {
            crate::rt::put_v(&mut *v_t_28, (adapters::is_record_of(&v_value)?));
        }
        if (truthy(&*v_t_28)) {
            crate::rt::put_v(&mut *v_t_31, (adapters::lib_method("immutable.keySeq", &[(adapters::lib_method("immutable.toSeq", &[v_value.clone()], "value.toSeq")?)], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_31, keys_of(&v_value)?);
        }
        crate::rt::put_v(&mut *v_port_32, adapters::lib_method("immutable.forEach", &[(v_t_31.clone()), crate::rt::with_typed(proc_value(p_ObjectValidator_validateObject_lambda_33, vec![(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), v_propertyNames.clone()], ""), 2209869151, t_ObjectValidator_validateObject_lambda_33 as usize)], "keys.forEach")?);
    }
    if ((truthy(&((match &t_params { Some(r) => r.f_recursive.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "recursive")? })))) && (truthy(&*v_properties))) {
        crate::rt::put_v(&mut *v_port_34, adapters::lib_method("immutable.forEach", &[v_properties.clone(), crate::rt::with_typed(proc_value(p_ObjectValidator_validateObject_lambda_34, vec![v_isRealObject.clone(), v_value.clone(), (match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), v_schema.clone()], ""), 591552515, t_ObjectValidator_validateObject_lambda_34 as usize)], "properties.forEach")?);
    } else if ((strict_eq(&*v_properties, &V::Null)) || matches!(*v_properties, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_36, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_36, (adapters::lib_method("immutable.forEach", &[v_properties.clone(), crate::rt::with_typed(proc_value(p_ObjectValidator_validateObject_lambda_35, vec![(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], ""), 591552515, t_ObjectValidator_validateObject_lambda_35 as usize)], "properties?.forEach")?));
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// validateObject (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:8#validateObject
pub fn p_ObjectValidator_validateObject(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ObjectValidator_validateObject(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_t_15 = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_valueProperties = crate::rt::Lv::undef();
    let mut v_schemaProperties = crate::rt::Lv::undef();
    let mut v_port_20 = crate::rt::Lv::undef();
    let mut v_r_23 = crate::rt::Lv::undef();
    let mut v_r_24 = crate::rt::Lv::undef();
    let mut v_called_21 = crate::rt::Lv::undef();
    let mut v_t_28 = crate::rt::Lv::undef();
    let mut v_t_31 = crate::rt::Lv::undef();
    let mut v_port_32 = crate::rt::Lv::undef();
    let mut v_port_34 = crate::rt::Lv::undef();
    let mut v_opt_36 = crate::rt::Lv::undef();
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let mut v_t_6 = crate::rt::Lv::of(not(&is_undefined(v_value)));
    if truthy(&*v_t_6) {
        crate::rt::put_v(&mut *v_t_3, { let t = V::Bool(type_is(v_value, "object")); if truthy(&t) { V::Bool(!strict_eq(v_value, &V::Null)) } else { t } });
        if truthy(&not(&*v_t_3)) {
            crate::rt::put_v(&mut *v_t_3, (adapters::is_map_of(&(*v_value))?));
        }
        crate::rt::put_v(&mut *v_t_5, v_t_3.clone());
        if !(truthy(&*v_t_5)) {
            crate::rt::put_v(&mut *v_t_5, (adapters::is_record_of(&(*v_value))?));
        }
        crate::rt::put_v(&mut *v_t_6, v_t_5.clone());
    }
    let mut v_t_8 = crate::rt::Lv::of(v_t_6.clone());
    if (truthy(&*v_t_8)) {
        crate::rt::put_v(&mut *v_port_7, adapters::is_list_of(&(*v_value))?);
        crate::rt::put_v(&mut *v_t_8, not(&V::Bool(truthy(&(if (truthy(&*v_port_7)) { v_port_7.clone() } else { V::Bool(kind_is(v_value, "list")) })))));
    }
    let mut v_isRealObject = crate::rt::Lv::of(v_t_8.clone());
    let mut v_properties = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("properties"), &crate::lit!("properties"), "schema.get")?));
    let mut v_t_11 = crate::rt::Lv::of(V::Bool(strict_eq(&(adapters::im_get_slot(&(*v_schema), crate::slot!("additionalProperties"), &crate::lit!("additionalProperties"), "schema.get")?), &V::Bool(false))));
    if ((truthy(&((if truthy(&*v_t_11) { v_properties.clone() } else { v_t_11.clone() })))) && (truthy(&*v_isRealObject))) {
        let _ = put(&*v_scope_1, &crate::lit!("hasAdditional"), V::Bool(false)).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_t_15, (adapters::is_map_of(&(*v_value))?));
        if !(truthy(&*v_t_15)) {
            crate::rt::put_v(&mut *v_t_15, (adapters::is_record_of(&(*v_value))?));
        }
        if (truthy(&*v_t_15)) {
            crate::rt::put_v(&mut *v_t_18, (adapters::lib_method("immutable.keySeq", &[(adapters::lib_method("immutable.toSeq", &[(*v_value).clone()], "value.toSeq")?)], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_18, keys_of(v_value)?);
        }
        crate::rt::put_v(&mut *v_valueProperties, v_t_18.clone());
        crate::rt::put_v(&mut *v_schemaProperties, (adapters::lib_method("immutable.keySeq", &[v_properties.clone()], "properties.keySeq")?));
        crate::rt::put_v(&mut *v_port_20, adapters::lib_method("immutable.forEach", &[v_valueProperties.clone(), proc_value(p_ObjectValidator_validateObject_lambda_32, vec![v_schemaProperties.clone(), v_scope_1.clone()], "")], "valueProperties.forEach")?);
        if (truthy(&member_lit(&*v_scope_1, "hasAdditional")?)) {
            crate::rt::put_v(&mut *v_r_23, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?)], [crate::lit!("additionalProperties")])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_23, "error")) {
                return Ok(v_r_23.clone());
            } else {
                crate::rt::put_v(&mut *v_r_24, traced("toPointer_toPointer", &[member_lit(v_params, "instanceLocation")?], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_24, "error")) {
                    return Ok(v_r_24.clone());
                } else {
                    crate::rt::put_v(&mut *v_called_21, method_call(&member_lit(v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("additional-properties")), ("keywordLocation", v_r_23.clone()), ("instanceLocation", v_r_24.clone())])], false, false, "params.output.addError")?);
                }
            }
        }
    }
    let mut v_propertyNames = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("propertyNames"), &crate::lit!("propertyNames"), "schema.get")?));
    if ((truthy(&*v_propertyNames)) && (truthy(&*v_isRealObject))) {
        crate::rt::put_v(&mut *v_t_28, (adapters::is_map_of(&(*v_value))?));
        if !(truthy(&*v_t_28)) {
            crate::rt::put_v(&mut *v_t_28, (adapters::is_record_of(&(*v_value))?));
        }
        if (truthy(&*v_t_28)) {
            crate::rt::put_v(&mut *v_t_31, (adapters::lib_method("immutable.keySeq", &[(adapters::lib_method("immutable.toSeq", &[(*v_value).clone()], "value.toSeq")?)], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_31, keys_of(v_value)?);
        }
        crate::rt::put_v(&mut *v_port_32, adapters::lib_method("immutable.forEach", &[(v_t_31.clone()), crate::rt::with_typed(proc_value(p_ObjectValidator_validateObject_lambda_33, vec![(*v_params).clone(), v_propertyNames.clone()], ""), 2209869151, t_ObjectValidator_validateObject_lambda_33 as usize)], "keys.forEach")?);
    }
    if ((truthy(&(member_lit(v_params, "recursive")?))) && (truthy(&*v_properties))) {
        crate::rt::put_v(&mut *v_port_34, adapters::lib_method("immutable.forEach", &[v_properties.clone(), crate::rt::with_typed(proc_value(p_ObjectValidator_validateObject_lambda_34, vec![v_isRealObject.clone(), (*v_value).clone(), (*v_params).clone(), (*v_schema).clone()], ""), 591552515, t_ObjectValidator_validateObject_lambda_34 as usize)], "properties.forEach")?);
    } else if ((strict_eq(&*v_properties, &V::Null)) || matches!(*v_properties, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_36, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_36, (adapters::lib_method("immutable.forEach", &[v_properties.clone(), crate::rt::with_typed(proc_value(p_ObjectValidator_validateObject_lambda_35, vec![(*v_params).clone()], ""), 591552515, t_ObjectValidator_validateObject_lambda_35 as usize)], "properties?.forEach")?));
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// objectValidator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:95#objectValidator (made once)
pub fn p_ObjectValidator_objectValidator_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_ObjectValidator_objectValidator_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_ObjectValidator_objectValidator_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ObjectValidator_objectValidator_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ObjectValidator_objectValidator_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ObjectValidator_objectValidator_value"), obj_lit(vec![("types", arr(vec![crate::lit!("object")])), ("validate", crate::rt::with_typed(export_value(p_ObjectValidator_objectValidator_value_lambda_36, "validate", "ObjectValidator_objectValidator_value_lambda_36"), 3009818340, t_ObjectValidator_objectValidator_value_lambda_36 as usize))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ObjectValidator_objectValidator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_ONE_OF_INVALID (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/OneOfValidator/OneOfValidator.ts:6#ERROR_ONE_OF_INVALID (made once)
pub fn p_OneOfValidator_ERROR_ONE_OF_INVALID_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_OneOfValidator_ERROR_ONE_OF_INVALID_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_OneOfValidator_ERROR_ONE_OF_INVALID_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("OneOfValidator_ERROR_ONE_OF_INVALID_value"))?) {
        return Ok(property(&v_app, &crate::lit!("OneOfValidator_ERROR_ONE_OF_INVALID_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("OneOfValidator_ERROR_ONE_OF_INVALID_value"), crate::lit!("one-of-is-invalid")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("OneOfValidator_ERROR_ONE_OF_INVALID_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of OneOfValidator_validateOneOf (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_OneOfValidator_validateOneOf(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_OneOfValidator_validateOneOf(bound, a_0, a_1, a_2)); }
    let v_oneOfSchemas: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_i_4 = crate::rt::Lv::undef();
    let mut v_schema = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_made_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_list_9 = crate::rt::Lv::undef();
    let mut v_acc_11 = crate::rt::Lv::undef();
    let mut v_i_10 = crate::rt::Lv::undef();
    let mut v_err = crate::rt::Lv::undef();
    let mut v_called_13 = crate::rt::Lv::undef();
    let mut t_called_5: Option<std::rc::Rc<R_ValidatorValidator_ValidErrorsApplied>> = None;
    let mut g_called_5 = crate::rt::Lv::undef();
    let mut t_result: Option<std::rc::Rc<R_ValidatorValidator_ValidErrorsApplied>> = None;
    let mut g_result = crate::rt::Lv::undef();
    let mut v_errorCount = crate::rt::Lv::of(n(0.0_f64));
    let mut v_output = crate::rt::Lv::of((class_new(class_ValidatorOutput_ValidatorOutput(), &[])?));
    if (truthy(&(adapters::is_list_of(&v_oneOfSchemas)?))) {
        crate::rt::put_v(&mut *v_port_3, adapters::port("immutable.items", &[v_oneOfSchemas.clone()], "")?);
        crate::rt::put_v(&mut *v_i_4, n(1.0_f64));
        while truthy(&compare("le", &*v_i_4, &count(&*v_port_3)?)?) {
            crate::rt::put_v(&mut *v_schema, at(&*v_port_3, &*v_i_4)?);
            crate::rt::put_v(&mut *v_port_6, adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?);
            crate::rt::put_v(&mut *v_made_7, class_new(class_ValidatorOutput_ValidatorOutput(), &[])?);
            { let x = (match &t_params { Some(rb2) => (match crate::rt::typed_entry(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), 3009818340) { Some((e, b)) => { let ao_a0: &V = &*v_schema; if crate::rt::typed_skips(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R>(e) }; t(b, ao_a0, &v_value, &{ let s0 = concat_then(&[v_port_6.clone()], [crate::lit!("oneOf")]); let s1 = v_made_7.clone(); let s2 = obj(vec![]); let mut r: R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey { f_keywordLocation: Some(s0), f_instanceLocation: (*rb2).f_instanceLocation.clone(), f_instanceKey: (*rb2).f_instanceKey.clone(), f_output: Some(s1), f_context: Some(s2), f_validate: (*rb2).f_validate.clone(), f_recursive: (*rb2).f_recursive.clone(), f_parentSchema: (*rb2).f_parentSchema.clone(), extra: (*rb2).extra.clone(), order: crate::rt::order_add(&(*rb2).order, &[0, 3, 4]), ..Default::default() }; std::rc::Rc::new(r) }) } } None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_schema.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_6.clone()], [crate::lit!("oneOf")])), ("output", v_made_7.clone()), ("context", obj(vec![]))])?], false, false, "params.validate") }), None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_schema.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_6.clone()], [crate::lit!("oneOf")])), ("output", v_made_7.clone()), ("context", obj(vec![]))])?], false, false, "params.validate") })?; match R_ValidatorValidator_ValidErrorsApplied::from_v(&x) { Some(r) => { t_called_5 = Some(r); } None => { t_called_5 = None; *g_called_5 = x; } } }
            t_result = t_called_5.clone(); *g_result = g_called_5.clone();
            if (truthy(&(match &t_result { Some(r) => r.f_valid.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_result, "valid")? }))) {
                crate::rt::put_v(&mut *v_errorCount, n(0.0_f64));
            } else {
                *v_errorCount = increment(&to_numeric(&*v_errorCount)?)?;
                crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.forEach", &[(match &t_result { Some(r) => r.f_errors.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_result, "errors")? }), proc_value(p_OneOfValidator_validateOneOf_lambda_37, vec![v_output.clone()], "")], "result.errors.forEach")?);
                *v_i_4 = add(&*v_i_4, &n(1.0_f64))?;
                continue;
            }
            break;
        }
    }
    if (truthy(&*v_errorCount)) {
        crate::rt::put_v(&mut *v_list_9, member_lit(&*v_output, "errors")?);
        if (!(kind_is(&*v_list_9, "list")) && !(kind_is(&property(&*v_list_9, &crate::lit!("forEach"))?, "function"))) {
            return Err((adapters::port("js.new.TypeError", &[crate::lit!("output.errors.forEach is not a function")], "output.errors.forEach")?));
        } else {
            crate::rt::put_v(&mut *v_acc_11, V::Null);
            crate::rt::put_v(&mut *v_i_10, n(1.0_f64));
            while truthy(&compare("le", &*v_i_10, &count(&coalesce(&*v_list_9, &arr(vec![])))?)?) {
                crate::rt::put_v(&mut *v_err, at(&*v_list_9, &*v_i_10)?);
                crate::rt::put_v(&mut *v_called_13, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[v_err.clone()], false, false, "params.output.addError")?);
                *v_i_10 = add(&*v_i_10, &n(1.0_f64))?;
            }
        }
    }
    return Ok(obj_lit(vec![("errorCount", v_errorCount.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// validateOneOf (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/OneOfValidator/OneOfValidator.ts:8#validateOneOf
pub fn p_OneOfValidator_validateOneOf(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_OneOfValidator_validateOneOf(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_oneOfSchemas = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_i_4 = crate::rt::Lv::undef();
    let mut v_schema = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_made_7 = crate::rt::Lv::undef();
    let mut v_result = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_list_9 = crate::rt::Lv::undef();
    let mut v_acc_11 = crate::rt::Lv::undef();
    let mut v_i_10 = crate::rt::Lv::undef();
    let mut v_err = crate::rt::Lv::undef();
    let mut v_called_13 = crate::rt::Lv::undef();
    let mut v_errorCount = crate::rt::Lv::of(n(0.0_f64));
    let mut v_output = crate::rt::Lv::of((class_new(class_ValidatorOutput_ValidatorOutput(), &[])?));
    if (truthy(&(adapters::is_list_of(&(*v_oneOfSchemas))?))) {
        crate::rt::put_v(&mut *v_port_3, adapters::port("immutable.items", &[(*v_oneOfSchemas).clone()], "")?);
        crate::rt::put_v(&mut *v_i_4, n(1.0_f64));
        while truthy(&compare("le", &*v_i_4, &count(&*v_port_3)?)?) {
            crate::rt::put_v(&mut *v_schema, at(&*v_port_3, &*v_i_4)?);
            crate::rt::put_v(&mut *v_port_6, adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?);
            crate::rt::put_v(&mut *v_made_7, class_new(class_ValidatorOutput_ValidatorOutput(), &[])?);
            crate::rt::put_v(&mut *v_result, (method_call(v_params, &crate::lit!("validate"), &[v_schema.clone(), (*v_value).clone(), merge_then(&[(*v_params).clone()], vec![("keywordLocation", concat_then(&[v_port_6.clone()], [crate::lit!("oneOf")])), ("output", v_made_7.clone()), ("context", obj(vec![]))])?], false, false, "params.validate")?));
            if (truthy(&member_lit(&*v_result, "valid")?)) {
                crate::rt::put_v(&mut *v_errorCount, n(0.0_f64));
            } else {
                *v_errorCount = increment(&to_numeric(&*v_errorCount)?)?;
                crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.forEach", &[member_lit(&*v_result, "errors")?, proc_value(p_OneOfValidator_validateOneOf_lambda_37, vec![v_output.clone()], "")], "result.errors.forEach")?);
                *v_i_4 = add(&*v_i_4, &n(1.0_f64))?;
                continue;
            }
            break;
        }
    }
    if (truthy(&*v_errorCount)) {
        crate::rt::put_v(&mut *v_list_9, member_lit(&*v_output, "errors")?);
        if (!(kind_is(&*v_list_9, "list")) && !(kind_is(&property(&*v_list_9, &crate::lit!("forEach"))?, "function"))) {
            return Err((adapters::port("js.new.TypeError", &[crate::lit!("output.errors.forEach is not a function")], "output.errors.forEach")?));
        } else {
            crate::rt::put_v(&mut *v_acc_11, V::Null);
            crate::rt::put_v(&mut *v_i_10, n(1.0_f64));
            while truthy(&compare("le", &*v_i_10, &count(&coalesce(&*v_list_9, &arr(vec![])))?)?) {
                crate::rt::put_v(&mut *v_err, at(&*v_list_9, &*v_i_10)?);
                crate::rt::put_v(&mut *v_called_13, method_call(&member_lit(v_params, "output")?, &crate::lit!("addError"), &[v_err.clone()], false, false, "params.output.addError")?);
                *v_i_10 = add(&*v_i_10, &n(1.0_f64))?;
            }
        }
    }
    return Ok(obj_lit(vec![("errorCount", v_errorCount.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// oneOfValidator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/OneOfValidator/OneOfValidator.ts:50#oneOfValidator (made once)
pub fn p_OneOfValidator_oneOfValidator_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_OneOfValidator_oneOfValidator_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_OneOfValidator_oneOfValidator_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("OneOfValidator_oneOfValidator_value"))?) {
        return Ok(property(&v_app, &crate::lit!("OneOfValidator_oneOfValidator_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("OneOfValidator_oneOfValidator_value"), obj_lit(vec![("validate", crate::rt::with_typed(export_value(p_OneOfValidator_oneOfValidator_value_lambda_38, "validate", "OneOfValidator_oneOfValidator_value_lambda_38"), 3009818340, t_OneOfValidator_oneOfValidator_value_lambda_38 as usize))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("OneOfValidator_oneOfValidator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_PATTERN (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/PatternValidator/PatternValidator.ts:1#ERROR_PATTERN (made once)
pub fn p_PatternValidator_ERROR_PATTERN_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_PatternValidator_ERROR_PATTERN_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_PatternValidator_ERROR_PATTERN_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("PatternValidator_ERROR_PATTERN_value"))?) {
        return Ok(property(&v_app, &crate::lit!("PatternValidator_ERROR_PATTERN_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("PatternValidator_ERROR_PATTERN_value"), crate::lit!("pattern-not-matching")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("PatternValidator_ERROR_PATTERN_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validatePattern (packages/json-schema/src/Validators/PatternValidator/PatternValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/PatternValidator/PatternValidator.ts:3#validatePattern
pub fn p_PatternValidator_validatePattern(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let v_pattern = args.get(1).unwrap_or(&V::Undef);
    if (truthy(&(V::Bool(type_is(v_value, "string")))) && (truthy(v_pattern))) {
        return Ok(V::Bool(!strict_eq(&V::Null, &(method_call(v_value, &crate::lit!("match"), &[(*v_pattern).clone()], false, false, "value.match")?))));
    } else {
        return Ok(V::Bool(true));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_NOT_SET (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/RequiredValidator/RequiredValidator.ts:6#ERROR_NOT_SET (made once)
pub fn p_RequiredValidator_ERROR_NOT_SET_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_RequiredValidator_ERROR_NOT_SET_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_RequiredValidator_ERROR_NOT_SET_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("RequiredValidator_ERROR_NOT_SET_value"))?) {
        return Ok(property(&v_app, &crate::lit!("RequiredValidator_ERROR_NOT_SET_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("RequiredValidator_ERROR_NOT_SET_value"), crate::lit!("required-not-set")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("RequiredValidator_ERROR_NOT_SET_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// checkValueExists (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/RequiredValidator/RequiredValidator.ts:8#checkValueExists
pub fn p_RequiredValidator_checkValueExists(bound: &[V], args: &[V]) -> R {
    let v_type = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_valType = crate::rt::Lv::of(type_of(v_value));
    if (strict_eq(&*v_valType, &crate::lit!("undefined"))) {
        return Ok(V::Bool(false));
    } else {
        if ((truthy(&(traced("schemaTypeIs_schemaTypeIs", &[(*v_type).clone(), crate::lit!("string")], p_schemaTypeIs_schemaTypeIs)?))) && (strict_eq(&*v_valType, &crate::lit!("string")))) {
            return Ok(V::Bool(!strict_eq(v_value, &crate::lit!(""))));
        } else {
            crate::rt::put_v(&mut *v_t_3, V::Bool(strict_eq(&*v_valType, &crate::lit!("string"))));
            if truthy(&*v_t_3) {
                crate::rt::put_v(&mut *v_t_3, (traced("schemaTypeIs_schemaTypeIsNumeric", &[(*v_type).clone()], p_schemaTypeIs_schemaTypeIsNumeric)?));
            }
            if (truthy(&*v_t_3)) {
                return Ok(V::Bool(!strict_eq(v_value, &crate::lit!(""))));
            } else {
                return Ok(V::Bool(true));
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// requiredValidator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/RequiredValidator/RequiredValidator.ts:29#requiredValidator (made once)
pub fn p_RequiredValidator_requiredValidator_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_RequiredValidator_requiredValidator_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_RequiredValidator_requiredValidator_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("RequiredValidator_requiredValidator_value"))?) {
        return Ok(property(&v_app, &crate::lit!("RequiredValidator_requiredValidator_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("RequiredValidator_requiredValidator_value"), obj_lit(vec![("handle", crate::rt::with_typed(export_value(p_RequiredValidator_requiredValidator_value_lambda_39, "handle", "RequiredValidator_requiredValidator_value_lambda_39"), 2209869151, t_RequiredValidator_requiredValidator_value_lambda_39 as usize))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("RequiredValidator_requiredValidator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// requiredValidatorLegacy (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/RequiredValidatorLegacy/RequiredValidatorLegacy.ts:8#requiredValidatorLegacy (made once)
pub fn p_RequiredValidatorLegacy_requiredValidatorLegacy_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_RequiredValidatorLegacy_requiredValidatorLegacy_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_RequiredValidatorLegacy_requiredValidatorLegacy_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("RequiredValidatorLegacy_requiredValidatorLegacy_value"))?) {
        return Ok(property(&v_app, &crate::lit!("RequiredValidatorLegacy_requiredValidatorLegacy_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("RequiredValidatorLegacy_requiredValidatorLegacy_value"), obj_lit(vec![("id", crate::lit!("required")), ("validate", crate::rt::with_typed(export_value(p_RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40, "validate", "RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40"), 3009818340, t_RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40 as usize))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("RequiredValidatorLegacy_requiredValidatorLegacy_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_WRONG_TYPE (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/TypeValidator/TypeValidator.ts:4#ERROR_WRONG_TYPE (made once)
pub fn p_TypeValidator_ERROR_WRONG_TYPE_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_TypeValidator_ERROR_WRONG_TYPE_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_TypeValidator_ERROR_WRONG_TYPE_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("TypeValidator_ERROR_WRONG_TYPE_value"))?) {
        return Ok(property(&v_app, &crate::lit!("TypeValidator_ERROR_WRONG_TYPE_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("TypeValidator_ERROR_WRONG_TYPE_value"), crate::lit!("wrong-type")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("TypeValidator_ERROR_WRONG_TYPE_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateType (packages/json-schema/src/Validators/TypeValidator/TypeValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/TypeValidator/TypeValidator.ts:6#validateType
pub fn p_TypeValidator_validateType(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let v_type = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_t_17 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_t_16 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_t_15 = crate::rt::Lv::undef();
    if (truthy(&is_undefined(v_value)) || truthy(&is_undefined(v_type))) {
        return Ok(V::Bool(true));
    } else {
        if (strict_eq(v_type, &crate::lit!("string"))) {
            return Ok((p_TypeValidator_validateType_lambda_41(&[], &[(*v_value).clone(), crate::lit!("string")])?));
        } else if (strict_eq(v_type, &crate::lit!("number"))) {
            return Ok((p_TypeValidator_validateType_lambda_41(&[], &[(*v_value).clone(), crate::lit!("number")])?));
        } else if (strict_eq(v_type, &crate::lit!("integer"))) {
            crate::rt::put_v(&mut *v_t_6, not(&V::Bool(truthy(&(adapters::port("js.isNaN", &[(adapters::port("js.Number", &[(*v_value).clone()], "Number")?)], "isNaN")?)))));
            if truthy(&*v_t_6) {
                crate::rt::put_v(&mut *v_t_6, (adapters::port("js.Number.isInteger", &[(*v_value).clone()], "Number.isInteger")?));
            }
            return Ok(v_t_6.clone());
        } else if (strict_eq(v_type, &crate::lit!("boolean"))) {
            return Ok((p_TypeValidator_validateType_lambda_41(&[], &[(*v_value).clone(), crate::lit!("boolean")])?));
        } else if (strict_eq(v_type, &crate::lit!("array"))) {
            crate::rt::put_v(&mut *v_t_9, V::Bool(kind_is(v_value, "list")));
            if truthy(&not(&*v_t_9)) {
                crate::rt::put_v(&mut *v_t_9, (adapters::is_list_of(&(*v_value))?));
            }
            return Ok(v_t_9.clone());
        } else if (strict_eq(v_type, &crate::lit!("object"))) {
            crate::rt::put_v(&mut *v_t_17, V::Bool(!strict_eq(&V::Null, v_value)));
            if truthy(&*v_t_17) {
                crate::rt::put_v(&mut *v_t_11, V::Bool(kind_is(v_value, "list")));
                if truthy(&not(&*v_t_11)) {
                    crate::rt::put_v(&mut *v_t_11, (adapters::is_list_of(&(*v_value))?));
                }
                crate::rt::put_v(&mut *v_t_16, not(&V::Bool(truthy(&*v_t_11))));
                if truthy(&*v_t_16) {
                    crate::rt::put_v(&mut *v_t_13, V::Bool(type_is(v_value, "object")));
                    if truthy(&not(&*v_t_13)) {
                        crate::rt::put_v(&mut *v_t_13, (adapters::is_map_of(&(*v_value))?));
                    }
                    crate::rt::put_v(&mut *v_t_15, v_t_13.clone());
                    if !(truthy(&*v_t_15)) {
                        crate::rt::put_v(&mut *v_t_15, (adapters::is_record_of(&(*v_value))?));
                    }
                    crate::rt::put_v(&mut *v_t_16, v_t_15.clone());
                }
                crate::rt::put_v(&mut *v_t_17, v_t_16.clone());
            }
            return Ok(v_t_17.clone());
        } else if (strict_eq(v_type, &crate::lit!("null"))) {
            return Ok(V::Bool(strict_eq(&V::Null, v_value)));
        } else {
            return Ok(V::Bool(false));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateTypes (packages/json-schema/src/Validators/TypeValidator/TypeValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/TypeValidator/TypeValidator.ts:45#validateTypes
pub fn p_TypeValidator_validateTypes(bound: &[V], args: &[V]) -> R {
    crate::rt::reuse_call({ static SITE: u8 = 0; &SITE as *const u8 as usize }, bound, args, usize::MAX, "", p_TypeValidator_validateTypes_run)
}
fn p_TypeValidator_validateTypes_run(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let mut v_type = arg(args, 1);
    if truthy(&is_undefined(v_value)) {
        return Ok(V::Bool(true));
    } else {
        if (type_is(&v_type, "string")) {
            v_type = (adapters::port("immutable.List", &[arr(vec![v_type.clone()])], "List")?);
        }
        return Ok((adapters::lib_method("immutable.reduce", &[v_type.clone(), proc_value(p_TypeValidator_validateTypes_lambda_42, vec![(*v_value).clone()], ""), V::Bool(false)], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_CONST_MISMATCH (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ValueValidator/valueValidatorConst.ts:4#ERROR_CONST_MISMATCH (made once)
pub fn p_valueValidatorConst_ERROR_CONST_MISMATCH_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_valueValidatorConst_ERROR_CONST_MISMATCH_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_valueValidatorConst_ERROR_CONST_MISMATCH_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("valueValidatorConst_ERROR_CONST_MISMATCH_value"))?) {
        return Ok(property(&v_app, &crate::lit!("valueValidatorConst_ERROR_CONST_MISMATCH_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("valueValidatorConst_ERROR_CONST_MISMATCH_value"), crate::lit!("const-mismatch")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("valueValidatorConst_ERROR_CONST_MISMATCH_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateConst (packages/json-schema/src/Validators/ValueValidator/valueValidatorConst.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ValueValidator/valueValidatorConst.ts:6#validateConst
pub fn p_valueValidatorConst_validateConst(bound: &[V], args: &[V]) -> R {
    let mut v__const = arg(args, 0);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let mut v_tValue = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    if (matches!(v__const, V::Undef) || truthy(&is_undefined(v_value))) {
        return Ok(V::Bool(true));
    } else {
        crate::rt::put_v(&mut *v_tValue, (*v_value).clone());
        if (kind_is(v_value, "list")) {
            crate::rt::put_v(&mut *v_tValue, (adapters::port("immutable.List", &[(adapters::port("immutable.fromJS", &[(*v_value).clone()], "fromJS")?)], "List")?));
        } else {
            crate::rt::put_v(&mut *v_t_4, { let t = V::Bool(type_is(v_value, "object")); if truthy(&t) { V::Bool(!strict_eq(v_value, &V::Null)) } else { t } });
            if truthy(&*v_t_4) {
                crate::rt::put_v(&mut *v_t_4, not(&V::Bool(truthy(&(adapters::port("immutable.isImmutable", &[(*v_value).clone()], "isImmutable")?)))));
            }
            crate::rt::put_v(&mut *v_t_6, v_t_4.clone());
            if (truthy(&*v_t_6)) {
                crate::rt::put_v(&mut *v_t_6, not(&V::Bool(truthy(&(adapters::is_record_of(&(*v_value))?)))));
            }
            if (truthy(&*v_t_6)) {
                crate::rt::put_v(&mut *v_tValue, (adapters::port("immutable.Map", &[(adapters::port("immutable.fromJS", &[(*v_value).clone()], "fromJS")?)], "Map")?));
            }
        }
        crate::rt::put_v(&mut *v_t_9, V::Bool(type_is(&v__const, "object")));
        crate::rt::put_v(&mut *v_t_11, (if truthy(&*v_t_9) { v__const.clone() } else { v_t_9.clone() }));
        if (truthy(&*v_t_11)) {
            crate::rt::put_v(&mut *v_t_11, not(&V::Bool(truthy(&(adapters::port("immutable.isImmutable", &[v__const.clone()], "isImmutable")?)))));
        }
        crate::rt::put_v(&mut *v_t_13, v_t_11.clone());
        if (truthy(&*v_t_13)) {
            crate::rt::put_v(&mut *v_t_13, not(&V::Bool(truthy(&(adapters::is_record_of(&v__const)?)))));
        }
        if (truthy(&*v_t_13)) {
            v__const = (adapters::port("immutable.fromJS", &[v__const.clone()], "fromJS")?);
        }
        return Ok((traced("isEqual_isEqual", &[v_tValue.clone(), v__const.clone()], p_isEqual_isEqual)?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_ENUM_MISMATCH (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ValueValidator/valueValidatorEnum.ts:3#ERROR_ENUM_MISMATCH (made once)
pub fn p_valueValidatorEnum_ERROR_ENUM_MISMATCH_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_valueValidatorEnum_ERROR_ENUM_MISMATCH_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_valueValidatorEnum_ERROR_ENUM_MISMATCH_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("valueValidatorEnum_ERROR_ENUM_MISMATCH_value"))?) {
        return Ok(property(&v_app, &crate::lit!("valueValidatorEnum_ERROR_ENUM_MISMATCH_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("valueValidatorEnum_ERROR_ENUM_MISMATCH_value"), crate::lit!("enum-mismatch")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("valueValidatorEnum_ERROR_ENUM_MISMATCH_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateEnum (packages/json-schema/src/Validators/ValueValidator/valueValidatorEnum.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ValueValidator/valueValidatorEnum.ts:5#validateEnum
pub fn p_valueValidatorEnum_validateEnum(bound: &[V], args: &[V]) -> R {
    crate::rt::reuse_call({ static SITE: u8 = 0; &SITE as *const u8 as usize }, bound, args, usize::MAX, "", p_valueValidatorEnum_validateEnum_run)
}
fn p_valueValidatorEnum_validateEnum_run(bound: &[V], args: &[V]) -> R {
    let mut v__enum = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_enm = crate::rt::Lv::undef();
    if (matches!(v__enum, V::Undef) || matches!(v_value, V::Undef)) {
        return Ok(V::Bool(true));
    } else {
        if (kind_is(&v__enum, "list")) {
            v__enum = (adapters::port("immutable.List", &[(adapters::port("immutable.fromJS", &[v__enum.clone()], "fromJS")?)], "List")?);
        }
        if ((!strict_eq(&v_value, &V::Null)) && (type_is(&v_value, "object"))) {
            if (kind_is(&v_value, "list")) {
                v_value = (adapters::port("immutable.List", &[(adapters::port("immutable.fromJS", &[v_value.clone()], "fromJS")?)], "List")?);
            } else {
                crate::rt::put_v(&mut *v_t_7, not(&V::Bool(truthy(&(adapters::is_list_of(&v_value)?)))));
                if truthy(&*v_t_7) {
                    crate::rt::put_v(&mut *v_t_7, not(&V::Bool(truthy(&(adapters::is_map_of(&v_value)?)))));
                }
                if (truthy(&*v_t_7)) {
                    v_value = (adapters::port("immutable.Map", &[(adapters::port("immutable.fromJS", &[v_value.clone()], "fromJS")?)], "Map")?);
                }
            }
            crate::rt::put_v(&mut *v_t_12, (adapters::is_list_of(&v_value)?));
            if !(truthy(&*v_t_12)) {
                crate::rt::put_v(&mut *v_t_12, (adapters::is_map_of(&v_value)?));
            }
            if (truthy(&*v_t_12)) {
                let mut ao_it_port_13 = adapters::for_of(&[v__enum.clone()], "_enum")?;
                while let Some(ao_x) = ao_it_port_13.next_value()? {
                    crate::rt::put_v(&mut *v_enm, ao_x);
                    if (truthy(&(adapters::lib_method("immutable.equals", &[v_value.clone(), v_enm.clone()], "value.equals")?))) {
                    } else {
                        continue;
                    }
                    return Ok(V::Bool(true));
                    break;
                }
                return Ok(V::Bool(false));
            }
        }
        if (truthy(&(adapters::is_list_of(&v__enum)?))) {
            if !(truthy(&(adapters::lib_method("immutable.contains", &[v__enum.clone(), v_value.clone()], "_enum.contains")?))) {
                return Ok(V::Bool(false));
            }
        }
        return Ok(V::Bool(true));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// newMockStateNested (packages/json-schema/tests/mocks/ValidatorState.mock.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/tests/mocks/ValidatorState.mock.ts:8#newMockStateNested
pub fn p_ValidatorState_mock_newMockStateNested(bound: &[V], args: &[V]) -> R {
    return Ok(obj_lit(vec![("validate", (p_ValidatorState_mock_validate_value(&[], &[])?))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// newMockState (packages/json-schema/tests/mocks/ValidatorState.mock.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/tests/mocks/ValidatorState.mock.ts:12#newMockState
pub fn p_ValidatorState_mock_newMockState(bound: &[V], args: &[V]) -> R {
    let mut v_made_1 = crate::rt::Lv::of(class_new(class_ValidatorOutput_ValidatorOutput(), &[])?);
    let mut v_value_2 = crate::rt::Lv::of(p_ValidatorState_mock_validate_value(&[], &[])?);
    return Ok(obj_lit(vec![("output", v_made_1.clone()), ("validate", v_value_2.clone()), ("context", obj(vec![]))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of InheritKeywords_InheritKeywords_lambda_1 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_InheritKeywords_InheritKeywords_lambda_1(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_InheritKeywords_InheritKeywords_lambda_1(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_props: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_should = V::Undef;
    let v_should: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_should) };
    let mut ao_h_keywords = V::Undef;
    let v_keywords: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_keywords) };
    let mut v_check_4 = crate::rt::Lv::undef();
    let mut v_parentSchema = crate::rt::Lv::undef();
    let mut v_schema = crate::rt::Lv::undef();
    let mut v_acc_8 = crate::rt::Lv::undef();
    let mut v_i_7 = crate::rt::Lv::undef();
    let mut v_keyword = crate::rt::Lv::undef();
    let mut v_ret_10 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_foundKeyword = crate::rt::Lv::undef();
    let mut v_was_14 = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let mut v_t_3 = crate::rt::Lv::of(v_should.clone());
    if (truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, not(&V::Bool(truthy(&(call_text(&v_should, &[v_props.clone()], "should")?)))));
    }
    if (truthy(&*v_t_3)) {
        return Ok(V::Null);
    } else {
        crate::rt::put_v(&mut *v_check_4, destructure(&v_props, &crate::lit!("parentSchema"), &crate::lit!("props"))?);
        crate::rt::put_v(&mut *v_parentSchema, (member_lit(&v_props, "parentSchema")?));
        crate::rt::put_v(&mut *v_schema, (member_lit(&v_props, "schema")?));
        let _ = put(&*v_scope_1, &crate::lit!("newSchema"), v_schema.clone()).map(|_| V::Null)?;
        if (truthy(&*v_parentSchema)) {
            if (!(kind_is(&v_keywords, "list")) && !(kind_is(&property(&v_keywords, &crate::lit!("forEach"))?, "function"))) {
                return Err((adapters::port("js.new.TypeError", &[crate::lit!("keywords.forEach is not a function")], "keywords.forEach")?));
            } else {
                crate::rt::put_v(&mut *v_acc_8, V::Null);
                crate::rt::put_v(&mut *v_i_7, n(1.0_f64));
                while truthy(&compare("le", &*v_i_7, &count(&coalesce(&v_keywords, &arr(vec![])))?)?) {
                    crate::rt::put_v(&mut *v_keyword, at(&v_keywords, &*v_i_7)?);
                    crate::rt::put_v(&mut *v_ret_10, V::Null);
                    if (true) {
                        if (kind_is(&*v_keyword, "list")) {
                            crate::rt::put_v(&mut *v_t_13, (adapters::lib_method("immutable.getIn", &[v_parentSchema.clone(), v_keyword.clone()], "parentSchema.getIn")?));
                        } else {
                            crate::rt::put_v(&mut *v_t_13, (adapters::im_get(&*v_parentSchema, &*v_keyword, "parentSchema.get")?));
                        }
                        crate::rt::put_v(&mut *v_foundKeyword, v_t_13.clone());
                        if truthy(&not(&is_undefined(&*v_foundKeyword))) {
                            crate::rt::put_v(&mut *v_was_14, member_lit(&*v_scope_1, "newSchema")?);
                            if !(truthy(&*v_was_14)) {
                                crate::rt::put_v(&mut *v_was_14, (adapters::port("immutable.OrderedMap", &[], "OrderedMap")?));
                                let _ = put(&*v_scope_1, &crate::lit!("newSchema"), v_was_14.clone()).map(|_| V::Null)?;
                            }
                            if (kind_is(&*v_keyword, "list")) {
                                crate::rt::put_v(&mut *v_t_18, (adapters::lib_method("immutable.setIn", &[member_lit(&*v_scope_1, "newSchema")?, v_keyword.clone(), v_foundKeyword.clone()], "newSchema.setIn")?));
                            } else {
                                crate::rt::put_v(&mut *v_t_18, (adapters::lib_method("immutable.set", &[member_lit(&*v_scope_1, "newSchema")?, v_keyword.clone(), v_foundKeyword.clone()], "newSchema.set")?));
                            }
                            let _ = put(&*v_scope_1, &crate::lit!("newSchema"), v_t_18.clone()).map(|_| V::Null)?;
                        }
                    }
                    *v_i_7 = add(&*v_i_7, &n(1.0_f64))?;
                }
            }
        }
        return Ok(obj_lit(vec![("schema", member_lit(&*v_scope_1, "newSchema")?)]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// InheritKeywords_InheritKeywords_lambda_1 (packages/json-schema/src/InheritKeywords/InheritKeywords.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/InheritKeywords/InheritKeywords.ts:9#InheritKeywords_InheritKeywords_lambda_1
pub fn p_InheritKeywords_InheritKeywords_lambda_1(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_props: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_should = V::Undef;
    let v_should: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_should) };
    let mut ao_h_keywords = V::Undef;
    let v_keywords: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_keywords) };
    let mut v_check_4 = crate::rt::Lv::undef();
    let mut v_parentSchema = crate::rt::Lv::undef();
    let mut v_schema = crate::rt::Lv::undef();
    let mut v_acc_8 = crate::rt::Lv::undef();
    let mut v_i_7 = crate::rt::Lv::undef();
    let mut v_keyword = crate::rt::Lv::undef();
    let mut v_ret_10 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_foundKeyword = crate::rt::Lv::undef();
    let mut v_was_14 = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let mut v_t_3 = crate::rt::Lv::of(v_should.clone());
    if (truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, not(&V::Bool(truthy(&(call_text(&v_should, &[v_props.clone()], "should")?)))));
    }
    if (truthy(&*v_t_3)) {
        return Ok(V::Null);
    } else {
        crate::rt::put_v(&mut *v_check_4, destructure(&v_props, &crate::lit!("parentSchema"), &crate::lit!("props"))?);
        crate::rt::put_v(&mut *v_parentSchema, (member_lit(&v_props, "parentSchema")?));
        crate::rt::put_v(&mut *v_schema, (member_lit(&v_props, "schema")?));
        let _ = put(&*v_scope_1, &crate::lit!("newSchema"), v_schema.clone()).map(|_| V::Null)?;
        if (truthy(&*v_parentSchema)) {
            if (!(kind_is(&v_keywords, "list")) && !(kind_is(&property(&v_keywords, &crate::lit!("forEach"))?, "function"))) {
                return Err((adapters::port("js.new.TypeError", &[crate::lit!("keywords.forEach is not a function")], "keywords.forEach")?));
            } else {
                crate::rt::put_v(&mut *v_acc_8, V::Null);
                crate::rt::put_v(&mut *v_i_7, n(1.0_f64));
                while truthy(&compare("le", &*v_i_7, &count(&coalesce(&v_keywords, &arr(vec![])))?)?) {
                    crate::rt::put_v(&mut *v_keyword, at(&v_keywords, &*v_i_7)?);
                    crate::rt::put_v(&mut *v_ret_10, V::Null);
                    if (true) {
                        if (kind_is(&*v_keyword, "list")) {
                            crate::rt::put_v(&mut *v_t_13, (adapters::lib_method("immutable.getIn", &[v_parentSchema.clone(), v_keyword.clone()], "parentSchema.getIn")?));
                        } else {
                            crate::rt::put_v(&mut *v_t_13, (adapters::im_get(&*v_parentSchema, &*v_keyword, "parentSchema.get")?));
                        }
                        crate::rt::put_v(&mut *v_foundKeyword, v_t_13.clone());
                        if truthy(&not(&is_undefined(&*v_foundKeyword))) {
                            crate::rt::put_v(&mut *v_was_14, member_lit(&*v_scope_1, "newSchema")?);
                            if !(truthy(&*v_was_14)) {
                                crate::rt::put_v(&mut *v_was_14, (adapters::port("immutable.OrderedMap", &[], "OrderedMap")?));
                                let _ = put(&*v_scope_1, &crate::lit!("newSchema"), v_was_14.clone()).map(|_| V::Null)?;
                            }
                            if (kind_is(&*v_keyword, "list")) {
                                crate::rt::put_v(&mut *v_t_18, (adapters::lib_method("immutable.setIn", &[member_lit(&*v_scope_1, "newSchema")?, v_keyword.clone(), v_foundKeyword.clone()], "newSchema.setIn")?));
                            } else {
                                crate::rt::put_v(&mut *v_t_18, (adapters::lib_method("immutable.set", &[member_lit(&*v_scope_1, "newSchema")?, v_keyword.clone(), v_foundKeyword.clone()], "newSchema.set")?));
                            }
                            let _ = put(&*v_scope_1, &crate::lit!("newSchema"), v_t_18.clone()).map(|_| V::Null)?;
                        }
                    }
                    *v_i_7 = add(&*v_i_7, &n(1.0_f64))?;
                }
            }
        }
        return Ok(obj_lit(vec![("schema", member_lit(&*v_scope_1, "newSchema")?)]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of RequiredPlugin_requiredPlugin_value_lambda_2 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_RequiredPlugin_requiredPlugin_value_lambda_2(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_RequiredPlugin_requiredPlugin_value_lambda_2(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_opt_5 = crate::rt::Lv::undef();
    let mut v_ownKey = crate::rt::Lv::undef();
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("parentSchema"), &V::Null)?);
    let mut v_parentSchema = crate::rt::Lv::of((member_lit(v_arg_0, "parentSchema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    if ((strict_eq(&*v_parentSchema, &V::Null)) || matches!(*v_parentSchema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_5, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_5, (adapters::im_get_slot(&*v_parentSchema, crate::slot!("required"), &crate::lit!("required"), "parentSchema?.get")?));
    }
    let mut v_requiredList = crate::rt::Lv::of(v_opt_5.clone());
    let mut v_t_7 = crate::rt::Lv::of(not(&V::Bool(truthy(&*v_requiredList))));
    if truthy(&not(&*v_t_7)) {
        crate::rt::put_v(&mut *v_t_7, not(&V::Bool(truthy(&(adapters::is_list_of(&*v_requiredList)?)))));
    }
    if ((truthy(&*v_t_7)) || !(truthy(&*v_storeKeys))) {
        return Ok(obj_lit(vec![("required", V::Bool(false))]));
    } else {
        crate::rt::put_v(&mut *v_ownKey, (adapters::lib_method("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?));
        crate::rt::put_v(&mut *v_t_10, V::Bool(type_is(&*v_ownKey, "string")));
        if truthy(&*v_t_10) {
            crate::rt::put_v(&mut *v_t_10, (adapters::lib_method("immutable.contains", &[v_requiredList.clone(), v_ownKey.clone()], "requiredList.contains")?));
        }
        return Ok(obj_lit(vec![("required", v_t_10.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// RequiredPlugin_requiredPlugin_value_lambda_2 (packages/json-schema/src/RequiredPlugin/RequiredPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/RequiredPlugin/RequiredPlugin.ts:12#RequiredPlugin_requiredPlugin_value_lambda_2
pub fn p_RequiredPlugin_requiredPlugin_value_lambda_2(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_RequiredPlugin_requiredPlugin_value_lambda_2(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_5 = crate::rt::Lv::undef();
    let mut v_ownKey = crate::rt::Lv::undef();
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("parentSchema"), &V::Null)?);
    let mut v_parentSchema = crate::rt::Lv::of((member_lit(v_arg_0, "parentSchema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    if ((strict_eq(&*v_parentSchema, &V::Null)) || matches!(*v_parentSchema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_5, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_5, (adapters::im_get_slot(&*v_parentSchema, crate::slot!("required"), &crate::lit!("required"), "parentSchema?.get")?));
    }
    let mut v_requiredList = crate::rt::Lv::of(v_opt_5.clone());
    let mut v_t_7 = crate::rt::Lv::of(not(&V::Bool(truthy(&*v_requiredList))));
    if truthy(&not(&*v_t_7)) {
        crate::rt::put_v(&mut *v_t_7, not(&V::Bool(truthy(&(adapters::is_list_of(&*v_requiredList)?)))));
    }
    if ((truthy(&*v_t_7)) || !(truthy(&*v_storeKeys))) {
        return Ok(obj_lit(vec![("required", V::Bool(false))]));
    } else {
        crate::rt::put_v(&mut *v_ownKey, (adapters::lib_method("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?));
        crate::rt::put_v(&mut *v_t_10, V::Bool(type_is(&*v_ownKey, "string")));
        if truthy(&*v_t_10) {
            crate::rt::put_v(&mut *v_t_10, (adapters::lib_method("immutable.contains", &[v_requiredList.clone(), v_ownKey.clone()], "requiredList.contains")?));
        }
        return Ok(obj_lit(vec![("required", v_t_10.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SortPlugin_SortPlugin_value_lambda_3 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SortPlugin_SortPlugin_value_lambda_3(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SortPlugin_SortPlugin_value_lambda_3(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_opt_4 = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_opt_7 = crate::rt::Lv::undef();
    let mut v_keys = crate::rt::Lv::undef();
    let mut v_nonSortedProps = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_4, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_4, (adapters::im_get_slot(&*v_schema, crate::slot!("sortOrder"), &crate::lit!("sortOrder"), "schema?.get")?));
    }
    let mut v_sortOrder = crate::rt::Lv::of(v_opt_4.clone());
    if !(truthy(&*v_sortOrder)) {
        return Ok(obj(vec![]));
    } else {
        crate::rt::put_v(&mut *v_port_5, adapters::im_get_slot(&*v_schema, crate::slot!("properties"), &crate::lit!("properties"), "schema.get")?);
        if ((strict_eq(&*v_port_5, &V::Null)) || matches!(*v_port_5, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_7, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_7, (adapters::lib_method("immutable.keySeq", &[v_port_5.clone()], "")?));
        }
        crate::rt::put_v(&mut *v_keys, v_opt_7.clone());
        if !(truthy(&*v_keys)) {
            return Ok(obj(vec![]));
        } else {
            crate::rt::put_v(&mut *v_nonSortedProps, (adapters::lib_method("immutable.filter", &[v_keys.clone(), proc_value(p_SortPlugin_SortPlugin_value_lambda_3_lambda_55, vec![v_sortOrder.clone()], "")], "keys.filter")?));
            crate::rt::put_v(&mut *v_port_10, adapters::lib_method("immutable.concat", &[(adapters::lib_method("immutable.filter", &[v_sortOrder.clone(), proc_value(p_SortPlugin_SortPlugin_value_lambda_3_lambda_56, vec![v_keys.clone()], "")], "sortOrder.filter")?), v_nonSortedProps.clone()], "")?);
            crate::rt::put_v(&mut *v_port_11, adapters::port("immutable.OrderedMap", &[], "OrderedMap")?);
            crate::rt::put_v(&mut *v_port_12, adapters::lib_method("immutable.reduce", &[v_port_10.clone(), proc_value(p_SortPlugin_SortPlugin_value_lambda_3_lambda_57, vec![v_schema.clone()], ""), v_port_11.clone()], "")?);
            return Ok(obj_lit(vec![("schema", (adapters::lib_method("immutable.set", &[v_schema.clone(), crate::lit!("properties"), v_port_12.clone()], "schema.set")?))]));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SortPlugin_SortPlugin_value_lambda_3 (packages/json-schema/src/SortPlugin/SortPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/SortPlugin/SortPlugin.ts:6#SortPlugin_SortPlugin_value_lambda_3
pub fn p_SortPlugin_SortPlugin_value_lambda_3(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_SortPlugin_SortPlugin_value_lambda_3(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_4 = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_opt_7 = crate::rt::Lv::undef();
    let mut v_keys = crate::rt::Lv::undef();
    let mut v_nonSortedProps = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_4, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_4, (adapters::im_get_slot(&*v_schema, crate::slot!("sortOrder"), &crate::lit!("sortOrder"), "schema?.get")?));
    }
    let mut v_sortOrder = crate::rt::Lv::of(v_opt_4.clone());
    if !(truthy(&*v_sortOrder)) {
        return Ok(obj(vec![]));
    } else {
        crate::rt::put_v(&mut *v_port_5, adapters::im_get_slot(&*v_schema, crate::slot!("properties"), &crate::lit!("properties"), "schema.get")?);
        if ((strict_eq(&*v_port_5, &V::Null)) || matches!(*v_port_5, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_7, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_7, (adapters::lib_method("immutable.keySeq", &[v_port_5.clone()], "")?));
        }
        crate::rt::put_v(&mut *v_keys, v_opt_7.clone());
        if !(truthy(&*v_keys)) {
            return Ok(obj(vec![]));
        } else {
            crate::rt::put_v(&mut *v_nonSortedProps, (adapters::lib_method("immutable.filter", &[v_keys.clone(), proc_value(p_SortPlugin_SortPlugin_value_lambda_3_lambda_55, vec![v_sortOrder.clone()], "")], "keys.filter")?));
            crate::rt::put_v(&mut *v_port_10, adapters::lib_method("immutable.concat", &[(adapters::lib_method("immutable.filter", &[v_sortOrder.clone(), proc_value(p_SortPlugin_SortPlugin_value_lambda_3_lambda_56, vec![v_keys.clone()], "")], "sortOrder.filter")?), v_nonSortedProps.clone()], "")?);
            crate::rt::put_v(&mut *v_port_11, adapters::port("immutable.OrderedMap", &[], "OrderedMap")?);
            crate::rt::put_v(&mut *v_port_12, adapters::lib_method("immutable.reduce", &[v_port_10.clone(), proc_value(p_SortPlugin_SortPlugin_value_lambda_3_lambda_57, vec![v_schema.clone()], ""), v_port_11.clone()], "")?);
            return Ok(obj_lit(vec![("schema", (adapters::lib_method("immutable.set", &[v_schema.clone(), crate::lit!("properties"), v_port_12.clone()], "schema.set")?))]));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_4 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_4(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_4(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_opt_4 = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_refSchema = crate::rt::Lv::undef();
    let mut v_applied = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_called_8 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_called_10 = crate::rt::Lv::undef();
    let mut t_called_5: Option<std::rc::Rc<R_ValidatorValidator_ValidErrorsApplied>> = None;
    let mut g_called_5 = crate::rt::Lv::undef();
    let mut t_result: Option<std::rc::Rc<R_ValidatorValidator_ValidErrorsApplied>> = None;
    let mut g_result = crate::rt::Lv::undef();
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::im_has_slot(&v_schema, crate::slot!("$ref"), &crate::lit!("$ref"), "schema.has")?)))))? {
        return Ok(V::Undef);
    } else {
        if ((strict_eq(&(match &t_params { Some(r) => r.get_dyn("resource"), None => member_lit(&*g_params, "resource")? }), &V::Null)) || matches!((match &t_params { Some(r) => r.get_dyn("resource"), None => member_lit(&*g_params, "resource")? }), V::Undef)) {
            crate::rt::put_v(&mut *v_opt_4, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_port_3, adapters::im_get_slot(&v_schema, crate::slot!("$ref"), &crate::lit!("$ref"), "schema.get")?);
            crate::rt::put_v(&mut *v_opt_4, (method_call(&(match &t_params { Some(r) => r.get_dyn("resource"), None => member_lit(&*g_params, "resource")? }), &crate::lit!("findRef"), &[v_port_3.clone()], true, false, "params.resource?.findRef")?));
        }
        crate::rt::put_v(&mut *v_refSchema, v_opt_4.clone());
        crate::rt::put_v(&mut *v_applied, arr(vec![]));
        if (truthy(&*v_refSchema)) {
            crate::rt::put_v(&mut *v_called_6, method_call(&*v_refSchema, &crate::lit!("value"), &[], false, false, "refSchema.value")?);
            crate::rt::put_v(&mut *v_port_7, adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?);
            { let x = (match &t_params { Some(rb2) => (match crate::rt::typed_entry(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), 3009818340) { Some((e, b)) => { let ao_a0: &V = &*v_called_6; if crate::rt::typed_skips(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R>(e) }; t(b, ao_a0, &v_value, &{ let s0 = concat_then(&[v_port_7.clone()], [crate::lit!("$ref")]); let s1 = V::Undef; let mut r: R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey { f_keywordLocation: Some(s0), f_instanceLocation: (*rb2).f_instanceLocation.clone(), f_instanceKey: (*rb2).f_instanceKey.clone(), f_output: (*rb2).f_output.clone(), f_context: (*rb2).f_context.clone(), f_validate: (*rb2).f_validate.clone(), f_recursive: (*rb2).f_recursive.clone(), f_parentSchema: Some(s1), extra: (*rb2).extra.clone(), order: crate::rt::order_add(&(*rb2).order, &[0, 7]), ..Default::default() }; std::rc::Rc::new(r) }) } } None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_called_6.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_7.clone()], [crate::lit!("$ref")])), ("parentSchema", V::Undef)])?], false, false, "params.validate") }), None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_called_6.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_7.clone()], [crate::lit!("$ref")])), ("parentSchema", V::Undef)])?], false, false, "params.validate") })?; match R_ValidatorValidator_ValidErrorsApplied::from_v(&x) { Some(r) => { t_called_5 = Some(r); } None => { t_called_5 = None; *g_called_5 = x; } } }
            t_result = t_called_5.clone(); *g_result = g_called_5.clone();
            crate::rt::put_v(&mut *v_called_8, method_call(&*v_applied, &crate::lit!("push"), &[(method_call(&*v_refSchema, &crate::lit!("value"), &[], false, false, "refSchema.value")?)], false, false, "applied.push")?);
            crate::rt::put_v(&mut *v_t_11, (match &t_result { Some(r) => r.f_applied.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_result, "applied")? }));
            crate::rt::put_v(&mut *v_called_10, crate::rt::push_items_or(&*v_applied, &*v_t_11, "applied.push")?);
        }
        return Ok(obj_lit(vec![("applied", v_applied.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_4 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:26#StandardValidators_standardValidators_value_lambda_4
pub fn p_StandardValidators_standardValidators_value_lambda_4(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_StandardValidators_standardValidators_value_lambda_4(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_opt_4 = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_refSchema = crate::rt::Lv::undef();
    let mut v_applied = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_result = crate::rt::Lv::undef();
    let mut v_called_8 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_called_10 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::im_has_slot(&(*v_schema), crate::slot!("$ref"), &crate::lit!("$ref"), "schema.has")?))) {
        return Ok(V::Undef);
    } else {
        if ((strict_eq(&member_lit(v_params, "resource")?, &V::Null)) || matches!(member_lit(v_params, "resource")?, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_4, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_port_3, adapters::im_get_slot(&(*v_schema), crate::slot!("$ref"), &crate::lit!("$ref"), "schema.get")?);
            crate::rt::put_v(&mut *v_opt_4, (method_call(&member_lit(v_params, "resource")?, &crate::lit!("findRef"), &[v_port_3.clone()], true, false, "params.resource?.findRef")?));
        }
        crate::rt::put_v(&mut *v_refSchema, v_opt_4.clone());
        crate::rt::put_v(&mut *v_applied, arr(vec![]));
        if (truthy(&*v_refSchema)) {
            crate::rt::put_v(&mut *v_called_6, method_call(&*v_refSchema, &crate::lit!("value"), &[], false, false, "refSchema.value")?);
            crate::rt::put_v(&mut *v_port_7, adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?);
            crate::rt::put_v(&mut *v_result, (method_call(v_params, &crate::lit!("validate"), &[v_called_6.clone(), (*v_value).clone(), merge_then(&[(*v_params).clone()], vec![("keywordLocation", concat_then(&[v_port_7.clone()], [crate::lit!("$ref")])), ("parentSchema", V::Undef)])?], false, false, "params.validate")?));
            crate::rt::put_v(&mut *v_called_8, method_call(&*v_applied, &crate::lit!("push"), &[(method_call(&*v_refSchema, &crate::lit!("value"), &[], false, false, "refSchema.value")?)], false, false, "applied.push")?);
            crate::rt::put_v(&mut *v_t_11, member_lit(&*v_result, "applied")?);
            crate::rt::put_v(&mut *v_called_10, crate::rt::push_items_or(&*v_applied, &*v_t_11, "applied.push")?);
        }
        return Ok(obj_lit(vec![("applied", v_applied.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_5 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_5(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_5(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_t_2 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_r_7 = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_r_12 = crate::rt::Lv::undef();
    let mut v_r_13 = crate::rt::Lv::undef();
    let mut v_r_14 = crate::rt::Lv::undef();
    let mut v_called_10 = crate::rt::Lv::undef();
    let mut v_type = crate::rt::Lv::of((adapters::im_get_slot(&v_schema, crate::slot!("type"), &crate::lit!("type"), "schema.get")?));
    if !(truthy(&*v_type)) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_t_2, is_undefined(&v_value));
        crate::rt::put_v(&mut *v_t_3, (if truthy(&*v_t_2) { v_type.clone() } else { v_t_2.clone() }));
        if ((truthy(&*v_t_3)) && (strict_eq(&member_lit(&(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? }), "length")?, &n(0.0_f64)))) {
            crate::rt::put_v(&mut *v_r_6, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?)], [crate::lit!("type")])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_6, "error")) {
                return Ok(v_r_6.clone());
            } else {
                crate::rt::put_v(&mut *v_r_7, traced("toPointer_toPointer", &[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_7, "error")) {
                    return Ok(v_r_7.clone());
                } else {
                    crate::rt::put_v(&mut *v_called_4, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("wrong-type")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj_lit(vec![("actual", crate::lit!("undefined"))]))])], false, false, "params.output.addError")?);
                    return Ok(V::Undef);
                }
            }
        } else {
            crate::rt::put_v(&mut *v_t_9, not(&is_undefined(&*v_type)));
            if truthy(&*v_t_9) {
                crate::rt::put_v(&mut *v_t_9, not(&V::Bool(truthy(&(traced("TypeValidator_validateTypes", &[v_value.clone(), v_type.clone()], p_TypeValidator_validateTypes)?)))));
            }
            if (truthy(&*v_t_9)) {
                crate::rt::put_v(&mut *v_r_12, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?)], [crate::lit!("type")])], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_12, "error")) {
                    return Ok(v_r_12.clone());
                } else {
                    crate::rt::put_v(&mut *v_r_13, traced("toPointer_toPointer", &[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], p_toPointer_toPointer)?);
                    if (kind_is(&*v_r_13, "error")) {
                        return Ok(v_r_13.clone());
                    } else {
                        crate::rt::put_v(&mut *v_r_14, traced("getValueType_getValueType", &[v_value.clone()], p_getValueType_getValueType)?);
                        crate::rt::put_v(&mut *v_called_10, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("wrong-type")), ("keywordLocation", v_r_12.clone()), ("instanceLocation", v_r_13.clone()), ("context", obj_lit(vec![("actual", v_r_14.clone())]))])], false, false, "params.output.addError")?);
                    }
                }
            }
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_5 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:51#StandardValidators_standardValidators_value_lambda_5
pub fn p_StandardValidators_standardValidators_value_lambda_5(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_StandardValidators_standardValidators_value_lambda_5(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_t_2 = crate::rt::Lv::undef();
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_r_7 = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_r_12 = crate::rt::Lv::undef();
    let mut v_r_13 = crate::rt::Lv::undef();
    let mut v_r_14 = crate::rt::Lv::undef();
    let mut v_called_10 = crate::rt::Lv::undef();
    let mut v_type = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("type"), &crate::lit!("type"), "schema.get")?));
    if !(truthy(&*v_type)) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_t_2, is_undefined(v_value));
        if ((truthy(&((if truthy(&*v_t_2) { v_type.clone() } else { v_t_2.clone() })))) && (strict_eq(&member_lit(&member_lit(v_params, "instanceLocation")?, "length")?, &n(0.0_f64)))) {
            crate::rt::put_v(&mut *v_r_6, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?)], [crate::lit!("type")])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_6, "error")) {
                return Ok(v_r_6.clone());
            } else {
                crate::rt::put_v(&mut *v_r_7, traced("toPointer_toPointer", &[member_lit(v_params, "instanceLocation")?], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_7, "error")) {
                    return Ok(v_r_7.clone());
                } else {
                    crate::rt::put_v(&mut *v_called_4, method_call(&member_lit(v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("wrong-type")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj_lit(vec![("actual", crate::lit!("undefined"))]))])], false, false, "params.output.addError")?);
                    return Ok(V::Undef);
                }
            }
        } else {
            crate::rt::put_v(&mut *v_t_9, not(&is_undefined(&*v_type)));
            if truthy(&*v_t_9) {
                crate::rt::put_v(&mut *v_t_9, not(&V::Bool(truthy(&(traced("TypeValidator_validateTypes", &[(*v_value).clone(), v_type.clone()], p_TypeValidator_validateTypes)?)))));
            }
            if (truthy(&*v_t_9)) {
                crate::rt::put_v(&mut *v_r_12, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?)], [crate::lit!("type")])], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_12, "error")) {
                    return Ok(v_r_12.clone());
                } else {
                    crate::rt::put_v(&mut *v_r_13, traced("toPointer_toPointer", &[member_lit(v_params, "instanceLocation")?], p_toPointer_toPointer)?);
                    if (kind_is(&*v_r_13, "error")) {
                        return Ok(v_r_13.clone());
                    } else {
                        crate::rt::put_v(&mut *v_r_14, traced("getValueType_getValueType", &[(*v_value).clone()], p_getValueType_getValueType)?);
                        crate::rt::put_v(&mut *v_called_10, method_call(&member_lit(v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("wrong-type")), ("keywordLocation", v_r_12.clone()), ("instanceLocation", v_r_13.clone()), ("context", obj_lit(vec![("actual", v_r_14.clone())]))])], false, false, "params.output.addError")?);
                    }
                }
            }
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_6 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_6(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_6(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let mut v_value = a_1.clone();
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_made_4 = crate::rt::Lv::undef();
    let mut v_r_7 = crate::rt::Lv::undef();
    let mut v_r_8 = crate::rt::Lv::undef();
    let mut v_called_5 = crate::rt::Lv::undef();
    let mut t_called_2: Option<std::rc::Rc<R_ValidatorValidator_ValidErrorsApplied>> = None;
    let mut g_called_2 = crate::rt::Lv::undef();
    let mut t_tmpNot: Option<std::rc::Rc<R_ValidatorValidator_ValidErrorsApplied>> = None;
    let mut g_tmpNot = crate::rt::Lv::undef();
    let mut v_not_ = crate::rt::Lv::of((adapters::im_get_slot(&v_schema, crate::slot!("not"), &crate::lit!("not"), "schema.get")?));
    if (!(truthy(&*v_not_)) || matches!(v_value, V::Undef)) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_port_3, adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?);
        crate::rt::put_v(&mut *v_made_4, class_new(class_ValidatorOutput_ValidatorOutput(), &[])?);
        { let x = (match &t_params { Some(rb2) => (match crate::rt::typed_entry(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), 3009818340) { Some((e, b)) => { let ao_a0: &V = &*v_not_; if crate::rt::typed_skips(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R>(e) }; t(b, ao_a0, &v_value, &{ let s0 = concat_then(&[v_port_3.clone()], [crate::lit!("not")]); let s1 = V::Undef; let s2 = v_made_4.clone(); let s3 = obj(vec![]); let mut r: R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey { f_keywordLocation: Some(s0), f_instanceLocation: (*rb2).f_instanceLocation.clone(), f_instanceKey: (*rb2).f_instanceKey.clone(), f_output: Some(s2), f_context: Some(s3), f_validate: (*rb2).f_validate.clone(), f_recursive: (*rb2).f_recursive.clone(), f_parentSchema: Some(s1), extra: (*rb2).extra.clone(), order: crate::rt::order_add(&(*rb2).order, &[0, 7, 3, 4]), ..Default::default() }; std::rc::Rc::new(r) }) } } None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_not_.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_3.clone()], [crate::lit!("not")])), ("parentSchema", V::Undef), ("output", v_made_4.clone()), ("context", obj(vec![]))])?], false, false, "params.validate") }), None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_not_.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_3.clone()], [crate::lit!("not")])), ("parentSchema", V::Undef), ("output", v_made_4.clone()), ("context", obj(vec![]))])?], false, false, "params.validate") })?; match R_ValidatorValidator_ValidErrorsApplied::from_v(&x) { Some(r) => { t_called_2 = Some(r); } None => { t_called_2 = None; *g_called_2 = x; } } }
        t_tmpNot = t_called_2.clone(); *g_tmpNot = g_called_2.clone();
        if (truthy(&(match &t_tmpNot { Some(r) => r.f_valid.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_tmpNot, "valid")? }))) {
            crate::rt::put_v(&mut *v_r_7, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?)], [crate::lit!("not")])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_7, "error")) {
                return Ok(v_r_7.clone());
            } else {
                crate::rt::put_v(&mut *v_r_8, traced("toPointer_toPointer", &[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_8, "error")) {
                    return Ok(v_r_8.clone());
                } else {
                    crate::rt::put_v(&mut *v_called_5, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("not-is-valid")), ("keywordLocation", v_r_7.clone()), ("instanceLocation", v_r_8.clone())])], false, false, "params.output.addError")?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_6 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:81#StandardValidators_standardValidators_value_lambda_6
pub fn p_StandardValidators_standardValidators_value_lambda_6(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_StandardValidators_standardValidators_value_lambda_6(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_made_4 = crate::rt::Lv::undef();
    let mut v_r_7 = crate::rt::Lv::undef();
    let mut v_r_8 = crate::rt::Lv::undef();
    let mut v_called_5 = crate::rt::Lv::undef();
    let mut v_not_ = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("not"), &crate::lit!("not"), "schema.get")?));
    if (!(truthy(&*v_not_)) || truthy(&is_undefined(v_value))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_port_3, adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?);
        crate::rt::put_v(&mut *v_made_4, class_new(class_ValidatorOutput_ValidatorOutput(), &[])?);
        if (truthy(&member_lit(&((method_call(v_params, &crate::lit!("validate"), &[v_not_.clone(), (*v_value).clone(), merge_then(&[(*v_params).clone()], vec![("keywordLocation", concat_then(&[v_port_3.clone()], [crate::lit!("not")])), ("parentSchema", V::Undef), ("output", v_made_4.clone()), ("context", obj(vec![]))])?], false, false, "params.validate")?)), "valid")?)) {
            crate::rt::put_v(&mut *v_r_7, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?)], [crate::lit!("not")])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_7, "error")) {
                return Ok(v_r_7.clone());
            } else {
                crate::rt::put_v(&mut *v_r_8, traced("toPointer_toPointer", &[member_lit(v_params, "instanceLocation")?], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_8, "error")) {
                    return Ok(v_r_8.clone());
                } else {
                    crate::rt::put_v(&mut *v_called_5, method_call(&member_lit(v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("not-is-valid")), ("keywordLocation", v_r_7.clone()), ("instanceLocation", v_r_8.clone())])], false, false, "params.output.addError")?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_7 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_7(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_7(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_r_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::im_has_slot(&v_schema, crate::slot!("pattern"), &crate::lit!("pattern"), "schema.has")?)))))? {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_port_2, adapters::im_get_slot(&v_schema, crate::slot!("pattern"), &crate::lit!("pattern"), "schema.get")?);
        if !(truthy(&(traced("PatternValidator_validatePattern", &[v_value.clone(), v_port_2.clone()], p_PatternValidator_validatePattern)?))) {
            crate::rt::put_v(&mut *v_r_6, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?)], [crate::lit!("pattern")])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_6, "error")) {
                return Ok(v_r_6.clone());
            } else {
                crate::rt::put_v(&mut *v_r_7, traced("toPointer_toPointer", &[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_7, "error")) {
                    return Ok(v_r_7.clone());
                } else {
                    crate::rt::put_v(&mut *v_port_8, adapters::im_get_slot(&v_schema, crate::slot!("pattern"), &crate::lit!("pattern"), "schema.get")?);
                    crate::rt::put_v(&mut *v_port_9, adapters::im_get_slot(&v_schema, crate::slot!("patternError"), &crate::lit!("patternError"), "schema.get")?);
                    crate::rt::put_v(&mut *v_called_4, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("pattern-not-matching")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj_lit(vec![("pattern", v_port_8.clone()), ("patternError", v_port_9.clone())]))])], false, false, "params.output.addError")?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_7 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:113#StandardValidators_standardValidators_value_lambda_7
pub fn p_StandardValidators_standardValidators_value_lambda_7(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_StandardValidators_standardValidators_value_lambda_7(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_r_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::im_has_slot(&(*v_schema), crate::slot!("pattern"), &crate::lit!("pattern"), "schema.has")?))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_port_2, adapters::im_get_slot(&(*v_schema), crate::slot!("pattern"), &crate::lit!("pattern"), "schema.get")?);
        if !(truthy(&(traced("PatternValidator_validatePattern", &[(*v_value).clone(), v_port_2.clone()], p_PatternValidator_validatePattern)?))) {
            crate::rt::put_v(&mut *v_r_6, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?)], [crate::lit!("pattern")])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_6, "error")) {
                return Ok(v_r_6.clone());
            } else {
                crate::rt::put_v(&mut *v_r_7, traced("toPointer_toPointer", &[member_lit(v_params, "instanceLocation")?], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_7, "error")) {
                    return Ok(v_r_7.clone());
                } else {
                    crate::rt::put_v(&mut *v_port_8, adapters::im_get_slot(&(*v_schema), crate::slot!("pattern"), &crate::lit!("pattern"), "schema.get")?);
                    crate::rt::put_v(&mut *v_port_9, adapters::im_get_slot(&(*v_schema), crate::slot!("patternError"), &crate::lit!("patternError"), "schema.get")?);
                    crate::rt::put_v(&mut *v_called_4, method_call(&member_lit(v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("pattern-not-matching")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj_lit(vec![("pattern", v_port_8.clone()), ("patternError", v_port_9.clone())]))])], false, false, "params.output.addError")?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_8 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_8(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_8(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_r_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::im_has_slot(&v_schema, crate::slot!("const"), &crate::lit!("const"), "schema.has")?)))))? {
        return Ok(V::Undef);
    } else {
        if !(truthy(&(traced("valueValidatorConst_validateConst", &[(adapters::im_get_slot(&v_schema, crate::slot!("const"), &crate::lit!("const"), "schema.get")?), v_value.clone()], p_valueValidatorConst_validateConst)?))) {
            crate::rt::put_v(&mut *v_r_6, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?)], [crate::lit!("const")])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_6, "error")) {
                return Ok(v_r_6.clone());
            } else {
                crate::rt::put_v(&mut *v_r_7, traced("toPointer_toPointer", &[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_7, "error")) {
                    return Ok(v_r_7.clone());
                } else {
                    crate::rt::put_v(&mut *v_port_8, adapters::im_get_slot(&v_schema, crate::slot!("const"), &crate::lit!("const"), "schema.get")?);
                    crate::rt::put_v(&mut *v_called_4, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("const-mismatch")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj_lit(vec![("const", v_port_8.clone())]))])], false, false, "params.output.addError")?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_8 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:129#StandardValidators_standardValidators_value_lambda_8
pub fn p_StandardValidators_standardValidators_value_lambda_8(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_StandardValidators_standardValidators_value_lambda_8(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_r_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::im_has_slot(&(*v_schema), crate::slot!("const"), &crate::lit!("const"), "schema.has")?))) {
        return Ok(V::Undef);
    } else {
        if !(truthy(&(traced("valueValidatorConst_validateConst", &[(adapters::im_get_slot(&(*v_schema), crate::slot!("const"), &crate::lit!("const"), "schema.get")?), (*v_value).clone()], p_valueValidatorConst_validateConst)?))) {
            crate::rt::put_v(&mut *v_r_6, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?)], [crate::lit!("const")])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_6, "error")) {
                return Ok(v_r_6.clone());
            } else {
                crate::rt::put_v(&mut *v_r_7, traced("toPointer_toPointer", &[member_lit(v_params, "instanceLocation")?], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_7, "error")) {
                    return Ok(v_r_7.clone());
                } else {
                    crate::rt::put_v(&mut *v_port_8, adapters::im_get_slot(&(*v_schema), crate::slot!("const"), &crate::lit!("const"), "schema.get")?);
                    crate::rt::put_v(&mut *v_called_4, method_call(&member_lit(v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("const-mismatch")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj_lit(vec![("const", v_port_8.clone())]))])], false, false, "params.output.addError")?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_9 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_9(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_9(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_r_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::im_has_slot(&v_schema, crate::slot!("enum"), &crate::lit!("enum"), "schema.has")?)))))? {
        return Ok(V::Undef);
    } else {
        if !(truthy(&(traced("valueValidatorEnum_validateEnum", &[(adapters::im_get_slot(&v_schema, crate::slot!("enum"), &crate::lit!("enum"), "schema.get")?), v_value.clone()], p_valueValidatorEnum_validateEnum)?))) {
            crate::rt::put_v(&mut *v_r_6, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?)], [crate::lit!("enum")])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_6, "error")) {
                return Ok(v_r_6.clone());
            } else {
                crate::rt::put_v(&mut *v_r_7, traced("toPointer_toPointer", &[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_7, "error")) {
                    return Ok(v_r_7.clone());
                } else {
                    crate::rt::put_v(&mut *v_port_8, adapters::im_get_slot(&v_schema, crate::slot!("enum"), &crate::lit!("enum"), "schema.get")?);
                    crate::rt::put_v(&mut *v_called_4, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("enum-mismatch")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj_lit(vec![("enum", v_port_8.clone())]))])], false, false, "params.output.addError")?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_9 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:142#StandardValidators_standardValidators_value_lambda_9
pub fn p_StandardValidators_standardValidators_value_lambda_9(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_StandardValidators_standardValidators_value_lambda_9(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_r_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::im_has_slot(&(*v_schema), crate::slot!("enum"), &crate::lit!("enum"), "schema.has")?))) {
        return Ok(V::Undef);
    } else {
        if !(truthy(&(traced("valueValidatorEnum_validateEnum", &[(adapters::im_get_slot(&(*v_schema), crate::slot!("enum"), &crate::lit!("enum"), "schema.get")?), (*v_value).clone()], p_valueValidatorEnum_validateEnum)?))) {
            crate::rt::put_v(&mut *v_r_6, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?)], [crate::lit!("enum")])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_6, "error")) {
                return Ok(v_r_6.clone());
            } else {
                crate::rt::put_v(&mut *v_r_7, traced("toPointer_toPointer", &[member_lit(v_params, "instanceLocation")?], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_7, "error")) {
                    return Ok(v_r_7.clone());
                } else {
                    crate::rt::put_v(&mut *v_port_8, adapters::im_get_slot(&(*v_schema), crate::slot!("enum"), &crate::lit!("enum"), "schema.get")?);
                    crate::rt::put_v(&mut *v_called_4, method_call(&member_lit(v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("enum-mismatch")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj_lit(vec![("enum", v_port_8.clone())]))])], false, false, "params.output.addError")?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_10 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_10(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_10(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_r_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::im_has_slot(&v_schema, crate::slot!("multipleOf"), &crate::lit!("multipleOf"), "schema.has")?)))))? {
        return Ok(V::Undef);
    } else {
        if !(truthy(&(traced("MultipleOfValidator_validateMultipleOf", &[(adapters::im_get_slot(&v_schema, crate::slot!("multipleOf"), &crate::lit!("multipleOf"), "schema.get")?), v_value.clone()], p_MultipleOfValidator_validateMultipleOf)?))) {
            crate::rt::put_v(&mut *v_r_6, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?)], [crate::lit!("multipleOf")])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_6, "error")) {
                return Ok(v_r_6.clone());
            } else {
                crate::rt::put_v(&mut *v_r_7, traced("toPointer_toPointer", &[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_7, "error")) {
                    return Ok(v_r_7.clone());
                } else {
                    crate::rt::put_v(&mut *v_port_8, adapters::im_get_slot(&v_schema, crate::slot!("multipleOf"), &crate::lit!("multipleOf"), "schema.get")?);
                    crate::rt::put_v(&mut *v_called_4, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("multiple-of")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj_lit(vec![("multipleOf", v_port_8.clone())]))])], false, false, "params.output.addError")?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_10 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:156#StandardValidators_standardValidators_value_lambda_10
pub fn p_StandardValidators_standardValidators_value_lambda_10(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_StandardValidators_standardValidators_value_lambda_10(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_r_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::im_has_slot(&(*v_schema), crate::slot!("multipleOf"), &crate::lit!("multipleOf"), "schema.has")?))) {
        return Ok(V::Undef);
    } else {
        if !(truthy(&(traced("MultipleOfValidator_validateMultipleOf", &[(adapters::im_get_slot(&(*v_schema), crate::slot!("multipleOf"), &crate::lit!("multipleOf"), "schema.get")?), (*v_value).clone()], p_MultipleOfValidator_validateMultipleOf)?))) {
            crate::rt::put_v(&mut *v_r_6, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?)], [crate::lit!("multipleOf")])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_6, "error")) {
                return Ok(v_r_6.clone());
            } else {
                crate::rt::put_v(&mut *v_r_7, traced("toPointer_toPointer", &[member_lit(v_params, "instanceLocation")?], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_7, "error")) {
                    return Ok(v_r_7.clone());
                } else {
                    crate::rt::put_v(&mut *v_port_8, adapters::im_get_slot(&(*v_schema), crate::slot!("multipleOf"), &crate::lit!("multipleOf"), "schema.get")?);
                    crate::rt::put_v(&mut *v_called_4, method_call(&member_lit(v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("multiple-of")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj_lit(vec![("multipleOf", v_port_8.clone())]))])], false, false, "params.output.addError")?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_11 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_11(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_11(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_r_2 = crate::rt::Lv::undef();
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::lib_method("immutable.some", &[arr(vec![crate::lit!("minLength"), crate::lit!("maxLength")]), proc_value(p_StandardValidators_standardValidators_value_lambda_11_lambda_58, vec![v_schema.clone()], "")], "")?)))))? {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_r_2, traced("MinMaxValidatorString_validateMinMaxString", &[v_schema.clone(), v_value.clone(), (match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? })], p_MinMaxValidatorString_validateMinMaxString)?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_11 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:170#StandardValidators_standardValidators_value_lambda_11
pub fn p_StandardValidators_standardValidators_value_lambda_11(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_StandardValidators_standardValidators_value_lambda_11(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_r_2 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::lib_method("immutable.some", &[arr(vec![crate::lit!("minLength"), crate::lit!("maxLength")]), proc_value(p_StandardValidators_standardValidators_value_lambda_11_lambda_58, vec![(*v_schema).clone()], "")], "")?))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_r_2, traced("MinMaxValidatorString_validateMinMaxString", &[(*v_schema).clone(), (*v_value).clone(), member_lit(v_params, "output")?], p_MinMaxValidatorString_validateMinMaxString)?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_12 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_12(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_12(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_r_2 = crate::rt::Lv::undef();
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::lib_method("immutable.some", &[arr(vec![crate::lit!("minimum"), crate::lit!("exclusiveMinimum"), crate::lit!("maximum"), crate::lit!("exclusiveMaximum")]), proc_value(p_StandardValidators_standardValidators_value_lambda_12_lambda_59, vec![v_schema.clone()], "")], "")?)))))? {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_r_2, traced("MinMaxValidatorNumber_validateMinMaxNumber", &[v_schema.clone(), v_value.clone(), (match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? })], p_MinMaxValidatorNumber_validateMinMaxNumber)?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_12 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:180#StandardValidators_standardValidators_value_lambda_12
pub fn p_StandardValidators_standardValidators_value_lambda_12(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_StandardValidators_standardValidators_value_lambda_12(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_r_2 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::lib_method("immutable.some", &[arr(vec![crate::lit!("minimum"), crate::lit!("exclusiveMinimum"), crate::lit!("maximum"), crate::lit!("exclusiveMaximum")]), proc_value(p_StandardValidators_standardValidators_value_lambda_12_lambda_59, vec![(*v_schema).clone()], "")], "")?))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_r_2, traced("MinMaxValidatorNumber_validateMinMaxNumber", &[(*v_schema).clone(), (*v_value).clone(), member_lit(v_params, "output")?], p_MinMaxValidatorNumber_validateMinMaxNumber)?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_13 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_13(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_13(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_r_2 = crate::rt::Lv::undef();
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::lib_method("immutable.some", &[arr(vec![crate::lit!("minItems"), crate::lit!("maxItems")]), proc_value(p_StandardValidators_standardValidators_value_lambda_13_lambda_60, vec![v_schema.clone()], "")], "")?)))))? {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_r_2, traced("MinMaxValidatorArray_validateMinMaxArray", &[v_schema.clone(), v_value.clone(), (match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? })], p_MinMaxValidatorArray_validateMinMaxArray)?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_13 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:190#StandardValidators_standardValidators_value_lambda_13
pub fn p_StandardValidators_standardValidators_value_lambda_13(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_StandardValidators_standardValidators_value_lambda_13(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_r_2 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::lib_method("immutable.some", &[arr(vec![crate::lit!("minItems"), crate::lit!("maxItems")]), proc_value(p_StandardValidators_standardValidators_value_lambda_13_lambda_60, vec![(*v_schema).clone()], "")], "")?))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_r_2, traced("MinMaxValidatorArray_validateMinMaxArray", &[(*v_schema).clone(), (*v_value).clone(), member_lit(v_params, "output")?], p_MinMaxValidatorArray_validateMinMaxArray)?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_14 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_14(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_14(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_r_2 = crate::rt::Lv::undef();
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::lib_method("immutable.some", &[arr(vec![crate::lit!("minProperties"), crate::lit!("maxProperties")]), proc_value(p_StandardValidators_standardValidators_value_lambda_14_lambda_61, vec![v_schema.clone()], "")], "")?)))))? {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_r_2, traced("MinMaxValidatorObject_validateMinMaxObject", &[v_schema.clone(), v_value.clone(), (match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? })], p_MinMaxValidatorObject_validateMinMaxObject)?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_14 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:200#StandardValidators_standardValidators_value_lambda_14
pub fn p_StandardValidators_standardValidators_value_lambda_14(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_StandardValidators_standardValidators_value_lambda_14(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_r_2 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::lib_method("immutable.some", &[arr(vec![crate::lit!("minProperties"), crate::lit!("maxProperties")]), proc_value(p_StandardValidators_standardValidators_value_lambda_14_lambda_61, vec![(*v_schema).clone()], "")], "")?))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_r_2, traced("MinMaxValidatorObject_validateMinMaxObject", &[(*v_schema).clone(), (*v_value).clone(), member_lit(v_params, "output")?], p_MinMaxValidatorObject_validateMinMaxObject)?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_15 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_15(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_15(bound, a_0, a_1, a_2)); }
    let mut v_schema = a_0.clone();
    let mut v_value = a_1.clone();
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    if ((strict_eq(&v_schema, &V::Null)) || matches!(v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (adapters::im_get_slot(&v_schema, crate::slot!("required"), &crate::lit!("required"), "schema?.get")?));
    }
    let mut v_requiredList = crate::rt::Lv::of(v_opt_2.clone());
    let mut v_t_4 = crate::rt::Lv::of(not(&V::Bool(truthy(&*v_requiredList))));
    if truthy(&not(&*v_t_4)) {
        crate::rt::put_v(&mut *v_t_3, (match &t_params { Some(r) => r.f_recursive.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "recursive")? }));
        crate::rt::put_v(&mut *v_t_4, (if (truthy(&*v_t_3)) { not(&V::Bool(truthy(&v_value))) } else { v_t_3.clone() }));
    }
    if (truthy(&*v_t_4)) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_t_7, (adapters::is_map_of(&v_value)?));
        if !(truthy(&*v_t_7)) {
            crate::rt::put_v(&mut *v_t_7, (adapters::is_record_of(&v_value)?));
        }
        if (truthy(&*v_t_7)) {
            crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.forEach", &[v_requiredList.clone(), crate::rt::with_typed(proc_value(p_StandardValidators_standardValidators_value_lambda_15_lambda_62, vec![v_value.clone(), (match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], ""), 2209869151, t_StandardValidators_standardValidators_value_lambda_15_lambda_62 as usize)], "requiredList.forEach")?);
        } else if ((type_is(&v_value, "object")) && !(kind_is(&v_value, "list"))) {
            crate::rt::put_v(&mut *v_port_9, adapters::lib_method("immutable.forEach", &[v_requiredList.clone(), crate::rt::with_typed(proc_value(p_StandardValidators_standardValidators_value_lambda_15_lambda_63, vec![v_value.clone(), (match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], ""), 2209869151, t_StandardValidators_standardValidators_value_lambda_15_lambda_63 as usize)], "requiredList.forEach")?);
        } else if (matches!(v_value, V::Undef) || (strict_eq(&v_value, &V::Null))) {
            crate::rt::put_v(&mut *v_port_10, adapters::lib_method("immutable.forEach", &[v_requiredList.clone(), crate::rt::with_typed(proc_value(p_StandardValidators_standardValidators_value_lambda_15_lambda_64, vec![(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], ""), 2209869151, t_StandardValidators_standardValidators_value_lambda_15_lambda_64 as usize)], "requiredList.forEach")?);
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_15 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:226#StandardValidators_standardValidators_value_lambda_15
pub fn p_StandardValidators_standardValidators_value_lambda_15(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_StandardValidators_standardValidators_value_lambda_15(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    if ((strict_eq(v_schema, &V::Null)) || truthy(&is_undefined(v_schema))) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (adapters::im_get_slot(&(*v_schema), crate::slot!("required"), &crate::lit!("required"), "schema?.get")?));
    }
    let mut v_requiredList = crate::rt::Lv::of(v_opt_2.clone());
    let mut v_t_4 = crate::rt::Lv::of(not(&V::Bool(truthy(&*v_requiredList))));
    if truthy(&not(&*v_t_4)) {
        crate::rt::put_v(&mut *v_t_3, member_lit(v_params, "recursive")?);
        crate::rt::put_v(&mut *v_t_4, (if (truthy(&*v_t_3)) { not(&V::Bool(truthy(v_value))) } else { v_t_3.clone() }));
    }
    if (truthy(&*v_t_4)) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_t_7, (adapters::is_map_of(&(*v_value))?));
        if !(truthy(&*v_t_7)) {
            crate::rt::put_v(&mut *v_t_7, (adapters::is_record_of(&(*v_value))?));
        }
        if (truthy(&*v_t_7)) {
            crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.forEach", &[v_requiredList.clone(), crate::rt::with_typed(proc_value(p_StandardValidators_standardValidators_value_lambda_15_lambda_62, vec![(*v_value).clone(), (*v_params).clone()], ""), 2209869151, t_StandardValidators_standardValidators_value_lambda_15_lambda_62 as usize)], "requiredList.forEach")?);
        } else if ((type_is(v_value, "object")) && !(kind_is(v_value, "list"))) {
            crate::rt::put_v(&mut *v_port_9, adapters::lib_method("immutable.forEach", &[v_requiredList.clone(), crate::rt::with_typed(proc_value(p_StandardValidators_standardValidators_value_lambda_15_lambda_63, vec![(*v_value).clone(), (*v_params).clone()], ""), 2209869151, t_StandardValidators_standardValidators_value_lambda_15_lambda_63 as usize)], "requiredList.forEach")?);
        } else if (truthy(&is_undefined(v_value)) || (strict_eq(v_value, &V::Null))) {
            crate::rt::put_v(&mut *v_port_10, adapters::lib_method("immutable.forEach", &[v_requiredList.clone(), crate::rt::with_typed(proc_value(p_StandardValidators_standardValidators_value_lambda_15_lambda_64, vec![(*v_params).clone()], ""), 2209869151, t_StandardValidators_standardValidators_value_lambda_15_lambda_64 as usize)], "requiredList.forEach")?);
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_16 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_16(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_16(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::of(V::Bool(strict_eq(&(adapters::im_get_slot(&v_schema, crate::slot!("unevaluatedProperties"), &crate::lit!("unevaluatedProperties"), "schema.get")?), &V::Bool(false))));
    if truthy(&*v_t_3) {
        crate::rt::put_v(&mut *v_t_3, (adapters::is_map_of(&v_value)?));
    }
    if ((truthy(&*v_t_3)) && (truthy(&member_lit(&v_value, "size")?))) {
        return Ok(obj_lit(vec![("afterAll", (crate::rt::with_typed(proc_value(p_StandardValidators_standardValidators_value_lambda_16_lambda_65, vec![v_value.clone(), (match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], "afterAll"), 2530606009, t_StandardValidators_standardValidators_value_lambda_16_lambda_65 as usize)))]));
    } else {
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_16 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:272#StandardValidators_standardValidators_value_lambda_16
pub fn p_StandardValidators_standardValidators_value_lambda_16(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_StandardValidators_standardValidators_value_lambda_16(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_t_3 = crate::rt::Lv::of(V::Bool(strict_eq(&(adapters::im_get_slot(&(*v_schema), crate::slot!("unevaluatedProperties"), &crate::lit!("unevaluatedProperties"), "schema.get")?), &V::Bool(false))));
    if truthy(&*v_t_3) {
        crate::rt::put_v(&mut *v_t_3, (adapters::is_map_of(&(*v_value))?));
    }
    if ((truthy(&*v_t_3)) && (truthy(&member_lit(v_value, "size")?))) {
        return Ok(obj_lit(vec![("afterAll", (crate::rt::with_typed(proc_value(p_StandardValidators_standardValidators_value_lambda_16_lambda_65, vec![(*v_value).clone(), (*v_params).clone()], "afterAll"), 2530606009, t_StandardValidators_standardValidators_value_lambda_16_lambda_65 as usize)))]));
    } else {
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_17 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_17(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_17(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let mut v_value = a_1.clone();
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_keyThen = crate::rt::Lv::undef();
    let mut v_keyElse = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_made_6 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut t_called_4: Option<std::rc::Rc<R_ValidatorValidator_ValidErrorsApplied>> = None;
    let mut g_called_4 = crate::rt::Lv::undef();
    let mut t_tmpIf: Option<std::rc::Rc<R_ValidatorValidator_ValidErrorsApplied>> = None;
    let mut g_tmpIf = crate::rt::Lv::undef();
    let mut t_called_7: Option<std::rc::Rc<R_ValidatorValidator_ValidErrorsApplied>> = None;
    let mut g_called_7 = crate::rt::Lv::undef();
    let mut t_result: Option<std::rc::Rc<R_ValidatorValidator_ValidErrorsApplied>> = None;
    let mut g_result = crate::rt::Lv::undef();
    let mut t_called_11: Option<std::rc::Rc<R_ValidatorValidator_ValidErrorsApplied>> = None;
    let mut g_called_11 = crate::rt::Lv::undef();
    let mut v_keyIf = crate::rt::Lv::of((adapters::im_get_slot(&v_schema, crate::slot!("if"), &crate::lit!("if"), "schema.get")?));
    if (!(truthy(&*v_keyIf)) || matches!(v_value, V::Undef)) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_keyThen, (adapters::im_get_slot(&v_schema, crate::slot!("then"), &crate::lit!("then"), "schema.get")?));
        crate::rt::put_v(&mut *v_keyElse, (adapters::im_get_slot(&v_schema, crate::slot!("else"), &crate::lit!("else"), "schema.get")?));
        crate::rt::put_v(&mut *v_port_5, adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?);
        crate::rt::put_v(&mut *v_made_6, class_new(class_ValidatorOutput_ValidatorOutput(), &[])?);
        { let x = (match &t_params { Some(rb2) => (match crate::rt::typed_entry(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), 3009818340) { Some((e, b)) => { let ao_a0: &V = &*v_keyIf; if crate::rt::typed_skips(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R>(e) }; t(b, ao_a0, &v_value, &{ let s0 = concat_then(&[v_port_5.clone()], [crate::lit!("if")]); let s1 = arr(vec![]); let s2 = V::Undef; let s3 = V::Undef; let s4 = V::Bool(true); let s5 = v_made_6.clone(); let s6 = obj(vec![]); let mut r: R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey { f_keywordLocation: Some(s0), f_instanceLocation: Some(s1), f_instanceKey: Some(s2), f_output: Some(s5), f_context: Some(s6), f_validate: (*rb2).f_validate.clone(), f_recursive: Some(s4), f_parentSchema: Some(s3), extra: (*rb2).extra.clone(), order: crate::rt::order_add(&(*rb2).order, &[0, 1, 2, 7, 6, 3, 4]), ..Default::default() }; std::rc::Rc::new(r) }) } } None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_keyIf.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_5.clone()], [crate::lit!("if")])), ("instanceLocation", arr(vec![])), ("instanceKey", V::Undef), ("parentSchema", V::Undef), ("recursive", V::Bool(true)), ("output", v_made_6.clone()), ("context", obj(vec![]))])?], false, false, "params.validate") }), None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_keyIf.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_5.clone()], [crate::lit!("if")])), ("instanceLocation", arr(vec![])), ("instanceKey", V::Undef), ("parentSchema", V::Undef), ("recursive", V::Bool(true)), ("output", v_made_6.clone()), ("context", obj(vec![]))])?], false, false, "params.validate") })?; match R_ValidatorValidator_ValidErrorsApplied::from_v(&x) { Some(r) => { t_called_4 = Some(r); } None => { t_called_4 = None; *g_called_4 = x; } } }
        t_tmpIf = t_called_4.clone(); *g_tmpIf = g_called_4.clone();
        if (truthy(&(match &t_tmpIf { Some(r) => r.f_valid.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_tmpIf, "valid")? }))) {
            if (truthy(&*v_keyThen)) {
                crate::rt::put_v(&mut *v_port_8, adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?);
                { let x = (match &t_params { Some(rb2) => (match crate::rt::typed_entry(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), 3009818340) { Some((e, b)) => { let ao_a0: &V = &*v_keyThen; if crate::rt::typed_skips(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R>(e) }; t(b, ao_a0, &v_value, &{ let s0 = concat_then(&[v_port_8.clone()], [crate::lit!("then")]); let s1 = V::Undef; let mut r: R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey { f_keywordLocation: Some(s0), f_instanceLocation: (*rb2).f_instanceLocation.clone(), f_instanceKey: (*rb2).f_instanceKey.clone(), f_output: (*rb2).f_output.clone(), f_context: (*rb2).f_context.clone(), f_validate: (*rb2).f_validate.clone(), f_recursive: (*rb2).f_recursive.clone(), f_parentSchema: Some(s1), extra: (*rb2).extra.clone(), order: crate::rt::order_add(&(*rb2).order, &[0, 7]), ..Default::default() }; std::rc::Rc::new(r) }) } } None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_keyThen.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_8.clone()], [crate::lit!("then")])), ("parentSchema", V::Undef)])?], false, false, "params.validate") }), None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_keyThen.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_8.clone()], [crate::lit!("then")])), ("parentSchema", V::Undef)])?], false, false, "params.validate") })?; match R_ValidatorValidator_ValidErrorsApplied::from_v(&x) { Some(r) => { t_called_7 = Some(r); } None => { t_called_7 = None; *g_called_7 = x; } } }
                t_result = t_called_7.clone(); *g_result = g_called_7.clone();
                crate::rt::put_v(&mut *v_t_9, (match &t_result { Some(r) => r.f_applied.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_result, "applied")? }));
                crate::rt::put_v(&mut *v_port_10, adapters::loop_port("items", &[(if (truthy(&*v_t_9)) { v_t_9.clone() } else { arr(vec![]) })], "")?);
                return Ok(obj_lit(vec![("applied", concatenate(&[arr(vec![v_keyThen.clone()]), v_port_10.clone()]))]));
            }
        } else if (truthy(&*v_keyElse)) {
            crate::rt::put_v(&mut *v_port_12, adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?);
            { let x = (match &t_params { Some(rb2) => (match crate::rt::typed_entry(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), 3009818340) { Some((e, b)) => { let ao_a0: &V = &*v_keyElse; if crate::rt::typed_skips(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R>(e) }; t(b, ao_a0, &v_value, &{ let s0 = concat_then(&[v_port_12.clone()], [crate::lit!("else")]); let s1 = V::Undef; let mut r: R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey { f_keywordLocation: Some(s0), f_instanceLocation: (*rb2).f_instanceLocation.clone(), f_instanceKey: (*rb2).f_instanceKey.clone(), f_output: (*rb2).f_output.clone(), f_context: (*rb2).f_context.clone(), f_validate: (*rb2).f_validate.clone(), f_recursive: (*rb2).f_recursive.clone(), f_parentSchema: Some(s1), extra: (*rb2).extra.clone(), order: crate::rt::order_add(&(*rb2).order, &[0, 7]), ..Default::default() }; std::rc::Rc::new(r) }) } } None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_keyElse.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_12.clone()], [crate::lit!("else")])), ("parentSchema", V::Undef)])?], false, false, "params.validate") }), None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_keyElse.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_12.clone()], [crate::lit!("else")])), ("parentSchema", V::Undef)])?], false, false, "params.validate") })?; match R_ValidatorValidator_ValidErrorsApplied::from_v(&x) { Some(r) => { t_called_11 = Some(r); } None => { t_called_11 = None; *g_called_11 = x; } } }
            t_result = t_called_11.clone(); *g_result = g_called_11.clone();
            crate::rt::put_v(&mut *v_t_13, (match &t_result { Some(r) => r.f_applied.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_result, "applied")? }));
            crate::rt::put_v(&mut *v_port_14, adapters::loop_port("items", &[(if (truthy(&*v_t_13)) { v_t_13.clone() } else { arr(vec![]) })], "")?);
            return Ok(obj_lit(vec![("applied", concatenate(&[arr(vec![v_keyElse.clone()]), v_port_14.clone()]))]));
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_17 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:306#StandardValidators_standardValidators_value_lambda_17
pub fn p_StandardValidators_standardValidators_value_lambda_17(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_StandardValidators_standardValidators_value_lambda_17(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_keyThen = crate::rt::Lv::undef();
    let mut v_keyElse = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_made_6 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_result = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_keyIf = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("if"), &crate::lit!("if"), "schema.get")?));
    if (!(truthy(&*v_keyIf)) || truthy(&is_undefined(v_value))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_keyThen, (adapters::im_get_slot(&(*v_schema), crate::slot!("then"), &crate::lit!("then"), "schema.get")?));
        crate::rt::put_v(&mut *v_keyElse, (adapters::im_get_slot(&(*v_schema), crate::slot!("else"), &crate::lit!("else"), "schema.get")?));
        crate::rt::put_v(&mut *v_port_5, adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?);
        crate::rt::put_v(&mut *v_made_6, class_new(class_ValidatorOutput_ValidatorOutput(), &[])?);
        if (truthy(&member_lit(&((method_call(v_params, &crate::lit!("validate"), &[v_keyIf.clone(), (*v_value).clone(), merge_then(&[(*v_params).clone()], vec![("keywordLocation", concat_then(&[v_port_5.clone()], [crate::lit!("if")])), ("instanceLocation", arr(vec![])), ("instanceKey", V::Undef), ("parentSchema", V::Undef), ("recursive", V::Bool(true)), ("output", v_made_6.clone()), ("context", obj(vec![]))])?], false, false, "params.validate")?)), "valid")?)) {
            if (truthy(&*v_keyThen)) {
                crate::rt::put_v(&mut *v_port_8, adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?);
                crate::rt::put_v(&mut *v_result, (method_call(v_params, &crate::lit!("validate"), &[v_keyThen.clone(), (*v_value).clone(), merge_then(&[(*v_params).clone()], vec![("keywordLocation", concat_then(&[v_port_8.clone()], [crate::lit!("then")])), ("parentSchema", V::Undef)])?], false, false, "params.validate")?));
                crate::rt::put_v(&mut *v_t_9, member_lit(&*v_result, "applied")?);
                crate::rt::put_v(&mut *v_port_10, adapters::loop_port("items", &[(if (truthy(&*v_t_9)) { v_t_9.clone() } else { arr(vec![]) })], "")?);
                return Ok(obj_lit(vec![("applied", concatenate(&[arr(vec![v_keyThen.clone()]), v_port_10.clone()]))]));
            }
        } else if (truthy(&*v_keyElse)) {
            crate::rt::put_v(&mut *v_port_12, adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?);
            crate::rt::put_v(&mut *v_result, (method_call(v_params, &crate::lit!("validate"), &[v_keyElse.clone(), (*v_value).clone(), merge_then(&[(*v_params).clone()], vec![("keywordLocation", concat_then(&[v_port_12.clone()], [crate::lit!("else")])), ("parentSchema", V::Undef)])?], false, false, "params.validate")?));
            crate::rt::put_v(&mut *v_t_13, member_lit(&*v_result, "applied")?);
            crate::rt::put_v(&mut *v_port_14, adapters::loop_port("items", &[(if (truthy(&*v_t_13)) { v_t_13.clone() } else { arr(vec![]) })], "")?);
            return Ok(obj_lit(vec![("applied", concatenate(&[arr(vec![v_keyElse.clone()]), v_port_14.clone()]))]));
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_18 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_18(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_18(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_applied = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_i_7 = crate::rt::Lv::undef();
    let mut v_schema_5 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut t_called_8: Option<std::rc::Rc<R_ValidatorValidator_ValidErrorsApplied>> = None;
    let mut g_called_8 = crate::rt::Lv::undef();
    let mut t_result: Option<std::rc::Rc<R_ValidatorValidator_ValidErrorsApplied>> = None;
    let mut g_result = crate::rt::Lv::undef();
    let mut v_schemas = crate::rt::Lv::of((adapters::im_get_slot(&v_schema, crate::slot!("allOf"), &crate::lit!("allOf"), "schema.get")?));
    if !(truthy(&*v_schemas)) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_applied, (adapters::loop_port("items", &[(or_not_iterable(adapters::lib_method("immutable.toArray", &[v_schemas.clone()], "schemas.toArray"))?)], "")?));
        if (truthy(&(adapters::is_list_of(&*v_schemas)?))) {
            crate::rt::put_v(&mut *v_port_6, adapters::port("immutable.items", &[v_schemas.clone()], "")?);
            crate::rt::put_v(&mut *v_i_7, n(1.0_f64));
            while truthy(&compare("le", &*v_i_7, &count(&*v_port_6)?)?) {
                crate::rt::put_v(&mut *v_schema_5, at(&*v_port_6, &*v_i_7)?);
                crate::rt::put_v(&mut *v_port_9, adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?);
                { let x = (match &t_params { Some(rb2) => (match crate::rt::typed_entry(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), 3009818340) { Some((e, b)) => { let ao_a0: &V = &*v_schema_5; if crate::rt::typed_skips(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R>(e) }; t(b, ao_a0, &v_value, &{ let s0 = concat_then(&[v_port_9.clone()], [crate::lit!("allOf")]); let s1 = V::Undef; let mut r: R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey { f_keywordLocation: Some(s0), f_instanceLocation: (*rb2).f_instanceLocation.clone(), f_instanceKey: (*rb2).f_instanceKey.clone(), f_output: (*rb2).f_output.clone(), f_context: (*rb2).f_context.clone(), f_validate: (*rb2).f_validate.clone(), f_recursive: (*rb2).f_recursive.clone(), f_parentSchema: Some(s1), extra: (*rb2).extra.clone(), order: crate::rt::order_add(&(*rb2).order, &[0, 7]), ..Default::default() }; std::rc::Rc::new(r) }) } } None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_schema_5.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_9.clone()], [crate::lit!("allOf")])), ("parentSchema", V::Undef)])?], false, false, "params.validate") }), None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_schema_5.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_9.clone()], [crate::lit!("allOf")])), ("parentSchema", V::Undef)])?], false, false, "params.validate") })?; match R_ValidatorValidator_ValidErrorsApplied::from_v(&x) { Some(r) => { t_called_8 = Some(r); } None => { t_called_8 = None; *g_called_8 = x; } } }
                t_result = t_called_8.clone(); *g_result = g_called_8.clone();
                crate::rt::put_v(&mut *v_t_10, (match &t_result { Some(r) => r.f_applied.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_result, "applied")? }));
                crate::rt::put_v(&mut *v_port_11, adapters::loop_port("items", &[(if (truthy(&*v_t_10)) { v_t_10.clone() } else { arr(vec![]) })], "")?);
                crate::rt::put_v(&mut *v_port_12, adapters::lib_method("immutable.push", &spread(&concatenate(&[arr(vec![v_applied.clone()]), v_port_11.clone()])), "applied.push")?);
                *v_i_7 = add(&*v_i_7, &n(1.0_f64))?;
            }
        }
        return Ok(obj_lit(vec![("applied", v_applied.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_18 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:373#StandardValidators_standardValidators_value_lambda_18
pub fn p_StandardValidators_standardValidators_value_lambda_18(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_StandardValidators_standardValidators_value_lambda_18(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_applied = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_i_7 = crate::rt::Lv::undef();
    let mut v_schema_5 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_schemas = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("allOf"), &crate::lit!("allOf"), "schema.get")?));
    if !(truthy(&*v_schemas)) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_applied, (adapters::loop_port("items", &[(or_not_iterable(adapters::lib_method("immutable.toArray", &[v_schemas.clone()], "schemas.toArray"))?)], "")?));
        if (truthy(&(adapters::is_list_of(&*v_schemas)?))) {
            crate::rt::put_v(&mut *v_port_6, adapters::port("immutable.items", &[v_schemas.clone()], "")?);
            crate::rt::put_v(&mut *v_i_7, n(1.0_f64));
            while truthy(&compare("le", &*v_i_7, &count(&*v_port_6)?)?) {
                crate::rt::put_v(&mut *v_schema_5, at(&*v_port_6, &*v_i_7)?);
                crate::rt::put_v(&mut *v_port_9, adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?);
                crate::rt::put_v(&mut *v_t_10, member_lit(&((method_call(v_params, &crate::lit!("validate"), &[v_schema_5.clone(), (*v_value).clone(), merge_then(&[(*v_params).clone()], vec![("keywordLocation", concat_then(&[v_port_9.clone()], [crate::lit!("allOf")])), ("parentSchema", V::Undef)])?], false, false, "params.validate")?)), "applied")?);
                crate::rt::put_v(&mut *v_port_11, adapters::loop_port("items", &[(if (truthy(&*v_t_10)) { v_t_10.clone() } else { arr(vec![]) })], "")?);
                crate::rt::put_v(&mut *v_port_12, adapters::lib_method("immutable.push", &spread(&concatenate(&[arr(vec![v_applied.clone()]), v_port_11.clone()])), "applied.push")?);
                *v_i_7 = add(&*v_i_7, &n(1.0_f64))?;
            }
        }
        return Ok(obj_lit(vec![("applied", v_applied.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_19 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_19(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_19(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_errorCount = crate::rt::Lv::undef();
    let mut v_appliedSchema = crate::rt::Lv::undef();
    let mut v_output = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_i_6 = crate::rt::Lv::undef();
    let mut v_schema_4 = crate::rt::Lv::undef();
    let mut v_context = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_made_9 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_list_11 = crate::rt::Lv::undef();
    let mut v_acc_13 = crate::rt::Lv::undef();
    let mut v_i_12 = crate::rt::Lv::undef();
    let mut v_err = crate::rt::Lv::undef();
    let mut v_called_15 = crate::rt::Lv::undef();
    let mut t_called_7: Option<std::rc::Rc<R_ValidatorValidator_ValidErrorsApplied>> = None;
    let mut g_called_7 = crate::rt::Lv::undef();
    let mut t_result: Option<std::rc::Rc<R_ValidatorValidator_ValidErrorsApplied>> = None;
    let mut g_result = crate::rt::Lv::undef();
    let mut v_schemas = crate::rt::Lv::of((adapters::im_get_slot(&v_schema, crate::slot!("anyOf"), &crate::lit!("anyOf"), "schema.get")?));
    if !(truthy(&*v_schemas)) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_errorCount, n(0.0_f64));
        crate::rt::put_v(&mut *v_appliedSchema, V::Undef);
        crate::rt::put_v(&mut *v_output, (class_new(class_ValidatorOutput_ValidatorOutput(), &[])?));
        if (truthy(&(adapters::is_list_of(&*v_schemas)?))) {
            crate::rt::put_v(&mut *v_port_5, adapters::port("immutable.items", &[v_schemas.clone()], "")?);
            crate::rt::put_v(&mut *v_i_6, n(1.0_f64));
            while truthy(&compare("le", &*v_i_6, &count(&*v_port_5)?)?) {
                crate::rt::put_v(&mut *v_schema_4, at(&*v_port_5, &*v_i_6)?);
                crate::rt::put_v(&mut *v_context, obj(vec![]));
                crate::rt::put_v(&mut *v_port_8, adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?);
                crate::rt::put_v(&mut *v_made_9, class_new(class_ValidatorOutput_ValidatorOutput(), &[])?);
                { let x = (match &t_params { Some(rb2) => (match crate::rt::typed_entry(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), 3009818340) { Some((e, b)) => { let ao_a0: &V = &*v_schema_4; if crate::rt::typed_skips(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R>(e) }; t(b, ao_a0, &v_value, &{ let s0 = concat_then(&[v_port_8.clone()], [crate::lit!("anyOf")]); let s1 = V::Undef; let s2 = V::Bool(true); let s3 = v_made_9.clone(); let s4 = v_context.clone(); let mut r: R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey { f_keywordLocation: Some(s0), f_instanceLocation: (*rb2).f_instanceLocation.clone(), f_instanceKey: (*rb2).f_instanceKey.clone(), f_output: Some(s3), f_context: Some(s4), f_validate: (*rb2).f_validate.clone(), f_recursive: Some(s2), f_parentSchema: Some(s1), extra: (*rb2).extra.clone(), order: crate::rt::order_add(&(*rb2).order, &[0, 7, 6, 3, 4]), ..Default::default() }; std::rc::Rc::new(r) }) } } None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_schema_4.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_8.clone()], [crate::lit!("anyOf")])), ("parentSchema", V::Undef), ("recursive", V::Bool(true)), ("output", v_made_9.clone()), ("context", v_context.clone())])?], false, false, "params.validate") }), None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_schema_4.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_8.clone()], [crate::lit!("anyOf")])), ("parentSchema", V::Undef), ("recursive", V::Bool(true)), ("output", v_made_9.clone()), ("context", v_context.clone())])?], false, false, "params.validate") })?; match R_ValidatorValidator_ValidErrorsApplied::from_v(&x) { Some(r) => { t_called_7 = Some(r); } None => { t_called_7 = None; *g_called_7 = x; } } }
                t_result = t_called_7.clone(); *g_result = g_called_7.clone();
                if (truthy(&(match &t_result { Some(r) => r.f_valid.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_result, "valid")? }))) {
                    crate::rt::put_v(&mut *v_errorCount, n(0.0_f64));
                    crate::rt::put_v(&mut *v_appliedSchema, v_schema_4.clone());
                } else {
                    *v_errorCount = increment(&to_numeric(&*v_errorCount)?)?;
                    crate::rt::put_v(&mut *v_port_10, adapters::lib_method("immutable.forEach", &[(match &t_result { Some(r) => r.f_errors.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_result, "errors")? }), proc_value(p_StandardValidators_standardValidators_value_lambda_19_lambda_66, vec![v_output.clone()], "")], "result.errors.forEach")?);
                    *v_i_6 = add(&*v_i_6, &n(1.0_f64))?;
                    continue;
                }
                break;
            }
        }
        if (truthy(&*v_errorCount)) {
            crate::rt::put_v(&mut *v_list_11, member_lit(&*v_output, "errors")?);
            if (!(kind_is(&*v_list_11, "list")) && !(kind_is(&property(&*v_list_11, &crate::lit!("forEach"))?, "function"))) {
                return Err((adapters::port("js.new.TypeError", &[crate::lit!("output.errors.forEach is not a function")], "output.errors.forEach")?));
            } else {
                crate::rt::put_v(&mut *v_acc_13, V::Null);
                crate::rt::put_v(&mut *v_i_12, n(1.0_f64));
                while truthy(&compare("le", &*v_i_12, &count(&coalesce(&*v_list_11, &arr(vec![])))?)?) {
                    crate::rt::put_v(&mut *v_err, at(&*v_list_11, &*v_i_12)?);
                    crate::rt::put_v(&mut *v_called_15, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[v_err.clone()], false, false, "params.output.addError")?);
                    *v_i_12 = add(&*v_i_12, &n(1.0_f64))?;
                }
            }
        }
        return Ok(obj_lit(vec![("applied", arr(vec![v_appliedSchema.clone()]))]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_19 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:401#StandardValidators_standardValidators_value_lambda_19
pub fn p_StandardValidators_standardValidators_value_lambda_19(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_StandardValidators_standardValidators_value_lambda_19(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_errorCount = crate::rt::Lv::undef();
    let mut v_appliedSchema = crate::rt::Lv::undef();
    let mut v_output = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_i_6 = crate::rt::Lv::undef();
    let mut v_schema_4 = crate::rt::Lv::undef();
    let mut v_context = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_made_9 = crate::rt::Lv::undef();
    let mut v_result = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_list_11 = crate::rt::Lv::undef();
    let mut v_acc_13 = crate::rt::Lv::undef();
    let mut v_i_12 = crate::rt::Lv::undef();
    let mut v_err = crate::rt::Lv::undef();
    let mut v_called_15 = crate::rt::Lv::undef();
    let mut v_schemas = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("anyOf"), &crate::lit!("anyOf"), "schema.get")?));
    if !(truthy(&*v_schemas)) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_errorCount, n(0.0_f64));
        crate::rt::put_v(&mut *v_appliedSchema, V::Undef);
        crate::rt::put_v(&mut *v_output, (class_new(class_ValidatorOutput_ValidatorOutput(), &[])?));
        if (truthy(&(adapters::is_list_of(&*v_schemas)?))) {
            crate::rt::put_v(&mut *v_port_5, adapters::port("immutable.items", &[v_schemas.clone()], "")?);
            crate::rt::put_v(&mut *v_i_6, n(1.0_f64));
            while truthy(&compare("le", &*v_i_6, &count(&*v_port_5)?)?) {
                crate::rt::put_v(&mut *v_schema_4, at(&*v_port_5, &*v_i_6)?);
                crate::rt::put_v(&mut *v_context, obj(vec![]));
                crate::rt::put_v(&mut *v_port_8, adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?);
                crate::rt::put_v(&mut *v_made_9, class_new(class_ValidatorOutput_ValidatorOutput(), &[])?);
                crate::rt::put_v(&mut *v_result, (method_call(v_params, &crate::lit!("validate"), &[v_schema_4.clone(), (*v_value).clone(), merge_then(&[(*v_params).clone()], vec![("keywordLocation", concat_then(&[v_port_8.clone()], [crate::lit!("anyOf")])), ("parentSchema", V::Undef), ("recursive", V::Bool(true)), ("output", v_made_9.clone()), ("context", v_context.clone())])?], false, false, "params.validate")?));
                if (truthy(&member_lit(&*v_result, "valid")?)) {
                    crate::rt::put_v(&mut *v_errorCount, n(0.0_f64));
                    crate::rt::put_v(&mut *v_appliedSchema, v_schema_4.clone());
                } else {
                    *v_errorCount = increment(&to_numeric(&*v_errorCount)?)?;
                    crate::rt::put_v(&mut *v_port_10, adapters::lib_method("immutable.forEach", &[member_lit(&*v_result, "errors")?, proc_value(p_StandardValidators_standardValidators_value_lambda_19_lambda_66, vec![v_output.clone()], "")], "result.errors.forEach")?);
                    *v_i_6 = add(&*v_i_6, &n(1.0_f64))?;
                    continue;
                }
                break;
            }
        }
        if (truthy(&*v_errorCount)) {
            crate::rt::put_v(&mut *v_list_11, member_lit(&*v_output, "errors")?);
            if (!(kind_is(&*v_list_11, "list")) && !(kind_is(&property(&*v_list_11, &crate::lit!("forEach"))?, "function"))) {
                return Err((adapters::port("js.new.TypeError", &[crate::lit!("output.errors.forEach is not a function")], "output.errors.forEach")?));
            } else {
                crate::rt::put_v(&mut *v_acc_13, V::Null);
                crate::rt::put_v(&mut *v_i_12, n(1.0_f64));
                while truthy(&compare("le", &*v_i_12, &count(&coalesce(&*v_list_11, &arr(vec![])))?)?) {
                    crate::rt::put_v(&mut *v_err, at(&*v_list_11, &*v_i_12)?);
                    crate::rt::put_v(&mut *v_called_15, method_call(&member_lit(v_params, "output")?, &crate::lit!("addError"), &[v_err.clone()], false, false, "params.output.addError")?);
                    *v_i_12 = add(&*v_i_12, &n(1.0_f64))?;
                }
            }
        }
        return Ok(obj_lit(vec![("applied", arr(vec![v_appliedSchema.clone()]))]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_20 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_20(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_20(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_applied = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_dependencies = crate::rt::Lv::of((adapters::im_get_slot(&v_schema, crate::slot!("dependencies"), &crate::lit!("dependencies"), "schema.get")?));
    let mut v_dependentSchemas = crate::rt::Lv::of((adapters::im_get_slot(&v_schema, crate::slot!("dependentSchemas"), &crate::lit!("dependentSchemas"), "schema.get")?));
    let mut v_dependentRequired = crate::rt::Lv::of((adapters::im_get_slot(&v_schema, crate::slot!("dependentRequired"), &crate::lit!("dependentRequired"), "schema.get")?));
    if !(truthy(&(adapters::is_map_of(&v_value)?))) {
        return Ok(V::Undef);
    } else if truthy(&{ let t = { let t = not(&V::Bool(truthy(&*v_dependencies))); if truthy(&t) { not(&V::Bool(truthy(&*v_dependentSchemas))) } else { t } }; if truthy(&t) { not(&V::Bool(truthy(&*v_dependentRequired))) } else { t } }) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_applied, arr(vec![]));
        crate::rt::put_v(&mut *v_port_6, adapters::lib_method("immutable.forEach", &[(adapters::lib_method("immutable.keySeq", &[v_value.clone()], "value.keySeq")?), crate::rt::with_typed(proc_value(p_StandardValidators_standardValidators_value_lambda_20_lambda_67, vec![v_dependencies.clone(), v_dependentSchemas.clone(), v_dependentRequired.clone(), v_value.clone(), v_applied.clone(), (match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], ""), 2209869151, t_StandardValidators_standardValidators_value_lambda_20_lambda_67 as usize)], "")?);
        return Ok(obj_lit(vec![("applied", v_applied.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_20 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:448#StandardValidators_standardValidators_value_lambda_20
pub fn p_StandardValidators_standardValidators_value_lambda_20(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_StandardValidators_standardValidators_value_lambda_20(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_applied = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_dependencies = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("dependencies"), &crate::lit!("dependencies"), "schema.get")?));
    let mut v_dependentSchemas = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("dependentSchemas"), &crate::lit!("dependentSchemas"), "schema.get")?));
    let mut v_dependentRequired = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("dependentRequired"), &crate::lit!("dependentRequired"), "schema.get")?));
    if !(truthy(&(adapters::is_map_of(&(*v_value))?))) {
        return Ok(V::Undef);
    } else if truthy(&{ let t = { let t = not(&V::Bool(truthy(&*v_dependencies))); if truthy(&t) { not(&V::Bool(truthy(&*v_dependentSchemas))) } else { t } }; if truthy(&t) { not(&V::Bool(truthy(&*v_dependentRequired))) } else { t } }) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_applied, arr(vec![]));
        crate::rt::put_v(&mut *v_port_6, adapters::lib_method("immutable.forEach", &[(adapters::lib_method("immutable.keySeq", &[(*v_value).clone()], "value.keySeq")?), crate::rt::with_typed(proc_value(p_StandardValidators_standardValidators_value_lambda_20_lambda_67, vec![v_dependencies.clone(), v_dependentSchemas.clone(), v_dependentRequired.clone(), (*v_value).clone(), v_applied.clone(), (*v_params).clone()], ""), 2209869151, t_StandardValidators_standardValidators_value_lambda_20_lambda_67 as usize)], "")?);
        return Ok(obj_lit(vec![("applied", v_applied.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// jsonTypes (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/getValueType.ts:4#jsonTypes (made once)
pub fn p_getValueType_jsonTypes_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_getValueType_jsonTypes_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_getValueType_jsonTypes_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("getValueType_jsonTypes_value"))?) {
        return Ok(property(&v_app, &crate::lit!("getValueType_jsonTypes_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("getValueType_jsonTypes_value"), obj_lit(vec![("string", crate::lit!("string")), ("number", crate::lit!("number")), ("boolean", crate::lit!("boolean"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("getValueType_jsonTypes_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Validator_deduplicateByLast (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Validator_deduplicateByLast(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Validator_deduplicateByLast(bound, a_0)); }
    let ao_typed_args = [a_0.clone()];
    let args: &[V] = &ao_typed_args;
    let v_array = args.get(0).unwrap_or(&V::Undef);
    let mut v_item = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_map = crate::rt::Lv::of((adapters::port("js.new.Map", &[], "")?));
    let mut v_i_2 = crate::rt::Lv::of(n(1.0_f64));
    while truthy(&compare("le", &*v_i_2, &count(v_array)?)?) {
        crate::rt::put_v(&mut *v_item, at(v_array, &*v_i_2)?);
        crate::rt::put_v(&mut *v_t_4, member_lit(&*v_item, "id")?);
        if !(truthy(&*v_t_4)) {
            crate::rt::put_v(&mut *v_t_4, (adapters::port("js.Symbol", &[], "Symbol")?));
        }
        crate::rt::put_v(&mut *v_port_5, adapters::port("js.set", &[v_map.clone(), v_t_4.clone(), v_item.clone()], "map.set")?);
        *v_i_2 = add(&*v_i_2, &n(1.0_f64))?;
    }
    return Ok((adapters::port("js.Array.from", &[(adapters::port("js.values", &[v_map.clone()], "map.values")?)], "Array.from")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// deduplicateByLast (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:65#deduplicateByLast
pub fn p_Validator_deduplicateByLast(bound: &[V], args: &[V]) -> R {
    let v_array = args.get(0).unwrap_or(&V::Undef);
    let mut v_item = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_map = crate::rt::Lv::of((adapters::port("js.new.Map", &[], "")?));
    let mut v_i_2 = crate::rt::Lv::of(n(1.0_f64));
    while truthy(&compare("le", &*v_i_2, &count(v_array)?)?) {
        crate::rt::put_v(&mut *v_item, at(v_array, &*v_i_2)?);
        crate::rt::put_v(&mut *v_t_4, member_lit(&*v_item, "id")?);
        if !(truthy(&*v_t_4)) {
            crate::rt::put_v(&mut *v_t_4, (adapters::port("js.Symbol", &[], "Symbol")?));
        }
        crate::rt::put_v(&mut *v_port_5, adapters::port("js.set", &[v_map.clone(), v_t_4.clone(), v_item.clone()], "map.set")?);
        *v_i_2 = add(&*v_i_2, &n(1.0_f64))?;
    }
    return Ok((adapters::port("js.Array.from", &[(adapters::port("js.values", &[v_map.clone()], "map.values")?)], "Array.from")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Validator_createRegister_lambda_21 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Validator_createRegister_lambda_21(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Validator_createRegister_lambda_21(bound)); }
    let mut ao_h_register = V::Undef;
    let v_register: &V = bound_lent(bound, 0, &mut ao_h_register);
    let mut ao_h_validators = V::Undef;
    let v_validators: &V = bound_lent(bound, 1, &mut ao_h_validators);
    let mut t_r_1: Option<std::rc::Rc<R_ValidatorregisterToJSON_ValueHandlersHandlers>> = None;
    let mut g_r_1 = crate::rt::Lv::undef();
    { let x = t_Validator_registerToJSON(&[], &v_register, &v_validators)?; match R_ValidatorregisterToJSON_ValueHandlersHandlers::from_v(&x) { Some(r) => { t_r_1 = Some(r); } None => { t_r_1 = None; *g_r_1 = x; } } }
    if (kind_is(&(match &t_r_1 { Some(r) => r.to_v(), None => g_r_1.clone() }), "error")) {
        return Ok((match &t_r_1 { Some(r) => r.to_v(), None => g_r_1.clone() }));
    } else {
        return Ok((match &t_r_1 { Some(r) => r.to_v(), None => g_r_1.clone() }));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// Validator_createRegister_lambda_21 (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:95#Validator_createRegister_lambda_21
pub fn p_Validator_createRegister_lambda_21(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_Validator_createRegister_lambda_21(bound);
        }
    }
    let mut ao_h_register = V::Undef;
    let v_register: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_register) };
    let mut ao_h_validators = V::Undef;
    let v_validators: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_validators) };
    let mut v_r_1 = crate::rt::Lv::of(p_Validator_registerToJSON(&[], &[v_register.clone(), v_validators.clone()])?);
    if (kind_is(&*v_r_1, "error")) {
        return Ok(v_r_1.clone());
    } else {
        return Ok(v_r_1.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Validator_createRegister_lambda_22 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Validator_createRegister_lambda_22(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Validator_createRegister_lambda_22(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_type: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_register = V::Undef;
    let v_register: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_register) };
    let mut ao_h_validator = V::Undef;
    let v_validator: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_validator) };
    let mut v_called_2 = crate::rt::Lv::undef();
    if !(truthy(&(method_call(&member_lit(&v_register, "valueHandlers")?, &crate::lit!("has"), &[v_type.clone()], false, false, "register.valueHandlers.has")?))) {
        crate::rt::put_v(&mut *v_called_2, method_call(&member_lit(&v_register, "valueHandlers")?, &crate::lit!("set"), &[v_type.clone(), arr(vec![])], false, false, "register.valueHandlers.set")?);
    }
    let mut v_called_4 = crate::rt::Lv::of(method_call(&(method_call(&member_lit(&v_register, "valueHandlers")?, &crate::lit!("get"), &[v_type.clone()], false, false, "register.valueHandlers.get")?), &crate::lit!("push"), &[member_lit(&v_validator, "validate")?], false, false, "")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// Validator_createRegister_lambda_22 (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:80#Validator_createRegister_lambda_22
pub fn p_Validator_createRegister_lambda_22(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_type: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_register = V::Undef;
    let v_register: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_register) };
    let mut ao_h_validator = V::Undef;
    let v_validator: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_validator) };
    let mut v_called_2 = crate::rt::Lv::undef();
    if !(truthy(&(method_call(&member_lit(&v_register, "valueHandlers")?, &crate::lit!("has"), &[v_type.clone()], false, false, "register.valueHandlers.has")?))) {
        crate::rt::put_v(&mut *v_called_2, method_call(&member_lit(&v_register, "valueHandlers")?, &crate::lit!("set"), &[v_type.clone(), arr(vec![])], false, false, "register.valueHandlers.set")?);
    }
    let mut v_called_4 = crate::rt::Lv::of(method_call(&(method_call(&member_lit(&v_register, "valueHandlers")?, &crate::lit!("get"), &[v_type.clone()], false, false, "register.valueHandlers.get")?), &crate::lit!("push"), &[member_lit(&v_validator, "validate")?], false, false, "")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Validator_Validator_lambda_23 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Validator_Validator_lambda_23(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Validator_Validator_lambda_23(bound, a_0, a_1, a_2)); }
    crate::rt::reuse_call_with(p_Validator_Validator_lambda_23_site(), bound, || [a_0.clone(), a_1.clone(), if R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::LENDS && std::rc::Rc::strong_count(a_2) == 1 && a_2.view.get().is_none() { a_2.make_view() } else { a_2.to_v() }], 2, "output", || R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::LENDS && std::rc::Rc::strong_count(a_2) == 1 && a_2.view.get().is_none(), |_, _| t_Validator_Validator_lambda_23_run(bound, a_0, a_1, a_2))
}
fn t_Validator_Validator_lambda_23_run(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    let mut vl_afterAll: Vec<V> = Vec::new();
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut ao_h_register = V::Undef;
    let v_register: &V = bound_lent(bound, 0, &mut ao_h_register);
    let mut ao_h_validators = V::Undef;
    let v_validators: &V = bound_lent(bound, 1, &mut ao_h_validators);
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = bound_lent(bound, 2, &mut ao_h_scope_1);
    let mut v_validator = crate::rt::Lv::undef();
    let mut v_result = crate::rt::Lv::undef();
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_called_9 = crate::rt::Lv::undef();
    let mut v_called_12 = crate::rt::Lv::undef();
    let mut v_validators_14 = crate::rt::Lv::undef();
    let mut v_t_20 = crate::rt::Lv::undef();
    let mut v_called_19 = crate::rt::Lv::undef();
    let mut v_called_22 = crate::rt::Lv::undef();
    let mut v_acc_24 = crate::rt::Lv::undef();
    let mut v_i_23 = crate::rt::Lv::undef();
    let mut v_afterAllValidator = crate::rt::Lv::undef();
    let mut v_ret_26 = crate::rt::Lv::undef();
    let mut v_called_27 = crate::rt::Lv::undef();
    let mut t_r_1: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = None;
    let mut g_r_1 = crate::rt::Lv::undef();
    let mut t_scopedParams: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = None;
    let mut g_scopedParams = crate::rt::Lv::undef();
    if (t_params.is_none() && matches!(*g_params, V::Undef)) {
        { let x = traced("Validator_makeParams", &[], p_Validator_makeParams)?; match R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(&x) { Some(r) => { t_r_1 = Some(r); } None => { t_r_1 = None; *g_r_1 = x; } } }
        t_params = t_r_1.clone(); *g_params = g_r_1.clone();
    }
    let mut v_t_2 = crate::rt::Lv::of((match &t_params { Some(r) => r.f_context.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "context")? }));
    let mut v_t_4 = crate::rt::Lv::of((match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }));
    if !(truthy(&*v_t_4)) {
        crate::rt::put_v(&mut *v_t_4, (class_new(class_ValidatorOutput_ValidatorOutput(), &[])?));
    }
    let mut v_t_5 = crate::rt::Lv::of((match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }));
    match t_params.clone() { Some(b) => { t_scopedParams = Some({ let s0 = (if (truthy(&*v_t_2)) { v_t_2.clone() } else { obj(vec![]) }); let s1 = v_t_4.clone(); let s2 = (if (truthy(&*v_t_5)) { v_t_5.clone() } else { member_lit(&v_scope_1, "validate")? }); let mut r: R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey { f_keywordLocation: b.f_keywordLocation.clone(), f_instanceLocation: b.f_instanceLocation.clone(), f_instanceKey: b.f_instanceKey.clone(), f_output: Some(s1), f_context: Some(s0), f_validate: Some(s2), f_recursive: b.f_recursive.clone(), f_parentSchema: b.f_parentSchema.clone(), extra: b.extra.clone(), order: crate::rt::order_add(&b.order, &[4, 3, 5]), ..Default::default() }; std::rc::Rc::new(r) }); } None => { let x = merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("context", (if (truthy(&*v_t_2)) { v_t_2.clone() } else { obj(vec![]) })), ("output", v_t_4.clone()), ("validate", (if (truthy(&*v_t_5)) { v_t_5.clone() } else { member_lit(&v_scope_1, "validate")? }))])?; match R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(&x) { Some(r) => { t_scopedParams = Some(r); } None => { t_scopedParams = None; *g_scopedParams = x; } } } }
    let mut v_applied = crate::rt::Lv::of(arr(vec![]));
    let mut ao_it_port_6 = adapters::for_of(&[member_lit(&v_register, "handlers")?], "register.handlers")?;
    while let Some(ao_x) = ao_it_port_6.next_value()? {
        crate::rt::put_v(&mut *v_validator, ao_x);
        crate::rt::put_v(&mut *v_result, ((match &t_scopedParams { Some(ra2) => (match crate::rt::typed_entry(&*v_validator, 3009818340) { Some((e, b)) => { let ao_a0: &V = &v_schema; if crate::rt::typed_skips(&*v_validator, ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R>(e) }; t(b, ao_a0, &v_value, ra2) } } None => (match crate::rt::typed_entry(&*v_validator, 591552515) { Some((e, b)) => { let ao_a0: &V = &v_schema; if crate::rt::typed_skips(&*v_validator, ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V) -> R>(e) }; t(b, ao_a0, &v_value) } } None => (match crate::rt::typed_entry(&*v_validator, 2209869151) { Some((e, b)) => { let ao_a0: &V = &v_schema; if crate::rt::typed_skips(&*v_validator, ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V) -> R>(e) }; t(b, ao_a0) } } None => (match crate::rt::typed_entry(&*v_validator, 2876370679) { Some((e, b)) => { let t: fn(&[V]) -> R = unsafe { std::mem::transmute::<usize, fn(&[V]) -> R>(e) }; t(b) } None => call_text(&*v_validator, &[v_schema.clone(), v_value.clone(), (match &t_scopedParams { Some(r) => r.to_v(), None => g_scopedParams.clone() })], "validator") }) }) }) }), None => call_text(&*v_validator, &[v_schema.clone(), v_value.clone(), (match &t_scopedParams { Some(r) => r.to_v(), None => g_scopedParams.clone() })], "validator") })?));
        crate::rt::put_v(&mut *v_t_10, (if ((strict_eq(&*v_result, &V::Null)) || matches!(*v_result, V::Undef)) { V::Undef } else { member_lit(&*v_result, "applied")? }));
        crate::rt::put_v(&mut *v_called_9, crate::rt::push_items_or(&*v_applied, &*v_t_10, "applied.push")?);
        if (truthy(&(if ((strict_eq(&*v_result, &V::Null)) || matches!(*v_result, V::Undef)) { V::Undef } else { member_lit(&*v_result, "afterAll")? }))) {
            vl_afterAll.push(member_lit(&*v_result, "afterAll")?);
        }
        continue;
    }
    let mut v_valueType = crate::rt::Lv::of((traced("getValueType_getValueType", &[v_value.clone()], p_getValueType_getValueType)?));
    if (truthy(&*v_valueType)) {
        crate::rt::put_v(&mut *v_validators_14, (method_call(&member_lit(&v_register, "valueHandlers")?, &crate::lit!("get"), &[v_valueType.clone()], false, false, "register.valueHandlers.get")?));
        if (truthy(&*v_validators_14)) {
            let mut ao_it_port_16 = adapters::for_of(&[v_validators_14.clone()], "validators")?;
            while let Some(ao_x) = ao_it_port_16.next_value()? {
                crate::rt::put_v(&mut *v_validator, ao_x);
                crate::rt::put_v(&mut *v_result, ((match &t_scopedParams { Some(ra2) => (match crate::rt::typed_entry(&*v_validator, 3009818340) { Some((e, b)) => { let ao_a0: &V = &v_schema; if crate::rt::typed_skips(&*v_validator, ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R>(e) }; t(b, ao_a0, &v_value, ra2) } } None => (match crate::rt::typed_entry(&*v_validator, 591552515) { Some((e, b)) => { let ao_a0: &V = &v_schema; if crate::rt::typed_skips(&*v_validator, ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V) -> R>(e) }; t(b, ao_a0, &v_value) } } None => (match crate::rt::typed_entry(&*v_validator, 2209869151) { Some((e, b)) => { let ao_a0: &V = &v_schema; if crate::rt::typed_skips(&*v_validator, ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V) -> R>(e) }; t(b, ao_a0) } } None => (match crate::rt::typed_entry(&*v_validator, 2876370679) { Some((e, b)) => { let t: fn(&[V]) -> R = unsafe { std::mem::transmute::<usize, fn(&[V]) -> R>(e) }; t(b) } None => call_text(&*v_validator, &[v_schema.clone(), v_value.clone(), (match &t_scopedParams { Some(r) => r.to_v(), None => g_scopedParams.clone() })], "validator") }) }) }) }), None => call_text(&*v_validator, &[v_schema.clone(), v_value.clone(), (match &t_scopedParams { Some(r) => r.to_v(), None => g_scopedParams.clone() })], "validator") })?));
                crate::rt::put_v(&mut *v_t_20, (if ((strict_eq(&*v_result, &V::Null)) || matches!(*v_result, V::Undef)) { V::Undef } else { member_lit(&*v_result, "applied")? }));
                crate::rt::put_v(&mut *v_called_19, crate::rt::push_items_or(&*v_applied, &*v_t_20, "applied.push")?);
                if (truthy(&(if ((strict_eq(&*v_result, &V::Null)) || matches!(*v_result, V::Undef)) { V::Undef } else { member_lit(&*v_result, "afterAll")? }))) {
                    vl_afterAll.push(member_lit(&*v_result, "afterAll")?);
                }
                continue;
            }
        }
    }
    if (!(true) && !(true)) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("afterAll.forEach is not a function")], "afterAll.forEach")?));
    } else {
        crate::rt::put_v(&mut *v_acc_24, V::Null);
        for ao_e in vl_afterAll.iter() {
            crate::rt::put_v(&mut *v_afterAllValidator, ao_e.clone());
            crate::rt::put_v(&mut *v_ret_26, V::Null);
            if (true) {
                crate::rt::put_v(&mut *v_called_27, (match crate::rt::typed_entry(&*v_afterAllValidator, 2530606009) { Some((e, b)) => { let t: fn(&[V], &std::rc::Rc<R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &std::rc::Rc<R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation>) -> R>(e) }; t(b, &{ let s0 = (match &t_scopedParams { Some(r) => r.f_context.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_scopedParams, "context")? }); let s1 = (match &t_scopedParams { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_scopedParams, "output")? }); let mut r: R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation = R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation { f_error: None, f_keywordLocation: None, f_instanceLocation: None, f_context: Some(s0), f_output: Some(s1), order: crate::rt::order_add(&crate::rt::order_empty(), &[3, 4]), ..Default::default() }; std::rc::Rc::new(r) }) } None => (match crate::rt::typed_entry(&*v_afterAllValidator, 2876370679) { Some((e, b)) => { let t: fn(&[V]) -> R = unsafe { std::mem::transmute::<usize, fn(&[V]) -> R>(e) }; t(b) } None => call_text(&*v_afterAllValidator, &[obj_lit(vec![("context", (match &t_scopedParams { Some(r) => r.f_context.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_scopedParams, "context")? })), ("output", (match &t_scopedParams { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_scopedParams, "output")? }))])], "afterAllValidator") }) })?);
            }
        }
        if (truthy(&member_lit(&(match &t_scopedParams { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_scopedParams, "output")? }), "errCount")?)) {
            return Ok(obj_lit(vec![("valid", V::Bool(false)), ("errors", member_lit(&(match &t_scopedParams { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_scopedParams, "output")? }), "errors")?), ("applied", v_applied.clone())]));
        } else {
            return Ok(obj_lit(vec![("valid", V::Bool(true)), ("value", v_value.clone()), ("applied", v_applied.clone())]));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// Validator_Validator_lambda_23 (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:132#Validator_Validator_lambda_23
fn p_Validator_Validator_lambda_23_site() -> usize { static SITE: u8 = 0; &SITE as *const u8 as usize }
pub fn p_Validator_Validator_lambda_23(bound: &[V], args: &[V]) -> R {
    crate::rt::reuse_call(p_Validator_Validator_lambda_23_site(), bound, args, 2, "output", p_Validator_Validator_lambda_23_run)
}
fn p_Validator_Validator_lambda_23_run(bound: &[V], args: &[V]) -> R {
    let mut vl_afterAll: Vec<V> = Vec::new();
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Validator_Validator_lambda_23_run(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_value: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_params = if bound.is_empty() { arg(args, 2) } else { arg(args, 2) };
    let mut ao_h_register = V::Undef;
    let v_register: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_register) };
    let mut ao_h_validators = V::Undef;
    let v_validators: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_validators) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_scope_1) };
    let mut v_validator = crate::rt::Lv::undef();
    let mut v_result = crate::rt::Lv::undef();
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_called_9 = crate::rt::Lv::undef();
    let mut v_called_12 = crate::rt::Lv::undef();
    let mut v_validators_14 = crate::rt::Lv::undef();
    let mut v_t_20 = crate::rt::Lv::undef();
    let mut v_called_19 = crate::rt::Lv::undef();
    let mut v_called_22 = crate::rt::Lv::undef();
    let mut v_acc_24 = crate::rt::Lv::undef();
    let mut v_i_23 = crate::rt::Lv::undef();
    let mut v_afterAllValidator = crate::rt::Lv::undef();
    let mut v_ret_26 = crate::rt::Lv::undef();
    let mut v_called_27 = crate::rt::Lv::undef();
    if matches!(v_params, V::Undef) {
        crate::rt::put_v(&mut v_params, (traced("Validator_makeParams", &[], p_Validator_makeParams)?));
    }
    let mut v_t_2 = crate::rt::Lv::of(member_lit(&v_params, "context")?);
    let mut v_t_4 = crate::rt::Lv::of(member_lit(&v_params, "output")?);
    if !(truthy(&*v_t_4)) {
        crate::rt::put_v(&mut *v_t_4, (class_new(class_ValidatorOutput_ValidatorOutput(), &[])?));
    }
    let mut v_t_5 = crate::rt::Lv::of(member_lit(&v_params, "validate")?);
    let mut v_scopedParams = crate::rt::Lv::of(merge_then(&[v_params.clone()], vec![("context", (if (truthy(&*v_t_2)) { v_t_2.clone() } else { obj(vec![]) })), ("output", v_t_4.clone()), ("validate", (if (truthy(&*v_t_5)) { v_t_5.clone() } else { member_lit(&v_scope_1, "validate")? }))])?);
    let mut v_applied = crate::rt::Lv::of(arr(vec![]));
    let mut ao_it_port_6 = adapters::for_of(&[member_lit(&v_register, "handlers")?], "register.handlers")?;
    let ao_args_3 = [v_schema.clone(), v_value.clone(), v_scopedParams.clone()];
    let ao_args_3_rec = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(&ao_args_3[2]);
    while let Some(ao_x) = ao_it_port_6.next_value()? {
        crate::rt::put_v(&mut *v_validator, ao_x);
        crate::rt::put_v(&mut *v_result, ((match &ao_args_3_rec { Some(r) => (match crate::rt::typed_entry(&*v_validator, 4030861903) { Some((e, b)) => { let ao_a0: &V = &ao_args_3[0]; if crate::rt::typed_skips(&*v_validator, ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R>(e) }; t(b, ao_a0, &ao_args_3[1], r) } } None => call_text(&*v_validator, &ao_args_3, "validator") }), None => call_text(&*v_validator, &ao_args_3, "validator") })?));
        crate::rt::put_v(&mut *v_t_10, (if ((strict_eq(&*v_result, &V::Null)) || matches!(*v_result, V::Undef)) { V::Undef } else { member_lit(&*v_result, "applied")? }));
        crate::rt::put_v(&mut *v_called_9, crate::rt::push_items_or(&*v_applied, &*v_t_10, "applied.push")?);
        if (truthy(&(if ((strict_eq(&*v_result, &V::Null)) || matches!(*v_result, V::Undef)) { V::Undef } else { member_lit(&*v_result, "afterAll")? }))) {
            vl_afterAll.push(member_lit(&*v_result, "afterAll")?);
        }
        continue;
    }
    let mut v_valueType = crate::rt::Lv::of((traced("getValueType_getValueType", &[v_value.clone()], p_getValueType_getValueType)?));
    if (truthy(&*v_valueType)) {
        crate::rt::put_v(&mut *v_validators_14, (method_call(&member_lit(&v_register, "valueHandlers")?, &crate::lit!("get"), &[v_valueType.clone()], false, false, "register.valueHandlers.get")?));
        if (truthy(&*v_validators_14)) {
            let mut ao_it_port_16 = adapters::for_of(&[v_validators_14.clone()], "validators")?;
            let ao_args_4 = [v_schema.clone(), v_value.clone(), v_scopedParams.clone()];
            let ao_args_4_rec = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(&ao_args_4[2]);
            while let Some(ao_x) = ao_it_port_16.next_value()? {
                crate::rt::put_v(&mut *v_validator, ao_x);
                crate::rt::put_v(&mut *v_result, ((match &ao_args_4_rec { Some(r) => (match crate::rt::typed_entry(&*v_validator, 4030861903) { Some((e, b)) => { let ao_a0: &V = &ao_args_4[0]; if crate::rt::typed_skips(&*v_validator, ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R>(e) }; t(b, ao_a0, &ao_args_4[1], r) } } None => call_text(&*v_validator, &ao_args_4, "validator") }), None => call_text(&*v_validator, &ao_args_4, "validator") })?));
                crate::rt::put_v(&mut *v_t_20, (if ((strict_eq(&*v_result, &V::Null)) || matches!(*v_result, V::Undef)) { V::Undef } else { member_lit(&*v_result, "applied")? }));
                crate::rt::put_v(&mut *v_called_19, crate::rt::push_items_or(&*v_applied, &*v_t_20, "applied.push")?);
                if (truthy(&(if ((strict_eq(&*v_result, &V::Null)) || matches!(*v_result, V::Undef)) { V::Undef } else { member_lit(&*v_result, "afterAll")? }))) {
                    vl_afterAll.push(member_lit(&*v_result, "afterAll")?);
                }
                continue;
            }
        }
    }
    if (!(true) && !(true)) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("afterAll.forEach is not a function")], "afterAll.forEach")?));
    } else {
        crate::rt::put_v(&mut *v_acc_24, V::Null);
        for ao_e in vl_afterAll.iter() {
            crate::rt::put_v(&mut *v_afterAllValidator, ao_e.clone());
            crate::rt::put_v(&mut *v_ret_26, V::Null);
            if (true) {
                crate::rt::put_v(&mut *v_called_27, call_text(&*v_afterAllValidator, &[obj_lit(vec![("context", member_lit(&*v_scopedParams, "context")?), ("output", member_lit(&*v_scopedParams, "output")?)])], "afterAllValidator")?);
            }
        }
        if (truthy(&member_lit(&member_lit(&*v_scopedParams, "output")?, "errCount")?)) {
            return Ok(obj_lit(vec![("valid", V::Bool(false)), ("errors", member_lit(&member_lit(&*v_scopedParams, "output")?, "errors")?), ("applied", v_applied.clone())]));
        } else {
            return Ok(obj_lit(vec![("valid", V::Bool(true)), ("value", v_value.clone()), ("applied", v_applied.clone())]));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Validator_Validator_lambda_24 (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:199#Validator_Validator_lambda_24
pub fn p_Validator_Validator_lambda_24(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_schema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_value: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let v_params: &V = (if bound.is_empty() { args.get(2) } else { args.get(2) }).unwrap_or(&ao_undef);
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_1) };
    let mut v_output = crate::rt::Lv::of((class_new(class_ValidatorOutput_ValidatorOutput(), &[])?));
    let mut v_obj_2 = crate::rt::Lv::of(member_lit(&v_scope_1, "validateValue")?);
    let _ = put(&*v_obj_2, &crate::lit!("errors"), member_lit(&*v_output, "errors")?).map(|_| V::Null)?;
    let mut v_obj_3 = crate::rt::Lv::of(member_lit(&v_scope_1, "validateValue")?);
    let _ = put(&*v_obj_3, &crate::lit!("annotations"), member_lit(&*v_output, "annotations")?).map(|_| V::Null)?;
    return Ok(member_lit(&(call_text(&member_lit(&v_scope_1, "validate")?, &[v_schema.clone(), v_value.clone(), merge_then(&[obj_lit(vec![("instanceLocation", arr(vec![])), ("keywordLocation", arr(vec![]))]), (if (truthy(&v_params)) { v_params.clone() } else { obj(vec![]) })], vec![("output", v_output.clone())])?], "")?), "valid")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isFiniteNumber (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:25#isFiniteNumber
pub fn p_ValidatorPlugin_isFiniteNumber(bound: &[V], args: &[V]) -> R {
    let v_n = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_2 = crate::rt::Lv::of(V::Bool(type_is(v_n, "number")));
    if truthy(&*v_t_2) {
        crate::rt::put_v(&mut *v_t_2, (adapters::port("js.Number.isFinite", &[(*v_n).clone()], "Number.isFinite")?));
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getScale (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:27#getScale
pub fn p_ValidatorPlugin_getScale(bound: &[V], args: &[V]) -> R {
    let v_n = args.get(0).unwrap_or(&V::Undef);
    let mut v_s = crate::rt::Lv::of(member(&split(&to_text(v_n)?, &crate::lit!("\\."))?, &n(1.0_f64))?);
    return Ok((if (truthy(&*v_s)) { arith("pow", &n(10.0_f64), &member_lit(&*v_s, "length")?)? } else { n(1.0_f64) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ValidatorPlugin_findLeastCommonMultiple_lambda_25 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ValidatorPlugin_findLeastCommonMultiple_lambda_25(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ValidatorPlugin_findLeastCommonMultiple_lambda_25(bound, a_0, a_1)); }
    let v_a: &V = a_0;
    let v_b: &V = a_1;
    let mut v_r_1 = crate::rt::Lv::of(p_ValidatorPlugin_getLCM(&[], &[(*v_a).clone(), (*v_b).clone()])?);
    if (kind_is(&*v_r_1, "error")) {
        return Ok(v_r_1.clone());
    } else {
        return Ok(v_r_1.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ValidatorPlugin_findLeastCommonMultiple_lambda_25 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:49#ValidatorPlugin_findLeastCommonMultiple_lambda_25
pub fn p_ValidatorPlugin_findLeastCommonMultiple_lambda_25(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ValidatorPlugin_findLeastCommonMultiple_lambda_25(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_a = args.get(0).unwrap_or(&V::Undef);
    let v_b = args.get(1).unwrap_or(&V::Undef);
    let mut v_r_1 = crate::rt::Lv::of(p_ValidatorPlugin_getLCM(&[], &[(*v_a).clone(), (*v_b).clone()])?);
    if (kind_is(&*v_r_1, "error")) {
        return Ok(v_r_1.clone());
    } else {
        return Ok(v_r_1.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ValidatorPlugin_mergeSchemas_lambda_26 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ValidatorPlugin_mergeSchemas_lambda_26(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ValidatorPlugin_mergeSchemas_lambda_26(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_value: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_1) };
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_baseRequired = crate::rt::Lv::undef();
    let mut v_appliedRequired = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_baseEnum = crate::rt::Lv::undef();
    let mut v_appliedEnum = crate::rt::Lv::undef();
    let mut v_baseSet = crate::rt::Lv::undef();
    let mut v_appliedSet = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_port_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_baseType = crate::rt::Lv::undef();
    let mut v_appliedType = crate::rt::Lv::undef();
    let mut v_t_20 = crate::rt::Lv::undef();
    let mut v_baseTypes = crate::rt::Lv::undef();
    let mut v_t_24 = crate::rt::Lv::undef();
    let mut v_appliedTypes = crate::rt::Lv::undef();
    let mut v_port_29 = crate::rt::Lv::undef();
    let mut v_port_30 = crate::rt::Lv::undef();
    let mut v_port_32 = crate::rt::Lv::undef();
    let mut v_port_33 = crate::rt::Lv::undef();
    let mut v_r_35 = crate::rt::Lv::undef();
    let mut v_port_36 = crate::rt::Lv::undef();
    let mut v_r_38 = crate::rt::Lv::undef();
    let mut v_port_39 = crate::rt::Lv::undef();
    let mut v_baseMultipleOf = crate::rt::Lv::undef();
    let mut v_r_41 = crate::rt::Lv::undef();
    let mut v_port_42 = crate::rt::Lv::undef();
    let mut v_port_43 = crate::rt::Lv::undef();
    let mut v_port_44 = crate::rt::Lv::undef();
    let mut v_port_45 = crate::rt::Lv::undef();
    let mut v_port_46 = crate::rt::Lv::undef();
    let mut v_baseProperties = crate::rt::Lv::undef();
    let mut v_appliedProperties = crate::rt::Lv::undef();
    let mut v_port_48 = crate::rt::Lv::undef();
    let mut v_port_49 = crate::rt::Lv::undef();
    let mut v_port_50 = crate::rt::Lv::undef();
    let mut v_basePatterns = crate::rt::Lv::undef();
    let mut v_appliedPatterns = crate::rt::Lv::undef();
    let mut v_port_52 = crate::rt::Lv::undef();
    let mut v_port_53 = crate::rt::Lv::undef();
    let mut v_t_56 = crate::rt::Lv::undef();
    let mut v_isTuple = crate::rt::Lv::undef();
    let mut v_base = crate::rt::Lv::undef();
    let mut v_t_59 = crate::rt::Lv::undef();
    let mut v_merged = crate::rt::Lv::undef();
    let mut v_port_61 = crate::rt::Lv::undef();
    let mut v_t_64 = crate::rt::Lv::undef();
    let mut v_port_66 = crate::rt::Lv::undef();
    let mut v_port_67 = crate::rt::Lv::undef();
    let mut v_port_68 = crate::rt::Lv::undef();
    let mut v_port_69 = crate::rt::Lv::undef();
    let mut v_t_72 = crate::rt::Lv::undef();
    let mut v_baseAddProps = crate::rt::Lv::undef();
    let mut v_port_76 = crate::rt::Lv::undef();
    let mut v_port_77 = crate::rt::Lv::undef();
    let mut v_port_78 = crate::rt::Lv::undef();
    let mut v_port_80 = crate::rt::Lv::undef();
    let mut v_t_84 = crate::rt::Lv::undef();
    let mut v_port_85 = crate::rt::Lv::undef();
    let mut v_port_86 = crate::rt::Lv::undef();
    let mut v_port_87 = crate::rt::Lv::undef();
    let mut v_baseAnyOf = crate::rt::Lv::undef();
    let mut v_t_90 = crate::rt::Lv::undef();
    let mut v_appliedAnyOf = crate::rt::Lv::undef();
    let mut v_port_91 = crate::rt::Lv::undef();
    let mut v_port_92 = crate::rt::Lv::undef();
    let mut v_port_93 = crate::rt::Lv::undef();
    let mut v_port_94 = crate::rt::Lv::undef();
    let mut v_port_95 = crate::rt::Lv::undef();
    let mut v_port_96 = crate::rt::Lv::undef();
    let mut v_baseOneOf = crate::rt::Lv::undef();
    let mut v_t_99 = crate::rt::Lv::undef();
    let mut v_appliedOneOf = crate::rt::Lv::undef();
    let mut v_port_100 = crate::rt::Lv::undef();
    let mut v_port_101 = crate::rt::Lv::undef();
    let mut v_port_102 = crate::rt::Lv::undef();
    let mut v_port_103 = crate::rt::Lv::undef();
    let mut v_port_104 = crate::rt::Lv::undef();
    let mut v_t_108 = crate::rt::Lv::undef();
    let mut v_t_110 = crate::rt::Lv::undef();
    let mut v_port_112 = crate::rt::Lv::undef();
    let mut v_port_113 = crate::rt::Lv::undef();
    let mut v_port_114 = crate::rt::Lv::undef();
    let mut v_scope_2 = crate::rt::Lv::of(obj(vec![]));
    if (true) {
        if (strict_eq(&v_key, &crate::lit!("required"))) {
            crate::rt::put_v(&mut *v_port_3, adapters::port("immutable.List", &[], "List")?);
            crate::rt::put_v(&mut *v_baseRequired, (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("required"), v_port_3.clone()], "tmpSchema.get")?));
            crate::rt::put_v(&mut *v_appliedRequired, v_value.clone());
            crate::rt::put_v(&mut *v_port_5, adapters::lib_method("immutable.toSet", &[v_baseRequired.clone()], "baseRequired.toSet")?);
            crate::rt::put_v(&mut *v_port_6, adapters::lib_method("immutable.toSet", &[v_appliedRequired.clone()], "appliedRequired.toSet")?);
            crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.toList", &[(adapters::lib_method("immutable.union", &[v_port_5.clone(), v_port_6.clone()], "")?)], "")?);
            crate::rt::put_v(&mut *v_port_9, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("required"), v_port_8.clone()], "tmpSchema.set")?);
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_9.clone()).map(|_| V::Null)?;
        } else if (strict_eq(&v_key, &crate::lit!("enum"))) {
            crate::rt::put_v(&mut *v_baseEnum, (adapters::im_get_slot(&(member_lit(&v_scope_1, "tmpSchema")?), crate::slot!("enum"), &crate::lit!("enum"), "tmpSchema.get")?));
            crate::rt::put_v(&mut *v_appliedEnum, v_value.clone());
            if (truthy(&*v_baseEnum)) {
                crate::rt::put_v(&mut *v_baseSet, (adapters::lib_method("immutable.toSet", &[v_baseEnum.clone()], "baseEnum.toSet")?));
                crate::rt::put_v(&mut *v_appliedSet, (adapters::lib_method("immutable.toSet", &[v_appliedEnum.clone()], "appliedEnum.toSet")?));
                crate::rt::put_v(&mut *v_port_14, adapters::lib_method("immutable.toList", &[(adapters::lib_method("immutable.intersect", &[v_baseSet.clone(), v_appliedSet.clone()], "baseSet.intersect")?)], "")?);
                crate::rt::put_v(&mut *v_port_15, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("enum"), v_port_14.clone()], "tmpSchema.set")?);
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_15.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_port_16, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("enum"), v_appliedEnum.clone()], "tmpSchema.set")?);
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_16.clone()).map(|_| V::Null)?;
            }
        } else if (strict_eq(&v_key, &crate::lit!("type"))) {
            if (truthy(&member_lit(&v_scope_1, "typeConflict")?)) {
            } else {
                crate::rt::put_v(&mut *v_baseType, (adapters::im_get_slot(&(member_lit(&v_scope_1, "tmpSchema")?), crate::slot!("type"), &crate::lit!("type"), "tmpSchema.get")?));
                crate::rt::put_v(&mut *v_appliedType, v_value.clone());
                if (truthy(&(adapters::is_list_of(&*v_baseType)?))) {
                    crate::rt::put_v(&mut *v_t_20, (adapters::lib_method("immutable.toArray", &[v_baseType.clone()], "baseType.toArray")?));
                } else {
                    crate::rt::put_v(&mut *v_t_20, arr(vec![v_baseType.clone()]));
                }
                crate::rt::put_v(&mut *v_baseTypes, (adapters::port("immutable.Set", &[v_t_20.clone()], "Set")?));
                if (truthy(&(adapters::is_list_of(&*v_appliedType)?))) {
                    crate::rt::put_v(&mut *v_t_24, (adapters::lib_method("immutable.toArray", &[v_appliedType.clone()], "appliedType.toArray")?));
                } else {
                    crate::rt::put_v(&mut *v_t_24, arr(vec![v_appliedType.clone()]));
                }
                crate::rt::put_v(&mut *v_appliedTypes, (adapters::port("immutable.Set", &[v_t_24.clone()], "Set")?));
                if (truthy(&(adapters::im_has_slot(&(member_lit(&v_scope_1, "tmpSchema")?), crate::slot!("type"), &crate::lit!("type"), "tmpSchema.has")?))) {
                    *v_baseTypes = (adapters::lib_method("immutable.intersect", &[v_baseTypes.clone(), v_appliedTypes.clone()], "baseTypes.intersect")?);
                } else {
                    crate::rt::put_v(&mut *v_baseTypes, v_appliedTypes.clone());
                }
                if (strict_eq(&(adapters::port("immutable.size", &[v_baseTypes.clone()], "")?), &n(1.0_f64))) {
                    crate::rt::put_v(&mut *v_port_29, adapters::lib_method("immutable.first", &[v_baseTypes.clone()], "baseTypes.first")?);
                    crate::rt::put_v(&mut *v_port_30, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("type"), v_port_29.clone()], "tmpSchema.set")?);
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_30.clone()).map(|_| V::Null)?;
                } else {
                    if (strict_eq(&(adapters::port("immutable.size", &[v_baseTypes.clone()], "")?), &n(0.0_f64))) {
                        let _ = put(&v_scope_1, &crate::lit!("typeConflict"), V::Bool(true)).map(|_| V::Null)?;
                    } else {
                        crate::rt::put_v(&mut *v_port_32, adapters::lib_method("immutable.toList", &[v_baseTypes.clone()], "baseTypes.toList")?);
                        crate::rt::put_v(&mut *v_port_33, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("type"), v_port_32.clone()], "tmpSchema.set")?);
                        let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_33.clone()).map(|_| V::Null)?;
                    }
                }
            }
        } else if truthy(&{ let t = { let t = { let t = V::Bool(strict_eq(&v_key, &crate::lit!("minLength"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("minItems"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("minimum"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("exclusiveMinimum"))) } }) {
            crate::rt::put_v(&mut *v_r_35, p_ValidatorPlugin_findMax(&[], &[(adapters::im_get(&(member_lit(&v_scope_1, "tmpSchema")?), &v_key, "tmpSchema.get")?), v_value.clone()])?);
            crate::rt::put_v(&mut *v_port_36, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_r_35.clone()], "tmpSchema.set")?);
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_36.clone()).map(|_| V::Null)?;
        } else if truthy(&{ let t = { let t = { let t = V::Bool(strict_eq(&v_key, &crate::lit!("maxLength"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("maxItems"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("maximum"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("exclusiveMaximum"))) } }) {
            crate::rt::put_v(&mut *v_r_38, p_ValidatorPlugin_findMin(&[], &[(adapters::im_get(&(member_lit(&v_scope_1, "tmpSchema")?), &v_key, "tmpSchema.get")?), v_value.clone()])?);
            crate::rt::put_v(&mut *v_port_39, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_r_38.clone()], "tmpSchema.set")?);
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_39.clone()).map(|_| V::Null)?;
        } else if (strict_eq(&v_key, &crate::lit!("multipleOf"))) {
            crate::rt::put_v(&mut *v_baseMultipleOf, (adapters::im_get_slot(&(member_lit(&v_scope_1, "tmpSchema")?), crate::slot!("multipleOf"), &crate::lit!("multipleOf"), "tmpSchema.get")?));
            if ((type_is(&*v_baseMultipleOf, "number")) && (type_is(&v_value, "number"))) {
                crate::rt::put_v(&mut *v_r_41, traced("ValidatorPlugin_findLeastCommonMultiple", &[].into_iter().chain(spread(&arr(vec![v_baseMultipleOf.clone(), v_value.clone()]))).collect::<Vec<V>>(), p_ValidatorPlugin_findLeastCommonMultiple)?);
                if (kind_is(&*v_r_41, "error")) {
                    return Ok(v_r_41.clone());
                } else {
                    crate::rt::put_v(&mut *v_port_42, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("multipleOf"), v_r_41.clone()], "tmpSchema.set")?);
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_42.clone()).map(|_| V::Null)?;
                }
            } else {
                crate::rt::put_v(&mut *v_port_43, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("multipleOf"), v_value.clone()], "tmpSchema.set")?);
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_43.clone()).map(|_| V::Null)?;
            }
        } else if (strict_eq(&v_key, &crate::lit!("uniqueItems"))) {
            crate::rt::put_v(&mut *v_port_44, adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("uniqueItems"), V::Bool(false)], "tmpSchema.get")?);
            crate::rt::put_v(&mut *v_port_45, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("uniqueItems"), (if (truthy(&*v_port_44)) { v_port_44.clone() } else { v_value.clone() })], "tmpSchema.set")?);
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_45.clone()).map(|_| V::Null)?;
        } else if (strict_eq(&v_key, &crate::lit!("properties"))) {
            crate::rt::put_v(&mut *v_port_46, adapters::port("immutable.OrderedMap", &[], "OrderedMap")?);
            crate::rt::put_v(&mut *v_baseProperties, (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("properties"), v_port_46.clone()], "tmpSchema.get")?));
            crate::rt::put_v(&mut *v_appliedProperties, v_value.clone());
            let _ = put(&*v_scope_2, &crate::lit!("newProperties"), v_baseProperties.clone()).map(|_| V::Null)?;
            crate::rt::put_v(&mut *v_port_48, adapters::lib_method("immutable.forEach", &[v_appliedProperties.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_68, vec![v_scope_2.clone()], "")], "appliedProperties.forEach")?);
            crate::rt::put_v(&mut *v_port_49, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("properties"), member_lit(&*v_scope_2, "newProperties")?], "tmpSchema.set")?);
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_49.clone()).map(|_| V::Null)?;
        } else if (strict_eq(&v_key, &crate::lit!("patternProperties"))) {
            crate::rt::put_v(&mut *v_port_50, adapters::port("immutable.OrderedMap", &[], "OrderedMap")?);
            crate::rt::put_v(&mut *v_basePatterns, (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("patternProperties"), v_port_50.clone()], "tmpSchema.get")?));
            crate::rt::put_v(&mut *v_appliedPatterns, v_value.clone());
            let _ = put(&*v_scope_2, &crate::lit!("newPatterns"), v_basePatterns.clone()).map(|_| V::Null)?;
            crate::rt::put_v(&mut *v_port_52, adapters::lib_method("immutable.forEach", &[v_appliedPatterns.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_69, vec![v_scope_2.clone()], "")], "appliedPatterns.forEach")?);
            crate::rt::put_v(&mut *v_port_53, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("patternProperties"), member_lit(&*v_scope_2, "newPatterns")?], "tmpSchema.set")?);
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_53.clone()).map(|_| V::Null)?;
        } else if ((strict_eq(&v_key, &crate::lit!("items"))) || (strict_eq(&v_key, &crate::lit!("prefixItems")))) {
            crate::rt::put_v(&mut *v_t_56, (adapters::is_list_of(&v_value)?));
            if (truthy(&*v_t_56)) {
                crate::rt::put_v(&mut *v_t_56, (adapters::lib_method("immutable.every", &[v_value.clone(), declared_value(export_value(p_CommonTypings_isSomeSchema, "isSomeSchema", "CommonTypings_isSomeSchema"), p_CommonTypings_isSomeSchema as ProcFn)], "value.every")?));
            }
            crate::rt::put_v(&mut *v_isTuple, v_t_56.clone());
            crate::rt::put_v(&mut *v_base, (adapters::im_get(&(member_lit(&v_scope_1, "tmpSchema")?), &v_key, "tmpSchema.get")?));
            crate::rt::put_v(&mut *v_t_59, v_isTuple.clone());
            if (truthy(&*v_t_59)) {
                crate::rt::put_v(&mut *v_t_59, (adapters::is_list_of(&*v_base)?));
            }
            if (truthy(&*v_t_59)) {
                crate::rt::put_v(&mut *v_merged, (adapters::lib_method("immutable.map", &[v_base.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_70, vec![v_value.clone()], "")], "base.map")?));
                crate::rt::put_v(&mut *v_port_61, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_merged.clone()], "tmpSchema.set")?);
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_61.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_t_64, (adapters::is_map_of(&v_value)?));
                if (truthy(&*v_t_64)) {
                    crate::rt::put_v(&mut *v_t_64, (adapters::is_map_of(&*v_base)?));
                }
                if (truthy(&*v_t_64)) {
                    crate::rt::put_v(&mut *v_port_66, adapters::port("immutable.OrderedMap", &[obj_lit(vec![("allOf", (adapters::port("immutable.List", &[arr(vec![v_base.clone(), v_value.clone()])], "List")?))])], "OrderedMap")?);
                    crate::rt::put_v(&mut *v_port_67, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_port_66.clone()], "tmpSchema.set")?);
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_67.clone()).map(|_| V::Null)?;
                } else {
                    crate::rt::put_v(&mut *v_port_68, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_value.clone()], "tmpSchema.set")?);
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_68.clone()).map(|_| V::Null)?;
                }
            }
        } else if (strict_eq(&v_key, &crate::lit!("additionalProperties"))) {
            if (strict_eq(&v_value, &V::Bool(false))) {
                crate::rt::put_v(&mut *v_port_69, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("additionalProperties"), V::Bool(false)], "tmpSchema.set")?);
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_69.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_t_72, (adapters::is_map_of(&v_value)?));
                if (truthy(&*v_t_72)) {
                    crate::rt::put_v(&mut *v_t_72, V::Bool(!strict_eq(&(adapters::im_get_slot(&(member_lit(&v_scope_1, "tmpSchema")?), crate::slot!("additionalProperties"), &crate::lit!("additionalProperties"), "tmpSchema.get")?), &V::Bool(false))));
                }
                if (truthy(&*v_t_72)) {
                    crate::rt::put_v(&mut *v_baseAddProps, (adapters::im_get_slot(&(member_lit(&v_scope_1, "tmpSchema")?), crate::slot!("additionalProperties"), &crate::lit!("additionalProperties"), "tmpSchema.get")?));
                    if (truthy(&(adapters::is_map_of(&*v_baseAddProps)?))) {
                        crate::rt::put_v(&mut *v_port_76, adapters::port("immutable.OrderedMap", &[obj_lit(vec![("allOf", (adapters::port("immutable.List", &[arr(vec![v_baseAddProps.clone(), v_value.clone()])], "List")?))])], "OrderedMap")?);
                        crate::rt::put_v(&mut *v_port_77, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("additionalProperties"), v_port_76.clone()], "tmpSchema.set")?);
                        let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_77.clone()).map(|_| V::Null)?;
                    } else {
                        crate::rt::put_v(&mut *v_port_78, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("additionalProperties"), v_value.clone()], "tmpSchema.set")?);
                        let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_78.clone()).map(|_| V::Null)?;
                    }
                } else {
                    if !(truthy(&(adapters::im_has_slot(&(member_lit(&v_scope_1, "tmpSchema")?), crate::slot!("additionalProperties"), &crate::lit!("additionalProperties"), "tmpSchema.has")?))) {
                        crate::rt::put_v(&mut *v_port_80, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("additionalProperties"), v_value.clone()], "tmpSchema.set")?);
                        let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_80.clone()).map(|_| V::Null)?;
                    }
                }
            }
        } else if (strict_eq(&v_key, &crate::lit!("const"))) {
            crate::rt::put_v(&mut *v_t_84, (adapters::im_has_slot(&(member_lit(&v_scope_1, "tmpSchema")?), crate::slot!("const"), &crate::lit!("const"), "tmpSchema.has")?));
            if (truthy(&*v_t_84)) {
                crate::rt::put_v(&mut *v_t_84, not(&V::Bool(truthy(&(adapters::port("immutable.is", &[(adapters::im_get_slot(&(member_lit(&v_scope_1, "tmpSchema")?), crate::slot!("const"), &crate::lit!("const"), "tmpSchema.get")?), v_value.clone()], "is")?)))));
            }
            if (truthy(&*v_t_84)) {
                crate::rt::put_v(&mut *v_port_85, adapters::lib_method("immutable.update", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("allOf"), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_71, vec![v_value.clone()], "")], "tmpSchema.update")?);
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_85.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_port_86, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("const"), v_value.clone()], "tmpSchema.set")?);
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_86.clone()).map(|_| V::Null)?;
            }
        } else if truthy(&{ let t = { let t = { let t = { let t = { let t = { let t = { let t = V::Bool(strict_eq(&v_key, &crate::lit!("allOf"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("not"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("if"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("then"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("else"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("dependentSchemas"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("$defs"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("definitions"))) } }) {
        } else if (strict_eq(&v_key, &crate::lit!("anyOf"))) {
            crate::rt::put_v(&mut *v_port_87, adapters::port("immutable.List", &[], "List")?);
            crate::rt::put_v(&mut *v_baseAnyOf, (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("anyOf"), v_port_87.clone()], "tmpSchema.get")?));
            if (strict_eq(&v_key, &crate::lit!("anyOf"))) {
                crate::rt::put_v(&mut *v_t_90, v_value.clone());
            } else {
                crate::rt::put_v(&mut *v_t_90, (adapters::port("immutable.List", &[], "List")?));
            }
            crate::rt::put_v(&mut *v_appliedAnyOf, v_t_90.clone());
            if truthy(&compare("gt", &member_lit(&*v_appliedAnyOf, "size")?, &n(0.0_f64))?) {
                if truthy(&compare("gt", &member_lit(&*v_baseAnyOf, "size")?, &n(0.0_f64))?) {
                    crate::rt::put_v(&mut *v_port_91, adapters::port("immutable.OrderedMap", &[obj_lit(vec![("anyOf", v_baseAnyOf.clone())])], "OrderedMap")?);
                    crate::rt::put_v(&mut *v_port_92, adapters::port("immutable.OrderedMap", &[obj_lit(vec![("anyOf", v_appliedAnyOf.clone())])], "OrderedMap")?);
                    crate::rt::put_v(&mut *v_port_93, adapters::port("immutable.List", &[arr(vec![v_port_91.clone(), v_port_92.clone()])], "List")?);
                    crate::rt::put_v(&mut *v_port_94, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("anyOf"), v_port_93.clone()], "tmpSchema.set")?);
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_94.clone()).map(|_| V::Null)?;
                } else {
                    crate::rt::put_v(&mut *v_port_95, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("anyOf"), v_appliedAnyOf.clone()], "tmpSchema.set")?);
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_95.clone()).map(|_| V::Null)?;
                }
            }
        } else if (strict_eq(&v_key, &crate::lit!("oneOf"))) {
            crate::rt::put_v(&mut *v_port_96, adapters::port("immutable.List", &[], "List")?);
            crate::rt::put_v(&mut *v_baseOneOf, (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("oneOf"), v_port_96.clone()], "tmpSchema.get")?));
            if (strict_eq(&v_key, &crate::lit!("oneOf"))) {
                crate::rt::put_v(&mut *v_t_99, v_value.clone());
            } else {
                crate::rt::put_v(&mut *v_t_99, (adapters::port("immutable.List", &[], "List")?));
            }
            crate::rt::put_v(&mut *v_appliedOneOf, v_t_99.clone());
            if truthy(&compare("gt", &member_lit(&*v_appliedOneOf, "size")?, &n(0.0_f64))?) {
                if truthy(&compare("gt", &member_lit(&*v_baseOneOf, "size")?, &n(0.0_f64))?) {
                    crate::rt::put_v(&mut *v_port_100, adapters::port("immutable.OrderedMap", &[obj_lit(vec![("oneOf", v_baseOneOf.clone())])], "OrderedMap")?);
                    crate::rt::put_v(&mut *v_port_101, adapters::port("immutable.OrderedMap", &[obj_lit(vec![("oneOf", v_appliedOneOf.clone())])], "OrderedMap")?);
                    crate::rt::put_v(&mut *v_port_102, adapters::port("immutable.List", &[arr(vec![v_port_100.clone(), v_port_101.clone()])], "List")?);
                    crate::rt::put_v(&mut *v_port_103, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("oneOf"), v_port_102.clone()], "tmpSchema.set")?);
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_103.clone()).map(|_| V::Null)?;
                } else {
                    crate::rt::put_v(&mut *v_port_104, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("oneOf"), v_appliedOneOf.clone()], "tmpSchema.set")?);
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_104.clone()).map(|_| V::Null)?;
                }
            }
        } else if (strict_eq(&v_key, &crate::lit!("$ref"))) {
        } else {
            crate::rt::put_v(&mut *v_t_108, (adapters::im_has(&(member_lit(&v_scope_1, "tmpSchema")?), &v_key, "tmpSchema.has")?));
            if (truthy(&*v_t_108)) {
                crate::rt::put_v(&mut *v_t_108, (adapters::is_map_of(&((adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone()], "tmpSchema.get")?)))?));
            }
            crate::rt::put_v(&mut *v_t_110, v_t_108.clone());
            if (truthy(&*v_t_110)) {
                crate::rt::put_v(&mut *v_t_110, (adapters::is_map_of(&v_value)?));
            }
            if (truthy(&*v_t_110)) {
                crate::rt::put_v(&mut *v_port_112, adapters::lib_method("immutable.mergeDeep", &[(adapters::im_get(&(member_lit(&v_scope_1, "tmpSchema")?), &v_key, "tmpSchema.get")?), v_value.clone()], "")?);
                crate::rt::put_v(&mut *v_port_113, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_port_112.clone()], "tmpSchema.set")?);
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_113.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_port_114, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_value.clone()], "tmpSchema.set")?);
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_114.clone()).map(|_| V::Null)?;
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ValidatorPlugin_mergeSchemas_lambda_26 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:106#ValidatorPlugin_mergeSchemas_lambda_26
pub fn p_ValidatorPlugin_mergeSchemas_lambda_26(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_value: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_1) };
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_baseRequired = crate::rt::Lv::undef();
    let mut v_appliedRequired = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_baseEnum = crate::rt::Lv::undef();
    let mut v_appliedEnum = crate::rt::Lv::undef();
    let mut v_baseSet = crate::rt::Lv::undef();
    let mut v_appliedSet = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_port_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_baseType = crate::rt::Lv::undef();
    let mut v_appliedType = crate::rt::Lv::undef();
    let mut v_t_20 = crate::rt::Lv::undef();
    let mut v_baseTypes = crate::rt::Lv::undef();
    let mut v_t_24 = crate::rt::Lv::undef();
    let mut v_appliedTypes = crate::rt::Lv::undef();
    let mut v_port_29 = crate::rt::Lv::undef();
    let mut v_port_30 = crate::rt::Lv::undef();
    let mut v_port_32 = crate::rt::Lv::undef();
    let mut v_port_33 = crate::rt::Lv::undef();
    let mut v_r_35 = crate::rt::Lv::undef();
    let mut v_port_36 = crate::rt::Lv::undef();
    let mut v_r_38 = crate::rt::Lv::undef();
    let mut v_port_39 = crate::rt::Lv::undef();
    let mut v_baseMultipleOf = crate::rt::Lv::undef();
    let mut v_r_41 = crate::rt::Lv::undef();
    let mut v_port_42 = crate::rt::Lv::undef();
    let mut v_port_43 = crate::rt::Lv::undef();
    let mut v_port_44 = crate::rt::Lv::undef();
    let mut v_port_45 = crate::rt::Lv::undef();
    let mut v_port_46 = crate::rt::Lv::undef();
    let mut v_baseProperties = crate::rt::Lv::undef();
    let mut v_appliedProperties = crate::rt::Lv::undef();
    let mut v_port_48 = crate::rt::Lv::undef();
    let mut v_port_49 = crate::rt::Lv::undef();
    let mut v_port_50 = crate::rt::Lv::undef();
    let mut v_basePatterns = crate::rt::Lv::undef();
    let mut v_appliedPatterns = crate::rt::Lv::undef();
    let mut v_port_52 = crate::rt::Lv::undef();
    let mut v_port_53 = crate::rt::Lv::undef();
    let mut v_t_56 = crate::rt::Lv::undef();
    let mut v_isTuple = crate::rt::Lv::undef();
    let mut v_base = crate::rt::Lv::undef();
    let mut v_t_59 = crate::rt::Lv::undef();
    let mut v_merged = crate::rt::Lv::undef();
    let mut v_port_61 = crate::rt::Lv::undef();
    let mut v_t_64 = crate::rt::Lv::undef();
    let mut v_port_66 = crate::rt::Lv::undef();
    let mut v_port_67 = crate::rt::Lv::undef();
    let mut v_port_68 = crate::rt::Lv::undef();
    let mut v_port_69 = crate::rt::Lv::undef();
    let mut v_t_72 = crate::rt::Lv::undef();
    let mut v_baseAddProps = crate::rt::Lv::undef();
    let mut v_port_76 = crate::rt::Lv::undef();
    let mut v_port_77 = crate::rt::Lv::undef();
    let mut v_port_78 = crate::rt::Lv::undef();
    let mut v_port_80 = crate::rt::Lv::undef();
    let mut v_t_84 = crate::rt::Lv::undef();
    let mut v_port_85 = crate::rt::Lv::undef();
    let mut v_port_86 = crate::rt::Lv::undef();
    let mut v_port_87 = crate::rt::Lv::undef();
    let mut v_baseAnyOf = crate::rt::Lv::undef();
    let mut v_t_90 = crate::rt::Lv::undef();
    let mut v_appliedAnyOf = crate::rt::Lv::undef();
    let mut v_port_91 = crate::rt::Lv::undef();
    let mut v_port_92 = crate::rt::Lv::undef();
    let mut v_port_93 = crate::rt::Lv::undef();
    let mut v_port_94 = crate::rt::Lv::undef();
    let mut v_port_95 = crate::rt::Lv::undef();
    let mut v_port_96 = crate::rt::Lv::undef();
    let mut v_baseOneOf = crate::rt::Lv::undef();
    let mut v_t_99 = crate::rt::Lv::undef();
    let mut v_appliedOneOf = crate::rt::Lv::undef();
    let mut v_port_100 = crate::rt::Lv::undef();
    let mut v_port_101 = crate::rt::Lv::undef();
    let mut v_port_102 = crate::rt::Lv::undef();
    let mut v_port_103 = crate::rt::Lv::undef();
    let mut v_port_104 = crate::rt::Lv::undef();
    let mut v_t_108 = crate::rt::Lv::undef();
    let mut v_t_110 = crate::rt::Lv::undef();
    let mut v_port_112 = crate::rt::Lv::undef();
    let mut v_port_113 = crate::rt::Lv::undef();
    let mut v_port_114 = crate::rt::Lv::undef();
    let mut v_scope_2 = crate::rt::Lv::of(obj(vec![]));
    if (true) {
        if (strict_eq(&v_key, &crate::lit!("required"))) {
            crate::rt::put_v(&mut *v_port_3, adapters::port("immutable.List", &[], "List")?);
            crate::rt::put_v(&mut *v_baseRequired, (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("required"), v_port_3.clone()], "tmpSchema.get")?));
            crate::rt::put_v(&mut *v_appliedRequired, v_value.clone());
            crate::rt::put_v(&mut *v_port_5, adapters::lib_method("immutable.toSet", &[v_baseRequired.clone()], "baseRequired.toSet")?);
            crate::rt::put_v(&mut *v_port_6, adapters::lib_method("immutable.toSet", &[v_appliedRequired.clone()], "appliedRequired.toSet")?);
            crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.toList", &[(adapters::lib_method("immutable.union", &[v_port_5.clone(), v_port_6.clone()], "")?)], "")?);
            crate::rt::put_v(&mut *v_port_9, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("required"), v_port_8.clone()], "tmpSchema.set")?);
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_9.clone()).map(|_| V::Null)?;
        } else if (strict_eq(&v_key, &crate::lit!("enum"))) {
            crate::rt::put_v(&mut *v_baseEnum, (adapters::im_get_slot(&(member_lit(&v_scope_1, "tmpSchema")?), crate::slot!("enum"), &crate::lit!("enum"), "tmpSchema.get")?));
            crate::rt::put_v(&mut *v_appliedEnum, v_value.clone());
            if (truthy(&*v_baseEnum)) {
                crate::rt::put_v(&mut *v_baseSet, (adapters::lib_method("immutable.toSet", &[v_baseEnum.clone()], "baseEnum.toSet")?));
                crate::rt::put_v(&mut *v_appliedSet, (adapters::lib_method("immutable.toSet", &[v_appliedEnum.clone()], "appliedEnum.toSet")?));
                crate::rt::put_v(&mut *v_port_14, adapters::lib_method("immutable.toList", &[(adapters::lib_method("immutable.intersect", &[v_baseSet.clone(), v_appliedSet.clone()], "baseSet.intersect")?)], "")?);
                crate::rt::put_v(&mut *v_port_15, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("enum"), v_port_14.clone()], "tmpSchema.set")?);
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_15.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_port_16, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("enum"), v_appliedEnum.clone()], "tmpSchema.set")?);
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_16.clone()).map(|_| V::Null)?;
            }
        } else if (strict_eq(&v_key, &crate::lit!("type"))) {
            if (truthy(&member_lit(&v_scope_1, "typeConflict")?)) {
            } else {
                crate::rt::put_v(&mut *v_baseType, (adapters::im_get_slot(&(member_lit(&v_scope_1, "tmpSchema")?), crate::slot!("type"), &crate::lit!("type"), "tmpSchema.get")?));
                crate::rt::put_v(&mut *v_appliedType, v_value.clone());
                if (truthy(&(adapters::is_list_of(&*v_baseType)?))) {
                    crate::rt::put_v(&mut *v_t_20, (adapters::lib_method("immutable.toArray", &[v_baseType.clone()], "baseType.toArray")?));
                } else {
                    crate::rt::put_v(&mut *v_t_20, arr(vec![v_baseType.clone()]));
                }
                crate::rt::put_v(&mut *v_baseTypes, (adapters::port("immutable.Set", &[v_t_20.clone()], "Set")?));
                if (truthy(&(adapters::is_list_of(&*v_appliedType)?))) {
                    crate::rt::put_v(&mut *v_t_24, (adapters::lib_method("immutable.toArray", &[v_appliedType.clone()], "appliedType.toArray")?));
                } else {
                    crate::rt::put_v(&mut *v_t_24, arr(vec![v_appliedType.clone()]));
                }
                crate::rt::put_v(&mut *v_appliedTypes, (adapters::port("immutable.Set", &[v_t_24.clone()], "Set")?));
                if (truthy(&(adapters::im_has_slot(&(member_lit(&v_scope_1, "tmpSchema")?), crate::slot!("type"), &crate::lit!("type"), "tmpSchema.has")?))) {
                    *v_baseTypes = (adapters::lib_method("immutable.intersect", &[v_baseTypes.clone(), v_appliedTypes.clone()], "baseTypes.intersect")?);
                } else {
                    crate::rt::put_v(&mut *v_baseTypes, v_appliedTypes.clone());
                }
                if (strict_eq(&(adapters::port("immutable.size", &[v_baseTypes.clone()], "")?), &n(1.0_f64))) {
                    crate::rt::put_v(&mut *v_port_29, adapters::lib_method("immutable.first", &[v_baseTypes.clone()], "baseTypes.first")?);
                    crate::rt::put_v(&mut *v_port_30, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("type"), v_port_29.clone()], "tmpSchema.set")?);
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_30.clone()).map(|_| V::Null)?;
                } else {
                    if (strict_eq(&(adapters::port("immutable.size", &[v_baseTypes.clone()], "")?), &n(0.0_f64))) {
                        let _ = put(&v_scope_1, &crate::lit!("typeConflict"), V::Bool(true)).map(|_| V::Null)?;
                    } else {
                        crate::rt::put_v(&mut *v_port_32, adapters::lib_method("immutable.toList", &[v_baseTypes.clone()], "baseTypes.toList")?);
                        crate::rt::put_v(&mut *v_port_33, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("type"), v_port_32.clone()], "tmpSchema.set")?);
                        let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_33.clone()).map(|_| V::Null)?;
                    }
                }
            }
        } else if truthy(&{ let t = { let t = { let t = V::Bool(strict_eq(&v_key, &crate::lit!("minLength"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("minItems"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("minimum"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("exclusiveMinimum"))) } }) {
            crate::rt::put_v(&mut *v_r_35, p_ValidatorPlugin_findMax(&[], &[(adapters::im_get(&(member_lit(&v_scope_1, "tmpSchema")?), &v_key, "tmpSchema.get")?), v_value.clone()])?);
            crate::rt::put_v(&mut *v_port_36, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_r_35.clone()], "tmpSchema.set")?);
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_36.clone()).map(|_| V::Null)?;
        } else if truthy(&{ let t = { let t = { let t = V::Bool(strict_eq(&v_key, &crate::lit!("maxLength"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("maxItems"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("maximum"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("exclusiveMaximum"))) } }) {
            crate::rt::put_v(&mut *v_r_38, p_ValidatorPlugin_findMin(&[], &[(adapters::im_get(&(member_lit(&v_scope_1, "tmpSchema")?), &v_key, "tmpSchema.get")?), v_value.clone()])?);
            crate::rt::put_v(&mut *v_port_39, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_r_38.clone()], "tmpSchema.set")?);
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_39.clone()).map(|_| V::Null)?;
        } else if (strict_eq(&v_key, &crate::lit!("multipleOf"))) {
            crate::rt::put_v(&mut *v_baseMultipleOf, (adapters::im_get_slot(&(member_lit(&v_scope_1, "tmpSchema")?), crate::slot!("multipleOf"), &crate::lit!("multipleOf"), "tmpSchema.get")?));
            if ((type_is(&*v_baseMultipleOf, "number")) && (type_is(&v_value, "number"))) {
                crate::rt::put_v(&mut *v_r_41, traced("ValidatorPlugin_findLeastCommonMultiple", &[].into_iter().chain(spread(&arr(vec![v_baseMultipleOf.clone(), v_value.clone()]))).collect::<Vec<V>>(), p_ValidatorPlugin_findLeastCommonMultiple)?);
                if (kind_is(&*v_r_41, "error")) {
                    return Ok(v_r_41.clone());
                } else {
                    crate::rt::put_v(&mut *v_port_42, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("multipleOf"), v_r_41.clone()], "tmpSchema.set")?);
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_42.clone()).map(|_| V::Null)?;
                }
            } else {
                crate::rt::put_v(&mut *v_port_43, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("multipleOf"), v_value.clone()], "tmpSchema.set")?);
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_43.clone()).map(|_| V::Null)?;
            }
        } else if (strict_eq(&v_key, &crate::lit!("uniqueItems"))) {
            crate::rt::put_v(&mut *v_port_44, adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("uniqueItems"), V::Bool(false)], "tmpSchema.get")?);
            crate::rt::put_v(&mut *v_port_45, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("uniqueItems"), (if (truthy(&*v_port_44)) { v_port_44.clone() } else { v_value.clone() })], "tmpSchema.set")?);
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_45.clone()).map(|_| V::Null)?;
        } else if (strict_eq(&v_key, &crate::lit!("properties"))) {
            crate::rt::put_v(&mut *v_port_46, adapters::port("immutable.OrderedMap", &[], "OrderedMap")?);
            crate::rt::put_v(&mut *v_baseProperties, (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("properties"), v_port_46.clone()], "tmpSchema.get")?));
            crate::rt::put_v(&mut *v_appliedProperties, v_value.clone());
            let _ = put(&*v_scope_2, &crate::lit!("newProperties"), v_baseProperties.clone()).map(|_| V::Null)?;
            crate::rt::put_v(&mut *v_port_48, adapters::lib_method("immutable.forEach", &[v_appliedProperties.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_68, vec![v_scope_2.clone()], "")], "appliedProperties.forEach")?);
            crate::rt::put_v(&mut *v_port_49, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("properties"), member_lit(&*v_scope_2, "newProperties")?], "tmpSchema.set")?);
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_49.clone()).map(|_| V::Null)?;
        } else if (strict_eq(&v_key, &crate::lit!("patternProperties"))) {
            crate::rt::put_v(&mut *v_port_50, adapters::port("immutable.OrderedMap", &[], "OrderedMap")?);
            crate::rt::put_v(&mut *v_basePatterns, (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("patternProperties"), v_port_50.clone()], "tmpSchema.get")?));
            crate::rt::put_v(&mut *v_appliedPatterns, v_value.clone());
            let _ = put(&*v_scope_2, &crate::lit!("newPatterns"), v_basePatterns.clone()).map(|_| V::Null)?;
            crate::rt::put_v(&mut *v_port_52, adapters::lib_method("immutable.forEach", &[v_appliedPatterns.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_69, vec![v_scope_2.clone()], "")], "appliedPatterns.forEach")?);
            crate::rt::put_v(&mut *v_port_53, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("patternProperties"), member_lit(&*v_scope_2, "newPatterns")?], "tmpSchema.set")?);
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_53.clone()).map(|_| V::Null)?;
        } else if ((strict_eq(&v_key, &crate::lit!("items"))) || (strict_eq(&v_key, &crate::lit!("prefixItems")))) {
            crate::rt::put_v(&mut *v_t_56, (adapters::is_list_of(&v_value)?));
            if (truthy(&*v_t_56)) {
                crate::rt::put_v(&mut *v_t_56, (adapters::lib_method("immutable.every", &[v_value.clone(), declared_value(export_value(p_CommonTypings_isSomeSchema, "isSomeSchema", "CommonTypings_isSomeSchema"), p_CommonTypings_isSomeSchema as ProcFn)], "value.every")?));
            }
            crate::rt::put_v(&mut *v_isTuple, v_t_56.clone());
            crate::rt::put_v(&mut *v_base, (adapters::im_get(&(member_lit(&v_scope_1, "tmpSchema")?), &v_key, "tmpSchema.get")?));
            crate::rt::put_v(&mut *v_t_59, v_isTuple.clone());
            if (truthy(&*v_t_59)) {
                crate::rt::put_v(&mut *v_t_59, (adapters::is_list_of(&*v_base)?));
            }
            if (truthy(&*v_t_59)) {
                crate::rt::put_v(&mut *v_merged, (adapters::lib_method("immutable.map", &[v_base.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_70, vec![v_value.clone()], "")], "base.map")?));
                crate::rt::put_v(&mut *v_port_61, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_merged.clone()], "tmpSchema.set")?);
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_61.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_t_64, (adapters::is_map_of(&v_value)?));
                if (truthy(&*v_t_64)) {
                    crate::rt::put_v(&mut *v_t_64, (adapters::is_map_of(&*v_base)?));
                }
                if (truthy(&*v_t_64)) {
                    crate::rt::put_v(&mut *v_port_66, adapters::port("immutable.OrderedMap", &[obj_lit(vec![("allOf", (adapters::port("immutable.List", &[arr(vec![v_base.clone(), v_value.clone()])], "List")?))])], "OrderedMap")?);
                    crate::rt::put_v(&mut *v_port_67, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_port_66.clone()], "tmpSchema.set")?);
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_67.clone()).map(|_| V::Null)?;
                } else {
                    crate::rt::put_v(&mut *v_port_68, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_value.clone()], "tmpSchema.set")?);
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_68.clone()).map(|_| V::Null)?;
                }
            }
        } else if (strict_eq(&v_key, &crate::lit!("additionalProperties"))) {
            if (strict_eq(&v_value, &V::Bool(false))) {
                crate::rt::put_v(&mut *v_port_69, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("additionalProperties"), V::Bool(false)], "tmpSchema.set")?);
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_69.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_t_72, (adapters::is_map_of(&v_value)?));
                if (truthy(&*v_t_72)) {
                    crate::rt::put_v(&mut *v_t_72, V::Bool(!strict_eq(&(adapters::im_get_slot(&(member_lit(&v_scope_1, "tmpSchema")?), crate::slot!("additionalProperties"), &crate::lit!("additionalProperties"), "tmpSchema.get")?), &V::Bool(false))));
                }
                if (truthy(&*v_t_72)) {
                    crate::rt::put_v(&mut *v_baseAddProps, (adapters::im_get_slot(&(member_lit(&v_scope_1, "tmpSchema")?), crate::slot!("additionalProperties"), &crate::lit!("additionalProperties"), "tmpSchema.get")?));
                    if (truthy(&(adapters::is_map_of(&*v_baseAddProps)?))) {
                        crate::rt::put_v(&mut *v_port_76, adapters::port("immutable.OrderedMap", &[obj_lit(vec![("allOf", (adapters::port("immutable.List", &[arr(vec![v_baseAddProps.clone(), v_value.clone()])], "List")?))])], "OrderedMap")?);
                        crate::rt::put_v(&mut *v_port_77, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("additionalProperties"), v_port_76.clone()], "tmpSchema.set")?);
                        let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_77.clone()).map(|_| V::Null)?;
                    } else {
                        crate::rt::put_v(&mut *v_port_78, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("additionalProperties"), v_value.clone()], "tmpSchema.set")?);
                        let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_78.clone()).map(|_| V::Null)?;
                    }
                } else {
                    if !(truthy(&(adapters::im_has_slot(&(member_lit(&v_scope_1, "tmpSchema")?), crate::slot!("additionalProperties"), &crate::lit!("additionalProperties"), "tmpSchema.has")?))) {
                        crate::rt::put_v(&mut *v_port_80, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("additionalProperties"), v_value.clone()], "tmpSchema.set")?);
                        let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_80.clone()).map(|_| V::Null)?;
                    }
                }
            }
        } else if (strict_eq(&v_key, &crate::lit!("const"))) {
            crate::rt::put_v(&mut *v_t_84, (adapters::im_has_slot(&(member_lit(&v_scope_1, "tmpSchema")?), crate::slot!("const"), &crate::lit!("const"), "tmpSchema.has")?));
            if (truthy(&*v_t_84)) {
                crate::rt::put_v(&mut *v_t_84, not(&V::Bool(truthy(&(adapters::port("immutable.is", &[(adapters::im_get_slot(&(member_lit(&v_scope_1, "tmpSchema")?), crate::slot!("const"), &crate::lit!("const"), "tmpSchema.get")?), v_value.clone()], "is")?)))));
            }
            if (truthy(&*v_t_84)) {
                crate::rt::put_v(&mut *v_port_85, adapters::lib_method("immutable.update", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("allOf"), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_71, vec![v_value.clone()], "")], "tmpSchema.update")?);
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_85.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_port_86, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("const"), v_value.clone()], "tmpSchema.set")?);
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_86.clone()).map(|_| V::Null)?;
            }
        } else if truthy(&{ let t = { let t = { let t = { let t = { let t = { let t = { let t = V::Bool(strict_eq(&v_key, &crate::lit!("allOf"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("not"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("if"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("then"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("else"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("dependentSchemas"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("$defs"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("definitions"))) } }) {
        } else if (strict_eq(&v_key, &crate::lit!("anyOf"))) {
            crate::rt::put_v(&mut *v_port_87, adapters::port("immutable.List", &[], "List")?);
            crate::rt::put_v(&mut *v_baseAnyOf, (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("anyOf"), v_port_87.clone()], "tmpSchema.get")?));
            if (strict_eq(&v_key, &crate::lit!("anyOf"))) {
                crate::rt::put_v(&mut *v_t_90, v_value.clone());
            } else {
                crate::rt::put_v(&mut *v_t_90, (adapters::port("immutable.List", &[], "List")?));
            }
            crate::rt::put_v(&mut *v_appliedAnyOf, v_t_90.clone());
            if truthy(&compare("gt", &member_lit(&*v_appliedAnyOf, "size")?, &n(0.0_f64))?) {
                if truthy(&compare("gt", &member_lit(&*v_baseAnyOf, "size")?, &n(0.0_f64))?) {
                    crate::rt::put_v(&mut *v_port_91, adapters::port("immutable.OrderedMap", &[obj_lit(vec![("anyOf", v_baseAnyOf.clone())])], "OrderedMap")?);
                    crate::rt::put_v(&mut *v_port_92, adapters::port("immutable.OrderedMap", &[obj_lit(vec![("anyOf", v_appliedAnyOf.clone())])], "OrderedMap")?);
                    crate::rt::put_v(&mut *v_port_93, adapters::port("immutable.List", &[arr(vec![v_port_91.clone(), v_port_92.clone()])], "List")?);
                    crate::rt::put_v(&mut *v_port_94, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("anyOf"), v_port_93.clone()], "tmpSchema.set")?);
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_94.clone()).map(|_| V::Null)?;
                } else {
                    crate::rt::put_v(&mut *v_port_95, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("anyOf"), v_appliedAnyOf.clone()], "tmpSchema.set")?);
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_95.clone()).map(|_| V::Null)?;
                }
            }
        } else if (strict_eq(&v_key, &crate::lit!("oneOf"))) {
            crate::rt::put_v(&mut *v_port_96, adapters::port("immutable.List", &[], "List")?);
            crate::rt::put_v(&mut *v_baseOneOf, (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("oneOf"), v_port_96.clone()], "tmpSchema.get")?));
            if (strict_eq(&v_key, &crate::lit!("oneOf"))) {
                crate::rt::put_v(&mut *v_t_99, v_value.clone());
            } else {
                crate::rt::put_v(&mut *v_t_99, (adapters::port("immutable.List", &[], "List")?));
            }
            crate::rt::put_v(&mut *v_appliedOneOf, v_t_99.clone());
            if truthy(&compare("gt", &member_lit(&*v_appliedOneOf, "size")?, &n(0.0_f64))?) {
                if truthy(&compare("gt", &member_lit(&*v_baseOneOf, "size")?, &n(0.0_f64))?) {
                    crate::rt::put_v(&mut *v_port_100, adapters::port("immutable.OrderedMap", &[obj_lit(vec![("oneOf", v_baseOneOf.clone())])], "OrderedMap")?);
                    crate::rt::put_v(&mut *v_port_101, adapters::port("immutable.OrderedMap", &[obj_lit(vec![("oneOf", v_appliedOneOf.clone())])], "OrderedMap")?);
                    crate::rt::put_v(&mut *v_port_102, adapters::port("immutable.List", &[arr(vec![v_port_100.clone(), v_port_101.clone()])], "List")?);
                    crate::rt::put_v(&mut *v_port_103, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("oneOf"), v_port_102.clone()], "tmpSchema.set")?);
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_103.clone()).map(|_| V::Null)?;
                } else {
                    crate::rt::put_v(&mut *v_port_104, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("oneOf"), v_appliedOneOf.clone()], "tmpSchema.set")?);
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_104.clone()).map(|_| V::Null)?;
                }
            }
        } else if (strict_eq(&v_key, &crate::lit!("$ref"))) {
        } else {
            crate::rt::put_v(&mut *v_t_108, (adapters::im_has(&(member_lit(&v_scope_1, "tmpSchema")?), &v_key, "tmpSchema.has")?));
            if (truthy(&*v_t_108)) {
                crate::rt::put_v(&mut *v_t_108, (adapters::is_map_of(&((adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone()], "tmpSchema.get")?)))?));
            }
            crate::rt::put_v(&mut *v_t_110, v_t_108.clone());
            if (truthy(&*v_t_110)) {
                crate::rt::put_v(&mut *v_t_110, (adapters::is_map_of(&v_value)?));
            }
            if (truthy(&*v_t_110)) {
                crate::rt::put_v(&mut *v_port_112, adapters::lib_method("immutable.mergeDeep", &[(adapters::im_get(&(member_lit(&v_scope_1, "tmpSchema")?), &v_key, "tmpSchema.get")?), v_value.clone()], "")?);
                crate::rt::put_v(&mut *v_port_113, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_port_112.clone()], "tmpSchema.set")?);
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_113.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_port_114, adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_value.clone()], "tmpSchema.set")?);
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_114.clone()).map(|_| V::Null)?;
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ValidatorPlugin_validatorPlugin_value_lambda_27 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ValidatorPlugin_validatorPlugin_value_lambda_27(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ValidatorPlugin_validatorPlugin_value_lambda_27(bound, a_0)); }
    let v_props: &V = a_0;
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_ownKey = crate::rt::Lv::undef();
    let mut v_opt_5 = crate::rt::Lv::undef();
    let mut v_result = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_applicableSchema = crate::rt::Lv::undef();
    let mut v_errors = crate::rt::Lv::undef();
    if !(truthy(&member_lit(v_props, "validate")?)) {
        return Ok(obj(vec![]));
    } else {
        if ((strict_eq(&member_lit(v_props, "storeKeys")?, &V::Null)) || matches!(member_lit(v_props, "storeKeys")?, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_2, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_2, (adapters::lib_method("immutable.last", &[member_lit(v_props, "storeKeys")?], "props.storeKeys?.last")?));
        }
        crate::rt::put_v(&mut *v_ownKey, v_opt_2.clone());
        if ((strict_eq(&member_lit(v_props, "storeKeys")?, &V::Null)) || matches!(member_lit(v_props, "storeKeys")?, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_5, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_5, (adapters::lib_method("immutable.toArray", &[member_lit(v_props, "storeKeys")?], "props.storeKeys?.toArray")?));
        }
        crate::rt::put_v(&mut *v_result, (method_call(v_props, &crate::lit!("validate"), &[member_lit(v_props, "schema")?, member_lit(v_props, "value")?, obj_lit(vec![("instanceLocation", (if (truthy(&*v_opt_5)) { v_opt_5.clone() } else { arr(vec![]) })), ("keywordLocation", arr(vec![])), ("instanceKey", v_ownKey.clone()), ("parentSchema", member_lit(v_props, "parentSchema")?), ("resource", member_lit(v_props, "resource")?)])], false, false, "props.validate")?));
        crate::rt::put_v(&mut *v_t_6, member_lit(&*v_result, "applied")?);
        crate::rt::put_v(&mut *v_port_7, adapters::loop_port("items", &[(if (truthy(&*v_t_6)) { v_t_6.clone() } else { arr(vec![]) })], "")?);
        crate::rt::put_v(&mut *v_applicableSchema, (traced("ValidatorPlugin_mergeSchemas", &[member_lit(v_props, "schema")?].into_iter().chain(spread(&*v_port_7)).collect::<Vec<V>>(), p_ValidatorPlugin_mergeSchemas)?));
        if (truthy(&member_lit(&*v_result, "valid")?)) {
            return Ok(obj_lit(vec![("valid", V::Bool(true)), ("schema", v_applicableSchema.clone())]));
        } else {
            crate::rt::put_v(&mut *v_errors, (traced("createMap_createOrdered", &[member_lit(&*v_result, "errors")?], p_createMap_createOrdered)?));
            return Ok(obj_lit(vec![("valid", V::Bool(false)), ("errors", v_errors.clone()), ("schema", v_applicableSchema.clone())]));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ValidatorPlugin_validatorPlugin_value_lambda_27 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:380#ValidatorPlugin_validatorPlugin_value_lambda_27
pub fn p_ValidatorPlugin_validatorPlugin_value_lambda_27(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ValidatorPlugin_validatorPlugin_value_lambda_27(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_ownKey = crate::rt::Lv::undef();
    let mut v_opt_5 = crate::rt::Lv::undef();
    let mut v_result = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_applicableSchema = crate::rt::Lv::undef();
    let mut v_errors = crate::rt::Lv::undef();
    if !(truthy(&member_lit(v_props, "validate")?)) {
        return Ok(obj(vec![]));
    } else {
        if ((strict_eq(&member_lit(v_props, "storeKeys")?, &V::Null)) || matches!(member_lit(v_props, "storeKeys")?, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_2, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_2, (adapters::lib_method("immutable.last", &[member_lit(v_props, "storeKeys")?], "props.storeKeys?.last")?));
        }
        crate::rt::put_v(&mut *v_ownKey, v_opt_2.clone());
        if ((strict_eq(&member_lit(v_props, "storeKeys")?, &V::Null)) || matches!(member_lit(v_props, "storeKeys")?, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_5, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_5, (adapters::lib_method("immutable.toArray", &[member_lit(v_props, "storeKeys")?], "props.storeKeys?.toArray")?));
        }
        crate::rt::put_v(&mut *v_result, (method_call(v_props, &crate::lit!("validate"), &[member_lit(v_props, "schema")?, member_lit(v_props, "value")?, obj_lit(vec![("instanceLocation", (if (truthy(&*v_opt_5)) { v_opt_5.clone() } else { arr(vec![]) })), ("keywordLocation", arr(vec![])), ("instanceKey", v_ownKey.clone()), ("parentSchema", member_lit(v_props, "parentSchema")?), ("resource", member_lit(v_props, "resource")?)])], false, false, "props.validate")?));
        crate::rt::put_v(&mut *v_t_6, member_lit(&*v_result, "applied")?);
        crate::rt::put_v(&mut *v_port_7, adapters::loop_port("items", &[(if (truthy(&*v_t_6)) { v_t_6.clone() } else { arr(vec![]) })], "")?);
        crate::rt::put_v(&mut *v_applicableSchema, (traced("ValidatorPlugin_mergeSchemas", &[member_lit(v_props, "schema")?].into_iter().chain(spread(&*v_port_7)).collect::<Vec<V>>(), p_ValidatorPlugin_mergeSchemas)?));
        if (truthy(&member_lit(&*v_result, "valid")?)) {
            return Ok(obj_lit(vec![("valid", V::Bool(true)), ("schema", v_applicableSchema.clone())]));
        } else {
            crate::rt::put_v(&mut *v_errors, (traced("createMap_createOrdered", &[member_lit(&*v_result, "errors")?], p_createMap_createOrdered)?));
            return Ok(obj_lit(vec![("valid", V::Bool(false)), ("errors", v_errors.clone()), ("schema", v_applicableSchema.clone())]));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// findDuplicates (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:18#findDuplicates
pub fn p_ArrayValidator_findDuplicates(bound: &[V], args: &[V]) -> R {
    let v_arr = args.get(0).unwrap_or(&V::Undef);
    let v_isEqual = args.get(1).unwrap_or(&V::Undef);
    let mut v_val = crate::rt::Lv::undef();
    let mut v_acc_5 = crate::rt::Lv::undef();
    let mut v_i_4 = crate::rt::Lv::undef();
    let mut v_entry = crate::rt::Lv::undef();
    let mut v_existing = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_called_9 = crate::rt::Lv::undef();
    let mut v_acc_11 = crate::rt::Lv::undef();
    let mut v_i_10 = crate::rt::Lv::undef();
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let mut v_arrInterop = crate::rt::Lv::of((if (kind_is(v_arr, "list")) { obj_lit(vec![("size", length_of(v_arr)), ("get", crate::rt::with_typed(proc_value(p_ArrayValidator_findDuplicates_lambda_72, vec![(*v_arr).clone()], "get"), 2530606009, t_ArrayValidator_findDuplicates_lambda_72 as usize))]) } else { (*v_arr).clone() }));
    let mut v_seen = crate::rt::Lv::of(arr(vec![]));
    let mut v_i_2 = crate::rt::Lv::of(n(0.0_f64));
    while (true) {
        if truthy(&not(&compare("lt", &*v_i_2, &member_lit(&*v_arrInterop, "size")?)?)) {
        } else {
            crate::rt::put_v(&mut *v_val, (adapters::im_get(&*v_arrInterop, &*v_i_2, "arrInterop.get")?));
            if (!(kind_is(&*v_seen, "list")) && !(kind_is(&property(&*v_seen, &crate::lit!("find"))?, "function"))) {
            } else {
                crate::rt::put_v(&mut *v_acc_5, V::Null);
                crate::rt::put_v(&mut *v_i_4, n(1.0_f64));
                while truthy(&compare("le", &*v_i_4, &count(&coalesce(&*v_seen, &arr(vec![])))?)?) {
                    crate::rt::put_v(&mut *v_entry, at(&*v_seen, &*v_i_4)?);
                    if (truthy(&(call_text(v_isEqual, &[member_lit(&*v_entry, "value")?, v_val.clone()], "isEqual")?))) {
                        crate::rt::put_v(&mut *v_acc_5, v_entry.clone());
                    } else {
                        *v_i_4 = add(&*v_i_4, &n(1.0_f64))?;
                        continue;
                    }
                    break;
                }
                crate::rt::put_v(&mut *v_existing, v_acc_5.clone());
                if (truthy(&*v_existing)) {
                    crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.push", &[member_lit(&*v_existing, "indexes")?, v_i_2.clone()], "existing.indexes.push")?);
                } else {
                    crate::rt::put_v(&mut *v_called_9, method_call(&*v_seen, &crate::lit!("push"), &[obj_lit(vec![("value", v_val.clone()), ("indexes", arr(vec![v_i_2.clone()]))])], false, false, "seen.push")?);
                }
                *v_i_2 = increment(&to_numeric(&*v_i_2)?)?;
                continue;
            }
            return Err((adapters::port("js.new.TypeError", &[crate::lit!("seen.find is not a function")], "seen.find")?));
        }
        break;
    }
    if (!(kind_is(&*v_seen, "list")) && !(kind_is(&property(&*v_seen, &crate::lit!("filter"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("seen.filter is not a function")], "seen.filter")?));
    } else {
        crate::rt::put_v(&mut *v_acc_11, arr(vec![]));
        crate::rt::put_v(&mut *v_i_10, n(1.0_f64));
        while truthy(&compare("le", &*v_i_10, &count(&coalesce(&*v_seen, &arr(vec![])))?)?) {
            crate::rt::put_v(&mut *v_entry, at(&*v_seen, &*v_i_10)?);
            if truthy(&compare("gt", &member_lit(&member_lit(&*v_entry, "indexes")?, "length")?, &n(1.0_f64))?) {
                append_in_place(&mut *v_acc_11, &[v_entry.clone()])?;
            }
            *v_i_10 = add(&*v_i_10, &n(1.0_f64))?;
        }
        return Ok(v_acc_11.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// normalizeArraySchema (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:120#normalizeArraySchema
pub fn p_ArrayValidator_normalizeArraySchema(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let mut v_itemsTmp = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("items"), &crate::lit!("items"), "schema.get")?));
    let mut v_prefixItemsTmp = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("prefixItems"), &crate::lit!("prefixItems"), "schema.get")?));
    let mut v_additionalItemsTmp = crate::rt::Lv::of((adapters::im_get_slot(&(*v_schema), crate::slot!("additionalItems"), &crate::lit!("additionalItems"), "schema.get")?));
    let mut v_prefixItems = crate::rt::Lv::undef();
    let mut v_items = crate::rt::Lv::undef();
    let mut v_additionalItemsAllowed = crate::rt::Lv::of(V::Bool(true));
    let mut v_t_5 = crate::rt::Lv::of(not(&is_undefined(&*v_prefixItemsTmp)));
    if truthy(&*v_t_5) {
        crate::rt::put_v(&mut *v_t_5, (adapters::is_list_of(&*v_prefixItemsTmp)?));
    }
    if (truthy(&*v_t_5)) {
        crate::rt::put_v(&mut *v_prefixItems, v_prefixItemsTmp.clone());
        if (strict_eq(&*v_itemsTmp, &V::Bool(false))) {
            crate::rt::put_v(&mut *v_additionalItemsAllowed, V::Bool(false));
        } else if ((type_is(&*v_itemsTmp, "object")) && (!strict_eq(&*v_itemsTmp, &V::Null))) {
            crate::rt::put_v(&mut *v_items, v_itemsTmp.clone());
        }
    } else {
        if (truthy(&(adapters::is_list_of(&*v_itemsTmp)?))) {
            crate::rt::put_v(&mut *v_prefixItems, v_itemsTmp.clone());
            if (strict_eq(&*v_additionalItemsTmp, &V::Bool(false))) {
                crate::rt::put_v(&mut *v_additionalItemsAllowed, V::Bool(false));
            } else if ((type_is(&*v_additionalItemsTmp, "object")) && (!strict_eq(&*v_additionalItemsTmp, &V::Null))) {
                crate::rt::put_v(&mut *v_items, v_additionalItemsTmp.clone());
            }
        } else if ((type_is(&*v_itemsTmp, "object")) && (!strict_eq(&*v_itemsTmp, &V::Null))) {
            crate::rt::put_v(&mut *v_items, v_itemsTmp.clone());
        } else if (strict_eq(&*v_itemsTmp, &V::Bool(false))) {
            crate::rt::put_v(&mut *v_additionalItemsAllowed, V::Bool(false));
        }
    }
    return Ok(obj_lit(vec![("prefixItems", v_prefixItems.clone()), ("items", v_items.clone()), ("additionalItemsAllowed", v_additionalItemsAllowed.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ArrayValidator_arrayItemsValidator_value_lambda_28 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ArrayValidator_arrayItemsValidator_value_lambda_28(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ArrayValidator_arrayItemsValidator_value_lambda_28(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_r_2 = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::is_list_of(&v_value)?);
    if !(truthy(&(if (truthy(&*v_port_1)) { v_port_1.clone() } else { V::Bool(kind_is(&v_value, "list")) }))) {
        return Ok(V::Undef);
    } else {
        if (truthy(&(match &t_params { Some(r) => r.f_recursive.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "recursive")? }))) {
            crate::rt::put_v(&mut *v_r_2, (match &t_params { Some(ra2) => (if crate::rt::TRACE.with(|t| t.get()) { traced("ArrayValidator_validateItems", &[v_schema.clone(), v_value.clone(), (match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], p_ArrayValidator_validateItems) } else { t_ArrayValidator_validateItems(&[], &v_schema, &v_value, ra2) }), None => traced("ArrayValidator_validateItems", &[v_schema.clone(), v_value.clone(), (match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], p_ArrayValidator_validateItems) })?);
            if (kind_is(&*v_r_2, "error")) {
                return Ok(v_r_2.clone());
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ArrayValidator_arrayItemsValidator_value_lambda_28 (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:266#ArrayValidator_arrayItemsValidator_value_lambda_28
pub fn p_ArrayValidator_arrayItemsValidator_value_lambda_28(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ArrayValidator_arrayItemsValidator_value_lambda_28(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_r_2 = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::is_list_of(&(*v_value))?);
    if !(truthy(&(if (truthy(&*v_port_1)) { v_port_1.clone() } else { V::Bool(kind_is(v_value, "list")) }))) {
        return Ok(V::Undef);
    } else {
        if (truthy(&member_lit(v_params, "recursive")?)) {
            crate::rt::put_v(&mut *v_r_2, traced("ArrayValidator_validateItems", &[(*v_schema).clone(), (*v_value).clone(), (*v_params).clone()], p_ArrayValidator_validateItems)?);
            if (kind_is(&*v_r_2, "error")) {
                return Ok(v_r_2.clone());
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ArrayValidator_arrayContainsValidator_value_lambda_29 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ArrayValidator_arrayContainsValidator_value_lambda_29(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ArrayValidator_arrayContainsValidator_value_lambda_29(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_r_2 = crate::rt::Lv::undef();
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::lib_method("immutable.some", &[arr(vec![crate::lit!("contains"), crate::lit!("minContains"), crate::lit!("maxContains")]), proc_value(p_ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_73, vec![v_schema.clone()], "")], "")?)))))? {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_r_2, (match &t_params { Some(ra2) => (if crate::rt::TRACE.with(|t| t.get()) { traced("ArrayValidator_validateContains", &[v_schema.clone(), v_value.clone(), (match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], p_ArrayValidator_validateContains) } else { t_ArrayValidator_validateContains(&[], &v_schema, &v_value, ra2) }), None => traced("ArrayValidator_validateContains", &[v_schema.clone(), v_value.clone(), (match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], p_ArrayValidator_validateContains) })?);
        if (kind_is(&*v_r_2, "error")) {
            return Ok(v_r_2.clone());
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ArrayValidator_arrayContainsValidator_value_lambda_29 (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:286#ArrayValidator_arrayContainsValidator_value_lambda_29
pub fn p_ArrayValidator_arrayContainsValidator_value_lambda_29(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ArrayValidator_arrayContainsValidator_value_lambda_29(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_r_2 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::lib_method("immutable.some", &[arr(vec![crate::lit!("contains"), crate::lit!("minContains"), crate::lit!("maxContains")]), proc_value(p_ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_73, vec![(*v_schema).clone()], "")], "")?))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_r_2, traced("ArrayValidator_validateContains", &[(*v_schema).clone(), (*v_value).clone(), (*v_params).clone()], p_ArrayValidator_validateContains)?);
        if (kind_is(&*v_r_2, "error")) {
            return Ok(v_r_2.clone());
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ArrayValidator_arrayUniqueValidator_value_lambda_30 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ArrayValidator_arrayUniqueValidator_value_lambda_30(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ArrayValidator_arrayUniqueValidator_value_lambda_30(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_r_2 = crate::rt::Lv::undef();
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::im_has_slot(&v_schema, crate::slot!("uniqueItems"), &crate::lit!("uniqueItems"), "schema.has")?)))))? {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_r_2, (match &t_params { Some(ra2) => (if crate::rt::TRACE.with(|t| t.get()) { traced("ArrayValidator_validateUniqueItems", &[v_schema.clone(), v_value.clone(), (match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], p_ArrayValidator_validateUniqueItems) } else { t_ArrayValidator_validateUniqueItems(&[], &v_schema, &v_value, ra2) }), None => traced("ArrayValidator_validateUniqueItems", &[v_schema.clone(), v_value.clone(), (match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], p_ArrayValidator_validateUniqueItems) })?);
        if (kind_is(&*v_r_2, "error")) {
            return Ok(v_r_2.clone());
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ArrayValidator_arrayUniqueValidator_value_lambda_30 (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:298#ArrayValidator_arrayUniqueValidator_value_lambda_30
pub fn p_ArrayValidator_arrayUniqueValidator_value_lambda_30(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ArrayValidator_arrayUniqueValidator_value_lambda_30(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_r_2 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::im_has_slot(&(*v_schema), crate::slot!("uniqueItems"), &crate::lit!("uniqueItems"), "schema.has")?))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_r_2, traced("ArrayValidator_validateUniqueItems", &[(*v_schema).clone(), (*v_value).clone(), (*v_params).clone()], p_ArrayValidator_validateUniqueItems)?);
        if (kind_is(&*v_r_2, "error")) {
            return Ok(v_r_2.clone());
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of EmailValidator_emailValidator_value_lambda_31 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_EmailValidator_emailValidator_value_lambda_31(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_EmailValidator_emailValidator_value_lambda_31(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_r_5 = crate::rt::Lv::undef();
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_called_3 = crate::rt::Lv::undef();
    if (!strict_eq(&(method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("format")], false, false, "schema.get")?), &crate::lit!("email"))) {
        return Ok(V::Undef);
    } else {
        if !(truthy(&(traced("EmailValidator_validateEmail", &[v_value.clone()], p_EmailValidator_validateEmail)?))) {
            crate::rt::put_v(&mut *v_r_5, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?)], [crate::lit!("format")])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_5, "error")) {
                return Ok(v_r_5.clone());
            } else {
                crate::rt::put_v(&mut *v_r_6, traced("toPointer_toPointer", &[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_6, "error")) {
                    return Ok(v_r_6.clone());
                } else {
                    crate::rt::put_v(&mut *v_called_3, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("email-invalid")), ("keywordLocation", v_r_5.clone()), ("instanceLocation", v_r_6.clone())])], false, false, "params.output.addError")?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// EmailValidator_emailValidator_value_lambda_31 (packages/json-schema/src/Validators/EmailValidator/EmailValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/EmailValidator/EmailValidator.ts:22#EmailValidator_emailValidator_value_lambda_31
pub fn p_EmailValidator_emailValidator_value_lambda_31(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_EmailValidator_emailValidator_value_lambda_31(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_r_5 = crate::rt::Lv::undef();
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_called_3 = crate::rt::Lv::undef();
    if (!strict_eq(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("format")], false, false, "schema.get")?), &crate::lit!("email"))) {
        return Ok(V::Undef);
    } else {
        if !(truthy(&(traced("EmailValidator_validateEmail", &[(*v_value).clone()], p_EmailValidator_validateEmail)?))) {
            crate::rt::put_v(&mut *v_r_5, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[member_lit(v_params, "keywordLocation")?], "params.keywordLocation")?)], [crate::lit!("format")])], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_5, "error")) {
                return Ok(v_r_5.clone());
            } else {
                crate::rt::put_v(&mut *v_r_6, traced("toPointer_toPointer", &[member_lit(v_params, "instanceLocation")?], p_toPointer_toPointer)?);
                if (kind_is(&*v_r_6, "error")) {
                    return Ok(v_r_6.clone());
                } else {
                    crate::rt::put_v(&mut *v_called_3, method_call(&member_lit(v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("email-invalid")), ("keywordLocation", v_r_5.clone()), ("instanceLocation", v_r_6.clone())])], false, false, "params.output.addError")?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getScale (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MultipleOfValidator/MultipleOfValidator.ts:3#getScale
pub fn p_MultipleOfValidator_getScale(bound: &[V], args: &[V]) -> R {
    let v_n = args.get(0).unwrap_or(&V::Undef);
    let mut v_s = crate::rt::Lv::of(member(&split(&to_text(v_n)?, &crate::lit!("\\."))?, &n(1.0_f64))?);
    return Ok((if (truthy(&*v_s)) { arith("pow", &n(10.0_f64), &member_lit(&*v_s, "length")?)? } else { n(1.0_f64) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ObjectValidator_validateObject_lambda_32 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ObjectValidator_validateObject_lambda_32(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ObjectValidator_validateObject_lambda_32(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_key: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_schemaProperties = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_scope_1) };
    let mut v_opt_2 = crate::rt::Lv::undef();
    if ((strict_eq(&v_schemaProperties, &V::Null)) || matches!(v_schemaProperties, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (adapters::lib_method("immutable.indexOf", &[v_schemaProperties.clone(), v_key.clone()], "schemaProperties?.indexOf")?));
    }
    if (strict_eq(&*v_opt_2, &n(-1.0_f64))) {
        let _ = put(&v_scope_1, &crate::lit!("hasAdditional"), V::Bool(true)).map(|_| V::Null)?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ObjectValidator_validateObject_lambda_32 (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:22#ObjectValidator_validateObject_lambda_32
pub fn p_ObjectValidator_validateObject_lambda_32(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_key: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_schemaProperties = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_scope_1) };
    let mut v_opt_2 = crate::rt::Lv::undef();
    if ((strict_eq(&v_schemaProperties, &V::Null)) || matches!(v_schemaProperties, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (adapters::lib_method("immutable.indexOf", &[v_schemaProperties.clone(), v_key.clone()], "schemaProperties?.indexOf")?));
    }
    if (strict_eq(&*v_opt_2, &n(-1.0_f64))) {
        let _ = put(&v_scope_1, &crate::lit!("hasAdditional"), V::Bool(true)).map(|_| V::Null)?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ObjectValidator_validateObject_lambda_33 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ObjectValidator_validateObject_lambda_33(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ObjectValidator_validateObject_lambda_33(bound, a_0)); }
    let v_key: &V = a_0;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = None;
    let mut g_params = crate::rt::Lv::undef();
    { let x = bound_arg(bound, 0); match R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(&x) { Some(r) => { t_params = Some(r); } None => { t_params = None; *g_params = x; } } }
    let mut ao_h_propertyNames = V::Undef;
    let v_propertyNames: &V = bound_lent(bound, 1, &mut ao_h_propertyNames);
    let mut v_port_2 = crate::rt::Lv::of(adapters::lib_method("immutable.set", &[v_propertyNames.clone(), crate::lit!("type"), crate::lit!("string")], "propertyNames.set")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?);
    let mut v_called_1 = crate::rt::Lv::of((match &t_params { Some(rb2) => (match crate::rt::typed_entry(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), 3009818340) { Some((e, b)) => { let ao_a0: &V = &*v_port_2; if crate::rt::typed_skips(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R>(e) }; t(b, ao_a0, &v_key, &{ let s0 = concat_then(&[v_port_3.clone()], [crate::lit!("propertyNames")]); let mut r: R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey { f_keywordLocation: Some(s0), f_instanceLocation: (*rb2).f_instanceLocation.clone(), f_instanceKey: (*rb2).f_instanceKey.clone(), f_output: (*rb2).f_output.clone(), f_context: (*rb2).f_context.clone(), f_validate: (*rb2).f_validate.clone(), f_recursive: (*rb2).f_recursive.clone(), f_parentSchema: (*rb2).f_parentSchema.clone(), extra: (*rb2).extra.clone(), order: crate::rt::order_add(&(*rb2).order, &[0]), ..Default::default() }; std::rc::Rc::new(r) }) } } None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_port_2.clone(), v_key.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_3.clone()], [crate::lit!("propertyNames")]))])?], false, false, "params.validate") }), None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_port_2.clone(), v_key.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_3.clone()], [crate::lit!("propertyNames")]))])?], false, false, "params.validate") })?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ObjectValidator_validateObject_lambda_33 (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:38#ObjectValidator_validateObject_lambda_33
pub fn p_ObjectValidator_validateObject_lambda_33(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_ObjectValidator_validateObject_lambda_33(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_key: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_params = V::Undef;
    let v_params: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_params) };
    let mut ao_h_propertyNames = V::Undef;
    let v_propertyNames: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_propertyNames) };
    let mut v_port_2 = crate::rt::Lv::of(adapters::lib_method("immutable.set", &[v_propertyNames.clone(), crate::lit!("type"), crate::lit!("string")], "propertyNames.set")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::spread_src(&[member_lit(&v_params, "keywordLocation")?], "params.keywordLocation")?);
    let mut v_called_1 = crate::rt::Lv::of(method_call(&v_params, &crate::lit!("validate"), &[v_port_2.clone(), v_key.clone(), merge_then(&[v_params.clone()], vec![("keywordLocation", concat_then(&[v_port_3.clone()], [crate::lit!("propertyNames")]))])?], false, false, "params.validate")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ObjectValidator_validateObject_lambda_34 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ObjectValidator_validateObject_lambda_34(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ObjectValidator_validateObject_lambda_34(bound, a_0, a_1)); }
    let v_subSchema: &V = a_0;
    let v_key: &V = a_1;
    let mut ao_h_isRealObject = V::Undef;
    let v_isRealObject: &V = bound_lent(bound, 0, &mut ao_h_isRealObject);
    let mut ao_h_value = V::Undef;
    let v_value: &V = bound_lent(bound, 1, &mut ao_h_value);
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = None;
    let mut g_params = crate::rt::Lv::undef();
    { let x = bound_arg(bound, 2); match R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(&x) { Some(r) => { t_params = Some(r); } None => { t_params = None; *g_params = x; } } }
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = bound_lent(bound, 3, &mut ao_h_schema);
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_val = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_called_7 = crate::rt::Lv::undef();
    let mut v_obj_10 = crate::rt::Lv::undef();
    let mut v_was_11 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    if (!(truthy(&v_subSchema)) || !(type_is(&v_key, "string"))) {
        return Ok(V::Undef);
    } else {
        if (truthy(&v_isRealObject)) {
            crate::rt::put_v(&mut *v_t_3, (adapters::is_map_of(&v_value)?));
            if !(truthy(&*v_t_3)) {
                crate::rt::put_v(&mut *v_t_3, (adapters::is_record_of(&v_value)?));
            }
            if (truthy(&*v_t_3)) {
                crate::rt::put_v(&mut *v_t_5, (adapters::im_get(&v_value, &v_key, "value.get")?));
            } else {
                crate::rt::put_v(&mut *v_t_5, member(&v_value, &v_key)?);
            }
            crate::rt::put_v(&mut *v_t_6, v_t_5.clone());
        } else {
            crate::rt::put_v(&mut *v_t_6, V::Undef);
        }
        crate::rt::put_v(&mut *v_val, v_t_6.clone());
        crate::rt::put_v(&mut *v_port_8, adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?);
        crate::rt::put_v(&mut *v_port_9, adapters::spread_src(&[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], "params.instanceLocation")?);
        crate::rt::put_v(&mut *v_called_7, (match &t_params { Some(rb2) => (match crate::rt::typed_entry(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), 3009818340) { Some((e, b)) => { let ao_a0: &V = &v_subSchema; if crate::rt::typed_skips(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R>(e) }; t(b, ao_a0, &*v_val, &{ let s0 = v_schema.clone(); let s1 = concat_then(&[v_port_8.clone()], [crate::lit!("properties"), v_key.clone()]); let s2 = concat_then(&[v_port_9.clone()], [v_key.clone()]); let s3 = v_key.clone(); let s4 = obj(vec![]); let mut r: R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey { f_keywordLocation: Some(s1), f_instanceLocation: Some(s2), f_instanceKey: Some(s3), f_output: (*rb2).f_output.clone(), f_context: Some(s4), f_validate: (*rb2).f_validate.clone(), f_recursive: (*rb2).f_recursive.clone(), f_parentSchema: Some(s0), extra: (*rb2).extra.clone(), order: crate::rt::order_add(&(*rb2).order, &[7, 0, 1, 2, 4]), ..Default::default() }; std::rc::Rc::new(r) }) } } None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_subSchema.clone(), v_val.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("parentSchema", v_schema.clone()), ("keywordLocation", concat_then(&[v_port_8.clone()], [crate::lit!("properties"), v_key.clone()])), ("instanceLocation", concat_then(&[v_port_9.clone()], [v_key.clone()])), ("instanceKey", v_key.clone()), ("context", obj(vec![]))])?], false, false, "params.validate") }), None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_subSchema.clone(), v_val.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("parentSchema", v_schema.clone()), ("keywordLocation", concat_then(&[v_port_8.clone()], [crate::lit!("properties"), v_key.clone()])), ("instanceLocation", concat_then(&[v_port_9.clone()], [v_key.clone()])), ("instanceKey", v_key.clone()), ("context", obj(vec![]))])?], false, false, "params.validate") })?);
        crate::rt::put_v(&mut *v_obj_10, (match &t_params { Some(r) => r.f_context.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "context")? }));
        crate::rt::put_v(&mut *v_was_11, member_lit(&*v_obj_10, "evaluatedProperties")?);
        if !(truthy(&*v_was_11)) {
            crate::rt::put_v(&mut *v_was_11, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(&*v_obj_10, &crate::lit!("evaluatedProperties"), v_was_11.clone()).map(|_| V::Null)?;
        }
        crate::rt::put_v(&mut *v_port_16, adapters::group_push(&(member_lit(&(match &t_params { Some(r) => r.f_context.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "context")? }), "evaluatedProperties")?), &v_key, v_subSchema.clone(), "params.context.evaluatedProperties")?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ObjectValidator_validateObject_lambda_34 (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:51#ObjectValidator_validateObject_lambda_34
pub fn p_ObjectValidator_validateObject_lambda_34(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_ObjectValidator_validateObject_lambda_34(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_subSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_isRealObject = V::Undef;
    let v_isRealObject: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_isRealObject) };
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_value) };
    let mut ao_h_params = V::Undef;
    let v_params: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_params) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_schema) };
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_val = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_called_7 = crate::rt::Lv::undef();
    let mut v_obj_10 = crate::rt::Lv::undef();
    let mut v_was_11 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    if (!(truthy(&v_subSchema)) || !(type_is(&v_key, "string"))) {
        return Ok(V::Undef);
    } else {
        if (truthy(&v_isRealObject)) {
            crate::rt::put_v(&mut *v_t_3, (adapters::is_map_of(&v_value)?));
            if !(truthy(&*v_t_3)) {
                crate::rt::put_v(&mut *v_t_3, (adapters::is_record_of(&v_value)?));
            }
            if (truthy(&*v_t_3)) {
                crate::rt::put_v(&mut *v_t_5, (adapters::im_get(&v_value, &v_key, "value.get")?));
            } else {
                crate::rt::put_v(&mut *v_t_5, member(&v_value, &v_key)?);
            }
            crate::rt::put_v(&mut *v_t_6, v_t_5.clone());
        } else {
            crate::rt::put_v(&mut *v_t_6, V::Undef);
        }
        crate::rt::put_v(&mut *v_val, v_t_6.clone());
        crate::rt::put_v(&mut *v_port_8, adapters::spread_src(&[member_lit(&v_params, "keywordLocation")?], "params.keywordLocation")?);
        crate::rt::put_v(&mut *v_port_9, adapters::spread_src(&[member_lit(&v_params, "instanceLocation")?], "params.instanceLocation")?);
        crate::rt::put_v(&mut *v_called_7, method_call(&v_params, &crate::lit!("validate"), &[v_subSchema.clone(), v_val.clone(), merge_then(&[v_params.clone()], vec![("parentSchema", v_schema.clone()), ("keywordLocation", concat_then(&[v_port_8.clone()], [crate::lit!("properties"), v_key.clone()])), ("instanceLocation", concat_then(&[v_port_9.clone()], [v_key.clone()])), ("instanceKey", v_key.clone()), ("context", obj(vec![]))])?], false, false, "params.validate")?);
        crate::rt::put_v(&mut *v_obj_10, member_lit(&v_params, "context")?);
        crate::rt::put_v(&mut *v_was_11, member_lit(&*v_obj_10, "evaluatedProperties")?);
        if !(truthy(&*v_was_11)) {
            crate::rt::put_v(&mut *v_was_11, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(&*v_obj_10, &crate::lit!("evaluatedProperties"), v_was_11.clone()).map(|_| V::Null)?;
        }
        crate::rt::put_v(&mut *v_port_16, adapters::group_push(&(member_lit(&member_lit(&v_params, "context")?, "evaluatedProperties")?), &v_key, v_subSchema.clone(), "params.context.evaluatedProperties")?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ObjectValidator_validateObject_lambda_35 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ObjectValidator_validateObject_lambda_35(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ObjectValidator_validateObject_lambda_35(bound, a_0, a_1)); }
    let v_subSchema: &V = a_0;
    let v_key: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = None;
    let mut g_params = crate::rt::Lv::undef();
    { let x = bound_arg(bound, 0); match R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(&x) { Some(r) => { t_params = Some(r); } None => { t_params = None; *g_params = x; } } }
    let mut v_obj_1 = crate::rt::Lv::undef();
    let mut v_was_2 = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    if !(type_is(&v_key, "string")) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_obj_1, (match &t_params { Some(r) => r.f_context.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "context")? }));
        crate::rt::put_v(&mut *v_was_2, member_lit(&*v_obj_1, "evaluatedProperties")?);
        if !(truthy(&*v_was_2)) {
            crate::rt::put_v(&mut *v_was_2, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(&*v_obj_1, &crate::lit!("evaluatedProperties"), v_was_2.clone()).map(|_| V::Null)?;
        }
        crate::rt::put_v(&mut *v_port_7, adapters::group_push(&(member_lit(&(match &t_params { Some(r) => r.f_context.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "context")? }), "evaluatedProperties")?), &v_key, v_subSchema.clone(), "params.context.evaluatedProperties")?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ObjectValidator_validateObject_lambda_35 (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:83#ObjectValidator_validateObject_lambda_35
pub fn p_ObjectValidator_validateObject_lambda_35(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_ObjectValidator_validateObject_lambda_35(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_subSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_params = V::Undef;
    let v_params: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_params) };
    let mut v_obj_1 = crate::rt::Lv::undef();
    let mut v_was_2 = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    if !(type_is(&v_key, "string")) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_obj_1, member_lit(&v_params, "context")?);
        crate::rt::put_v(&mut *v_was_2, member_lit(&*v_obj_1, "evaluatedProperties")?);
        if !(truthy(&*v_was_2)) {
            crate::rt::put_v(&mut *v_was_2, (adapters::port("js.new.Map", &[], "")?));
            let _ = put(&*v_obj_1, &crate::lit!("evaluatedProperties"), v_was_2.clone()).map(|_| V::Null)?;
        }
        crate::rt::put_v(&mut *v_port_7, adapters::group_push(&(member_lit(&member_lit(&v_params, "context")?, "evaluatedProperties")?), &v_key, v_subSchema.clone(), "params.context.evaluatedProperties")?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ObjectValidator_objectValidator_value_lambda_36 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ObjectValidator_objectValidator_value_lambda_36(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ObjectValidator_objectValidator_value_lambda_36(bound, a_0, a_1, a_2)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_r_1 = crate::rt::Lv::undef();
    if !(truthy(&v_schema)) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_r_1, (match &t_params { Some(ra2) => (if crate::rt::TRACE.with(|t| t.get()) { traced("ObjectValidator_validateObject", &[v_schema.clone(), v_value.clone(), (match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], p_ObjectValidator_validateObject) } else { t_ObjectValidator_validateObject(&[], &v_schema, &v_value, ra2) }), None => traced("ObjectValidator_validateObject", &[v_schema.clone(), v_value.clone(), (match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], p_ObjectValidator_validateObject) })?);
        if (kind_is(&*v_r_1, "error")) {
            return Ok(v_r_1.clone());
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ObjectValidator_objectValidator_value_lambda_36 (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:97#ObjectValidator_objectValidator_value_lambda_36
pub fn p_ObjectValidator_objectValidator_value_lambda_36(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ObjectValidator_objectValidator_value_lambda_36(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_r_1 = crate::rt::Lv::undef();
    if !(truthy(v_schema)) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_r_1, traced("ObjectValidator_validateObject", &[(*v_schema).clone(), (*v_value).clone(), (*v_params).clone()], p_ObjectValidator_validateObject)?);
        if (kind_is(&*v_r_1, "error")) {
            return Ok(v_r_1.clone());
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of OneOfValidator_validateOneOf_lambda_37 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_OneOfValidator_validateOneOf_lambda_37(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_OneOfValidator_validateOneOf_lambda_37(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_err: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_output = V::Undef;
    let v_output: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_output) };
    return Ok((method_call(&v_output, &crate::lit!("addError"), &[v_err.clone()], false, false, "output.addError")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// OneOfValidator_validateOneOf_lambda_37 (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/OneOfValidator/OneOfValidator.ts:34#OneOfValidator_validateOneOf_lambda_37
pub fn p_OneOfValidator_validateOneOf_lambda_37(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_err: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_output = V::Undef;
    let v_output: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_output) };
    return Ok((method_call(&v_output, &crate::lit!("addError"), &[v_err.clone()], false, false, "output.addError")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of OneOfValidator_oneOfValidator_value_lambda_38 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_OneOfValidator_oneOfValidator_value_lambda_38(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_OneOfValidator_oneOfValidator_value_lambda_38(bound, a_0, a_1, a_2)); }
    let mut v_schema = a_0.clone();
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut t_r_3: Option<std::rc::Rc<R_OneOfValidatorvalidateOneOf_ErrorCount>> = None;
    let mut g_r_3 = crate::rt::Lv::undef();
    if ((strict_eq(&v_schema, &V::Null)) || matches!(v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (adapters::im_get_slot(&v_schema, crate::slot!("oneOf"), &crate::lit!("oneOf"), "schema?.get")?));
    }
    let mut v_oneOfSchemas = crate::rt::Lv::of(v_opt_2.clone());
    if !(truthy(&*v_oneOfSchemas)) {
        return Ok(V::Undef);
    } else {
        { let x = (match &t_params { Some(rb2) => (if crate::rt::TRACE.with(|t| t.get()) { traced("OneOfValidator_validateOneOf", &[v_oneOfSchemas.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("recursive", V::Bool(true))])?], p_OneOfValidator_validateOneOf) } else { t_OneOfValidator_validateOneOf(&[], &*v_oneOfSchemas, &v_value, &{ let s0 = V::Bool(true); let mut r: R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey { f_keywordLocation: (*rb2).f_keywordLocation.clone(), f_instanceLocation: (*rb2).f_instanceLocation.clone(), f_instanceKey: (*rb2).f_instanceKey.clone(), f_output: (*rb2).f_output.clone(), f_context: (*rb2).f_context.clone(), f_validate: (*rb2).f_validate.clone(), f_recursive: Some(s0), f_parentSchema: (*rb2).f_parentSchema.clone(), extra: (*rb2).extra.clone(), order: crate::rt::order_add(&(*rb2).order, &[6]), ..Default::default() }; std::rc::Rc::new(r) }) }), None => traced("OneOfValidator_validateOneOf", &[v_oneOfSchemas.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("recursive", V::Bool(true))])?], p_OneOfValidator_validateOneOf) })?; match R_OneOfValidatorvalidateOneOf_ErrorCount::from_v(&x) { Some(r) => { t_r_3 = Some(r); } None => { t_r_3 = None; *g_r_3 = x; } } }
        if (kind_is(&(match &t_r_3 { Some(r) => r.to_v(), None => g_r_3.clone() }), "error")) {
            return Ok((match &t_r_3 { Some(r) => r.to_v(), None => g_r_3.clone() }));
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// OneOfValidator_oneOfValidator_value_lambda_38 (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/OneOfValidator/OneOfValidator.ts:51#OneOfValidator_oneOfValidator_value_lambda_38
pub fn p_OneOfValidator_oneOfValidator_value_lambda_38(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_OneOfValidator_oneOfValidator_value_lambda_38(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_r_3 = crate::rt::Lv::undef();
    if ((strict_eq(v_schema, &V::Null)) || truthy(&is_undefined(v_schema))) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (adapters::im_get_slot(&(*v_schema), crate::slot!("oneOf"), &crate::lit!("oneOf"), "schema?.get")?));
    }
    let mut v_oneOfSchemas = crate::rt::Lv::of(v_opt_2.clone());
    if !(truthy(&*v_oneOfSchemas)) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_r_3, traced("OneOfValidator_validateOneOf", &[v_oneOfSchemas.clone(), (*v_value).clone(), merge_then(&[(*v_params).clone()], vec![("recursive", V::Bool(true))])?], p_OneOfValidator_validateOneOf)?);
        if (kind_is(&*v_r_3, "error")) {
            return Ok(v_r_3.clone());
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of RequiredValidator_requiredValidator_value_lambda_39 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_RequiredValidator_requiredValidator_value_lambda_39(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_RequiredValidator_requiredValidator_value_lambda_39(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_opt_9 = crate::rt::Lv::undef();
    let mut v_ownKey = crate::rt::Lv::undef();
    let mut v_t_14 = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_port_19 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("parentSchema"), &V::Null)?);
    let mut v_parentSchema = crate::rt::Lv::of((member_lit(v_arg_0, "parentSchema")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_valid = crate::rt::Lv::of((member_lit(v_arg_0, "valid")?));
    if ((strict_eq(&*v_parentSchema, &V::Null)) || matches!(*v_parentSchema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_9, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_9, (adapters::im_get_slot(&*v_parentSchema, crate::slot!("required"), &crate::lit!("required"), "parentSchema?.get")?));
    }
    let mut v_requiredList = crate::rt::Lv::of(v_opt_9.clone());
    let mut v_t_11 = crate::rt::Lv::of({ let t = not(&V::Bool(truthy(&*v_schema))); if truthy(&t) { t } else { not(&V::Bool(truthy(&*v_requiredList))) } });
    if truthy(&not(&*v_t_11)) {
        crate::rt::put_v(&mut *v_t_11, not(&V::Bool(truthy(&(adapters::is_list_of(&*v_requiredList)?)))));
    }
    if ((truthy(&*v_t_11)) || !(truthy(&*v_storeKeys))) {
        return Ok(obj_lit(vec![("required", V::Bool(false))]));
    } else {
        crate::rt::put_v(&mut *v_ownKey, (adapters::lib_method("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?));
        crate::rt::put_v(&mut *v_t_14, not(&V::Bool(type_is(&*v_ownKey, "string"))));
        if truthy(&not(&*v_t_14)) {
            crate::rt::put_v(&mut *v_t_14, not(&V::Bool(truthy(&(adapters::lib_method("immutable.contains", &[v_requiredList.clone(), v_ownKey.clone()], "requiredList.contains")?)))));
        }
        if (truthy(&*v_t_14)) {
            return Ok(obj_lit(vec![("required", V::Bool(false))]));
        } else {
            if !(truthy(&(traced("RequiredValidator_checkValueExists", &[((adapters::im_get_slot(&*v_schema, crate::slot!("type"), &crate::lit!("type"), "schema.get")?)), v_value.clone()], p_RequiredValidator_checkValueExists)?))) {
                crate::rt::put_v(&mut *v_valid, V::Bool(false));
                crate::rt::put_v(&mut *v_t_18, v_errors.clone());
                if !(truthy(&*v_t_18)) {
                    crate::rt::put_v(&mut *v_t_18, (adapters::port("immutable.List", &[arr(vec![])], "List")?));
                }
                crate::rt::put_v(&mut *v_port_19, adapters::port("immutable.Map", &[obj_lit(vec![("error", crate::lit!("required-not-set"))])], "Map")?);
                crate::rt::put_v(&mut *v_errors, (adapters::lib_method("immutable.push", &[v_t_18.clone(), v_port_19.clone()], "")?));
            }
            return Ok(obj_lit(vec![("errors", v_errors.clone()), ("valid", v_valid.clone()), ("required", V::Bool(true))]));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// RequiredValidator_requiredValidator_value_lambda_39 (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/RequiredValidator/RequiredValidator.ts:30#RequiredValidator_requiredValidator_value_lambda_39
pub fn p_RequiredValidator_requiredValidator_value_lambda_39(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_RequiredValidator_requiredValidator_value_lambda_39(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_9 = crate::rt::Lv::undef();
    let mut v_ownKey = crate::rt::Lv::undef();
    let mut v_t_14 = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_port_19 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("parentSchema"), &V::Null)?);
    let mut v_parentSchema = crate::rt::Lv::of((member_lit(v_arg_0, "parentSchema")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_valid = crate::rt::Lv::of((member_lit(v_arg_0, "valid")?));
    if ((strict_eq(&*v_parentSchema, &V::Null)) || matches!(*v_parentSchema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_9, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_9, (adapters::im_get_slot(&*v_parentSchema, crate::slot!("required"), &crate::lit!("required"), "parentSchema?.get")?));
    }
    let mut v_requiredList = crate::rt::Lv::of(v_opt_9.clone());
    let mut v_t_11 = crate::rt::Lv::of({ let t = not(&V::Bool(truthy(&*v_schema))); if truthy(&t) { t } else { not(&V::Bool(truthy(&*v_requiredList))) } });
    if truthy(&not(&*v_t_11)) {
        crate::rt::put_v(&mut *v_t_11, not(&V::Bool(truthy(&(adapters::is_list_of(&*v_requiredList)?)))));
    }
    if ((truthy(&*v_t_11)) || !(truthy(&*v_storeKeys))) {
        return Ok(obj_lit(vec![("required", V::Bool(false))]));
    } else {
        crate::rt::put_v(&mut *v_ownKey, (adapters::lib_method("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?));
        crate::rt::put_v(&mut *v_t_14, not(&V::Bool(type_is(&*v_ownKey, "string"))));
        if truthy(&not(&*v_t_14)) {
            crate::rt::put_v(&mut *v_t_14, not(&V::Bool(truthy(&(adapters::lib_method("immutable.contains", &[v_requiredList.clone(), v_ownKey.clone()], "requiredList.contains")?)))));
        }
        if (truthy(&*v_t_14)) {
            return Ok(obj_lit(vec![("required", V::Bool(false))]));
        } else {
            if !(truthy(&(traced("RequiredValidator_checkValueExists", &[((adapters::im_get_slot(&*v_schema, crate::slot!("type"), &crate::lit!("type"), "schema.get")?)), v_value.clone()], p_RequiredValidator_checkValueExists)?))) {
                crate::rt::put_v(&mut *v_valid, V::Bool(false));
                crate::rt::put_v(&mut *v_t_18, v_errors.clone());
                if !(truthy(&*v_t_18)) {
                    crate::rt::put_v(&mut *v_t_18, (adapters::port("immutable.List", &[arr(vec![])], "List")?));
                }
                crate::rt::put_v(&mut *v_port_19, adapters::port("immutable.Map", &[obj_lit(vec![("error", crate::lit!("required-not-set"))])], "Map")?);
                crate::rt::put_v(&mut *v_errors, (adapters::lib_method("immutable.push", &[v_t_18.clone(), v_port_19.clone()], "")?));
            }
            return Ok(obj_lit(vec![("errors", v_errors.clone()), ("valid", v_valid.clone()), ("required", V::Bool(true))]));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40 (&V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40(bound, a_0, a_1, a_2)); }
    let v__schema: &V = a_0;
    let v_value: &V = a_1;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = Some(a_2.clone());
    let mut g_params = crate::rt::Lv::undef();
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_ownKey = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    if ((strict_eq(&(match &t_params { Some(r) => r.f_parentSchema.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "parentSchema")? }), &V::Null)) || matches!((match &t_params { Some(r) => r.f_parentSchema.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "parentSchema")? }), V::Undef)) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (adapters::im_get(&((match &t_params { Some(r) => r.f_parentSchema.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "parentSchema")? })), &(crate::lit!("required")), "params.parentSchema?.get")?));
    }
    let mut v_requiredList = crate::rt::Lv::of(v_opt_2.clone());
    if (!(truthy(&*v_requiredList)) || !(type_is(&(match &t_params { Some(r) => r.f_instanceKey.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceKey")? }), "string"))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_ownKey, (match &t_params { Some(r) => r.f_instanceKey.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceKey")? }));
        if !(truthy(&(adapters::lib_method("immutable.includes", &[v_requiredList.clone(), v_ownKey.clone()], "requiredList.includes")?))) {
            return Ok(V::Undef);
        } else {
            if truthy(&{ let t = { let t = is_undefined(&v_value); if truthy(&t) { t } else { V::Bool(strict_eq(&v_value, &crate::lit!(""))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_value, &V::Bool(false))) } }) {
                crate::rt::put_v(&mut *v_called_4, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[crate::lit!("required-not-set")], false, false, "params.output.addError")?);
            }
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40 (packages/json-schema/src/Validators/RequiredValidatorLegacy/RequiredValidatorLegacy.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/RequiredValidatorLegacy/RequiredValidatorLegacy.ts:10#RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40
pub fn p_RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(args.get(2).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2);
        }
    }
    let v__schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_ownKey = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    if ((strict_eq(&member_lit(v_params, "parentSchema")?, &V::Null)) || matches!(member_lit(v_params, "parentSchema")?, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (adapters::im_get(&(member_lit(v_params, "parentSchema")?), &(crate::lit!("required")), "params.parentSchema?.get")?));
    }
    let mut v_requiredList = crate::rt::Lv::of(v_opt_2.clone());
    if (!(truthy(&*v_requiredList)) || !(type_is(&member_lit(v_params, "instanceKey")?, "string"))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_ownKey, member_lit(v_params, "instanceKey")?);
        if !(truthy(&(adapters::lib_method("immutable.includes", &[v_requiredList.clone(), v_ownKey.clone()], "requiredList.includes")?))) {
            return Ok(V::Undef);
        } else {
            if truthy(&{ let t = { let t = is_undefined(v_value); if truthy(&t) { t } else { V::Bool(strict_eq(v_value, &crate::lit!(""))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(v_value, &V::Bool(false))) } }) {
                crate::rt::put_v(&mut *v_called_4, method_call(&member_lit(v_params, "output")?, &crate::lit!("addError"), &[crate::lit!("required-not-set")], false, false, "params.output.addError")?);
            }
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of TypeValidator_validateType_lambda_41 (&V, &std::rc::Rc<str>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_TypeValidator_validateType_lambda_41(bound: &[V], a_0: &V, a_1: &std::rc::Rc<str>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_TypeValidator_validateType_lambda_41(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), V::Str(a_1.clone())];
    let args: &[V] = &ao_typed_args;
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let v_type = args.get(1).unwrap_or(&V::Undef);
    return Ok(V::Bool(strict_eq(&type_of(v_value), v_type)));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// TypeValidator_validateType_lambda_41 (packages/json-schema/src/Validators/TypeValidator/TypeValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/TypeValidator/TypeValidator.ts:12#TypeValidator_validateType_lambda_41
pub fn p_TypeValidator_validateType_lambda_41(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let v_type = args.get(1).unwrap_or(&V::Undef);
    return Ok(V::Bool(strict_eq(&type_of(v_value), v_type)));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of TypeValidator_validateTypes_lambda_42 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_TypeValidator_validateTypes_lambda_42(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_TypeValidator_validateTypes_lambda_42(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_c: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_t: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_value) };
    let mut v_t_2 = crate::rt::Lv::of(v_c.clone());
    if !(truthy(&*v_t_2)) {
        crate::rt::put_v(&mut *v_t_2, (traced("TypeValidator_validateType", &[v_value.clone(), v_t.clone()], p_TypeValidator_validateType)?));
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// TypeValidator_validateTypes_lambda_42 (packages/json-schema/src/Validators/TypeValidator/TypeValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/TypeValidator/TypeValidator.ts:55#TypeValidator_validateTypes_lambda_42
pub fn p_TypeValidator_validateTypes_lambda_42(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_c: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_t: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_value) };
    let mut v_t_2 = crate::rt::Lv::of(v_c.clone());
    if !(truthy(&*v_t_2)) {
        crate::rt::put_v(&mut *v_t_2, (traced("TypeValidator_validateType", &[v_value.clone(), v_t.clone()], p_TypeValidator_validateType)?));
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validate (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/tests/mocks/ValidatorState.mock.ts:6#validate (made once)
pub fn p_ValidatorState_mock_validate_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ValidatorState_mock_validate_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ValidatorState_mock_validate_value"))?);
    } else {
        crate::rt::put_v(&mut *v_value_1, p_ValidatorState_mock_validator_value(&[], &[])?);
        let _ = put(&v_app, &crate::lit!("ValidatorState_mock_validate_value"), member_lit(&*v_value_1, "validate")?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ValidatorState_mock_validate_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SortPlugin_SortPlugin_value_lambda_3_lambda_55 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SortPlugin_SortPlugin_value_lambda_3_lambda_55(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SortPlugin_SortPlugin_value_lambda_3_lambda_55(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_k: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_sortOrder = V::Undef;
    let v_sortOrder: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_sortOrder) };
    return Ok(not(&V::Bool(truthy(&(adapters::lib_method("immutable.includes", &[v_sortOrder.clone(), v_k.clone()], "sortOrder.includes")?)))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SortPlugin_SortPlugin_value_lambda_3_lambda_55 (packages/json-schema/src/SortPlugin/SortPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/SortPlugin/SortPlugin.ts:11#SortPlugin_SortPlugin_value_lambda_3_lambda_55
pub fn p_SortPlugin_SortPlugin_value_lambda_3_lambda_55(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_k: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_sortOrder = V::Undef;
    let v_sortOrder: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_sortOrder) };
    return Ok(not(&V::Bool(truthy(&(adapters::lib_method("immutable.includes", &[v_sortOrder.clone(), v_k.clone()], "sortOrder.includes")?)))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SortPlugin_SortPlugin_value_lambda_3_lambda_56 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SortPlugin_SortPlugin_value_lambda_3_lambda_56(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SortPlugin_SortPlugin_value_lambda_3_lambda_56(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_key: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_keys = V::Undef;
    let v_keys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_keys) };
    return Ok((adapters::lib_method("immutable.includes", &[v_keys.clone(), v_key.clone()], "keys.includes")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SortPlugin_SortPlugin_value_lambda_3_lambda_56 (packages/json-schema/src/SortPlugin/SortPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/SortPlugin/SortPlugin.ts:15#SortPlugin_SortPlugin_value_lambda_3_lambda_56
pub fn p_SortPlugin_SortPlugin_value_lambda_3_lambda_56(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_key: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_keys = V::Undef;
    let v_keys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_keys) };
    return Ok((adapters::lib_method("immutable.includes", &[v_keys.clone(), v_key.clone()], "keys.includes")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SortPlugin_SortPlugin_value_lambda_3_lambda_57 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SortPlugin_SortPlugin_value_lambda_3_lambda_57(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SortPlugin_SortPlugin_value_lambda_3_lambda_57(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_properties: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    let mut v_port_1 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("properties"), v_key.clone()])], "schema.getIn")?);
    return Ok((adapters::lib_method("immutable.set", &[v_properties.clone(), v_key.clone(), v_port_1.clone()], "properties.set")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SortPlugin_SortPlugin_value_lambda_3_lambda_57 (packages/json-schema/src/SortPlugin/SortPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/SortPlugin/SortPlugin.ts:18#SortPlugin_SortPlugin_value_lambda_3_lambda_57
pub fn p_SortPlugin_SortPlugin_value_lambda_3_lambda_57(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_properties: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    let mut v_port_1 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("properties"), v_key.clone()])], "schema.getIn")?);
    return Ok((adapters::lib_method("immutable.set", &[v_properties.clone(), v_key.clone(), v_port_1.clone()], "properties.set")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_11_lambda_58 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_11_lambda_58(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_11_lambda_58(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_keyword: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    return Ok((adapters::im_has(&v_schema, &v_keyword, "schema.has")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_11_lambda_58 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:173#StandardValidators_standardValidators_value_lambda_11_lambda_58
pub fn p_StandardValidators_standardValidators_value_lambda_11_lambda_58(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_keyword: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    return Ok((adapters::im_has(&v_schema, &v_keyword, "schema.has")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_12_lambda_59 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_12_lambda_59(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_12_lambda_59(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_keyword: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    return Ok((adapters::im_has(&v_schema, &v_keyword, "schema.has")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_12_lambda_59 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:183#StandardValidators_standardValidators_value_lambda_12_lambda_59
pub fn p_StandardValidators_standardValidators_value_lambda_12_lambda_59(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_keyword: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    return Ok((adapters::im_has(&v_schema, &v_keyword, "schema.has")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_13_lambda_60 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_13_lambda_60(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_13_lambda_60(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_keyword: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    return Ok((adapters::im_has(&v_schema, &v_keyword, "schema.has")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_13_lambda_60 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:193#StandardValidators_standardValidators_value_lambda_13_lambda_60
pub fn p_StandardValidators_standardValidators_value_lambda_13_lambda_60(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_keyword: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    return Ok((adapters::im_has(&v_schema, &v_keyword, "schema.has")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_14_lambda_61 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_14_lambda_61(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_14_lambda_61(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_keyword: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    return Ok((adapters::im_has(&v_schema, &v_keyword, "schema.has")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_14_lambda_61 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:203#StandardValidators_standardValidators_value_lambda_14_lambda_61
pub fn p_StandardValidators_standardValidators_value_lambda_14_lambda_61(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_keyword: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    return Ok((adapters::im_has(&v_schema, &v_keyword, "schema.has")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_15_lambda_62 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_15_lambda_62(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_15_lambda_62(bound, a_0)); }
    let v_requiredKey: &V = a_0;
    let mut ao_h_value = V::Undef;
    let v_value: &V = bound_lent(bound, 0, &mut ao_h_value);
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = None;
    let mut g_params = crate::rt::Lv::undef();
    { let x = bound_arg(bound, 1); match R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(&x) { Some(r) => { t_params = Some(r); } None => { t_params = None; *g_params = x; } } }
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_r_5 = crate::rt::Lv::undef();
    let mut v_called_2 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::im_has(&v_value, &v_requiredKey, "value.has")?))) {
        crate::rt::put_v(&mut *v_r_4, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?)], [crate::lit!("required")])], p_toPointer_toPointer)?);
        if (kind_is(&*v_r_4, "error")) {
            return Ok(v_r_4.clone());
        } else {
            crate::rt::put_v(&mut *v_r_5, traced("toPointer_toPointer", &[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_5, "error")) {
                return Ok(v_r_5.clone());
            } else {
                crate::rt::put_v(&mut *v_called_2, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("required-not-set")), ("keywordLocation", v_r_4.clone()), ("instanceLocation", v_r_5.clone()), ("context", obj_lit(vec![("requiredKey", v_requiredKey.clone())]))])], false, false, "params.output.addError")?);
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_15_lambda_62 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:235#StandardValidators_standardValidators_value_lambda_15_lambda_62
pub fn p_StandardValidators_standardValidators_value_lambda_15_lambda_62(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_StandardValidators_standardValidators_value_lambda_15_lambda_62(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_requiredKey: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_value) };
    let mut ao_h_params = V::Undef;
    let v_params: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_params) };
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_r_5 = crate::rt::Lv::undef();
    let mut v_called_2 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::im_has(&v_value, &v_requiredKey, "value.has")?))) {
        crate::rt::put_v(&mut *v_r_4, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[member_lit(&v_params, "keywordLocation")?], "params.keywordLocation")?)], [crate::lit!("required")])], p_toPointer_toPointer)?);
        if (kind_is(&*v_r_4, "error")) {
            return Ok(v_r_4.clone());
        } else {
            crate::rt::put_v(&mut *v_r_5, traced("toPointer_toPointer", &[member_lit(&v_params, "instanceLocation")?], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_5, "error")) {
                return Ok(v_r_5.clone());
            } else {
                crate::rt::put_v(&mut *v_called_2, method_call(&member_lit(&v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("required-not-set")), ("keywordLocation", v_r_4.clone()), ("instanceLocation", v_r_5.clone()), ("context", obj_lit(vec![("requiredKey", v_requiredKey.clone())]))])], false, false, "params.output.addError")?);
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_15_lambda_63 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_15_lambda_63(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_15_lambda_63(bound, a_0)); }
    let v_requiredKey: &V = a_0;
    let mut ao_h_value = V::Undef;
    let v_value: &V = bound_lent(bound, 0, &mut ao_h_value);
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = None;
    let mut g_params = crate::rt::Lv::undef();
    { let x = bound_arg(bound, 1); match R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(&x) { Some(r) => { t_params = Some(r); } None => { t_params = None; *g_params = x; } } }
    let mut v_r_3 = crate::rt::Lv::undef();
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_called_1 = crate::rt::Lv::undef();
    if truthy(&not(&has_own(&v_value, &v_requiredKey)?)) {
        crate::rt::put_v(&mut *v_r_3, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?)], [crate::lit!("required")])], p_toPointer_toPointer)?);
        if (kind_is(&*v_r_3, "error")) {
            return Ok(v_r_3.clone());
        } else {
            crate::rt::put_v(&mut *v_r_4, traced("toPointer_toPointer", &[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_4, "error")) {
                return Ok(v_r_4.clone());
            } else {
                crate::rt::put_v(&mut *v_called_1, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("required-not-set")), ("keywordLocation", v_r_3.clone()), ("instanceLocation", v_r_4.clone()), ("context", obj_lit(vec![("requiredKey", v_requiredKey.clone())]))])], false, false, "params.output.addError")?);
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_15_lambda_63 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:246#StandardValidators_standardValidators_value_lambda_15_lambda_63
pub fn p_StandardValidators_standardValidators_value_lambda_15_lambda_63(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_StandardValidators_standardValidators_value_lambda_15_lambda_63(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_requiredKey: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_value) };
    let mut ao_h_params = V::Undef;
    let v_params: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_params) };
    let mut v_r_3 = crate::rt::Lv::undef();
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_called_1 = crate::rt::Lv::undef();
    if truthy(&not(&has_own(&v_value, &v_requiredKey)?)) {
        crate::rt::put_v(&mut *v_r_3, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[member_lit(&v_params, "keywordLocation")?], "params.keywordLocation")?)], [crate::lit!("required")])], p_toPointer_toPointer)?);
        if (kind_is(&*v_r_3, "error")) {
            return Ok(v_r_3.clone());
        } else {
            crate::rt::put_v(&mut *v_r_4, traced("toPointer_toPointer", &[member_lit(&v_params, "instanceLocation")?], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_4, "error")) {
                return Ok(v_r_4.clone());
            } else {
                crate::rt::put_v(&mut *v_called_1, method_call(&member_lit(&v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("required-not-set")), ("keywordLocation", v_r_3.clone()), ("instanceLocation", v_r_4.clone()), ("context", obj_lit(vec![("requiredKey", v_requiredKey.clone())]))])], false, false, "params.output.addError")?);
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_15_lambda_64 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_15_lambda_64(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_15_lambda_64(bound, a_0)); }
    let v_requiredKey: &V = a_0;
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = None;
    let mut g_params = crate::rt::Lv::undef();
    { let x = bound_arg(bound, 0); match R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(&x) { Some(r) => { t_params = Some(r); } None => { t_params = None; *g_params = x; } } }
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_called_1 = crate::rt::Lv::undef();
    let mut v_r_3 = crate::rt::Lv::of(traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?)], [crate::lit!("required")])], p_toPointer_toPointer)?);
    if (kind_is(&*v_r_3, "error")) {
        return Ok(v_r_3.clone());
    } else {
        crate::rt::put_v(&mut *v_r_4, traced("toPointer_toPointer", &[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], p_toPointer_toPointer)?);
        if (kind_is(&*v_r_4, "error")) {
            return Ok(v_r_4.clone());
        } else {
            crate::rt::put_v(&mut *v_called_1, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("required-not-set")), ("keywordLocation", v_r_3.clone()), ("instanceLocation", v_r_4.clone()), ("context", obj_lit(vec![("requiredKey", v_requiredKey.clone())]))])], false, false, "params.output.addError")?);
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_15_lambda_64 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:257#StandardValidators_standardValidators_value_lambda_15_lambda_64
pub fn p_StandardValidators_standardValidators_value_lambda_15_lambda_64(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_StandardValidators_standardValidators_value_lambda_15_lambda_64(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_requiredKey: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_params = V::Undef;
    let v_params: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_params) };
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_called_1 = crate::rt::Lv::undef();
    let mut v_r_3 = crate::rt::Lv::of(traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[member_lit(&v_params, "keywordLocation")?], "params.keywordLocation")?)], [crate::lit!("required")])], p_toPointer_toPointer)?);
    if (kind_is(&*v_r_3, "error")) {
        return Ok(v_r_3.clone());
    } else {
        crate::rt::put_v(&mut *v_r_4, traced("toPointer_toPointer", &[member_lit(&v_params, "instanceLocation")?], p_toPointer_toPointer)?);
        if (kind_is(&*v_r_4, "error")) {
            return Ok(v_r_4.clone());
        } else {
            crate::rt::put_v(&mut *v_called_1, method_call(&member_lit(&v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("required-not-set")), ("keywordLocation", v_r_3.clone()), ("instanceLocation", v_r_4.clone()), ("context", obj_lit(vec![("requiredKey", v_requiredKey.clone())]))])], false, false, "params.output.addError")?);
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_16_lambda_65 (&std::rc::Rc<R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_16_lambda_65(bound: &[V], a_0: &std::rc::Rc<R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_16_lambda_65(bound, a_0)); }
    let mut t_result: Option<std::rc::Rc<R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation>> = Some(a_0.clone());
    let mut g_result = crate::rt::Lv::undef();
    let mut ao_h_value = V::Undef;
    let v_value: &V = bound_lent(bound, 0, &mut ao_h_value);
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = None;
    let mut g_params = crate::rt::Lv::undef();
    { let x = bound_arg(bound, 1); match R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(&x) { Some(r) => { t_params = Some(r); } None => { t_params = None; *g_params = x; } } }
    let mut v_port_4 = crate::rt::Lv::undef();
    let mut v_called_3 = crate::rt::Lv::undef();
    let mut v_key = crate::rt::Lv::undef();
    let mut v_called_8 = crate::rt::Lv::undef();
    let mut v_keys = crate::rt::Lv::of((adapters::lib_method("immutable.keys", &[v_value.clone()], "value.keys")?));
    let mut v_opt_2 = crate::rt::Lv::of((match &t_result { Some(r) => r.f_context.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_result, "context")? }));
    let mut v_evaluatedProperties = crate::rt::Lv::of((if ((strict_eq(&*v_opt_2, &V::Null)) || matches!(*v_opt_2, V::Undef)) { V::Undef } else { member_lit(&*v_opt_2, "evaluatedProperties")? }));
    if !(truthy(&*v_evaluatedProperties)) {
        crate::rt::put_v(&mut *v_port_4, adapters::port("js.Array.from", &[v_keys.clone()], "Array.from")?);
        crate::rt::put_v(&mut *v_called_3, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("unevaluated-property")), ("context", obj_lit(vec![("keys", v_port_4.clone())]))])], false, false, "params.output.addError")?);
        return Ok(V::Undef);
    } else {
        let mut ao_it_port_5 = adapters::for_of(&[v_keys.clone()], "keys")?;
        while let Some(ao_x) = ao_it_port_5.next_value()? {
            crate::rt::put_v(&mut *v_key, ao_x);
            if !(truthy(&(adapters::im_has(&*v_evaluatedProperties, &*v_key, "evaluatedProperties.has")?))) {
                crate::rt::put_v(&mut *v_called_8, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("unevaluated-property")), ("context", obj_lit(vec![("key", v_key.clone())]))])], false, false, "params.output.addError")?);
            } else {
                continue;
            }
            break;
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_16_lambda_65 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:276#StandardValidators_standardValidators_value_lambda_16_lambda_65
pub fn p_StandardValidators_standardValidators_value_lambda_16_lambda_65(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            let Some(a_0) = R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_StandardValidators_standardValidators_value_lambda_16_lambda_65(bound, &a_0);
        }
    }
    let v_result: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_value) };
    let mut ao_h_params = V::Undef;
    let v_params: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_params) };
    let mut v_port_4 = crate::rt::Lv::undef();
    let mut v_called_3 = crate::rt::Lv::undef();
    let mut v_key = crate::rt::Lv::undef();
    let mut v_called_8 = crate::rt::Lv::undef();
    let mut v_keys = crate::rt::Lv::of((adapters::lib_method("immutable.keys", &[v_value.clone()], "value.keys")?));
    let mut v_opt_2 = crate::rt::Lv::of(member_lit(&v_result, "context")?);
    let mut v_evaluatedProperties = crate::rt::Lv::of((if ((strict_eq(&*v_opt_2, &V::Null)) || matches!(*v_opt_2, V::Undef)) { V::Undef } else { member_lit(&*v_opt_2, "evaluatedProperties")? }));
    if !(truthy(&*v_evaluatedProperties)) {
        crate::rt::put_v(&mut *v_port_4, adapters::port("js.Array.from", &[v_keys.clone()], "Array.from")?);
        crate::rt::put_v(&mut *v_called_3, method_call(&member_lit(&v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("unevaluated-property")), ("context", obj_lit(vec![("keys", v_port_4.clone())]))])], false, false, "params.output.addError")?);
        return Ok(V::Undef);
    } else {
        let mut ao_it_port_5 = adapters::for_of(&[v_keys.clone()], "keys")?;
        while let Some(ao_x) = ao_it_port_5.next_value()? {
            crate::rt::put_v(&mut *v_key, ao_x);
            if !(truthy(&(adapters::im_has(&*v_evaluatedProperties, &*v_key, "evaluatedProperties.has")?))) {
                crate::rt::put_v(&mut *v_called_8, method_call(&member_lit(&v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("unevaluated-property")), ("context", obj_lit(vec![("key", v_key.clone())]))])], false, false, "params.output.addError")?);
            } else {
                continue;
            }
            break;
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_19_lambda_66 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_19_lambda_66(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_19_lambda_66(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_err: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_output = V::Undef;
    let v_output: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_output) };
    return Ok((method_call(&v_output, &crate::lit!("addError"), &[v_err.clone()], false, false, "output.addError")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_19_lambda_66 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:432#StandardValidators_standardValidators_value_lambda_19_lambda_66
pub fn p_StandardValidators_standardValidators_value_lambda_19_lambda_66(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_err: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_output = V::Undef;
    let v_output: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_output) };
    return Ok((method_call(&v_output, &crate::lit!("addError"), &[v_err.clone()], false, false, "output.addError")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_20_lambda_67 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_20_lambda_67(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_20_lambda_67(bound, a_0)); }
    let v_key: &V = a_0;
    let mut ao_h_dependencies = V::Undef;
    let v_dependencies: &V = bound_lent(bound, 0, &mut ao_h_dependencies);
    let mut ao_h_dependentSchemas = V::Undef;
    let v_dependentSchemas: &V = bound_lent(bound, 1, &mut ao_h_dependentSchemas);
    let mut ao_h_dependentRequired = V::Undef;
    let v_dependentRequired: &V = bound_lent(bound, 2, &mut ao_h_dependentRequired);
    let mut ao_h_value = V::Undef;
    let v_value: &V = bound_lent(bound, 3, &mut ao_h_value);
    let mut ao_h_applied = V::Undef;
    let v_applied: &V = bound_lent(bound, 4, &mut ao_h_applied);
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = None;
    let mut g_params = crate::rt::Lv::undef();
    { let x = bound_arg(bound, 5); match R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(&x) { Some(r) => { t_params = Some(r); } None => { t_params = None; *g_params = x; } } }
    let mut v_t_2 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_called_10 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_t_14 = crate::rt::Lv::undef();
    let mut v_called_13 = crate::rt::Lv::undef();
    let mut v_called_16 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    let mut t_called_11: Option<std::rc::Rc<R_ValidatorValidator_ValidErrorsApplied>> = None;
    let mut g_called_11 = crate::rt::Lv::undef();
    let mut t_result: Option<std::rc::Rc<R_ValidatorValidator_ValidErrorsApplied>> = None;
    let mut g_result = crate::rt::Lv::undef();
    if (truthy(&v_dependencies)) {
        crate::rt::put_v(&mut *v_t_2, (adapters::im_get(&v_dependencies, &v_key, "dependencies.get")?));
    } else {
        crate::rt::put_v(&mut *v_t_2, V::Undef);
    }
    let mut v_key_dependencies = crate::rt::Lv::of(v_t_2.clone());
    if (truthy(&v_dependentSchemas)) {
        crate::rt::put_v(&mut *v_t_5, (adapters::im_get(&v_dependentSchemas, &v_key, "dependentSchemas.get")?));
    } else {
        crate::rt::put_v(&mut *v_t_5, (if (truthy(&(adapters::is_map_of(&*v_key_dependencies)?))) { v_key_dependencies.clone() } else { V::Undef }));
    }
    let mut v_key_dependentSchemas = crate::rt::Lv::of(v_t_5.clone());
    if (truthy(&v_dependentRequired)) {
        crate::rt::put_v(&mut *v_t_8, (adapters::im_get(&v_dependentRequired, &v_key, "dependentRequired.get")?));
    } else {
        crate::rt::put_v(&mut *v_t_8, (if (truthy(&(adapters::is_list_of(&*v_key_dependencies)?))) { v_key_dependencies.clone() } else { V::Undef }));
    }
    let mut v_key_dependentRequired = crate::rt::Lv::of(v_t_8.clone());
    if truthy(&not(&is_undefined(&(adapters::im_get(&v_value, &v_key, "value.get")?)))) {
        if (truthy(&*v_key_dependentSchemas)) {
            crate::rt::put_v(&mut *v_called_10, method_call(&v_applied, &crate::lit!("push"), &[v_key_dependentSchemas.clone()], false, false, "applied.push")?);
            crate::rt::put_v(&mut *v_port_12, adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?);
            { let x = (match &t_params { Some(rb2) => (match crate::rt::typed_entry(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), 3009818340) { Some((e, b)) => { let ao_a0: &V = &*v_key_dependentSchemas; if crate::rt::typed_skips(&(match &t_params { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "validate")? }), ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R>(e) }; t(b, ao_a0, &v_value, &{ let s0 = concat_then(&[v_port_12.clone()], [crate::lit!("dependentRequired")]); let s1 = arr(vec![]); let s2 = V::Undef; let s3 = V::Undef; let mut r: R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey { f_keywordLocation: Some(s0), f_instanceLocation: Some(s1), f_instanceKey: Some(s2), f_output: (*rb2).f_output.clone(), f_context: (*rb2).f_context.clone(), f_validate: (*rb2).f_validate.clone(), f_recursive: (*rb2).f_recursive.clone(), f_parentSchema: Some(s3), extra: (*rb2).extra.clone(), order: crate::rt::order_add(&(*rb2).order, &[0, 1, 2, 7]), ..Default::default() }; std::rc::Rc::new(r) }) } } None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_key_dependentSchemas.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_12.clone()], [crate::lit!("dependentRequired")])), ("instanceLocation", arr(vec![])), ("instanceKey", V::Undef), ("parentSchema", V::Undef)])?], false, false, "params.validate") }), None => method_call(&(match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), &crate::lit!("validate"), &[v_key_dependentSchemas.clone(), v_value.clone(), merge_then(&[(match &t_params { Some(r) => r.to_v(), None => g_params.clone() })], vec![("keywordLocation", concat_then(&[v_port_12.clone()], [crate::lit!("dependentRequired")])), ("instanceLocation", arr(vec![])), ("instanceKey", V::Undef), ("parentSchema", V::Undef)])?], false, false, "params.validate") })?; match R_ValidatorValidator_ValidErrorsApplied::from_v(&x) { Some(r) => { t_called_11 = Some(r); } None => { t_called_11 = None; *g_called_11 = x; } } }
            t_result = t_called_11.clone(); *g_result = g_called_11.clone();
            crate::rt::put_v(&mut *v_t_14, (match &t_result { Some(r) => r.f_applied.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_result, "applied")? }));
            crate::rt::put_v(&mut *v_called_13, crate::rt::push_items_or(&v_applied, &*v_t_14, "applied.push")?);
        }
        if (truthy(&*v_key_dependentRequired)) {
            crate::rt::put_v(&mut *v_called_16, method_call(&v_applied, &crate::lit!("push"), &[(adapters::port("immutable.Map", &[obj_lit(vec![("required", v_key_dependentRequired.clone())])], "Map")?)], false, false, "applied.push")?);
            crate::rt::put_v(&mut *v_port_18, adapters::lib_method("immutable.forEach", &[v_key_dependentRequired.clone(), crate::rt::with_typed(proc_value(p_StandardValidators_standardValidators_value_lambda_20_lambda_67_lambda_79, vec![v_value.clone(), (match &t_params { Some(r) => r.to_v(), None => g_params.clone() }), v_key.clone()], ""), 2209869151, t_StandardValidators_standardValidators_value_lambda_20_lambda_67_lambda_79 as usize)], "key_dependentRequired.forEach")?);
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_20_lambda_67 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:456#StandardValidators_standardValidators_value_lambda_20_lambda_67
pub fn p_StandardValidators_standardValidators_value_lambda_20_lambda_67(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_StandardValidators_standardValidators_value_lambda_20_lambda_67(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_key: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_dependencies = V::Undef;
    let v_dependencies: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_dependencies) };
    let mut ao_h_dependentSchemas = V::Undef;
    let v_dependentSchemas: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_dependentSchemas) };
    let mut ao_h_dependentRequired = V::Undef;
    let v_dependentRequired: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_dependentRequired) };
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_value) };
    let mut ao_h_applied = V::Undef;
    let v_applied: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_applied) };
    let mut ao_h_params = V::Undef;
    let v_params: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_params) };
    let mut v_t_2 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_called_10 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_t_14 = crate::rt::Lv::undef();
    let mut v_called_13 = crate::rt::Lv::undef();
    let mut v_called_16 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    if (truthy(&v_dependencies)) {
        crate::rt::put_v(&mut *v_t_2, (adapters::im_get(&v_dependencies, &v_key, "dependencies.get")?));
    } else {
        crate::rt::put_v(&mut *v_t_2, V::Undef);
    }
    let mut v_key_dependencies = crate::rt::Lv::of(v_t_2.clone());
    if (truthy(&v_dependentSchemas)) {
        crate::rt::put_v(&mut *v_t_5, (adapters::im_get(&v_dependentSchemas, &v_key, "dependentSchemas.get")?));
    } else {
        crate::rt::put_v(&mut *v_t_5, (if (truthy(&(adapters::is_map_of(&*v_key_dependencies)?))) { v_key_dependencies.clone() } else { V::Undef }));
    }
    let mut v_key_dependentSchemas = crate::rt::Lv::of(v_t_5.clone());
    if (truthy(&v_dependentRequired)) {
        crate::rt::put_v(&mut *v_t_8, (adapters::im_get(&v_dependentRequired, &v_key, "dependentRequired.get")?));
    } else {
        crate::rt::put_v(&mut *v_t_8, (if (truthy(&(adapters::is_list_of(&*v_key_dependencies)?))) { v_key_dependencies.clone() } else { V::Undef }));
    }
    let mut v_key_dependentRequired = crate::rt::Lv::of(v_t_8.clone());
    if truthy(&not(&is_undefined(&(adapters::im_get(&v_value, &v_key, "value.get")?)))) {
        if (truthy(&*v_key_dependentSchemas)) {
            crate::rt::put_v(&mut *v_called_10, method_call(&v_applied, &crate::lit!("push"), &[v_key_dependentSchemas.clone()], false, false, "applied.push")?);
            crate::rt::put_v(&mut *v_port_12, adapters::spread_src(&[member_lit(&v_params, "keywordLocation")?], "params.keywordLocation")?);
            crate::rt::put_v(&mut *v_t_14, member_lit(&((method_call(&v_params, &crate::lit!("validate"), &[v_key_dependentSchemas.clone(), v_value.clone(), merge_then(&[v_params.clone()], vec![("keywordLocation", concat_then(&[v_port_12.clone()], [crate::lit!("dependentRequired")])), ("instanceLocation", arr(vec![])), ("instanceKey", V::Undef), ("parentSchema", V::Undef)])?], false, false, "params.validate")?)), "applied")?);
            crate::rt::put_v(&mut *v_called_13, crate::rt::push_items_or(&v_applied, &*v_t_14, "applied.push")?);
        }
        if (truthy(&*v_key_dependentRequired)) {
            crate::rt::put_v(&mut *v_called_16, method_call(&v_applied, &crate::lit!("push"), &[(adapters::port("immutable.Map", &[obj_lit(vec![("required", v_key_dependentRequired.clone())])], "Map")?)], false, false, "applied.push")?);
            crate::rt::put_v(&mut *v_port_18, adapters::lib_method("immutable.forEach", &[v_key_dependentRequired.clone(), crate::rt::with_typed(proc_value(p_StandardValidators_standardValidators_value_lambda_20_lambda_67_lambda_79, vec![v_value.clone(), v_params.clone(), v_key.clone()], ""), 2209869151, t_StandardValidators_standardValidators_value_lambda_20_lambda_67_lambda_79 as usize)], "key_dependentRequired.forEach")?);
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Validator_registerToJSON (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Validator_registerToJSON(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Validator_registerToJSON(bound, a_0, a_1)); }
    let v_register: &V = a_0;
    let v_validators: &V = a_1;
    let mut v_acc_2 = crate::rt::Lv::undef();
    let mut v_i_1 = crate::rt::Lv::undef();
    let mut v_validatorFns = crate::rt::Lv::undef();
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_called_7 = crate::rt::Lv::undef();
    let mut t_r_5: Option<std::rc::Rc<R_ValidatormapToObject>> = None;
    let mut g_r_5 = crate::rt::Lv::undef();
    if (!(kind_is(&v_validators, "list")) && !(kind_is(&property(&v_validators, &crate::lit!("map"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("validators.map is not a function")], "validators.map")?));
    } else {
        crate::rt::put_v(&mut *v_acc_2, arr(vec![]));
        crate::rt::put_v(&mut *v_i_1, n(1.0_f64));
        while truthy(&compare("le", &*v_i_1, &count(&coalesce(&v_validators, &arr(vec![])))?)?) {
            append_in_place(&mut *v_acc_2, &[member_lit(&(at(&v_validators, &*v_i_1)?), "validate")?])?;
            *v_i_1 = add(&*v_i_1, &n(1.0_f64))?;
        }
        crate::rt::put_v(&mut *v_validatorFns, v_acc_2.clone());
        crate::rt::put_v(&mut *v_r_4, t_Validator_serializeValidatorsArray(&[], &*v_validatorFns)?);
        { let x = t_Validator_mapToObject(&[], &member_lit(&v_register, "valueHandlers")?, &*v_r_4)?; match R_ValidatormapToObject::from_v(&x) { Some(r) => { t_r_5 = Some(r); } None => { t_r_5 = None; *g_r_5 = x; } } }
        crate::rt::put_v(&mut *v_called_7, call_text(&(t_Validator_serializeValidatorsArray(&[], &*v_validatorFns)?), &[member_lit(&v_register, "handlers")?], "r_6")?);
        return Ok(obj_lit(vec![("valueHandlers", (match &t_r_5 { Some(r) => r.to_v(), None => g_r_5.clone() })), ("handlers", v_called_7.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// registerToJSON (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:246#registerToJSON
pub fn p_Validator_registerToJSON(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = Some(args.get(0).unwrap_or(&V::Undef).clone()) else { break 'typed; };
            let Some(a_1) = Some(args.get(1).unwrap_or(&V::Undef).clone()) else { break 'typed; };
            return t_Validator_registerToJSON(bound, &a_0, &a_1);
        }
    }
    let v_register = args.get(0).unwrap_or(&V::Undef);
    let v_validators = args.get(1).unwrap_or(&V::Undef);
    let mut v_acc_2 = crate::rt::Lv::undef();
    let mut v_i_1 = crate::rt::Lv::undef();
    let mut v_validatorFns = crate::rt::Lv::undef();
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_r_5 = crate::rt::Lv::undef();
    let mut v_called_7 = crate::rt::Lv::undef();
    if (!(kind_is(v_validators, "list")) && !(kind_is(&property(v_validators, &crate::lit!("map"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("validators.map is not a function")], "validators.map")?));
    } else {
        crate::rt::put_v(&mut *v_acc_2, arr(vec![]));
        crate::rt::put_v(&mut *v_i_1, n(1.0_f64));
        while truthy(&compare("le", &*v_i_1, &count(&coalesce(v_validators, &arr(vec![])))?)?) {
            append_in_place(&mut *v_acc_2, &[member_lit(&(at(v_validators, &*v_i_1)?), "validate")?])?;
            *v_i_1 = add(&*v_i_1, &n(1.0_f64))?;
        }
        crate::rt::put_v(&mut *v_validatorFns, v_acc_2.clone());
        crate::rt::put_v(&mut *v_r_4, p_Validator_serializeValidatorsArray(&[], &[v_validatorFns.clone()])?);
        crate::rt::put_v(&mut *v_r_5, p_Validator_mapToObject(&[], &[member_lit(v_register, "valueHandlers")?, v_r_4.clone()])?);
        crate::rt::put_v(&mut *v_called_7, call_text(&(p_Validator_serializeValidatorsArray(&[], &[v_validatorFns.clone()])?), &[member_lit(v_register, "handlers")?], "r_6")?);
        return Ok(obj_lit(vec![("valueHandlers", v_r_5.clone()), ("handlers", v_called_7.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getLCM (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:37#getLCM
pub fn p_ValidatorPlugin_getLCM(bound: &[V], args: &[V]) -> R {
    let v_a = args.get(0).unwrap_or(&V::Undef);
    let v_b = args.get(1).unwrap_or(&V::Undef);
    let mut v_left_2 = crate::rt::Lv::of(arith("mul", v_a, v_b)?);
    let mut v_r_1 = crate::rt::Lv::of(p_ValidatorPlugin_getGCD(&[], &[(*v_a).clone(), (*v_b).clone()])?);
    if (kind_is(&*v_r_1, "error")) {
        return Ok(v_r_1.clone());
    } else {
        return Ok((match (&*v_left_2, &*v_r_1,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) / (*scalar_1))), _ => arith("div", &*v_left_2, &*v_r_1)? }));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// findMax (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:8#findMax
pub fn p_ValidatorPlugin_findMax(bound: &[V], args: &[V]) -> R {
    let v_currentVal = args.get(0).unwrap_or(&V::Undef);
    let v_newVal = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_2 = crate::rt::Lv::undef();
    if (type_is(v_newVal, "number")) {
        if (type_is(v_currentVal, "number")) {
            crate::rt::put_v(&mut *v_t_2, (adapters::port("js.Math.max", &[(*v_currentVal).clone(), (*v_newVal).clone()], "Math.max")?));
        } else {
            crate::rt::put_v(&mut *v_t_2, (*v_newVal).clone());
        }
        return Ok(v_t_2.clone());
    } else {
        return Ok((*v_currentVal).clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// findMin (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:16#findMin
pub fn p_ValidatorPlugin_findMin(bound: &[V], args: &[V]) -> R {
    let v_currentVal = args.get(0).unwrap_or(&V::Undef);
    let v_newVal = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_2 = crate::rt::Lv::undef();
    if (type_is(v_newVal, "number")) {
        if (type_is(v_currentVal, "number")) {
            crate::rt::put_v(&mut *v_t_2, (adapters::port("js.Math.min", &[(*v_currentVal).clone(), (*v_newVal).clone()], "Math.min")?));
        } else {
            crate::rt::put_v(&mut *v_t_2, (*v_newVal).clone());
        }
        return Ok(v_t_2.clone());
    } else {
        return Ok((*v_currentVal).clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ValidatorPlugin_mergeSchemas_lambda_26_lambda_68 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ValidatorPlugin_mergeSchemas_lambda_26_lambda_68(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ValidatorPlugin_mergeSchemas_lambda_26_lambda_68(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_subSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_propKey: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_scope_2 = V::Undef;
    let v_scope_2: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_2) };
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    if (truthy(&(adapters::im_has(&(member_lit(&v_scope_2, "newProperties")?), &v_propKey, "newProperties.has")?))) {
        crate::rt::put_v(&mut *v_port_2, adapters::lib_method("immutable.updateIn", &[member_lit(&v_scope_2, "newProperties")?, arr(vec![v_propKey.clone(), crate::lit!("allOf")]), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_68_lambda_80, vec![v_subSchema.clone()], "")], "newProperties.updateIn")?);
        let _ = put(&v_scope_2, &crate::lit!("newProperties"), v_port_2.clone()).map(|_| V::Null)?;
    } else {
        crate::rt::put_v(&mut *v_port_3, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "newProperties")?, v_propKey.clone(), v_subSchema.clone()], "newProperties.set")?);
        let _ = put(&v_scope_2, &crate::lit!("newProperties"), v_port_3.clone()).map(|_| V::Null)?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ValidatorPlugin_mergeSchemas_lambda_26_lambda_68 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:197#ValidatorPlugin_mergeSchemas_lambda_26_lambda_68
pub fn p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_68(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_subSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_propKey: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_scope_2 = V::Undef;
    let v_scope_2: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_2) };
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    if (truthy(&(adapters::im_has(&(member_lit(&v_scope_2, "newProperties")?), &v_propKey, "newProperties.has")?))) {
        crate::rt::put_v(&mut *v_port_2, adapters::lib_method("immutable.updateIn", &[member_lit(&v_scope_2, "newProperties")?, arr(vec![v_propKey.clone(), crate::lit!("allOf")]), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_68_lambda_80, vec![v_subSchema.clone()], "")], "newProperties.updateIn")?);
        let _ = put(&v_scope_2, &crate::lit!("newProperties"), v_port_2.clone()).map(|_| V::Null)?;
    } else {
        crate::rt::put_v(&mut *v_port_3, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "newProperties")?, v_propKey.clone(), v_subSchema.clone()], "newProperties.set")?);
        let _ = put(&v_scope_2, &crate::lit!("newProperties"), v_port_3.clone()).map(|_| V::Null)?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ValidatorPlugin_mergeSchemas_lambda_26_lambda_69 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ValidatorPlugin_mergeSchemas_lambda_26_lambda_69(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ValidatorPlugin_mergeSchemas_lambda_26_lambda_69(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_subSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_pattern: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_scope_2 = V::Undef;
    let v_scope_2: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_2) };
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    if (truthy(&(adapters::im_has(&(member_lit(&v_scope_2, "newPatterns")?), &v_pattern, "newPatterns.has")?))) {
        crate::rt::put_v(&mut *v_port_2, adapters::lib_method("immutable.updateIn", &[member_lit(&v_scope_2, "newPatterns")?, arr(vec![v_pattern.clone(), crate::lit!("allOf")]), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_69_lambda_81, vec![v_subSchema.clone()], "")], "newPatterns.updateIn")?);
        let _ = put(&v_scope_2, &crate::lit!("newPatterns"), v_port_2.clone()).map(|_| V::Null)?;
    } else {
        crate::rt::put_v(&mut *v_port_3, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "newPatterns")?, v_pattern.clone(), v_subSchema.clone()], "newPatterns.set")?);
        let _ = put(&v_scope_2, &crate::lit!("newPatterns"), v_port_3.clone()).map(|_| V::Null)?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ValidatorPlugin_mergeSchemas_lambda_26_lambda_69 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:217#ValidatorPlugin_mergeSchemas_lambda_26_lambda_69
pub fn p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_69(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_subSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_pattern: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_scope_2 = V::Undef;
    let v_scope_2: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_2) };
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    if (truthy(&(adapters::im_has(&(member_lit(&v_scope_2, "newPatterns")?), &v_pattern, "newPatterns.has")?))) {
        crate::rt::put_v(&mut *v_port_2, adapters::lib_method("immutable.updateIn", &[member_lit(&v_scope_2, "newPatterns")?, arr(vec![v_pattern.clone(), crate::lit!("allOf")]), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_69_lambda_81, vec![v_subSchema.clone()], "")], "newPatterns.updateIn")?);
        let _ = put(&v_scope_2, &crate::lit!("newPatterns"), v_port_2.clone()).map(|_| V::Null)?;
    } else {
        crate::rt::put_v(&mut *v_port_3, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "newPatterns")?, v_pattern.clone(), v_subSchema.clone()], "newPatterns.set")?);
        let _ = put(&v_scope_2, &crate::lit!("newPatterns"), v_port_3.clone()).map(|_| V::Null)?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ValidatorPlugin_mergeSchemas_lambda_26_lambda_70 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ValidatorPlugin_mergeSchemas_lambda_26_lambda_70(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ValidatorPlugin_mergeSchemas_lambda_26_lambda_70(bound, a_0, a_1)); }
    crate::rt::reuse_call_with(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_70_site(), bound, || [a_0.clone(), a_1.clone()], usize::MAX, "", || false, |_, _| t_ValidatorPlugin_mergeSchemas_lambda_26_lambda_70_run(bound, a_0, a_1))
}
fn t_ValidatorPlugin_mergeSchemas_lambda_26_lambda_70_run(bound: &[V], a_0: &V, a_1: &V) -> R {
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_baseItem: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_idx: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_value) };
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_appliedItem = crate::rt::Lv::of((adapters::im_get(&v_value, &v_idx, "value.get")?));
    if (truthy(&*v_appliedItem)) {
        crate::rt::put_v(&mut *v_t_4, (adapters::port("immutable.OrderedMap", &[obj_lit(vec![("allOf", (adapters::port("immutable.List", &[arr(vec![v_baseItem.clone(), v_appliedItem.clone()])], "List")?))])], "OrderedMap")?));
    } else {
        crate::rt::put_v(&mut *v_t_4, v_baseItem.clone());
    }
    return Ok(v_t_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ValidatorPlugin_mergeSchemas_lambda_26_lambda_70 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:238#ValidatorPlugin_mergeSchemas_lambda_26_lambda_70
fn p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_70_site() -> usize { static SITE: u8 = 0; &SITE as *const u8 as usize }
pub fn p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_70(bound: &[V], args: &[V]) -> R {
    crate::rt::reuse_call(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_70_site(), bound, args, usize::MAX, "", p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_70_run)
}
fn p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_70_run(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_baseItem: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_idx: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_value) };
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_appliedItem = crate::rt::Lv::of((adapters::im_get(&v_value, &v_idx, "value.get")?));
    if (truthy(&*v_appliedItem)) {
        crate::rt::put_v(&mut *v_t_4, (adapters::port("immutable.OrderedMap", &[obj_lit(vec![("allOf", (adapters::port("immutable.List", &[arr(vec![v_baseItem.clone(), v_appliedItem.clone()])], "List")?))])], "OrderedMap")?));
    } else {
        crate::rt::put_v(&mut *v_t_4, v_baseItem.clone());
    }
    return Ok(v_t_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ValidatorPlugin_mergeSchemas_lambda_26_lambda_71 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ValidatorPlugin_mergeSchemas_lambda_26_lambda_71(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ValidatorPlugin_mergeSchemas_lambda_26_lambda_71(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_allOf = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_value) };
    if matches!(v_allOf, V::Undef) {
        crate::rt::put_v(&mut v_allOf, (adapters::port("immutable.List", &[], "List")?));
    }
    let mut v_port_2 = crate::rt::Lv::of(adapters::port("immutable.OrderedMap", &[obj_lit(vec![("const", v_value.clone())])], "OrderedMap")?);
    return Ok((adapters::lib_method("immutable.push", &[v_allOf.clone(), v_port_2.clone()], "allOf.push")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ValidatorPlugin_mergeSchemas_lambda_26_lambda_71 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:280#ValidatorPlugin_mergeSchemas_lambda_26_lambda_71
pub fn p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_71(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut v_allOf = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_value) };
    if matches!(v_allOf, V::Undef) {
        crate::rt::put_v(&mut v_allOf, (adapters::port("immutable.List", &[], "List")?));
    }
    let mut v_port_2 = crate::rt::Lv::of(adapters::port("immutable.OrderedMap", &[obj_lit(vec![("const", v_value.clone())])], "OrderedMap")?);
    return Ok((adapters::lib_method("immutable.push", &[v_allOf.clone(), v_port_2.clone()], "allOf.push")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ArrayValidator_findDuplicates_lambda_72 (&std::rc::Rc<R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ArrayValidator_findDuplicates_lambda_72(bound: &[V], a_0: &std::rc::Rc<R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ArrayValidator_findDuplicates_lambda_72(bound, a_0)); }
    let mut t_i: Option<std::rc::Rc<R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation>> = Some(a_0.clone());
    let mut g_i = crate::rt::Lv::undef();
    let mut ao_h_arr = V::Undef;
    let v_arr: &V = bound_lent(bound, 0, &mut ao_h_arr);
    return Ok(member(&v_arr, &(match &t_i { Some(r) => r.to_v(), None => g_i.clone() }))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ArrayValidator_findDuplicates_lambda_72 (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:26#ArrayValidator_findDuplicates_lambda_72
pub fn p_ArrayValidator_findDuplicates_lambda_72(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            let Some(a_0) = R_ArrayValidatorvalidateContains_ErrorKeywordLocationInstanceLocation::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ArrayValidator_findDuplicates_lambda_72(bound, &a_0);
        }
    }
    let v_i: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_arr = V::Undef;
    let v_arr: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_arr) };
    return Ok(member(&v_arr, &v_i)?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_73 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_73(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_73(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_keyword: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    return Ok((adapters::im_has(&v_schema, &v_keyword, "schema.has")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_73 (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:289#ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_73
pub fn p_ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_73(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_keyword: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    return Ok((adapters::im_has(&v_schema, &v_keyword, "schema.has")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/tests/mocks/ValidatorState.mock.ts:5#validator (made once)
pub fn p_ValidatorState_mock_validator_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ValidatorState_mock_validator_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ValidatorState_mock_validator_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_2, traced("Validator_Validator", &[(p_StandardValidators_standardValidators_value(&[], &[])?)], p_Validator_Validator)?);
        let _ = put(&v_app, &crate::lit!("ValidatorState_mock_validator_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ValidatorState_mock_validator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of StandardValidators_standardValidators_value_lambda_20_lambda_67_lambda_79 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_StandardValidators_standardValidators_value_lambda_20_lambda_67_lambda_79(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_StandardValidators_standardValidators_value_lambda_20_lambda_67_lambda_79(bound, a_0)); }
    let v_req: &V = a_0;
    let mut ao_h_value = V::Undef;
    let v_value: &V = bound_lent(bound, 0, &mut ao_h_value);
    let mut t_params: Option<std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>> = None;
    let mut g_params = crate::rt::Lv::undef();
    { let x = bound_arg(bound, 1); match R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey::from_v(&x) { Some(r) => { t_params = Some(r); } None => { t_params = None; *g_params = x; } } }
    let mut ao_h_key = V::Undef;
    let v_key: &V = bound_lent(bound, 2, &mut ao_h_key);
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_r_5 = crate::rt::Lv::undef();
    let mut v_called_2 = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::im_get(&v_value, &v_req, "value.get")?);
    if matches!(*v_port_1, V::Undef) {
        crate::rt::put_v(&mut *v_r_4, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[(match &t_params { Some(r) => r.f_keywordLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "keywordLocation")? })], "params.keywordLocation")?)], [crate::lit!("dependentRequired"), v_key.clone()])], p_toPointer_toPointer)?);
        if (kind_is(&*v_r_4, "error")) {
            return Ok(v_r_4.clone());
        } else {
            crate::rt::put_v(&mut *v_r_5, traced("toPointer_toPointer", &[(match &t_params { Some(r) => r.f_instanceLocation.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "instanceLocation")? })], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_5, "error")) {
                return Ok(v_r_5.clone());
            } else {
                crate::rt::put_v(&mut *v_called_2, method_call(&(match &t_params { Some(r) => r.f_output.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_params, "output")? }), &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("required-not-set")), ("keywordLocation", v_r_4.clone()), ("instanceLocation", v_r_5.clone())])], false, false, "params.output.addError")?);
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StandardValidators_standardValidators_value_lambda_20_lambda_67_lambda_79 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:491#StandardValidators_standardValidators_value_lambda_20_lambda_67_lambda_79
pub fn p_StandardValidators_standardValidators_value_lambda_20_lambda_67_lambda_79(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_StandardValidators_standardValidators_value_lambda_20_lambda_67_lambda_79(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_req: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_value) };
    let mut ao_h_params = V::Undef;
    let v_params: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_params) };
    let mut ao_h_key = V::Undef;
    let v_key: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_key) };
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_r_5 = crate::rt::Lv::undef();
    let mut v_called_2 = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::im_get(&v_value, &v_req, "value.get")?);
    if matches!(*v_port_1, V::Undef) {
        crate::rt::put_v(&mut *v_r_4, traced("toPointer_toPointer", &[concat_then(&[(adapters::spread_src(&[member_lit(&v_params, "keywordLocation")?], "params.keywordLocation")?)], [crate::lit!("dependentRequired"), v_key.clone()])], p_toPointer_toPointer)?);
        if (kind_is(&*v_r_4, "error")) {
            return Ok(v_r_4.clone());
        } else {
            crate::rt::put_v(&mut *v_r_5, traced("toPointer_toPointer", &[member_lit(&v_params, "instanceLocation")?], p_toPointer_toPointer)?);
            if (kind_is(&*v_r_5, "error")) {
                return Ok(v_r_5.clone());
            } else {
                crate::rt::put_v(&mut *v_called_2, method_call(&member_lit(&v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("required-not-set")), ("keywordLocation", v_r_4.clone()), ("instanceLocation", v_r_5.clone())])], false, false, "params.output.addError")?);
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Validator_mapToObject (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Validator_mapToObject(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Validator_mapToObject(bound, a_0, a_1)); }
    let v_map: &V = a_0;
    let v_valueConverter: &V = a_1;
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_done_6 = crate::rt::Lv::undef();
    let mut v_part_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_key = crate::rt::Lv::undef();
    let mut v_part_9 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_value = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_called_13 = crate::rt::Lv::undef();
    let mut t_obj: Option<std::rc::Rc<R_ValidatormapToObject>> = None;
    let mut g_obj = crate::rt::Lv::undef();
    t_obj = Some({ let mut r: R_ValidatormapToObject = R_ValidatormapToObject { ..Default::default() }; std::rc::Rc::new(r) });
    let mut ao_it_port_2 = adapters::for_of(&[(method_call(&v_map, &crate::lit!("entries"), &[], false, false, "map.entries")?)], "map.entries")?;
    while let Some(ao_x) = ao_it_port_2.next_value()? {
        crate::rt::put_v(&mut *v_port_5, adapters::loop_port("iterator", &[(ao_x)], "")?);
        crate::rt::put_v(&mut *v_done_6, V::Bool(false));
        crate::rt::put_v(&mut *v_part_7, V::Undef);
        if truthy(&not(&*v_done_6)) {
            crate::rt::put_v(&mut *v_port_8, adapters::loop_port("next", &[v_port_5.clone()], "")?);
            if truthy(&member_lit(&*v_port_8, "done")?) {
                crate::rt::put_v(&mut *v_done_6, V::Bool(true));
            } else {
                crate::rt::put_v(&mut *v_part_7, member_lit(&*v_port_8, "value")?);
            }
        }
        crate::rt::put_v(&mut *v_key, v_part_7.clone());
        crate::rt::put_v(&mut *v_part_9, V::Undef);
        if truthy(&not(&*v_done_6)) {
            crate::rt::put_v(&mut *v_port_10, adapters::loop_port("next", &[v_port_5.clone()], "")?);
            if truthy(&member_lit(&*v_port_10, "done")?) {
                crate::rt::put_v(&mut *v_done_6, V::Bool(true));
            } else {
                crate::rt::put_v(&mut *v_part_9, member_lit(&*v_port_10, "value")?);
            }
        }
        crate::rt::put_v(&mut *v_value, v_part_9.clone());
        if truthy(&not(&*v_done_6)) {
            crate::rt::put_v(&mut *v_port_11, adapters::port("js.iteratorClose", &[v_port_5.clone()], "")?);
        }
        crate::rt::put_v(&mut *v_port_12, adapters::port("js.String", &[v_key.clone()], "String")?);
        crate::rt::put_v(&mut *v_called_13, call_text(&v_valueConverter, &[v_value.clone()], "valueConverter")?);
        let _ = put(&(match &t_obj { Some(r) => r.to_v(), None => g_obj.clone() }), &*v_port_12, v_called_13.clone()).map(|_| V::Null)?;
        continue;
    }
    return Ok((match &t_obj { Some(r) => r.to_v(), None => g_obj.clone() }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// mapToObject (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:229#mapToObject
pub fn p_Validator_mapToObject(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_1) = Some(args.get(1).unwrap_or(&V::Undef).clone()) else { break 'typed; };
            return t_Validator_mapToObject(bound, args.get(0).unwrap_or(&V::Undef), &a_1);
        }
    }
    let v_map = args.get(0).unwrap_or(&V::Undef);
    let v_valueConverter = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_done_6 = crate::rt::Lv::undef();
    let mut v_part_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_key = crate::rt::Lv::undef();
    let mut v_part_9 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_value = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_called_13 = crate::rt::Lv::undef();
    let mut v_obj = crate::rt::Lv::of(obj(vec![]));
    let mut ao_it_port_2 = adapters::for_of(&[(method_call(v_map, &crate::lit!("entries"), &[], false, false, "map.entries")?)], "map.entries")?;
    while let Some(ao_x) = ao_it_port_2.next_value()? {
        crate::rt::put_v(&mut *v_port_5, adapters::loop_port("iterator", &[(ao_x)], "")?);
        crate::rt::put_v(&mut *v_done_6, V::Bool(false));
        crate::rt::put_v(&mut *v_part_7, V::Undef);
        if truthy(&not(&*v_done_6)) {
            crate::rt::put_v(&mut *v_port_8, adapters::loop_port("next", &[v_port_5.clone()], "")?);
            if truthy(&member_lit(&*v_port_8, "done")?) {
                crate::rt::put_v(&mut *v_done_6, V::Bool(true));
            } else {
                crate::rt::put_v(&mut *v_part_7, member_lit(&*v_port_8, "value")?);
            }
        }
        crate::rt::put_v(&mut *v_key, v_part_7.clone());
        crate::rt::put_v(&mut *v_part_9, V::Undef);
        if truthy(&not(&*v_done_6)) {
            crate::rt::put_v(&mut *v_port_10, adapters::loop_port("next", &[v_port_5.clone()], "")?);
            if truthy(&member_lit(&*v_port_10, "done")?) {
                crate::rt::put_v(&mut *v_done_6, V::Bool(true));
            } else {
                crate::rt::put_v(&mut *v_part_9, member_lit(&*v_port_10, "value")?);
            }
        }
        crate::rt::put_v(&mut *v_value, v_part_9.clone());
        if truthy(&not(&*v_done_6)) {
            crate::rt::put_v(&mut *v_port_11, adapters::port("js.iteratorClose", &[v_port_5.clone()], "")?);
        }
        crate::rt::put_v(&mut *v_port_12, adapters::port("js.String", &[v_key.clone()], "String")?);
        crate::rt::put_v(&mut *v_called_13, call_text(v_valueConverter, &[v_value.clone()], "valueConverter")?);
        let _ = put(&*v_obj, &*v_port_12, v_called_13.clone()).map(|_| V::Null)?;
        continue;
    }
    return Ok(v_obj.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Validator_serializeValidatorsArray (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Validator_serializeValidatorsArray(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Validator_serializeValidatorsArray(bound, a_0)); }
    let ao_typed_args = [a_0.clone()];
    let args: &[V] = &ao_typed_args;
    let v_validatorFns = args.get(0).unwrap_or(&V::Undef);
    return Ok(proc_value(p_Validator_serializeValidatorsArray_lambda_83, vec![(*v_validatorFns).clone()], "serializeValidatorsArray2"));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// serializeValidatorsArray (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:240#serializeValidatorsArray
pub fn p_Validator_serializeValidatorsArray(bound: &[V], args: &[V]) -> R {
    let v_validatorFns = args.get(0).unwrap_or(&V::Undef);
    return Ok(proc_value(p_Validator_serializeValidatorsArray_lambda_83, vec![(*v_validatorFns).clone()], "serializeValidatorsArray2"));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getGCD (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:33#getGCD
pub fn p_ValidatorPlugin_getGCD(bound: &[V], args: &[V]) -> R {
    let v_a = args.get(0).unwrap_or(&V::Undef);
    let v_b = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_r_3 = crate::rt::Lv::undef();
    if (strict_eq(&((*v_b).clone()), &(adapters::port("js.BigInt", &[crate::lit!("0")], "")?))) {
        crate::rt::put_v(&mut *v_t_4, (*v_a).clone());
    } else {
        crate::rt::put_v(&mut *v_r_3, p_ValidatorPlugin_getGCD(&[], &[(*v_b).clone(), remainder(v_a, v_b)?])?);
        if (kind_is(&*v_r_3, "error")) {
            return Ok(v_r_3.clone());
        } else {
            crate::rt::put_v(&mut *v_t_4, v_r_3.clone());
        }
    }
    return Ok(v_t_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ValidatorPlugin_mergeSchemas_lambda_26_lambda_68_lambda_80 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ValidatorPlugin_mergeSchemas_lambda_26_lambda_68_lambda_80(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ValidatorPlugin_mergeSchemas_lambda_26_lambda_68_lambda_80(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_allOf = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_subSchema = V::Undef;
    let v_subSchema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_subSchema) };
    if matches!(v_allOf, V::Undef) {
        crate::rt::put_v(&mut v_allOf, (adapters::port("immutable.List", &[], "List")?));
    }
    return Ok((adapters::lib_method("immutable.push", &[v_allOf.clone(), v_subSchema.clone()], "allOf.push")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ValidatorPlugin_mergeSchemas_lambda_26_lambda_68_lambda_80 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:202#ValidatorPlugin_mergeSchemas_lambda_26_lambda_68_lambda_80
pub fn p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_68_lambda_80(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut v_allOf = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_subSchema = V::Undef;
    let v_subSchema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_subSchema) };
    if matches!(v_allOf, V::Undef) {
        crate::rt::put_v(&mut v_allOf, (adapters::port("immutable.List", &[], "List")?));
    }
    return Ok((adapters::lib_method("immutable.push", &[v_allOf.clone(), v_subSchema.clone()], "allOf.push")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ValidatorPlugin_mergeSchemas_lambda_26_lambda_69_lambda_81 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ValidatorPlugin_mergeSchemas_lambda_26_lambda_69_lambda_81(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ValidatorPlugin_mergeSchemas_lambda_26_lambda_69_lambda_81(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_allOf = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_subSchema = V::Undef;
    let v_subSchema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_subSchema) };
    if matches!(v_allOf, V::Undef) {
        crate::rt::put_v(&mut v_allOf, (adapters::port("immutable.List", &[], "List")?));
    }
    return Ok((adapters::lib_method("immutable.push", &[v_allOf.clone(), v_subSchema.clone()], "allOf.push")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ValidatorPlugin_mergeSchemas_lambda_26_lambda_69_lambda_81 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:222#ValidatorPlugin_mergeSchemas_lambda_26_lambda_69_lambda_81
pub fn p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_69_lambda_81(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut v_allOf = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_subSchema = V::Undef;
    let v_subSchema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_subSchema) };
    if matches!(v_allOf, V::Undef) {
        crate::rt::put_v(&mut v_allOf, (adapters::port("immutable.List", &[], "List")?));
    }
    return Ok((adapters::lib_method("immutable.push", &[v_allOf.clone(), v_subSchema.clone()], "allOf.push")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Validator_serializeValidatorsArray_lambda_83 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Validator_serializeValidatorsArray_lambda_83(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Validator_serializeValidatorsArray_lambda_83(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_validators: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_validatorFns = V::Undef;
    let v_validatorFns: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_validatorFns) };
    let mut v_acc_2 = crate::rt::Lv::undef();
    let mut v_i_1 = crate::rt::Lv::undef();
    if (!(kind_is(&v_validators, "list")) && !(kind_is(&property(&v_validators, &crate::lit!("map"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("validators.map is not a function")], "validators.map")?));
    } else {
        crate::rt::put_v(&mut *v_acc_2, arr(vec![]));
        crate::rt::put_v(&mut *v_i_1, n(1.0_f64));
        while truthy(&compare("le", &*v_i_1, &count(&coalesce(&v_validators, &arr(vec![])))?)?) {
            append_in_place(&mut *v_acc_2, &[add(&add(&crate::lit!("[Validator Function "), &string_of(&(method_call(&v_validatorFns, &crate::lit!("indexOf"), &[(at(&v_validators, &*v_i_1)?)], false, false, "validatorFns.indexOf")?))?)?, &crate::lit!("]"))?])?;
            *v_i_1 = add(&*v_i_1, &n(1.0_f64))?;
        }
        return Ok(v_acc_2.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// Validator_serializeValidatorsArray_lambda_83 (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:241#Validator_serializeValidatorsArray_lambda_83
pub fn p_Validator_serializeValidatorsArray_lambda_83(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_validators: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_validatorFns = V::Undef;
    let v_validatorFns: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_validatorFns) };
    let mut v_acc_2 = crate::rt::Lv::undef();
    let mut v_i_1 = crate::rt::Lv::undef();
    if (!(kind_is(&v_validators, "list")) && !(kind_is(&property(&v_validators, &crate::lit!("map"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("validators.map is not a function")], "validators.map")?));
    } else {
        crate::rt::put_v(&mut *v_acc_2, arr(vec![]));
        crate::rt::put_v(&mut *v_i_1, n(1.0_f64));
        while truthy(&compare("le", &*v_i_1, &count(&coalesce(&v_validators, &arr(vec![])))?)?) {
            append_in_place(&mut *v_acc_2, &[add(&add(&crate::lit!("[Validator Function "), &string_of(&(method_call(&v_validatorFns, &crate::lit!("indexOf"), &[(at(&v_validators, &*v_i_1)?)], false, false, "validatorFns.indexOf")?))?)?, &crate::lit!("]"))?])?;
            *v_i_1 = add(&*v_i_1, &n(1.0_f64))?;
        }
        return Ok(v_acc_2.clone());
    }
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
        "InheritKeywords_InheritKeywords" => Some((p_InheritKeywords_InheritKeywords as ProcFn, &["keywords", "should"])),
        "RequiredPlugin_requiredPlugin_value" => Some((p_RequiredPlugin_requiredPlugin_value as ProcFn, &[])),
        "SortPlugin_SortPlugin_value" => Some((p_SortPlugin_SortPlugin_value as ProcFn, &[])),
        "StandardValidators_standardValidators_value" => Some((p_StandardValidators_standardValidators_value as ProcFn, &[])),
        "getValueType_getValueType" => Some((p_getValueType_getValueType as ProcFn, &["value"])),
        "Validator_createRegister" => Some((p_Validator_createRegister as ProcFn, &["validators"])),
        "Validator_makeParams" => Some((p_Validator_makeParams as ProcFn, &[])),
        "Validator_Validator" => Some((p_Validator_Validator as ProcFn, &["validators"])),
        "ValidatorPlugin_findLeastCommonMultiple" => Some((p_ValidatorPlugin_findLeastCommonMultiple as ProcFn, &["values"])),
        "ValidatorPlugin_mergeSchemas" => Some((p_ValidatorPlugin_mergeSchemas as ProcFn, &["baseSchema", "appliedSchemas"])),
        "ValidatorPlugin_validatorPlugin_value" => Some((p_ValidatorPlugin_validatorPlugin_value as ProcFn, &[])),
        "ArrayValidator_ERROR_DUPLICATE_ITEMS_value" => Some((p_ArrayValidator_ERROR_DUPLICATE_ITEMS_value as ProcFn, &[])),
        "ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value" => Some((p_ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value as ProcFn, &[])),
        "ArrayValidator_ERROR_MIN_CONTAINS_value" => Some((p_ArrayValidator_ERROR_MIN_CONTAINS_value as ProcFn, &[])),
        "ArrayValidator_ERROR_MAX_CONTAINS_value" => Some((p_ArrayValidator_ERROR_MAX_CONTAINS_value as ProcFn, &[])),
        "ArrayValidator_ERROR_ADDITIONAL_ITEMS_value" => Some((p_ArrayValidator_ERROR_ADDITIONAL_ITEMS_value as ProcFn, &[])),
        "ArrayValidator_validateUniqueItems" => Some((p_ArrayValidator_validateUniqueItems as ProcFn, &["schema", "value", "params"])),
        "ArrayValidator_validateItemsAgainstSchema" => Some((p_ArrayValidator_validateItemsAgainstSchema as ProcFn, &["itemsToValidate", "schemaToValidate", "params"])),
        "ArrayValidator_validateItems" => Some((p_ArrayValidator_validateItems as ProcFn, &["schema", "value", "params"])),
        "ArrayValidator_validateContains" => Some((p_ArrayValidator_validateContains as ProcFn, &["schema", "value", "params"])),
        "ArrayValidator_arrayItemsValidator_value" => Some((p_ArrayValidator_arrayItemsValidator_value as ProcFn, &[])),
        "ArrayValidator_arrayContainsValidator_value" => Some((p_ArrayValidator_arrayContainsValidator_value as ProcFn, &[])),
        "ArrayValidator_arrayUniqueValidator_value" => Some((p_ArrayValidator_arrayUniqueValidator_value as ProcFn, &[])),
        "EmailValidator_ERROR_EMAIL_INVALID_value" => Some((p_EmailValidator_ERROR_EMAIL_INVALID_value as ProcFn, &[])),
        "EmailValidator_validateEmail" => Some((p_EmailValidator_validateEmail as ProcFn, &["value"])),
        "EmailValidator_emailValidator_value" => Some((p_EmailValidator_emailValidator_value as ProcFn, &[])),
        "MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value" => Some((p_MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value as ProcFn, &[])),
        "MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value" => Some((p_MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value as ProcFn, &[])),
        "MinMaxValidatorArray_validateMinMaxArray" => Some((p_MinMaxValidatorArray_validateMinMaxArray as ProcFn, &["schema", "value", "output"])),
        "MinMaxValidatorNumber_validateMinMaxNumber" => Some((p_MinMaxValidatorNumber_validateMinMaxNumber as ProcFn, &["schema", "value", "output"])),
        "MinMaxValidatorString_validateMinMaxString" => Some((p_MinMaxValidatorString_validateMinMaxString as ProcFn, &["schema", "value", "output"])),
        "MinMaxValidatorObject_validateMinMaxObject" => Some((p_MinMaxValidatorObject_validateMinMaxObject as ProcFn, &["schema", "value", "output"])),
        "MultipleOfValidator_ERROR_MULTIPLE_OF_value" => Some((p_MultipleOfValidator_ERROR_MULTIPLE_OF_value as ProcFn, &[])),
        "MultipleOfValidator_validateMultipleOf" => Some((p_MultipleOfValidator_validateMultipleOf as ProcFn, &["multipleOf", "value"])),
        "ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value" => Some((p_ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value as ProcFn, &[])),
        "ObjectValidator_validateObject" => Some((p_ObjectValidator_validateObject as ProcFn, &["schema", "value", "params"])),
        "ObjectValidator_objectValidator_value" => Some((p_ObjectValidator_objectValidator_value as ProcFn, &[])),
        "OneOfValidator_ERROR_ONE_OF_INVALID_value" => Some((p_OneOfValidator_ERROR_ONE_OF_INVALID_value as ProcFn, &[])),
        "OneOfValidator_validateOneOf" => Some((p_OneOfValidator_validateOneOf as ProcFn, &["oneOfSchemas", "value", "params"])),
        "OneOfValidator_oneOfValidator_value" => Some((p_OneOfValidator_oneOfValidator_value as ProcFn, &[])),
        "PatternValidator_ERROR_PATTERN_value" => Some((p_PatternValidator_ERROR_PATTERN_value as ProcFn, &[])),
        "PatternValidator_validatePattern" => Some((p_PatternValidator_validatePattern as ProcFn, &["value", "pattern"])),
        "RequiredValidator_ERROR_NOT_SET_value" => Some((p_RequiredValidator_ERROR_NOT_SET_value as ProcFn, &[])),
        "RequiredValidator_checkValueExists" => Some((p_RequiredValidator_checkValueExists as ProcFn, &["type", "value"])),
        "RequiredValidator_requiredValidator_value" => Some((p_RequiredValidator_requiredValidator_value as ProcFn, &[])),
        "RequiredValidatorLegacy_requiredValidatorLegacy_value" => Some((p_RequiredValidatorLegacy_requiredValidatorLegacy_value as ProcFn, &[])),
        "TypeValidator_ERROR_WRONG_TYPE_value" => Some((p_TypeValidator_ERROR_WRONG_TYPE_value as ProcFn, &[])),
        "TypeValidator_validateType" => Some((p_TypeValidator_validateType as ProcFn, &["value", "type"])),
        "TypeValidator_validateTypes" => Some((p_TypeValidator_validateTypes as ProcFn, &["value", "type"])),
        "valueValidatorConst_ERROR_CONST_MISMATCH_value" => Some((p_valueValidatorConst_ERROR_CONST_MISMATCH_value as ProcFn, &[])),
        "valueValidatorConst_validateConst" => Some((p_valueValidatorConst_validateConst as ProcFn, &["_const", "value"])),
        "valueValidatorEnum_ERROR_ENUM_MISMATCH_value" => Some((p_valueValidatorEnum_ERROR_ENUM_MISMATCH_value as ProcFn, &[])),
        "valueValidatorEnum_validateEnum" => Some((p_valueValidatorEnum_validateEnum as ProcFn, &["_enum", "value"])),
        "ValidatorState_mock_newMockStateNested" => Some((p_ValidatorState_mock_newMockStateNested as ProcFn, &[])),
        "ValidatorState_mock_newMockState" => Some((p_ValidatorState_mock_newMockState as ProcFn, &[])),
        "InheritKeywords_InheritKeywords_lambda_1" => Some((p_InheritKeywords_InheritKeywords_lambda_1 as ProcFn, &["props", "should", "keywords"])),
        "RequiredPlugin_requiredPlugin_value_lambda_2" => Some((p_RequiredPlugin_requiredPlugin_value_lambda_2 as ProcFn, &["arg_0"])),
        "SortPlugin_SortPlugin_value_lambda_3" => Some((p_SortPlugin_SortPlugin_value_lambda_3 as ProcFn, &["arg_0"])),
        "StandardValidators_standardValidators_value_lambda_4" => Some((p_StandardValidators_standardValidators_value_lambda_4 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_5" => Some((p_StandardValidators_standardValidators_value_lambda_5 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_6" => Some((p_StandardValidators_standardValidators_value_lambda_6 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_7" => Some((p_StandardValidators_standardValidators_value_lambda_7 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_8" => Some((p_StandardValidators_standardValidators_value_lambda_8 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_9" => Some((p_StandardValidators_standardValidators_value_lambda_9 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_10" => Some((p_StandardValidators_standardValidators_value_lambda_10 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_11" => Some((p_StandardValidators_standardValidators_value_lambda_11 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_12" => Some((p_StandardValidators_standardValidators_value_lambda_12 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_13" => Some((p_StandardValidators_standardValidators_value_lambda_13 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_14" => Some((p_StandardValidators_standardValidators_value_lambda_14 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_15" => Some((p_StandardValidators_standardValidators_value_lambda_15 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_16" => Some((p_StandardValidators_standardValidators_value_lambda_16 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_17" => Some((p_StandardValidators_standardValidators_value_lambda_17 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_18" => Some((p_StandardValidators_standardValidators_value_lambda_18 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_19" => Some((p_StandardValidators_standardValidators_value_lambda_19 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_20" => Some((p_StandardValidators_standardValidators_value_lambda_20 as ProcFn, &["schema", "value", "params"])),
        "getValueType_jsonTypes_value" => Some((p_getValueType_jsonTypes_value as ProcFn, &[])),
        "Validator_deduplicateByLast" => Some((p_Validator_deduplicateByLast as ProcFn, &["array"])),
        "Validator_createRegister_lambda_21" => Some((p_Validator_createRegister_lambda_21 as ProcFn, &["register", "validators"])),
        "Validator_createRegister_lambda_22" => Some((p_Validator_createRegister_lambda_22 as ProcFn, &["type", "register", "validator"])),
        "Validator_Validator_lambda_23" => Some((p_Validator_Validator_lambda_23 as ProcFn, &["schema", "value", "params", "register", "validators", "scope_1"])),
        "Validator_Validator_lambda_24" => Some((p_Validator_Validator_lambda_24 as ProcFn, &["schema", "value", "params", "scope_1"])),
        "ValidatorPlugin_isFiniteNumber" => Some((p_ValidatorPlugin_isFiniteNumber as ProcFn, &["n"])),
        "ValidatorPlugin_getScale" => Some((p_ValidatorPlugin_getScale as ProcFn, &["n"])),
        "ValidatorPlugin_findLeastCommonMultiple_lambda_25" => Some((p_ValidatorPlugin_findLeastCommonMultiple_lambda_25 as ProcFn, &["a", "b"])),
        "ValidatorPlugin_mergeSchemas_lambda_26" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26 as ProcFn, &["value", "key", "scope_1"])),
        "ValidatorPlugin_validatorPlugin_value_lambda_27" => Some((p_ValidatorPlugin_validatorPlugin_value_lambda_27 as ProcFn, &["props"])),
        "ArrayValidator_findDuplicates" => Some((p_ArrayValidator_findDuplicates as ProcFn, &["arr", "isEqual"])),
        "ArrayValidator_normalizeArraySchema" => Some((p_ArrayValidator_normalizeArraySchema as ProcFn, &["schema"])),
        "ArrayValidator_arrayItemsValidator_value_lambda_28" => Some((p_ArrayValidator_arrayItemsValidator_value_lambda_28 as ProcFn, &["schema", "value", "params"])),
        "ArrayValidator_arrayContainsValidator_value_lambda_29" => Some((p_ArrayValidator_arrayContainsValidator_value_lambda_29 as ProcFn, &["schema", "value", "params"])),
        "ArrayValidator_arrayUniqueValidator_value_lambda_30" => Some((p_ArrayValidator_arrayUniqueValidator_value_lambda_30 as ProcFn, &["schema", "value", "params"])),
        "EmailValidator_emailValidator_value_lambda_31" => Some((p_EmailValidator_emailValidator_value_lambda_31 as ProcFn, &["schema", "value", "params"])),
        "MultipleOfValidator_getScale" => Some((p_MultipleOfValidator_getScale as ProcFn, &["n"])),
        "ObjectValidator_validateObject_lambda_32" => Some((p_ObjectValidator_validateObject_lambda_32 as ProcFn, &["key", "schemaProperties", "scope_1"])),
        "ObjectValidator_validateObject_lambda_33" => Some((p_ObjectValidator_validateObject_lambda_33 as ProcFn, &["key", "params", "propertyNames"])),
        "ObjectValidator_validateObject_lambda_34" => Some((p_ObjectValidator_validateObject_lambda_34 as ProcFn, &["subSchema", "key", "isRealObject", "value", "params", "schema"])),
        "ObjectValidator_validateObject_lambda_35" => Some((p_ObjectValidator_validateObject_lambda_35 as ProcFn, &["subSchema", "key", "params"])),
        "ObjectValidator_objectValidator_value_lambda_36" => Some((p_ObjectValidator_objectValidator_value_lambda_36 as ProcFn, &["schema", "value", "params"])),
        "OneOfValidator_validateOneOf_lambda_37" => Some((p_OneOfValidator_validateOneOf_lambda_37 as ProcFn, &["err", "output"])),
        "OneOfValidator_oneOfValidator_value_lambda_38" => Some((p_OneOfValidator_oneOfValidator_value_lambda_38 as ProcFn, &["schema", "value", "params"])),
        "RequiredValidator_requiredValidator_value_lambda_39" => Some((p_RequiredValidator_requiredValidator_value_lambda_39 as ProcFn, &["arg_0"])),
        "RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40" => Some((p_RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40 as ProcFn, &["_schema", "value", "params"])),
        "TypeValidator_validateType_lambda_41" => Some((p_TypeValidator_validateType_lambda_41 as ProcFn, &["value", "type"])),
        "TypeValidator_validateTypes_lambda_42" => Some((p_TypeValidator_validateTypes_lambda_42 as ProcFn, &["c", "t", "value"])),
        "ValidatorState_mock_validate_value" => Some((p_ValidatorState_mock_validate_value as ProcFn, &[])),
        "SortPlugin_SortPlugin_value_lambda_3_lambda_55" => Some((p_SortPlugin_SortPlugin_value_lambda_3_lambda_55 as ProcFn, &["k", "sortOrder"])),
        "SortPlugin_SortPlugin_value_lambda_3_lambda_56" => Some((p_SortPlugin_SortPlugin_value_lambda_3_lambda_56 as ProcFn, &["key", "keys"])),
        "SortPlugin_SortPlugin_value_lambda_3_lambda_57" => Some((p_SortPlugin_SortPlugin_value_lambda_3_lambda_57 as ProcFn, &["properties", "key", "schema"])),
        "StandardValidators_standardValidators_value_lambda_11_lambda_58" => Some((p_StandardValidators_standardValidators_value_lambda_11_lambda_58 as ProcFn, &["keyword", "schema"])),
        "StandardValidators_standardValidators_value_lambda_12_lambda_59" => Some((p_StandardValidators_standardValidators_value_lambda_12_lambda_59 as ProcFn, &["keyword", "schema"])),
        "StandardValidators_standardValidators_value_lambda_13_lambda_60" => Some((p_StandardValidators_standardValidators_value_lambda_13_lambda_60 as ProcFn, &["keyword", "schema"])),
        "StandardValidators_standardValidators_value_lambda_14_lambda_61" => Some((p_StandardValidators_standardValidators_value_lambda_14_lambda_61 as ProcFn, &["keyword", "schema"])),
        "StandardValidators_standardValidators_value_lambda_15_lambda_62" => Some((p_StandardValidators_standardValidators_value_lambda_15_lambda_62 as ProcFn, &["requiredKey", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_15_lambda_63" => Some((p_StandardValidators_standardValidators_value_lambda_15_lambda_63 as ProcFn, &["requiredKey", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_15_lambda_64" => Some((p_StandardValidators_standardValidators_value_lambda_15_lambda_64 as ProcFn, &["requiredKey", "params"])),
        "StandardValidators_standardValidators_value_lambda_16_lambda_65" => Some((p_StandardValidators_standardValidators_value_lambda_16_lambda_65 as ProcFn, &["result", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_19_lambda_66" => Some((p_StandardValidators_standardValidators_value_lambda_19_lambda_66 as ProcFn, &["err", "output"])),
        "StandardValidators_standardValidators_value_lambda_20_lambda_67" => Some((p_StandardValidators_standardValidators_value_lambda_20_lambda_67 as ProcFn, &["key", "dependencies", "dependentSchemas", "dependentRequired", "value", "applied", "params"])),
        "Validator_registerToJSON" => Some((p_Validator_registerToJSON as ProcFn, &["register", "validators"])),
        "ValidatorPlugin_getLCM" => Some((p_ValidatorPlugin_getLCM as ProcFn, &["a", "b"])),
        "ValidatorPlugin_findMax" => Some((p_ValidatorPlugin_findMax as ProcFn, &["currentVal", "newVal"])),
        "ValidatorPlugin_findMin" => Some((p_ValidatorPlugin_findMin as ProcFn, &["currentVal", "newVal"])),
        "ValidatorPlugin_mergeSchemas_lambda_26_lambda_68" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_68 as ProcFn, &["subSchema", "propKey", "scope_2"])),
        "ValidatorPlugin_mergeSchemas_lambda_26_lambda_69" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_69 as ProcFn, &["subSchema", "pattern", "scope_2"])),
        "ValidatorPlugin_mergeSchemas_lambda_26_lambda_70" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_70 as ProcFn, &["baseItem", "idx", "value"])),
        "ValidatorPlugin_mergeSchemas_lambda_26_lambda_71" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_71 as ProcFn, &["allOf", "value"])),
        "ArrayValidator_findDuplicates_lambda_72" => Some((p_ArrayValidator_findDuplicates_lambda_72 as ProcFn, &["i", "arr"])),
        "ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_73" => Some((p_ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_73 as ProcFn, &["keyword", "schema"])),
        "ValidatorState_mock_validator_value" => Some((p_ValidatorState_mock_validator_value as ProcFn, &[])),
        "StandardValidators_standardValidators_value_lambda_20_lambda_67_lambda_79" => Some((p_StandardValidators_standardValidators_value_lambda_20_lambda_67_lambda_79 as ProcFn, &["req", "value", "params", "key"])),
        "Validator_mapToObject" => Some((p_Validator_mapToObject as ProcFn, &["map", "valueConverter"])),
        "Validator_serializeValidatorsArray" => Some((p_Validator_serializeValidatorsArray as ProcFn, &["validatorFns"])),
        "ValidatorPlugin_getGCD" => Some((p_ValidatorPlugin_getGCD as ProcFn, &["a", "b"])),
        "ValidatorPlugin_mergeSchemas_lambda_26_lambda_68_lambda_80" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_68_lambda_80 as ProcFn, &["allOf", "subSchema"])),
        "ValidatorPlugin_mergeSchemas_lambda_26_lambda_69_lambda_81" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_69_lambda_81 as ProcFn, &["allOf", "subSchema"])),
        "Validator_serializeValidatorsArray_lambda_83" => Some((p_Validator_serializeValidatorsArray_lambda_83 as ProcFn, &["validators", "validatorFns"])),
        _ => None,
    }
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

        _ => None,
    }
}
