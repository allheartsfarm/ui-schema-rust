// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust::model::*;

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
    pub f_recursive: Option<V>,
    pub f_resource: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 5), an extra key by 5 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey { f_keywordLocation: None, f_instanceLocation: None, f_instanceKey: None, f_recursive: None, f_resource: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey {
    pub const KEYS: [&'static str; 5] = ["keywordLocation", "instanceLocation", "instanceKey", "recursive", "resource"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_keywordLocation.as_ref().map(|x| (*x).clone()),
            1 => self.f_instanceLocation.as_ref().map(|x| (*x).clone()),
            2 => self.f_instanceKey.as_ref().map(|x| (*x).clone()),
            3 => self.f_recursive.as_ref().map(|x| (*x).clone()),
            4 => self.f_resource.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_keywordLocation = Some(x.clone()); }
                    1 => { r.f_instanceLocation = Some(x.clone()); }
                    2 => { r.f_instanceKey = Some(x.clone()); }
                    3 => { r.f_recursive = Some(x.clone()); }
                    4 => { r.f_resource = Some(x.clone()); }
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
                Some(3) => { r.f_recursive = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_resource = Some(x.clone()); order.push(4); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((5 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey }
// typed record R_ConditionalHandlerConditionalHandler_Validate {
/// the library's own record ConditionalHandlerConditionalHandler_Validate (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_ConditionalHandlerConditionalHandler_Validate {
    pub f_validate: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 1), an extra key by 1 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_ConditionalHandlerConditionalHandler_Validate {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_ConditionalHandlerConditionalHandler_Validate { f_validate: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_ConditionalHandlerConditionalHandler_Validate {
    pub const KEYS: [&'static str; 1] = ["validate"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_validate.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_validate = Some(x.clone()); }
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
                Some(0) => { r.f_validate = Some(x.clone()); order.push(0); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((1 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_ConditionalHandlerConditionalHandler_Validate }
// typed record R_NextPluginmakeNext_IndexNamePlugin {
/// the library's own record NextPluginmakeNext_IndexNamePlugin (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_NextPluginmakeNext_IndexNamePlugin {
    pub f_index: Option<V>,
    pub f_name: Option<V>,
    pub f_plugin: Option<V>,
    pub f_Component: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 4), an extra key by 4 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_NextPluginmakeNext_IndexNamePlugin {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_NextPluginmakeNext_IndexNamePlugin { f_index: None, f_name: None, f_plugin: None, f_Component: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_NextPluginmakeNext_IndexNamePlugin {
    pub const KEYS: [&'static str; 4] = ["index", "name", "plugin", "Component"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_index.as_ref().map(|x| (*x).clone()),
            1 => self.f_name.as_ref().map(|x| (*x).clone()),
            2 => self.f_plugin.as_ref().map(|x| (*x).clone()),
            3 => self.f_Component.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_index = Some(x.clone()); }
                    1 => { r.f_name = Some(x.clone()); }
                    2 => { r.f_plugin = Some(x.clone()); }
                    3 => { r.f_Component = Some(x.clone()); }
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
                Some(0) => { r.f_index = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_name = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_plugin = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_Component = Some(x.clone()); order.push(3); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((4 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_NextPluginmakeNext_IndexNamePlugin }
// typed record R_NextPluginmakeNext {
/// the library's own record NextPluginmakeNext (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_NextPluginmakeNext {

    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 0), an extra key by 0 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_NextPluginmakeNext {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_NextPluginmakeNext { extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_NextPluginmakeNext {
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
// typed record R_NextPluginmakeNext }
// typed record R_RequiredPluginrequiredPlugin_RequiredValidErrors {
/// the library's own record RequiredPluginrequiredPlugin_RequiredValidErrors (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_RequiredPluginrequiredPlugin_RequiredValidErrors {
    pub f_required: Option<V>,
    pub f_valid: Option<V>,
    pub f_errors: Option<V>,
    pub f_schema: Option<V>,
    pub f_resource: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 5), an extra key by 5 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_RequiredPluginrequiredPlugin_RequiredValidErrors {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_RequiredPluginrequiredPlugin_RequiredValidErrors { f_required: None, f_valid: None, f_errors: None, f_schema: None, f_resource: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_RequiredPluginrequiredPlugin_RequiredValidErrors {
    pub const KEYS: [&'static str; 5] = ["required", "valid", "errors", "schema", "resource"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_required.as_ref().map(|x| (*x).clone()),
            1 => self.f_valid.as_ref().map(|x| (*x).clone()),
            2 => self.f_errors.as_ref().map(|x| (*x).clone()),
            3 => self.f_schema.as_ref().map(|x| (*x).clone()),
            4 => self.f_resource.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_required = Some(x.clone()); }
                    1 => { r.f_valid = Some(x.clone()); }
                    2 => { r.f_errors = Some(x.clone()); }
                    3 => { r.f_schema = Some(x.clone()); }
                    4 => { r.f_resource = Some(x.clone()); }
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
                Some(0) => { r.f_required = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_valid = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_errors = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_schema = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_resource = Some(x.clone()); order.push(4); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((5 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_RequiredPluginrequiredPlugin_RequiredValidErrors }
// typed record R_SchemaPluginsAdapterschemaPluginsAdapterBuilder_ResourceBindingNext {
/// the library's own record SchemaPluginsAdapterschemaPluginsAdapterBuilder_ResourceBindingNext (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_SchemaPluginsAdapterschemaPluginsAdapterBuilder_ResourceBindingNext {
    pub f_resource: Option<V>,
    pub f_binding: Option<V>,
    pub f_Next: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 3), an extra key by 3 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_SchemaPluginsAdapterschemaPluginsAdapterBuilder_ResourceBindingNext {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_SchemaPluginsAdapterschemaPluginsAdapterBuilder_ResourceBindingNext { f_resource: None, f_binding: None, f_Next: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_SchemaPluginsAdapterschemaPluginsAdapterBuilder_ResourceBindingNext {
    pub const KEYS: [&'static str; 3] = ["resource", "binding", "Next"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_resource.as_ref().map(|x| (*x).clone()),
            1 => self.f_binding.as_ref().map(|x| (*x).clone()),
            2 => self.f_Next.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_resource = Some(x.clone()); }
                    1 => { r.f_binding = Some(x.clone()); }
                    2 => { r.f_Next = Some(x.clone()); }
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
                Some(0) => { r.f_resource = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_binding = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_Next = Some(x.clone()); order.push(2); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((3 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_SchemaPluginsAdapterschemaPluginsAdapterBuilder_ResourceBindingNext }
// typed record R_UIApischemasLoaded {
/// the library's own record UIApischemasLoaded (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_UIApischemasLoaded {

    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 0), an extra key by 0 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_UIApischemasLoaded {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_UIApischemasLoaded { extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_UIApischemasLoaded {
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
// typed record R_UIApischemasLoaded }
// typed record R_buildScopeTreebuildScopeTree_RootIncomplete {
/// the library's own record buildScopeTreebuildScopeTree_RootIncomplete (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_buildScopeTreebuildScopeTree_RootIncomplete {
    pub f_root: Option<V>,
    pub f_incomplete: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 2), an extra key by 2 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_buildScopeTreebuildScopeTree_RootIncomplete {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_buildScopeTreebuildScopeTree_RootIncomplete { f_root: None, f_incomplete: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_buildScopeTreebuildScopeTree_RootIncomplete {
    pub const KEYS: [&'static str; 2] = ["root", "incomplete"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_root.as_ref().map(|x| (*x).clone()),
            1 => self.f_incomplete.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_root = Some(x.clone()); }
                    1 => { r.f_incomplete = Some(x.clone()); }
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
                Some(0) => { r.f_root = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_incomplete = Some(x.clone()); order.push(1); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((2 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_buildScopeTreebuildScopeTree_RootIncomplete }
// typed record R_getValuesgetValues_ValueInternalValue {
/// the library's own record getValuesgetValues_ValueInternalValue (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_getValuesgetValues_ValueInternalValue {
    pub f_value: Option<V>,
    pub f_internalValue: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 2), an extra key by 2 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_getValuesgetValues_ValueInternalValue {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_getValuesgetValues_ValueInternalValue { f_value: None, f_internalValue: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_getValuesgetValues_ValueInternalValue {
    pub const KEYS: [&'static str; 2] = ["value", "internalValue"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_value.as_ref().map(|x| (*x).clone()),
            1 => self.f_internalValue.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_value = Some(x.clone()); }
                    1 => { r.f_internalValue = Some(x.clone()); }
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
                Some(0) => { r.f_value = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_internalValue = Some(x.clone()); order.push(1); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((2 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_getValuesgetValues_ValueInternalValue }
// typed record R_storeBuildScopeTreestoreBuildScopeTree_IncompleteStore {
/// the library's own record storeBuildScopeTreestoreBuildScopeTree_IncompleteStore (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_storeBuildScopeTreestoreBuildScopeTree_IncompleteStore {
    pub f_incomplete: Option<V>,
    pub f_store: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 2), an extra key by 2 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_storeBuildScopeTreestoreBuildScopeTree_IncompleteStore {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_storeBuildScopeTreestoreBuildScopeTree_IncompleteStore { f_incomplete: None, f_store: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_storeBuildScopeTreestoreBuildScopeTree_IncompleteStore {
    pub const KEYS: [&'static str; 2] = ["incomplete", "store"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_incomplete.as_ref().map(|x| (*x).clone()),
            1 => self.f_store.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_incomplete = Some(x.clone()); }
                    1 => { r.f_store = Some(x.clone()); }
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
                Some(0) => { r.f_incomplete = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_store = Some(x.clone()); order.push(1); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((2 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_storeBuildScopeTreestoreBuildScopeTree_IncompleteStore }
// typed record R_useSchemaNetworkRefuseSchemaNetworkRef_GetSchemaLoadSchema {
/// the library's own record useSchemaNetworkRefuseSchemaNetworkRef_GetSchemaLoadSchema (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_useSchemaNetworkRefuseSchemaNetworkRef_GetSchemaLoadSchema {
    pub f_getSchema: Option<V>,
    pub f_loadSchema: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 2), an extra key by 2 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_useSchemaNetworkRefuseSchemaNetworkRef_GetSchemaLoadSchema {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_useSchemaNetworkRefuseSchemaNetworkRef_GetSchemaLoadSchema { f_getSchema: None, f_loadSchema: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_useSchemaNetworkRefuseSchemaNetworkRef_GetSchemaLoadSchema {
    pub const KEYS: [&'static str; 2] = ["getSchema", "loadSchema"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_getSchema.as_ref().map(|x| (*x).clone()),
            1 => self.f_loadSchema.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_getSchema = Some(x.clone()); }
                    1 => { r.f_loadSchema = Some(x.clone()); }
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
                Some(0) => { r.f_getSchema = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_loadSchema = Some(x.clone()); order.push(1); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((2 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_useSchemaNetworkRefuseSchemaNetworkRef_GetSchemaLoadSchema }
// typed record R_useSchemaRefuseSchemaRef_SchemaRefsPending {
/// the library's own record useSchemaRefuseSchemaRef_SchemaRefsPending (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_useSchemaRefuseSchemaRef_SchemaRefsPending {
    pub f_schema: Option<V>,
    pub f_refsPending: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 2), an extra key by 2 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_useSchemaRefuseSchemaRef_SchemaRefsPending {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_useSchemaRefuseSchemaRef_SchemaRefsPending { f_schema: None, f_refsPending: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_useSchemaRefuseSchemaRef_SchemaRefsPending {
    pub const KEYS: [&'static str; 2] = ["schema", "refsPending"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_schema.as_ref().map(|x| (*x).clone()),
            1 => self.f_refsPending.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_schema = Some(x.clone()); }
                    1 => { r.f_refsPending = Some(x.clone()); }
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
                Some(0) => { r.f_schema = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_refsPending = Some(x.clone()); order.push(1); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((2 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_useSchemaRefuseSchemaRef_SchemaRefsPending }

/// typed entry of UIMeta_UIMetaProvider (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIMeta_UIMetaProvider(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIMeta_UIMetaProvider(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("children"), &V::Null)?);
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("children")])], "")?));
    let mut v_opt_4 = crate::rt::Lv::of(member_lit(&*v_props, "binding")?);
    let mut v_opt_5 = crate::rt::Lv::of(member_lit(&*v_props, "binding")?);
    let mut v_Next = crate::rt::Lv::of((p_NextPlugin_useNext(&[], &[(if ((strict_eq(&*v_opt_4, &V::Null)) || matches!(*v_opt_4, V::Undef)) { V::Undef } else { member_lit(&*v_opt_4, "WidgetRenderer")? }), (if ((strict_eq(&*v_opt_5, &V::Null)) || matches!(*v_opt_5, V::Undef)) { V::Undef } else { member_lit(&*v_opt_5, "widgetPlugins")? })])?));
    let mut v_port_7 = crate::rt::Lv::of(adapters::derived(&[proc_value(p_UIMeta_UIMetaProvider_lambda_6, vec![v_props.clone()], ""), arr(vec![member_lit(&*v_props, "binding")?])]) /* state.derived */?);
    let mut v_ctx = crate::rt::Lv::of((p_useMemoObject_useMemoObject(&[], &[merge_then(&[v_props.clone()], vec![("Next", v_Next.clone()), ("binding", v_port_7.clone())])?])?));
    return Ok((adapters::element(member_lit(&(p_UIMeta_UIMetaContextObj_value(&[], &[])?), "Provider")?, &[("value", v_ctx.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIMetaProvider (packages/react/src/UIMeta/UIMeta.tsx)
/// @origin @ui-schema/react@0.0.0/UIMeta/UIMeta.tsx:52#UIMetaProvider
pub fn p_UIMeta_UIMetaProvider(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIMeta_UIMetaProvider(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("children"), &V::Null)?);
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("children")])], "")?));
    let mut v_opt_4 = crate::rt::Lv::of(member_lit(&*v_props, "binding")?);
    let mut v_opt_5 = crate::rt::Lv::of(member_lit(&*v_props, "binding")?);
    let mut v_Next = crate::rt::Lv::of((p_NextPlugin_useNext(&[], &[(if ((strict_eq(&*v_opt_4, &V::Null)) || matches!(*v_opt_4, V::Undef)) { V::Undef } else { member_lit(&*v_opt_4, "WidgetRenderer")? }), (if ((strict_eq(&*v_opt_5, &V::Null)) || matches!(*v_opt_5, V::Undef)) { V::Undef } else { member_lit(&*v_opt_5, "widgetPlugins")? })])?));
    let mut v_port_7 = crate::rt::Lv::of(adapters::derived(&[proc_value(p_UIMeta_UIMetaProvider_lambda_6, vec![v_props.clone()], ""), arr(vec![member_lit(&*v_props, "binding")?])]) /* state.derived */?);
    let mut v_ctx = crate::rt::Lv::of((p_useMemoObject_useMemoObject(&[], &[merge_then(&[v_props.clone()], vec![("Next", v_Next.clone()), ("binding", v_port_7.clone())])?])?));
    return Ok((adapters::element(member_lit(&(p_UIMeta_UIMetaContextObj_value(&[], &[])?), "Provider")?, &[("value", v_ctx.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStoreProvider_UIStoreProvider (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStoreProvider_UIStoreProvider(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStoreProvider_UIStoreProvider(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("children"), &V::Null)?);
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_store = crate::rt::Lv::of((member_lit(v_arg_0, "store")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("children"), crate::lit!("showValidity"), crate::lit!("onChange"), crate::lit!("store")])], "")?));
    let mut v_ctx = crate::rt::Lv::of((adapters::derived(&[proc_value(p_UIStoreProvider_UIStoreProvider_lambda_7, vec![v_showValidity.clone(), v_store.clone()], ""), arr(vec![v_showValidity.clone(), v_store.clone()])]) /* state.derived */?));
    let mut v_value_8 = crate::rt::Lv::of(p_UIStoreProvider_UIStoreContextObj_value(&[], &[])?);
    let mut v_port_9 = crate::rt::Lv::of(adapters::element(declared_value(crate::rt::with_typed(proc_value(p_UIStoreActionsProvider_UIStoreActionsProvider, vec![], "UIStoreActionsProvider"), 2209869151, t_UIStoreActionsProvider_UIStoreActionsProvider as usize), p_UIStoreActionsProvider_UIStoreActionsProvider as ProcFn), &[("onChange", v_onChange.clone())], &[v_children.clone()], "")?);
    let mut v_port_10 = crate::rt::Lv::of(adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_UIStoreProvider_UIConfigProvider, vec![], "UIConfigProvider"), 2209869151, t_UIStoreProvider_UIConfigProvider as usize), p_UIStoreProvider_UIConfigProvider as ProcFn), merge_list(&[v_props.clone()])?, v_port_9.clone()], "")?);
    return Ok((adapters::element(member_lit(&*v_value_8, "Provider")?, &[("value", v_ctx.clone())], &[v_port_10.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStoreProvider (packages/react/src/UIStore/UIStoreProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStoreProvider.tsx:29#UIStoreProvider
pub fn p_UIStoreProvider_UIStoreProvider(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIStoreProvider_UIStoreProvider(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("children"), &V::Null)?);
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_store = crate::rt::Lv::of((member_lit(v_arg_0, "store")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("children"), crate::lit!("showValidity"), crate::lit!("onChange"), crate::lit!("store")])], "")?));
    let mut v_ctx = crate::rt::Lv::of((adapters::derived(&[proc_value(p_UIStoreProvider_UIStoreProvider_lambda_7, vec![v_showValidity.clone(), v_store.clone()], ""), arr(vec![v_showValidity.clone(), v_store.clone()])]) /* state.derived */?));
    let mut v_value_8 = crate::rt::Lv::of(p_UIStoreProvider_UIStoreContextObj_value(&[], &[])?);
    let mut v_port_9 = crate::rt::Lv::of(adapters::element(declared_value(crate::rt::with_typed(proc_value(p_UIStoreActionsProvider_UIStoreActionsProvider, vec![], "UIStoreActionsProvider"), 2209869151, t_UIStoreActionsProvider_UIStoreActionsProvider as usize), p_UIStoreActionsProvider_UIStoreActionsProvider as ProcFn), &[("onChange", v_onChange.clone())], &[v_children.clone()], "")?);
    let mut v_port_10 = crate::rt::Lv::of(adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_UIStoreProvider_UIConfigProvider, vec![], "UIConfigProvider"), 2209869151, t_UIStoreProvider_UIConfigProvider as usize), p_UIStoreProvider_UIConfigProvider as ProcFn), merge_list(&[v_props.clone()])?, v_port_9.clone()], "")?);
    return Ok((adapters::element(member_lit(&*v_value_8, "Provider")?, &[("value", v_ctx.clone())], &[v_port_10.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetEngine_WidgetEngine (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetEngine_WidgetEngine(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetEngine_WidgetEngine(bound, a_0)); }
    let v_props: &V = a_0;
    let mut v_t_23 = crate::rt::Lv::undef();
    let mut v_opt_25 = crate::rt::Lv::undef();
    let mut v_opt_28 = crate::rt::Lv::undef();
    let mut v_value_30 = crate::rt::Lv::undef();
    let mut v_t_31 = crate::rt::Lv::undef();
    let mut v_stack = crate::rt::Lv::undef();
    let mut v_t_34 = crate::rt::Lv::undef();
    let mut v_wrappedStack = crate::rt::Lv::undef();
    let mut v_port_35 = crate::rt::Lv::undef();
    let mut v_port_36 = crate::rt::Lv::undef();
    let mut v_t_38 = crate::rt::Lv::undef();
    let mut v_t_39 = crate::rt::Lv::undef();
    let mut v_r_1 = crate::rt::Lv::of(p_UIMeta_useUIMeta(&[], &[])?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_r_1, &crate::lit!("binding"), &V::Null)?);
    let mut v_binding = crate::rt::Lv::of((member_lit(&*v_r_1, "binding")?));
    let mut v_Next = crate::rt::Lv::of((member_lit(&*v_r_1, "Next")?));
    let mut v_meta = crate::rt::Lv::of((adapters::port("js.objectRest", &[v_r_1.clone(), arr(vec![crate::lit!("binding"), crate::lit!("Next")])], "")?));
    let mut v_config = crate::rt::Lv::of((p_UIStoreProvider_useUIConfig(&[], &[])?));
    let mut v_r_7 = crate::rt::Lv::of(p_UIStoreProvider_useUIStore(&[], &[])?);
    let mut v_check_8 = crate::rt::Lv::of(destructure(&*v_r_7, &crate::lit!("store"), &V::Null)?);
    let mut v_store = crate::rt::Lv::of((member_lit(&*v_r_7, "store")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(&*v_r_7, "showValidity")?));
    let mut v_r_11 = crate::rt::Lv::of(p_UIStoreActionsProvider_useUIStoreActions(&[], &[])?);
    let mut v_check_12 = crate::rt::Lv::of(destructure(&*v_r_11, &crate::lit!("onChange"), &V::Null)?);
    let mut v_onChange = crate::rt::Lv::of((member_lit(&*v_r_11, "onChange")?));
    let mut v_check_14 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("binding"), &crate::lit!("props"))?);
    let mut v_customBinding = crate::rt::Lv::of((member_lit(v_props, "binding")?));
    let mut v_StackWrapper = crate::rt::Lv::of((member_lit(v_props, "StackWrapper")?));
    let mut v_wrapperProps = crate::rt::Lv::of((member_lit(v_props, "wrapperProps")?));
    let mut v_isRoot = crate::rt::Lv::of((member_lit(v_props, "isRoot")?));
    let mut v_nestedProps = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_props).clone(), arr(vec![crate::lit!("binding"), crate::lit!("StackWrapper"), crate::lit!("wrapperProps"), crate::lit!("isRoot")])], "")?));
    let mut v_schema = crate::rt::Lv::undef();
    let mut v_parentSchema = crate::rt::Lv::undef();
    let mut v_storeKeys = crate::rt::Lv::undef();
    if (truthy(&(p_WidgetEngine_isRootProps(&[], &[(*v_props).clone()])?))) {
        crate::rt::put_v(&mut *v_storeKeys, (adapters::port("immutable.List", &[arr(vec![])], "List")?));
        crate::rt::put_v(&mut *v_schema, member_lit(v_props, "schema")?);
        crate::rt::put_v(&mut *v_parentSchema, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_t_23, member_lit(v_props, "storeKeys")?);
        if !(truthy(&*v_t_23)) {
            crate::rt::put_v(&mut *v_t_23, (adapters::port("immutable.List", &[arr(vec![])], "List")?));
        }
        crate::rt::put_v(&mut *v_storeKeys, v_t_23.clone());
        crate::rt::put_v(&mut *v_schema, member_lit(v_props, "schema")?);
        crate::rt::put_v(&mut *v_parentSchema, member_lit(v_props, "parentSchema")?);
    }
    if ((strict_eq(&*v_store, &V::Null)) || matches!(*v_store, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_25, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_25, (method_call(&*v_store, &crate::lit!("extractValues"), &[v_storeKeys.clone()], true, false, "store?.extractValues")?));
    }
    let mut v_values = crate::rt::Lv::of(v_opt_25.clone());
    let mut v_currentStoreKeys = crate::rt::Lv::of((p_useImmutable_useImmutable(&[], &[v_storeKeys.clone()])?));
    let mut v_activeWidgets = crate::rt::Lv::of((if (truthy(&*v_customBinding)) { v_customBinding.clone() } else { v_binding.clone() }));
    let mut v_t_29 = crate::rt::Lv::of(member_lit(v_props, "isVirtual")?);
    if !(truthy(&*v_t_29)) {
        if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_28, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_28, (adapters::im_get_slot(&*v_schema, crate::slot!("hidden"), &crate::lit!("hidden"), "schema?.get")?));
        }
        crate::rt::put_v(&mut *v_t_29, v_opt_28.clone());
    }
    let mut v_isVirtual = crate::rt::Lv::of(V::Bool(truthy(&*v_t_29)));
    if !(truthy(&*v_Next)) {
        return Ok(V::Null);
    } else {
        crate::rt::put_v(&mut *v_value_30, p_NextPlugin_NextPluginMemo_value(&[], &[])?);
        crate::rt::put_v(&mut *v_t_31, member_lit(v_props, "showValidity")?);
        crate::rt::put_v(&mut *v_stack, (adapters::port("framework.element", &[v_value_30.clone(), merge_then(&[v_meta.clone(), v_config.clone(), v_nestedProps.clone(), obj_lit(vec![("Next", v_Next.clone()), ("showValidity", (if (truthy(&*v_t_31)) { v_t_31.clone() } else { v_showValidity.clone() })), ("onChange", v_onChange.clone())]), (if (truthy(&*v_values)) { v_values.clone() } else { obj(vec![]) })], vec![("value", (if ((strict_eq(&*v_values, &V::Null)) || matches!(*v_values, V::Undef)) { V::Undef } else { member_lit(&*v_values, "value")? })), ("internalValue", (if ((strict_eq(&*v_values, &V::Null)) || matches!(*v_values, V::Undef)) { V::Undef } else { member_lit(&*v_values, "internalValue")? })), ("valid", V::Bool(true)), ("isVirtual", v_isVirtual.clone()), ("binding", v_activeWidgets.clone()), ("storeKeys", v_currentStoreKeys.clone()), ("parentSchema", v_parentSchema.clone()), ("schema", v_schema.clone())])?], "")?));
        if (truthy(&(if (truthy(&*v_StackWrapper)) { not(&V::Bool(truthy(&*v_isVirtual))) } else { v_StackWrapper.clone() }))) {
            crate::rt::put_v(&mut *v_t_34, (adapters::port("framework.element", &[v_StackWrapper.clone(), merge_list(&[obj_lit(vec![("schema", v_schema.clone()), ("storeKeys", v_currentStoreKeys.clone())]), (if (truthy(&*v_wrapperProps)) { v_wrapperProps.clone() } else { obj(vec![]) })])?, v_stack.clone()], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_34, v_stack.clone());
        }
        crate::rt::put_v(&mut *v_wrappedStack, v_t_34.clone());
        if (truthy(&*v_schema)) {
            if (truthy(&(if ((strict_eq(&*v_activeWidgets, &V::Null)) || matches!(*v_activeWidgets, V::Undef)) { V::Undef } else { member_lit(&*v_activeWidgets, "ErrorFallback")? }))) {
                crate::rt::put_v(&mut *v_port_35, adapters::im_get_slot(&*v_schema, crate::slot!("type"), &crate::lit!("type"), "schema.get")?);
                crate::rt::put_v(&mut *v_port_36, adapters::im_get_slot(&*v_schema, crate::slot!("widget"), &crate::lit!("widget"), "schema.get")?);
                crate::rt::put_v(&mut *v_t_38, (adapters::element(class_value_of(&crate::lit!("WidgetEngineErrorBoundary_WidgetEngineErrorBoundary")), &[("FallbackComponent", member_lit(&*v_activeWidgets, "ErrorFallback")?), ("type", v_port_35.clone()), ("widget", v_port_36.clone()), ("storeKeys", v_currentStoreKeys.clone())], &[v_wrappedStack.clone()], "")?));
            } else {
                crate::rt::put_v(&mut *v_t_38, v_wrappedStack.clone());
            }
            crate::rt::put_v(&mut *v_t_39, v_t_38.clone());
        } else {
            crate::rt::put_v(&mut *v_t_39, V::Null);
        }
        return Ok(v_t_39.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetEngine (packages/react/src/WidgetEngine/WidgetEngine.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/WidgetEngine.tsx:83#WidgetEngine
pub fn p_WidgetEngine_WidgetEngine(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_WidgetEngine_WidgetEngine(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_23 = crate::rt::Lv::undef();
    let mut v_opt_25 = crate::rt::Lv::undef();
    let mut v_opt_28 = crate::rt::Lv::undef();
    let mut v_value_30 = crate::rt::Lv::undef();
    let mut v_t_31 = crate::rt::Lv::undef();
    let mut v_stack = crate::rt::Lv::undef();
    let mut v_t_34 = crate::rt::Lv::undef();
    let mut v_wrappedStack = crate::rt::Lv::undef();
    let mut v_port_35 = crate::rt::Lv::undef();
    let mut v_port_36 = crate::rt::Lv::undef();
    let mut v_t_38 = crate::rt::Lv::undef();
    let mut v_t_39 = crate::rt::Lv::undef();
    let mut v_r_1 = crate::rt::Lv::of(p_UIMeta_useUIMeta(&[], &[])?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_r_1, &crate::lit!("binding"), &V::Null)?);
    let mut v_binding = crate::rt::Lv::of((member_lit(&*v_r_1, "binding")?));
    let mut v_Next = crate::rt::Lv::of((member_lit(&*v_r_1, "Next")?));
    let mut v_meta = crate::rt::Lv::of((adapters::port("js.objectRest", &[v_r_1.clone(), arr(vec![crate::lit!("binding"), crate::lit!("Next")])], "")?));
    let mut v_config = crate::rt::Lv::of((p_UIStoreProvider_useUIConfig(&[], &[])?));
    let mut v_r_7 = crate::rt::Lv::of(p_UIStoreProvider_useUIStore(&[], &[])?);
    let mut v_check_8 = crate::rt::Lv::of(destructure(&*v_r_7, &crate::lit!("store"), &V::Null)?);
    let mut v_store = crate::rt::Lv::of((member_lit(&*v_r_7, "store")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(&*v_r_7, "showValidity")?));
    let mut v_r_11 = crate::rt::Lv::of(p_UIStoreActionsProvider_useUIStoreActions(&[], &[])?);
    let mut v_check_12 = crate::rt::Lv::of(destructure(&*v_r_11, &crate::lit!("onChange"), &V::Null)?);
    let mut v_onChange = crate::rt::Lv::of((member_lit(&*v_r_11, "onChange")?));
    let mut v_check_14 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("binding"), &crate::lit!("props"))?);
    let mut v_customBinding = crate::rt::Lv::of((member_lit(v_props, "binding")?));
    let mut v_StackWrapper = crate::rt::Lv::of((member_lit(v_props, "StackWrapper")?));
    let mut v_wrapperProps = crate::rt::Lv::of((member_lit(v_props, "wrapperProps")?));
    let mut v_isRoot = crate::rt::Lv::of((member_lit(v_props, "isRoot")?));
    let mut v_nestedProps = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_props).clone(), arr(vec![crate::lit!("binding"), crate::lit!("StackWrapper"), crate::lit!("wrapperProps"), crate::lit!("isRoot")])], "")?));
    let mut v_schema = crate::rt::Lv::undef();
    let mut v_parentSchema = crate::rt::Lv::undef();
    let mut v_storeKeys = crate::rt::Lv::undef();
    if (truthy(&(p_WidgetEngine_isRootProps(&[], &[(*v_props).clone()])?))) {
        crate::rt::put_v(&mut *v_storeKeys, (adapters::port("immutable.List", &[arr(vec![])], "List")?));
        crate::rt::put_v(&mut *v_schema, member_lit(v_props, "schema")?);
        crate::rt::put_v(&mut *v_parentSchema, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_t_23, member_lit(v_props, "storeKeys")?);
        if !(truthy(&*v_t_23)) {
            crate::rt::put_v(&mut *v_t_23, (adapters::port("immutable.List", &[arr(vec![])], "List")?));
        }
        crate::rt::put_v(&mut *v_storeKeys, v_t_23.clone());
        crate::rt::put_v(&mut *v_schema, member_lit(v_props, "schema")?);
        crate::rt::put_v(&mut *v_parentSchema, member_lit(v_props, "parentSchema")?);
    }
    if ((strict_eq(&*v_store, &V::Null)) || matches!(*v_store, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_25, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_25, (method_call(&*v_store, &crate::lit!("extractValues"), &[v_storeKeys.clone()], true, false, "store?.extractValues")?));
    }
    let mut v_values = crate::rt::Lv::of(v_opt_25.clone());
    let mut v_currentStoreKeys = crate::rt::Lv::of((p_useImmutable_useImmutable(&[], &[v_storeKeys.clone()])?));
    let mut v_activeWidgets = crate::rt::Lv::of((if (truthy(&*v_customBinding)) { v_customBinding.clone() } else { v_binding.clone() }));
    let mut v_t_29 = crate::rt::Lv::of(member_lit(v_props, "isVirtual")?);
    if !(truthy(&*v_t_29)) {
        if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_28, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_28, (adapters::im_get_slot(&*v_schema, crate::slot!("hidden"), &crate::lit!("hidden"), "schema?.get")?));
        }
        crate::rt::put_v(&mut *v_t_29, v_opt_28.clone());
    }
    let mut v_isVirtual = crate::rt::Lv::of(V::Bool(truthy(&*v_t_29)));
    if !(truthy(&*v_Next)) {
        return Ok(V::Null);
    } else {
        crate::rt::put_v(&mut *v_value_30, p_NextPlugin_NextPluginMemo_value(&[], &[])?);
        crate::rt::put_v(&mut *v_t_31, member_lit(v_props, "showValidity")?);
        crate::rt::put_v(&mut *v_stack, (adapters::port("framework.element", &[v_value_30.clone(), merge_then(&[v_meta.clone(), v_config.clone(), v_nestedProps.clone(), obj_lit(vec![("Next", v_Next.clone()), ("showValidity", (if (truthy(&*v_t_31)) { v_t_31.clone() } else { v_showValidity.clone() })), ("onChange", v_onChange.clone())]), (if (truthy(&*v_values)) { v_values.clone() } else { obj(vec![]) })], vec![("value", (if ((strict_eq(&*v_values, &V::Null)) || matches!(*v_values, V::Undef)) { V::Undef } else { member_lit(&*v_values, "value")? })), ("internalValue", (if ((strict_eq(&*v_values, &V::Null)) || matches!(*v_values, V::Undef)) { V::Undef } else { member_lit(&*v_values, "internalValue")? })), ("valid", V::Bool(true)), ("isVirtual", v_isVirtual.clone()), ("binding", v_activeWidgets.clone()), ("storeKeys", v_currentStoreKeys.clone()), ("parentSchema", v_parentSchema.clone()), ("schema", v_schema.clone())])?], "")?));
        if (truthy(&(if (truthy(&*v_StackWrapper)) { not(&V::Bool(truthy(&*v_isVirtual))) } else { v_StackWrapper.clone() }))) {
            crate::rt::put_v(&mut *v_t_34, (adapters::port("framework.element", &[v_StackWrapper.clone(), merge_list(&[obj_lit(vec![("schema", v_schema.clone()), ("storeKeys", v_currentStoreKeys.clone())]), (if (truthy(&*v_wrapperProps)) { v_wrapperProps.clone() } else { obj(vec![]) })])?, v_stack.clone()], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_34, v_stack.clone());
        }
        crate::rt::put_v(&mut *v_wrappedStack, v_t_34.clone());
        if (truthy(&*v_schema)) {
            if (truthy(&(if ((strict_eq(&*v_activeWidgets, &V::Null)) || matches!(*v_activeWidgets, V::Undef)) { V::Undef } else { member_lit(&*v_activeWidgets, "ErrorFallback")? }))) {
                crate::rt::put_v(&mut *v_port_35, adapters::im_get_slot(&*v_schema, crate::slot!("type"), &crate::lit!("type"), "schema.get")?);
                crate::rt::put_v(&mut *v_port_36, adapters::im_get_slot(&*v_schema, crate::slot!("widget"), &crate::lit!("widget"), "schema.get")?);
                crate::rt::put_v(&mut *v_t_38, (adapters::element(class_value_of(&crate::lit!("WidgetEngineErrorBoundary_WidgetEngineErrorBoundary")), &[("FallbackComponent", member_lit(&*v_activeWidgets, "ErrorFallback")?), ("type", v_port_35.clone()), ("widget", v_port_36.clone()), ("storeKeys", v_currentStoreKeys.clone())], &[v_wrappedStack.clone()], "")?));
            } else {
                crate::rt::put_v(&mut *v_t_38, v_wrappedStack.clone());
            }
            crate::rt::put_v(&mut *v_t_39, v_t_38.clone());
        } else {
            crate::rt::put_v(&mut *v_t_39, V::Null);
        }
        return Ok(v_t_39.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of applyWidgetEngine_applyWidgetEngine (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_applyWidgetEngine_applyWidgetEngine(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_applyWidgetEngine_applyWidgetEngine(bound, a_0)); }
    let ao_typed_args = [a_0.clone()];
    let args: &[V] = &ao_typed_args;
    let v_CustomWidget = args.get(0).unwrap_or(&V::Undef);
    let mut v_CustomStack = crate::rt::Lv::of(proc_value(p_applyWidgetEngine_applyWidgetEngine_lambda_38, vec![(*v_CustomWidget).clone()], "CustomStack"));
    let mut v_r_1 = crate::rt::Lv::of(p_getDisplayName_getDisplayName(&[], &[(*v_CustomWidget).clone()])?);
    let _ = put(&*v_CustomStack, &crate::lit!("displayName"), add(&add(&crate::lit!("ApplyWidgetEngine("), &string_of(&*v_r_1)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    return Ok((p_memo_memo(&[], &[v_CustomStack.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// applyWidgetEngine (packages/react/src/applyWidgetEngine/applyWidgetEngine.tsx)
/// @origin @ui-schema/react@0.0.0/applyWidgetEngine/applyWidgetEngine.tsx:31#applyWidgetEngine
pub fn p_applyWidgetEngine_applyWidgetEngine(bound: &[V], args: &[V]) -> R {
    let v_CustomWidget = args.get(0).unwrap_or(&V::Undef);
    let mut v_CustomStack = crate::rt::Lv::of(proc_value(p_applyWidgetEngine_applyWidgetEngine_lambda_38, vec![(*v_CustomWidget).clone()], "CustomStack"));
    let mut v_r_1 = crate::rt::Lv::of(p_getDisplayName_getDisplayName(&[], &[(*v_CustomWidget).clone()])?);
    let _ = put(&*v_CustomStack, &crate::lit!("displayName"), add(&add(&crate::lit!("ApplyWidgetEngine("), &string_of(&*v_r_1)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    return Ok((p_memo_memo(&[], &[v_CustomStack.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of applyWidgetEngine_injectWidgetEngine (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_applyWidgetEngine_injectWidgetEngine(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_applyWidgetEngine_injectWidgetEngine(bound, a_0, a_1)); }
    let v_Wrapper: &V = a_0;
    let v_CustomWidget: &V = a_1;
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_CustomStack = crate::rt::Lv::of(proc_value(p_applyWidgetEngine_injectWidgetEngine_lambda_39, vec![(*v_Wrapper).clone(), (*v_CustomWidget).clone()], "CustomStack"));
    let mut v_r_1 = crate::rt::Lv::of(p_getDisplayName_getDisplayName(&[], &[(*v_Wrapper).clone()])?);
    if (truthy(v_CustomWidget)) {
        crate::rt::put_v(&mut *v_t_3, add(&add(&crate::lit!("("), &string_of(&(p_getDisplayName_getDisplayName(&[], &[(*v_CustomWidget).clone()])?))?)?, &crate::lit!(")"))?);
    } else {
        crate::rt::put_v(&mut *v_t_3, crate::lit!(""));
    }
    let _ = put(&*v_CustomStack, &crate::lit!("displayName"), add(&add(&add(&crate::lit!("InjectWidgetEngine("), &string_of(&*v_r_1)?)?, &string_of(&*v_t_3)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    return Ok((p_memo_memo(&[], &[v_CustomStack.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// injectWidgetEngine (packages/react/src/applyWidgetEngine/applyWidgetEngine.tsx)
/// @origin @ui-schema/react@0.0.0/applyWidgetEngine/applyWidgetEngine.tsx:47#injectWidgetEngine
pub fn p_applyWidgetEngine_injectWidgetEngine(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_applyWidgetEngine_injectWidgetEngine(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_Wrapper = args.get(0).unwrap_or(&V::Undef);
    let v_CustomWidget = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_CustomStack = crate::rt::Lv::of(proc_value(p_applyWidgetEngine_injectWidgetEngine_lambda_39, vec![(*v_Wrapper).clone(), (*v_CustomWidget).clone()], "CustomStack"));
    let mut v_r_1 = crate::rt::Lv::of(p_getDisplayName_getDisplayName(&[], &[(*v_Wrapper).clone()])?);
    if (truthy(v_CustomWidget)) {
        crate::rt::put_v(&mut *v_t_3, add(&add(&crate::lit!("("), &string_of(&(p_getDisplayName_getDisplayName(&[], &[(*v_CustomWidget).clone()])?))?)?, &crate::lit!(")"))?);
    } else {
        crate::rt::put_v(&mut *v_t_3, crate::lit!(""));
    }
    let _ = put(&*v_CustomStack, &crate::lit!("displayName"), add(&add(&add(&crate::lit!("InjectWidgetEngine("), &string_of(&*v_r_1)?)?, &string_of(&*v_t_3)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    return Ok((p_memo_memo(&[], &[v_CustomStack.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ExtractStorePlugin (made once)
/// @origin @ui-schema/react@0.0.0/ExtractStorePlugin/ExtractStorePlugin.tsx:6#ExtractStorePlugin (made once)
pub fn p_ExtractStorePlugin_ExtractStorePlugin_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ExtractStorePlugin_ExtractStorePlugin_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ExtractStorePlugin_ExtractStorePlugin_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_2, p_extractValue_extractValue(&[], &[(p_NextPlugin_NextPluginMemo_value(&[], &[])?)])?);
        let _ = put(&v_app, &crate::lit!("ExtractStorePlugin_ExtractStorePlugin_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ExtractStorePlugin_ExtractStorePlugin_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of NoWidget_NoWidget (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_NoWidget_NoWidget(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_NoWidget_NoWidget(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("scope"), &V::Null)?);
    let mut v_scope = crate::rt::Lv::of((member_lit(v_arg_0, "scope")?));
    let mut v_widgetId = crate::rt::Lv::of((member_lit(v_arg_0, "widgetId")?));
    return Ok((adapters::port("framework.element", &[(adapters::port("framework.fragment", &[], "")?), V::Null, crate::lit!("missing-"), v_scope.clone(), (if (truthy(&*v_widgetId)) { add(&crate::lit!("-"), &*v_widgetId)? } else { crate::lit!("") })], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// NoWidget (packages/react/src/NoWidget/NoWidget.tsx)
/// @origin @ui-schema/react@0.0.0/NoWidget/NoWidget.tsx:4#NoWidget
pub fn p_NoWidget_NoWidget(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_NoWidget_NoWidget(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("scope"), &V::Null)?);
    let mut v_scope = crate::rt::Lv::of((member_lit(v_arg_0, "scope")?));
    let mut v_widgetId = crate::rt::Lv::of((member_lit(v_arg_0, "widgetId")?));
    return Ok((adapters::port("framework.element", &[(adapters::port("framework.fragment", &[], "")?), V::Null, crate::lit!("missing-"), v_scope.clone(), (if (truthy(&*v_widgetId)) { add(&crate::lit!("-"), &*v_widgetId)? } else { crate::lit!("") })], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaResourceProvider_SchemaResourceProviderBase (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaResourceProvider_SchemaResourceProviderBase(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaResourceProvider_SchemaResourceProviderBase(bound, a_0)); }
    let v_props: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("resource"), &crate::lit!("props"))?);
    let mut v_resource = crate::rt::Lv::of((member_lit(v_props, "resource")?));
    let mut v_resources = crate::rt::Lv::of((member_lit(v_props, "resources")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_props, "schema")?));
    let mut v_children = crate::rt::Lv::of((member_lit(v_props, "children")?));
    let mut v_context = crate::rt::Lv::of((adapters::derived(&[proc_value(p_SchemaResourceProvider_SchemaResourceProviderBase_lambda_40, vec![v_resources.clone(), v_resource.clone(), v_schema.clone()], ""), arr(vec![v_resource.clone(), v_resources.clone(), v_schema.clone()])]) /* state.derived */?));
    return Ok((adapters::element(member_lit(&(p_SchemaResourceProvider_SchemaResourceContext_value(&[], &[])?), "Provider")?, &[("value", v_context.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaResourceProviderBase (packages/react/src/SchemaResourceProvider/SchemaResourceProvider.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaResourceProvider/SchemaResourceProvider.tsx:28#SchemaResourceProviderBase
pub fn p_SchemaResourceProvider_SchemaResourceProviderBase(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_SchemaResourceProvider_SchemaResourceProviderBase(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("resource"), &crate::lit!("props"))?);
    let mut v_resource = crate::rt::Lv::of((member_lit(v_props, "resource")?));
    let mut v_resources = crate::rt::Lv::of((member_lit(v_props, "resources")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_props, "schema")?));
    let mut v_children = crate::rt::Lv::of((member_lit(v_props, "children")?));
    let mut v_context = crate::rt::Lv::of((adapters::derived(&[proc_value(p_SchemaResourceProvider_SchemaResourceProviderBase_lambda_40, vec![v_resources.clone(), v_resource.clone(), v_schema.clone()], ""), arr(vec![v_resource.clone(), v_resources.clone(), v_schema.clone()])]) /* state.derived */?));
    return Ok((adapters::element(member_lit(&(p_SchemaResourceProvider_SchemaResourceContext_value(&[], &[])?), "Provider")?, &[("value", v_context.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResourceProvider (made once)
/// @origin @ui-schema/react@0.0.0/SchemaResourceProvider/SchemaResourceProvider.tsx:47#SchemaResourceProvider (made once)
pub fn p_SchemaResourceProvider_SchemaResourceProvider_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("SchemaResourceProvider_SchemaResourceProvider_value"))?) {
        return Ok(property(&v_app, &crate::lit!("SchemaResourceProvider_SchemaResourceProvider_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_1, p_memo_memo(&[], &[declared_value(crate::rt::with_typed(proc_value(p_SchemaResourceProvider_SchemaResourceProviderBase, vec![], "SchemaResourceProviderBase"), 2209869151, t_SchemaResourceProvider_SchemaResourceProviderBase as usize), p_SchemaResourceProvider_SchemaResourceProviderBase as ProcFn)])?);
        let _ = put(&v_app, &crate::lit!("SchemaResourceProvider_SchemaResourceProvider_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("SchemaResourceProvider_SchemaResourceProvider_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaResourceProvider_useSchemaResource () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaResourceProvider_useSchemaResource(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaResourceProvider_useSchemaResource(bound)); }
    return Ok((adapters::context_read(&[(p_SchemaResourceProvider_SchemaResourceContext_value(&[], &[])?)]) /* state.read */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useSchemaResource (packages/react/src/SchemaResourceProvider/SchemaResourceProvider.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaResourceProvider/SchemaResourceProvider.tsx:49#useSchemaResource
pub fn p_SchemaResourceProvider_useSchemaResource(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_SchemaResourceProvider_useSchemaResource(bound);
        }
    }
    return Ok((adapters::context_read(&[(p_SchemaResourceProvider_SchemaResourceContext_value(&[], &[])?)]) /* state.read */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of buildScopeTree_buildScopeTree (&V, &V, &V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_buildScopeTree_buildScopeTree(bound: &[V], a_0: &V, a_1: &V, a_2: &V, a_3: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_buildScopeTree_buildScopeTree(bound, a_0, a_1, a_2, a_3)); }
    let ao_typed_args = [a_0.clone(), a_1.clone(), a_2.clone(), a_3.clone()];
    let args: &[V] = &ao_typed_args;
    let v_storeKeys = args.get(0).unwrap_or(&V::Undef);
    let mut v_root = arg(args, 1);
    let v_onMiss = args.get(2).unwrap_or(&V::Undef);
    let v_onMissWrapper = args.get(3).unwrap_or(&V::Undef);
    let mut v_key = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_called_16 = crate::rt::Lv::undef();
    let mut v_port_17 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_current = crate::rt::Lv::of(v_root.clone());
    let mut v_path = crate::rt::Lv::of(arr(vec![]));
    let mut v_incomplete = crate::rt::Lv::of(V::Bool(false));
    let mut ao_it_port_1 = adapters::for_of(&[(*v_storeKeys).clone()], "storeKeys")?;
    while let Some(ao_x) = ao_it_port_1.next_value()? {
        crate::rt::put_v(&mut *v_key, ao_x);
        if !(truthy(&*v_current)) {
            crate::rt::put_v(&mut *v_current, (call_text(v_onMissWrapper, &[], "onMissWrapper")?));
            if (truthy(&v_root)) {
                crate::rt::put_v(&mut *v_t_5, (adapters::lib_method("immutable.setIn", &[v_root.clone(), v_path.clone(), v_current.clone()], "root.setIn")?));
            } else {
                crate::rt::put_v(&mut *v_t_5, v_current.clone());
            }
            crate::rt::put_v(&mut v_root, v_t_5.clone());
        }
        crate::rt::put_v(&mut *v_called_6, method_call(&*v_path, &crate::lit!("push"), &[crate::lit!("children")], false, false, "path.push")?);
        *v_current = (adapters::im_get_slot(&*v_current, crate::slot!("children"), &crate::lit!("children"), "current.get")?);
        if (type_is(&*v_key, "number")) {
            crate::rt::put_v(&mut *v_t_9, not(&V::Bool(truthy(&*v_current))));
            if truthy(&not(&*v_t_9)) {
                crate::rt::put_v(&mut *v_t_9, not(&V::Bool(truthy(&(adapters::is_list_of(&*v_current)?)))));
            }
            if (truthy(&*v_t_9)) {
                if !(truthy(v_onMiss)) {
                    crate::rt::put_v(&mut *v_incomplete, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_current, (call_text(v_onMiss, &[v_key.clone()], "onMiss")?));
                    v_root = (adapters::lib_method("immutable.setIn", &[v_root.clone(), v_path.clone(), v_current.clone()], "")?);
                    crate::rt::put_v(&mut *v_called_16, method_call(&*v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?);
                    crate::rt::put_v(&mut *v_port_17, adapters::im_get(&*v_current, &*v_key, "current.get")?);
                    crate::rt::put_v(&mut *v_current, v_port_17.clone());
                    continue;
                }
            } else {
                crate::rt::put_v(&mut *v_called_16, method_call(&*v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?);
                crate::rt::put_v(&mut *v_port_17, adapters::im_get(&*v_current, &*v_key, "current.get")?);
                crate::rt::put_v(&mut *v_current, v_port_17.clone());
                continue;
            }
        } else {
            crate::rt::put_v(&mut *v_t_13, not(&V::Bool(truthy(&*v_current))));
            if truthy(&not(&*v_t_13)) {
                crate::rt::put_v(&mut *v_t_13, not(&V::Bool(truthy(&(adapters::is_map_of(&*v_current)?)))));
            }
            if (truthy(&*v_t_13)) {
                if !(truthy(v_onMiss)) {
                    crate::rt::put_v(&mut *v_incomplete, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_current, (call_text(v_onMiss, &[v_key.clone()], "onMiss")?));
                    v_root = (adapters::lib_method("immutable.setIn", &[v_root.clone(), v_path.clone(), v_current.clone()], "")?);
                    crate::rt::put_v(&mut *v_called_16, method_call(&*v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?);
                    crate::rt::put_v(&mut *v_port_17, adapters::im_get(&*v_current, &*v_key, "current.get")?);
                    crate::rt::put_v(&mut *v_current, v_port_17.clone());
                    continue;
                }
            } else {
                crate::rt::put_v(&mut *v_called_16, method_call(&*v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?);
                crate::rt::put_v(&mut *v_port_17, adapters::im_get(&*v_current, &*v_key, "current.get")?);
                crate::rt::put_v(&mut *v_current, v_port_17.clone());
                continue;
            }
        }
        break;
    }
    return Ok(obj_lit(vec![("root", v_root.clone()), ("incomplete", v_incomplete.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// buildScopeTree (packages/react/src/storeBuildScopeTree/buildScopeTree.ts)
/// @origin @ui-schema/react@0.0.0/storeBuildScopeTree/buildScopeTree.ts:4#buildScopeTree
pub fn p_buildScopeTree_buildScopeTree(bound: &[V], args: &[V]) -> R {
    let v_storeKeys = args.get(0).unwrap_or(&V::Undef);
    let mut v_root = arg(args, 1);
    let v_onMiss = args.get(2).unwrap_or(&V::Undef);
    let v_onMissWrapper = args.get(3).unwrap_or(&V::Undef);
    let mut v_key = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_called_16 = crate::rt::Lv::undef();
    let mut v_port_17 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_current = crate::rt::Lv::of(v_root.clone());
    let mut v_path = crate::rt::Lv::of(arr(vec![]));
    let mut v_incomplete = crate::rt::Lv::of(V::Bool(false));
    let mut ao_it_port_1 = adapters::for_of(&[(*v_storeKeys).clone()], "storeKeys")?;
    while let Some(ao_x) = ao_it_port_1.next_value()? {
        crate::rt::put_v(&mut *v_key, ao_x);
        if !(truthy(&*v_current)) {
            crate::rt::put_v(&mut *v_current, (call_text(v_onMissWrapper, &[], "onMissWrapper")?));
            if (truthy(&v_root)) {
                crate::rt::put_v(&mut *v_t_5, (adapters::lib_method("immutable.setIn", &[v_root.clone(), v_path.clone(), v_current.clone()], "root.setIn")?));
            } else {
                crate::rt::put_v(&mut *v_t_5, v_current.clone());
            }
            crate::rt::put_v(&mut v_root, v_t_5.clone());
        }
        crate::rt::put_v(&mut *v_called_6, method_call(&*v_path, &crate::lit!("push"), &[crate::lit!("children")], false, false, "path.push")?);
        *v_current = (adapters::im_get_slot(&*v_current, crate::slot!("children"), &crate::lit!("children"), "current.get")?);
        if (type_is(&*v_key, "number")) {
            crate::rt::put_v(&mut *v_t_9, not(&V::Bool(truthy(&*v_current))));
            if truthy(&not(&*v_t_9)) {
                crate::rt::put_v(&mut *v_t_9, not(&V::Bool(truthy(&(adapters::is_list_of(&*v_current)?)))));
            }
            if (truthy(&*v_t_9)) {
                if !(truthy(v_onMiss)) {
                    crate::rt::put_v(&mut *v_incomplete, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_current, (call_text(v_onMiss, &[v_key.clone()], "onMiss")?));
                    v_root = (adapters::lib_method("immutable.setIn", &[v_root.clone(), v_path.clone(), v_current.clone()], "")?);
                    crate::rt::put_v(&mut *v_called_16, method_call(&*v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?);
                    crate::rt::put_v(&mut *v_port_17, adapters::im_get(&*v_current, &*v_key, "current.get")?);
                    crate::rt::put_v(&mut *v_current, v_port_17.clone());
                    continue;
                }
            } else {
                crate::rt::put_v(&mut *v_called_16, method_call(&*v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?);
                crate::rt::put_v(&mut *v_port_17, adapters::im_get(&*v_current, &*v_key, "current.get")?);
                crate::rt::put_v(&mut *v_current, v_port_17.clone());
                continue;
            }
        } else {
            crate::rt::put_v(&mut *v_t_13, not(&V::Bool(truthy(&*v_current))));
            if truthy(&not(&*v_t_13)) {
                crate::rt::put_v(&mut *v_t_13, not(&V::Bool(truthy(&(adapters::is_map_of(&*v_current)?)))));
            }
            if (truthy(&*v_t_13)) {
                if !(truthy(v_onMiss)) {
                    crate::rt::put_v(&mut *v_incomplete, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_current, (call_text(v_onMiss, &[v_key.clone()], "onMiss")?));
                    v_root = (adapters::lib_method("immutable.setIn", &[v_root.clone(), v_path.clone(), v_current.clone()], "")?);
                    crate::rt::put_v(&mut *v_called_16, method_call(&*v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?);
                    crate::rt::put_v(&mut *v_port_17, adapters::im_get(&*v_current, &*v_key, "current.get")?);
                    crate::rt::put_v(&mut *v_current, v_port_17.clone());
                    continue;
                }
            } else {
                crate::rt::put_v(&mut *v_called_16, method_call(&*v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?);
                crate::rt::put_v(&mut *v_port_17, adapters::im_get(&*v_current, &*v_key, "current.get")?);
                crate::rt::put_v(&mut *v_current, v_port_17.clone());
                continue;
            }
        }
        break;
    }
    return Ok(obj_lit(vec![("root", v_root.clone()), ("incomplete", v_incomplete.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// buildTree (packages/react/src/storeBuildScopeTree/buildTree.ts)
/// @origin @ui-schema/react@0.0.0/storeBuildScopeTree/buildTree.ts:4#buildTree
pub fn p_buildTree_buildTree(bound: &[V], args: &[V]) -> R {
    let v_storeKeys = args.get(0).unwrap_or(&V::Undef);
    let mut v_root = arg(args, 1);
    let v_onMiss = args.get(2).unwrap_or(&V::Undef);
    let mut v_key = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_called_13 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_current = crate::rt::Lv::of(v_root.clone());
    let mut v_path = crate::rt::Lv::of(arr(vec![]));
    let mut v_incomplete = crate::rt::Lv::of(V::Bool(false));
    let mut ao_it_port_1 = adapters::for_of(&[(*v_storeKeys).clone()], "storeKeys")?;
    while let Some(ao_x) = ao_it_port_1.next_value()? {
        crate::rt::put_v(&mut *v_key, ao_x);
        if (type_is(&*v_key, "number")) {
            crate::rt::put_v(&mut *v_t_4, not(&V::Bool(truthy(&*v_current))));
            if truthy(&not(&*v_t_4)) {
                crate::rt::put_v(&mut *v_t_4, not(&V::Bool(truthy(&(adapters::is_list_of(&*v_current)?)))));
            }
            if (truthy(&*v_t_4)) {
                if !(truthy(v_onMiss)) {
                    crate::rt::put_v(&mut *v_incomplete, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_current, (call_text(v_onMiss, &[v_key.clone()], "onMiss")?));
                    if (truthy(&v_root)) {
                        crate::rt::put_v(&mut *v_t_7, (adapters::lib_method("immutable.setIn", &[v_root.clone(), v_path.clone(), v_current.clone()], "root.setIn")?));
                    } else {
                        crate::rt::put_v(&mut *v_t_7, v_current.clone());
                    }
                    crate::rt::put_v(&mut v_root, v_t_7.clone());
                    crate::rt::put_v(&mut *v_called_13, method_call(&*v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?);
                    crate::rt::put_v(&mut *v_port_14, adapters::im_get(&*v_current, &*v_key, "current.get")?);
                    crate::rt::put_v(&mut *v_current, v_port_14.clone());
                    continue;
                }
            } else {
                crate::rt::put_v(&mut *v_called_13, method_call(&*v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?);
                crate::rt::put_v(&mut *v_port_14, adapters::im_get(&*v_current, &*v_key, "current.get")?);
                crate::rt::put_v(&mut *v_current, v_port_14.clone());
                continue;
            }
        } else {
            crate::rt::put_v(&mut *v_t_9, not(&V::Bool(truthy(&*v_current))));
            if truthy(&not(&*v_t_9)) {
                crate::rt::put_v(&mut *v_t_9, not(&V::Bool(truthy(&(adapters::is_map_of(&*v_current)?)))));
            }
            if (truthy(&*v_t_9)) {
                if !(truthy(v_onMiss)) {
                    crate::rt::put_v(&mut *v_incomplete, V::Bool(true));
                } else {
                    crate::rt::put_v(&mut *v_current, (call_text(v_onMiss, &[v_key.clone()], "onMiss")?));
                    if (truthy(&v_root)) {
                        crate::rt::put_v(&mut *v_t_12, (adapters::lib_method("immutable.setIn", &[v_root.clone(), v_path.clone(), v_current.clone()], "root.setIn")?));
                    } else {
                        crate::rt::put_v(&mut *v_t_12, v_current.clone());
                    }
                    crate::rt::put_v(&mut v_root, v_t_12.clone());
                    crate::rt::put_v(&mut *v_called_13, method_call(&*v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?);
                    crate::rt::put_v(&mut *v_port_14, adapters::im_get(&*v_current, &*v_key, "current.get")?);
                    crate::rt::put_v(&mut *v_current, v_port_14.clone());
                    continue;
                }
            } else {
                crate::rt::put_v(&mut *v_called_13, method_call(&*v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?);
                crate::rt::put_v(&mut *v_port_14, adapters::im_get(&*v_current, &*v_key, "current.get")?);
                crate::rt::put_v(&mut *v_current, v_port_14.clone());
                continue;
            }
        }
        break;
    }
    return Ok(obj_lit(vec![("root", v_root.clone()), ("incomplete", v_incomplete.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of storeBuildScopeTree_storeBuildScopeTree (&V, &std::rc::Rc<str>, &V, &V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_storeBuildScopeTree_storeBuildScopeTree(bound: &[V], a_0: &V, a_1: &std::rc::Rc<str>, a_2: &V, a_3: &V, a_4: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_storeBuildScopeTree_storeBuildScopeTree(bound, a_0, a_1, a_2, a_3, a_4)); }
    let v_storeKeys: &V = a_0;
    let mut v_scope = V::Str(a_1.clone());
    let mut v_store = a_2.clone();
    let v_onMiss: &V = a_3;
    let v_onMissWrapper: &V = a_4;
    let mut t_r_4: Option<std::rc::Rc<R_buildScopeTreebuildScopeTree_RootIncomplete>> = None;
    let mut g_r_4 = crate::rt::Lv::undef();
    let mut t_t_6: Option<std::rc::Rc<R_buildScopeTreebuildScopeTree_RootIncomplete>> = None;
    let mut g_t_6 = crate::rt::Lv::undef();
    let mut t_r_5: Option<std::rc::Rc<R_buildScopeTreebuildScopeTree_RootIncomplete>> = None;
    let mut g_r_5 = crate::rt::Lv::undef();
    let mut t_nextScopeRoot: Option<std::rc::Rc<R_buildScopeTreebuildScopeTree_RootIncomplete>> = None;
    let mut g_nextScopeRoot = crate::rt::Lv::undef();
    let mut v_root = crate::rt::Lv::of((adapters::im_get(&v_store, &v_scope, "store.get")?));
    if (truthy(&(not(&V::Bool(truthy(&*v_root))))) && (truthy(&v_onMissWrapper))) {
        crate::rt::put_v(&mut *v_root, ((match crate::rt::typed_entry(&v_onMissWrapper, 2876370679) { Some((e, b)) => { let t: fn(&[V]) -> R = unsafe { std::mem::transmute::<usize, fn(&[V]) -> R>(e) }; t(b) } None => call_text(&v_onMissWrapper, &[], "onMissWrapper") })?));
    }
    if (truthy(&v_onMissWrapper)) {
        { let x = t_buildScopeTree_buildScopeTree(&[], &v_storeKeys, &*v_root, &v_onMiss, &v_onMissWrapper)?; match R_buildScopeTreebuildScopeTree_RootIncomplete::from_v(&x) { Some(r) => { t_r_4 = Some(r); } None => { t_r_4 = None; *g_r_4 = x; } } }
        t_t_6 = t_r_4.clone(); *g_t_6 = g_r_4.clone();
    } else {
        { let x = p_buildTree_buildTree(&[], &[v_storeKeys.clone(), v_root.clone(), v_onMiss.clone()])?; match R_buildScopeTreebuildScopeTree_RootIncomplete::from_v(&x) { Some(r) => { t_r_5 = Some(r); } None => { t_r_5 = None; *g_r_5 = x; } } }
        t_t_6 = t_r_5.clone(); *g_t_6 = g_r_5.clone();
    }
    t_nextScopeRoot = t_t_6.clone(); *g_nextScopeRoot = g_t_6.clone();
    if (truthy(&(match &t_nextScopeRoot { Some(r) => r.f_incomplete.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_nextScopeRoot, "incomplete")? }))) {
        return Ok(obj_lit(vec![("store", v_store.clone()), ("incomplete", V::Bool(true))]));
    } else {
        v_store = (adapters::lib_method("immutable.set", &[v_store.clone(), v_scope.clone(), (match &t_nextScopeRoot { Some(r) => r.f_root.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_nextScopeRoot, "root")? })], "store.set")?);
        return Ok(obj_lit(vec![("store", v_store.clone()), ("incomplete", V::Bool(false))]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// storeBuildScopeTree (packages/react/src/storeBuildScopeTree/storeBuildScopeTree.ts)
/// @origin @ui-schema/react@0.0.0/storeBuildScopeTree/storeBuildScopeTree.ts:6#storeBuildScopeTree
pub fn p_storeBuildScopeTree_storeBuildScopeTree(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_1) = (match args.get(1).unwrap_or(&V::Undef) { V::Str(x) => Some(x.clone()), _ => None }) else { break 'typed; };
            let Some(a_3) = Some(args.get(3).unwrap_or(&V::Undef).clone()) else { break 'typed; };
            let Some(a_4) = Some(args.get(4).unwrap_or(&V::Undef).clone()) else { break 'typed; };
            return t_storeBuildScopeTree_storeBuildScopeTree(bound, args.get(0).unwrap_or(&V::Undef), &a_1, args.get(2).unwrap_or(&V::Undef), &a_3, &a_4);
        }
    }
    let v_storeKeys = args.get(0).unwrap_or(&V::Undef);
    let v_scope = args.get(1).unwrap_or(&V::Undef);
    let mut v_store = arg(args, 2);
    let v_onMiss = args.get(3).unwrap_or(&V::Undef);
    let v_onMissWrapper = args.get(4).unwrap_or(&V::Undef);
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_root = crate::rt::Lv::of((adapters::im_get(&v_store, &(*v_scope), "store.get")?));
    if (truthy(&(not(&V::Bool(truthy(&*v_root))))) && (truthy(v_onMissWrapper))) {
        crate::rt::put_v(&mut *v_root, (call_text(v_onMissWrapper, &[], "onMissWrapper")?));
    }
    if (truthy(v_onMissWrapper)) {
        crate::rt::put_v(&mut *v_t_6, (p_buildScopeTree_buildScopeTree(&[], &[(*v_storeKeys).clone(), v_root.clone(), (*v_onMiss).clone(), (*v_onMissWrapper).clone()])?));
    } else {
        crate::rt::put_v(&mut *v_t_6, (p_buildTree_buildTree(&[], &[(*v_storeKeys).clone(), v_root.clone(), (*v_onMiss).clone()])?));
    }
    let mut v_nextScopeRoot = crate::rt::Lv::of(v_t_6.clone());
    if (truthy(&member_lit(&*v_nextScopeRoot, "incomplete")?)) {
        return Ok(obj_lit(vec![("store", v_store.clone()), ("incomplete", V::Bool(true))]));
    } else {
        v_store = (adapters::lib_method("immutable.set", &[v_store.clone(), (*v_scope).clone(), member_lit(&*v_nextScopeRoot, "root")?], "store.set")?);
        return Ok(obj_lit(vec![("store", v_store.clone()), ("incomplete", V::Bool(false))]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of scopeUpdaterInternals_scopeUpdaterInternals (&V, &V, &V, &std::rc::Rc<str>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_scopeUpdaterInternals_scopeUpdaterInternals(bound: &[V], a_0: &V, a_1: &V, a_2: &V, a_3: &std::rc::Rc<str>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_scopeUpdaterInternals_scopeUpdaterInternals(bound, a_0, a_1, a_2, a_3)); }
    let v_store: &V = a_0;
    let v_storeKeys: &V = a_1;
    let v_newValue: &V = a_2;
    let mut v_op = V::Str(a_3.clone());
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut t_r_1: Option<std::rc::Rc<R_storeBuildScopeTreestoreBuildScopeTree_IncompleteStore>> = None;
    let mut g_r_1 = crate::rt::Lv::undef();
    let mut t_storeBuild: Option<std::rc::Rc<R_storeBuildScopeTreestoreBuildScopeTree_IncompleteStore>> = None;
    let mut g_storeBuild = crate::rt::Lv::undef();
    { let x = p_storeBuildScopeTree_storeBuildScopeTree(&[], &[v_storeKeys.clone(), crate::lit!("internals"), v_store.clone(), (if truthy(&(match &v_op { V::Str(value) => V::Bool(value.as_ref() == "set"), _ => V::Bool(strict_eq(&v_op, &crate::lit!("set"))) })) { proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_41, vec![], "") } else { V::Undef }), proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_42, vec![], "")])?; match R_storeBuildScopeTreestoreBuildScopeTree_IncompleteStore::from_v(&x) { Some(r) => { t_r_1 = Some(r); } None => { t_r_1 = None; *g_r_1 = x; } } }
    t_storeBuild = t_r_1.clone(); *g_storeBuild = g_r_1.clone();
    if (truthy(&(match &t_storeBuild { Some(r) => r.f_incomplete.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_storeBuild, "incomplete")? }))) {
        return Ok(v_store.clone());
    } else {
        if (truthy(&member_lit(&v_storeKeys, "size")?)) {
            crate::rt::put_v(&mut *v_t_5, (p_UIStore_addNestKey(&[], &[crate::lit!("children"), v_storeKeys.clone()])?));
        } else {
            if (kind_is(&v_storeKeys, "list")) {
                crate::rt::put_v(&mut *v_t_4, (adapters::port("immutable.List", &[v_storeKeys.clone()], "List")?));
            } else {
                crate::rt::put_v(&mut *v_t_4, v_storeKeys.clone());
            }
            crate::rt::put_v(&mut *v_t_5, v_t_4.clone());
        }
        crate::rt::put_v(&mut *v_port_6, adapters::lib_method("immutable.push", &[v_t_5.clone(), crate::lit!("self")], "")?);
        return Ok((p_updateStoreScope_updateStoreScope(&[], &[(match &t_storeBuild { Some(r) => r.f_store.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_storeBuild, "store")? }), crate::lit!("internals"), v_port_6.clone(), v_newValue.clone()])?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// scopeUpdaterInternals (packages/react/src/storeScopeUpdater/scopeUpdaterInternals.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterInternals.ts:9#scopeUpdaterInternals
pub fn p_scopeUpdaterInternals_scopeUpdaterInternals(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_3) = (match args.get(3).unwrap_or(&V::Undef) { V::Str(x) => Some(x.clone()), _ => None }) else { break 'typed; };
            return t_scopeUpdaterInternals_scopeUpdaterInternals(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), args.get(2).unwrap_or(&V::Undef), &a_3);
        }
    }
    let v_store = args.get(0).unwrap_or(&V::Undef);
    let v_storeKeys = args.get(1).unwrap_or(&V::Undef);
    let v_newValue = args.get(2).unwrap_or(&V::Undef);
    let v_op = args.get(3).unwrap_or(&V::Undef);
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_storeBuild = crate::rt::Lv::of((p_storeBuildScopeTree_storeBuildScopeTree(&[], &[(*v_storeKeys).clone(), crate::lit!("internals"), (*v_store).clone(), (if truthy(&(match v_op { V::Str(value) => V::Bool(value.as_ref() == "set"), _ => V::Bool(strict_eq(v_op, &crate::lit!("set"))) })) { proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_41, vec![], "") } else { V::Undef }), proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_42, vec![], "")])?));
    if (truthy(&member_lit(&*v_storeBuild, "incomplete")?)) {
        return Ok((*v_store).clone());
    } else {
        if (truthy(&member_lit(v_storeKeys, "size")?)) {
            crate::rt::put_v(&mut *v_t_5, (p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?));
        } else {
            if (kind_is(v_storeKeys, "list")) {
                crate::rt::put_v(&mut *v_t_4, (adapters::port("immutable.List", &[(*v_storeKeys).clone()], "List")?));
            } else {
                crate::rt::put_v(&mut *v_t_4, (*v_storeKeys).clone());
            }
            crate::rt::put_v(&mut *v_t_5, v_t_4.clone());
        }
        crate::rt::put_v(&mut *v_port_6, adapters::lib_method("immutable.push", &[v_t_5.clone(), crate::lit!("self")], "")?);
        return Ok((p_updateStoreScope_updateStoreScope(&[], &[member_lit(&*v_storeBuild, "store")?, crate::lit!("internals"), v_port_6.clone(), (*v_newValue).clone()])?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of scopeUpdaterInternals_scopeUpdaterInternals2 (&V, &V, &std::rc::Rc<str>, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_scopeUpdaterInternals_scopeUpdaterInternals2(bound: &[V], a_0: &V, a_1: &V, a_2: &std::rc::Rc<str>, a_3: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_scopeUpdaterInternals_scopeUpdaterInternals2(bound, a_0, a_1, a_2, a_3)); }
    let v_store: &V = a_0;
    let v_storeKeys: &V = a_1;
    let mut v_op = V::Str(a_2.clone());
    let v_updater: &V = a_3;
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut t_r_1: Option<std::rc::Rc<R_storeBuildScopeTreestoreBuildScopeTree_IncompleteStore>> = None;
    let mut g_r_1 = crate::rt::Lv::undef();
    let mut t_storeBuild: Option<std::rc::Rc<R_storeBuildScopeTreestoreBuildScopeTree_IncompleteStore>> = None;
    let mut g_storeBuild = crate::rt::Lv::undef();
    { let x = p_storeBuildScopeTree_storeBuildScopeTree(&[], &[v_storeKeys.clone(), crate::lit!("internals"), v_store.clone(), (if truthy(&(match &v_op { V::Str(value) => V::Bool(value.as_ref() == "set"), _ => V::Bool(strict_eq(&v_op, &crate::lit!("set"))) })) { proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43, vec![], "") } else { V::Undef }), proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_44, vec![], "")])?; match R_storeBuildScopeTreestoreBuildScopeTree_IncompleteStore::from_v(&x) { Some(r) => { t_r_1 = Some(r); } None => { t_r_1 = None; *g_r_1 = x; } } }
    t_storeBuild = t_r_1.clone(); *g_storeBuild = g_r_1.clone();
    if (truthy(&(match &t_storeBuild { Some(r) => r.f_incomplete.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_storeBuild, "incomplete")? }))) {
        return Ok(v_store.clone());
    } else {
        if (truthy(&member_lit(&v_storeKeys, "size")?)) {
            if (truthy(&member_lit(&v_storeKeys, "size")?)) {
                crate::rt::put_v(&mut *v_t_5, (p_UIStore_addNestKey(&[], &[crate::lit!("children"), v_storeKeys.clone()])?));
            } else {
                if (kind_is(&v_storeKeys, "list")) {
                    crate::rt::put_v(&mut *v_t_4, (adapters::port("immutable.List", &[v_storeKeys.clone()], "List")?));
                } else {
                    crate::rt::put_v(&mut *v_t_4, v_storeKeys.clone());
                }
                crate::rt::put_v(&mut *v_t_5, v_t_4.clone());
            }
            crate::rt::put_v(&mut *v_t_7, (p_UIStore_prependKey(&[], &[v_t_5.clone(), crate::lit!("internals")])?));
        } else {
            crate::rt::put_v(&mut *v_t_7, arr(vec![crate::lit!("internals")]));
        }
        return Ok((adapters::lib_method("immutable.updateIn", &[(match &t_storeBuild { Some(r) => r.f_store.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_storeBuild, "store")? }), v_t_7.clone(), v_updater.clone()], "storeBuild.store.updateIn")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// scopeUpdaterInternals2 (packages/react/src/storeScopeUpdater/scopeUpdaterInternals.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterInternals.ts:33#scopeUpdaterInternals2
pub fn p_scopeUpdaterInternals_scopeUpdaterInternals2(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = (match args.get(2).unwrap_or(&V::Undef) { V::Str(x) => Some(x.clone()), _ => None }) else { break 'typed; };
            let Some(a_3) = Some(args.get(3).unwrap_or(&V::Undef).clone()) else { break 'typed; };
            return t_scopeUpdaterInternals_scopeUpdaterInternals2(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), &a_2, &a_3);
        }
    }
    let v_store = args.get(0).unwrap_or(&V::Undef);
    let v_storeKeys = args.get(1).unwrap_or(&V::Undef);
    let v_op = args.get(2).unwrap_or(&V::Undef);
    let v_updater = args.get(3).unwrap_or(&V::Undef);
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_storeBuild = crate::rt::Lv::of((p_storeBuildScopeTree_storeBuildScopeTree(&[], &[(*v_storeKeys).clone(), crate::lit!("internals"), (*v_store).clone(), (if truthy(&(match v_op { V::Str(value) => V::Bool(value.as_ref() == "set"), _ => V::Bool(strict_eq(v_op, &crate::lit!("set"))) })) { proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43, vec![], "") } else { V::Undef }), proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_44, vec![], "")])?));
    if (truthy(&member_lit(&*v_storeBuild, "incomplete")?)) {
        return Ok((*v_store).clone());
    } else {
        if (truthy(&member_lit(v_storeKeys, "size")?)) {
            if (truthy(&member_lit(v_storeKeys, "size")?)) {
                crate::rt::put_v(&mut *v_t_5, (p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?));
            } else {
                if (kind_is(v_storeKeys, "list")) {
                    crate::rt::put_v(&mut *v_t_4, (adapters::port("immutable.List", &[(*v_storeKeys).clone()], "List")?));
                } else {
                    crate::rt::put_v(&mut *v_t_4, (*v_storeKeys).clone());
                }
                crate::rt::put_v(&mut *v_t_5, v_t_4.clone());
            }
            crate::rt::put_v(&mut *v_t_7, (p_UIStore_prependKey(&[], &[v_t_5.clone(), crate::lit!("internals")])?));
        } else {
            crate::rt::put_v(&mut *v_t_7, arr(vec![crate::lit!("internals")]));
        }
        return Ok((adapters::lib_method("immutable.updateIn", &[member_lit(&*v_storeBuild, "store")?, v_t_7.clone(), (*v_updater).clone()], "storeBuild.store.updateIn")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of scopeUpdaterValidity_scopeUpdaterValidity (&V, &V, &V, &std::rc::Rc<str>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_scopeUpdaterValidity_scopeUpdaterValidity(bound: &[V], a_0: &V, a_1: &V, a_2: &V, a_3: &std::rc::Rc<str>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_scopeUpdaterValidity_scopeUpdaterValidity(bound, a_0, a_1, a_2, a_3)); }
    let ao_typed_args = [a_0.clone(), a_1.clone(), a_2.clone(), V::Str(a_3.clone())];
    let args: &[V] = &ao_typed_args;
    let mut v_store = arg(args, 0);
    let v_storeKeys = args.get(1).unwrap_or(&V::Undef);
    let v_newValue = args.get(2).unwrap_or(&V::Undef);
    let v_op = args.get(3).unwrap_or(&V::Undef);
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_t_24 = crate::rt::Lv::undef();
    let mut v_t_23 = crate::rt::Lv::undef();
    let mut v_t_20 = crate::rt::Lv::undef();
    let mut v_t_21 = crate::rt::Lv::undef();
    let mut v_t_22 = crate::rt::Lv::undef();
    let mut v_valid = crate::rt::Lv::undef();
    let mut v_t_28 = crate::rt::Lv::undef();
    let mut v_t_27 = crate::rt::Lv::undef();
    let mut v_errors = crate::rt::Lv::undef();
    let mut v_t_32 = crate::rt::Lv::undef();
    let mut v_t_31 = crate::rt::Lv::undef();
    let mut v_port_33 = crate::rt::Lv::undef();
    let mut v_t_38 = crate::rt::Lv::undef();
    let mut v_t_37 = crate::rt::Lv::undef();
    let mut v_port_39 = crate::rt::Lv::undef();
    v_store = member_lit(&(p_storeBuildScopeTree_storeBuildScopeTree(&[], &[(*v_storeKeys).clone(), crate::lit!("validity"), v_store.clone(), (if (truthy(&(match v_op { V::Str(value) => V::Bool(value.as_ref() == "set"), _ => V::Bool(strict_eq(v_op, &crate::lit!("set"))) })) || truthy(&is_undefined(v_newValue))) { proc_value(p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_45, vec![], "") } else { V::Undef }), proc_value(p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_46, vec![], "")])?), "store")?;
    if (truthy(&(match v_op { V::Str(value) => V::Bool(value.as_ref() == "delete"), _ => V::Bool(strict_eq(v_op, &crate::lit!("delete"))) })) || truthy(&is_undefined(v_newValue))) {
        if (truthy(&member_lit(v_storeKeys, "size")?)) {
            crate::rt::put_v(&mut *v_t_5, (p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?));
        } else {
            if (kind_is(v_storeKeys, "list")) {
                crate::rt::put_v(&mut *v_t_4, (adapters::port("immutable.List", &[(*v_storeKeys).clone()], "List")?));
            } else {
                crate::rt::put_v(&mut *v_t_4, (*v_storeKeys).clone());
            }
            crate::rt::put_v(&mut *v_t_5, v_t_4.clone());
        }
        crate::rt::put_v(&mut *v_port_7, adapters::lib_method("immutable.push", &[(p_UIStore_prependKey(&[], &[v_t_5.clone(), crate::lit!("validity")])?), crate::lit!("valid")], "")?);
        v_store = (adapters::lib_method("immutable.deleteIn", &[v_store.clone(), v_port_7.clone()], "store.deleteIn")?);
        if (truthy(&member_lit(v_storeKeys, "size")?)) {
            crate::rt::put_v(&mut *v_t_12, (p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?));
        } else {
            if (kind_is(v_storeKeys, "list")) {
                crate::rt::put_v(&mut *v_t_11, (adapters::port("immutable.List", &[(*v_storeKeys).clone()], "List")?));
            } else {
                crate::rt::put_v(&mut *v_t_11, (*v_storeKeys).clone());
            }
            crate::rt::put_v(&mut *v_t_12, v_t_11.clone());
        }
        crate::rt::put_v(&mut *v_port_14, adapters::lib_method("immutable.push", &[(p_UIStore_prependKey(&[], &[v_t_12.clone(), crate::lit!("validity")])?), crate::lit!("errors")], "")?);
        v_store = (adapters::lib_method("immutable.deleteIn", &[v_store.clone(), v_port_14.clone()], "store.deleteIn")?);
    } else {
        if !(truthy(&member_lit(&v_store, "validity")?)) {
            crate::rt::put_v(&mut *v_port_16, adapters::port("immutable.Map", &[], "Map")?);
            v_store = (adapters::lib_method("immutable.set", &[v_store.clone(), crate::lit!("validity"), v_port_16.clone()], "store.set")?);
        }
        if (type_is(v_newValue, "boolean")) {
            crate::rt::put_v(&mut *v_t_24, (*v_newValue).clone());
        } else {
            if (truthy(&(adapters::is_map_of(&(*v_newValue))?))) {
                crate::rt::put_v(&mut *v_t_23, (adapters::im_get_slot(&(*v_newValue), crate::slot!("valid"), &crate::lit!("valid"), "newValue.get")?));
            } else {
                crate::rt::put_v(&mut *v_t_20, V::Bool(type_is(v_newValue, "object")));
                crate::rt::put_v(&mut *v_t_21, (if truthy(&*v_t_20) { (*v_newValue).clone() } else { v_t_20.clone() }));
                crate::rt::put_v(&mut *v_t_22, (if (truthy(&*v_t_21)) { V::Bool(type_is(&member_lit(v_newValue, "valid")?, "boolean")) } else { v_t_21.clone() }));
                crate::rt::put_v(&mut *v_t_23, (if (truthy(&*v_t_22)) { member_lit(v_newValue, "valid")? } else { v_t_22.clone() }));
            }
            crate::rt::put_v(&mut *v_t_24, v_t_23.clone());
        }
        crate::rt::put_v(&mut *v_valid, v_t_24.clone());
        if (truthy(&(adapters::is_map_of(&(*v_newValue))?))) {
            crate::rt::put_v(&mut *v_t_28, (adapters::im_get_slot(&(*v_newValue), crate::slot!("errors"), &crate::lit!("errors"), "newValue.get")?));
        } else {
            crate::rt::put_v(&mut *v_t_27, V::Bool(type_is(v_newValue, "object")));
            crate::rt::put_v(&mut *v_t_28, (if (truthy(&(if truthy(&*v_t_27) { (*v_newValue).clone() } else { v_t_27.clone() }))) { member_lit(v_newValue, "errors")? } else { V::Undef }));
        }
        crate::rt::put_v(&mut *v_errors, v_t_28.clone());
        if (truthy(&member_lit(v_storeKeys, "size")?)) {
            crate::rt::put_v(&mut *v_t_32, (p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?));
        } else {
            if (kind_is(v_storeKeys, "list")) {
                crate::rt::put_v(&mut *v_t_31, (adapters::port("immutable.List", &[(*v_storeKeys).clone()], "List")?));
            } else {
                crate::rt::put_v(&mut *v_t_31, (*v_storeKeys).clone());
            }
            crate::rt::put_v(&mut *v_t_32, v_t_31.clone());
        }
        crate::rt::put_v(&mut *v_port_33, adapters::lib_method("immutable.push", &[v_t_32.clone(), crate::lit!("valid")], "")?);
        v_store = (p_updateStoreScope_updateStoreScope(&[], &[v_store.clone(), crate::lit!("validity"), v_port_33.clone(), V::Bool(truthy(&*v_valid))])?);
        if (truthy(&member_lit(v_storeKeys, "size")?)) {
            crate::rt::put_v(&mut *v_t_38, (p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?));
        } else {
            if (kind_is(v_storeKeys, "list")) {
                crate::rt::put_v(&mut *v_t_37, (adapters::port("immutable.List", &[(*v_storeKeys).clone()], "List")?));
            } else {
                crate::rt::put_v(&mut *v_t_37, (*v_storeKeys).clone());
            }
            crate::rt::put_v(&mut *v_t_38, v_t_37.clone());
        }
        crate::rt::put_v(&mut *v_port_39, adapters::lib_method("immutable.push", &[v_t_38.clone(), crate::lit!("errors")], "")?);
        v_store = (p_updateStoreScope_updateStoreScope(&[], &[v_store.clone(), crate::lit!("validity"), v_port_39.clone(), (if (truthy(&*v_errors)) { v_errors.clone() } else { V::Null })])?);
    }
    return Ok(v_store.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// scopeUpdaterValidity (packages/react/src/storeScopeUpdater/scopeUpdaterValidity.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterValidity.ts:6#scopeUpdaterValidity
pub fn p_scopeUpdaterValidity_scopeUpdaterValidity(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let v_storeKeys = args.get(1).unwrap_or(&V::Undef);
    let v_newValue = args.get(2).unwrap_or(&V::Undef);
    let v_op = args.get(3).unwrap_or(&V::Undef);
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_t_24 = crate::rt::Lv::undef();
    let mut v_t_23 = crate::rt::Lv::undef();
    let mut v_t_20 = crate::rt::Lv::undef();
    let mut v_t_21 = crate::rt::Lv::undef();
    let mut v_t_22 = crate::rt::Lv::undef();
    let mut v_valid = crate::rt::Lv::undef();
    let mut v_t_28 = crate::rt::Lv::undef();
    let mut v_t_27 = crate::rt::Lv::undef();
    let mut v_errors = crate::rt::Lv::undef();
    let mut v_t_32 = crate::rt::Lv::undef();
    let mut v_t_31 = crate::rt::Lv::undef();
    let mut v_port_33 = crate::rt::Lv::undef();
    let mut v_t_38 = crate::rt::Lv::undef();
    let mut v_t_37 = crate::rt::Lv::undef();
    let mut v_port_39 = crate::rt::Lv::undef();
    v_store = member_lit(&(p_storeBuildScopeTree_storeBuildScopeTree(&[], &[(*v_storeKeys).clone(), crate::lit!("validity"), v_store.clone(), (if (truthy(&(match v_op { V::Str(value) => V::Bool(value.as_ref() == "set"), _ => V::Bool(strict_eq(v_op, &crate::lit!("set"))) })) || truthy(&is_undefined(v_newValue))) { proc_value(p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_45, vec![], "") } else { V::Undef }), proc_value(p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_46, vec![], "")])?), "store")?;
    if (truthy(&(match v_op { V::Str(value) => V::Bool(value.as_ref() == "delete"), _ => V::Bool(strict_eq(v_op, &crate::lit!("delete"))) })) || truthy(&is_undefined(v_newValue))) {
        if (truthy(&member_lit(v_storeKeys, "size")?)) {
            crate::rt::put_v(&mut *v_t_5, (p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?));
        } else {
            if (kind_is(v_storeKeys, "list")) {
                crate::rt::put_v(&mut *v_t_4, (adapters::port("immutable.List", &[(*v_storeKeys).clone()], "List")?));
            } else {
                crate::rt::put_v(&mut *v_t_4, (*v_storeKeys).clone());
            }
            crate::rt::put_v(&mut *v_t_5, v_t_4.clone());
        }
        crate::rt::put_v(&mut *v_port_7, adapters::lib_method("immutable.push", &[(p_UIStore_prependKey(&[], &[v_t_5.clone(), crate::lit!("validity")])?), crate::lit!("valid")], "")?);
        v_store = (adapters::lib_method("immutable.deleteIn", &[v_store.clone(), v_port_7.clone()], "store.deleteIn")?);
        if (truthy(&member_lit(v_storeKeys, "size")?)) {
            crate::rt::put_v(&mut *v_t_12, (p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?));
        } else {
            if (kind_is(v_storeKeys, "list")) {
                crate::rt::put_v(&mut *v_t_11, (adapters::port("immutable.List", &[(*v_storeKeys).clone()], "List")?));
            } else {
                crate::rt::put_v(&mut *v_t_11, (*v_storeKeys).clone());
            }
            crate::rt::put_v(&mut *v_t_12, v_t_11.clone());
        }
        crate::rt::put_v(&mut *v_port_14, adapters::lib_method("immutable.push", &[(p_UIStore_prependKey(&[], &[v_t_12.clone(), crate::lit!("validity")])?), crate::lit!("errors")], "")?);
        v_store = (adapters::lib_method("immutable.deleteIn", &[v_store.clone(), v_port_14.clone()], "store.deleteIn")?);
    } else {
        if !(truthy(&member_lit(&v_store, "validity")?)) {
            crate::rt::put_v(&mut *v_port_16, adapters::port("immutable.Map", &[], "Map")?);
            v_store = (adapters::lib_method("immutable.set", &[v_store.clone(), crate::lit!("validity"), v_port_16.clone()], "store.set")?);
        }
        if (type_is(v_newValue, "boolean")) {
            crate::rt::put_v(&mut *v_t_24, (*v_newValue).clone());
        } else {
            if (truthy(&(adapters::is_map_of(&(*v_newValue))?))) {
                crate::rt::put_v(&mut *v_t_23, (adapters::im_get_slot(&(*v_newValue), crate::slot!("valid"), &crate::lit!("valid"), "newValue.get")?));
            } else {
                crate::rt::put_v(&mut *v_t_20, V::Bool(type_is(v_newValue, "object")));
                crate::rt::put_v(&mut *v_t_21, (if truthy(&*v_t_20) { (*v_newValue).clone() } else { v_t_20.clone() }));
                crate::rt::put_v(&mut *v_t_22, (if (truthy(&*v_t_21)) { V::Bool(type_is(&member_lit(v_newValue, "valid")?, "boolean")) } else { v_t_21.clone() }));
                crate::rt::put_v(&mut *v_t_23, (if (truthy(&*v_t_22)) { member_lit(v_newValue, "valid")? } else { v_t_22.clone() }));
            }
            crate::rt::put_v(&mut *v_t_24, v_t_23.clone());
        }
        crate::rt::put_v(&mut *v_valid, v_t_24.clone());
        if (truthy(&(adapters::is_map_of(&(*v_newValue))?))) {
            crate::rt::put_v(&mut *v_t_28, (adapters::im_get_slot(&(*v_newValue), crate::slot!("errors"), &crate::lit!("errors"), "newValue.get")?));
        } else {
            crate::rt::put_v(&mut *v_t_27, V::Bool(type_is(v_newValue, "object")));
            crate::rt::put_v(&mut *v_t_28, (if (truthy(&(if truthy(&*v_t_27) { (*v_newValue).clone() } else { v_t_27.clone() }))) { member_lit(v_newValue, "errors")? } else { V::Undef }));
        }
        crate::rt::put_v(&mut *v_errors, v_t_28.clone());
        if (truthy(&member_lit(v_storeKeys, "size")?)) {
            crate::rt::put_v(&mut *v_t_32, (p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?));
        } else {
            if (kind_is(v_storeKeys, "list")) {
                crate::rt::put_v(&mut *v_t_31, (adapters::port("immutable.List", &[(*v_storeKeys).clone()], "List")?));
            } else {
                crate::rt::put_v(&mut *v_t_31, (*v_storeKeys).clone());
            }
            crate::rt::put_v(&mut *v_t_32, v_t_31.clone());
        }
        crate::rt::put_v(&mut *v_port_33, adapters::lib_method("immutable.push", &[v_t_32.clone(), crate::lit!("valid")], "")?);
        v_store = (p_updateStoreScope_updateStoreScope(&[], &[v_store.clone(), crate::lit!("validity"), v_port_33.clone(), V::Bool(truthy(&*v_valid))])?);
        if (truthy(&member_lit(v_storeKeys, "size")?)) {
            crate::rt::put_v(&mut *v_t_38, (p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?));
        } else {
            if (kind_is(v_storeKeys, "list")) {
                crate::rt::put_v(&mut *v_t_37, (adapters::port("immutable.List", &[(*v_storeKeys).clone()], "List")?));
            } else {
                crate::rt::put_v(&mut *v_t_37, (*v_storeKeys).clone());
            }
            crate::rt::put_v(&mut *v_t_38, v_t_37.clone());
        }
        crate::rt::put_v(&mut *v_port_39, adapters::lib_method("immutable.push", &[v_t_38.clone(), crate::lit!("errors")], "")?);
        v_store = (p_updateStoreScope_updateStoreScope(&[], &[v_store.clone(), crate::lit!("validity"), v_port_39.clone(), (if (truthy(&*v_errors)) { v_errors.clone() } else { V::Null })])?);
    }
    return Ok(v_store.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of scopeUpdaterValues_scopeUpdaterValues (&V, &V, &V, &std::rc::Rc<str>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_scopeUpdaterValues_scopeUpdaterValues(bound: &[V], a_0: &V, a_1: &V, a_2: &V, a_3: &std::rc::Rc<str>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_scopeUpdaterValues_scopeUpdaterValues(bound, a_0, a_1, a_2, a_3)); }
    let mut v_store = a_0.clone();
    let v_storeKeys: &V = a_1;
    let v_newValue: &V = a_2;
    let mut v_op = V::Str(a_3.clone());
    let mut v_r_3 = crate::rt::Lv::undef();
    let mut v_parentStore = crate::rt::Lv::undef();
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_r_11 = crate::rt::Lv::undef();
    let mut t_r_1: Option<std::rc::Rc<R_storeBuildScopeTreestoreBuildScopeTree_IncompleteStore>> = None;
    let mut g_r_1 = crate::rt::Lv::undef();
    let mut t_storeBuild: Option<std::rc::Rc<R_storeBuildScopeTreestoreBuildScopeTree_IncompleteStore>> = None;
    let mut g_storeBuild = crate::rt::Lv::undef();
    { let x = p_storeBuildScopeTree_storeBuildScopeTree(&[], &[v_storeKeys.clone(), crate::lit!("values"), v_store.clone(), (if truthy(&(match &v_op { V::Str(value) => V::Bool(value.as_ref() == "set"), _ => V::Bool(strict_eq(&v_op, &crate::lit!("set"))) })) { proc_value(p_scopeUpdaterValues_scopeUpdaterValues_lambda_47, vec![], "") } else { V::Undef }), V::Undef])?; match R_storeBuildScopeTreestoreBuildScopeTree_IncompleteStore::from_v(&x) { Some(r) => { t_r_1 = Some(r); } None => { t_r_1 = None; *g_r_1 = x; } } }
    t_storeBuild = t_r_1.clone(); *g_storeBuild = g_r_1.clone();
    if (match &v_op { V::Str(value) => value.as_ref() == "delete", _ => (strict_eq(&v_op, &crate::lit!("delete"))) }) {
        if (truthy(&(match &t_storeBuild { Some(r) => r.f_incomplete.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_storeBuild, "incomplete")? }))) {
            return Ok(v_store.clone());
        } else {
            crate::rt::put_v(&mut v_store, (match &t_storeBuild { Some(r) => r.f_store.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_storeBuild, "store")? }));
            if (truthy(&member_lit(&v_storeKeys, "size")?)) {
                crate::rt::put_v(&mut *v_r_3, p_UIStore_prependKey(&[], &[(adapters::lib_method("immutable.slice", &[v_storeKeys.clone(), n(0.0_f64), n(-1.0_f64)], "storeKeys.slice")?), crate::lit!("values")])?);
                crate::rt::put_v(&mut *v_parentStore, (adapters::lib_method("immutable.getIn", &[v_store.clone(), v_r_3.clone()], "store.getIn")?));
                if (truthy(&(adapters::is_list_of(&*v_parentStore)?))) {
                    crate::rt::put_v(&mut *v_r_6, p_UIStore_prependKey(&[], &[v_storeKeys.clone(), crate::lit!("values")])?);
                    v_store = (adapters::lib_method("immutable.setIn", &[v_store.clone(), v_r_6.clone(), V::Null], "store.setIn")?);
                } else {
                    crate::rt::put_v(&mut *v_t_10, (adapters::is_map_of(&*v_parentStore)?));
                    if !(truthy(&*v_t_10)) {
                        crate::rt::put_v(&mut *v_t_10, (adapters::is_record_of(&*v_parentStore)?));
                    }
                    if (truthy(&*v_t_10)) {
                        crate::rt::put_v(&mut *v_r_11, p_UIStore_prependKey(&[], &[v_storeKeys.clone(), crate::lit!("values")])?);
                        v_store = (adapters::lib_method("immutable.deleteIn", &[v_store.clone(), v_r_11.clone()], "store.deleteIn")?);
                    }
                }
            } else {
                v_store = (adapters::lib_method("immutable.deleteIn", &[v_store.clone(), arr(vec![crate::lit!("values")])], "store.deleteIn")?);
            }
            return Ok(v_store.clone());
        }
    } else {
        return Ok((p_updateStoreScope_updateStoreScope(&[], &[(match &t_storeBuild { Some(r) => r.f_store.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_storeBuild, "store")? }), crate::lit!("values"), v_storeKeys.clone(), v_newValue.clone()])?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// scopeUpdaterValues (packages/react/src/storeScopeUpdater/scopeUpdaterValues.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterValues.ts:8#scopeUpdaterValues
pub fn p_scopeUpdaterValues_scopeUpdaterValues(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_3) = (match args.get(3).unwrap_or(&V::Undef) { V::Str(x) => Some(x.clone()), _ => None }) else { break 'typed; };
            return t_scopeUpdaterValues_scopeUpdaterValues(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), args.get(2).unwrap_or(&V::Undef), &a_3);
        }
    }
    let mut v_store = arg(args, 0);
    let v_storeKeys = args.get(1).unwrap_or(&V::Undef);
    let v_newValue = args.get(2).unwrap_or(&V::Undef);
    let v_op = args.get(3).unwrap_or(&V::Undef);
    let mut v_r_3 = crate::rt::Lv::undef();
    let mut v_parentStore = crate::rt::Lv::undef();
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_r_11 = crate::rt::Lv::undef();
    let mut v_storeBuild = crate::rt::Lv::of((p_storeBuildScopeTree_storeBuildScopeTree(&[], &[(*v_storeKeys).clone(), crate::lit!("values"), v_store.clone(), (if truthy(&(match v_op { V::Str(value) => V::Bool(value.as_ref() == "set"), _ => V::Bool(strict_eq(v_op, &crate::lit!("set"))) })) { proc_value(p_scopeUpdaterValues_scopeUpdaterValues_lambda_47, vec![], "") } else { V::Undef }), V::Undef])?));
    if (match v_op { V::Str(value) => value.as_ref() == "delete", _ => (strict_eq(v_op, &crate::lit!("delete"))) }) {
        if (truthy(&member_lit(&*v_storeBuild, "incomplete")?)) {
            return Ok(v_store.clone());
        } else {
            crate::rt::put_v(&mut v_store, member_lit(&*v_storeBuild, "store")?);
            if (truthy(&member_lit(v_storeKeys, "size")?)) {
                crate::rt::put_v(&mut *v_r_3, p_UIStore_prependKey(&[], &[(adapters::lib_method("immutable.slice", &[(*v_storeKeys).clone(), n(0.0_f64), n(-1.0_f64)], "storeKeys.slice")?), crate::lit!("values")])?);
                crate::rt::put_v(&mut *v_parentStore, (adapters::lib_method("immutable.getIn", &[v_store.clone(), v_r_3.clone()], "store.getIn")?));
                if (truthy(&(adapters::is_list_of(&*v_parentStore)?))) {
                    crate::rt::put_v(&mut *v_r_6, p_UIStore_prependKey(&[], &[(*v_storeKeys).clone(), crate::lit!("values")])?);
                    v_store = (adapters::lib_method("immutable.setIn", &[v_store.clone(), v_r_6.clone(), V::Null], "store.setIn")?);
                } else {
                    crate::rt::put_v(&mut *v_t_10, (adapters::is_map_of(&*v_parentStore)?));
                    if !(truthy(&*v_t_10)) {
                        crate::rt::put_v(&mut *v_t_10, (adapters::is_record_of(&*v_parentStore)?));
                    }
                    if (truthy(&*v_t_10)) {
                        crate::rt::put_v(&mut *v_r_11, p_UIStore_prependKey(&[], &[(*v_storeKeys).clone(), crate::lit!("values")])?);
                        v_store = (adapters::lib_method("immutable.deleteIn", &[v_store.clone(), v_r_11.clone()], "store.deleteIn")?);
                    }
                }
            } else {
                v_store = (adapters::lib_method("immutable.deleteIn", &[v_store.clone(), arr(vec![crate::lit!("values")])], "store.deleteIn")?);
            }
            return Ok(v_store.clone());
        }
    } else {
        return Ok((p_updateStoreScope_updateStoreScope(&[], &[member_lit(&*v_storeBuild, "store")?, crate::lit!("values"), (*v_storeKeys).clone(), (*v_newValue).clone()])?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of updateStoreScope_updateStoreScope (&V, &std::rc::Rc<str>, &V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_updateStoreScope_updateStoreScope(bound: &[V], a_0: &V, a_1: &std::rc::Rc<str>, a_2: &V, a_3: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_updateStoreScope_updateStoreScope(bound, a_0, a_1, a_2, a_3)); }
    let ao_typed_args = [a_0.clone(), V::Str(a_1.clone()), a_2.clone(), a_3.clone()];
    let args: &[V] = &ao_typed_args;
    let v_store = args.get(0).unwrap_or(&V::Undef);
    let v_scope = args.get(1).unwrap_or(&V::Undef);
    let v_storeKeys = args.get(2).unwrap_or(&V::Undef);
    let v_newValue = args.get(3).unwrap_or(&V::Undef);
    let mut v_t_3 = crate::rt::Lv::undef();
    if (truthy(&member_lit(v_storeKeys, "size")?)) {
        crate::rt::put_v(&mut *v_t_3, (p_UIStore_prependKey(&[], &[(*v_storeKeys).clone(), (*v_scope).clone()])?));
    } else {
        crate::rt::put_v(&mut *v_t_3, arr(vec![(*v_scope).clone()]));
    }
    return Ok((method_call(v_store, &crate::lit!("setIn"), &[v_t_3.clone(), (*v_newValue).clone()], false, false, "store.setIn")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// updateStoreScope (packages/react/src/storeScopeUpdater/updateStoreScope.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/updateStoreScope.ts:3#updateStoreScope
pub fn p_updateStoreScope_updateStoreScope(bound: &[V], args: &[V]) -> R {
    let v_store = args.get(0).unwrap_or(&V::Undef);
    let v_scope = args.get(1).unwrap_or(&V::Undef);
    let v_storeKeys = args.get(2).unwrap_or(&V::Undef);
    let v_newValue = args.get(3).unwrap_or(&V::Undef);
    let mut v_t_3 = crate::rt::Lv::undef();
    if (truthy(&member_lit(v_storeKeys, "size")?)) {
        crate::rt::put_v(&mut *v_t_3, (p_UIStore_prependKey(&[], &[(*v_storeKeys).clone(), (*v_scope).clone()])?));
    } else {
        crate::rt::put_v(&mut *v_t_3, arr(vec![(*v_scope).clone()]));
    }
    return Ok((method_call(v_store, &crate::lit!("setIn"), &[v_t_3.clone(), (*v_newValue).clone()], false, false, "store.setIn")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createActionsReducer (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:275#createActionsReducer
pub fn p_storeUpdater_createActionsReducer(bound: &[V], args: &[V]) -> R {
    let v_handlersMap = args.get(0).unwrap_or(&V::Undef);
    return Ok(proc_value(p_storeUpdater_createActionsReducer_lambda_48, vec![(*v_handlersMap).clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater (made once)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:313#storeUpdater (made once)
pub fn p_storeUpdater_storeUpdater_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("storeUpdater_storeUpdater_value"))?) {
        return Ok(property(&v_app, &crate::lit!("storeUpdater_storeUpdater_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_2, p_storeUpdater_createActionsReducer(&[], &[(p_storeUpdater_storeActionHandlersMap_value(&[], &[])?)])?);
        let _ = put(&v_app, &crate::lit!("storeUpdater_storeUpdater_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("storeUpdater_storeUpdater_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Translate_Translate (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Translate_Translate(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Translate_Translate(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_t_14 = crate::rt::Lv::undef();
    let mut v_t_15 = crate::rt::Lv::undef();
    let mut v_t_19 = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_t_17 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("t"), &V::Null)?);
    let mut v_customT = crate::rt::Lv::of((member_lit(v_arg_0, "t")?));
    let mut v_text = crate::rt::Lv::of((member_lit(v_arg_0, "text")?));
    let mut v_context = crate::rt::Lv::of((member_lit(v_arg_0, "context")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_Fallback = crate::rt::Lv::of((member_lit(v_arg_0, "fallback")?));
    let mut v_r_7 = crate::rt::Lv::of(p_UIMeta_useUIMeta(&[], &[])?);
    let mut v_check_8 = crate::rt::Lv::of(destructure(&*v_r_7, &crate::lit!("t"), &V::Null)?);
    let mut v_t = crate::rt::Lv::of((member_lit(&*v_r_7, "t")?));
    if (truthy(&*v_customT)) {
        crate::rt::put_v(&mut *v_t_12, (call_text(&*v_customT, &[v_text.clone(), v_context.clone(), v_schema.clone()], "customT")?));
    } else {
        crate::rt::put_v(&mut *v_t_12, (call_text(&*v_t, &[v_text.clone(), v_context.clone(), v_schema.clone()], "t")?));
    }
    let mut v_Translated = crate::rt::Lv::of(v_t_12.clone());
    if truthy(&{ let t = { let t = not(&V::Bool(truthy(&*v_Translated))); if truthy(&t) { V::Bool(!strict_eq(&*v_Translated, &n(0.0_f64))) } else { t } }; if truthy(&t) { V::Bool(!strict_eq(&*v_Translated, &crate::lit!("0"))) } else { t } }) {
        if (truthy(&not(&is_undefined(&*v_Fallback))) && (!strict_eq(&*v_Fallback, &crate::lit!("")))) {
            if (type_is(&*v_Fallback, "function")) {
                crate::rt::put_v(&mut *v_t_14, (adapters::port("framework.element", &[v_Fallback.clone(), V::Null], "")?));
            } else {
                crate::rt::put_v(&mut *v_t_14, v_Fallback.clone());
            }
            crate::rt::put_v(&mut *v_t_15, v_t_14.clone());
        } else {
            crate::rt::put_v(&mut *v_t_15, v_text.clone());
        }
        crate::rt::put_v(&mut *v_t_19, v_t_15.clone());
    } else {
        if truthy(&{ let t = { let t = V::Bool(type_is(&*v_Translated, "string")); if truthy(&t) { t } else { V::Bool(type_is(&*v_Translated, "number")) } }; if truthy(&t) { t } else { V::Bool(type_is(&*v_Translated, "object")) } }) {
            crate::rt::put_v(&mut *v_t_18, v_Translated.clone());
        } else {
            if (type_is(&*v_Translated, "function")) {
                crate::rt::put_v(&mut *v_t_17, (adapters::port("framework.element", &[v_Translated.clone(), V::Null], "")?));
            } else {
                crate::rt::put_v(&mut *v_t_17, v_text.clone());
            }
            crate::rt::put_v(&mut *v_t_18, v_t_17.clone());
        }
        crate::rt::put_v(&mut *v_t_19, v_t_18.clone());
    }
    return Ok(v_t_19.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// Translate (packages/react/src/Translate/Translate.tsx)
/// @origin @ui-schema/react@0.0.0/Translate/Translate.tsx:21#Translate
pub fn p_Translate_Translate(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_Translate_Translate(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_t_14 = crate::rt::Lv::undef();
    let mut v_t_15 = crate::rt::Lv::undef();
    let mut v_t_19 = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_t_17 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("t"), &V::Null)?);
    let mut v_customT = crate::rt::Lv::of((member_lit(v_arg_0, "t")?));
    let mut v_text = crate::rt::Lv::of((member_lit(v_arg_0, "text")?));
    let mut v_context = crate::rt::Lv::of((member_lit(v_arg_0, "context")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_Fallback = crate::rt::Lv::of((member_lit(v_arg_0, "fallback")?));
    let mut v_r_7 = crate::rt::Lv::of(p_UIMeta_useUIMeta(&[], &[])?);
    let mut v_check_8 = crate::rt::Lv::of(destructure(&*v_r_7, &crate::lit!("t"), &V::Null)?);
    let mut v_t = crate::rt::Lv::of((member_lit(&*v_r_7, "t")?));
    if (truthy(&*v_customT)) {
        crate::rt::put_v(&mut *v_t_12, (call_text(&*v_customT, &[v_text.clone(), v_context.clone(), v_schema.clone()], "customT")?));
    } else {
        crate::rt::put_v(&mut *v_t_12, (call_text(&*v_t, &[v_text.clone(), v_context.clone(), v_schema.clone()], "t")?));
    }
    let mut v_Translated = crate::rt::Lv::of(v_t_12.clone());
    if truthy(&{ let t = { let t = not(&V::Bool(truthy(&*v_Translated))); if truthy(&t) { V::Bool(!strict_eq(&*v_Translated, &n(0.0_f64))) } else { t } }; if truthy(&t) { V::Bool(!strict_eq(&*v_Translated, &crate::lit!("0"))) } else { t } }) {
        if (truthy(&not(&is_undefined(&*v_Fallback))) && (!strict_eq(&*v_Fallback, &crate::lit!("")))) {
            if (type_is(&*v_Fallback, "function")) {
                crate::rt::put_v(&mut *v_t_14, (adapters::port("framework.element", &[v_Fallback.clone(), V::Null], "")?));
            } else {
                crate::rt::put_v(&mut *v_t_14, v_Fallback.clone());
            }
            crate::rt::put_v(&mut *v_t_15, v_t_14.clone());
        } else {
            crate::rt::put_v(&mut *v_t_15, v_text.clone());
        }
        crate::rt::put_v(&mut *v_t_19, v_t_15.clone());
    } else {
        if truthy(&{ let t = { let t = V::Bool(type_is(&*v_Translated, "string")); if truthy(&t) { t } else { V::Bool(type_is(&*v_Translated, "number")) } }; if truthy(&t) { t } else { V::Bool(type_is(&*v_Translated, "object")) } }) {
            crate::rt::put_v(&mut *v_t_18, v_Translated.clone());
        } else {
            if (type_is(&*v_Translated, "function")) {
                crate::rt::put_v(&mut *v_t_17, (adapters::port("framework.element", &[v_Translated.clone(), V::Null], "")?));
            } else {
                crate::rt::put_v(&mut *v_t_17, v_text.clone());
            }
            crate::rt::put_v(&mut *v_t_18, v_t_17.clone());
        }
        crate::rt::put_v(&mut *v_t_19, v_t_18.clone());
    }
    return Ok(v_t_19.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of TranslateTitle_TranslateTitle (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_TranslateTitle_TranslateTitle(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_TranslateTitle_TranslateTitle(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_t_16 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_ownKey = crate::rt::Lv::of((adapters::lib_method("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?));
    let mut v_port_5 = crate::rt::Lv::of(adapters::im_get_slot(&*v_schema, crate::slot!("t"), &crate::lit!("t"), "schema.get")?);
    let mut v_t_10 = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("title"), &crate::lit!("title"), "schema.get")?));
    if !(truthy(&*v_t_10)) {
        crate::rt::put_v(&mut *v_t_10, (adapters::lib_method("immutable.join", &[(adapters::lib_method("immutable.push", &[(adapters::lib_method("immutable.insert", &[v_storeKeys.clone(), n(0.0_f64), crate::lit!("widget")], "storeKeys.insert")?), crate::lit!("title")], "")?), crate::lit!(".")], "")?));
    }
    let mut v_port_12 = crate::rt::Lv::of(adapters::port("immutable.Map", &[obj_lit(vec![("relative", (adapters::port("immutable.List", &[arr(vec![crate::lit!("title")])], "List")?))])], "Map")?);
    let mut v_t_17 = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("title"), &crate::lit!("title"), "schema.get")?));
    if !(truthy(&*v_t_17)) {
        if matches!(*v_ownKey, V::Undef) {
            crate::rt::put_v(&mut *v_t_16, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_port_14, adapters::im_get_slot(&*v_schema, crate::slot!("tt"), &crate::lit!("tt"), "schema.get")?);
            crate::rt::put_v(&mut *v_t_16, (p_beautify_beautifyKey(&[], &[v_ownKey.clone(), v_port_14.clone()])?));
        }
        crate::rt::put_v(&mut *v_t_17, v_t_16.clone());
    }
    return Ok((adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Translate_Translate, vec![], "Translate"), 2209869151, t_Translate_Translate as usize), p_Translate_Translate as ProcFn), &[("schema", v_port_5.clone()), ("text", v_t_10.clone()), ("context", v_port_12.clone()), ("fallback", v_t_17.clone())], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// TranslateTitle (packages/react/src/TranslateTitle/TranslateTitle.tsx)
/// @origin @ui-schema/react@0.0.0/TranslateTitle/TranslateTitle.tsx:16#TranslateTitle
pub fn p_TranslateTitle_TranslateTitle(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_TranslateTitle_TranslateTitle(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_16 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_ownKey = crate::rt::Lv::of((adapters::lib_method("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?));
    let mut v_port_5 = crate::rt::Lv::of(adapters::im_get_slot(&*v_schema, crate::slot!("t"), &crate::lit!("t"), "schema.get")?);
    let mut v_t_10 = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("title"), &crate::lit!("title"), "schema.get")?));
    if !(truthy(&*v_t_10)) {
        crate::rt::put_v(&mut *v_t_10, (adapters::lib_method("immutable.join", &[(adapters::lib_method("immutable.push", &[(adapters::lib_method("immutable.insert", &[v_storeKeys.clone(), n(0.0_f64), crate::lit!("widget")], "storeKeys.insert")?), crate::lit!("title")], "")?), crate::lit!(".")], "")?));
    }
    let mut v_port_12 = crate::rt::Lv::of(adapters::port("immutable.Map", &[obj_lit(vec![("relative", (adapters::port("immutable.List", &[arr(vec![crate::lit!("title")])], "List")?))])], "Map")?);
    let mut v_t_17 = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("title"), &crate::lit!("title"), "schema.get")?));
    if !(truthy(&*v_t_17)) {
        if matches!(*v_ownKey, V::Undef) {
            crate::rt::put_v(&mut *v_t_16, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_port_14, adapters::im_get_slot(&*v_schema, crate::slot!("tt"), &crate::lit!("tt"), "schema.get")?);
            crate::rt::put_v(&mut *v_t_16, (p_beautify_beautifyKey(&[], &[v_ownKey.clone(), v_port_14.clone()])?));
        }
        crate::rt::put_v(&mut *v_t_17, v_t_16.clone());
    }
    return Ok((adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Translate_Translate, vec![], "Translate"), 2209869151, t_Translate_Translate as usize), p_Translate_Translate as ProcFn), &[("schema", v_port_5.clone()), ("text", v_t_10.clone()), ("context", v_port_12.clone()), ("fallback", v_t_17.clone())], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIApi_useProgress () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIApi_useProgress(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIApi_useProgress(bound)); }
    return Ok((adapters::state_cell(&[V::Bool(false)]) /* state.cell */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useProgress (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:32#useProgress
pub fn p_UIApi_useProgress(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIApi_useProgress(bound);
        }
    }
    return Ok((adapters::state_cell(&[V::Bool(false)]) /* state.cell */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIApiContext (made once)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:57#UIApiContext (made once)
pub fn p_UIApi_UIApiContext_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIApi_UIApiContext_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIApi_UIApiContext_value"))?);
    } else {
        crate::rt::put_v(&mut *v_port_1, adapters::context_new(&[obj(vec![])]) /* state.context */?);
        let _ = put(&v_app, &crate::lit!("UIApi_UIApiContext_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIApi_UIApiContext_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIApi_useUIApi () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIApi_useUIApi(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIApi_useUIApi(bound)); }
    return Ok((adapters::context_read(&[(p_UIApi_UIApiContext_value(&[], &[])?)]) /* state.read */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useUIApi (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:62#useUIApi
pub fn p_UIApi_useUIApi(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIApi_useUIApi(bound);
        }
    }
    return Ok((adapters::context_read(&[(p_UIApi_UIApiContext_value(&[], &[])?)]) /* state.read */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaLocalCachePath (made once)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:67#schemaLocalCachePath (made once)
pub fn p_UIApi_schemaLocalCachePath_value(bound: &[V], args: &[V]) -> R {
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIApi_schemaLocalCachePath_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIApi_schemaLocalCachePath_value"))?);
    } else {
        crate::rt::put_v(&mut *v_t_3, is_undefined(&(adapters::port("js.global.window", &[], "")?)));
        if truthy(&not(&*v_t_3)) {
            crate::rt::put_v(&mut *v_t_3, is_undefined(&member_lit(&(adapters::port("js.global.window", &[], "")?), "location")?));
        }
        if (truthy(&*v_t_3)) {
            crate::rt::put_v(&mut *v_t_5, n(0.0_f64));
        } else {
            crate::rt::put_v(&mut *v_t_5, member_lit(&member_lit(&(adapters::port("js.global.window", &[], "")?), "location")?, "port")?);
        }
        let _ = put(&v_app, &crate::lit!("UIApi_schemaLocalCachePath_value"), add(&crate::lit!("uischema-cache"), &*v_t_5)?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIApi_schemaLocalCachePath_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isLoaded (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:119#isLoaded
pub fn p_UIApi_isLoaded(bound: &[V], args: &[V]) -> R {
    let v_schemas = args.get(0).unwrap_or(&V::Undef);
    let v_ref = args.get(1).unwrap_or(&V::Undef);
    let v_version = args.get(2).unwrap_or(&V::Undef);
    let mut v_t_14 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_opt_5 = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_opt_8 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_opt_11 = crate::rt::Lv::undef();
    if !(truthy(v_ref)) {
        crate::rt::put_v(&mut *v_t_14, V::Bool(false));
    } else {
        crate::rt::put_v(&mut *v_t_3, (*v_ref).clone());
        if (truthy(&*v_t_3)) {
            if ((strict_eq(v_schemas, &V::Null)) || truthy(&is_undefined(v_schemas))) {
                crate::rt::put_v(&mut *v_opt_2, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_opt_2, (adapters::im_get(&(*v_schemas), &(*v_ref), "schemas?.get")?));
            }
            crate::rt::put_v(&mut *v_t_3, v_opt_2.clone());
        }
        crate::rt::put_v(&mut *v_t_13, v_t_3.clone());
        if (truthy(&*v_t_13)) {
            crate::rt::put_v(&mut *v_t_6, (*v_version).clone());
            if (truthy(&*v_t_6)) {
                if ((strict_eq(v_schemas, &V::Null)) || truthy(&is_undefined(v_schemas))) {
                    crate::rt::put_v(&mut *v_opt_5, V::Undef);
                } else {
                    crate::rt::put_v(&mut *v_opt_5, (adapters::lib_method("immutable.getIn", &[(*v_schemas).clone(), arr(vec![(*v_ref).clone(), crate::lit!("version")])], "schemas?.getIn")?));
                }
                crate::rt::put_v(&mut *v_t_6, V::Bool(strict_eq(&*v_opt_5, v_version)));
            }
            crate::rt::put_v(&mut *v_t_9, v_t_6.clone());
            if !(truthy(&*v_t_9)) {
                if ((strict_eq(v_schemas, &V::Null)) || truthy(&is_undefined(v_schemas))) {
                    crate::rt::put_v(&mut *v_opt_8, V::Undef);
                } else {
                    crate::rt::put_v(&mut *v_opt_8, (adapters::lib_method("immutable.getIn", &[(*v_schemas).clone(), arr(vec![(*v_ref).clone(), crate::lit!("version")])], "schemas?.getIn")?));
                }
                crate::rt::put_v(&mut *v_t_9, V::Bool(strict_eq(&*v_opt_8, &crate::lit!("*"))));
            }
            crate::rt::put_v(&mut *v_t_12, v_t_9.clone());
            if !(truthy(&*v_t_12)) {
                if ((strict_eq(v_schemas, &V::Null)) || truthy(&is_undefined(v_schemas))) {
                    crate::rt::put_v(&mut *v_opt_11, V::Undef);
                } else {
                    crate::rt::put_v(&mut *v_opt_11, (adapters::lib_method("immutable.getIn", &[(*v_schemas).clone(), arr(vec![(*v_ref).clone(), crate::lit!("version")])], "schemas?.getIn")?));
                }
                crate::rt::put_v(&mut *v_t_12, not(&V::Bool(truthy(&*v_opt_11))));
            }
            crate::rt::put_v(&mut *v_t_13, v_t_12.clone());
        }
        crate::rt::put_v(&mut *v_t_14, v_t_13.clone());
    }
    return Ok(V::Bool(truthy(&*v_t_14)));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIApi_UIApiProvider (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIApi_UIApiProvider(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIApi_UIApiProvider(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("loadSchema"), &V::Null)?);
    let mut v_loadSchema = crate::rt::Lv::of((member_lit(v_arg_0, "loadSchema")?));
    let mut v_noCache = crate::rt::Lv::of((member_lit(v_arg_0, "noCache")?));
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_port_6 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::reducer_cell(&[declared_value(crate::rt::with_typed(proc_value(p_UIApi_reducer, vec![], "reducer"), 591552515, t_UIApi_reducer as usize), p_UIApi_reducer as ProcFn), obj_lit(vec![("noCache", v_noCache.clone())]), declared_value(crate::rt::with_typed(proc_value(p_UIApi_initialState, vec![], "initialState"), 2209869151, t_UIApi_initialState as usize), p_UIApi_initialState as ProcFn)]) /* state.reducer */)?)], "")?);
    let mut v_done_7 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_8 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_7)) {
        crate::rt::put_v(&mut *v_port_9, adapters::loop_port("next", &[v_port_6.clone()], "")?);
        if truthy(&member_lit(&*v_port_9, "done")?) {
            crate::rt::put_v(&mut *v_done_7, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_8, member_lit(&*v_port_9, "value")?);
        }
    }
    let mut v_state = crate::rt::Lv::of(v_part_8.clone());
    let mut v_part_10 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_7)) {
        crate::rt::put_v(&mut *v_port_11, adapters::loop_port("next", &[v_port_6.clone()], "")?);
        if truthy(&member_lit(&*v_port_11, "done")?) {
            crate::rt::put_v(&mut *v_done_7, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_10, member_lit(&*v_port_11, "value")?);
        }
    }
    let mut v_dispatch = crate::rt::Lv::of(v_part_10.clone());
    if truthy(&not(&*v_done_7)) {
        crate::rt::put_v(&mut *v_port_12, adapters::port("js.iteratorClose", &[v_port_6.clone()], "")?);
    }
    let mut v_loadSchemaFn = crate::rt::Lv::of((adapters::derived_fn(&[crate::rt::with_typed(proc_value(p_UIApi_UIApiProvider_lambda_49, vec![v_loadSchema.clone(), v_dispatch.clone(), v_noCache.clone()], ""), 2209869151, t_UIApi_UIApiProvider_lambda_49 as usize), arr(vec![v_loadSchema.clone(), v_noCache.clone()])]) /* state.derived-function */?));
    let mut v_contextValue = crate::rt::Lv::of((adapters::derived(&[proc_value(p_UIApi_UIApiProvider_lambda_50, vec![v_state.clone(), v_loadSchemaFn.clone()], ""), arr(vec![v_state.clone(), v_loadSchemaFn.clone()])]) /* state.derived */?));
    return Ok((adapters::element(member_lit(&(p_UIApi_UIApiContext_value(&[], &[])?), "Provider")?, &[("value", v_contextValue.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIApiProvider (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:142#UIApiProvider
pub fn p_UIApi_UIApiProvider(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIApi_UIApiProvider(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("loadSchema"), &V::Null)?);
    let mut v_loadSchema = crate::rt::Lv::of((member_lit(v_arg_0, "loadSchema")?));
    let mut v_noCache = crate::rt::Lv::of((member_lit(v_arg_0, "noCache")?));
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_port_6 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::reducer_cell(&[declared_value(crate::rt::with_typed(proc_value(p_UIApi_reducer, vec![], "reducer"), 591552515, t_UIApi_reducer as usize), p_UIApi_reducer as ProcFn), obj_lit(vec![("noCache", v_noCache.clone())]), declared_value(crate::rt::with_typed(proc_value(p_UIApi_initialState, vec![], "initialState"), 2209869151, t_UIApi_initialState as usize), p_UIApi_initialState as ProcFn)]) /* state.reducer */)?)], "")?);
    let mut v_done_7 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_8 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_7)) {
        crate::rt::put_v(&mut *v_port_9, adapters::loop_port("next", &[v_port_6.clone()], "")?);
        if truthy(&member_lit(&*v_port_9, "done")?) {
            crate::rt::put_v(&mut *v_done_7, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_8, member_lit(&*v_port_9, "value")?);
        }
    }
    let mut v_state = crate::rt::Lv::of(v_part_8.clone());
    let mut v_part_10 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_7)) {
        crate::rt::put_v(&mut *v_port_11, adapters::loop_port("next", &[v_port_6.clone()], "")?);
        if truthy(&member_lit(&*v_port_11, "done")?) {
            crate::rt::put_v(&mut *v_done_7, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_10, member_lit(&*v_port_11, "value")?);
        }
    }
    let mut v_dispatch = crate::rt::Lv::of(v_part_10.clone());
    if truthy(&not(&*v_done_7)) {
        crate::rt::put_v(&mut *v_port_12, adapters::port("js.iteratorClose", &[v_port_6.clone()], "")?);
    }
    let mut v_loadSchemaFn = crate::rt::Lv::of((adapters::derived_fn(&[crate::rt::with_typed(proc_value(p_UIApi_UIApiProvider_lambda_49, vec![v_loadSchema.clone(), v_dispatch.clone(), v_noCache.clone()], ""), 2209869151, t_UIApi_UIApiProvider_lambda_49 as usize), arr(vec![v_loadSchema.clone(), v_noCache.clone()])]) /* state.derived-function */?));
    let mut v_contextValue = crate::rt::Lv::of((adapters::derived(&[proc_value(p_UIApi_UIApiProvider_lambda_50, vec![v_state.clone(), v_loadSchemaFn.clone()], ""), arr(vec![v_state.clone(), v_loadSchemaFn.clone()])]) /* state.derived */?));
    return Ok((adapters::element(member_lit(&(p_UIApi_UIApiContext_value(&[], &[])?), "Provider")?, &[("value", v_contextValue.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIMeta_useUIMeta () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIMeta_useUIMeta(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIMeta_useUIMeta(bound)); }
    return Ok((adapters::context_read(&[(p_UIMeta_UIMetaContextObj_value(&[], &[])?)]) /* state.read */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useUIMeta (packages/react/src/UIMeta/UIMeta.tsx)
/// @origin @ui-schema/react@0.0.0/UIMeta/UIMeta.tsx:81#useUIMeta
pub fn p_UIMeta_useUIMeta(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIMeta_useUIMeta(bound);
        }
    }
    return Ok((adapters::context_read(&[(p_UIMeta_UIMetaContextObj_value(&[], &[])?)]) /* state.read */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of extractValidity_extractValidity (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_extractValidity_extractValidity(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_extractValidity_extractValidity(bound, a_0)); }
    let v_Component: &V = a_0;
    let mut v_ExtractValidity = crate::rt::Lv::of(proc_value(p_extractValidity_extractValidity_lambda_51, vec![(*v_Component).clone()], "ExtractValidity"));
    let mut v_r_1 = crate::rt::Lv::of(p_getDisplayName_getDisplayName(&[], &[(*v_Component).clone()])?);
    let _ = put(&*v_ExtractValidity, &crate::lit!("displayName"), add(&add(&crate::lit!("ExtractValidity("), &string_of(&*v_r_1)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    return Ok(v_ExtractValidity.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// extractValidity (packages/react/src/UIStore/extractValidity.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/extractValidity.tsx:12#extractValidity
pub fn p_extractValidity_extractValidity(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_extractValidity_extractValidity(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_Component = args.get(0).unwrap_or(&V::Undef);
    let mut v_ExtractValidity = crate::rt::Lv::of(proc_value(p_extractValidity_extractValidity_lambda_51, vec![(*v_Component).clone()], "ExtractValidity"));
    let mut v_r_1 = crate::rt::Lv::of(p_getDisplayName_getDisplayName(&[], &[(*v_Component).clone()])?);
    let _ = put(&*v_ExtractValidity, &crate::lit!("displayName"), add(&add(&crate::lit!("ExtractValidity("), &string_of(&*v_r_1)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    return Ok(v_ExtractValidity.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of extractValue_extractValue (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_extractValue_extractValue(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_extractValue_extractValue(bound, a_0)); }
    let v_Component: &V = a_0;
    let mut v_ExtractValue = crate::rt::Lv::of(proc_value(p_extractValue_extractValue_lambda_52, vec![(*v_Component).clone()], "ExtractValue"));
    let mut v_r_1 = crate::rt::Lv::of(p_getDisplayName_getDisplayName(&[], &[(*v_Component).clone()])?);
    let _ = put(&*v_ExtractValue, &crate::lit!("displayName"), add(&add(&crate::lit!("ExtractValue("), &string_of(&*v_r_1)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    return Ok(v_ExtractValue.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// extractValue (packages/react/src/UIStore/extractValue.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/extractValue.tsx:7#extractValue
pub fn p_extractValue_extractValue(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_extractValue_extractValue(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_Component = args.get(0).unwrap_or(&V::Undef);
    let mut v_ExtractValue = crate::rt::Lv::of(proc_value(p_extractValue_extractValue_lambda_52, vec![(*v_Component).clone()], "ExtractValue"));
    let mut v_r_1 = crate::rt::Lv::of(p_getDisplayName_getDisplayName(&[], &[(*v_Component).clone()])?);
    let _ = put(&*v_ExtractValue, &crate::lit!("displayName"), add(&add(&crate::lit!("ExtractValue("), &string_of(&*v_r_1)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    return Ok(v_ExtractValue.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getValues (packages/react/src/UIStore/getValues.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/getValues.ts:7#getValues
pub fn p_getValues_getValues(bound: &[V], args: &[V]) -> R {
    let v_storeKeys = args.get(0).unwrap_or(&V::Undef);
    let v_store = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_called_14 = crate::rt::Lv::undef();
    let mut v_opt_17 = crate::rt::Lv::undef();
    let mut v_r_15 = crate::rt::Lv::undef();
    let mut v_opt_19 = crate::rt::Lv::undef();
    let mut v_t_23 = crate::rt::Lv::undef();
    let mut v_called_20 = crate::rt::Lv::undef();
    let mut v_opt_22 = crate::rt::Lv::undef();
    if (truthy(&member_lit(v_storeKeys, "size")?)) {
        crate::rt::put_v(&mut *v_t_5, (adapters::is_record_of(&((method_call(v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?)))?));
        if !(truthy(&*v_t_5)) {
            crate::rt::put_v(&mut *v_t_5, (adapters::is_map_of(&((method_call(v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?)))?));
        }
        crate::rt::put_v(&mut *v_t_8, v_t_5.clone());
        if !(truthy(&*v_t_8)) {
            crate::rt::put_v(&mut *v_t_8, (adapters::is_list_of(&((method_call(v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?)))?));
        }
        if (truthy(&*v_t_8)) {
            crate::rt::put_v(&mut *v_t_11, (adapters::lib_method("immutable.getIn", &[(method_call(v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?), (*v_storeKeys).clone()], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_11, V::Undef);
        }
        crate::rt::put_v(&mut *v_t_13, v_t_11.clone());
    } else {
        crate::rt::put_v(&mut *v_t_13, (method_call(v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?));
    }
    if (truthy(&member_lit(v_storeKeys, "size")?)) {
        crate::rt::put_v(&mut *v_called_14, method_call(v_store, &crate::lit!("getInternals"), &[], false, false, "store.getInternals")?);
        if ((strict_eq(&*v_called_14, &V::Null)) || matches!(*v_called_14, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_17, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_r_15, p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?);
            crate::rt::put_v(&mut *v_opt_17, (adapters::lib_method("immutable.getIn", &[v_called_14.clone(), v_r_15.clone()], "")?));
        }
        if ((strict_eq(&*v_called_14, &V::Null)) || matches!(*v_called_14, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_19, V::Undef);
        } else if ((strict_eq(&*v_opt_17, &V::Null)) || matches!(*v_opt_17, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_19, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_19, (adapters::im_get_slot(&*v_opt_17, crate::slot!("self"), &crate::lit!("self"), "")?));
        }
        crate::rt::put_v(&mut *v_t_23, v_opt_19.clone());
    } else {
        crate::rt::put_v(&mut *v_called_20, method_call(v_store, &crate::lit!("getInternals"), &[], false, false, "store.getInternals")?);
        if ((strict_eq(&*v_called_20, &V::Null)) || matches!(*v_called_20, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_22, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_22, (adapters::im_get_slot(&*v_called_20, crate::slot!("self"), &crate::lit!("self"), "")?));
        }
        crate::rt::put_v(&mut *v_t_23, v_opt_22.clone());
    }
    return Ok(obj_lit(vec![("value", v_t_13.clone()), ("internalValue", v_t_23.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// doExtractValues (made once)
/// @origin @ui-schema/react@0.0.0/UIStore/getValues.ts:24#doExtractValues (made once)
pub fn p_getValues_doExtractValues_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_getValues_doExtractValues_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_getValues_doExtractValues_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("getValues_doExtractValues_value"))?) {
        return Ok(property(&v_app, &crate::lit!("getValues_doExtractValues_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("getValues_doExtractValues_value"), declared_value(proc_value(p_getValues_getValues, vec![], "getValues"), p_getValues_getValues as ProcFn)).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("getValues_doExtractValues_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of getValidity_getValidity (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_getValidity_getValidity(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_getValidity_getValidity(bound, a_0, a_1)); }
    let v_storeKeys: &V = a_0;
    let v_validity: &V = a_1;
    let mut v_opt_3 = crate::rt::Lv::undef();
    let mut v_r_1 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    if (truthy(&member_lit(v_storeKeys, "size")?)) {
        if ((strict_eq(v_validity, &V::Null)) || truthy(&is_undefined(v_validity))) {
            crate::rt::put_v(&mut *v_opt_3, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_r_1, p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?);
            crate::rt::put_v(&mut *v_opt_3, (adapters::lib_method("immutable.getIn", &[(*v_validity).clone(), v_r_1.clone()], "validity?.getIn")?));
        }
        crate::rt::put_v(&mut *v_t_4, v_opt_3.clone());
    } else {
        crate::rt::put_v(&mut *v_t_4, (*v_validity).clone());
    }
    let mut v_validityTmp = crate::rt::Lv::of(v_t_4.clone());
    return Ok((if (truthy(&(adapters::is_map_of(&*v_validityTmp)?))) { v_validityTmp.clone() } else { V::Undef }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// getValidity (packages/react/src/UIStore/getValidity.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/getValidity.ts:5#getValidity
pub fn p_getValidity_getValidity(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_getValidity_getValidity(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_storeKeys = args.get(0).unwrap_or(&V::Undef);
    let v_validity = args.get(1).unwrap_or(&V::Undef);
    let mut v_opt_3 = crate::rt::Lv::undef();
    let mut v_r_1 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    if (truthy(&member_lit(v_storeKeys, "size")?)) {
        if ((strict_eq(v_validity, &V::Null)) || truthy(&is_undefined(v_validity))) {
            crate::rt::put_v(&mut *v_opt_3, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_r_1, p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?);
            crate::rt::put_v(&mut *v_opt_3, (adapters::lib_method("immutable.getIn", &[(*v_validity).clone(), v_r_1.clone()], "validity?.getIn")?));
        }
        crate::rt::put_v(&mut *v_t_4, v_opt_3.clone());
    } else {
        crate::rt::put_v(&mut *v_t_4, (*v_validity).clone());
    }
    let mut v_validityTmp = crate::rt::Lv::of(v_t_4.clone());
    return Ok((if (truthy(&(adapters::is_map_of(&*v_validityTmp)?))) { v_validityTmp.clone() } else { V::Undef }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// doExtractValidity (made once)
/// @origin @ui-schema/react@0.0.0/UIStore/getValidity.ts:13#doExtractValidity (made once)
pub fn p_getValidity_doExtractValidity_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_getValidity_doExtractValidity_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_getValidity_doExtractValidity_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("getValidity_doExtractValidity_value"))?) {
        return Ok(property(&v_app, &crate::lit!("getValidity_doExtractValidity_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("getValidity_doExtractValidity_value"), declared_value(crate::rt::with_typed(proc_value(p_getValidity_getValidity, vec![], "getValidity"), 591552515, t_getValidity_getValidity as usize), p_getValidity_getValidity as ProcFn)).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("getValidity_doExtractValidity_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStore (made once)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:59#UIStore (made once)
pub fn p_UIStore_UIStore_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1 = crate::rt::Lv::undef();
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIStore_UIStore_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIStore_UIStore_value"))?);
    } else {
        crate::rt::put_v(&mut *v_port_1, adapters::port("immutable.Map", &[], "Map")?);
        crate::rt::put_v(&mut *v_port_2, adapters::port("immutable.Record", &[obj_lit(vec![("values", V::Undef), ("internals", V::Undef), ("validity", V::Undef), ("meta", v_port_1.clone()), ("valuesToJS", method_value(p_UIStore_UIStore_value_lambda_53, vec![], "valuesToJS")), ("getValues", method_value(p_UIStore_UIStore_value_lambda_54, vec![], "getValues")), ("getInternals", method_value(p_UIStore_UIStore_value_lambda_55, vec![], "getInternals")), ("getValidity", method_value(p_UIStore_UIStore_value_lambda_56, vec![], "getValidity")), ("extractValues", method_value(p_UIStore_UIStore_value_lambda_57, vec![], "extractValues")), ("extractValidity", method_value(p_UIStore_UIStore_value_lambda_58, vec![], "extractValidity"))])], "Record")?);
        let _ = put(&v_app, &crate::lit!("UIStore_UIStore_value"), v_port_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIStore_UIStore_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStore_createStore (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStore_createStore(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStore_createStore(bound, a_0)); }
    let v_values: &V = a_0;
    let mut v_class_1 = crate::rt::Lv::of(p_UIStore_UIStore_value(&[], &[])?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::port("immutable.Map", &[], "Map")?);
    return Ok((adapters::port("js.construct", &[v_class_1.clone(), obj_lit(vec![("values", (*v_values).clone()), ("internals", V::Undef), ("validity", V::Undef), ("meta", v_port_2.clone())])], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// createStore (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:88#createStore
pub fn p_UIStore_createStore(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIStore_createStore(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_values = args.get(0).unwrap_or(&V::Undef);
    let mut v_class_1 = crate::rt::Lv::of(p_UIStore_UIStore_value(&[], &[])?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::port("immutable.Map", &[], "Map")?);
    return Ok((adapters::port("js.construct", &[v_class_1.clone(), obj_lit(vec![("values", (*v_values).clone()), ("internals", V::Undef), ("validity", V::Undef), ("meta", v_port_2.clone())])], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStore_createEmptyStore (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStore_createEmptyStore(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStore_createEmptyStore(bound, a_0)); }
    let ao_typed_args = [a_0.clone()];
    let args: &[V] = &ao_typed_args;
    let mut v_type = arg(args, 0);
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::undef();
    if matches!(v_type, V::Undef) {
        crate::rt::put_v(&mut v_type, crate::lit!("object"));
    }
    if (strict_eq(&v_type, &crate::lit!("array"))) {
        crate::rt::put_v(&mut *v_t_6, (adapters::port("immutable.List", &[arr(vec![])], "List")?));
    } else {
        if (strict_eq(&v_type, &crate::lit!("string"))) {
            crate::rt::put_v(&mut *v_t_5, crate::lit!(""));
        } else {
            if ((strict_eq(&v_type, &crate::lit!("number"))) || (strict_eq(&v_type, &crate::lit!("integer")))) {
                crate::rt::put_v(&mut *v_t_4, n(0.0_f64));
            } else {
                if (strict_eq(&v_type, &crate::lit!("boolean"))) {
                    crate::rt::put_v(&mut *v_t_3, V::Bool(false));
                } else {
                    crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.Map", &[], "Map")?));
                }
                crate::rt::put_v(&mut *v_t_4, v_t_3.clone());
            }
            crate::rt::put_v(&mut *v_t_5, v_t_4.clone());
        }
        crate::rt::put_v(&mut *v_t_6, v_t_5.clone());
    }
    return Ok((p_UIStore_createStore(&[], &[v_t_6.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// createEmptyStore (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:106#createEmptyStore
pub fn p_UIStore_createEmptyStore(bound: &[V], args: &[V]) -> R {
    let mut v_type = arg(args, 0);
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::undef();
    if matches!(v_type, V::Undef) {
        crate::rt::put_v(&mut v_type, crate::lit!("object"));
    }
    if (strict_eq(&v_type, &crate::lit!("array"))) {
        crate::rt::put_v(&mut *v_t_6, (adapters::port("immutable.List", &[arr(vec![])], "List")?));
    } else {
        if (strict_eq(&v_type, &crate::lit!("string"))) {
            crate::rt::put_v(&mut *v_t_5, crate::lit!(""));
        } else {
            if ((strict_eq(&v_type, &crate::lit!("number"))) || (strict_eq(&v_type, &crate::lit!("integer")))) {
                crate::rt::put_v(&mut *v_t_4, n(0.0_f64));
            } else {
                if (strict_eq(&v_type, &crate::lit!("boolean"))) {
                    crate::rt::put_v(&mut *v_t_3, V::Bool(false));
                } else {
                    crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.Map", &[], "Map")?));
                }
                crate::rt::put_v(&mut *v_t_4, v_t_3.clone());
            }
            crate::rt::put_v(&mut *v_t_5, v_t_4.clone());
        }
        crate::rt::put_v(&mut *v_t_6, v_t_5.clone());
    }
    return Ok((p_UIStore_createStore(&[], &[v_t_6.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStore_prependKey (&V, &std::rc::Rc<str>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStore_prependKey(bound: &[V], a_0: &V, a_1: &std::rc::Rc<str>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStore_prependKey(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), V::Str(a_1.clone())];
    let args: &[V] = &ao_typed_args;
    let v_storeKeys = args.get(0).unwrap_or(&V::Undef);
    let v_key = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::undef();
    if (kind_is(v_storeKeys, "list")) {
        crate::rt::put_v(&mut *v_port_1, adapters::loop_port("items", &[(*v_storeKeys).clone()], "storeKeys")?);
        crate::rt::put_v(&mut *v_t_3, concatenate(&[arr(vec![(*v_key).clone()]), v_port_1.clone()]));
    } else {
        crate::rt::put_v(&mut *v_t_3, (adapters::lib_method("immutable.splice", &[(*v_storeKeys).clone(), n(0.0_f64), n(0.0_f64), (*v_key).clone()], "storeKeys.splice")?));
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// prependKey (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:119#prependKey
pub fn p_UIStore_prependKey(bound: &[V], args: &[V]) -> R {
    let v_storeKeys = args.get(0).unwrap_or(&V::Undef);
    let v_key = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::undef();
    if (kind_is(v_storeKeys, "list")) {
        crate::rt::put_v(&mut *v_port_1, adapters::loop_port("items", &[(*v_storeKeys).clone()], "storeKeys")?);
        crate::rt::put_v(&mut *v_t_3, concatenate(&[arr(vec![(*v_key).clone()]), v_port_1.clone()]));
    } else {
        crate::rt::put_v(&mut *v_t_3, (adapters::lib_method("immutable.splice", &[(*v_storeKeys).clone(), n(0.0_f64), n(0.0_f64), (*v_key).clone()], "storeKeys.splice")?));
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// shouldDeleteOnEmpty (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:128#shouldDeleteOnEmpty
pub fn p_UIStore_shouldDeleteOnEmpty(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let v_force = args.get(1).unwrap_or(&V::Undef);
    let v_type = args.get(2).unwrap_or(&V::Undef);
    let mut v_r_3 = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_t_17 = crate::rt::Lv::undef();
    let mut v_t_21 = crate::rt::Lv::undef();
    let mut v_t_25 = crate::rt::Lv::undef();
    let mut v_valueTypeOf = crate::rt::Lv::of(type_of(v_value));
    let mut v_t_2 = crate::rt::Lv::of(not(&V::Bool(truthy(v_force))));
    if truthy(&*v_t_2) {
        crate::rt::put_v(&mut *v_t_2, not(&V::Bool(truthy(&(p_schemaTypeIs_schemaTypeIsNumeric(&[], &[(*v_type).clone()])?)))));
    }
    if (truthy(&*v_t_2)) {
        return Ok(V::Bool(false));
    } else if (strict_eq(&*v_valueTypeOf, &crate::lit!("undefined"))) {
        return Ok(V::Bool(true));
    } else {
        crate::rt::put_v(&mut *v_r_3, p_schemaTypeIs_schemaTypeIs(&[], &[(*v_type).clone(), crate::lit!("string")])?);
        crate::rt::put_v(&mut *v_t_5, (if (truthy(&*v_r_3)) { V::Bool(strict_eq(&*v_valueTypeOf, &crate::lit!("string"))) } else { v_r_3.clone() }));
        if !(truthy(&*v_t_5)) {
            crate::rt::put_v(&mut *v_r_4, p_schemaTypeIs_schemaTypeIs(&[], &[(*v_type).clone(), crate::lit!("number")])?);
            crate::rt::put_v(&mut *v_t_5, (if (truthy(&*v_r_4)) { { let t = V::Bool(strict_eq(&*v_valueTypeOf, &crate::lit!("number"))); if truthy(&t) { t } else { V::Bool(strict_eq(&*v_valueTypeOf, &crate::lit!("string"))) } } } else { v_r_4.clone() }));
        }
        crate::rt::put_v(&mut *v_t_7, v_t_5.clone());
        if !(truthy(&*v_t_7)) {
            crate::rt::put_v(&mut *v_r_6, p_schemaTypeIs_schemaTypeIs(&[], &[(*v_type).clone(), crate::lit!("integer")])?);
            crate::rt::put_v(&mut *v_t_7, (if (truthy(&*v_r_6)) { { let t = V::Bool(strict_eq(&*v_valueTypeOf, &crate::lit!("number"))); if truthy(&t) { t } else { V::Bool(strict_eq(&*v_valueTypeOf, &crate::lit!("string"))) } } } else { v_r_6.clone() }));
        }
        if (truthy(&*v_t_7)) {
            return Ok({ let t = V::Bool(strict_eq(v_value, &crate::lit!(""))); if truthy(&t) { t } else { { let t = V::Bool(strict_eq(&*v_valueTypeOf, &crate::lit!("string"))); if truthy(&t) { V::Bool(strict_eq(&n(0.0_f64), &member_lit(&trim(v_value)?, "length")?)) } else { t } } } });
        } else {
            if ((truthy(&(p_schemaTypeIs_schemaTypeIs(&[], &[(*v_type).clone(), crate::lit!("boolean")])?))) && (strict_eq(&*v_valueTypeOf, &crate::lit!("boolean")))) {
                return Ok(not(&V::Bool(truthy(v_value))));
            } else {
                crate::rt::put_v(&mut *v_t_11, (p_schemaTypeIs_schemaTypeIs(&[], &[(*v_type).clone(), crate::lit!("array")])?));
                if (truthy(&*v_t_11)) {
                    crate::rt::put_v(&mut *v_port_10, adapters::is_list_of(&(*v_value))?);
                    crate::rt::put_v(&mut *v_t_11, (if (truthy(&*v_port_10)) { v_port_10.clone() } else { V::Bool(kind_is(v_value, "list")) }));
                }
                if (truthy(&*v_t_11)) {
                    crate::rt::put_v(&mut *v_port_12, adapters::is_list_of(&(*v_value))?);
                    crate::rt::put_v(&mut *v_t_13, (if (truthy(&*v_port_12)) { V::Bool(strict_eq(&member_lit(v_value, "size")?, &n(0.0_f64))) } else { v_port_12.clone() }));
                    return Ok((if (truthy(&*v_t_13)) { v_t_13.clone() } else { { let t = V::Bool(kind_is(v_value, "list")); if truthy(&t) { V::Bool(strict_eq(&member_lit(v_value, "length")?, &n(0.0_f64))) } else { t } } }));
                } else {
                    crate::rt::put_v(&mut *v_t_18, (p_schemaTypeIs_schemaTypeIs(&[], &[(*v_type).clone(), crate::lit!("object")])?));
                    if (truthy(&*v_t_18)) {
                        crate::rt::put_v(&mut *v_t_17, (adapters::is_map_of(&(*v_value))?));
                        if !(truthy(&*v_t_17)) {
                            crate::rt::put_v(&mut *v_t_17, (adapters::is_record_of(&(*v_value))?));
                        }
                        crate::rt::put_v(&mut *v_t_18, (if (truthy(&*v_t_17)) { v_t_17.clone() } else { V::Bool(strict_eq(&*v_valueTypeOf, &crate::lit!("object"))) }));
                    }
                    if (truthy(&*v_t_18)) {
                        crate::rt::put_v(&mut *v_t_21, (adapters::is_map_of(&(*v_value))?));
                        if !(truthy(&*v_t_21)) {
                            crate::rt::put_v(&mut *v_t_21, (adapters::is_record_of(&(*v_value))?));
                        }
                        crate::rt::put_v(&mut *v_t_25, v_t_21.clone());
                        if (truthy(&*v_t_25)) {
                            crate::rt::put_v(&mut *v_t_25, V::Bool(strict_eq(&(adapters::port("immutable.size", &[(adapters::lib_method("immutable.keySeq", &[(adapters::lib_method("immutable.toSeq", &[(*v_value).clone()], "value.toSeq")?)], "")?)], "")?), &n(0.0_f64))));
                        }
                        return Ok((if (truthy(&*v_t_25)) { v_t_25.clone() } else { { let t = V::Bool(strict_eq(&*v_valueTypeOf, &crate::lit!("object"))); if truthy(&t) { V::Bool(strict_eq(&length_of(&keys_of(v_value)?), &n(0.0_f64))) } else { t } } }));
                    } else {
                        return Ok(V::Bool(false));
                    }
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStore_addNestKey (&std::rc::Rc<str>, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStore_addNestKey(bound: &[V], a_0: &std::rc::Rc<str>, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStore_addNestKey(bound, a_0, a_1)); }
    let ao_typed_args = [V::Str(a_0.clone()), a_1.clone()];
    let args: &[V] = &ao_typed_args;
    let v_storeKeysNestedKey = args.get(0).unwrap_or(&V::Undef);
    let v_storeKeys = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_2 = crate::rt::Lv::undef();
    if (kind_is(v_storeKeys, "list")) {
        crate::rt::put_v(&mut *v_t_2, length_of(v_storeKeys));
    } else {
        crate::rt::put_v(&mut *v_t_2, (adapters::port("immutable.size", &[(*v_storeKeys).clone()], "")?));
    }
    let mut v_maxI = crate::rt::Lv::of((match (&*v_t_2,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &*v_t_2, &n(1.0_f64))? }));
    let mut v_port_3 = crate::rt::Lv::of(adapters::port("immutable.List", &[arr(vec![(*v_storeKeysNestedKey).clone()])], "List")?);
    return Ok((adapters::walk_direct("immutable.reduce", &(*v_storeKeys).clone(), p_UIStore_addNestKey_lambda_59, &[v_maxI.clone(), (*v_storeKeysNestedKey).clone()], &[v_port_3.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// addNestKey (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:156#addNestKey
pub fn p_UIStore_addNestKey(bound: &[V], args: &[V]) -> R {
    let v_storeKeysNestedKey = args.get(0).unwrap_or(&V::Undef);
    let v_storeKeys = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_2 = crate::rt::Lv::undef();
    if (kind_is(v_storeKeys, "list")) {
        crate::rt::put_v(&mut *v_t_2, length_of(v_storeKeys));
    } else {
        crate::rt::put_v(&mut *v_t_2, (adapters::port("immutable.size", &[(*v_storeKeys).clone()], "")?));
    }
    let mut v_maxI = crate::rt::Lv::of((match (&*v_t_2,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &*v_t_2, &n(1.0_f64))? }));
    let mut v_port_3 = crate::rt::Lv::of(adapters::port("immutable.List", &[arr(vec![(*v_storeKeysNestedKey).clone()])], "List")?);
    return Ok((adapters::walk_direct("immutable.reduce", &(*v_storeKeys).clone(), p_UIStore_addNestKey_lambda_59, &[v_maxI.clone(), (*v_storeKeysNestedKey).clone()], &[v_port_3.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStoreProvider_UIConfigProvider (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStoreProvider_UIConfigProvider(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStoreProvider_UIConfigProvider(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("children"), &V::Null)?);
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("children")])], "")?));
    let mut v_port_4 = crate::rt::Lv::of(adapters::loop_port("items", &[values_of(&*v_props)?], "")?);
    let mut v_value = crate::rt::Lv::of((adapters::derived(&[proc_value(p_UIStoreProvider_UIConfigProvider_lambda_60, vec![v_props.clone()], ""), v_port_4.clone()]) /* state.derived */?));
    return Ok((adapters::element(member_lit(&(p_UIStoreProvider_UIConfigContextObj_value(&[], &[])?), "Provider")?, &[("value", v_value.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIConfigProvider (packages/react/src/UIStore/UIStoreProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStoreProvider.tsx:19#UIConfigProvider
pub fn p_UIStoreProvider_UIConfigProvider(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIStoreProvider_UIConfigProvider(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("children"), &V::Null)?);
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("children")])], "")?));
    let mut v_port_4 = crate::rt::Lv::of(adapters::loop_port("items", &[values_of(&*v_props)?], "")?);
    let mut v_value = crate::rt::Lv::of((adapters::derived(&[proc_value(p_UIStoreProvider_UIConfigProvider_lambda_60, vec![v_props.clone()], ""), v_port_4.clone()]) /* state.derived */?));
    return Ok((adapters::element(member_lit(&(p_UIStoreProvider_UIConfigContextObj_value(&[], &[])?), "Provider")?, &[("value", v_value.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStoreProvider_useUIStore () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStoreProvider_useUIStore(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStoreProvider_useUIStore(bound)); }
    return Ok((adapters::context_read(&[(p_UIStoreProvider_UIStoreContextObj_value(&[], &[])?)]) /* state.read */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useUIStore (packages/react/src/UIStore/UIStoreProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStoreProvider.tsx:48#useUIStore
pub fn p_UIStoreProvider_useUIStore(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIStoreProvider_useUIStore(bound);
        }
    }
    return Ok((adapters::context_read(&[(p_UIStoreProvider_UIStoreContextObj_value(&[], &[])?)]) /* state.read */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStoreProvider_useUIConfig () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStoreProvider_useUIConfig(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStoreProvider_useUIConfig(bound)); }
    return Ok((adapters::context_read(&[(p_UIStoreProvider_UIConfigContextObj_value(&[], &[])?)]) /* state.read */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useUIConfig (packages/react/src/UIStore/UIStoreProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStoreProvider.tsx:55#useUIConfig
pub fn p_UIStoreProvider_useUIConfig(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIStoreProvider_useUIConfig(bound);
        }
    }
    return Ok((adapters::context_read(&[(p_UIStoreProvider_UIConfigContextObj_value(&[], &[])?)]) /* state.read */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStoreActions_isAffectingValue (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStoreActions_isAffectingValue(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStoreActions_isAffectingValue(bound, a_0)); }
    let v_action: &V = a_0;
    if (truthy(&(has_property(v_action, &crate::lit!("scopes"))?)) && (truthy(&member_lit(v_action, "scopes")?))) {
        return Ok((adapters::lib_method("immutable.includes", &[member_lit(v_action, "scopes")?, crate::lit!("value")], "action.scopes.includes")?));
    } else {
        return Ok(V::Bool(true));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// isAffectingValue (packages/react/src/UIStoreActions/UIStoreActions.ts)
/// @origin @ui-schema/react@0.0.0/UIStoreActions/UIStoreActions.ts:85#isAffectingValue
pub fn p_UIStoreActions_isAffectingValue(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIStoreActions_isAffectingValue(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_action = args.get(0).unwrap_or(&V::Undef);
    if (truthy(&(has_property(v_action, &crate::lit!("scopes"))?)) && (truthy(&member_lit(v_action, "scopes")?))) {
        return Ok((adapters::lib_method("immutable.includes", &[member_lit(v_action, "scopes")?, crate::lit!("value")], "action.scopes.includes")?));
    } else {
        return Ok(V::Bool(true));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStoreActionsProvider_UIStoreActionsProvider (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStoreActionsProvider_UIStoreActionsProvider(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStoreActionsProvider_UIStoreActionsProvider(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("children"), &V::Null)?);
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_ctx = crate::rt::Lv::of((adapters::derived(&[proc_value(p_UIStoreActionsProvider_UIStoreActionsProvider_lambda_61, vec![v_onChange.clone()], ""), arr(vec![v_onChange.clone()])]) /* state.derived */?));
    return Ok((adapters::element(member_lit(&(p_UIStoreActionsProvider_UIStoreActionsContextObj_value(&[], &[])?), "Provider")?, &[("value", v_ctx.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStoreActionsProvider (packages/react/src/UIStoreActions/UIStoreActionsProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStoreActions/UIStoreActionsProvider.tsx:13#UIStoreActionsProvider
pub fn p_UIStoreActionsProvider_UIStoreActionsProvider(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIStoreActionsProvider_UIStoreActionsProvider(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("children"), &V::Null)?);
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_ctx = crate::rt::Lv::of((adapters::derived(&[proc_value(p_UIStoreActionsProvider_UIStoreActionsProvider_lambda_61, vec![v_onChange.clone()], ""), arr(vec![v_onChange.clone()])]) /* state.derived */?));
    return Ok((adapters::element(member_lit(&(p_UIStoreActionsProvider_UIStoreActionsContextObj_value(&[], &[])?), "Provider")?, &[("value", v_ctx.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStoreActionsProvider_useUIStoreActions () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStoreActionsProvider_useUIStoreActions(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStoreActionsProvider_useUIStoreActions(bound)); }
    return Ok((adapters::context_read(&[(p_UIStoreActionsProvider_UIStoreActionsContextObj_value(&[], &[])?)]) /* state.read */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useUIStoreActions (packages/react/src/UIStoreActions/UIStoreActionsProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStoreActions/UIStoreActionsProvider.tsx:26#useUIStoreActions
pub fn p_UIStoreActionsProvider_useUIStoreActions(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIStoreActionsProvider_useUIStoreActions(bound);
        }
    }
    return Ok((adapters::context_read(&[(p_UIStoreActionsProvider_UIStoreActionsContextObj_value(&[], &[])?)]) /* state.read */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of memo_memo (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_memo_memo(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_memo_memo(bound, a_0)); }
    let v_Component: &V = a_0;
    let mut v_Memoized = crate::rt::Lv::of((adapters::reuse(&[(*v_Component).clone(), declared_value(proc_value(p_isEqualObject_isEqualObject, vec![], "isEqualObject"), p_isEqualObject_isEqualObject as ProcFn)]) /* render.reuse */?));
    let mut v_r_2 = crate::rt::Lv::of(p_getDisplayName_getDisplayName(&[], &[(*v_Component).clone()])?);
    let _ = put(&*v_Memoized, &crate::lit!("displayName"), add(&add(&crate::lit!("ImmutableMemo("), &string_of(&*v_r_2)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    return Ok(v_Memoized.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// memo (packages/react/src/Utils/memo/memo.ts)
/// @origin @ui-schema/react@0.0.0/Utils/memo/memo.ts:8#memo
pub fn p_memo_memo(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_memo_memo(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_Component = args.get(0).unwrap_or(&V::Undef);
    let mut v_Memoized = crate::rt::Lv::of((adapters::reuse(&[(*v_Component).clone(), declared_value(proc_value(p_isEqualObject_isEqualObject, vec![], "isEqualObject"), p_isEqualObject_isEqualObject as ProcFn)]) /* render.reuse */?));
    let mut v_r_2 = crate::rt::Lv::of(p_getDisplayName_getDisplayName(&[], &[(*v_Component).clone()])?);
    let _ = put(&*v_Memoized, &crate::lit!("displayName"), add(&add(&crate::lit!("ImmutableMemo("), &string_of(&*v_r_2)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    return Ok(v_Memoized.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of getDisplayName_getDisplayName (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_getDisplayName_getDisplayName(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_getDisplayName_getDisplayName(bound, a_0)); }
    let v_WrappedComponent: &V = a_0;
    let mut v_t_1 = crate::rt::Lv::of(member_lit(v_WrappedComponent, "displayName")?);
    let mut v_t_2 = crate::rt::Lv::of((if (truthy(&*v_t_1)) { v_t_1.clone() } else { member_lit(v_WrappedComponent, "name")? }));
    return Ok((if (truthy(&*v_t_2)) { v_t_2.clone() } else { crate::lit!("Anonymous") }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// getDisplayName (packages/react/src/Utils/memo/getDisplayName.ts)
/// @origin @ui-schema/react@0.0.0/Utils/memo/getDisplayName.ts:6#getDisplayName
pub fn p_getDisplayName_getDisplayName(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_getDisplayName_getDisplayName(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_WrappedComponent = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_1 = crate::rt::Lv::of(member_lit(v_WrappedComponent, "displayName")?);
    let mut v_t_2 = crate::rt::Lv::of((if (truthy(&*v_t_1)) { v_t_1.clone() } else { member_lit(v_WrappedComponent, "name")? }));
    return Ok((if (truthy(&*v_t_2)) { v_t_2.clone() } else { crate::lit!("Anonymous") }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useDebounceValue (packages/react/src/Utils/useDebounceValue/useDebounceValue.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useDebounceValue/useDebounceValue.ts:14#useDebounceValue
pub fn p_useDebounceValue_useDebounceValue(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let v_debounceTime = args.get(1).unwrap_or(&V::Undef);
    let v_setter = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_timer = crate::rt::Lv::of((adapters::ref_cell(&[V::Undef]) /* state.ref */?));
    let mut v_port_3 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[obj_lit(vec![("changed", V::Bool(false)), ("value", V::Undef)])]) /* state.cell */)?)], "")?);
    let mut v_done_4 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_5 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_4)) {
        crate::rt::put_v(&mut *v_port_6, adapters::loop_port("next", &[v_port_3.clone()], "")?);
        if truthy(&member_lit(&*v_port_6, "done")?) {
            crate::rt::put_v(&mut *v_done_4, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_5, member_lit(&*v_port_6, "value")?);
        }
    }
    let mut v_bounceVal = crate::rt::Lv::of(v_part_5.clone());
    let mut v_part_7 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_4)) {
        crate::rt::put_v(&mut *v_port_8, adapters::loop_port("next", &[v_port_3.clone()], "")?);
        if truthy(&member_lit(&*v_port_8, "done")?) {
            crate::rt::put_v(&mut *v_done_4, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_7, member_lit(&*v_port_8, "value")?);
        }
    }
    let mut v_setBounceVal = crate::rt::Lv::of(v_part_7.clone());
    if truthy(&not(&*v_done_4)) {
        crate::rt::put_v(&mut *v_port_9, adapters::port("js.iteratorClose", &[v_port_3.clone()], "")?);
    }
    let mut v_called_11 = crate::rt::Lv::of(call_text(&(p_useDebounceValue_useIsomorphicLayoutEffect_value(&[], &[])?), &[proc_value(p_useDebounceValue_useDebounceValue_lambda_62, vec![v_setBounceVal.clone(), (*v_value).clone(), v_timer.clone()], ""), arr(vec![(*v_value).clone(), v_timer.clone()])], "fn_10")?);
    let mut v_port_12 = crate::rt::Lv::of(adapters::effect(&[proc_value(p_useDebounceValue_useDebounceValue_lambda_63, vec![v_bounceVal.clone(), v_timer.clone(), (*v_setter).clone(), (*v_debounceTime).clone()], ""), arr(vec![v_bounceVal.clone(), v_setBounceVal.clone(), (*v_debounceTime).clone(), v_timer.clone(), (*v_setter).clone()])]) /* effect.after-commit */?);
    let mut v_bubbleBounce = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_useDebounceValue_useDebounceValue_lambda_64, vec![v_bounceVal.clone(), v_timer.clone(), (*v_setter).clone()], ""), arr(vec![(*v_setter).clone(), v_bounceVal.clone()])]) /* state.derived-function */?));
    let mut v_changeBounceVal = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_useDebounceValue_useDebounceValue_lambda_65, vec![v_setBounceVal.clone()], ""), arr(vec![v_setBounceVal.clone()])]) /* state.derived-function */?));
    return Ok(obj_lit(vec![("bubbleBounce", v_bubbleBounce.clone()), ("bounceVal", v_bounceVal.clone()), ("setBounceVal", v_setBounceVal.clone()), ("changeBounceVal", v_changeBounceVal.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useImmutable_useImmutable (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useImmutable_useImmutable(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useImmutable_useImmutable(bound, a_0)); }
    let v_value: &V = a_0;
    let mut v_currentState = crate::rt::Lv::of((adapters::ref_cell(&[(*v_value).clone()]) /* state.ref */?));
    if !(truthy(&(p_isEqual_isEqual(&[], &[member_lit(&*v_currentState, "current")?, (*v_value).clone()])?))) {
        let _ = put(&*v_currentState, &crate::lit!("current"), (*v_value).clone()).map(|_| V::Null)?;
    }
    return Ok(member_lit(&*v_currentState, "current")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useImmutable (packages/react/src/Utils/useImmutable/useImmutable.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useImmutable/useImmutable.ts:9#useImmutable
pub fn p_useImmutable_useImmutable(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_useImmutable_useImmutable(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let mut v_currentState = crate::rt::Lv::of((adapters::ref_cell(&[(*v_value).clone()]) /* state.ref */?));
    if !(truthy(&(p_isEqual_isEqual(&[], &[member_lit(&*v_currentState, "current")?, (*v_value).clone()])?))) {
        let _ = put(&*v_currentState, &crate::lit!("current"), (*v_value).clone()).map(|_| V::Null)?;
    }
    return Ok(member_lit(&*v_currentState, "current")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useMemoObject_useMemoObject (&std::rc::Rc<R_SchemaPluginsAdapterschemaPluginsAdapterBuilder_ResourceBindingNext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useMemoObject_useMemoObject(bound: &[V], a_0: &std::rc::Rc<R_SchemaPluginsAdapterschemaPluginsAdapterBuilder_ResourceBindingNext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useMemoObject_useMemoObject(bound, a_0)); }
    let mut t_currentObject: Option<std::rc::Rc<R_SchemaPluginsAdapterschemaPluginsAdapterBuilder_ResourceBindingNext>> = Some(a_0.clone());
    let mut g_currentObject = crate::rt::Lv::undef();
    let mut v_obj = crate::rt::Lv::of((adapters::ref_cell(&[(match &t_currentObject { Some(r) => r.to_v(), None => g_currentObject.clone() })]) /* state.ref */?));
    if !(truthy(&(p_isEqualObjectContents_isEqualObjectContents(&[], &[member_lit(&*v_obj, "current")?, (match &t_currentObject { Some(r) => r.to_v(), None => g_currentObject.clone() }), declared_value(proc_value(p_isEqual_isEqual, vec![], "isEqual"), p_isEqual_isEqual as ProcFn)])?))) {
        let _ = put(&*v_obj, &crate::lit!("current"), (match &t_currentObject { Some(r) => r.to_v(), None => g_currentObject.clone() })).map(|_| V::Null)?;
    }
    return Ok(member_lit(&*v_obj, "current")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useMemoObject (packages/react/src/Utils/useMemoObject/useMemoObject.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useMemoObject/useMemoObject.ts:10#useMemoObject
pub fn p_useMemoObject_useMemoObject(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_SchemaPluginsAdapterschemaPluginsAdapterBuilder_ResourceBindingNext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_useMemoObject_useMemoObject(bound, &a_0);
        }
    }
    let v_currentObject = args.get(0).unwrap_or(&V::Undef);
    let mut v_obj = crate::rt::Lv::of((adapters::ref_cell(&[(*v_currentObject).clone()]) /* state.ref */?));
    if !(truthy(&(p_isEqualObjectContents_isEqualObjectContents(&[], &[member_lit(&*v_obj, "current")?, (*v_currentObject).clone(), declared_value(proc_value(p_isEqual_isEqual, vec![], "isEqual"), p_isEqual_isEqual as ProcFn)])?))) {
        let _ = put(&*v_obj, &crate::lit!("current"), (*v_currentObject).clone()).map(|_| V::Null)?;
    }
    return Ok(member_lit(&*v_obj, "current")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useMemoWithObject_useMemoWithObject (&V, &std::rc::Rc<R_SchemaPluginsAdapterschemaPluginsAdapterBuilder_ResourceBindingNext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useMemoWithObject_useMemoWithObject(bound: &[V], a_0: &V, a_1: &std::rc::Rc<R_SchemaPluginsAdapterschemaPluginsAdapterBuilder_ResourceBindingNext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useMemoWithObject_useMemoWithObject(bound, a_0, a_1)); }
    let v_factory: &V = a_0;
    let mut t_dependencyObject: Option<std::rc::Rc<R_SchemaPluginsAdapterschemaPluginsAdapterBuilder_ResourceBindingNext>> = Some(a_1.clone());
    let mut g_dependencyObject = crate::rt::Lv::undef();
    let mut v_obj_4 = crate::rt::Lv::undef();
    let mut v_obj_5 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_obj = crate::rt::Lv::of((adapters::ref_cell(&[obj_lit(vec![("last", V::Undef), ("memoized", V::Undef)])]) /* state.ref */?));
    let mut v_t_3 = crate::rt::Lv::of(not(&V::Bool(truthy(&member_lit(&member_lit(&*v_obj, "current")?, "last")?))));
    if truthy(&not(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, not(&V::Bool(truthy(&(p_isEqualObjectContents_isEqualObjectContents(&[], &[member_lit(&member_lit(&*v_obj, "current")?, "last")?, (match &t_dependencyObject { Some(r) => r.to_v(), None => g_dependencyObject.clone() }), declared_value(proc_value(p_isEqual_isEqual, vec![], "isEqual"), p_isEqual_isEqual as ProcFn)])?)))));
    }
    if (truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_obj_4, member_lit(&*v_obj, "current")?);
        let _ = put(&*v_obj_4, &crate::lit!("last"), (match &t_dependencyObject { Some(r) => r.to_v(), None => g_dependencyObject.clone() })).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_obj_5, member_lit(&*v_obj, "current")?);
        crate::rt::put_v(&mut *v_called_6, call_text(&v_factory, &[], "factory")?);
        let _ = put(&*v_obj_5, &crate::lit!("memoized"), v_called_6.clone()).map(|_| V::Null)?;
    }
    return Ok(member_lit(&member_lit(&*v_obj, "current")?, "memoized")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useMemoWithObject (packages/react/src/Utils/useMemoWithObject/useMemoWithObject.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useMemoWithObject/useMemoWithObject.ts:12#useMemoWithObject
pub fn p_useMemoWithObject_useMemoWithObject(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = Some(args.get(0).unwrap_or(&V::Undef).clone()) else { break 'typed; };
            let Some(a_1) = R_SchemaPluginsAdapterschemaPluginsAdapterBuilder_ResourceBindingNext::from_v(args.get(1).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_useMemoWithObject_useMemoWithObject(bound, &a_0, &a_1);
        }
    }
    let v_factory = args.get(0).unwrap_or(&V::Undef);
    let v_dependencyObject = args.get(1).unwrap_or(&V::Undef);
    let mut v_obj_4 = crate::rt::Lv::undef();
    let mut v_obj_5 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_obj = crate::rt::Lv::of((adapters::ref_cell(&[obj_lit(vec![("last", V::Undef), ("memoized", V::Undef)])]) /* state.ref */?));
    let mut v_t_3 = crate::rt::Lv::of(not(&V::Bool(truthy(&member_lit(&member_lit(&*v_obj, "current")?, "last")?))));
    if truthy(&not(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, not(&V::Bool(truthy(&(p_isEqualObjectContents_isEqualObjectContents(&[], &[member_lit(&member_lit(&*v_obj, "current")?, "last")?, (*v_dependencyObject).clone(), declared_value(proc_value(p_isEqual_isEqual, vec![], "isEqual"), p_isEqual_isEqual as ProcFn)])?)))));
    }
    if (truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_obj_4, member_lit(&*v_obj, "current")?);
        let _ = put(&*v_obj_4, &crate::lit!("last"), (*v_dependencyObject).clone()).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_obj_5, member_lit(&*v_obj, "current")?);
        crate::rt::put_v(&mut *v_called_6, call_text(v_factory, &[], "factory")?);
        let _ = put(&*v_obj_5, &crate::lit!("memoized"), v_called_6.clone()).map(|_| V::Null)?;
    }
    return Ok(member_lit(&member_lit(&*v_obj, "current")?, "memoized")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ValidityReporter_ValidityReporter (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ValidityReporter_ValidityReporter(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ValidityReporter_ValidityReporter(bound, a_0)); }
    let v_props: &V = a_0;
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_2 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[V::Bool(false)]) /* state.cell */)?)], "")?);
    let mut v_done_3 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_4 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_3)) {
        crate::rt::put_v(&mut *v_port_5, adapters::loop_port("next", &[v_port_2.clone()], "")?);
        if truthy(&member_lit(&*v_port_5, "done")?) {
            crate::rt::put_v(&mut *v_done_3, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_4, member_lit(&*v_port_5, "value")?);
        }
    }
    let mut v_customError = crate::rt::Lv::of(v_part_4.clone());
    let mut v_part_6 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_3)) {
        crate::rt::put_v(&mut *v_port_7, adapters::loop_port("next", &[v_port_2.clone()], "")?);
        if truthy(&member_lit(&*v_port_7, "done")?) {
            crate::rt::put_v(&mut *v_done_3, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_6, member_lit(&*v_port_7, "value")?);
        }
    }
    let mut v_setCustomError = crate::rt::Lv::of(v_part_6.clone());
    if truthy(&not(&*v_done_3)) {
        crate::rt::put_v(&mut *v_port_8, adapters::port("js.iteratorClose", &[v_port_2.clone()], "")?);
    }
    let mut v_check_9 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("onChange"), &crate::lit!("props"))?);
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_props, "onChange")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_props, "showValidity")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_props, "storeKeys")?));
    let mut v_valid = crate::rt::Lv::of((member_lit(v_props, "valid")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_props, "errors")?));
    let mut v_Next = crate::rt::Lv::of((member_lit(v_props, "Next")?));
    let mut v_errorsRef = crate::rt::Lv::of((p_useImmutable_useImmutable(&[], &[v_errors.clone()])?));
    let mut v_t_17 = crate::rt::Lv::of(not(&V::Bool(truthy(&*v_customError))));
    let mut v_realValid = crate::rt::Lv::of((if truthy(&*v_t_17) { v_valid.clone() } else { v_t_17.clone() }));
    let mut v_port_18 = crate::rt::Lv::of(adapters::effect(&[proc_value(p_ValidityReporter_ValidityReporter_lambda_66, vec![v_onChange.clone(), v_storeKeys.clone(), v_realValid.clone(), v_errorsRef.clone()], ""), arr(vec![v_realValid.clone(), v_errorsRef.clone(), v_onChange.clone(), v_storeKeys.clone()])]) /* effect.after-commit */?);
    let mut v_port_19 = crate::rt::Lv::of(adapters::effect(&[proc_value(p_ValidityReporter_ValidityReporter_lambda_67, vec![v_onChange.clone(), v_storeKeys.clone()], ""), arr(vec![v_onChange.clone(), v_storeKeys.clone()])]) /* effect.after-commit */?);
    return Ok((adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_then(&[(*v_props).clone()], vec![("valid", v_valid.clone()), ("showValidity", v_showValidity.clone()), ("setCustomError", v_setCustomError.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ValidityReporter (packages/react/src/ValidityReporter/ValidityReporter.tsx)
/// @origin @ui-schema/react@0.0.0/ValidityReporter/ValidityReporter.tsx:5#ValidityReporter
pub fn p_ValidityReporter_ValidityReporter(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ValidityReporter_ValidityReporter(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_2 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[V::Bool(false)]) /* state.cell */)?)], "")?);
    let mut v_done_3 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_4 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_3)) {
        crate::rt::put_v(&mut *v_port_5, adapters::loop_port("next", &[v_port_2.clone()], "")?);
        if truthy(&member_lit(&*v_port_5, "done")?) {
            crate::rt::put_v(&mut *v_done_3, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_4, member_lit(&*v_port_5, "value")?);
        }
    }
    let mut v_customError = crate::rt::Lv::of(v_part_4.clone());
    let mut v_part_6 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_3)) {
        crate::rt::put_v(&mut *v_port_7, adapters::loop_port("next", &[v_port_2.clone()], "")?);
        if truthy(&member_lit(&*v_port_7, "done")?) {
            crate::rt::put_v(&mut *v_done_3, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_6, member_lit(&*v_port_7, "value")?);
        }
    }
    let mut v_setCustomError = crate::rt::Lv::of(v_part_6.clone());
    if truthy(&not(&*v_done_3)) {
        crate::rt::put_v(&mut *v_port_8, adapters::port("js.iteratorClose", &[v_port_2.clone()], "")?);
    }
    let mut v_check_9 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("onChange"), &crate::lit!("props"))?);
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_props, "onChange")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_props, "showValidity")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_props, "storeKeys")?));
    let mut v_valid = crate::rt::Lv::of((member_lit(v_props, "valid")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_props, "errors")?));
    let mut v_Next = crate::rt::Lv::of((member_lit(v_props, "Next")?));
    let mut v_errorsRef = crate::rt::Lv::of((p_useImmutable_useImmutable(&[], &[v_errors.clone()])?));
    let mut v_t_17 = crate::rt::Lv::of(not(&V::Bool(truthy(&*v_customError))));
    let mut v_realValid = crate::rt::Lv::of((if truthy(&*v_t_17) { v_valid.clone() } else { v_t_17.clone() }));
    let mut v_port_18 = crate::rt::Lv::of(adapters::effect(&[proc_value(p_ValidityReporter_ValidityReporter_lambda_66, vec![v_onChange.clone(), v_storeKeys.clone(), v_realValid.clone(), v_errorsRef.clone()], ""), arr(vec![v_realValid.clone(), v_errorsRef.clone(), v_onChange.clone(), v_storeKeys.clone()])]) /* effect.after-commit */?);
    let mut v_port_19 = crate::rt::Lv::of(adapters::effect(&[proc_value(p_ValidityReporter_ValidityReporter_lambda_67, vec![v_onChange.clone(), v_storeKeys.clone()], ""), arr(vec![v_onChange.clone(), v_storeKeys.clone()])]) /* effect.after-commit */?);
    return Ok((adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_then(&[(*v_props).clone()], vec![("valid", v_valid.clone()), ("showValidity", v_showValidity.clone()), ("setCustomError", v_setCustomError.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of NextPlugin_useNext (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_NextPlugin_useNext(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_NextPlugin_useNext(bound, a_0, a_1)); }
    let v_WidgetRenderer: &V = a_0;
    let v_widgetPlugins: &V = a_1;
    return Ok((adapters::derived(&[proc_value(p_NextPlugin_useNext_lambda_68, vec![(*v_WidgetRenderer).clone(), (*v_widgetPlugins).clone()], ""), arr(vec![(*v_WidgetRenderer).clone(), (*v_widgetPlugins).clone()])]) /* state.derived */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useNext (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:43#useNext
pub fn p_NextPlugin_useNext(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_NextPlugin_useNext(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_WidgetRenderer = args.get(0).unwrap_or(&V::Undef);
    let v_widgetPlugins = args.get(1).unwrap_or(&V::Undef);
    return Ok((adapters::derived(&[proc_value(p_NextPlugin_useNext_lambda_68, vec![(*v_WidgetRenderer).clone(), (*v_widgetPlugins).clone()], ""), arr(vec![(*v_WidgetRenderer).clone(), (*v_widgetPlugins).clone()])]) /* state.derived */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of NextPlugin_makeNext (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_NextPlugin_makeNext(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_NextPlugin_makeNext(bound, a_0, a_1)); }
    let v_WidgetRenderer: &V = a_0;
    let mut v_widgetPlugins = a_1.clone();
    let mut v_i_3 = crate::rt::Lv::undef();
    let mut v_widgetPlugin = crate::rt::Lv::undef();
    let mut v_Next = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_NextNextComponent = crate::rt::Lv::undef();
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_name = crate::rt::Lv::undef();
    let mut v_Component = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut t_scope_1: Option<std::rc::Rc<R_NextPluginmakeNext>> = None;
    let mut g_scope_1 = crate::rt::Lv::undef();
    let mut t_WidgetRendererNext: Option<std::rc::Rc<R_NextPluginmakeNext_IndexNamePlugin>> = None;
    let mut g_WidgetRendererNext = crate::rt::Lv::undef();
    t_scope_1 = Some({ let mut r: R_NextPluginmakeNext = R_NextPluginmakeNext { ..Default::default() }; std::rc::Rc::new(r) });
    let mut v_First = crate::rt::Lv::undef();
    t_WidgetRendererNext = Some({ let s0 = ((if (truthy(&(if ((strict_eq(&v_widgetPlugins, &V::Null)) || matches!(v_widgetPlugins, V::Undef)) { V::Undef } else { member_lit(&v_widgetPlugins, "length")? }))) { arith("sub", &member_lit(&v_widgetPlugins, "length")?, &n(1.0_f64))? } else { n(0.0_f64) })); let s1 = crate::lit!("$WidgetRenderer"); let s2 = v_WidgetRenderer.clone(); let s3 = V::Null; let mut r: R_NextPluginmakeNext_IndexNamePlugin = R_NextPluginmakeNext_IndexNamePlugin { f_index: Some(s0), f_name: Some(s1), f_plugin: Some(s3), f_Component: Some(s2), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 3, 2]), ..Default::default() }; std::rc::Rc::new(r) });
    if ((truthy(&v_widgetPlugins)) && truthy(&compare("gt", &member_lit(&v_widgetPlugins, "length")?, &n(0.0_f64))?)) {
        crate::rt::put_v(&mut *v_i_3, arith("sub", &member_lit(&v_widgetPlugins, "length")?, &n(1.0_f64))?);
        while (true) {
            if truthy(&not(&(match (&*v_i_3,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) >= 0.0_f64)), _ => compare("ge", &*v_i_3, &n(0.0_f64))? }))) {
            } else {
                crate::rt::put_v(&mut *v_widgetPlugin, member(&v_widgetPlugins, &*v_i_3)?);
                crate::rt::put_v(&mut *v_Next, v_widgetPlugin.clone());
                crate::rt::put_v(&mut *v_t_5, v_First.clone());
                if !(truthy(&*v_t_5)) {
                    crate::rt::put_v(&mut *v_t_4, (match &t_WidgetRendererNext { Some(r) => r.f_Component.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_WidgetRendererNext, "Component")? }));
                    crate::rt::put_v(&mut *v_t_5, merge_then(&[(match &t_WidgetRendererNext { Some(r) => r.to_v(), None => g_WidgetRendererNext.clone() })], vec![("Component", (if (truthy(&*v_t_4)) { v_t_4.clone() } else { proc_value(p_NextPlugin_makeNext_lambda_69, vec![v_i_3.clone()], "") }))])?);
                }
                crate::rt::put_v(&mut *v_NextNextComponent, v_t_5.clone());
                crate::rt::put_v(&mut *v_r_6, p_getDisplayName_getDisplayName(&[], &[v_Next.clone()])?);
                crate::rt::put_v(&mut *v_name, (if (truthy(&*v_r_6)) { v_r_6.clone() } else { add(&crate::lit!("Plugin"), &string_of(&*v_i_3)?)? }));
                crate::rt::put_v(&mut *v_Component, proc_value(p_NextPlugin_makeNext_lambda_70, vec![v_Next.clone(), v_NextNextComponent.clone()], "Component"));
                let _ = put(&*v_Component, &crate::lit!("displayName"), add(&add(&crate::lit!("WidgetPlugin("), &string_of(&*v_name)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
                crate::rt::put_v(&mut *v_First, obj_lit(vec![("Component", v_Component.clone()), ("plugin", v_widgetPlugin.clone()), ("name", v_name.clone()), ("index", v_i_3.clone())]));
                *v_i_3 = decrement(&to_numeric(&*v_i_3)?)?;
                continue;
            }
            break;
        }
    }
    if !(truthy(&*v_First)) {
        crate::rt::put_v(&mut *v_t_7, (match &t_WidgetRendererNext { Some(r) => r.f_Component.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_WidgetRendererNext, "Component")? }));
        crate::rt::put_v(&mut *v_First, merge_then(&[(match &t_WidgetRendererNext { Some(r) => r.to_v(), None => g_WidgetRendererNext.clone() })], vec![("Component", (if (truthy(&*v_t_7)) { v_t_7.clone() } else { crate::rt::with_typed(proc_value(p_NextPlugin_makeNext_lambda_71, vec![], ""), 2876370679, t_NextPlugin_makeNext_lambda_71 as usize) }))])?);
    }
    return Ok(v_First.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// makeNext (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:52#makeNext
pub fn p_NextPlugin_makeNext(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_NextPlugin_makeNext(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_WidgetRenderer = args.get(0).unwrap_or(&V::Undef);
    let v_widgetPlugins = args.get(1).unwrap_or(&V::Undef);
    let mut v_i_3 = crate::rt::Lv::undef();
    let mut v_widgetPlugin = crate::rt::Lv::undef();
    let mut v_Next = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_NextNextComponent = crate::rt::Lv::undef();
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_name = crate::rt::Lv::undef();
    let mut v_Component = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let mut v_First = crate::rt::Lv::undef();
    let mut v_WidgetRendererNext = crate::rt::Lv::of(obj_lit(vec![("index", ((if (truthy(&(if ((strict_eq(v_widgetPlugins, &V::Null)) || truthy(&is_undefined(v_widgetPlugins))) { V::Undef } else { member_lit(v_widgetPlugins, "length")? }))) { arith("sub", &member_lit(v_widgetPlugins, "length")?, &n(1.0_f64))? } else { n(0.0_f64) }))), ("name", crate::lit!("$WidgetRenderer")), ("Component", (*v_WidgetRenderer).clone()), ("plugin", V::Null)]));
    if ((truthy(v_widgetPlugins)) && truthy(&compare("gt", &member_lit(v_widgetPlugins, "length")?, &n(0.0_f64))?)) {
        crate::rt::put_v(&mut *v_i_3, arith("sub", &member_lit(v_widgetPlugins, "length")?, &n(1.0_f64))?);
        while (true) {
            if truthy(&not(&(match (&*v_i_3,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) >= 0.0_f64)), _ => compare("ge", &*v_i_3, &n(0.0_f64))? }))) {
            } else {
                crate::rt::put_v(&mut *v_widgetPlugin, member(v_widgetPlugins, &*v_i_3)?);
                crate::rt::put_v(&mut *v_Next, v_widgetPlugin.clone());
                crate::rt::put_v(&mut *v_t_5, v_First.clone());
                if !(truthy(&*v_t_5)) {
                    crate::rt::put_v(&mut *v_t_4, member_lit(&*v_WidgetRendererNext, "Component")?);
                    crate::rt::put_v(&mut *v_t_5, merge_then(&[v_WidgetRendererNext.clone()], vec![("Component", (if (truthy(&*v_t_4)) { v_t_4.clone() } else { proc_value(p_NextPlugin_makeNext_lambda_69, vec![v_i_3.clone()], "") }))])?);
                }
                crate::rt::put_v(&mut *v_NextNextComponent, v_t_5.clone());
                crate::rt::put_v(&mut *v_r_6, p_getDisplayName_getDisplayName(&[], &[v_Next.clone()])?);
                crate::rt::put_v(&mut *v_name, (if (truthy(&*v_r_6)) { v_r_6.clone() } else { add(&crate::lit!("Plugin"), &string_of(&*v_i_3)?)? }));
                crate::rt::put_v(&mut *v_Component, proc_value(p_NextPlugin_makeNext_lambda_70, vec![v_Next.clone(), v_NextNextComponent.clone()], "Component"));
                let _ = put(&*v_Component, &crate::lit!("displayName"), add(&add(&crate::lit!("WidgetPlugin("), &string_of(&*v_name)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
                crate::rt::put_v(&mut *v_First, obj_lit(vec![("Component", v_Component.clone()), ("plugin", v_widgetPlugin.clone()), ("name", v_name.clone()), ("index", v_i_3.clone())]));
                *v_i_3 = decrement(&to_numeric(&*v_i_3)?)?;
                continue;
            }
            break;
        }
    }
    if !(truthy(&*v_First)) {
        crate::rt::put_v(&mut *v_t_7, member_lit(&*v_WidgetRendererNext, "Component")?);
        crate::rt::put_v(&mut *v_First, merge_then(&[v_WidgetRendererNext.clone()], vec![("Component", (if (truthy(&*v_t_7)) { v_t_7.clone() } else { crate::rt::with_typed(proc_value(p_NextPlugin_makeNext_lambda_71, vec![], ""), 2876370679, t_NextPlugin_makeNext_lambda_71 as usize) }))])?);
    }
    return Ok(v_First.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of NextPlugin_NextPlugin (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_NextPlugin_NextPlugin(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_NextPlugin_NextPlugin(bound, a_0)); }
    let v_props: &V = a_0;
    return Ok((adapters::port("framework.element", &[member_lit(&(member_lit(v_props, "Next")?), "Component")?, merge_list(&[(*v_props).clone()])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// NextPlugin (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:111#NextPlugin
pub fn p_NextPlugin_NextPlugin(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_NextPlugin_NextPlugin(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    return Ok((adapters::port("framework.element", &[member_lit(&(member_lit(v_props, "Next")?), "Component")?, merge_list(&[(*v_props).clone()])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NextPluginMemo (made once)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:116#NextPluginMemo (made once)
pub fn p_NextPlugin_NextPluginMemo_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("NextPlugin_NextPluginMemo_value"))?) {
        return Ok(property(&v_app, &crate::lit!("NextPlugin_NextPluginMemo_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_1, p_memo_memo(&[], &[declared_value(crate::rt::with_typed(proc_value(p_NextPlugin_NextPlugin, vec![], "NextPlugin"), 2209869151, t_NextPlugin_NextPlugin as usize), p_NextPlugin_NextPlugin as ProcFn)])?);
        let _ = put(&v_app, &crate::lit!("NextPlugin_NextPluginMemo_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("NextPlugin_NextPluginMemo_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetEngineErrorBoundary.getDerivedStateFromError (packages/react/src/WidgetEngine/WidgetEngineErrorBoundary.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/WidgetEngineErrorBoundary.tsx:16#WidgetEngineErrorBoundary.getDerivedStateFromError
pub fn p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_static_getDerivedStateFromError(bound: &[V], args: &[V]) -> R {
    let v_error_ = args.get(0).unwrap_or(&V::Undef);
    return Ok(obj_lit(vec![("error", (*v_error_).clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetEngineErrorBoundary.componentDidCatch (packages/react/src/WidgetEngine/WidgetEngineErrorBoundary.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/WidgetEngineErrorBoundary.tsx:20#WidgetEngineErrorBoundary.componentDidCatch
pub fn p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_componentDidCatch(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    let v_error_ = args.get(1).unwrap_or(&V::Undef);
    let v_info = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("js.console.error", &[(*v_error_).clone(), (*v_info).clone()], "console.error")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetEngineErrorBoundary.render (packages/react/src/WidgetEngine/WidgetEngineErrorBoundary.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/WidgetEngineErrorBoundary.tsx:24#WidgetEngineErrorBoundary.render
pub fn p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_render(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    if (truthy(&member_lit(&member_lit(v_this, "state")?, "error")?)) {
        return Ok((adapters::element((member_lit(&member_lit(v_this, "props")?, "FallbackComponent")?), &[("error", member_lit(&member_lit(v_this, "state")?, "error")?), ("type", member_lit(&member_lit(v_this, "props")?, "type")?), ("widget", member_lit(&member_lit(v_this, "props")?, "widget")?), ("storeKeys", member_lit(&member_lit(v_this, "props")?, "storeKeys")?)], &[], "")?));
    } else {
        return Ok(member_lit(&member_lit(v_this, "props")?, "children")?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetEngineErrorBoundary (a new one)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/WidgetEngineErrorBoundary.tsx:6#WidgetEngineErrorBoundary (a new one)
pub fn p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_init(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    let _ = put(v_this, &crate::lit!("state"), obj_lit(vec![("error", V::Null)])).map(|_| V::Null)?;
    return Ok((*v_this).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetRenderer_WidgetRenderer (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetRenderer_WidgetRenderer(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetRenderer_WidgetRenderer(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_t_26 = crate::rt::Lv::undef();
    let mut v_t_25 = crate::rt::Lv::undef();
    let mut v_t_24 = crate::rt::Lv::undef();
    let mut v_NoWidget = crate::rt::Lv::undef();
    let mut v_t_30 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_internalValue = crate::rt::Lv::of((member_lit(v_arg_0, "internalValue")?));
    let mut v_WidgetOverride = crate::rt::Lv::of((member_lit(v_arg_0, "WidgetOverride")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_onErrors = crate::rt::Lv::of((member_lit(v_arg_0, "onErrors")?));
    let mut v_Next = crate::rt::Lv::of((member_lit(v_arg_0, "Next")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("value"), crate::lit!("internalValue"), crate::lit!("WidgetOverride"), crate::lit!("errors"), crate::lit!("onErrors"), crate::lit!("Next")])], "")?));
    let mut v_check_9 = crate::rt::Lv::of(destructure(&*v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(&*v_props, "schema")?));
    let mut v_binding = crate::rt::Lv::of((member_lit(&*v_props, "binding")?));
    let mut v_isVirtual = crate::rt::Lv::of((member_lit(&*v_props, "isVirtual")?));
    let mut v_currentErrors = crate::rt::Lv::of((p_useImmutable_useImmutable(&[], &[v_errors.clone()])?));
    let mut v_port_14 = crate::rt::Lv::of(adapters::effect(&[proc_value(p_WidgetRenderer_WidgetRenderer_lambda_72, vec![v_onErrors.clone(), v_currentErrors.clone()], ""), arr(vec![v_onErrors.clone(), v_currentErrors.clone()])]) /* effect.after-commit */?);
    let mut v_schemaType = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("type"), &crate::lit!("type"), "schema.get")?));
    let mut v_widgetName = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("widget"), &crate::lit!("widget"), "schema.get")?));
    let mut v_port_17 = crate::rt::Lv::of(adapters::derived(&[proc_value(p_WidgetRenderer_WidgetRenderer_lambda_73, vec![v_isVirtual.clone(), v_binding.clone(), v_WidgetOverride.clone(), v_widgetName.clone(), v_schemaType.clone()], ""), arr(vec![v_WidgetOverride.clone(), (if ((strict_eq(&*v_binding, &V::Null)) || matches!(*v_binding, V::Undef)) { V::Undef } else { member_lit(&*v_binding, "VirtualRenderer")? }), (if ((strict_eq(&*v_binding, &V::Null)) || matches!(*v_binding, V::Undef)) { V::Undef } else { member_lit(&*v_binding, "matchWidget")? }), (if ((strict_eq(&*v_binding, &V::Null)) || matches!(*v_binding, V::Undef)) { V::Undef } else { member_lit(&*v_binding, "widgets")? }), v_isVirtual.clone(), v_schemaType.clone(), v_widgetName.clone()])]) /* state.derived */?);
    let mut v_check_18 = crate::rt::Lv::of(destructure(&*v_port_17, &crate::lit!("Widget"), &V::Null)?);
    let mut v_Widget = crate::rt::Lv::of((member_lit(&*v_port_17, "Widget")?));
    let mut v_error_ = crate::rt::Lv::of((member_lit(&*v_port_17, "error")?));
    let mut v_t_27 = crate::rt::Lv::of({ let t = V::Bool(false); if truthy(&t) { not(&V::Bool(truthy(&*v_isVirtual))) } else { t } });
    if truthy(&*v_t_27) {
        crate::rt::put_v(&mut *v_t_26, { let t = V::Bool(strict_eq(&*v_schemaType, &crate::lit!("array"))); if truthy(&t) { t } else { V::Bool(strict_eq(&*v_schemaType, &crate::lit!("object"))) } });
        if truthy(&not(&*v_t_26)) {
            crate::rt::put_v(&mut *v_t_25, (adapters::is_list_of(&*v_schemaType)?));
            if (truthy(&*v_t_25)) {
                crate::rt::put_v(&mut *v_t_24, V::Bool(!strict_eq(&(adapters::lib_method("immutable.indexOf", &[v_schemaType.clone(), crate::lit!("array")], "schemaType.indexOf")?), &n(-1.0_f64))));
                if truthy(&not(&*v_t_24)) {
                    crate::rt::put_v(&mut *v_t_24, V::Bool(!strict_eq(&(adapters::lib_method("immutable.indexOf", &[v_schemaType.clone(), crate::lit!("object")], "schemaType.indexOf")?), &n(-1.0_f64))));
                }
                crate::rt::put_v(&mut *v_t_25, v_t_24.clone());
            }
            crate::rt::put_v(&mut *v_t_26, v_t_25.clone());
        }
        crate::rt::put_v(&mut *v_t_27, v_t_26.clone());
    }
    let mut v_noExtractValue = crate::rt::Lv::of(v_t_27.clone());
    if (truthy(&*v_error_)) {
        crate::rt::put_v(&mut *v_NoWidget, (if ((strict_eq(&*v_binding, &V::Null)) || matches!(*v_binding, V::Undef)) { V::Undef } else { member_lit(&*v_binding, "NoWidget")? }));
        if (truthy(&*v_NoWidget)) {
            return Ok((adapters::element(v_NoWidget.clone(), &[("storeKeys", member_lit(&*v_props, "storeKeys")?), ("scope", member_lit(&*v_error_, "scope")?), ("widgetId", member_lit(&*v_error_, "widgetId")?)], &[], "")?));
        } else {
            return Ok(V::Null);
        }
    } else {
        if (truthy(&*v_Widget)) {
            crate::rt::put_v(&mut *v_t_30, (adapters::port("framework.element", &[v_Widget.clone(), merge_then(&[v_props.clone()], vec![("value", (if (truthy(&*v_noExtractValue)) { V::Undef } else { v_value.clone() })), ("internalValue", (if (truthy(&*v_noExtractValue)) { V::Undef } else { v_internalValue.clone() })), ("errors", v_currentErrors.clone())])?], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_30, V::Null);
        }
        return Ok(v_t_30.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetRenderer (packages/react/src/WidgetRenderer/WidgetRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetRenderer/WidgetRenderer.tsx:25#WidgetRenderer
pub fn p_WidgetRenderer_WidgetRenderer(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_WidgetRenderer_WidgetRenderer(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_26 = crate::rt::Lv::undef();
    let mut v_t_25 = crate::rt::Lv::undef();
    let mut v_t_24 = crate::rt::Lv::undef();
    let mut v_NoWidget = crate::rt::Lv::undef();
    let mut v_t_30 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_internalValue = crate::rt::Lv::of((member_lit(v_arg_0, "internalValue")?));
    let mut v_WidgetOverride = crate::rt::Lv::of((member_lit(v_arg_0, "WidgetOverride")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_onErrors = crate::rt::Lv::of((member_lit(v_arg_0, "onErrors")?));
    let mut v_Next = crate::rt::Lv::of((member_lit(v_arg_0, "Next")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("value"), crate::lit!("internalValue"), crate::lit!("WidgetOverride"), crate::lit!("errors"), crate::lit!("onErrors"), crate::lit!("Next")])], "")?));
    let mut v_check_9 = crate::rt::Lv::of(destructure(&*v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(&*v_props, "schema")?));
    let mut v_binding = crate::rt::Lv::of((member_lit(&*v_props, "binding")?));
    let mut v_isVirtual = crate::rt::Lv::of((member_lit(&*v_props, "isVirtual")?));
    let mut v_currentErrors = crate::rt::Lv::of((p_useImmutable_useImmutable(&[], &[v_errors.clone()])?));
    let mut v_port_14 = crate::rt::Lv::of(adapters::effect(&[proc_value(p_WidgetRenderer_WidgetRenderer_lambda_72, vec![v_onErrors.clone(), v_currentErrors.clone()], ""), arr(vec![v_onErrors.clone(), v_currentErrors.clone()])]) /* effect.after-commit */?);
    let mut v_schemaType = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("type"), &crate::lit!("type"), "schema.get")?));
    let mut v_widgetName = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("widget"), &crate::lit!("widget"), "schema.get")?));
    let mut v_port_17 = crate::rt::Lv::of(adapters::derived(&[proc_value(p_WidgetRenderer_WidgetRenderer_lambda_73, vec![v_isVirtual.clone(), v_binding.clone(), v_WidgetOverride.clone(), v_widgetName.clone(), v_schemaType.clone()], ""), arr(vec![v_WidgetOverride.clone(), (if ((strict_eq(&*v_binding, &V::Null)) || matches!(*v_binding, V::Undef)) { V::Undef } else { member_lit(&*v_binding, "VirtualRenderer")? }), (if ((strict_eq(&*v_binding, &V::Null)) || matches!(*v_binding, V::Undef)) { V::Undef } else { member_lit(&*v_binding, "matchWidget")? }), (if ((strict_eq(&*v_binding, &V::Null)) || matches!(*v_binding, V::Undef)) { V::Undef } else { member_lit(&*v_binding, "widgets")? }), v_isVirtual.clone(), v_schemaType.clone(), v_widgetName.clone()])]) /* state.derived */?);
    let mut v_check_18 = crate::rt::Lv::of(destructure(&*v_port_17, &crate::lit!("Widget"), &V::Null)?);
    let mut v_Widget = crate::rt::Lv::of((member_lit(&*v_port_17, "Widget")?));
    let mut v_error_ = crate::rt::Lv::of((member_lit(&*v_port_17, "error")?));
    let mut v_t_27 = crate::rt::Lv::of({ let t = V::Bool(false); if truthy(&t) { not(&V::Bool(truthy(&*v_isVirtual))) } else { t } });
    if truthy(&*v_t_27) {
        crate::rt::put_v(&mut *v_t_26, { let t = V::Bool(strict_eq(&*v_schemaType, &crate::lit!("array"))); if truthy(&t) { t } else { V::Bool(strict_eq(&*v_schemaType, &crate::lit!("object"))) } });
        if truthy(&not(&*v_t_26)) {
            crate::rt::put_v(&mut *v_t_25, (adapters::is_list_of(&*v_schemaType)?));
            if (truthy(&*v_t_25)) {
                crate::rt::put_v(&mut *v_t_24, V::Bool(!strict_eq(&(adapters::lib_method("immutable.indexOf", &[v_schemaType.clone(), crate::lit!("array")], "schemaType.indexOf")?), &n(-1.0_f64))));
                if truthy(&not(&*v_t_24)) {
                    crate::rt::put_v(&mut *v_t_24, V::Bool(!strict_eq(&(adapters::lib_method("immutable.indexOf", &[v_schemaType.clone(), crate::lit!("object")], "schemaType.indexOf")?), &n(-1.0_f64))));
                }
                crate::rt::put_v(&mut *v_t_25, v_t_24.clone());
            }
            crate::rt::put_v(&mut *v_t_26, v_t_25.clone());
        }
        crate::rt::put_v(&mut *v_t_27, v_t_26.clone());
    }
    let mut v_noExtractValue = crate::rt::Lv::of(v_t_27.clone());
    if (truthy(&*v_error_)) {
        crate::rt::put_v(&mut *v_NoWidget, (if ((strict_eq(&*v_binding, &V::Null)) || matches!(*v_binding, V::Undef)) { V::Undef } else { member_lit(&*v_binding, "NoWidget")? }));
        if (truthy(&*v_NoWidget)) {
            return Ok((adapters::element(v_NoWidget.clone(), &[("storeKeys", member_lit(&*v_props, "storeKeys")?), ("scope", member_lit(&*v_error_, "scope")?), ("widgetId", member_lit(&*v_error_, "widgetId")?)], &[], "")?));
        } else {
            return Ok(V::Null);
        }
    } else {
        if (truthy(&*v_Widget)) {
            crate::rt::put_v(&mut *v_t_30, (adapters::port("framework.element", &[v_Widget.clone(), merge_then(&[v_props.clone()], vec![("value", (if (truthy(&*v_noExtractValue)) { V::Undef } else { v_value.clone() })), ("internalValue", (if (truthy(&*v_noExtractValue)) { V::Undef } else { v_internalValue.clone() })), ("errors", v_currentErrors.clone())])?], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_30, V::Null);
        }
        return Ok(v_t_30.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of CombiningHandler_CombiningHandler (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_CombiningHandler_CombiningHandler(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_CombiningHandler_CombiningHandler(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("Next"), &V::Null)?);
    let mut v_Next = crate::rt::Lv::of((member_lit(v_arg_0, "Next")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("Next")])], "")?));
    let mut v_check_4 = crate::rt::Lv::of(destructure(&*v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_baseSchema = crate::rt::Lv::of((member_lit(&*v_props, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(&*v_props, "value")?));
    let mut v_schema = crate::rt::Lv::of((p_useSchemaCombine_useSchemaCombine(&[], &[member_lit(&*v_props, "validate")?, v_baseSchema.clone(), v_value.clone()])?));
    return Ok((adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_then(&[v_props.clone()], vec![("schema", v_schema.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// CombiningHandler (packages/react/src/CombiningHandler/CombiningHandler.tsx)
/// @origin @ui-schema/react@0.0.0/CombiningHandler/CombiningHandler.tsx:9#CombiningHandler
pub fn p_CombiningHandler_CombiningHandler(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_CombiningHandler_CombiningHandler(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("Next"), &V::Null)?);
    let mut v_Next = crate::rt::Lv::of((member_lit(v_arg_0, "Next")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("Next")])], "")?));
    let mut v_check_4 = crate::rt::Lv::of(destructure(&*v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_baseSchema = crate::rt::Lv::of((member_lit(&*v_props, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(&*v_props, "value")?));
    let mut v_schema = crate::rt::Lv::of((p_useSchemaCombine_useSchemaCombine(&[], &[member_lit(&*v_props, "validate")?, v_baseSchema.clone(), v_value.clone()])?));
    return Ok((adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_then(&[v_props.clone()], vec![("schema", v_schema.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// handleSchemaCombine (packages/react/src/CombiningHandler/useSchemaCombine.ts)
/// @origin @ui-schema/react@0.0.0/CombiningHandler/useSchemaCombine.ts:12#handleSchemaCombine
pub fn p_useSchemaCombine_handleSchemaCombine(bound: &[V], args: &[V]) -> R {
    let v_validate = args.get(0).unwrap_or(&V::Undef);
    let v_schema = args.get(1).unwrap_or(&V::Undef);
    let v_value = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_1, &crate::lit!("schema"), (*v_schema).clone()).map(|_| V::Null)?;
    let mut v_allOf = crate::rt::Lv::of((adapters::im_get_slot(&(member_lit(&*v_scope_1, "schema")?), crate::slot!("allOf"), &crate::lit!("allOf"), "schema.get")?));
    if (truthy(&*v_allOf)) {
        crate::rt::put_v(&mut *v_port_3, adapters::walk_direct("immutable.forEach", &v_allOf.clone(), p_useSchemaCombine_handleSchemaCombine_lambda_74, &[(*v_value).clone(), (*v_validate).clone(), v_scope_1.clone()], &[], "allOf.forEach")?);
    }
    return Ok(member_lit(&*v_scope_1, "schema")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useSchemaCombine (packages/react/src/CombiningHandler/useSchemaCombine.ts)
/// @origin @ui-schema/react@0.0.0/CombiningHandler/useSchemaCombine.ts:42#useSchemaCombine
pub fn p_useSchemaCombine_useSchemaCombine(bound: &[V], args: &[V]) -> R {
    let v_validate = args.get(0).unwrap_or(&V::Undef);
    let v_schema = args.get(1).unwrap_or(&V::Undef);
    let v_value = args.get(2).unwrap_or(&V::Undef);
    return Ok((adapters::derived(&[proc_value(p_useSchemaCombine_useSchemaCombine_lambda_75, vec![(*v_validate).clone(), (*v_value).clone(), (*v_schema).clone()], ""), arr(vec![(*v_validate).clone(), (*v_schema).clone(), (*v_value).clone()])]) /* state.derived */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ConditionalHandler_ConditionalHandler (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ConditionalHandler_ConditionalHandler(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ConditionalHandler_ConditionalHandler(bound, a_0)); }
    let v_props: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("value"), &crate::lit!("props"))?);
    let mut v_value = crate::rt::Lv::of((member_lit(v_props, "value")?));
    let mut v_validate = crate::rt::Lv::of((member_lit(v_props, "validate")?));
    let mut v_Next = crate::rt::Lv::of((member_lit(v_props, "Next")?));
    let mut v_check_5 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_props, "schema")?));
    if ((truthy(&((method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("if")], false, false, "schema.get")?)))) && (truthy(&*v_validate))) {
        *v_schema = (p_handleIfElseThen_handleIfElseThen(&[], &[v_schema.clone(), v_value.clone(), v_schema.clone(), obj_lit(vec![("validate", v_validate.clone())])])?);
    }
    return Ok((adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_then(&[(*v_props).clone()], vec![("schema", v_schema.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ConditionalHandler (packages/react/src/ConditionalHandler/ConditionalHandler.tsx)
/// @origin @ui-schema/react@0.0.0/ConditionalHandler/ConditionalHandler.tsx:9#ConditionalHandler
pub fn p_ConditionalHandler_ConditionalHandler(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ConditionalHandler_ConditionalHandler(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("value"), &crate::lit!("props"))?);
    let mut v_value = crate::rt::Lv::of((member_lit(v_props, "value")?));
    let mut v_validate = crate::rt::Lv::of((member_lit(v_props, "validate")?));
    let mut v_Next = crate::rt::Lv::of((member_lit(v_props, "Next")?));
    let mut v_check_5 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_props, "schema")?));
    if ((truthy(&((method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("if")], false, false, "schema.get")?)))) && (truthy(&*v_validate))) {
        *v_schema = (p_handleIfElseThen_handleIfElseThen(&[], &[v_schema.clone(), v_value.clone(), v_schema.clone(), obj_lit(vec![("validate", v_validate.clone())])])?);
    }
    return Ok((adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_then(&[(*v_props).clone()], vec![("schema", v_schema.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of handleIfElseThen_handleIfElseThen (&V, &V, &V, &std::rc::Rc<R_ConditionalHandlerConditionalHandler_Validate>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_handleIfElseThen_handleIfElseThen(bound: &[V], a_0: &V, a_1: &V, a_2: &V, a_3: &std::rc::Rc<R_ConditionalHandlerConditionalHandler_Validate>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_handleIfElseThen_handleIfElseThen(bound, a_0, a_1, a_2, a_3)); }
    let v_schema: &V = a_0;
    let v_value: &V = a_1;
    let mut v_distSchema = a_2.clone();
    let mut t_state: Option<std::rc::Rc<R_ConditionalHandlerConditionalHandler_Validate>> = Some(a_3.clone());
    let mut g_state = crate::rt::Lv::undef();
    let mut v_keyIf = crate::rt::Lv::of((method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("if")], false, false, "schema.get")?));
    let mut v_keyThen = crate::rt::Lv::of((method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("then")], false, false, "schema.get")?));
    let mut v_keyElse = crate::rt::Lv::of((method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("else")], false, false, "schema.get")?));
    if (truthy(&*v_keyIf)) {
        if (truthy(&member_lit(&(((match crate::rt::typed_entry(&(match &t_state { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_state, "validate")? }), 2049390115) { Some((e, b)) => { let ao_a0: &V = &*v_keyIf; if crate::rt::typed_skips(&(match &t_state { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_state, "validate")? }), ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V, &std::rc::Rc<R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey>) -> R>(e) }; t(b, ao_a0, &v_value, &{ let s0 = arr(vec![]); let s1 = arr(vec![]); let s2 = V::Bool(true); let s3 = (match &t_state { Some(r) => r.get_dyn("resource"), None => member_lit(&*g_state, "resource")? }); let mut r: R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey = R_ArrayValidatorvalidateItems_KeywordLocationInstanceLocationInstanceKey { f_keywordLocation: Some(s1), f_instanceLocation: Some(s0), f_instanceKey: None, f_recursive: Some(s2), f_resource: Some(s3), order: crate::rt::order_add(&crate::rt::order_empty(), &[1, 0, 3, 4]), ..Default::default() }; std::rc::Rc::new(r) }) } } None => (match crate::rt::typed_entry(&(match &t_state { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_state, "validate")? }), 591552515) { Some((e, b)) => { let ao_a0: &V = &*v_keyIf; if crate::rt::typed_skips(&(match &t_state { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_state, "validate")? }), ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V, &V) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V, &V) -> R>(e) }; t(b, ao_a0, &v_value) } } None => (match crate::rt::typed_entry(&(match &t_state { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_state, "validate")? }), 2209869151) { Some((e, b)) => { let ao_a0: &V = &*v_keyIf; if crate::rt::typed_skips(&(match &t_state { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_state, "validate")? }), ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V) -> R>(e) }; t(b, ao_a0) } } None => (match crate::rt::typed_entry(&(match &t_state { Some(r) => r.f_validate.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_state, "validate")? }), 2876370679) { Some((e, b)) => { let t: fn(&[V]) -> R = unsafe { std::mem::transmute::<usize, fn(&[V]) -> R>(e) }; t(b) } None => method_call(&(match &t_state { Some(r) => r.to_v(), None => g_state.clone() }), &crate::lit!("validate"), &[v_keyIf.clone(), v_value.clone(), obj_lit(vec![("instanceLocation", arr(vec![])), ("keywordLocation", arr(vec![])), ("recursive", V::Bool(true)), ("resource", (match &t_state { Some(r) => r.get_dyn("resource"), None => member_lit(&*g_state, "resource")? }))])], false, false, "state.validate") }) }) }) })?)), "valid")?)) {
            if (truthy(&*v_keyThen)) {
                v_distSchema = (p_mergeSchema_mergeSchema(&[], &[v_distSchema.clone(), v_keyThen.clone()])?);
            }
        } else if (truthy(&*v_keyElse)) {
            v_distSchema = (p_mergeSchema_mergeSchema(&[], &[v_distSchema.clone(), v_keyElse.clone()])?);
        }
    }
    return Ok(v_distSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// handleIfElseThen (packages/react/src/ConditionalHandler/handleIfElseThen.ts)
/// @origin @ui-schema/react@0.0.0/ConditionalHandler/handleIfElseThen.ts:9#handleIfElseThen
pub fn p_handleIfElseThen_handleIfElseThen(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_3) = R_ConditionalHandlerConditionalHandler_Validate::from_v(args.get(3).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_handleIfElseThen_handleIfElseThen(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), args.get(2).unwrap_or(&V::Undef), &a_3);
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let mut v_distSchema = arg(args, 2);
    let v_state = args.get(3).unwrap_or(&V::Undef);
    let mut v_keyIf = crate::rt::Lv::of((method_call(v_schema, &crate::lit!("get"), &[crate::lit!("if")], false, false, "schema.get")?));
    let mut v_keyThen = crate::rt::Lv::of((method_call(v_schema, &crate::lit!("get"), &[crate::lit!("then")], false, false, "schema.get")?));
    let mut v_keyElse = crate::rt::Lv::of((method_call(v_schema, &crate::lit!("get"), &[crate::lit!("else")], false, false, "schema.get")?));
    if (truthy(&*v_keyIf)) {
        if (truthy(&member_lit(&((method_call(v_state, &crate::lit!("validate"), &[v_keyIf.clone(), (*v_value).clone(), obj_lit(vec![("instanceLocation", arr(vec![])), ("keywordLocation", arr(vec![])), ("recursive", V::Bool(true)), ("resource", member_lit(v_state, "resource")?)])], false, false, "state.validate")?)), "valid")?)) {
            if (truthy(&*v_keyThen)) {
                v_distSchema = (p_mergeSchema_mergeSchema(&[], &[v_distSchema.clone(), v_keyThen.clone()])?);
            }
        } else if (truthy(&*v_keyElse)) {
            v_distSchema = (p_mergeSchema_mergeSchema(&[], &[v_distSchema.clone(), v_keyElse.clone()])?);
        }
    }
    return Ok(v_distSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DefaultHandler_DefaultHandler (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DefaultHandler_DefaultHandler(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DefaultHandler_DefaultHandler(bound, a_0)); }
    let v_props: &V = a_0;
    let mut v_opt_15 = crate::rt::Lv::undef();
    let mut v_opt_19 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_props, "schema")?));
    let mut v_doNotDefault = crate::rt::Lv::of((member_lit(v_props, "doNotDefault")?));
    let mut v_readOnly = crate::rt::Lv::of((member_lit(v_props, "readOnly")?));
    let mut v_Next = crate::rt::Lv::of(member_lit(v_props, "Next")?);
    let mut v_defaultVal = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("default"), &crate::lit!("default"), "schema.get")?));
    let mut v_check_6 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("onChange"), &crate::lit!("props"))?);
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_props, "onChange")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_props, "storeKeys")?));
    let mut v_check_9 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("value"), &crate::lit!("props"))?);
    let mut v_value = crate::rt::Lv::of((member_lit(v_props, "value")?));
    let mut v_internalValue = crate::rt::Lv::of((member_lit(v_props, "internalValue")?));
    let mut v_valRef = crate::rt::Lv::of((adapters::ref_cell(&[v_value.clone()]) /* state.ref */?));
    let _ = put(&*v_valRef, &crate::lit!("current"), v_value.clone()).map(|_| V::Null)?;
    let mut v_t_16 = crate::rt::Lv::of((adapters::is_map_of(&*v_internalValue)?));
    if (truthy(&*v_t_16)) {
        if ((strict_eq(&*v_internalValue, &V::Null)) || matches!(*v_internalValue, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_15, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_15, (adapters::im_get_slot(&*v_internalValue, crate::slot!("defaultHandled"), &crate::lit!("defaultHandled"), "internalValue?.get")?));
        }
        crate::rt::put_v(&mut *v_t_16, v_opt_15.clone());
    }
    let mut v_t_17 = crate::rt::Lv::of((if (truthy(&*v_t_16)) { v_t_16.clone() } else { v_doNotDefault.clone() }));
    let mut v_t_20 = crate::rt::Lv::of((if (truthy(&*v_t_17)) { v_t_17.clone() } else { v_readOnly.clone() }));
    if !(truthy(&*v_t_20)) {
        if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_19, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_19, (adapters::im_get_slot(&*v_schema, crate::slot!("readOnly"), &crate::lit!("readOnly"), "schema?.get")?));
        }
        crate::rt::put_v(&mut *v_t_20, v_opt_19.clone());
    }
    let mut v_defaultHandled = crate::rt::Lv::of(V::Bool(truthy(&*v_t_20)));
    let mut v_port_21 = crate::rt::Lv::of(adapters::effect(&[proc_value(p_DefaultHandler_DefaultHandler_lambda_76, vec![v_defaultHandled.clone(), v_defaultVal.clone(), v_valRef.clone(), v_onChange.clone(), v_storeKeys.clone()], ""), arr(vec![v_onChange.clone(), v_storeKeys.clone(), v_defaultHandled.clone(), v_defaultVal.clone(), v_valRef.clone()])]) /* effect.after-commit */?);
    let mut v_nextValue = crate::rt::Lv::of(v_value.clone());
    if (matches!(*v_value, V::Undef) && !(truthy(&*v_defaultHandled))) {
        crate::rt::put_v(&mut *v_nextValue, v_defaultVal.clone());
    }
    if !(truthy(&*v_Next)) {
        return Ok(V::Null);
    } else {
        return Ok((adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_then(&[(*v_props).clone()], vec![("value", v_nextValue.clone())])?], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DefaultHandler (packages/react/src/DefaultHandler/DefaultHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DefaultHandler/DefaultHandler.tsx:10#DefaultHandler
pub fn p_DefaultHandler_DefaultHandler(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_DefaultHandler_DefaultHandler(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_15 = crate::rt::Lv::undef();
    let mut v_opt_19 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_props, "schema")?));
    let mut v_doNotDefault = crate::rt::Lv::of((member_lit(v_props, "doNotDefault")?));
    let mut v_readOnly = crate::rt::Lv::of((member_lit(v_props, "readOnly")?));
    let mut v_Next = crate::rt::Lv::of(member_lit(v_props, "Next")?);
    let mut v_defaultVal = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("default"), &crate::lit!("default"), "schema.get")?));
    let mut v_check_6 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("onChange"), &crate::lit!("props"))?);
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_props, "onChange")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_props, "storeKeys")?));
    let mut v_check_9 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("value"), &crate::lit!("props"))?);
    let mut v_value = crate::rt::Lv::of((member_lit(v_props, "value")?));
    let mut v_internalValue = crate::rt::Lv::of((member_lit(v_props, "internalValue")?));
    let mut v_valRef = crate::rt::Lv::of((adapters::ref_cell(&[v_value.clone()]) /* state.ref */?));
    let _ = put(&*v_valRef, &crate::lit!("current"), v_value.clone()).map(|_| V::Null)?;
    let mut v_t_16 = crate::rt::Lv::of((adapters::is_map_of(&*v_internalValue)?));
    if (truthy(&*v_t_16)) {
        if ((strict_eq(&*v_internalValue, &V::Null)) || matches!(*v_internalValue, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_15, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_15, (adapters::im_get_slot(&*v_internalValue, crate::slot!("defaultHandled"), &crate::lit!("defaultHandled"), "internalValue?.get")?));
        }
        crate::rt::put_v(&mut *v_t_16, v_opt_15.clone());
    }
    let mut v_t_17 = crate::rt::Lv::of((if (truthy(&*v_t_16)) { v_t_16.clone() } else { v_doNotDefault.clone() }));
    let mut v_t_20 = crate::rt::Lv::of((if (truthy(&*v_t_17)) { v_t_17.clone() } else { v_readOnly.clone() }));
    if !(truthy(&*v_t_20)) {
        if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_19, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_19, (adapters::im_get_slot(&*v_schema, crate::slot!("readOnly"), &crate::lit!("readOnly"), "schema?.get")?));
        }
        crate::rt::put_v(&mut *v_t_20, v_opt_19.clone());
    }
    let mut v_defaultHandled = crate::rt::Lv::of(V::Bool(truthy(&*v_t_20)));
    let mut v_port_21 = crate::rt::Lv::of(adapters::effect(&[proc_value(p_DefaultHandler_DefaultHandler_lambda_76, vec![v_defaultHandled.clone(), v_defaultVal.clone(), v_valRef.clone(), v_onChange.clone(), v_storeKeys.clone()], ""), arr(vec![v_onChange.clone(), v_storeKeys.clone(), v_defaultHandled.clone(), v_defaultVal.clone(), v_valRef.clone()])]) /* effect.after-commit */?);
    let mut v_nextValue = crate::rt::Lv::of(v_value.clone());
    if (matches!(*v_value, V::Undef) && !(truthy(&*v_defaultHandled))) {
        crate::rt::put_v(&mut *v_nextValue, v_defaultVal.clone());
    }
    if !(truthy(&*v_Next)) {
        return Ok(V::Null);
    } else {
        return Ok((adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_then(&[(*v_props).clone()], vec![("value", v_nextValue.clone())])?], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DependentHandler_DependentHandler (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DependentHandler_DependentHandler(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DependentHandler_DependentHandler(bound, a_0)); }
    let v_props: &V = a_0;
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_props, "schema")?));
    let mut v_Next = crate::rt::Lv::of((member_lit(v_props, "Next")?));
    let mut v_dependencies = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("dependencies"), &crate::lit!("dependencies"), "schema.get")?));
    let mut v_dependentSchemas = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("dependentSchemas"), &crate::lit!("dependentSchemas"), "schema.get")?));
    let mut v_dependentRequired = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("dependentRequired"), &crate::lit!("dependentRequired"), "schema.get")?));
    let mut v_t_7 = crate::rt::Lv::of((if (truthy(&*v_dependencies)) { v_dependencies.clone() } else { v_dependentSchemas.clone() }));
    if (truthy(&(if (truthy(&*v_t_7)) { v_t_7.clone() } else { v_dependentRequired.clone() }))) {
        crate::rt::put_v(&mut *v_t_10, (adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_DependentHandler_DependentRenderer, vec![], "DependentRenderer"), 2209869151, t_DependentHandler_DependentRenderer as usize), p_DependentHandler_DependentRenderer as ProcFn), merge_list(&[obj_lit(vec![("dependencies", v_dependencies.clone()), ("dependentSchemas", v_dependentSchemas.clone()), ("dependentRequired", v_dependentRequired.clone())]), (*v_props).clone()])?], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_10, (adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_list(&[(*v_props).clone()])?], "")?));
    }
    return Ok(v_t_10.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DependentHandler (packages/react/src/DependentHandler/DependentHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DependentHandler/DependentHandler.tsx:62#DependentHandler
pub fn p_DependentHandler_DependentHandler(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_DependentHandler_DependentHandler(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_props, "schema")?));
    let mut v_Next = crate::rt::Lv::of((member_lit(v_props, "Next")?));
    let mut v_dependencies = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("dependencies"), &crate::lit!("dependencies"), "schema.get")?));
    let mut v_dependentSchemas = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("dependentSchemas"), &crate::lit!("dependentSchemas"), "schema.get")?));
    let mut v_dependentRequired = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("dependentRequired"), &crate::lit!("dependentRequired"), "schema.get")?));
    let mut v_t_7 = crate::rt::Lv::of((if (truthy(&*v_dependencies)) { v_dependencies.clone() } else { v_dependentSchemas.clone() }));
    if (truthy(&(if (truthy(&*v_t_7)) { v_t_7.clone() } else { v_dependentRequired.clone() }))) {
        crate::rt::put_v(&mut *v_t_10, (adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_DependentHandler_DependentRenderer, vec![], "DependentRenderer"), 2209869151, t_DependentHandler_DependentRenderer as usize), p_DependentHandler_DependentRenderer as ProcFn), merge_list(&[obj_lit(vec![("dependencies", v_dependencies.clone()), ("dependentSchemas", v_dependentSchemas.clone()), ("dependentRequired", v_dependentRequired.clone())]), (*v_props).clone()])?], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_10, (adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_list(&[(*v_props).clone()])?], "")?));
    }
    return Ok(v_t_10.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of InjectSplitSchemaPlugin_InjectSplitSchemaPlugin (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin(bound, a_0)); }
    let v_props: &V = a_0;
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_opt_12 = crate::rt::Lv::undef();
    let mut v_t_25 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_props, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_props, "storeKeys")?));
    let mut v_Next = crate::rt::Lv::of((member_lit(v_props, "Next")?));
    let mut v_r_5 = crate::rt::Lv::of(p_SchemaRootProvider_useSchemaRoot(&[], &[])?);
    let mut v_check_6 = crate::rt::Lv::of(destructure(&*v_r_5, &crate::lit!("schemaStyle"), &V::Null)?);
    let mut v_schemaStyle = crate::rt::Lv::of((member_lit(&*v_r_5, "schemaStyle")?));
    if truthy(&compare("gt", &member_lit(&*v_storeKeys, "size")?, &n(0.0_f64))?) {
        crate::rt::put_v(&mut *v_t_10, add(&crate::lit!("/"), &(adapters::lib_method("immutable.join", &[(adapters::lib_method("immutable.map", &[v_storeKeys.clone(), crate::rt::with_typed(proc_value(p_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin_lambda_77, vec![], ""), 2209869151, t_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin_lambda_77 as usize)], "storeKeys.map")?), crate::lit!("/")], "")?))?);
    } else {
        crate::rt::put_v(&mut *v_t_10, crate::lit!(""));
    }
    let mut v_pointer = crate::rt::Lv::of(v_t_10.clone());
    if ((strict_eq(&*v_schemaStyle, &V::Null)) || matches!(*v_schemaStyle, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_12, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_12, (adapters::im_get(&*v_schemaStyle, &*v_pointer, "schemaStyle?.get")?));
    }
    let mut v_schemaStyleLevel = crate::rt::Lv::of(v_opt_12.clone());
    let mut v_schemaStyleClean = crate::rt::Lv::undef();
    let mut v_t_14 = crate::rt::Lv::of(v_schemaStyleLevel.clone());
    if (truthy(&*v_t_14)) {
        crate::rt::put_v(&mut *v_t_14, (adapters::is_map_of(&*v_schemaStyleLevel)?));
    }
    if (truthy(&*v_t_14)) {
        crate::rt::put_v(&mut *v_schemaStyleClean, (adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[v_schemaStyleLevel.clone(), crate::lit!("properties")], "")?), crate::lit!("items")], "")?), crate::lit!("if")], "")?), crate::lit!("else")], "")?), crate::lit!("then")], "")?), crate::lit!("not")], "")?), crate::lit!("allOf")], "")?), crate::lit!("anyOf")], "")?), crate::lit!("required")], "")?));
    }
    if (truthy(&*v_schemaStyleClean)) {
        crate::rt::put_v(&mut *v_t_25, (adapters::lib_method("immutable.mergeDeep", &[v_schema.clone(), v_schemaStyleClean.clone()], "schema.mergeDeep")?));
    } else {
        crate::rt::put_v(&mut *v_t_25, v_schema.clone());
    }
    return Ok((adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_then(&[(*v_props).clone()], vec![("schema", v_t_25.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// InjectSplitSchemaPlugin (packages/react/src/InjectSplitSchemaPlugin/InjectSplitSchemaPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/InjectSplitSchemaPlugin/InjectSplitSchemaPlugin.tsx:15#InjectSplitSchemaPlugin
pub fn p_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_opt_12 = crate::rt::Lv::undef();
    let mut v_t_25 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_props, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_props, "storeKeys")?));
    let mut v_Next = crate::rt::Lv::of((member_lit(v_props, "Next")?));
    let mut v_r_5 = crate::rt::Lv::of(p_SchemaRootProvider_useSchemaRoot(&[], &[])?);
    let mut v_check_6 = crate::rt::Lv::of(destructure(&*v_r_5, &crate::lit!("schemaStyle"), &V::Null)?);
    let mut v_schemaStyle = crate::rt::Lv::of((member_lit(&*v_r_5, "schemaStyle")?));
    if truthy(&compare("gt", &member_lit(&*v_storeKeys, "size")?, &n(0.0_f64))?) {
        crate::rt::put_v(&mut *v_t_10, add(&crate::lit!("/"), &(adapters::lib_method("immutable.join", &[(adapters::lib_method("immutable.map", &[v_storeKeys.clone(), crate::rt::with_typed(proc_value(p_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin_lambda_77, vec![], ""), 2209869151, t_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin_lambda_77 as usize)], "storeKeys.map")?), crate::lit!("/")], "")?))?);
    } else {
        crate::rt::put_v(&mut *v_t_10, crate::lit!(""));
    }
    let mut v_pointer = crate::rt::Lv::of(v_t_10.clone());
    if ((strict_eq(&*v_schemaStyle, &V::Null)) || matches!(*v_schemaStyle, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_12, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_12, (adapters::im_get(&*v_schemaStyle, &*v_pointer, "schemaStyle?.get")?));
    }
    let mut v_schemaStyleLevel = crate::rt::Lv::of(v_opt_12.clone());
    let mut v_schemaStyleClean = crate::rt::Lv::undef();
    let mut v_t_14 = crate::rt::Lv::of(v_schemaStyleLevel.clone());
    if (truthy(&*v_t_14)) {
        crate::rt::put_v(&mut *v_t_14, (adapters::is_map_of(&*v_schemaStyleLevel)?));
    }
    if (truthy(&*v_t_14)) {
        crate::rt::put_v(&mut *v_schemaStyleClean, (adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[v_schemaStyleLevel.clone(), crate::lit!("properties")], "")?), crate::lit!("items")], "")?), crate::lit!("if")], "")?), crate::lit!("else")], "")?), crate::lit!("then")], "")?), crate::lit!("not")], "")?), crate::lit!("allOf")], "")?), crate::lit!("anyOf")], "")?), crate::lit!("required")], "")?));
    }
    if (truthy(&*v_schemaStyleClean)) {
        crate::rt::put_v(&mut *v_t_25, (adapters::lib_method("immutable.mergeDeep", &[v_schema.clone(), v_schemaStyleClean.clone()], "schema.mergeDeep")?));
    } else {
        crate::rt::put_v(&mut *v_t_25, v_schema.clone());
    }
    return Ok((adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_then(&[(*v_props).clone()], vec![("schema", v_t_25.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ObjectRenderer_ObjectRendererBase (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ObjectRenderer_ObjectRendererBase(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ObjectRenderer_ObjectRendererBase(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_opt_14 = crate::rt::Lv::undef();
    let mut v_opt_16 = crate::rt::Lv::undef();
    let mut v_t_19 = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_internalValue = crate::rt::Lv::of((member_lit(v_arg_0, "internalValue")?));
    let mut v_valid = crate::rt::Lv::of((member_lit(v_arg_0, "valid")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema"), crate::lit!("storeKeys"), crate::lit!("errors"), crate::lit!("value"), crate::lit!("internalValue"), crate::lit!("valid")])], "")?));
    let mut v_check_9 = crate::rt::Lv::of(destructure(&*v_props, &crate::lit!("isVirtual"), &crate::lit!("props"))?);
    let mut v_isVirtual = crate::rt::Lv::of((member_lit(&*v_props, "isVirtual")?));
    let mut v_binding = crate::rt::Lv::of((member_lit(&*v_props, "binding")?));
    let mut v_properties = crate::rt::Lv::of((method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("properties")], false, false, "schema.get")?));
    let mut v_GroupRenderer = crate::rt::Lv::of((if ((strict_eq(&*v_binding, &V::Null)) || matches!(*v_binding, V::Undef)) { V::Undef } else { member_lit(&*v_binding, "GroupRenderer")? }));
    if ((strict_eq(&*v_properties, &V::Null)) || matches!(*v_properties, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_14, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_14, (method_call(&*v_properties, &crate::lit!("map"), &[proc_value(p_ObjectRenderer_ObjectRendererBase_lambda_78, vec![v_props.clone(), v_schema.clone(), v_storeKeys.clone()], "")], true, false, "properties?.map")?));
    }
    if ((strict_eq(&*v_properties, &V::Null)) || matches!(*v_properties, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_16, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_16, (method_call(&*v_opt_14, &crate::lit!("valueSeq"), &[], false, false, "")?));
    }
    let mut v_propertyTree = crate::rt::Lv::of((if (truthy(&*v_opt_16)) { v_opt_16.clone() } else { V::Null }));
    if (truthy(&(if (truthy(&*v_isVirtual)) { v_isVirtual.clone() } else { not(&V::Bool(truthy(&*v_GroupRenderer))) }))) {
        crate::rt::put_v(&mut *v_t_19, v_propertyTree.clone());
    } else {
        if (truthy(&*v_properties)) {
            crate::rt::put_v(&mut *v_t_18, (adapters::element(v_GroupRenderer.clone(), &[("storeKeys", v_storeKeys.clone()), ("noGrid", member_lit(&*v_props, "noGrid")?), ("schema", v_schema.clone())], &[v_propertyTree.clone()], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_18, V::Null);
        }
        crate::rt::put_v(&mut *v_t_19, v_t_18.clone());
    }
    return Ok(v_t_19.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ObjectRendererBase (packages/react/src/ObjectRenderer/ObjectRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/ObjectRenderer/ObjectRenderer.tsx:11#ObjectRendererBase
pub fn p_ObjectRenderer_ObjectRendererBase(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ObjectRenderer_ObjectRendererBase(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_14 = crate::rt::Lv::undef();
    let mut v_opt_16 = crate::rt::Lv::undef();
    let mut v_t_19 = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_internalValue = crate::rt::Lv::of((member_lit(v_arg_0, "internalValue")?));
    let mut v_valid = crate::rt::Lv::of((member_lit(v_arg_0, "valid")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema"), crate::lit!("storeKeys"), crate::lit!("errors"), crate::lit!("value"), crate::lit!("internalValue"), crate::lit!("valid")])], "")?));
    let mut v_check_9 = crate::rt::Lv::of(destructure(&*v_props, &crate::lit!("isVirtual"), &crate::lit!("props"))?);
    let mut v_isVirtual = crate::rt::Lv::of((member_lit(&*v_props, "isVirtual")?));
    let mut v_binding = crate::rt::Lv::of((member_lit(&*v_props, "binding")?));
    let mut v_properties = crate::rt::Lv::of((method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("properties")], false, false, "schema.get")?));
    let mut v_GroupRenderer = crate::rt::Lv::of((if ((strict_eq(&*v_binding, &V::Null)) || matches!(*v_binding, V::Undef)) { V::Undef } else { member_lit(&*v_binding, "GroupRenderer")? }));
    if ((strict_eq(&*v_properties, &V::Null)) || matches!(*v_properties, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_14, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_14, (method_call(&*v_properties, &crate::lit!("map"), &[proc_value(p_ObjectRenderer_ObjectRendererBase_lambda_78, vec![v_props.clone(), v_schema.clone(), v_storeKeys.clone()], "")], true, false, "properties?.map")?));
    }
    if ((strict_eq(&*v_properties, &V::Null)) || matches!(*v_properties, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_16, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_16, (method_call(&*v_opt_14, &crate::lit!("valueSeq"), &[], false, false, "")?));
    }
    let mut v_propertyTree = crate::rt::Lv::of((if (truthy(&*v_opt_16)) { v_opt_16.clone() } else { V::Null }));
    if (truthy(&(if (truthy(&*v_isVirtual)) { v_isVirtual.clone() } else { not(&V::Bool(truthy(&*v_GroupRenderer))) }))) {
        crate::rt::put_v(&mut *v_t_19, v_propertyTree.clone());
    } else {
        if (truthy(&*v_properties)) {
            crate::rt::put_v(&mut *v_t_18, (adapters::element(v_GroupRenderer.clone(), &[("storeKeys", v_storeKeys.clone()), ("noGrid", member_lit(&*v_props, "noGrid")?), ("schema", v_schema.clone())], &[v_propertyTree.clone()], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_18, V::Null);
        }
        crate::rt::put_v(&mut *v_t_19, v_t_18.clone());
    }
    return Ok(v_t_19.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ObjectRenderer (made once)
/// @origin @ui-schema/react@0.0.0/ObjectRenderer/ObjectRenderer.tsx:49#ObjectRenderer (made once)
pub fn p_ObjectRenderer_ObjectRenderer_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ObjectRenderer_ObjectRenderer_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ObjectRenderer_ObjectRenderer_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_1, p_memo_memo(&[], &[declared_value(crate::rt::with_typed(proc_value(p_ObjectRenderer_ObjectRendererBase, vec![], "ObjectRendererBase"), 2209869151, t_ObjectRenderer_ObjectRendererBase as usize), p_ObjectRenderer_ObjectRendererBase as ProcFn)])?);
        let _ = put(&v_app, &crate::lit!("ObjectRenderer_ObjectRenderer_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ObjectRenderer_ObjectRenderer_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// parseRefs (packages/react/src/ReferencingHandler/parseRefs.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:158#parseRefs
pub fn p_parseRefs_parseRefs(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let mut v_context = arg(args, 1);
    let mut v_recursive = arg(args, 2);
    let mut v_pending = arg(args, 3);
    let mut v_caught_5 = crate::rt::Lv::undef();
    let mut v_r_8 = crate::rt::Lv::undef();
    let mut v_resolved = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_e = crate::rt::Lv::undef();
    let mut v_t_14 = crate::rt::Lv::undef();
    let mut v_id = crate::rt::Lv::undef();
    let mut v_r_17 = crate::rt::Lv::undef();
    let mut v_t_20 = crate::rt::Lv::undef();
    let mut v_r_22 = crate::rt::Lv::undef();
    if matches!(v_recursive, V::Undef) {
        crate::rt::put_v(&mut v_recursive, V::Bool(false));
    }
    if matches!(v_pending, V::Undef) {
        crate::rt::put_v(&mut v_pending, (adapters::port("immutable.Map", &[], "Map")?));
    }
    let mut v_scope_2 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_2, &crate::lit!("schema"), (*v_schema).clone()).map(|_| V::Null)?;
    let mut v_ref = crate::rt::Lv::of((adapters::im_get_slot(&(member_lit(&*v_scope_2, "schema")?), crate::slot!("$ref"), &crate::lit!("$ref"), "schema.get")?));
    let mut v_schemaVersion = crate::rt::Lv::of((adapters::im_get_slot(&(member_lit(&*v_scope_2, "schema")?), crate::slot!("version"), &crate::lit!("version"), "schema.get")?));
    if (truthy(&*v_ref)) {
        crate::rt::put_v(&mut *v_caught_5, V::Null);
        if (true) {
            match p_resolveRef_resolveRef(&[], &[v_ref.clone(), v_context.clone(), v_schemaVersion.clone()]) { Ok(x) => { *v_r_8 = x; } Err(e) => { *v_caught_5 = e; } }
            if (!strict_eq(&*v_caught_5, &V::Null)) {
            } else if (kind_is(&*v_r_8, "error")) {
                crate::rt::put_v(&mut *v_caught_5, v_r_8.clone());
            } else {
                crate::rt::put_v(&mut *v_resolved, v_r_8.clone());
                if (truthy(&*v_resolved)) {
                    match (|| -> R { adapters::lib_method("immutable.delete", &[member_lit(&*v_scope_2, "schema")?, crate::lit!("version")], "schema.delete") })() { Ok(x) => { *v_port_9 = x; } Err(e) => { *v_caught_5 = e; } }
                    if (!strict_eq(&*v_caught_5, &V::Null)) {
                    } else {
                        match adapters::lib_method("immutable.delete", &[v_port_9.clone(), crate::lit!("$ref")], "") { Ok(x) => { *v_port_10 = x; } Err(e) => { *v_caught_5 = e; } }
                        if (!strict_eq(&*v_caught_5, &V::Null)) {
                        } else {
                            match adapters::lib_method("immutable.mergeDeep", &[v_resolved.clone(), v_port_10.clone()], "resolved.mergeDeep") { Ok(x) => { *v_port_11 = x; } Err(e) => { *v_caught_5 = e; } }
                            if (!strict_eq(&*v_caught_5, &V::Null)) {
                            } else {
                                crate::rt::put_v(&mut *v_t_12, v_port_11.clone());
                                match put(&*v_scope_2, &crate::lit!("schema"), v_t_12.clone()).map(|_| V::Null) { Ok(x) => { let _ = x; } Err(e) => { *v_caught_5 = e; } }
                                if (!strict_eq(&*v_caught_5, &V::Null)) {
                                }
                            }
                        }
                    }
                } else {
                    crate::rt::put_v(&mut *v_t_12, member_lit(&*v_scope_2, "schema")?);
                    match put(&*v_scope_2, &crate::lit!("schema"), v_t_12.clone()).map(|_| V::Null) { Ok(x) => { let _ = x; } Err(e) => { *v_caught_5 = e; } }
                    if (!strict_eq(&*v_caught_5, &V::Null)) {
                    }
                }
            }
        }
        if (!strict_eq(&*v_caught_5, &V::Null)) {
            crate::rt::put_v(&mut *v_e, (if (kind_is(&*v_caught_5, "error")) { get(&*v_caught_5, "value")? } else { v_caught_5.clone() }));
            if truthy(&(Ok::<V, V>(V::Bool(is_instance(&*v_e, "resolveRef_SchemaRefPending")))?)) {
                crate::rt::put_v(&mut *v_t_14, member_lit(&v_context, "id")?);
                crate::rt::put_v(&mut *v_id, (if (truthy(&*v_t_14)) { v_t_14.clone() } else { crate::lit!("#") }));
                v_pending = (adapters::lib_method("immutable.updateIn", &[v_pending.clone(), arr(vec![v_id.clone(), v_ref.clone()]), proc_value(p_parseRefs_parseRefs_lambda_79, vec![v_scope_2.clone()], "")], "pending.updateIn")?);
            } else {
                return Err(v_e.clone());
            }
        }
    }
    if (truthy(&(p_SchemaRootProvider_isRootSchema(&[], &[member_lit(&*v_scope_2, "schema")?])?))) {
        v_context = merge_list(&[v_context.clone()])?;
        crate::rt::put_v(&mut *v_r_17, p_getSchema_getSchemaId(&[], &[member_lit(&*v_scope_2, "schema")?])?);
        let _ = put(&v_context, &crate::lit!("id"), v_r_17.clone()).map(|_| V::Null)?;
        let _ = put(&v_context, &crate::lit!("root"), member_lit(&*v_scope_2, "schema")?).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_t_20, (adapters::im_get_slot(&(member_lit(&*v_scope_2, "schema")?), crate::slot!("definitions"), &crate::lit!("definitions"), "schema.get")?));
        if !(truthy(&*v_t_20)) {
            crate::rt::put_v(&mut *v_t_20, (adapters::im_get_slot(&(member_lit(&*v_scope_2, "schema")?), crate::slot!("$defs"), &crate::lit!("$defs"), "schema.get")?));
        }
        let _ = put(&v_context, &crate::lit!("defs"), v_t_20.clone()).map(|_| V::Null)?;
    }
    let mut v_res = crate::rt::Lv::of(obj_lit(vec![("schema", member_lit(&*v_scope_2, "schema")?), ("pending", v_pending.clone())]));
    let mut v_r_21 = crate::rt::Lv::of(p_parseRefs_parseRefsInConditionalKeywords(&[], &[member_lit(&*v_res, "schema")?, v_context.clone(), v_recursive.clone(), member_lit(&*v_res, "pending")?])?);
    if (kind_is(&*v_r_21, "error")) {
        return Ok(v_r_21.clone());
    } else {
        crate::rt::put_v(&mut *v_res, v_r_21.clone());
        if (truthy(&v_recursive)) {
            crate::rt::put_v(&mut *v_r_22, p_parseRefs_parseRefsInRenderingKeywords(&[], &[member_lit(&*v_res, "schema")?, v_context.clone(), v_recursive.clone(), member_lit(&*v_res, "pending")?])?);
            if (kind_is(&*v_r_22, "error")) {
                return Ok(v_r_22.clone());
            } else {
                crate::rt::put_v(&mut *v_res, v_r_22.clone());
            }
        }
        return Ok(v_res.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ReferencingHandler_ReferencingHandler (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ReferencingHandler_ReferencingHandler(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ReferencingHandler_ReferencingHandler(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_t_20 = crate::rt::Lv::undef();
    let mut v_t_21 = crate::rt::Lv::undef();
    let mut v_t_27 = crate::rt::Lv::undef();
    let mut v_t_34 = crate::rt::Lv::undef();
    let mut v_value_28 = crate::rt::Lv::undef();
    let mut v_r_29 = crate::rt::Lv::undef();
    let mut v_port_30 = crate::rt::Lv::undef();
    let mut v_t_33 = crate::rt::Lv::undef();
    let mut t_r_22: Option<std::rc::Rc<R_useSchemaRefuseSchemaRef_SchemaRefsPending>> = None;
    let mut g_r_22 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("rootContext"), &V::Null)?);
    let mut v_rootContext = crate::rt::Lv::of((member_lit(&v_arg_0, "rootContext")?));
    let mut v_Next = crate::rt::Lv::of((member_lit(&v_arg_0, "Next")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[v_arg_0.clone(), arr(vec![crate::lit!("rootContext"), crate::lit!("Next")])], "")?));
    let mut v_check_5 = crate::rt::Lv::of(destructure(&*v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_baseSchema = crate::rt::Lv::of((member_lit(&*v_props, "schema")?));
    let mut v_isVirtual = crate::rt::Lv::of((member_lit(&*v_props, "isVirtual")?));
    let mut v_r_8 = crate::rt::Lv::of(p_SchemaRootProvider_useSchemaRoot(&[], &[])?);
    let mut v_check_9 = crate::rt::Lv::of(destructure(&*v_r_8, &crate::lit!("schema"), &V::Null)?);
    let mut v_maybeRootSchema = crate::rt::Lv::of((member_lit(&*v_r_8, "schema")?));
    let mut v_maybeDefinitions = crate::rt::Lv::of((member_lit(&*v_r_8, "definitions")?));
    let mut v_nestedRootProps = crate::rt::Lv::of((adapters::port("js.objectRest", &[v_r_8.clone(), arr(vec![crate::lit!("schema"), crate::lit!("definitions")])], "")?));
    let mut v_r_13 = crate::rt::Lv::of(p_SchemaRootProvider_isRootSchema(&[], &[v_baseSchema.clone()])?);
    let mut v_t_15 = crate::rt::Lv::of((if (truthy(&*v_r_13)) { v_r_13.clone() } else { v_rootContext.clone() }));
    if !(truthy(&*v_t_15)) {
        crate::rt::put_v(&mut *v_t_15, (method_call(&*v_baseSchema, &crate::lit!("get"), &[crate::lit!("definitions")], false, false, "baseSchema.get")?));
    }
    let mut v_t_17 = crate::rt::Lv::of(v_t_15.clone());
    if !(truthy(&*v_t_17)) {
        crate::rt::put_v(&mut *v_t_17, (method_call(&*v_baseSchema, &crate::lit!("get"), &[crate::lit!("$defs")], false, false, "baseSchema.get")?));
    }
    let mut v_isRoot = crate::rt::Lv::of(V::Bool(truthy(&*v_t_17)));
    if (truthy(&*v_isRoot)) {
        crate::rt::put_v(&mut *v_t_20, (method_call(&*v_baseSchema, &crate::lit!("get"), &[crate::lit!("definitions")], false, false, "baseSchema.get")?));
        if !(truthy(&*v_t_20)) {
            crate::rt::put_v(&mut *v_t_20, (method_call(&*v_baseSchema, &crate::lit!("get"), &[crate::lit!("$defs")], false, false, "baseSchema.get")?));
        }
        crate::rt::put_v(&mut *v_t_21, v_t_20.clone());
    } else {
        crate::rt::put_v(&mut *v_t_21, v_maybeDefinitions.clone());
    }
    let mut v_definitions = crate::rt::Lv::of(v_t_21.clone());
    { let x = p_useSchemaRef_useSchemaRef(&[], &[v_maybeRootSchema.clone(), v_definitions.clone(), v_isRoot.clone(), v_baseSchema.clone()])?; match R_useSchemaRefuseSchemaRef_SchemaRefsPending::from_v(&x) { Some(r) => { t_r_22 = Some(r); } None => { t_r_22 = None; *g_r_22 = x; } } }
    let mut v_check_23 = crate::rt::Lv::of(destructure(&(match &t_r_22 { Some(r) => r.to_v(), None => g_r_22.clone() }), &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of(((match &t_r_22 { Some(r) => r.f_schema.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_22, "schema")? })));
    let mut v_refsPending = crate::rt::Lv::of(((match &t_r_22 { Some(r) => r.f_refsPending.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_22, "refsPending")? })));
    if (truthy(&(if (truthy(&*v_refsPending)) { compare("gt", &member_lit(&*v_refsPending, "size")?, &n(0.0_f64))? } else { v_refsPending.clone() }))) {
        if (truthy(&*v_isVirtual)) {
            crate::rt::put_v(&mut *v_t_27, V::Null);
        } else {
            crate::rt::put_v(&mut *v_t_27, (adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Translate_Translate, vec![], "Translate"), 2209869151, t_Translate_Translate as usize), p_Translate_Translate as ProcFn), &[("text", crate::lit!("labels.loading")), ("fallback", crate::lit!("Loading"))], &[], "")?));
        }
        crate::rt::put_v(&mut *v_t_34, v_t_27.clone());
    } else {
        if (truthy(&*v_isRoot)) {
            crate::rt::put_v(&mut *v_value_28, p_SchemaRootProvider_SchemaRootProvider_value(&[], &[])?);
            crate::rt::put_v(&mut *v_r_29, p_getSchema_getSchemaId(&[], &[v_schema.clone()])?);
            crate::rt::put_v(&mut *v_port_30, adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_then(&[v_props.clone()], vec![("schema", v_schema.clone())])?], "")?);
            crate::rt::put_v(&mut *v_t_33, (adapters::port("framework.element", &[v_value_28.clone(), merge_then(&[v_nestedRootProps.clone(), (if (truthy(&*v_rootContext)) { v_rootContext.clone() } else { obj(vec![]) })], vec![("id", v_r_29.clone()), ("schema", v_schema.clone()), ("definitions", v_definitions.clone())])?, v_port_30.clone()], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_33, (adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_then(&[v_props.clone()], vec![("schema", v_schema.clone())])?], "")?));
        }
        crate::rt::put_v(&mut *v_t_34, v_t_33.clone());
    }
    return Ok(v_t_34.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ReferencingHandler (packages/react/src/ReferencingHandler/ReferencingHandler.tsx)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/ReferencingHandler.tsx:15#ReferencingHandler
pub fn p_ReferencingHandler_ReferencingHandler(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ReferencingHandler_ReferencingHandler(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_20 = crate::rt::Lv::undef();
    let mut v_t_21 = crate::rt::Lv::undef();
    let mut v_t_27 = crate::rt::Lv::undef();
    let mut v_t_34 = crate::rt::Lv::undef();
    let mut v_value_28 = crate::rt::Lv::undef();
    let mut v_r_29 = crate::rt::Lv::undef();
    let mut v_port_30 = crate::rt::Lv::undef();
    let mut v_t_33 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("rootContext"), &V::Null)?);
    let mut v_rootContext = crate::rt::Lv::of((member_lit(v_arg_0, "rootContext")?));
    let mut v_Next = crate::rt::Lv::of((member_lit(v_arg_0, "Next")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("rootContext"), crate::lit!("Next")])], "")?));
    let mut v_check_5 = crate::rt::Lv::of(destructure(&*v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_baseSchema = crate::rt::Lv::of((member_lit(&*v_props, "schema")?));
    let mut v_isVirtual = crate::rt::Lv::of((member_lit(&*v_props, "isVirtual")?));
    let mut v_r_8 = crate::rt::Lv::of(p_SchemaRootProvider_useSchemaRoot(&[], &[])?);
    let mut v_check_9 = crate::rt::Lv::of(destructure(&*v_r_8, &crate::lit!("schema"), &V::Null)?);
    let mut v_maybeRootSchema = crate::rt::Lv::of((member_lit(&*v_r_8, "schema")?));
    let mut v_maybeDefinitions = crate::rt::Lv::of((member_lit(&*v_r_8, "definitions")?));
    let mut v_nestedRootProps = crate::rt::Lv::of((adapters::port("js.objectRest", &[v_r_8.clone(), arr(vec![crate::lit!("schema"), crate::lit!("definitions")])], "")?));
    let mut v_r_13 = crate::rt::Lv::of(p_SchemaRootProvider_isRootSchema(&[], &[v_baseSchema.clone()])?);
    let mut v_t_15 = crate::rt::Lv::of((if (truthy(&*v_r_13)) { v_r_13.clone() } else { v_rootContext.clone() }));
    if !(truthy(&*v_t_15)) {
        crate::rt::put_v(&mut *v_t_15, (method_call(&*v_baseSchema, &crate::lit!("get"), &[crate::lit!("definitions")], false, false, "baseSchema.get")?));
    }
    let mut v_t_17 = crate::rt::Lv::of(v_t_15.clone());
    if !(truthy(&*v_t_17)) {
        crate::rt::put_v(&mut *v_t_17, (method_call(&*v_baseSchema, &crate::lit!("get"), &[crate::lit!("$defs")], false, false, "baseSchema.get")?));
    }
    let mut v_isRoot = crate::rt::Lv::of(V::Bool(truthy(&*v_t_17)));
    if (truthy(&*v_isRoot)) {
        crate::rt::put_v(&mut *v_t_20, (method_call(&*v_baseSchema, &crate::lit!("get"), &[crate::lit!("definitions")], false, false, "baseSchema.get")?));
        if !(truthy(&*v_t_20)) {
            crate::rt::put_v(&mut *v_t_20, (method_call(&*v_baseSchema, &crate::lit!("get"), &[crate::lit!("$defs")], false, false, "baseSchema.get")?));
        }
        crate::rt::put_v(&mut *v_t_21, v_t_20.clone());
    } else {
        crate::rt::put_v(&mut *v_t_21, v_maybeDefinitions.clone());
    }
    let mut v_definitions = crate::rt::Lv::of(v_t_21.clone());
    let mut v_r_22 = crate::rt::Lv::of(p_useSchemaRef_useSchemaRef(&[], &[v_maybeRootSchema.clone(), v_definitions.clone(), v_isRoot.clone(), v_baseSchema.clone()])?);
    let mut v_check_23 = crate::rt::Lv::of(destructure(&*v_r_22, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(&*v_r_22, "schema")?));
    let mut v_refsPending = crate::rt::Lv::of((member_lit(&*v_r_22, "refsPending")?));
    if (truthy(&(if (truthy(&*v_refsPending)) { compare("gt", &member_lit(&*v_refsPending, "size")?, &n(0.0_f64))? } else { v_refsPending.clone() }))) {
        if (truthy(&*v_isVirtual)) {
            crate::rt::put_v(&mut *v_t_27, V::Null);
        } else {
            crate::rt::put_v(&mut *v_t_27, (adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Translate_Translate, vec![], "Translate"), 2209869151, t_Translate_Translate as usize), p_Translate_Translate as ProcFn), &[("text", crate::lit!("labels.loading")), ("fallback", crate::lit!("Loading"))], &[], "")?));
        }
        crate::rt::put_v(&mut *v_t_34, v_t_27.clone());
    } else {
        if (truthy(&*v_isRoot)) {
            crate::rt::put_v(&mut *v_value_28, p_SchemaRootProvider_SchemaRootProvider_value(&[], &[])?);
            crate::rt::put_v(&mut *v_r_29, p_getSchema_getSchemaId(&[], &[v_schema.clone()])?);
            crate::rt::put_v(&mut *v_port_30, adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_then(&[v_props.clone()], vec![("schema", v_schema.clone())])?], "")?);
            crate::rt::put_v(&mut *v_t_33, (adapters::port("framework.element", &[v_value_28.clone(), merge_then(&[v_nestedRootProps.clone(), (if (truthy(&*v_rootContext)) { v_rootContext.clone() } else { obj(vec![]) })], vec![("id", v_r_29.clone()), ("schema", v_schema.clone()), ("definitions", v_definitions.clone())])?, v_port_30.clone()], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_33, (adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_then(&[v_props.clone()], vec![("schema", v_schema.clone())])?], "")?));
        }
        crate::rt::put_v(&mut *v_t_34, v_t_33.clone());
    }
    return Ok(v_t_34.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaRefPending (a new one)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/resolveRef.ts:9#SchemaRefPending (a new one)
pub fn p_resolveRef_SchemaRefPending_init(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    return Ok((*v_this).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// resolveRef (packages/react/src/ReferencingHandler/resolveRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/resolveRef.ts:15#resolveRef
pub fn p_resolveRef_resolveRef(bound: &[V], args: &[V]) -> R {
    let v_ref = args.get(0).unwrap_or(&V::Undef);
    let v_context = args.get(1).unwrap_or(&V::Undef);
    let v_schemaVersion = args.get(2).unwrap_or(&V::Undef);
    let mut v_refId = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_15 = crate::rt::Lv::undef();
    let mut v_called_16 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    let mut v_targeted = crate::rt::Lv::undef();
    let mut v_opt_22 = crate::rt::Lv::undef();
    let mut v_port_23 = crate::rt::Lv::undef();
    let mut v_port_26 = crate::rt::Lv::undef();
    let mut v_def_27 = crate::rt::Lv::undef();
    let mut v_port_30 = crate::rt::Lv::undef();
    let mut v_loadedSchema = crate::rt::Lv::undef();
    let mut v_port_33 = crate::rt::Lv::undef();
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let mut v_check_2 = crate::rt::Lv::of(destructure(v_context, &crate::lit!("id"), &crate::lit!("context"))?);
    let mut v_id = crate::rt::Lv::of((member_lit(v_context, "id")?));
    let mut v_defs = crate::rt::Lv::of((member_lit(v_context, "defs")?));
    let mut v_rootSchema = crate::rt::Lv::of((member_lit(v_context, "root")?));
    let mut v_getLoadedSchema = crate::rt::Lv::of((member_lit(v_context, "getLoadedSchema")?));
    let mut v_schema = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::of(V::Bool(strict_eq(&(method_call(v_ref, &crate::lit!("indexOf"), &[crate::lit!("#/definitions/")], false, false, "ref.indexOf")?), &n(0.0_f64))));
    if truthy(&not(&*v_t_9)) {
        crate::rt::put_v(&mut *v_t_9, V::Bool(strict_eq(&(method_call(v_ref, &crate::lit!("indexOf"), &[crate::lit!("#/$defs/")], false, false, "ref.indexOf")?), &n(0.0_f64))));
    }
    if (truthy(&*v_t_9)) {
        crate::rt::put_v(&mut *v_refId, regex_replace(&regex_replace(v_ref, &crate::lit!("^#\\/definitions\\/"), &crate::lit!(""))?, &crate::lit!("^#\\/\\$defs\\/"), &crate::lit!(""))?);
        if !(truthy(&*v_defs)) {
            if (strict_eq(&(crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?), &crate::lit!("development"))) {
                crate::rt::put_v(&mut *v_port_11, adapters::port("js.console.error", &[crate::lit!("definitions needed for $ref resolution"), (*v_ref).clone()], "console.error")?);
            }
        } else {
            if (truthy(&(method_call(&*v_defs, &crate::lit!("get"), &[v_refId.clone()], false, false, "defs.get")?))) {
                crate::rt::put_v(&mut *v_schema, (p_resolvePointer_resolvePointer(&[], &[add(&crate::lit!("#/"), &*v_refId)?, v_defs.clone()])?));
            } else {
                if (strict_eq(&(crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?), &crate::lit!("development"))) {
                    crate::rt::put_v(&mut *v_port_15, adapters::port("js.console.error", &[crate::lit!("definition not found for $ref"), (*v_ref).clone(), v_refId.clone()], "console.error")?);
                }
            }
        }
    } else {
        crate::rt::put_v(&mut *v_called_16, method_call(v_ref, &crate::lit!("indexOf"), &[crate::lit!("#/")], false, false, "ref.indexOf")?);
        if ((strict_eq(&*v_called_16, &n(0.0_f64))) || (strict_eq(v_ref, &crate::lit!("#")))) {
            if !(truthy(&*v_rootSchema)) {
                if (strict_eq(&(crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?), &crate::lit!("development"))) {
                    crate::rt::put_v(&mut *v_port_18, adapters::port("js.console.error", &[crate::lit!("rootSchema needed for $ref resolution"), (*v_ref).clone()], "console.error")?);
                }
            } else {
                crate::rt::put_v(&mut *v_targeted, (p_resolvePointer_resolvePointer(&[], &[(*v_ref).clone(), v_rootSchema.clone()])?));
                if (truthy(&*v_targeted)) {
                    crate::rt::put_v(&mut *v_schema, v_targeted.clone());
                } else {
                    if (strict_eq(&(crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?), &crate::lit!("development"))) {
                        if ((strict_eq(&*v_rootSchema, &V::Null)) || matches!(*v_rootSchema, V::Undef)) {
                            crate::rt::put_v(&mut *v_opt_22, V::Undef);
                        } else {
                            crate::rt::put_v(&mut *v_opt_22, (method_call(&*v_rootSchema, &crate::lit!("toJS"), &[], true, false, "rootSchema?.toJS")?));
                        }
                        crate::rt::put_v(&mut *v_port_23, adapters::port("js.console.error", &[crate::lit!("JSON Pointer target schema not found for $ref"), (*v_ref).clone(), v_opt_22.clone()], "console.error")?);
                    }
                }
            }
        } else {
            if (strict_eq(&(method_call(v_ref, &crate::lit!("indexOf"), &[crate::lit!("#")], false, false, "ref.indexOf")?), &n(0.0_f64))) {
                if !(truthy(&*v_defs)) {
                    if (strict_eq(&(crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?), &crate::lit!("development"))) {
                        crate::rt::put_v(&mut *v_port_26, adapters::port("js.console.error", &[crate::lit!("definitions needed for $ref resolution"), (*v_ref).clone()], "console.error")?);
                    }
                } else {
                    crate::rt::put_v(&mut *v_def_27, (method_call(&*v_defs, &crate::lit!("find"), &[proc_value(p_resolveRef_resolveRef_lambda_80, vec![(*v_ref).clone()], "")], false, false, "defs.find")?));
                    if (truthy(&*v_def_27)) {
                        crate::rt::put_v(&mut *v_schema, v_def_27.clone());
                    } else {
                        if (strict_eq(&(crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?), &crate::lit!("development"))) {
                            crate::rt::put_v(&mut *v_port_30, adapters::port("js.console.error", &[crate::lit!("definition not found for $ref"), (*v_ref).clone()], "console.error")?);
                        }
                    }
                }
            } else {
                if (truthy(&*v_getLoadedSchema)) {
                    crate::rt::put_v(&mut *v_loadedSchema, (call_text(&*v_getLoadedSchema, &[(*v_ref).clone(), v_id.clone(), (*v_schemaVersion).clone()], "getLoadedSchema")?));
                    if (truthy(&*v_loadedSchema)) {
                        return Ok(v_loadedSchema.clone());
                    }
                } else {
                    if (strict_eq(&(crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?), &crate::lit!("development"))) {
                        crate::rt::put_v(&mut *v_port_33, adapters::port("js.console.error", &[crate::lit!("getLoadedSchema does not exist in resolveRef, maybe UIApiProvider missing?")], "console.error")?);
                    }
                }
                return Err((class_new(class_resolveRef_SchemaRefPending(), &[(*v_ref).clone()])?));
            }
        }
    }
    return Ok(v_schema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isRelUrl (packages/react/src/ReferencingHandler/schemaRefUtils.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/schemaRefUtils.ts:4#isRelUrl
pub fn p_schemaRefUtils_isRelUrl(bound: &[V], args: &[V]) -> R {
    let v_schemaRef = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_3 = crate::rt::Lv::of(V::Bool(!strict_eq(&(method_call(v_schemaRef, &crate::lit!("indexOf"), &[crate::lit!("https://")], false, false, "schemaRef.indexOf")?), &n(0.0_f64))));
    if truthy(&*v_t_3) {
        crate::rt::put_v(&mut *v_t_3, V::Bool(!strict_eq(&(method_call(v_schemaRef, &crate::lit!("indexOf"), &[crate::lit!("http://")], false, false, "schemaRef.indexOf")?), &n(0.0_f64))));
    }
    let mut v_t_5 = crate::rt::Lv::of(v_t_3.clone());
    if (truthy(&*v_t_5)) {
        crate::rt::put_v(&mut *v_t_5, V::Bool(!strict_eq(&(method_call(v_schemaRef, &crate::lit!("indexOf"), &[crate::lit!("ftp://")], false, false, "schemaRef.indexOf")?), &n(0.0_f64))));
    }
    let mut v_t_7 = crate::rt::Lv::of(v_t_5.clone());
    if (truthy(&*v_t_7)) {
        crate::rt::put_v(&mut *v_t_7, V::Bool(!strict_eq(&(method_call(v_schemaRef, &crate::lit!("indexOf"), &[crate::lit!("ftps://")], false, false, "schemaRef.indexOf")?), &n(0.0_f64))));
    }
    let mut v_t_9 = crate::rt::Lv::of(v_t_7.clone());
    if (truthy(&*v_t_9)) {
        crate::rt::put_v(&mut *v_t_9, V::Bool(!strict_eq(&(method_call(v_schemaRef, &crate::lit!("indexOf"), &[crate::lit!("#")], false, false, "schemaRef.indexOf")?), &n(0.0_f64))));
    }
    return Ok(v_t_9.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of schemaRefUtils_getFragmentFromUrl (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_schemaRefUtils_getFragmentFromUrl(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_schemaRefUtils_getFragmentFromUrl(bound, a_0)); }
    let v_url: &V = a_0;
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_revUrl = crate::rt::Lv::of(string_join(&(method_call(&(adapters::loop_port("items", &[(*v_url).clone()], "url")?), &crate::lit!("reverse"), &[], false, false, "")?), &crate::lit!(""))?);
    if (!strict_eq(&(method_call(&*v_revUrl, &crate::lit!("indexOf"), &[crate::lit!("#/")], false, false, "revUrl.indexOf")?), &n(-1.0_f64))) {
        crate::rt::put_v(&mut *v_t_9, (method_call(&*v_revUrl, &crate::lit!("indexOf"), &[crate::lit!("#/")], false, false, "revUrl.indexOf")?));
    } else {
        if (!strict_eq(&(method_call(&*v_revUrl, &crate::lit!("indexOf"), &[crate::lit!("#")], false, false, "revUrl.indexOf")?), &n(-1.0_f64))) {
            crate::rt::put_v(&mut *v_t_8, (method_call(&*v_revUrl, &crate::lit!("indexOf"), &[crate::lit!("#")], false, false, "revUrl.indexOf")?));
        } else {
            crate::rt::put_v(&mut *v_t_8, n(0.0_f64));
        }
        crate::rt::put_v(&mut *v_t_9, v_t_8.clone());
    }
    return Ok(string_join(&(method_call(&(adapters::loop_port("items", &[((method_call(&*v_revUrl, &crate::lit!("slice"), &[n(0.0_f64), v_t_9.clone()], false, false, "revUrl.slice")?))], "revUrlFragment")?), &crate::lit!("reverse"), &[], false, false, "")?), &crate::lit!(""))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// getFragmentFromUrl (packages/react/src/ReferencingHandler/schemaRefUtils.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/schemaRefUtils.ts:23#getFragmentFromUrl
pub fn p_schemaRefUtils_getFragmentFromUrl(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_schemaRefUtils_getFragmentFromUrl(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_url = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_revUrl = crate::rt::Lv::of(string_join(&(method_call(&(adapters::loop_port("items", &[(*v_url).clone()], "url")?), &crate::lit!("reverse"), &[], false, false, "")?), &crate::lit!(""))?);
    if (!strict_eq(&(method_call(&*v_revUrl, &crate::lit!("indexOf"), &[crate::lit!("#/")], false, false, "revUrl.indexOf")?), &n(-1.0_f64))) {
        crate::rt::put_v(&mut *v_t_9, (method_call(&*v_revUrl, &crate::lit!("indexOf"), &[crate::lit!("#/")], false, false, "revUrl.indexOf")?));
    } else {
        if (!strict_eq(&(method_call(&*v_revUrl, &crate::lit!("indexOf"), &[crate::lit!("#")], false, false, "revUrl.indexOf")?), &n(-1.0_f64))) {
            crate::rt::put_v(&mut *v_t_8, (method_call(&*v_revUrl, &crate::lit!("indexOf"), &[crate::lit!("#")], false, false, "revUrl.indexOf")?));
        } else {
            crate::rt::put_v(&mut *v_t_8, n(0.0_f64));
        }
        crate::rt::put_v(&mut *v_t_9, v_t_8.clone());
    }
    return Ok(string_join(&(method_call(&(adapters::loop_port("items", &[((method_call(&*v_revUrl, &crate::lit!("slice"), &[n(0.0_f64), v_t_9.clone()], false, false, "revUrl.slice")?))], "revUrlFragment")?), &crate::lit!("reverse"), &[], false, false, "")?), &crate::lit!(""))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of schemaRefUtils_getCleanRefUrl (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_schemaRefUtils_getCleanRefUrl(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_schemaRefUtils_getCleanRefUrl(bound, a_0)); }
    let ao_typed_args = [a_0.clone()];
    let args: &[V] = &ao_typed_args;
    let mut v_schemaRef = arg(args, 0);
    if (type_is(&v_schemaRef, "string")) {
        v_schemaRef = string_join(&(method_call(&(adapters::loop_port("items", &[((p_schemaRefUtils_removeFragmentFromRevUrl(&[], &[(string_join(&(method_call(&(adapters::loop_port("items", &[v_schemaRef.clone()], "schemaRef")?), &crate::lit!("reverse"), &[], false, false, "")?), &crate::lit!(""))?)])?))], "revIdNoFragment")?), &crate::lit!("reverse"), &[], false, false, "")?), &crate::lit!(""))?;
    }
    return Ok(v_schemaRef.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// getCleanRefUrl (packages/react/src/ReferencingHandler/schemaRefUtils.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/schemaRefUtils.ts:35#getCleanRefUrl
pub fn p_schemaRefUtils_getCleanRefUrl(bound: &[V], args: &[V]) -> R {
    let mut v_schemaRef = arg(args, 0);
    if (type_is(&v_schemaRef, "string")) {
        v_schemaRef = string_join(&(method_call(&(adapters::loop_port("items", &[((p_schemaRefUtils_removeFragmentFromRevUrl(&[], &[(string_join(&(method_call(&(adapters::loop_port("items", &[v_schemaRef.clone()], "schemaRef")?), &crate::lit!("reverse"), &[], false, false, "")?), &crate::lit!(""))?)])?))], "revIdNoFragment")?), &crate::lit!("reverse"), &[], false, false, "")?), &crate::lit!(""))?;
    }
    return Ok(v_schemaRef.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of schemaRefUtils_makeUrlFromRef (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_schemaRefUtils_makeUrlFromRef(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_schemaRefUtils_makeUrlFromRef(bound, a_0, a_1)); }
    let v_schemaRef: &V = a_0;
    let v_id: &V = a_1;
    let mut v_revIdNoFragment = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_schemaUrl = crate::rt::Lv::of((*v_schemaRef).clone());
    if (truthy(v_id)) {
        crate::rt::put_v(&mut *v_revIdNoFragment, (p_schemaRefUtils_removeFragmentFromRevUrl(&[], &[(string_join(&(method_call(&(adapters::loop_port("items", &[(*v_id).clone()], "id")?), &crate::lit!("reverse"), &[], false, false, "")?), &crate::lit!(""))?)])?));
        crate::rt::put_v(&mut *v_schemaUrl, add(&(string_join(&(method_call(&(adapters::loop_port("items", &[(or_not_iterable(method_call(&*v_revIdNoFragment, &crate::lit!("slice"), &[(method_call(&*v_revIdNoFragment, &crate::lit!("indexOf"), &[crate::lit!("/")], false, false, "revIdNoFragment.indexOf")?)], false, false, "revIdNoFragment.slice"))?)], "")?), &crate::lit!("reverse"), &[], false, false, "")?), &crate::lit!(""))?), v_schemaRef)?);
    } else {
        if (strict_eq(&(crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?), &crate::lit!("development"))) {
            crate::rt::put_v(&mut *v_port_9, adapters::port("js.console.warn", &[crate::lit!("relative uri ref without root id"), (*v_schemaRef).clone()], "console.warn")?);
        }
    }
    return Ok(v_schemaUrl.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// makeUrlFromRef (packages/react/src/ReferencingHandler/schemaRefUtils.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/schemaRefUtils.ts:48#makeUrlFromRef
pub fn p_schemaRefUtils_makeUrlFromRef(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_schemaRefUtils_makeUrlFromRef(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_schemaRef = args.get(0).unwrap_or(&V::Undef);
    let v_id = args.get(1).unwrap_or(&V::Undef);
    let mut v_revIdNoFragment = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_schemaUrl = crate::rt::Lv::of((*v_schemaRef).clone());
    if (truthy(v_id)) {
        crate::rt::put_v(&mut *v_revIdNoFragment, (p_schemaRefUtils_removeFragmentFromRevUrl(&[], &[(string_join(&(method_call(&(adapters::loop_port("items", &[(*v_id).clone()], "id")?), &crate::lit!("reverse"), &[], false, false, "")?), &crate::lit!(""))?)])?));
        crate::rt::put_v(&mut *v_schemaUrl, add(&(string_join(&(method_call(&(adapters::loop_port("items", &[(or_not_iterable(method_call(&*v_revIdNoFragment, &crate::lit!("slice"), &[(method_call(&*v_revIdNoFragment, &crate::lit!("indexOf"), &[crate::lit!("/")], false, false, "revIdNoFragment.indexOf")?)], false, false, "revIdNoFragment.slice"))?)], "")?), &crate::lit!("reverse"), &[], false, false, "")?), &crate::lit!(""))?), v_schemaRef)?);
    } else {
        if (strict_eq(&(crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?), &crate::lit!("development"))) {
            crate::rt::put_v(&mut *v_port_9, adapters::port("js.console.warn", &[crate::lit!("relative uri ref without root id"), (*v_schemaRef).clone()], "console.warn")?);
        }
    }
    return Ok(v_schemaUrl.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useSchemaNetworkRef_useSchemaNetworkRef () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useSchemaNetworkRef_useSchemaNetworkRef(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useSchemaNetworkRef_useSchemaNetworkRef(bound)); }
    let mut v_r_1 = crate::rt::Lv::of(p_UIApi_useUIApi(&[], &[])?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_r_1, &crate::lit!("loadSchema"), &V::Null)?);
    let mut v_loader = crate::rt::Lv::of((member_lit(&*v_r_1, "loadSchema")?));
    let mut v_schemas = crate::rt::Lv::of((member_lit(&*v_r_1, "schemas")?));
    let mut v_r_5 = crate::rt::Lv::of(p_SchemaRootProvider_useSchemaRoot(&[], &[])?);
    let mut v_check_6 = crate::rt::Lv::of(destructure(&*v_r_5, &crate::lit!("id"), &V::Null)?);
    let mut v_id = crate::rt::Lv::of((member_lit(&*v_r_5, "id")?));
    let mut v_loadSchema = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_useSchemaNetworkRef_useSchemaNetworkRef_lambda_81, vec![v_id.clone(), v_loader.clone()], ""), arr(vec![v_id.clone(), v_loader.clone()])]) /* state.derived-function */?));
    let mut v_currentSchemas = crate::rt::Lv::of((p_useImmutable_useImmutable(&[], &[v_schemas.clone()])?));
    return Ok(obj_lit(vec![("getSchema", ((adapters::derived_fn(&[proc_value(p_useSchemaNetworkRef_useSchemaNetworkRef_lambda_82, vec![v_id.clone(), v_currentSchemas.clone()], ""), arr(vec![v_id.clone(), v_currentSchemas.clone()])]) /* state.derived-function */?))), ("loadSchema", v_loadSchema.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useSchemaNetworkRef (packages/react/src/ReferencingHandler/useSchemaNetworkRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/useSchemaNetworkRef.ts:27#useSchemaNetworkRef
pub fn p_useSchemaNetworkRef_useSchemaNetworkRef(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_useSchemaNetworkRef_useSchemaNetworkRef(bound);
        }
    }
    let mut v_r_1 = crate::rt::Lv::of(p_UIApi_useUIApi(&[], &[])?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_r_1, &crate::lit!("loadSchema"), &V::Null)?);
    let mut v_loader = crate::rt::Lv::of((member_lit(&*v_r_1, "loadSchema")?));
    let mut v_schemas = crate::rt::Lv::of((member_lit(&*v_r_1, "schemas")?));
    let mut v_r_5 = crate::rt::Lv::of(p_SchemaRootProvider_useSchemaRoot(&[], &[])?);
    let mut v_check_6 = crate::rt::Lv::of(destructure(&*v_r_5, &crate::lit!("id"), &V::Null)?);
    let mut v_id = crate::rt::Lv::of((member_lit(&*v_r_5, "id")?));
    let mut v_loadSchema = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_useSchemaNetworkRef_useSchemaNetworkRef_lambda_81, vec![v_id.clone(), v_loader.clone()], ""), arr(vec![v_id.clone(), v_loader.clone()])]) /* state.derived-function */?));
    let mut v_currentSchemas = crate::rt::Lv::of((p_useImmutable_useImmutable(&[], &[v_schemas.clone()])?));
    return Ok(obj_lit(vec![("getSchema", ((adapters::derived_fn(&[proc_value(p_useSchemaNetworkRef_useSchemaNetworkRef_lambda_82, vec![v_id.clone(), v_currentSchemas.clone()], ""), arr(vec![v_id.clone(), v_currentSchemas.clone()])]) /* state.derived-function */?))), ("loadSchema", v_loadSchema.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useSchemaRef_useSchemaRef (&V, &V, bool, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useSchemaRef_useSchemaRef(bound: &[V], a_0: &V, a_1: &V, a_2: bool, a_3: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useSchemaRef_useSchemaRef(bound, a_0, a_1, a_2, a_3)); }
    let v_maybeRootSchema: &V = a_0;
    let v_definitions: &V = a_1;
    let mut v_isRoot = V::Bool(a_2);
    let v_schema: &V = a_3;
    let mut t_r_2: Option<std::rc::Rc<R_useSchemaNetworkRefuseSchemaNetworkRef_GetSchemaLoadSchema>> = None;
    let mut g_r_2 = crate::rt::Lv::undef();
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_1, &crate::lit!("schema"), v_schema.clone()).map(|_| V::Null)?;
    { let x = p_useSchemaNetworkRef_useSchemaNetworkRef(&[], &[])?; match R_useSchemaNetworkRefuseSchemaNetworkRef_GetSchemaLoadSchema::from_v(&x) { Some(r) => { t_r_2 = Some(r); } None => { t_r_2 = None; *g_r_2 = x; } } }
    let mut v_check_3 = crate::rt::Lv::of(destructure(&(match &t_r_2 { Some(r) => r.to_v(), None => g_r_2.clone() }), &crate::lit!("getSchema"), &V::Null)?);
    let mut v_getSchema = crate::rt::Lv::of(((match &t_r_2 { Some(r) => r.f_getSchema.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_2, "getSchema")? })));
    let mut v_loadSchema = crate::rt::Lv::of(((match &t_r_2 { Some(r) => r.f_loadSchema.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_2, "loadSchema")? })));
    let mut v_parseRes = crate::rt::Lv::of((adapters::derived(&[proc_value(p_useSchemaRef_useSchemaRef_lambda_83, vec![v_definitions.clone(), v_isRoot.clone(), v_maybeRootSchema.clone(), v_getSchema.clone(), v_scope_1.clone()], ""), arr(vec![member_lit(&*v_scope_1, "schema")?, v_definitions.clone(), v_isRoot.clone(), v_maybeRootSchema.clone(), v_getSchema.clone()])]) /* state.derived */?));
    let mut v_refsPending = crate::rt::Lv::of(member_lit(&*v_parseRes, "pending")?);
    if truthy(&compare("le", &member_lit(&*v_refsPending, "size")?, &n(0.0_f64))?) {
        let _ = put(&*v_scope_1, &crate::lit!("schema"), member_lit(&*v_parseRes, "schema")?).map(|_| V::Null)?;
    }
    let mut v_port_7 = crate::rt::Lv::of(adapters::effect(&[proc_value(p_useSchemaRef_useSchemaRef_lambda_84, vec![v_refsPending.clone(), v_loadSchema.clone()], ""), arr(vec![v_refsPending.clone(), v_loadSchema.clone()])]) /* effect.after-commit */?);
    return Ok(obj_lit(vec![("schema", member_lit(&*v_scope_1, "schema")?), ("refsPending", v_refsPending.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useSchemaRef (packages/react/src/ReferencingHandler/useSchemaRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/useSchemaRef.ts:7#useSchemaRef
pub fn p_useSchemaRef_useSchemaRef(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_2) = (match args.get(2).unwrap_or(&V::Undef) { V::Bool(x) => Some(*x), _ => None }) else { break 'typed; };
            return t_useSchemaRef_useSchemaRef(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef), a_2, args.get(3).unwrap_or(&V::Undef));
        }
    }
    let v_maybeRootSchema = args.get(0).unwrap_or(&V::Undef);
    let v_definitions = args.get(1).unwrap_or(&V::Undef);
    let v_isRoot = args.get(2).unwrap_or(&V::Undef);
    let v_schema = args.get(3).unwrap_or(&V::Undef);
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_1, &crate::lit!("schema"), (*v_schema).clone()).map(|_| V::Null)?;
    let mut v_r_2 = crate::rt::Lv::of(p_useSchemaNetworkRef_useSchemaNetworkRef(&[], &[])?);
    let mut v_check_3 = crate::rt::Lv::of(destructure(&*v_r_2, &crate::lit!("getSchema"), &V::Null)?);
    let mut v_getSchema = crate::rt::Lv::of((member_lit(&*v_r_2, "getSchema")?));
    let mut v_loadSchema = crate::rt::Lv::of((member_lit(&*v_r_2, "loadSchema")?));
    let mut v_parseRes = crate::rt::Lv::of((adapters::derived(&[proc_value(p_useSchemaRef_useSchemaRef_lambda_83, vec![(*v_definitions).clone(), (*v_isRoot).clone(), (*v_maybeRootSchema).clone(), v_getSchema.clone(), v_scope_1.clone()], ""), arr(vec![member_lit(&*v_scope_1, "schema")?, (*v_definitions).clone(), (*v_isRoot).clone(), (*v_maybeRootSchema).clone(), v_getSchema.clone()])]) /* state.derived */?));
    let mut v_refsPending = crate::rt::Lv::of(member_lit(&*v_parseRes, "pending")?);
    if truthy(&compare("le", &member_lit(&*v_refsPending, "size")?, &n(0.0_f64))?) {
        let _ = put(&*v_scope_1, &crate::lit!("schema"), member_lit(&*v_parseRes, "schema")?).map(|_| V::Null)?;
    }
    let mut v_port_7 = crate::rt::Lv::of(adapters::effect(&[proc_value(p_useSchemaRef_useSchemaRef_lambda_84, vec![v_refsPending.clone(), v_loadSchema.clone()], ""), arr(vec![v_refsPending.clone(), v_loadSchema.clone()])]) /* effect.after-commit */?);
    return Ok(obj_lit(vec![("schema", member_lit(&*v_scope_1, "schema")?), ("refsPending", v_refsPending.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaLayer (made once)
/// @origin @ui-schema/react@0.0.0/SchemaLayer/SchemaLayer.tsx:24#SchemaLayer (made once)
pub fn p_SchemaLayer_SchemaLayer_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("SchemaLayer_SchemaLayer_value"))?) {
        return Ok(property(&v_app, &crate::lit!("SchemaLayer_SchemaLayer_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_1, p_applyWidgetEngine_applyWidgetEngine(&[], &[declared_value(crate::rt::with_typed(proc_value(p_SchemaLayer_SchemaLayerGroupBase, vec![], "SchemaLayerGroupBase"), 2209869151, t_SchemaLayer_SchemaLayerGroupBase as usize), p_SchemaLayer_SchemaLayerGroupBase as ProcFn)])?);
        let _ = put(&v_app, &crate::lit!("SchemaLayer_SchemaLayer_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("SchemaLayer_SchemaLayer_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaRootProvider_isRootSchema (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaRootProvider_isRootSchema(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaRootProvider_isRootSchema(bound, a_0)); }
    let v_schema: &V = a_0;
    let mut v_id = crate::rt::Lv::of((p_getSchema_getSchemaId(&[], &[(*v_schema).clone()])?));
    let mut v_t_3 = crate::rt::Lv::of(v_id.clone());
    if (truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, V::Bool(!strict_eq(&(adapters::lib_method("immutable.indexOf", &[v_id.clone(), crate::lit!("#")], "id.indexOf")?), &n(0.0_f64))));
    }
    return Ok(V::Bool(truthy(&*v_t_3)));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// isRootSchema (packages/react/src/SchemaRootProvider/SchemaRootProvider.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaRootProvider/SchemaRootProvider.tsx:21#isRootSchema
pub fn p_SchemaRootProvider_isRootSchema(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_SchemaRootProvider_isRootSchema(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let mut v_id = crate::rt::Lv::of((p_getSchema_getSchemaId(&[], &[(*v_schema).clone()])?));
    let mut v_t_3 = crate::rt::Lv::of(v_id.clone());
    if (truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, V::Bool(!strict_eq(&(adapters::lib_method("immutable.indexOf", &[v_id.clone(), crate::lit!("#")], "id.indexOf")?), &n(0.0_f64))));
    }
    return Ok(V::Bool(truthy(&*v_t_3)));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaRootProvider_SchemaRootProviderBase (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaRootProvider_SchemaRootProviderBase(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaRootProvider_SchemaRootProviderBase(bound, a_0)); }
    let v_props: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("id"), &crate::lit!("props"))?);
    let mut v_id = crate::rt::Lv::of((member_lit(v_props, "id")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_props, "schema")?));
    let mut v_children = crate::rt::Lv::of((member_lit(v_props, "children")?));
    let mut v_further = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_props).clone(), arr(vec![crate::lit!("id"), crate::lit!("schema"), crate::lit!("children")])], "")?));
    let mut v_port_6 = crate::rt::Lv::of(adapters::loop_port("items", &[values_of(&*v_further)?], "")?);
    let mut v_context = crate::rt::Lv::of((adapters::derived(&[proc_value(p_SchemaRootProvider_SchemaRootProviderBase_lambda_85, vec![v_id.clone(), v_schema.clone(), v_further.clone()], ""), concatenate(&[arr(vec![v_id.clone(), v_schema.clone()]), v_port_6.clone()])]) /* state.derived */?));
    return Ok((adapters::element(member_lit(&(p_SchemaRootProvider_SchemaRootContext_value(&[], &[])?), "Provider")?, &[("value", v_context.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaRootProviderBase (packages/react/src/SchemaRootProvider/SchemaRootProvider.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaRootProvider/SchemaRootProvider.tsx:35#SchemaRootProviderBase
pub fn p_SchemaRootProvider_SchemaRootProviderBase(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_SchemaRootProvider_SchemaRootProviderBase(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("id"), &crate::lit!("props"))?);
    let mut v_id = crate::rt::Lv::of((member_lit(v_props, "id")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_props, "schema")?));
    let mut v_children = crate::rt::Lv::of((member_lit(v_props, "children")?));
    let mut v_further = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_props).clone(), arr(vec![crate::lit!("id"), crate::lit!("schema"), crate::lit!("children")])], "")?));
    let mut v_port_6 = crate::rt::Lv::of(adapters::loop_port("items", &[values_of(&*v_further)?], "")?);
    let mut v_context = crate::rt::Lv::of((adapters::derived(&[proc_value(p_SchemaRootProvider_SchemaRootProviderBase_lambda_85, vec![v_id.clone(), v_schema.clone(), v_further.clone()], ""), concatenate(&[arr(vec![v_id.clone(), v_schema.clone()]), v_port_6.clone()])]) /* state.derived */?));
    return Ok((adapters::element(member_lit(&(p_SchemaRootProvider_SchemaRootContext_value(&[], &[])?), "Provider")?, &[("value", v_context.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaRootProvider (made once)
/// @origin @ui-schema/react@0.0.0/SchemaRootProvider/SchemaRootProvider.tsx:50#SchemaRootProvider (made once)
pub fn p_SchemaRootProvider_SchemaRootProvider_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("SchemaRootProvider_SchemaRootProvider_value"))?) {
        return Ok(property(&v_app, &crate::lit!("SchemaRootProvider_SchemaRootProvider_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_1, p_memo_memo(&[], &[declared_value(crate::rt::with_typed(proc_value(p_SchemaRootProvider_SchemaRootProviderBase, vec![], "SchemaRootProviderBase"), 2209869151, t_SchemaRootProvider_SchemaRootProviderBase as usize), p_SchemaRootProvider_SchemaRootProviderBase as ProcFn)])?);
        let _ = put(&v_app, &crate::lit!("SchemaRootProvider_SchemaRootProvider_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("SchemaRootProvider_SchemaRootProvider_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaRootProvider_useSchemaRoot () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaRootProvider_useSchemaRoot(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaRootProvider_useSchemaRoot(bound)); }
    return Ok((adapters::context_read(&[(p_SchemaRootProvider_SchemaRootContext_value(&[], &[])?)]) /* state.read */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useSchemaRoot (packages/react/src/SchemaRootProvider/SchemaRootProvider.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaRootProvider/SchemaRootProvider.tsx:55#useSchemaRoot
pub fn p_SchemaRootProvider_useSchemaRoot(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_SchemaRootProvider_useSchemaRoot(bound);
        }
    }
    return Ok((adapters::context_read(&[(p_SchemaRootProvider_SchemaRootContext_value(&[], &[])?)]) /* state.read */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of VirtualWidgetRenderer_VirtualArrayRenderer (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_VirtualWidgetRenderer_VirtualArrayRenderer(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_VirtualWidgetRenderer_VirtualArrayRenderer(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_opt_8 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?);
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_virtualWidgets = crate::rt::Lv::of((member_lit(v_arg_0, "virtualWidgets")?));
    let mut v_binding = crate::rt::Lv::of((member_lit(v_arg_0, "binding")?));
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_8, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_8, (adapters::im_get_slot(&*v_schema, crate::slot!("items"), &crate::lit!("items"), "schema?.get")?));
    }
    let mut v_items = crate::rt::Lv::of(v_opt_8.clone());
    if (truthy(&(adapters::is_list_of(&*v_value)?))) {
        crate::rt::put_v(&mut *v_t_12, (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_value.clone(), proc_value(p_VirtualWidgetRenderer_VirtualArrayRenderer_lambda_86, vec![v_items.clone(), v_schema.clone(), v_storeKeys.clone(), v_virtualWidgets.clone(), v_binding.clone()], "")], "value.map")?)], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_12, V::Null);
    }
    return Ok(v_t_12.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// VirtualArrayRenderer (packages/react/src/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx:21#VirtualArrayRenderer
pub fn p_VirtualWidgetRenderer_VirtualArrayRenderer(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_VirtualWidgetRenderer_VirtualArrayRenderer(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_8 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?);
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_virtualWidgets = crate::rt::Lv::of((member_lit(v_arg_0, "virtualWidgets")?));
    let mut v_binding = crate::rt::Lv::of((member_lit(v_arg_0, "binding")?));
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_8, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_8, (adapters::im_get_slot(&*v_schema, crate::slot!("items"), &crate::lit!("items"), "schema?.get")?));
    }
    let mut v_items = crate::rt::Lv::of(v_opt_8.clone());
    if (truthy(&(adapters::is_list_of(&*v_value)?))) {
        crate::rt::put_v(&mut *v_t_12, (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_value.clone(), proc_value(p_VirtualWidgetRenderer_VirtualArrayRenderer_lambda_86, vec![v_items.clone(), v_schema.clone(), v_storeKeys.clone(), v_virtualWidgets.clone(), v_binding.clone()], "")], "value.map")?)], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_12, V::Null);
    }
    return Ok(v_t_12.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// defaultVirtualWidgets (made once)
/// @origin @ui-schema/react@0.0.0/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx:48#defaultVirtualWidgets (made once)
pub fn p_VirtualWidgetRenderer_defaultVirtualWidgets_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_VirtualWidgetRenderer_defaultVirtualWidgets_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_VirtualWidgetRenderer_defaultVirtualWidgets_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("VirtualWidgetRenderer_defaultVirtualWidgets_value"))?) {
        return Ok(property(&v_app, &crate::lit!("VirtualWidgetRenderer_defaultVirtualWidgets_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("VirtualWidgetRenderer_defaultVirtualWidgets_value"), obj_lit(vec![("default", V::Null), ("object", declared_value(crate::rt::with_typed(proc_value(p_ObjectRenderer_ObjectRendererBase, vec![], "ObjectRendererBase"), 2209869151, t_ObjectRenderer_ObjectRendererBase as usize), p_ObjectRenderer_ObjectRendererBase as ProcFn)), ("array", declared_value(crate::rt::with_typed(proc_value(p_VirtualWidgetRenderer_VirtualArrayRenderer, vec![], "VirtualArrayRenderer"), 2209869151, t_VirtualWidgetRenderer_VirtualArrayRenderer as usize), p_VirtualWidgetRenderer_VirtualArrayRenderer as ProcFn))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("VirtualWidgetRenderer_defaultVirtualWidgets_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of VirtualWidgetRenderer_VirtualWidgetRenderer (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_VirtualWidgetRenderer_VirtualWidgetRenderer(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_VirtualWidgetRenderer_VirtualWidgetRenderer(bound, a_0)); }
    let v_props: &V = a_0;
    let mut v_opt_6 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_props, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_props, "value")?));
    let mut v_virtualWidgetsProps = crate::rt::Lv::of((member_lit(v_props, "virtualWidgets")?));
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_6, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_6, (adapters::im_get_slot(&*v_schema, crate::slot!("type"), &crate::lit!("type"), "schema?.get")?));
    }
    let mut v_type = crate::rt::Lv::of(v_opt_6.clone());
    let mut v_t_8 = crate::rt::Lv::of(v_virtualWidgetsProps.clone());
    if !(truthy(&*v_t_8)) {
        crate::rt::put_v(&mut *v_t_8, (p_VirtualWidgetRenderer_defaultVirtualWidgets_value(&[], &[])?));
    }
    let mut v_virtualWidgets = crate::rt::Lv::of(v_t_8.clone());
    let mut v_Widget = crate::rt::Lv::of(member_lit(&*v_virtualWidgets, "default")?);
    if (truthy(&*v_type)) {
        crate::rt::put_v(&mut *v_t_13, (p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("array")])?));
        if (truthy(&*v_t_13)) {
            crate::rt::put_v(&mut *v_t_12, (p_schemaTypeIsDistinct_schemaTypeIsDistinct(&[], &[v_type.clone(), crate::lit!("array"), V::Undef])?));
            if !(truthy(&*v_t_12)) {
                crate::rt::put_v(&mut *v_t_12, (adapters::is_list_of(&*v_value)?));
            }
            crate::rt::put_v(&mut *v_t_13, v_t_12.clone());
        }
        if (truthy(&*v_t_13)) {
            crate::rt::put_v(&mut *v_Widget, member_lit(&*v_virtualWidgets, "array")?);
        } else {
            if (truthy(&(p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("object")])?))) {
                crate::rt::put_v(&mut *v_Widget, member_lit(&*v_virtualWidgets, "object")?);
            }
        }
    } else {
        if (truthy(&(adapters::is_list_of(&*v_value)?))) {
            crate::rt::put_v(&mut *v_Widget, member_lit(&*v_virtualWidgets, "array")?);
        } else {
            if (truthy(&(adapters::is_map_of(&*v_value)?))) {
                crate::rt::put_v(&mut *v_Widget, member_lit(&*v_virtualWidgets, "object")?);
            }
        }
    }
    if (truthy(&*v_Widget)) {
        crate::rt::put_v(&mut *v_t_18, (adapters::port("framework.element", &[v_Widget.clone(), merge_then(&[(*v_props).clone()], vec![("value", v_value.clone())])?], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_18, V::Null);
    }
    return Ok(v_t_18.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// VirtualWidgetRenderer (packages/react/src/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx:54#VirtualWidgetRenderer
pub fn p_VirtualWidgetRenderer_VirtualWidgetRenderer(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_VirtualWidgetRenderer_VirtualWidgetRenderer(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_6 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_props, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_props, "value")?));
    let mut v_virtualWidgetsProps = crate::rt::Lv::of((member_lit(v_props, "virtualWidgets")?));
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_6, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_6, (adapters::im_get_slot(&*v_schema, crate::slot!("type"), &crate::lit!("type"), "schema?.get")?));
    }
    let mut v_type = crate::rt::Lv::of(v_opt_6.clone());
    let mut v_t_8 = crate::rt::Lv::of(v_virtualWidgetsProps.clone());
    if !(truthy(&*v_t_8)) {
        crate::rt::put_v(&mut *v_t_8, (p_VirtualWidgetRenderer_defaultVirtualWidgets_value(&[], &[])?));
    }
    let mut v_virtualWidgets = crate::rt::Lv::of(v_t_8.clone());
    let mut v_Widget = crate::rt::Lv::of(member_lit(&*v_virtualWidgets, "default")?);
    if (truthy(&*v_type)) {
        crate::rt::put_v(&mut *v_t_13, (p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("array")])?));
        if (truthy(&*v_t_13)) {
            crate::rt::put_v(&mut *v_t_12, (p_schemaTypeIsDistinct_schemaTypeIsDistinct(&[], &[v_type.clone(), crate::lit!("array"), V::Undef])?));
            if !(truthy(&*v_t_12)) {
                crate::rt::put_v(&mut *v_t_12, (adapters::is_list_of(&*v_value)?));
            }
            crate::rt::put_v(&mut *v_t_13, v_t_12.clone());
        }
        if (truthy(&*v_t_13)) {
            crate::rt::put_v(&mut *v_Widget, member_lit(&*v_virtualWidgets, "array")?);
        } else {
            if (truthy(&(p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("object")])?))) {
                crate::rt::put_v(&mut *v_Widget, member_lit(&*v_virtualWidgets, "object")?);
            }
        }
    } else {
        if (truthy(&(adapters::is_list_of(&*v_value)?))) {
            crate::rt::put_v(&mut *v_Widget, member_lit(&*v_virtualWidgets, "array")?);
        } else {
            if (truthy(&(adapters::is_map_of(&*v_value)?))) {
                crate::rt::put_v(&mut *v_Widget, member_lit(&*v_virtualWidgets, "object")?);
            }
        }
    }
    if (truthy(&*v_Widget)) {
        crate::rt::put_v(&mut *v_t_18, (adapters::port("framework.element", &[v_Widget.clone(), merge_then(&[(*v_props).clone()], vec![("value", v_value.clone())])?], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_18, V::Null);
    }
    return Ok(v_t_18.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaPluginsAdapter_schemaPluginsAdapterBuilder (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaPluginsAdapter_schemaPluginsAdapterBuilder(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaPluginsAdapter_schemaPluginsAdapterBuilder(bound, a_0)); }
    let ao_typed_args = [a_0.clone()];
    let args: &[V] = &ao_typed_args;
    let v_schemaPlugins = args.get(0).unwrap_or(&V::Undef);
    return Ok(proc_value(p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87, vec![(*v_schemaPlugins).clone()], "SchemaPluginsAdapter"));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// schemaPluginsAdapterBuilder (packages/react/src/SchemaPluginsAdapter/SchemaPluginsAdapter.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaPluginsAdapter/SchemaPluginsAdapter.tsx:8#schemaPluginsAdapterBuilder
pub fn p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder(bound: &[V], args: &[V]) -> R {
    let v_schemaPlugins = args.get(0).unwrap_or(&V::Undef);
    return Ok(proc_value(p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87, vec![(*v_schemaPlugins).clone()], "SchemaPluginsAdapter"));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of isInvalid_isInvalid (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_isInvalid_isInvalid(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_isInvalid_isInvalid(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_validity = args.get(0).unwrap_or(&V::Undef);
    let mut v_count_ = arg(args, 1);
    if matches!(v_count_, V::Undef) {
        crate::rt::put_v(&mut v_count_, V::Bool(false));
    }
    return Ok((p_isInvalid_searchRecursive(&[], &[(*v_validity).clone(), v_count_.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// isInvalid (packages/react/src/isInvalid/isInvalid.ts)
/// @origin @ui-schema/react@0.0.0/isInvalid/isInvalid.ts:38#isInvalid
pub fn p_isInvalid_isInvalid(bound: &[V], args: &[V]) -> R {
    let v_validity = args.get(0).unwrap_or(&V::Undef);
    let mut v_count_ = arg(args, 1);
    if matches!(v_count_, V::Undef) {
        crate::rt::put_v(&mut v_count_, V::Bool(false));
    }
    return Ok((p_isInvalid_searchRecursive(&[], &[(*v_validity).clone(), v_count_.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIMeta_UIMetaProvider_lambda_6 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIMeta_UIMetaProvider_lambda_6(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIMeta_UIMetaProvider_lambda_6(bound)); }
    crate::rt::reuse_call_with(p_UIMeta_UIMetaProvider_lambda_6_site(), bound, || [], usize::MAX, "", || false, |_, _| t_UIMeta_UIMetaProvider_lambda_6_run(bound))
}
fn t_UIMeta_UIMetaProvider_lambda_6_run(bound: &[V]) -> R {
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_props = V::Undef;
    let v_props: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_props) };
    let mut v_opt_1 = crate::rt::Lv::of(member_lit(&v_props, "binding")?);
    let mut v_t_2 = crate::rt::Lv::of((if ((strict_eq(&*v_opt_1, &V::Null)) || matches!(*v_opt_1, V::Undef)) { V::Undef } else { member_lit(&*v_opt_1, "matchWidget")? }));
    return Ok(merge_then(&[member_lit(&v_props, "binding")?], vec![("matchWidget", (if (truthy(&*v_t_2)) { v_t_2.clone() } else { declared_value(proc_value(p_matchWidget_matchWidget, vec![], "matchWidget"), p_matchWidget_matchWidget as ProcFn) }))])?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIMeta_UIMetaProvider_lambda_6 (packages/react/src/UIMeta/UIMeta.tsx)
/// @origin @ui-schema/react@0.0.0/UIMeta/UIMeta.tsx:65#UIMeta_UIMetaProvider_lambda_6
fn p_UIMeta_UIMetaProvider_lambda_6_site() -> usize { static SITE: u8 = 0; &SITE as *const u8 as usize }
pub fn p_UIMeta_UIMetaProvider_lambda_6(bound: &[V], args: &[V]) -> R {
    crate::rt::reuse_call(p_UIMeta_UIMetaProvider_lambda_6_site(), bound, args, usize::MAX, "", p_UIMeta_UIMetaProvider_lambda_6_run)
}
fn p_UIMeta_UIMetaProvider_lambda_6_run(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_props = V::Undef;
    let v_props: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_props) };
    let mut v_opt_1 = crate::rt::Lv::of(member_lit(&v_props, "binding")?);
    let mut v_t_2 = crate::rt::Lv::of((if ((strict_eq(&*v_opt_1, &V::Null)) || matches!(*v_opt_1, V::Undef)) { V::Undef } else { member_lit(&*v_opt_1, "matchWidget")? }));
    return Ok(merge_then(&[member_lit(&v_props, "binding")?], vec![("matchWidget", (if (truthy(&*v_t_2)) { v_t_2.clone() } else { declared_value(proc_value(p_matchWidget_matchWidget, vec![], "matchWidget"), p_matchWidget_matchWidget as ProcFn) }))])?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIMetaContextObj (made once)
/// @origin @ui-schema/react@0.0.0/UIMeta/UIMeta.tsx:40#UIMetaContextObj (made once)
pub fn p_UIMeta_UIMetaContextObj_value(bound: &[V], args: &[V]) -> R {
    let mut v_field_1 = crate::rt::Lv::undef();
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIMeta_UIMetaContextObj_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIMeta_UIMetaContextObj_value"))?);
    } else {
        crate::rt::put_v(&mut *v_field_1, obj_lit(vec![("name", crate::lit!("WidgetOverrideRenderer")), ("index", n(-1.0_f64)), ("plugin", V::Null), ("Component", crate::rt::with_typed(proc_value(p_UIMeta_UIMetaContextObj_value_lambda_222, vec![], "Component"), 2209869151, t_UIMeta_UIMetaContextObj_value_lambda_222 as usize))]));
        crate::rt::put_v(&mut *v_port_2, adapters::context_new(&[obj_lit(vec![("t", crate::rt::with_typed(proc_value(p_UIMeta_UIMetaContextObj_value_lambda_221, vec![], "t"), 2209869151, t_UIMeta_UIMetaContextObj_value_lambda_221 as usize)), ("Next", v_field_1.clone())])]) /* state.context */?);
        let _ = put(&v_app, &crate::lit!("UIMeta_UIMetaContextObj_value"), v_port_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIMeta_UIMetaContextObj_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStoreProvider_UIStoreProvider_lambda_7 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStoreProvider_UIStoreProvider_lambda_7(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStoreProvider_UIStoreProvider_lambda_7(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_showValidity = V::Undef;
    let v_showValidity: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_showValidity) };
    let mut ao_h_store = V::Undef;
    let v_store: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_store) };
    return Ok(obj_lit(vec![("showValidity", v_showValidity.clone()), ("store", v_store.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStoreProvider_UIStoreProvider_lambda_7 (packages/react/src/UIStore/UIStoreProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStoreProvider.tsx:36#UIStoreProvider_UIStoreProvider_lambda_7
pub fn p_UIStoreProvider_UIStoreProvider_lambda_7(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_showValidity = V::Undef;
    let v_showValidity: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_showValidity) };
    let mut ao_h_store = V::Undef;
    let v_store: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_store) };
    return Ok(obj_lit(vec![("showValidity", v_showValidity.clone()), ("store", v_store.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStoreContextObj (made once)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStoreProvider.tsx:12#UIStoreContextObj (made once)
pub fn p_UIStoreProvider_UIStoreContextObj_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIStoreProvider_UIStoreContextObj_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIStoreProvider_UIStoreContextObj_value"))?);
    } else {
        crate::rt::put_v(&mut *v_port_1, adapters::context_new(&[obj(vec![])]) /* state.context */?);
        let _ = put(&v_app, &crate::lit!("UIStoreProvider_UIStoreContextObj_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIStoreProvider_UIStoreContextObj_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isRootProps (packages/react/src/WidgetEngine/WidgetEngine.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/WidgetEngine.tsx:79#isRootProps
pub fn p_WidgetEngine_isRootProps(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    return Ok(V::Bool(strict_eq(&member_lit(v_props, "isRoot")?, &V::Bool(true))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of applyWidgetEngine_applyWidgetEngine_lambda_38 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_applyWidgetEngine_applyWidgetEngine_lambda_38(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_applyWidgetEngine_applyWidgetEngine_lambda_38(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_p: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_CustomWidget = V::Undef;
    let v_CustomWidget: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_CustomWidget) };
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), 2209869151, t_WidgetEngine_WidgetEngine as usize), p_WidgetEngine_WidgetEngine as ProcFn), merge_then(&[v_p.clone()], vec![("WidgetOverride", v_CustomWidget.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// applyWidgetEngine_applyWidgetEngine_lambda_38 (packages/react/src/applyWidgetEngine/applyWidgetEngine.tsx)
/// @origin @ui-schema/react@0.0.0/applyWidgetEngine/applyWidgetEngine.tsx:34#applyWidgetEngine_applyWidgetEngine_lambda_38
pub fn p_applyWidgetEngine_applyWidgetEngine_lambda_38(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_p: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_CustomWidget = V::Undef;
    let v_CustomWidget: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_CustomWidget) };
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), 2209869151, t_WidgetEngine_WidgetEngine as usize), p_WidgetEngine_WidgetEngine as ProcFn), merge_then(&[v_p.clone()], vec![("WidgetOverride", v_CustomWidget.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of applyWidgetEngine_injectWidgetEngine_lambda_39 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_applyWidgetEngine_injectWidgetEngine_lambda_39(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_applyWidgetEngine_injectWidgetEngine_lambda_39(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_p: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_Wrapper = V::Undef;
    let v_Wrapper: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_Wrapper) };
    let mut ao_h_CustomWidget = V::Undef;
    let v_CustomWidget: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_CustomWidget) };
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), 2209869151, t_WidgetEngine_WidgetEngine as usize), p_WidgetEngine_WidgetEngine as ProcFn), merge_then(&[v_p.clone()], vec![("StackWrapper", v_Wrapper.clone()), ("WidgetOverride", v_CustomWidget.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// applyWidgetEngine_injectWidgetEngine_lambda_39 (packages/react/src/applyWidgetEngine/applyWidgetEngine.tsx)
/// @origin @ui-schema/react@0.0.0/applyWidgetEngine/applyWidgetEngine.tsx:51#applyWidgetEngine_injectWidgetEngine_lambda_39
pub fn p_applyWidgetEngine_injectWidgetEngine_lambda_39(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_p: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_Wrapper = V::Undef;
    let v_Wrapper: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_Wrapper) };
    let mut ao_h_CustomWidget = V::Undef;
    let v_CustomWidget: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_CustomWidget) };
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), 2209869151, t_WidgetEngine_WidgetEngine as usize), p_WidgetEngine_WidgetEngine as ProcFn), merge_then(&[v_p.clone()], vec![("StackWrapper", v_Wrapper.clone()), ("WidgetOverride", v_CustomWidget.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaResourceProvider_SchemaResourceProviderBase_lambda_40 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaResourceProvider_SchemaResourceProviderBase_lambda_40(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaResourceProvider_SchemaResourceProviderBase_lambda_40(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_resources = V::Undef;
    let v_resources: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_resources) };
    let mut ao_h_resource = V::Undef;
    let v_resource: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_resource) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_r_2 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::undef();
    if ((truthy(&v_resources)) && (truthy(&v_resource))) {
        return Err((adapters::port("js.new.Error", &[crate::lit!("Props resources and resource are mutually exclusive, provide schema + resources or use resources while building the resource.")], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_4, v_resource.clone());
        if !(truthy(&*v_t_4)) {
            if (truthy(&v_schema)) {
                crate::rt::put_v(&mut *v_r_2, p_SchemaResource_resourceFromSchema(&[], &[v_schema.clone(), obj_lit(vec![("resources", v_resources.clone())])])?);
                if (kind_is(&*v_r_2, "error")) {
                    return Ok(v_r_2.clone());
                } else {
                    crate::rt::put_v(&mut *v_t_3, v_r_2.clone());
                }
            } else {
                crate::rt::put_v(&mut *v_t_3, V::Undef);
            }
            crate::rt::put_v(&mut *v_t_4, v_t_3.clone());
        }
        return Ok(obj_lit(vec![("resource", v_t_4.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaResourceProvider_SchemaResourceProviderBase_lambda_40 (packages/react/src/SchemaResourceProvider/SchemaResourceProvider.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaResourceProvider/SchemaResourceProvider.tsx:30#SchemaResourceProvider_SchemaResourceProviderBase_lambda_40
pub fn p_SchemaResourceProvider_SchemaResourceProviderBase_lambda_40(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_resources = V::Undef;
    let v_resources: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_resources) };
    let mut ao_h_resource = V::Undef;
    let v_resource: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_resource) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_r_2 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::undef();
    if ((truthy(&v_resources)) && (truthy(&v_resource))) {
        return Err((adapters::port("js.new.Error", &[crate::lit!("Props resources and resource are mutually exclusive, provide schema + resources or use resources while building the resource.")], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_4, v_resource.clone());
        if !(truthy(&*v_t_4)) {
            if (truthy(&v_schema)) {
                crate::rt::put_v(&mut *v_r_2, p_SchemaResource_resourceFromSchema(&[], &[v_schema.clone(), obj_lit(vec![("resources", v_resources.clone())])])?);
                if (kind_is(&*v_r_2, "error")) {
                    return Ok(v_r_2.clone());
                } else {
                    crate::rt::put_v(&mut *v_t_3, v_r_2.clone());
                }
            } else {
                crate::rt::put_v(&mut *v_t_3, V::Undef);
            }
            crate::rt::put_v(&mut *v_t_4, v_t_3.clone());
        }
        return Ok(obj_lit(vec![("resource", v_t_4.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResourceContext (made once)
/// @origin @ui-schema/react@0.0.0/SchemaResourceProvider/SchemaResourceProvider.tsx:10#SchemaResourceContext (made once)
pub fn p_SchemaResourceProvider_SchemaResourceContext_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("SchemaResourceProvider_SchemaResourceContext_value"))?) {
        return Ok(property(&v_app, &crate::lit!("SchemaResourceProvider_SchemaResourceContext_value"))?);
    } else {
        crate::rt::put_v(&mut *v_port_1, adapters::context_new(&[obj_lit(vec![("resource", V::Undef)])]) /* state.context */?);
        let _ = put(&v_app, &crate::lit!("SchemaResourceProvider_SchemaResourceContext_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("SchemaResourceProvider_SchemaResourceContext_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of scopeUpdaterInternals_scopeUpdaterInternals_lambda_41 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_scopeUpdaterInternals_scopeUpdaterInternals_lambda_41(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_scopeUpdaterInternals_scopeUpdaterInternals_lambda_41(bound, a_0)); }
    crate::rt::reuse_call_with(p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_41_site(), bound, || [a_0.clone()], usize::MAX, "", || false, |_, _| t_scopeUpdaterInternals_scopeUpdaterInternals_lambda_41_run(bound, a_0))
}
fn t_scopeUpdaterInternals_scopeUpdaterInternals_lambda_41_run(bound: &[V], a_0: &V) -> R {
    let v_key: &V = a_0;
    let mut v_t_3 = crate::rt::Lv::undef();
    if (type_is(v_key, "number")) {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.List", &[], "List")?));
    } else {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.Map", &[], "Map")?));
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// scopeUpdaterInternals_scopeUpdaterInternals_lambda_41 (packages/react/src/storeScopeUpdater/scopeUpdaterInternals.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterInternals.ts:15#scopeUpdaterInternals_scopeUpdaterInternals_lambda_41
fn p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_41_site() -> usize { static SITE: u8 = 0; &SITE as *const u8 as usize }
pub fn p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_41(bound: &[V], args: &[V]) -> R {
    crate::rt::reuse_call(p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_41_site(), bound, args, usize::MAX, "", p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_41_run)
}
fn p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_41_run(bound: &[V], args: &[V]) -> R {
    let v_key = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_3 = crate::rt::Lv::undef();
    if (type_is(v_key, "number")) {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.List", &[], "List")?));
    } else {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.Map", &[], "Map")?));
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of scopeUpdaterInternals_scopeUpdaterInternals_lambda_42 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_scopeUpdaterInternals_scopeUpdaterInternals_lambda_42(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_scopeUpdaterInternals_scopeUpdaterInternals_lambda_42(bound)); }
    crate::rt::reuse_call_with(p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_42_site(), bound, || [], usize::MAX, "", || false, |_, _| t_scopeUpdaterInternals_scopeUpdaterInternals_lambda_42_run(bound))
}
fn t_scopeUpdaterInternals_scopeUpdaterInternals_lambda_42_run(bound: &[V]) -> R {
    return Ok((adapters::port("immutable.Map", &[obj_lit(vec![("self", (adapters::port("immutable.Map", &[], "Map")?))])], "Map")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// scopeUpdaterInternals_scopeUpdaterInternals_lambda_42 (packages/react/src/storeScopeUpdater/scopeUpdaterInternals.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterInternals.ts:16#scopeUpdaterInternals_scopeUpdaterInternals_lambda_42
fn p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_42_site() -> usize { static SITE: u8 = 0; &SITE as *const u8 as usize }
pub fn p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_42(bound: &[V], args: &[V]) -> R {
    crate::rt::reuse_call(p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_42_site(), bound, args, usize::MAX, "", p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_42_run)
}
fn p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_42_run(bound: &[V], args: &[V]) -> R {
    return Ok((adapters::port("immutable.Map", &[obj_lit(vec![("self", (adapters::port("immutable.Map", &[], "Map")?))])], "Map")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43(bound, a_0)); }
    crate::rt::reuse_call_with(p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43_site(), bound, || [a_0.clone()], usize::MAX, "", || false, |_, _| t_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43_run(bound, a_0))
}
fn t_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43_run(bound: &[V], a_0: &V) -> R {
    let v_key: &V = a_0;
    let mut v_t_3 = crate::rt::Lv::undef();
    if (type_is(v_key, "number")) {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.List", &[], "List")?));
    } else {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.Map", &[], "Map")?));
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43 (packages/react/src/storeScopeUpdater/scopeUpdaterInternals.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterInternals.ts:40#scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43
fn p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43_site() -> usize { static SITE: u8 = 0; &SITE as *const u8 as usize }
pub fn p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43(bound: &[V], args: &[V]) -> R {
    crate::rt::reuse_call(p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43_site(), bound, args, usize::MAX, "", p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43_run)
}
fn p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43_run(bound: &[V], args: &[V]) -> R {
    let v_key = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_3 = crate::rt::Lv::undef();
    if (type_is(v_key, "number")) {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.List", &[], "List")?));
    } else {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.Map", &[], "Map")?));
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of scopeUpdaterInternals_scopeUpdaterInternals2_lambda_44 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_44(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_44(bound)); }
    crate::rt::reuse_call_with(p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_44_site(), bound, || [], usize::MAX, "", || false, |_, _| t_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_44_run(bound))
}
fn t_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_44_run(bound: &[V]) -> R {
    return Ok((adapters::port("immutable.Map", &[obj_lit(vec![("self", (adapters::port("immutable.Map", &[], "Map")?))])], "Map")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// scopeUpdaterInternals_scopeUpdaterInternals2_lambda_44 (packages/react/src/storeScopeUpdater/scopeUpdaterInternals.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterInternals.ts:41#scopeUpdaterInternals_scopeUpdaterInternals2_lambda_44
fn p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_44_site() -> usize { static SITE: u8 = 0; &SITE as *const u8 as usize }
pub fn p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_44(bound: &[V], args: &[V]) -> R {
    crate::rt::reuse_call(p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_44_site(), bound, args, usize::MAX, "", p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_44_run)
}
fn p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_44_run(bound: &[V], args: &[V]) -> R {
    return Ok((adapters::port("immutable.Map", &[obj_lit(vec![("self", (adapters::port("immutable.Map", &[], "Map")?))])], "Map")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of scopeUpdaterValidity_scopeUpdaterValidity_lambda_45 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_scopeUpdaterValidity_scopeUpdaterValidity_lambda_45(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_scopeUpdaterValidity_scopeUpdaterValidity_lambda_45(bound, a_0)); }
    crate::rt::reuse_call_with(p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_45_site(), bound, || [a_0.clone()], usize::MAX, "", || false, |_, _| t_scopeUpdaterValidity_scopeUpdaterValidity_lambda_45_run(bound, a_0))
}
fn t_scopeUpdaterValidity_scopeUpdaterValidity_lambda_45_run(bound: &[V], a_0: &V) -> R {
    let v_key: &V = a_0;
    let mut v_t_3 = crate::rt::Lv::undef();
    if (type_is(v_key, "number")) {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.List", &[], "List")?));
    } else {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.Map", &[], "Map")?));
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// scopeUpdaterValidity_scopeUpdaterValidity_lambda_45 (packages/react/src/storeScopeUpdater/scopeUpdaterValidity.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterValidity.ts:13#scopeUpdaterValidity_scopeUpdaterValidity_lambda_45
fn p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_45_site() -> usize { static SITE: u8 = 0; &SITE as *const u8 as usize }
pub fn p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_45(bound: &[V], args: &[V]) -> R {
    crate::rt::reuse_call(p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_45_site(), bound, args, usize::MAX, "", p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_45_run)
}
fn p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_45_run(bound: &[V], args: &[V]) -> R {
    let v_key = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_3 = crate::rt::Lv::undef();
    if (type_is(v_key, "number")) {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.List", &[], "List")?));
    } else {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.Map", &[], "Map")?));
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of scopeUpdaterValidity_scopeUpdaterValidity_lambda_46 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_scopeUpdaterValidity_scopeUpdaterValidity_lambda_46(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_scopeUpdaterValidity_scopeUpdaterValidity_lambda_46(bound)); }
    crate::rt::reuse_call_with(p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_46_site(), bound, || [], usize::MAX, "", || false, |_, _| t_scopeUpdaterValidity_scopeUpdaterValidity_lambda_46_run(bound))
}
fn t_scopeUpdaterValidity_scopeUpdaterValidity_lambda_46_run(bound: &[V]) -> R {
    return Ok((adapters::port("immutable.Map", &[obj(vec![])], "Map")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// scopeUpdaterValidity_scopeUpdaterValidity_lambda_46 (packages/react/src/storeScopeUpdater/scopeUpdaterValidity.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterValidity.ts:14#scopeUpdaterValidity_scopeUpdaterValidity_lambda_46
fn p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_46_site() -> usize { static SITE: u8 = 0; &SITE as *const u8 as usize }
pub fn p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_46(bound: &[V], args: &[V]) -> R {
    crate::rt::reuse_call(p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_46_site(), bound, args, usize::MAX, "", p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_46_run)
}
fn p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_46_run(bound: &[V], args: &[V]) -> R {
    return Ok((adapters::port("immutable.Map", &[obj(vec![])], "Map")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of scopeUpdaterValues_scopeUpdaterValues_lambda_47 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_scopeUpdaterValues_scopeUpdaterValues_lambda_47(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_scopeUpdaterValues_scopeUpdaterValues_lambda_47(bound, a_0)); }
    crate::rt::reuse_call_with(p_scopeUpdaterValues_scopeUpdaterValues_lambda_47_site(), bound, || [a_0.clone()], usize::MAX, "", || false, |_, _| t_scopeUpdaterValues_scopeUpdaterValues_lambda_47_run(bound, a_0))
}
fn t_scopeUpdaterValues_scopeUpdaterValues_lambda_47_run(bound: &[V], a_0: &V) -> R {
    let v_key: &V = a_0;
    let mut v_t_3 = crate::rt::Lv::undef();
    if (type_is(v_key, "number")) {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.List", &[], "List")?));
    } else {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.OrderedMap", &[], "OrderedMap")?));
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// scopeUpdaterValues_scopeUpdaterValues_lambda_47 (packages/react/src/storeScopeUpdater/scopeUpdaterValues.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterValues.ts:17#scopeUpdaterValues_scopeUpdaterValues_lambda_47
fn p_scopeUpdaterValues_scopeUpdaterValues_lambda_47_site() -> usize { static SITE: u8 = 0; &SITE as *const u8 as usize }
pub fn p_scopeUpdaterValues_scopeUpdaterValues_lambda_47(bound: &[V], args: &[V]) -> R {
    crate::rt::reuse_call(p_scopeUpdaterValues_scopeUpdaterValues_lambda_47_site(), bound, args, usize::MAX, "", p_scopeUpdaterValues_scopeUpdaterValues_lambda_47_run)
}
fn p_scopeUpdaterValues_scopeUpdaterValues_lambda_47_run(bound: &[V], args: &[V]) -> R {
    let v_key = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_3 = crate::rt::Lv::undef();
    if (type_is(v_key, "number")) {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.List", &[], "List")?));
    } else {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.OrderedMap", &[], "OrderedMap")?));
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of storeUpdater_createActionsReducer_lambda_48 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_storeUpdater_createActionsReducer_lambda_48(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_storeUpdater_createActionsReducer_lambda_48(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_actions: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_handlersMap = V::Undef;
    let v_handlersMap: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_handlersMap) };
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_1, &crate::lit!("actionsList"), V::Undef).map(|_| V::Null)?;
    if (kind_is(&v_actions, "list")) {
        let _ = put(&*v_scope_1, &crate::lit!("actionsList"), v_actions.clone()).map(|_| V::Null)?;
    } else {
        let _ = put(&*v_scope_1, &crate::lit!("actionsList"), arr(vec![v_actions.clone()])).map(|_| V::Null)?;
    }
    return Ok(proc_value(p_storeUpdater_createActionsReducer_lambda_48_lambda_228, vec![v_handlersMap.clone(), v_scope_1.clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// storeUpdater_createActionsReducer_lambda_48 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:276#storeUpdater_createActionsReducer_lambda_48
pub fn p_storeUpdater_createActionsReducer_lambda_48(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_actions: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_handlersMap = V::Undef;
    let v_handlersMap: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_handlersMap) };
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_1, &crate::lit!("actionsList"), V::Undef).map(|_| V::Null)?;
    if (kind_is(&v_actions, "list")) {
        let _ = put(&*v_scope_1, &crate::lit!("actionsList"), v_actions.clone()).map(|_| V::Null)?;
    } else {
        let _ = put(&*v_scope_1, &crate::lit!("actionsList"), arr(vec![v_actions.clone()])).map(|_| V::Null)?;
    }
    return Ok(proc_value(p_storeUpdater_createActionsReducer_lambda_48_lambda_228, vec![v_handlersMap.clone(), v_scope_1.clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeActionHandlersMap (made once)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:78#storeActionHandlersMap (made once)
pub fn p_storeUpdater_storeActionHandlersMap_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_storeUpdater_storeActionHandlersMap_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_storeUpdater_storeActionHandlersMap_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("storeUpdater_storeActionHandlersMap_value"))?) {
        return Ok(property(&v_app, &crate::lit!("storeUpdater_storeActionHandlersMap_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("storeUpdater_storeActionHandlersMap_value"), obj_lit(vec![("list-item-add", proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_229, vec![], "list-item-add")), ("list-item-delete", proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_230, vec![], "list-item-delete")), ("list-item-move", proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_231, vec![], "list-item-move")), ("set", proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_232, vec![], "set")), ("update", proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_233, vec![], "update")), ("delete", proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_234, vec![], "delete"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("storeUpdater_storeActionHandlersMap_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIApi_reducer (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIApi_reducer(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIApi_reducer(bound, a_0, a_1)); }
    let v_state: &V = a_0;
    let v_action: &V = a_1;
    if (strict_eq(&member_lit(v_action, "type")?, &crate::lit!("SCHEMA_LOADED"))) {
        return Ok((call_text(&proc_value(p_UIApi_reducer_lambda_235, vec![(*v_state).clone(), (*v_action).clone()], ""), &[], "")?));
    } else {
        return Ok((*v_state).clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// reducer (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:97#reducer
pub fn p_UIApi_reducer(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIApi_reducer(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_state = args.get(0).unwrap_or(&V::Undef);
    let v_action = args.get(1).unwrap_or(&V::Undef);
    if (strict_eq(&member_lit(v_action, "type")?, &crate::lit!("SCHEMA_LOADED"))) {
        return Ok((call_text(&proc_value(p_UIApi_reducer_lambda_235, vec![(*v_state).clone(), (*v_action).clone()], ""), &[], "")?));
    } else {
        return Ok((*v_state).clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIApi_initialState (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIApi_initialState(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIApi_initialState(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_opt_10 = crate::rt::Lv::undef();
    let mut v_value_9 = crate::rt::Lv::undef();
    let mut v_cachedRaw = crate::rt::Lv::undef();
    let mut v_caught_11 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_e = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_t_19 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("noCache"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(v_arg_0, "noCache")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, V::Bool(false));
    }
    let mut v_noCache = crate::rt::Lv::of(v_part_2.clone());
    let mut v_cached = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::of(not(&V::Bool(truthy(&*v_noCache))));
    if truthy(&*v_t_4) {
        crate::rt::put_v(&mut *v_t_4, not(&is_undefined(&(adapters::port("js.global.window", &[], "")?))));
    }
    let mut v_t_6 = crate::rt::Lv::of(v_t_4.clone());
    if (truthy(&*v_t_6)) {
        crate::rt::put_v(&mut *v_t_6, not(&is_undefined(&member_lit(&(adapters::port("js.global.window", &[], "")?), "localStorage")?)));
    }
    if (truthy(&*v_t_6)) {
        crate::rt::put_v(&mut *v_port_7, adapters::port("js.global.window", &[], "")?);
        if ((strict_eq(&*v_port_7, &V::Null)) || matches!(*v_port_7, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_10, V::Undef);
        } else if ((strict_eq(&member_lit(&*v_port_7, "localStorage")?, &V::Null)) || matches!(member_lit(&*v_port_7, "localStorage")?, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_10, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_value_9, p_UIApi_schemaLocalCachePath_value(&[], &[])?);
            crate::rt::put_v(&mut *v_opt_10, (method_call(&member_lit(&*v_port_7, "localStorage")?, &crate::lit!("getItem"), &[v_value_9.clone()], true, false, "window?.localStorage?.getItem")?));
        }
        crate::rt::put_v(&mut *v_cachedRaw, v_opt_10.clone());
        if (truthy(&*v_cachedRaw)) {
            crate::rt::put_v(&mut *v_caught_11, V::Null);
            if (true) {
                match adapters::port("js.JSON.parse", &[v_cachedRaw.clone()], "JSON.parse") { Ok(x) => { *v_port_14 = x; } Err(e) => { *v_caught_11 = e; } }
                if (!strict_eq(&*v_caught_11, &V::Null)) {
                } else {
                    crate::rt::put_v(&mut *v_cached, v_port_14.clone());
                }
            }
            if (!strict_eq(&*v_caught_11, &V::Null)) {
                crate::rt::put_v(&mut *v_e, (if (kind_is(&*v_caught_11, "error")) { get(&*v_caught_11, "value")? } else { v_caught_11.clone() }));
                if (strict_eq(&(crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?), &crate::lit!("development"))) {
                    crate::rt::put_v(&mut *v_port_16, adapters::port("js.console.error", &[crate::lit!("invalid localStorage schema cache"), v_e.clone()], "console.error")?);
                }
            }
        }
    }
    if (truthy(&*v_cached)) {
        crate::rt::put_v(&mut *v_t_19, (p_createMap_createOrderedMap(&[], &[v_cached.clone()])?));
    } else {
        crate::rt::put_v(&mut *v_t_19, (adapters::port("immutable.Map", &[], "Map")?));
    }
    return Ok((adapters::port("immutable.Map", &[obj_lit(vec![("schemas", v_t_19.clone())])], "Map")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// initialState (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:69#initialState
pub fn p_UIApi_initialState(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIApi_initialState(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_opt_10 = crate::rt::Lv::undef();
    let mut v_value_9 = crate::rt::Lv::undef();
    let mut v_cachedRaw = crate::rt::Lv::undef();
    let mut v_caught_11 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_e = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_t_19 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("noCache"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(v_arg_0, "noCache")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, V::Bool(false));
    }
    let mut v_noCache = crate::rt::Lv::of(v_part_2.clone());
    let mut v_cached = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::of(not(&V::Bool(truthy(&*v_noCache))));
    if truthy(&*v_t_4) {
        crate::rt::put_v(&mut *v_t_4, not(&is_undefined(&(adapters::port("js.global.window", &[], "")?))));
    }
    let mut v_t_6 = crate::rt::Lv::of(v_t_4.clone());
    if (truthy(&*v_t_6)) {
        crate::rt::put_v(&mut *v_t_6, not(&is_undefined(&member_lit(&(adapters::port("js.global.window", &[], "")?), "localStorage")?)));
    }
    if (truthy(&*v_t_6)) {
        crate::rt::put_v(&mut *v_port_7, adapters::port("js.global.window", &[], "")?);
        if ((strict_eq(&*v_port_7, &V::Null)) || matches!(*v_port_7, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_10, V::Undef);
        } else if ((strict_eq(&member_lit(&*v_port_7, "localStorage")?, &V::Null)) || matches!(member_lit(&*v_port_7, "localStorage")?, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_10, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_value_9, p_UIApi_schemaLocalCachePath_value(&[], &[])?);
            crate::rt::put_v(&mut *v_opt_10, (method_call(&member_lit(&*v_port_7, "localStorage")?, &crate::lit!("getItem"), &[v_value_9.clone()], true, false, "window?.localStorage?.getItem")?));
        }
        crate::rt::put_v(&mut *v_cachedRaw, v_opt_10.clone());
        if (truthy(&*v_cachedRaw)) {
            crate::rt::put_v(&mut *v_caught_11, V::Null);
            if (true) {
                match adapters::port("js.JSON.parse", &[v_cachedRaw.clone()], "JSON.parse") { Ok(x) => { *v_port_14 = x; } Err(e) => { *v_caught_11 = e; } }
                if (!strict_eq(&*v_caught_11, &V::Null)) {
                } else {
                    crate::rt::put_v(&mut *v_cached, v_port_14.clone());
                }
            }
            if (!strict_eq(&*v_caught_11, &V::Null)) {
                crate::rt::put_v(&mut *v_e, (if (kind_is(&*v_caught_11, "error")) { get(&*v_caught_11, "value")? } else { v_caught_11.clone() }));
                if (strict_eq(&(crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?), &crate::lit!("development"))) {
                    crate::rt::put_v(&mut *v_port_16, adapters::port("js.console.error", &[crate::lit!("invalid localStorage schema cache"), v_e.clone()], "console.error")?);
                }
            }
        }
    }
    if (truthy(&*v_cached)) {
        crate::rt::put_v(&mut *v_t_19, (p_createMap_createOrderedMap(&[], &[v_cached.clone()])?));
    } else {
        crate::rt::put_v(&mut *v_t_19, (adapters::port("immutable.Map", &[], "Map")?));
    }
    return Ok((adapters::port("immutable.Map", &[obj_lit(vec![("schemas", v_t_19.clone())])], "Map")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIApi_UIApiProvider_lambda_49 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIApi_UIApiProvider_lambda_49(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIApi_UIApiProvider_lambda_49(bound, a_0)); }
    let v_url: &V = a_0;
    let mut ao_h_loadSchema = V::Undef;
    let v_loadSchema: &V = bound_lent(bound, 0, &mut ao_h_loadSchema);
    let mut ao_h_dispatch = V::Undef;
    let v_dispatch: &V = bound_lent(bound, 1, &mut ao_h_dispatch);
    let mut ao_h_noCache = V::Undef;
    let v_noCache: &V = bound_lent(bound, 2, &mut ao_h_noCache);
    let mut t_obj_7: Option<std::rc::Rc<R_UIApischemasLoaded>> = None;
    let mut g_obj_7 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::of(V::Bool(strict_eq(&member(&member_lit(&(p_UIApi_schemasLoaded_value(&[], &[])?), "schemas")?, &v_url)?, &crate::lit!("start"))));
    if truthy(&not(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, V::Bool(strict_eq(&member(&member_lit(&(p_UIApi_schemasLoaded_value(&[], &[])?), "schemas")?, &v_url)?, &V::Bool(true))));
    }
    if (truthy(&*v_t_3)) {
        return Ok((adapters::port("js.Promise.resolve", &[member(&member_lit(&(p_UIApi_schemasLoaded_value(&[], &[])?), "schemas")?, &v_url)?], "Promise.resolve")?));
    } else {
        { let x = member_lit(&(p_UIApi_schemasLoaded_value(&[], &[])?), "schemas")?; match R_UIApischemasLoaded::from_v(&x) { Some(r) => { t_obj_7 = Some(r); } None => { t_obj_7 = None; *g_obj_7 = x; } } }
        let _ = put(&(match &t_obj_7 { Some(r) => r.to_v(), None => g_obj_7.clone() }), &v_url, crate::lit!("start")).map(|_| V::Null)?;
        return Ok((method_call(&(method_call(&((match crate::rt::typed_entry(&v_loadSchema, 2209869151) { Some((e, b)) => { let ao_a0: &V = &v_url; if crate::rt::typed_skips(&v_loadSchema, ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V) -> R>(e) }; t(b, ao_a0) } } None => (match crate::rt::typed_entry(&v_loadSchema, 2876370679) { Some((e, b)) => { let t: fn(&[V]) -> R = unsafe { std::mem::transmute::<usize, fn(&[V]) -> R>(e) }; t(b) } None => call_text(&v_loadSchema, &[v_url.clone()], "loadSchema") }) })?), &crate::lit!("then"), &[crate::rt::with_typed(proc_value(p_UIApi_UIApiProvider_lambda_49_lambda_236, vec![v_url.clone(), v_dispatch.clone(), v_noCache.clone()], ""), 2209869151, t_UIApi_UIApiProvider_lambda_49_lambda_236 as usize)], false, false, "")?), &crate::lit!("catch"), &[crate::rt::with_typed(proc_value(p_UIApi_UIApiProvider_lambda_49_lambda_237, vec![v_url.clone()], ""), 2876370679, t_UIApi_UIApiProvider_lambda_49_lambda_237 as usize)], false, false, "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIApi_UIApiProvider_lambda_49 (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:145#UIApi_UIApiProvider_lambda_49
pub fn p_UIApi_UIApiProvider_lambda_49(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_UIApi_UIApiProvider_lambda_49(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_url: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_loadSchema = V::Undef;
    let v_loadSchema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_loadSchema) };
    let mut ao_h_dispatch = V::Undef;
    let v_dispatch: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_dispatch) };
    let mut ao_h_noCache = V::Undef;
    let v_noCache: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_noCache) };
    let mut v_obj_7 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::of(V::Bool(strict_eq(&member(&member_lit(&(p_UIApi_schemasLoaded_value(&[], &[])?), "schemas")?, &v_url)?, &crate::lit!("start"))));
    if truthy(&not(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, V::Bool(strict_eq(&member(&member_lit(&(p_UIApi_schemasLoaded_value(&[], &[])?), "schemas")?, &v_url)?, &V::Bool(true))));
    }
    if (truthy(&*v_t_3)) {
        return Ok((adapters::port("js.Promise.resolve", &[member(&member_lit(&(p_UIApi_schemasLoaded_value(&[], &[])?), "schemas")?, &v_url)?], "Promise.resolve")?));
    } else {
        crate::rt::put_v(&mut *v_obj_7, member_lit(&(p_UIApi_schemasLoaded_value(&[], &[])?), "schemas")?);
        let _ = put(&*v_obj_7, &v_url, crate::lit!("start")).map(|_| V::Null)?;
        return Ok((method_call(&(method_call(&(call_text(&v_loadSchema, &[v_url.clone()], "loadSchema")?), &crate::lit!("then"), &[crate::rt::with_typed(proc_value(p_UIApi_UIApiProvider_lambda_49_lambda_236, vec![v_url.clone(), v_dispatch.clone(), v_noCache.clone()], ""), 2209869151, t_UIApi_UIApiProvider_lambda_49_lambda_236 as usize)], false, false, "")?), &crate::lit!("catch"), &[crate::rt::with_typed(proc_value(p_UIApi_UIApiProvider_lambda_49_lambda_237, vec![v_url.clone()], ""), 2876370679, t_UIApi_UIApiProvider_lambda_49_lambda_237 as usize)], false, false, "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIApi_UIApiProvider_lambda_50 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIApi_UIApiProvider_lambda_50(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIApi_UIApiProvider_lambda_50(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_state = V::Undef;
    let v_state: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_state) };
    let mut ao_h_loadSchemaFn = V::Undef;
    let v_loadSchemaFn: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_loadSchemaFn) };
    return Ok(obj_lit(vec![("schemas", (adapters::im_get_slot(&v_state, crate::slot!("schemas"), &crate::lit!("schemas"), "state.get")?)), ("loadSchema", v_loadSchemaFn.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIApi_UIApiProvider_lambda_50 (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:166#UIApi_UIApiProvider_lambda_50
pub fn p_UIApi_UIApiProvider_lambda_50(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_state = V::Undef;
    let v_state: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_state) };
    let mut ao_h_loadSchemaFn = V::Undef;
    let v_loadSchemaFn: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_loadSchemaFn) };
    return Ok(obj_lit(vec![("schemas", (adapters::im_get_slot(&v_state, crate::slot!("schemas"), &crate::lit!("schemas"), "state.get")?)), ("loadSchema", v_loadSchemaFn.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of extractValidity_extractValidity_lambda_51 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_extractValidity_extractValidity_lambda_51(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_extractValidity_extractValidity_lambda_51(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_p: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_Component = V::Undef;
    let v_Component: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_Component) };
    let mut v_opt_9 = crate::rt::Lv::undef();
    let mut v_r_1 = crate::rt::Lv::of(p_UIStoreProvider_useUIStore(&[], &[])?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_r_1, &crate::lit!("store"), &V::Null)?);
    let mut v_store = crate::rt::Lv::of((member_lit(&*v_r_1, "store")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(&*v_r_1, "showValidity")?));
    let mut v_r_5 = crate::rt::Lv::of(p_UIStoreActionsProvider_useUIStoreActions(&[], &[])?);
    let mut v_check_6 = crate::rt::Lv::of(destructure(&*v_r_5, &crate::lit!("onChange"), &V::Null)?);
    let mut v_onChange = crate::rt::Lv::of((member_lit(&*v_r_5, "onChange")?));
    if ((strict_eq(&*v_store, &V::Null)) || matches!(*v_store, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_9, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_9, (method_call(&*v_store, &crate::lit!("extractValidity"), &[member_lit(&v_p, "storeKeys")?], true, false, "store?.extractValidity")?));
    }
    let mut v_t_10 = crate::rt::Lv::of(member_lit(&v_p, "showValidity")?);
    return Ok((adapters::port("framework.element", &[v_Component.clone(), merge_then(&[v_p.clone()], vec![("validity", v_opt_9.clone()), ("onChange", v_onChange.clone()), ("showValidity", (if (truthy(&*v_t_10)) { v_t_10.clone() } else { v_showValidity.clone() }))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// extractValidity_extractValidity_lambda_51 (packages/react/src/UIStore/extractValidity.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/extractValidity.tsx:13#extractValidity_extractValidity_lambda_51
pub fn p_extractValidity_extractValidity_lambda_51(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_p: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_Component = V::Undef;
    let v_Component: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_Component) };
    let mut v_opt_9 = crate::rt::Lv::undef();
    let mut v_r_1 = crate::rt::Lv::of(p_UIStoreProvider_useUIStore(&[], &[])?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_r_1, &crate::lit!("store"), &V::Null)?);
    let mut v_store = crate::rt::Lv::of((member_lit(&*v_r_1, "store")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(&*v_r_1, "showValidity")?));
    let mut v_r_5 = crate::rt::Lv::of(p_UIStoreActionsProvider_useUIStoreActions(&[], &[])?);
    let mut v_check_6 = crate::rt::Lv::of(destructure(&*v_r_5, &crate::lit!("onChange"), &V::Null)?);
    let mut v_onChange = crate::rt::Lv::of((member_lit(&*v_r_5, "onChange")?));
    if ((strict_eq(&*v_store, &V::Null)) || matches!(*v_store, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_9, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_9, (method_call(&*v_store, &crate::lit!("extractValidity"), &[member_lit(&v_p, "storeKeys")?], true, false, "store?.extractValidity")?));
    }
    let mut v_t_10 = crate::rt::Lv::of(member_lit(&v_p, "showValidity")?);
    return Ok((adapters::port("framework.element", &[v_Component.clone(), merge_then(&[v_p.clone()], vec![("validity", v_opt_9.clone()), ("onChange", v_onChange.clone()), ("showValidity", (if (truthy(&*v_t_10)) { v_t_10.clone() } else { v_showValidity.clone() }))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of extractValue_extractValue_lambda_52 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_extractValue_extractValue_lambda_52(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_extractValue_extractValue_lambda_52(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_p: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_Component = V::Undef;
    let v_Component: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_Component) };
    let mut v_opt_9 = crate::rt::Lv::undef();
    let mut v_r_1 = crate::rt::Lv::of(p_UIStoreProvider_useUIStore(&[], &[])?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_r_1, &crate::lit!("store"), &V::Null)?);
    let mut v_store = crate::rt::Lv::of((member_lit(&*v_r_1, "store")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(&*v_r_1, "showValidity")?));
    let mut v_r_5 = crate::rt::Lv::of(p_UIStoreActionsProvider_useUIStoreActions(&[], &[])?);
    let mut v_check_6 = crate::rt::Lv::of(destructure(&*v_r_5, &crate::lit!("onChange"), &V::Null)?);
    let mut v_onChange = crate::rt::Lv::of((member_lit(&*v_r_5, "onChange")?));
    if ((strict_eq(&*v_store, &V::Null)) || matches!(*v_store, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_9, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_9, (method_call(&*v_store, &crate::lit!("extractValues"), &[member_lit(&v_p, "storeKeys")?], true, false, "store?.extractValues")?));
    }
    let mut v_values = crate::rt::Lv::of(v_opt_9.clone());
    let mut v_t_10 = crate::rt::Lv::of(member_lit(&v_p, "showValidity")?);
    return Ok((adapters::port("framework.element", &[v_Component.clone(), merge_list(&[v_p.clone(), obj_lit(vec![("showValidity", (if (truthy(&*v_t_10)) { v_t_10.clone() } else { v_showValidity.clone() })), ("onChange", v_onChange.clone())]), (if (truthy(&*v_values)) { v_values.clone() } else { obj(vec![]) })])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// extractValue_extractValue_lambda_52 (packages/react/src/UIStore/extractValue.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/extractValue.tsx:10#extractValue_extractValue_lambda_52
pub fn p_extractValue_extractValue_lambda_52(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_p: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_Component = V::Undef;
    let v_Component: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_Component) };
    let mut v_opt_9 = crate::rt::Lv::undef();
    let mut v_r_1 = crate::rt::Lv::of(p_UIStoreProvider_useUIStore(&[], &[])?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_r_1, &crate::lit!("store"), &V::Null)?);
    let mut v_store = crate::rt::Lv::of((member_lit(&*v_r_1, "store")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(&*v_r_1, "showValidity")?));
    let mut v_r_5 = crate::rt::Lv::of(p_UIStoreActionsProvider_useUIStoreActions(&[], &[])?);
    let mut v_check_6 = crate::rt::Lv::of(destructure(&*v_r_5, &crate::lit!("onChange"), &V::Null)?);
    let mut v_onChange = crate::rt::Lv::of((member_lit(&*v_r_5, "onChange")?));
    if ((strict_eq(&*v_store, &V::Null)) || matches!(*v_store, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_9, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_9, (method_call(&*v_store, &crate::lit!("extractValues"), &[member_lit(&v_p, "storeKeys")?], true, false, "store?.extractValues")?));
    }
    let mut v_values = crate::rt::Lv::of(v_opt_9.clone());
    let mut v_t_10 = crate::rt::Lv::of(member_lit(&v_p, "showValidity")?);
    return Ok((adapters::port("framework.element", &[v_Component.clone(), merge_list(&[v_p.clone(), obj_lit(vec![("showValidity", (if (truthy(&*v_t_10)) { v_t_10.clone() } else { v_showValidity.clone() })), ("onChange", v_onChange.clone())]), (if (truthy(&*v_values)) { v_values.clone() } else { obj(vec![]) })])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStore_UIStore_value_lambda_53 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStore_UIStore_value_lambda_53(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStore_UIStore_value_lambda_53(bound, a_0)); }
    let v_this: &V = a_0;
    let mut v_values = crate::rt::Lv::of(member_lit(v_this, "values")?);
    let mut v_t_3 = crate::rt::Lv::of((adapters::is_map_of(&*v_values)?));
    if !(truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, (adapters::is_list_of(&*v_values)?));
    }
    let mut v_t_5 = crate::rt::Lv::of(v_t_3.clone());
    if !(truthy(&*v_t_5)) {
        crate::rt::put_v(&mut *v_t_5, (adapters::is_record_of(&*v_values)?));
    }
    if (truthy(&*v_t_5)) {
        return Ok((adapters::lib_method("immutable.toJS", &[v_values.clone()], "values.toJS")?));
    } else {
        return Ok(v_values.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStore_UIStore_value_lambda_53 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:65#UIStore_UIStore_value_lambda_53
pub fn p_UIStore_UIStore_value_lambda_53(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIStore_UIStore_value_lambda_53(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_this = args.get(0).unwrap_or(&V::Undef);
    let mut v_values = crate::rt::Lv::of(member_lit(v_this, "values")?);
    let mut v_t_3 = crate::rt::Lv::of((adapters::is_map_of(&*v_values)?));
    if !(truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, (adapters::is_list_of(&*v_values)?));
    }
    let mut v_t_5 = crate::rt::Lv::of(v_t_3.clone());
    if !(truthy(&*v_t_5)) {
        crate::rt::put_v(&mut *v_t_5, (adapters::is_record_of(&*v_values)?));
    }
    if (truthy(&*v_t_5)) {
        return Ok((adapters::lib_method("immutable.toJS", &[v_values.clone()], "values.toJS")?));
    } else {
        return Ok(v_values.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStore_UIStore_value_lambda_54 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStore_UIStore_value_lambda_54(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStore_UIStore_value_lambda_54(bound, a_0)); }
    let v_this: &V = a_0;
    return Ok(member_lit(v_this, "values")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStore_UIStore_value_lambda_54 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:71#UIStore_UIStore_value_lambda_54
pub fn p_UIStore_UIStore_value_lambda_54(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIStore_UIStore_value_lambda_54(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_this = args.get(0).unwrap_or(&V::Undef);
    return Ok(member_lit(v_this, "values")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStore_UIStore_value_lambda_55 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStore_UIStore_value_lambda_55(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStore_UIStore_value_lambda_55(bound, a_0)); }
    let v_this: &V = a_0;
    return Ok(member_lit(v_this, "internals")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStore_UIStore_value_lambda_55 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:74#UIStore_UIStore_value_lambda_55
pub fn p_UIStore_UIStore_value_lambda_55(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIStore_UIStore_value_lambda_55(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_this = args.get(0).unwrap_or(&V::Undef);
    return Ok(member_lit(v_this, "internals")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStore_UIStore_value_lambda_56 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStore_UIStore_value_lambda_56(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStore_UIStore_value_lambda_56(bound, a_0)); }
    let v_this: &V = a_0;
    return Ok(member_lit(v_this, "validity")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStore_UIStore_value_lambda_56 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:77#UIStore_UIStore_value_lambda_56
pub fn p_UIStore_UIStore_value_lambda_56(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIStore_UIStore_value_lambda_56(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_this = args.get(0).unwrap_or(&V::Undef);
    return Ok(member_lit(v_this, "validity")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStore_UIStore_value_lambda_57 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStore_UIStore_value_lambda_57(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStore_UIStore_value_lambda_57(bound, a_0, a_1)); }
    let v_this: &V = a_0;
    let v_storeKeys: &V = a_1;
    let mut t_r_1: Option<std::rc::Rc<R_getValuesgetValues_ValueInternalValue>> = None;
    let mut g_r_1 = crate::rt::Lv::undef();
    { let x = p_getValues_getValues(&[], &[v_storeKeys.clone(), v_this.clone()])?; match R_getValuesgetValues_ValueInternalValue::from_v(&x) { Some(r) => { t_r_1 = Some(r); } None => { t_r_1 = None; *g_r_1 = x; } } }
    return Ok((match &t_r_1 { Some(r) => r.to_v(), None => g_r_1.clone() }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStore_UIStore_value_lambda_57 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:80#UIStore_UIStore_value_lambda_57
pub fn p_UIStore_UIStore_value_lambda_57(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIStore_UIStore_value_lambda_57(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_this = args.get(0).unwrap_or(&V::Undef);
    let v_storeKeys = args.get(1).unwrap_or(&V::Undef);
    return Ok((p_getValues_getValues(&[], &[(*v_storeKeys).clone(), (*v_this).clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStore_UIStore_value_lambda_58 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStore_UIStore_value_lambda_58(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStore_UIStore_value_lambda_58(bound, a_0, a_1)); }
    let v_this: &V = a_0;
    let v_storeKeys: &V = a_1;
    let mut v_called_1 = crate::rt::Lv::of(method_call(v_this, &crate::lit!("getValidity"), &[], false, false, "this.getValidity")?);
    return Ok((p_getValidity_getValidity(&[], &[(*v_storeKeys).clone(), v_called_1.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStore_UIStore_value_lambda_58 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:83#UIStore_UIStore_value_lambda_58
pub fn p_UIStore_UIStore_value_lambda_58(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIStore_UIStore_value_lambda_58(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_this = args.get(0).unwrap_or(&V::Undef);
    let v_storeKeys = args.get(1).unwrap_or(&V::Undef);
    let mut v_called_1 = crate::rt::Lv::of(method_call(v_this, &crate::lit!("getValidity"), &[], false, false, "this.getValidity")?);
    return Ok((p_getValidity_getValidity(&[], &[(*v_storeKeys).clone(), v_called_1.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStore_addNestKey_lambda_59 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:161#UIStore_addNestKey_lambda_59
pub fn p_UIStore_addNestKey_lambda_59(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_nk: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_sk: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let v_i: &V = (if bound.is_empty() { args.get(2) } else { args.get(2) }).unwrap_or(&ao_undef);
    let mut ao_h_maxI = V::Undef;
    let v_maxI: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_maxI) };
    let mut ao_h_storeKeysNestedKey = V::Undef;
    let v_storeKeysNestedKey: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeysNestedKey) };
    if (match (&v_i, &v_maxI,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) == (*scalar_1)), _ => (strict_eq(&v_i, &v_maxI)) }) {
        return Ok((adapters::lib_method("immutable.push", &[v_nk.clone(), v_sk.clone()], "nk.push")?));
    } else {
        return Ok((adapters::lib_method("immutable.push", &[v_nk.clone(), v_sk.clone(), v_storeKeysNestedKey.clone()], "nk.push")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStoreProvider_UIConfigProvider_lambda_60 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStoreProvider_UIConfigProvider_lambda_60(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStoreProvider_UIConfigProvider_lambda_60(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_props = V::Undef;
    let v_props: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_props) };
    return Ok(merge_list(&[v_props.clone()])?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStoreProvider_UIConfigProvider_lambda_60 (packages/react/src/UIStore/UIStoreProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStoreProvider.tsx:23#UIStoreProvider_UIConfigProvider_lambda_60
pub fn p_UIStoreProvider_UIConfigProvider_lambda_60(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_props = V::Undef;
    let v_props: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_props) };
    return Ok(merge_list(&[v_props.clone()])?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIConfigContextObj (made once)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStoreProvider.tsx:14#UIConfigContextObj (made once)
pub fn p_UIStoreProvider_UIConfigContextObj_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIStoreProvider_UIConfigContextObj_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIStoreProvider_UIConfigContextObj_value"))?);
    } else {
        crate::rt::put_v(&mut *v_port_1, adapters::context_new(&[obj(vec![])]) /* state.context */?);
        let _ = put(&v_app, &crate::lit!("UIStoreProvider_UIConfigContextObj_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIStoreProvider_UIConfigContextObj_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStoreActionsProvider_UIStoreActionsProvider_lambda_61 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStoreActionsProvider_UIStoreActionsProvider_lambda_61(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStoreActionsProvider_UIStoreActionsProvider_lambda_61(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    return Ok(obj_lit(vec![("onChange", v_onChange.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStoreActionsProvider_UIStoreActionsProvider_lambda_61 (packages/react/src/UIStoreActions/UIStoreActionsProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStoreActions/UIStoreActionsProvider.tsx:19#UIStoreActionsProvider_UIStoreActionsProvider_lambda_61
pub fn p_UIStoreActionsProvider_UIStoreActionsProvider_lambda_61(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    return Ok(obj_lit(vec![("onChange", v_onChange.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStoreActionsContextObj (made once)
/// @origin @ui-schema/react@0.0.0/UIStoreActions/UIStoreActionsProvider.tsx:11#UIStoreActionsContextObj (made once)
pub fn p_UIStoreActionsProvider_UIStoreActionsContextObj_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIStoreActionsProvider_UIStoreActionsContextObj_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIStoreActionsProvider_UIStoreActionsContextObj_value"))?);
    } else {
        crate::rt::put_v(&mut *v_port_1, adapters::context_new(&[obj(vec![])]) /* state.context */?);
        let _ = put(&v_app, &crate::lit!("UIStoreActionsProvider_UIStoreActionsContextObj_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIStoreActionsProvider_UIStoreActionsContextObj_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useIsomorphicLayoutEffect (made once)
/// @origin @ui-schema/react@0.0.0/Utils/useDebounceValue/useDebounceValue.ts:3#useIsomorphicLayoutEffect (made once)
pub fn p_useDebounceValue_useIsomorphicLayoutEffect_value(bound: &[V], args: &[V]) -> R {
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("useDebounceValue_useIsomorphicLayoutEffect_value"))?) {
        return Ok(property(&v_app, &crate::lit!("useDebounceValue_useIsomorphicLayoutEffect_value"))?);
    } else {
        crate::rt::put_v(&mut *v_t_3, not(&is_undefined(&(adapters::port("js.global.window", &[], "")?))));
        if truthy(&*v_t_3) {
            crate::rt::put_v(&mut *v_t_3, not(&is_undefined(&member_lit(&(adapters::port("js.global.window", &[], "")?), "document")?)));
        }
        if (truthy(&*v_t_3)) {
            crate::rt::put_v(&mut *v_t_6, (Ok::<V, V>(native(|a| adapters::layout_effect(a))) /* effect.after-layout */?));
        } else {
            crate::rt::put_v(&mut *v_t_6, (Ok::<V, V>(native(|a| adapters::effect(a))) /* effect.after-commit */?));
        }
        let _ = put(&v_app, &crate::lit!("useDebounceValue_useIsomorphicLayoutEffect_value"), v_t_6.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("useDebounceValue_useIsomorphicLayoutEffect_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useDebounceValue_useDebounceValue_lambda_62 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useDebounceValue_useDebounceValue_lambda_62(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useDebounceValue_useDebounceValue_lambda_62(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_setBounceVal = V::Undef;
    let v_setBounceVal: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setBounceVal) };
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_value) };
    let mut ao_h_timer = V::Undef;
    let v_timer: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_timer) };
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_setBounceVal, &[obj_lit(vec![("changed", V::Bool(false)), ("value", v_value.clone())])], "setBounceVal")?);
    return Ok(proc_value(p_useDebounceValue_useDebounceValue_lambda_62_lambda_238, vec![v_timer.clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useDebounceValue_useDebounceValue_lambda_62 (packages/react/src/Utils/useDebounceValue/useDebounceValue.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useDebounceValue/useDebounceValue.ts:27#useDebounceValue_useDebounceValue_lambda_62
pub fn p_useDebounceValue_useDebounceValue_lambda_62(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_setBounceVal = V::Undef;
    let v_setBounceVal: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setBounceVal) };
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_value) };
    let mut ao_h_timer = V::Undef;
    let v_timer: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_timer) };
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_setBounceVal, &[obj_lit(vec![("changed", V::Bool(false)), ("value", v_value.clone())])], "setBounceVal")?);
    return Ok(proc_value(p_useDebounceValue_useDebounceValue_lambda_62_lambda_238, vec![v_timer.clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useDebounceValue_useDebounceValue_lambda_63 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useDebounceValue_useDebounceValue_lambda_63(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useDebounceValue_useDebounceValue_lambda_63(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_bounceVal = V::Undef;
    let v_bounceVal: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_bounceVal) };
    let mut ao_h_timer = V::Undef;
    let v_timer: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_timer) };
    let mut ao_h_setter = V::Undef;
    let v_setter: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_setter) };
    let mut ao_h_debounceTime = V::Undef;
    let v_debounceTime: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_debounceTime) };
    let mut v_port_1 = crate::rt::Lv::undef();
    if (matches!(member_lit(&v_bounceVal, "value")?, V::Undef) || !(truthy(&member_lit(&v_bounceVal, "changed")?))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_port_1, adapters::port("js.setTimeout", &[proc_value(p_useDebounceValue_useDebounceValue_lambda_63_lambda_239, vec![v_setter.clone(), v_bounceVal.clone()], ""), v_debounceTime.clone()], "setTimeout")?);
        let _ = put(&v_timer, &crate::lit!("current"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(proc_value(p_useDebounceValue_useDebounceValue_lambda_63_lambda_240, vec![v_timer.clone()], ""));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useDebounceValue_useDebounceValue_lambda_63 (packages/react/src/Utils/useDebounceValue/useDebounceValue.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useDebounceValue/useDebounceValue.ts:32#useDebounceValue_useDebounceValue_lambda_63
pub fn p_useDebounceValue_useDebounceValue_lambda_63(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_bounceVal = V::Undef;
    let v_bounceVal: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_bounceVal) };
    let mut ao_h_timer = V::Undef;
    let v_timer: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_timer) };
    let mut ao_h_setter = V::Undef;
    let v_setter: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_setter) };
    let mut ao_h_debounceTime = V::Undef;
    let v_debounceTime: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_debounceTime) };
    let mut v_port_1 = crate::rt::Lv::undef();
    if (matches!(member_lit(&v_bounceVal, "value")?, V::Undef) || !(truthy(&member_lit(&v_bounceVal, "changed")?))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_port_1, adapters::port("js.setTimeout", &[proc_value(p_useDebounceValue_useDebounceValue_lambda_63_lambda_239, vec![v_setter.clone(), v_bounceVal.clone()], ""), v_debounceTime.clone()], "setTimeout")?);
        let _ = put(&v_timer, &crate::lit!("current"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(proc_value(p_useDebounceValue_useDebounceValue_lambda_63_lambda_240, vec![v_timer.clone()], ""));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useDebounceValue_useDebounceValue_lambda_64 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useDebounceValue_useDebounceValue_lambda_64(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useDebounceValue_useDebounceValue_lambda_64(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_currentVal: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_bounceVal = V::Undef;
    let v_bounceVal: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_bounceVal) };
    let mut ao_h_timer = V::Undef;
    let v_timer: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_timer) };
    let mut ao_h_setter = V::Undef;
    let v_setter: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_setter) };
    let mut v_port_1 = crate::rt::Lv::undef();
    let mut v_called_2 = crate::rt::Lv::undef();
    if (strict_eq(&member_lit(&v_bounceVal, "value")?, &v_currentVal)) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_port_1, adapters::port("js.clearTimeout", &[member_lit(&v_timer, "current")?], "clearTimeout")?);
        crate::rt::put_v(&mut *v_called_2, call_text(&v_setter, &[member_lit(&v_bounceVal, "value")?], "setter")?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useDebounceValue_useDebounceValue_lambda_64 (packages/react/src/Utils/useDebounceValue/useDebounceValue.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useDebounceValue/useDebounceValue.ts:43#useDebounceValue_useDebounceValue_lambda_64
pub fn p_useDebounceValue_useDebounceValue_lambda_64(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_currentVal: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_bounceVal = V::Undef;
    let v_bounceVal: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_bounceVal) };
    let mut ao_h_timer = V::Undef;
    let v_timer: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_timer) };
    let mut ao_h_setter = V::Undef;
    let v_setter: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_setter) };
    let mut v_port_1 = crate::rt::Lv::undef();
    let mut v_called_2 = crate::rt::Lv::undef();
    if (strict_eq(&member_lit(&v_bounceVal, "value")?, &v_currentVal)) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_port_1, adapters::port("js.clearTimeout", &[member_lit(&v_timer, "current")?], "clearTimeout")?);
        crate::rt::put_v(&mut *v_called_2, call_text(&v_setter, &[member_lit(&v_bounceVal, "value")?], "setter")?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useDebounceValue_useDebounceValue_lambda_65 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useDebounceValue_useDebounceValue_lambda_65(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useDebounceValue_useDebounceValue_lambda_65(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_nextVal: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_setBounceVal = V::Undef;
    let v_setBounceVal: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setBounceVal) };
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_setBounceVal, &[obj_lit(vec![("changed", V::Bool(true)), ("value", v_nextVal.clone())])], "setBounceVal")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useDebounceValue_useDebounceValue_lambda_65 (packages/react/src/Utils/useDebounceValue/useDebounceValue.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useDebounceValue/useDebounceValue.ts:49#useDebounceValue_useDebounceValue_lambda_65
pub fn p_useDebounceValue_useDebounceValue_lambda_65(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_nextVal: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_setBounceVal = V::Undef;
    let v_setBounceVal: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setBounceVal) };
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_setBounceVal, &[obj_lit(vec![("changed", V::Bool(true)), ("value", v_nextVal.clone())])], "setBounceVal")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ValidityReporter_ValidityReporter_lambda_66 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ValidityReporter_ValidityReporter_lambda_66(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ValidityReporter_ValidityReporter_lambda_66(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_realValid = V::Undef;
    let v_realValid: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_realValid) };
    let mut ao_h_errorsRef = V::Undef;
    let v_errorsRef: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_errorsRef) };
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("type", crate::lit!("set")), ("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("valid")])), ("data", obj_lit(vec![("valid", obj_lit(vec![("valid", v_realValid.clone()), ("errors", v_errorsRef.clone())]))]))])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ValidityReporter_ValidityReporter_lambda_66 (packages/react/src/ValidityReporter/ValidityReporter.tsx)
/// @origin @ui-schema/react@0.0.0/ValidityReporter/ValidityReporter.tsx:13#ValidityReporter_ValidityReporter_lambda_66
pub fn p_ValidityReporter_ValidityReporter_lambda_66(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_realValid = V::Undef;
    let v_realValid: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_realValid) };
    let mut ao_h_errorsRef = V::Undef;
    let v_errorsRef: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_errorsRef) };
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("type", crate::lit!("set")), ("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("valid")])), ("data", obj_lit(vec![("valid", obj_lit(vec![("valid", v_realValid.clone()), ("errors", v_errorsRef.clone())]))]))])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ValidityReporter_ValidityReporter_lambda_67 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ValidityReporter_ValidityReporter_lambda_67(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ValidityReporter_ValidityReporter_lambda_67(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    return Ok(proc_value(p_ValidityReporter_ValidityReporter_lambda_67_lambda_242, vec![v_onChange.clone(), v_storeKeys.clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ValidityReporter_ValidityReporter_lambda_67 (packages/react/src/ValidityReporter/ValidityReporter.tsx)
/// @origin @ui-schema/react@0.0.0/ValidityReporter/ValidityReporter.tsx:30#ValidityReporter_ValidityReporter_lambda_67
pub fn p_ValidityReporter_ValidityReporter_lambda_67(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    return Ok(proc_value(p_ValidityReporter_ValidityReporter_lambda_67_lambda_242, vec![v_onChange.clone(), v_storeKeys.clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of NextPlugin_useNext_lambda_68 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_NextPlugin_useNext_lambda_68(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_NextPlugin_useNext_lambda_68(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_WidgetRenderer = V::Undef;
    let v_WidgetRenderer: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_WidgetRenderer) };
    let mut ao_h_widgetPlugins = V::Undef;
    let v_widgetPlugins: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_widgetPlugins) };
    return Ok((p_NextPlugin_makeNext(&[], &[v_WidgetRenderer.clone(), v_widgetPlugins.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// NextPlugin_useNext_lambda_68 (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:47#NextPlugin_useNext_lambda_68
pub fn p_NextPlugin_useNext_lambda_68(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_WidgetRenderer = V::Undef;
    let v_WidgetRenderer: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_WidgetRenderer) };
    let mut ao_h_widgetPlugins = V::Undef;
    let v_widgetPlugins: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_widgetPlugins) };
    return Ok((p_NextPlugin_makeNext(&[], &[v_WidgetRenderer.clone(), v_widgetPlugins.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of NextPlugin_makeNext_lambda_69 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_NextPlugin_makeNext_lambda_69(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_NextPlugin_makeNext_lambda_69(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_i = V::Undef;
    let v_i: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_i) };
    return Err((adapters::port("js.new.Error", &[add(&add(&crate::lit!("WidgetPlugin overflow, no plugin at "), &string_of(&add(&v_i, &n(1.0_f64))?)?)?, &crate::lit!("."))?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// NextPlugin_makeNext_lambda_69 (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:71#NextPlugin_makeNext_lambda_69
pub fn p_NextPlugin_makeNext_lambda_69(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_i = V::Undef;
    let v_i: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_i) };
    return Err((adapters::port("js.new.Error", &[add(&add(&crate::lit!("WidgetPlugin overflow, no plugin at "), &string_of(&add(&v_i, &n(1.0_f64))?)?)?, &crate::lit!("."))?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of NextPlugin_makeNext_lambda_70 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_NextPlugin_makeNext_lambda_70(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_NextPlugin_makeNext_lambda_70(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_props: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_Next = V::Undef;
    let v_Next: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_Next) };
    let mut ao_h_NextNextComponent = V::Undef;
    let v_NextNextComponent: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_NextNextComponent) };
    return Ok((adapters::port("framework.element", &[v_Next.clone(), merge_then(&[v_props.clone()], vec![("Next", v_NextNextComponent.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// NextPlugin_makeNext_lambda_70 (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:76#NextPlugin_makeNext_lambda_70
pub fn p_NextPlugin_makeNext_lambda_70(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_props: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_Next = V::Undef;
    let v_Next: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_Next) };
    let mut ao_h_NextNextComponent = V::Undef;
    let v_NextNextComponent: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_NextNextComponent) };
    return Ok((adapters::port("framework.element", &[v_Next.clone(), merge_then(&[v_props.clone()], vec![("Next", v_NextNextComponent.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of NextPlugin_makeNext_lambda_71 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_NextPlugin_makeNext_lambda_71(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_NextPlugin_makeNext_lambda_71(bound)); }
    return Err((adapters::port("js.new.Error", &[crate::lit!("WidgetPlugin overflow, no plugins and no WidgetRenderer.")], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// NextPlugin_makeNext_lambda_71 (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:95#NextPlugin_makeNext_lambda_71
pub fn p_NextPlugin_makeNext_lambda_71(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_NextPlugin_makeNext_lambda_71(bound);
        }
    }
    return Err((adapters::port("js.new.Error", &[crate::lit!("WidgetPlugin overflow, no plugins and no WidgetRenderer.")], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetRenderer_WidgetRenderer_lambda_72 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetRenderer_WidgetRenderer_lambda_72(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetRenderer_WidgetRenderer_lambda_72(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_onErrors = V::Undef;
    let v_onErrors: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onErrors) };
    let mut ao_h_currentErrors = V::Undef;
    let v_currentErrors: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_currentErrors) };
    let mut v_t_2 = crate::rt::Lv::of(v_onErrors.clone());
    if (truthy(&*v_t_2)) {
        crate::rt::put_v(&mut *v_t_2, (call_text(&v_onErrors, &[v_currentErrors.clone()], "onErrors")?));
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetRenderer_WidgetRenderer_lambda_72 (packages/react/src/WidgetRenderer/WidgetRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetRenderer/WidgetRenderer.tsx:54#WidgetRenderer_WidgetRenderer_lambda_72
pub fn p_WidgetRenderer_WidgetRenderer_lambda_72(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_onErrors = V::Undef;
    let v_onErrors: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onErrors) };
    let mut ao_h_currentErrors = V::Undef;
    let v_currentErrors: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_currentErrors) };
    let mut v_t_2 = crate::rt::Lv::of(v_onErrors.clone());
    if (truthy(&*v_t_2)) {
        crate::rt::put_v(&mut *v_t_2, (call_text(&v_onErrors, &[v_currentErrors.clone()], "onErrors")?));
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetRenderer_WidgetRenderer_lambda_73 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetRenderer_WidgetRenderer_lambda_73(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetRenderer_WidgetRenderer_lambda_73(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_isVirtual = V::Undef;
    let v_isVirtual: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_isVirtual) };
    let mut v_binding = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut ao_h_WidgetOverride = V::Undef;
    let v_WidgetOverride: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_WidgetOverride) };
    let mut ao_h_widgetName = V::Undef;
    let v_widgetName: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_widgetName) };
    let mut ao_h_schemaType = V::Undef;
    let v_schemaType: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_schemaType) };
    let mut v_t_1 = crate::rt::Lv::undef();
    let mut v_t_2 = crate::rt::Lv::undef();
    let mut v_matchWidgetFn = crate::rt::Lv::undef();
    let mut v_widgets = crate::rt::Lv::undef();
    let mut v_caught_3 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_e = crate::rt::Lv::undef();
    let mut v_Widget = crate::rt::Lv::of(V::Null);
    if (truthy(&v_isVirtual)) {
        crate::rt::put_v(&mut *v_t_1, (if ((strict_eq(&v_binding, &V::Null)) || matches!(v_binding, V::Undef)) { V::Undef } else { member_lit(&v_binding, "VirtualRenderer")? }));
        crate::rt::put_v(&mut *v_Widget, (if (truthy(&*v_t_1)) { v_t_1.clone() } else { V::Null }));
    } else if (truthy(&v_WidgetOverride)) {
        crate::rt::put_v(&mut *v_Widget, v_WidgetOverride.clone());
    } else {
        crate::rt::put_v(&mut *v_t_2, (if ((strict_eq(&v_binding, &V::Null)) || matches!(v_binding, V::Undef)) { V::Undef } else { member_lit(&v_binding, "matchWidget")? }));
        crate::rt::put_v(&mut *v_matchWidgetFn, (if (truthy(&*v_t_2)) { v_t_2.clone() } else { declared_value(proc_value(p_matchWidget_matchWidget, vec![], "matchWidget"), p_matchWidget_matchWidget as ProcFn) }));
        crate::rt::put_v(&mut *v_widgets, (if ((strict_eq(&v_binding, &V::Null)) || matches!(v_binding, V::Undef)) { V::Undef } else { member_lit(&v_binding, "widgets")? }));
        crate::rt::put_v(&mut *v_caught_3, V::Null);
        if (true) {
            match call_text(&*v_matchWidgetFn, &[obj_lit(vec![("widgetName", v_widgetName.clone()), ("schemaType", v_schemaType.clone()), ("widgets", v_widgets.clone())])], "matchWidgetFn") { Ok(x) => { *v_called_6 = x; } Err(e) => { *v_caught_3 = e; } }
            if (!strict_eq(&*v_caught_3, &V::Null)) {
            } else {
                crate::rt::put_v(&mut *v_t_7, (if ((strict_eq(&*v_called_6, &V::Null)) || matches!(*v_called_6, V::Undef)) { V::Undef } else { member_lit(&*v_called_6, "Widget")? }));
                crate::rt::put_v(&mut *v_Widget, (if (truthy(&*v_t_7)) { v_t_7.clone() } else { V::Null }));
            }
        }
        if (!strict_eq(&*v_caught_3, &V::Null)) {
            crate::rt::put_v(&mut *v_e, (if (kind_is(&*v_caught_3, "error")) { get(&*v_caught_3, "value")? } else { v_caught_3.clone() }));
            if truthy(&(Ok::<V, V>(V::Bool(is_instance(&*v_e, "ErrorNoWidgetMatches_ErrorNoWidgetMatches")))?)) {
                return Ok(obj_lit(vec![("Widget", V::Null), ("error", v_e.clone())]));
            } else {
                return Err(v_e.clone());
            }
        }
    }
    return Ok(obj_lit(vec![("Widget", v_Widget.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetRenderer_WidgetRenderer_lambda_73 (packages/react/src/WidgetRenderer/WidgetRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetRenderer/WidgetRenderer.tsx:59#WidgetRenderer_WidgetRenderer_lambda_73
pub fn p_WidgetRenderer_WidgetRenderer_lambda_73(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_isVirtual = V::Undef;
    let v_isVirtual: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_isVirtual) };
    let mut v_binding = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut ao_h_WidgetOverride = V::Undef;
    let v_WidgetOverride: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_WidgetOverride) };
    let mut ao_h_widgetName = V::Undef;
    let v_widgetName: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_widgetName) };
    let mut ao_h_schemaType = V::Undef;
    let v_schemaType: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_schemaType) };
    let mut v_t_1 = crate::rt::Lv::undef();
    let mut v_t_2 = crate::rt::Lv::undef();
    let mut v_matchWidgetFn = crate::rt::Lv::undef();
    let mut v_widgets = crate::rt::Lv::undef();
    let mut v_caught_3 = crate::rt::Lv::undef();
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_e = crate::rt::Lv::undef();
    let mut v_Widget = crate::rt::Lv::of(V::Null);
    if (truthy(&v_isVirtual)) {
        crate::rt::put_v(&mut *v_t_1, (if ((strict_eq(&v_binding, &V::Null)) || matches!(v_binding, V::Undef)) { V::Undef } else { member_lit(&v_binding, "VirtualRenderer")? }));
        crate::rt::put_v(&mut *v_Widget, (if (truthy(&*v_t_1)) { v_t_1.clone() } else { V::Null }));
    } else if (truthy(&v_WidgetOverride)) {
        crate::rt::put_v(&mut *v_Widget, v_WidgetOverride.clone());
    } else {
        crate::rt::put_v(&mut *v_t_2, (if ((strict_eq(&v_binding, &V::Null)) || matches!(v_binding, V::Undef)) { V::Undef } else { member_lit(&v_binding, "matchWidget")? }));
        crate::rt::put_v(&mut *v_matchWidgetFn, (if (truthy(&*v_t_2)) { v_t_2.clone() } else { declared_value(proc_value(p_matchWidget_matchWidget, vec![], "matchWidget"), p_matchWidget_matchWidget as ProcFn) }));
        crate::rt::put_v(&mut *v_widgets, (if ((strict_eq(&v_binding, &V::Null)) || matches!(v_binding, V::Undef)) { V::Undef } else { member_lit(&v_binding, "widgets")? }));
        crate::rt::put_v(&mut *v_caught_3, V::Null);
        if (true) {
            match call_text(&*v_matchWidgetFn, &[obj_lit(vec![("widgetName", v_widgetName.clone()), ("schemaType", v_schemaType.clone()), ("widgets", v_widgets.clone())])], "matchWidgetFn") { Ok(x) => { *v_called_6 = x; } Err(e) => { *v_caught_3 = e; } }
            if (!strict_eq(&*v_caught_3, &V::Null)) {
            } else {
                crate::rt::put_v(&mut *v_t_7, (if ((strict_eq(&*v_called_6, &V::Null)) || matches!(*v_called_6, V::Undef)) { V::Undef } else { member_lit(&*v_called_6, "Widget")? }));
                crate::rt::put_v(&mut *v_Widget, (if (truthy(&*v_t_7)) { v_t_7.clone() } else { V::Null }));
            }
        }
        if (!strict_eq(&*v_caught_3, &V::Null)) {
            crate::rt::put_v(&mut *v_e, (if (kind_is(&*v_caught_3, "error")) { get(&*v_caught_3, "value")? } else { v_caught_3.clone() }));
            if truthy(&(Ok::<V, V>(V::Bool(is_instance(&*v_e, "ErrorNoWidgetMatches_ErrorNoWidgetMatches")))?)) {
                return Ok(obj_lit(vec![("Widget", V::Null), ("error", v_e.clone())]));
            } else {
                return Err(v_e.clone());
            }
        }
    }
    return Ok(obj_lit(vec![("Widget", v_Widget.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useSchemaCombine_handleSchemaCombine_lambda_74 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useSchemaCombine_handleSchemaCombine_lambda_74(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useSchemaCombine_handleSchemaCombine_lambda_74(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_subSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_value) };
    let mut ao_h_validate = V::Undef;
    let v_validate: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_validate) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_scope_1) };
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_left_5 = crate::rt::Lv::of(member_lit(&v_scope_1, "schema")?);
    let mut v_port_4 = crate::rt::Lv::of(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[v_subSchema.clone(), crate::lit!("if")], "subSchema.delete")?), crate::lit!("else")], "")?), crate::lit!("then")], "")?), crate::lit!("allOf")], "")?);
    let mut v_r_6 = crate::rt::Lv::of(p_mergeSchema_mergeSchema(&[], &[v_left_5.clone(), v_port_4.clone()])?);
    let _ = put(&v_scope_1, &crate::lit!("schema"), v_r_6.clone()).map(|_| V::Null)?;
    let mut v_r_7 = crate::rt::Lv::of(p_handleIfElseThen_handleIfElseThen(&[], &[v_subSchema.clone(), v_value.clone(), member_lit(&v_scope_1, "schema")?, obj_lit(vec![("validate", v_validate.clone())])])?);
    let _ = put(&v_scope_1, &crate::lit!("schema"), v_r_7.clone()).map(|_| V::Null)?;
    let mut v_allOf1 = crate::rt::Lv::of((adapters::im_get_slot(&v_subSchema, crate::slot!("allOf"), &crate::lit!("allOf"), "subSchema.get")?));
    if (truthy(&*v_allOf1)) {
        crate::rt::put_v(&mut *v_port_9, adapters::walk_direct("immutable.forEach", &v_allOf1.clone(), p_useSchemaCombine_handleSchemaCombine_lambda_74_lambda_243, &[v_value.clone(), v_validate.clone(), v_scope_1.clone()], &[], "allOf1.forEach")?);
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useSchemaCombine_handleSchemaCombine_lambda_74 (packages/react/src/CombiningHandler/useSchemaCombine.ts)
/// @origin @ui-schema/react@0.0.0/CombiningHandler/useSchemaCombine.ts:19#useSchemaCombine_handleSchemaCombine_lambda_74
pub fn p_useSchemaCombine_handleSchemaCombine_lambda_74(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_subSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_value) };
    let mut ao_h_validate = V::Undef;
    let v_validate: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_validate) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_scope_1) };
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_left_5 = crate::rt::Lv::of(member_lit(&v_scope_1, "schema")?);
    let mut v_port_4 = crate::rt::Lv::of(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[v_subSchema.clone(), crate::lit!("if")], "subSchema.delete")?), crate::lit!("else")], "")?), crate::lit!("then")], "")?), crate::lit!("allOf")], "")?);
    let mut v_r_6 = crate::rt::Lv::of(p_mergeSchema_mergeSchema(&[], &[v_left_5.clone(), v_port_4.clone()])?);
    let _ = put(&v_scope_1, &crate::lit!("schema"), v_r_6.clone()).map(|_| V::Null)?;
    let mut v_r_7 = crate::rt::Lv::of(p_handleIfElseThen_handleIfElseThen(&[], &[v_subSchema.clone(), v_value.clone(), member_lit(&v_scope_1, "schema")?, obj_lit(vec![("validate", v_validate.clone())])])?);
    let _ = put(&v_scope_1, &crate::lit!("schema"), v_r_7.clone()).map(|_| V::Null)?;
    let mut v_allOf1 = crate::rt::Lv::of((adapters::im_get_slot(&v_subSchema, crate::slot!("allOf"), &crate::lit!("allOf"), "subSchema.get")?));
    if (truthy(&*v_allOf1)) {
        crate::rt::put_v(&mut *v_port_9, adapters::walk_direct("immutable.forEach", &v_allOf1.clone(), p_useSchemaCombine_handleSchemaCombine_lambda_74_lambda_243, &[v_value.clone(), v_validate.clone(), v_scope_1.clone()], &[], "allOf1.forEach")?);
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useSchemaCombine_useSchemaCombine_lambda_75 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useSchemaCombine_useSchemaCombine_lambda_75(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useSchemaCombine_useSchemaCombine_lambda_75(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_validate = V::Undef;
    let v_validate: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_validate) };
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_value) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::of(v_validate.clone());
    if (truthy(&*v_t_4)) {
        crate::rt::put_v(&mut *v_t_3, (adapters::is_map_of(&v_value)?));
        if !(truthy(&*v_t_3)) {
            crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.OrderedMap.isOrderedMap", &[v_value.clone()], "OrderedMap.isOrderedMap")?));
        }
        crate::rt::put_v(&mut *v_t_4, v_t_3.clone());
    }
    if (truthy(&*v_t_4)) {
        crate::rt::put_v(&mut *v_t_6, (p_useSchemaCombine_handleSchemaCombine(&[], &[v_validate.clone(), v_schema.clone(), v_value.clone()])?));
    } else {
        crate::rt::put_v(&mut *v_t_6, v_schema.clone());
    }
    return Ok(v_t_6.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useSchemaCombine_useSchemaCombine_lambda_75 (packages/react/src/CombiningHandler/useSchemaCombine.ts)
/// @origin @ui-schema/react@0.0.0/CombiningHandler/useSchemaCombine.ts:48#useSchemaCombine_useSchemaCombine_lambda_75
pub fn p_useSchemaCombine_useSchemaCombine_lambda_75(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_validate = V::Undef;
    let v_validate: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_validate) };
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_value) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::of(v_validate.clone());
    if (truthy(&*v_t_4)) {
        crate::rt::put_v(&mut *v_t_3, (adapters::is_map_of(&v_value)?));
        if !(truthy(&*v_t_3)) {
            crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.OrderedMap.isOrderedMap", &[v_value.clone()], "OrderedMap.isOrderedMap")?));
        }
        crate::rt::put_v(&mut *v_t_4, v_t_3.clone());
    }
    if (truthy(&*v_t_4)) {
        crate::rt::put_v(&mut *v_t_6, (p_useSchemaCombine_handleSchemaCombine(&[], &[v_validate.clone(), v_schema.clone(), v_value.clone()])?));
    } else {
        crate::rt::put_v(&mut *v_t_6, v_schema.clone());
    }
    return Ok(v_t_6.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DefaultHandler_DefaultHandler_lambda_76 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DefaultHandler_DefaultHandler_lambda_76(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DefaultHandler_DefaultHandler_lambda_76(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_defaultHandled = V::Undef;
    let v_defaultHandled: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_defaultHandled) };
    let mut v_defaultVal = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut ao_h_valRef = V::Undef;
    let v_valRef: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_valRef) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_storeKeys) };
    let mut v_called_1 = crate::rt::Lv::undef();
    let mut v_called_2 = crate::rt::Lv::undef();
    if (truthy(&v_defaultHandled)) {
        return Ok(V::Undef);
    } else if matches!(v_defaultVal, V::Undef) {
        return Ok(V::Undef);
    } else {
        if matches!(member_lit(&v_valRef, "current")?, V::Undef) {
            crate::rt::put_v(&mut *v_called_1, call_text(&v_onChange, &[obj_lit(vec![("type", crate::lit!("update")), ("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value"), crate::lit!("internal")])), ("updater", proc_value(p_DefaultHandler_DefaultHandler_lambda_76_lambda_245, vec![v_defaultVal.clone()], "updater"))])], "onChange")?);
        } else {
            crate::rt::put_v(&mut *v_called_2, call_text(&v_onChange, &[obj_lit(vec![("type", crate::lit!("update")), ("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("internal")])), ("updater", crate::rt::with_typed(proc_value(p_DefaultHandler_DefaultHandler_lambda_76_lambda_246, vec![], "updater"), 2209869151, t_DefaultHandler_DefaultHandler_lambda_76_lambda_246 as usize))])], "onChange")?);
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DefaultHandler_DefaultHandler_lambda_76 (packages/react/src/DefaultHandler/DefaultHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DefaultHandler/DefaultHandler.tsx:22#DefaultHandler_DefaultHandler_lambda_76
pub fn p_DefaultHandler_DefaultHandler_lambda_76(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_defaultHandled = V::Undef;
    let v_defaultHandled: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_defaultHandled) };
    let mut v_defaultVal = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut ao_h_valRef = V::Undef;
    let v_valRef: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_valRef) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_storeKeys) };
    let mut v_called_1 = crate::rt::Lv::undef();
    let mut v_called_2 = crate::rt::Lv::undef();
    if (truthy(&v_defaultHandled)) {
        return Ok(V::Undef);
    } else if matches!(v_defaultVal, V::Undef) {
        return Ok(V::Undef);
    } else {
        if matches!(member_lit(&v_valRef, "current")?, V::Undef) {
            crate::rt::put_v(&mut *v_called_1, call_text(&v_onChange, &[obj_lit(vec![("type", crate::lit!("update")), ("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value"), crate::lit!("internal")])), ("updater", proc_value(p_DefaultHandler_DefaultHandler_lambda_76_lambda_245, vec![v_defaultVal.clone()], "updater"))])], "onChange")?);
        } else {
            crate::rt::put_v(&mut *v_called_2, call_text(&v_onChange, &[obj_lit(vec![("type", crate::lit!("update")), ("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("internal")])), ("updater", crate::rt::with_typed(proc_value(p_DefaultHandler_DefaultHandler_lambda_76_lambda_246, vec![], "updater"), 2209869151, t_DefaultHandler_DefaultHandler_lambda_76_lambda_246 as usize))])], "onChange")?);
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DependentHandler_DependentRenderer (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DependentHandler_DependentRenderer(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DependentHandler_DependentRenderer(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_opt_15 = crate::rt::Lv::undef();
    let mut v_opt_17 = crate::rt::Lv::undef();
    let mut v_t_20 = crate::rt::Lv::undef();
    let mut v_opt_19 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("dependencies"), &V::Null)?);
    let mut v_dependencies = crate::rt::Lv::of((member_lit(v_arg_0, "dependencies")?));
    let mut v_dependentSchemas = crate::rt::Lv::of((member_lit(v_arg_0, "dependentSchemas")?));
    let mut v_dependentRequired = crate::rt::Lv::of((member_lit(v_arg_0, "dependentRequired")?));
    let mut v_Next = crate::rt::Lv::of((member_lit(v_arg_0, "Next")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("dependencies"), crate::lit!("dependentSchemas"), crate::lit!("dependentRequired"), crate::lit!("Next")])], "")?));
    let mut v_scope_7 = crate::rt::Lv::of(obj(vec![]));
    let mut v_check_8 = crate::rt::Lv::of(destructure(&*v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(&*v_props, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(&*v_props, "storeKeys")?));
    let mut v_r_11 = crate::rt::Lv::of(p_UIStoreProvider_useUIStore(&[], &[])?);
    let mut v_check_12 = crate::rt::Lv::of(destructure(&*v_r_11, &crate::lit!("store"), &V::Null)?);
    let mut v_store = crate::rt::Lv::of((member_lit(&*v_r_11, "store")?));
    if (truthy(&member_lit(&*v_storeKeys, "size")?)) {
        if ((strict_eq(&*v_store, &V::Null)) || matches!(*v_store, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_15, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_15, (method_call(&*v_store, &crate::lit!("getValues"), &[], true, false, "store?.getValues")?));
        }
        if ((strict_eq(&*v_store, &V::Null)) || matches!(*v_store, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_17, V::Undef);
        } else if ((strict_eq(&*v_opt_15, &V::Null)) || matches!(*v_opt_15, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_17, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_17, (adapters::lib_method("immutable.getIn", &[v_opt_15.clone(), v_storeKeys.clone()], "")?));
        }
        crate::rt::put_v(&mut *v_t_20, v_opt_17.clone());
    } else {
        if ((strict_eq(&*v_store, &V::Null)) || matches!(*v_store, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_19, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_19, (method_call(&*v_store, &crate::lit!("getValues"), &[], true, false, "store?.getValues")?));
        }
        crate::rt::put_v(&mut *v_t_20, v_opt_19.clone());
    }
    let mut v_currentValues = crate::rt::Lv::of(v_t_20.clone());
    let mut v_port_21 = crate::rt::Lv::of(adapters::derived(&[proc_value(p_DependentHandler_DependentRenderer_lambda_247, vec![v_schema.clone(), v_currentValues.clone(), v_dependencies.clone(), v_dependentSchemas.clone(), v_dependentRequired.clone(), v_scope_7.clone()], ""), arr(vec![v_currentValues.clone(), v_schema.clone(), v_dependencies.clone(), v_dependentSchemas.clone(), v_dependentRequired.clone()])]) /* state.derived */?);
    let _ = put(&*v_scope_7, &crate::lit!("parsedSchema"), v_port_21.clone()).map(|_| V::Null)?;
    return Ok((adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_then(&[v_props.clone()], vec![("schema", member_lit(&*v_scope_7, "parsedSchema")?)])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DependentRenderer (packages/react/src/DependentHandler/DependentHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DependentHandler/DependentHandler.tsx:12#DependentRenderer
pub fn p_DependentHandler_DependentRenderer(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_DependentHandler_DependentRenderer(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_15 = crate::rt::Lv::undef();
    let mut v_opt_17 = crate::rt::Lv::undef();
    let mut v_t_20 = crate::rt::Lv::undef();
    let mut v_opt_19 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("dependencies"), &V::Null)?);
    let mut v_dependencies = crate::rt::Lv::of((member_lit(v_arg_0, "dependencies")?));
    let mut v_dependentSchemas = crate::rt::Lv::of((member_lit(v_arg_0, "dependentSchemas")?));
    let mut v_dependentRequired = crate::rt::Lv::of((member_lit(v_arg_0, "dependentRequired")?));
    let mut v_Next = crate::rt::Lv::of((member_lit(v_arg_0, "Next")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("dependencies"), crate::lit!("dependentSchemas"), crate::lit!("dependentRequired"), crate::lit!("Next")])], "")?));
    let mut v_scope_7 = crate::rt::Lv::of(obj(vec![]));
    let mut v_check_8 = crate::rt::Lv::of(destructure(&*v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(&*v_props, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(&*v_props, "storeKeys")?));
    let mut v_r_11 = crate::rt::Lv::of(p_UIStoreProvider_useUIStore(&[], &[])?);
    let mut v_check_12 = crate::rt::Lv::of(destructure(&*v_r_11, &crate::lit!("store"), &V::Null)?);
    let mut v_store = crate::rt::Lv::of((member_lit(&*v_r_11, "store")?));
    if (truthy(&member_lit(&*v_storeKeys, "size")?)) {
        if ((strict_eq(&*v_store, &V::Null)) || matches!(*v_store, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_15, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_15, (method_call(&*v_store, &crate::lit!("getValues"), &[], true, false, "store?.getValues")?));
        }
        if ((strict_eq(&*v_store, &V::Null)) || matches!(*v_store, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_17, V::Undef);
        } else if ((strict_eq(&*v_opt_15, &V::Null)) || matches!(*v_opt_15, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_17, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_17, (adapters::lib_method("immutable.getIn", &[v_opt_15.clone(), v_storeKeys.clone()], "")?));
        }
        crate::rt::put_v(&mut *v_t_20, v_opt_17.clone());
    } else {
        if ((strict_eq(&*v_store, &V::Null)) || matches!(*v_store, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_19, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_19, (method_call(&*v_store, &crate::lit!("getValues"), &[], true, false, "store?.getValues")?));
        }
        crate::rt::put_v(&mut *v_t_20, v_opt_19.clone());
    }
    let mut v_currentValues = crate::rt::Lv::of(v_t_20.clone());
    let mut v_port_21 = crate::rt::Lv::of(adapters::derived(&[proc_value(p_DependentHandler_DependentRenderer_lambda_247, vec![v_schema.clone(), v_currentValues.clone(), v_dependencies.clone(), v_dependentSchemas.clone(), v_dependentRequired.clone(), v_scope_7.clone()], ""), arr(vec![v_currentValues.clone(), v_schema.clone(), v_dependencies.clone(), v_dependentSchemas.clone(), v_dependentRequired.clone()])]) /* state.derived */?);
    let _ = put(&*v_scope_7, &crate::lit!("parsedSchema"), v_port_21.clone()).map(|_| V::Null)?;
    return Ok((adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_then(&[v_props.clone()], vec![("schema", member_lit(&*v_scope_7, "parsedSchema")?)])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of InjectSplitSchemaPlugin_InjectSplitSchemaPlugin_lambda_77 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin_lambda_77(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin_lambda_77(bound, a_0)); }
    let v_k: &V = a_0;
    return Ok((p_escapePointer_escapePointer(&[], &[(adapters::port("js.String", &[(*v_k).clone()], "String")?)])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// InjectSplitSchemaPlugin_InjectSplitSchemaPlugin_lambda_77 (packages/react/src/InjectSplitSchemaPlugin/InjectSplitSchemaPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/InjectSplitSchemaPlugin/InjectSplitSchemaPlugin.tsx:22#InjectSplitSchemaPlugin_InjectSplitSchemaPlugin_lambda_77
pub fn p_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin_lambda_77(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin_lambda_77(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_k = args.get(0).unwrap_or(&V::Undef);
    return Ok((p_escapePointer_escapePointer(&[], &[(adapters::port("js.String", &[(*v_k).clone()], "String")?)])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ObjectRenderer_ObjectRendererBase_lambda_78 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ObjectRenderer_ObjectRendererBase_lambda_78(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ObjectRenderer_ObjectRendererBase_lambda_78(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_childSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_childKey: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_props = V::Undef;
    let v_props: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_props) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_schema) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_storeKeys) };
    let mut v_called_1 = crate::rt::Lv::of(method_call(&v_storeKeys, &crate::lit!("push"), &[v_childKey.clone()], false, false, "storeKeys.push")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), 2209869151, t_WidgetEngine_WidgetEngine as usize), p_WidgetEngine_WidgetEngine as ProcFn), merge_then(&[obj_lit(vec![("key", v_childKey.clone())]), v_props.clone()], vec![("schema", v_childSchema.clone()), ("parentSchema", v_schema.clone()), ("storeKeys", v_called_1.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ObjectRenderer_ObjectRendererBase_lambda_78 (packages/react/src/ObjectRenderer/ObjectRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/ObjectRenderer/ObjectRenderer.tsx:25#ObjectRenderer_ObjectRendererBase_lambda_78
pub fn p_ObjectRenderer_ObjectRendererBase_lambda_78(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_childSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_childKey: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_props = V::Undef;
    let v_props: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_props) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_schema) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_storeKeys) };
    let mut v_called_1 = crate::rt::Lv::of(method_call(&v_storeKeys, &crate::lit!("push"), &[v_childKey.clone()], false, false, "storeKeys.push")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), 2209869151, t_WidgetEngine_WidgetEngine as usize), p_WidgetEngine_WidgetEngine as ProcFn), merge_then(&[obj_lit(vec![("key", v_childKey.clone())]), v_props.clone()], vec![("schema", v_childSchema.clone()), ("parentSchema", v_schema.clone()), ("storeKeys", v_called_1.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of parseRefs_parseRefs_lambda_79 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_parseRefs_parseRefs_lambda_79(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_parseRefs_parseRefs_lambda_79(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_refPref = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_scope_2 = V::Undef;
    let v_scope_2: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_2) };
    if matches!(v_refPref, V::Undef) {
        crate::rt::put_v(&mut v_refPref, (adapters::port("immutable.List", &[], "List")?));
    }
    let mut v_port_2 = crate::rt::Lv::of(adapters::im_get_slot(&(member_lit(&v_scope_2, "schema")?), crate::slot!("version"), &crate::lit!("version"), "schema.get")?);
    let mut v_v = crate::rt::Lv::of((if (truthy(&*v_port_2)) { v_port_2.clone() } else { crate::lit!("*") }));
    if !(truthy(&(adapters::lib_method("immutable.contains", &[v_refPref.clone(), v_v.clone()], "")?))) {
        v_refPref = (adapters::lib_method("immutable.push", &[v_refPref.clone(), v_v.clone()], "")?);
    }
    return Ok(v_refPref.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// parseRefs_parseRefs_lambda_79 (packages/react/src/ReferencingHandler/parseRefs.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:181#parseRefs_parseRefs_lambda_79
pub fn p_parseRefs_parseRefs_lambda_79(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut v_refPref = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_scope_2 = V::Undef;
    let v_scope_2: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_scope_2) };
    if matches!(v_refPref, V::Undef) {
        crate::rt::put_v(&mut v_refPref, (adapters::port("immutable.List", &[], "List")?));
    }
    let mut v_port_2 = crate::rt::Lv::of(adapters::im_get_slot(&(member_lit(&v_scope_2, "schema")?), crate::slot!("version"), &crate::lit!("version"), "schema.get")?);
    let mut v_v = crate::rt::Lv::of((if (truthy(&*v_port_2)) { v_port_2.clone() } else { crate::lit!("*") }));
    if !(truthy(&(adapters::lib_method("immutable.contains", &[v_refPref.clone(), v_v.clone()], "")?))) {
        v_refPref = (adapters::lib_method("immutable.push", &[v_refPref.clone(), v_v.clone()], "")?);
    }
    return Ok(v_refPref.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of parseRefs_parseRefsInConditionalKeywords (&V, &V, bool, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_parseRefs_parseRefsInConditionalKeywords(bound: &[V], a_0: &V, a_1: &V, a_2: bool, a_3: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_parseRefs_parseRefsInConditionalKeywords(bound, a_0, a_1, a_2, a_3)); }
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Bool(a_2), a_3.clone()];
    let args: &[V] = &ao_typed_args;
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_context = args.get(1).unwrap_or(&V::Undef);
    let mut v_recursive = arg(args, 2);
    let mut v_pending = arg(args, 3);
    let mut v_acc_6 = crate::rt::Lv::undef();
    let mut v_i_5 = crate::rt::Lv::undef();
    let mut v_keyword = crate::rt::Lv::undef();
    let mut v_ret_8 = crate::rt::Lv::undef();
    let mut v_schemaCond = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_r_14 = crate::rt::Lv::undef();
    let mut v_resCheckSchema = crate::rt::Lv::undef();
    let mut v_obj_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_obj_17 = crate::rt::Lv::undef();
    let mut v_r_19 = crate::rt::Lv::undef();
    let mut v_r_21 = crate::rt::Lv::undef();
    let mut v_items = crate::rt::Lv::undef();
    let mut v_t_24 = crate::rt::Lv::undef();
    let mut v_r_25 = crate::rt::Lv::undef();
    let mut v_itemsSchema = crate::rt::Lv::undef();
    let mut v_obj_26 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_obj_28 = crate::rt::Lv::undef();
    if matches!(v_recursive, V::Undef) {
        crate::rt::put_v(&mut v_recursive, V::Bool(false));
    }
    if matches!(v_pending, V::Undef) {
        crate::rt::put_v(&mut v_pending, (adapters::port("immutable.Map", &[], "Map")?));
    }
    let mut v_scope_2 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_2, &crate::lit!("res"), obj_lit(vec![("schema", (*v_schema).clone()), ("pending", v_pending.clone())])).map(|_| V::Null)?;
    let mut v_list_4 = crate::rt::Lv::of(keys_of(&(p_parseRefs_checkSchema_value(&[], &[])?))?);
    if (!(kind_is(&*v_list_4, "list")) && !(kind_is(&property(&*v_list_4, &crate::lit!("forEach"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("Object.keys(checkSchema).forEach is not a function")], "")?));
    } else {
        crate::rt::put_v(&mut *v_acc_6, V::Null);
        crate::rt::put_v(&mut *v_i_5, n(1.0_f64));
        while truthy(&compare("le", &*v_i_5, &count(&coalesce(&*v_list_4, &arr(vec![])))?)?) {
            crate::rt::put_v(&mut *v_keyword, at(&*v_list_4, &*v_i_5)?);
            crate::rt::put_v(&mut *v_ret_8, V::Null);
            if (true) {
            } else {
                *v_i_5 = add(&*v_i_5, &n(1.0_f64))?;
                continue;
            }
            crate::rt::put_v(&mut *v_schemaCond, (adapters::im_get(&(member_lit(&member_lit(&*v_scope_2, "res")?, "schema")?), &*v_keyword, "res.schema.get")?));
            crate::rt::put_v(&mut *v_t_11, v_schemaCond.clone());
            if (truthy(&*v_t_11)) {
                crate::rt::put_v(&mut *v_t_11, (adapters::is_map_of(&*v_schemaCond)?));
            }
            if (truthy(&*v_t_11)) {
            } else {
                *v_i_5 = add(&*v_i_5, &n(1.0_f64))?;
                continue;
            }
            crate::rt::put_v(&mut *v_t_13, member(&(p_parseRefs_checkSchema_value(&[], &[])?), &*v_keyword)?);
            crate::rt::put_v(&mut *v_r_14, p_parseRefs_parseRefs(&[], &[v_schemaCond.clone(), (*v_context).clone(), (if (truthy(&*v_t_13)) { v_t_13.clone() } else { v_recursive.clone() }), member_lit(&member_lit(&*v_scope_2, "res")?, "pending")?])?);
            if (kind_is(&*v_r_14, "error")) {
            } else {
                crate::rt::put_v(&mut *v_resCheckSchema, v_r_14.clone());
                crate::rt::put_v(&mut *v_obj_15, member_lit(&*v_scope_2, "res")?);
                crate::rt::put_v(&mut *v_port_16, adapters::lib_method("immutable.set", &[member_lit(&member_lit(&*v_scope_2, "res")?, "schema")?, v_keyword.clone(), member_lit(&*v_resCheckSchema, "schema")?], "res.schema.set")?);
                let _ = put(&*v_obj_15, &crate::lit!("schema"), v_port_16.clone()).map(|_| V::Null)?;
                crate::rt::put_v(&mut *v_obj_17, member_lit(&*v_scope_2, "res")?);
                let _ = put(&*v_obj_17, &crate::lit!("pending"), member_lit(&*v_resCheckSchema, "pending")?).map(|_| V::Null)?;
                *v_i_5 = add(&*v_i_5, &n(1.0_f64))?;
                continue;
            }
            return Ok(v_r_14.clone());
        }
        crate::rt::put_v(&mut *v_r_19, p_parseRefs_handleResolve(&[], &[(p_parseRefs_checkConditionalNestedMapSchema_value(&[], &[])?), crate::rt::with_typed(proc_value(p_parseRefs_parseRefsInConditionalKeywords_lambda_248, vec![], ""), 2209869151, t_parseRefs_parseRefsInConditionalKeywords_lambda_248 as usize), member_lit(&member_lit(&*v_scope_2, "res")?, "schema")?, (*v_context).clone(), V::Bool(true), member_lit(&member_lit(&*v_scope_2, "res")?, "pending")?])?);
        if (kind_is(&*v_r_19, "error")) {
            return Ok(v_r_19.clone());
        } else {
            let _ = put(&*v_scope_2, &crate::lit!("res"), v_r_19.clone()).map(|_| V::Null)?;
            crate::rt::put_v(&mut *v_r_21, p_parseRefs_handleResolve(&[], &[(p_parseRefs_checkConditionalNestedArraySchema_value(&[], &[])?), crate::rt::with_typed(proc_value(p_parseRefs_parseRefsInConditionalKeywords_lambda_249, vec![], ""), 2209869151, t_parseRefs_parseRefsInConditionalKeywords_lambda_249 as usize), member_lit(&member_lit(&*v_scope_2, "res")?, "schema")?, (*v_context).clone(), v_recursive.clone(), member_lit(&member_lit(&*v_scope_2, "res")?, "pending")?])?);
            if (kind_is(&*v_r_21, "error")) {
                return Ok(v_r_21.clone());
            } else {
                let _ = put(&*v_scope_2, &crate::lit!("res"), v_r_21.clone()).map(|_| V::Null)?;
                crate::rt::put_v(&mut *v_items, (adapters::im_get(&(member_lit(&member_lit(&*v_scope_2, "res")?, "schema")?), &(crate::lit!("items")), "res.schema.get")?));
                crate::rt::put_v(&mut *v_t_24, v_items.clone());
                if (truthy(&*v_t_24)) {
                    crate::rt::put_v(&mut *v_t_24, (adapters::is_map_of(&*v_items)?));
                }
                if (truthy(&*v_t_24)) {
                    crate::rt::put_v(&mut *v_r_25, p_parseRefs_parseRefs(&[], &[v_items.clone(), (*v_context).clone(), v_recursive.clone(), member_lit(&member_lit(&*v_scope_2, "res")?, "pending")?])?);
                    if (kind_is(&*v_r_25, "error")) {
                        return Ok(v_r_25.clone());
                    } else {
                        crate::rt::put_v(&mut *v_itemsSchema, v_r_25.clone());
                        crate::rt::put_v(&mut *v_obj_26, member_lit(&*v_scope_2, "res")?);
                        crate::rt::put_v(&mut *v_port_27, adapters::lib_method("immutable.set", &[member_lit(&member_lit(&*v_scope_2, "res")?, "schema")?, crate::lit!("items"), member_lit(&*v_itemsSchema, "schema")?], "res.schema.set")?);
                        let _ = put(&*v_obj_26, &crate::lit!("schema"), v_port_27.clone()).map(|_| V::Null)?;
                        crate::rt::put_v(&mut *v_obj_28, member_lit(&*v_scope_2, "res")?);
                        let _ = put(&*v_obj_28, &crate::lit!("pending"), member_lit(&*v_itemsSchema, "pending")?).map(|_| V::Null)?;
                    }
                }
                return Ok(member_lit(&*v_scope_2, "res")?);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// parseRefsInConditionalKeywords (packages/react/src/ReferencingHandler/parseRefs.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:104#parseRefsInConditionalKeywords
pub fn p_parseRefs_parseRefsInConditionalKeywords(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_context = args.get(1).unwrap_or(&V::Undef);
    let mut v_recursive = arg(args, 2);
    let mut v_pending = arg(args, 3);
    let mut v_acc_6 = crate::rt::Lv::undef();
    let mut v_i_5 = crate::rt::Lv::undef();
    let mut v_keyword = crate::rt::Lv::undef();
    let mut v_ret_8 = crate::rt::Lv::undef();
    let mut v_schemaCond = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_r_14 = crate::rt::Lv::undef();
    let mut v_resCheckSchema = crate::rt::Lv::undef();
    let mut v_obj_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_obj_17 = crate::rt::Lv::undef();
    let mut v_r_19 = crate::rt::Lv::undef();
    let mut v_r_21 = crate::rt::Lv::undef();
    let mut v_items = crate::rt::Lv::undef();
    let mut v_t_24 = crate::rt::Lv::undef();
    let mut v_r_25 = crate::rt::Lv::undef();
    let mut v_itemsSchema = crate::rt::Lv::undef();
    let mut v_obj_26 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_obj_28 = crate::rt::Lv::undef();
    if matches!(v_recursive, V::Undef) {
        crate::rt::put_v(&mut v_recursive, V::Bool(false));
    }
    if matches!(v_pending, V::Undef) {
        crate::rt::put_v(&mut v_pending, (adapters::port("immutable.Map", &[], "Map")?));
    }
    let mut v_scope_2 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_2, &crate::lit!("res"), obj_lit(vec![("schema", (*v_schema).clone()), ("pending", v_pending.clone())])).map(|_| V::Null)?;
    let mut v_list_4 = crate::rt::Lv::of(keys_of(&(p_parseRefs_checkSchema_value(&[], &[])?))?);
    if (!(kind_is(&*v_list_4, "list")) && !(kind_is(&property(&*v_list_4, &crate::lit!("forEach"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("Object.keys(checkSchema).forEach is not a function")], "")?));
    } else {
        crate::rt::put_v(&mut *v_acc_6, V::Null);
        crate::rt::put_v(&mut *v_i_5, n(1.0_f64));
        while truthy(&compare("le", &*v_i_5, &count(&coalesce(&*v_list_4, &arr(vec![])))?)?) {
            crate::rt::put_v(&mut *v_keyword, at(&*v_list_4, &*v_i_5)?);
            crate::rt::put_v(&mut *v_ret_8, V::Null);
            if (true) {
            } else {
                *v_i_5 = add(&*v_i_5, &n(1.0_f64))?;
                continue;
            }
            crate::rt::put_v(&mut *v_schemaCond, (adapters::im_get(&(member_lit(&member_lit(&*v_scope_2, "res")?, "schema")?), &*v_keyword, "res.schema.get")?));
            crate::rt::put_v(&mut *v_t_11, v_schemaCond.clone());
            if (truthy(&*v_t_11)) {
                crate::rt::put_v(&mut *v_t_11, (adapters::is_map_of(&*v_schemaCond)?));
            }
            if (truthy(&*v_t_11)) {
            } else {
                *v_i_5 = add(&*v_i_5, &n(1.0_f64))?;
                continue;
            }
            crate::rt::put_v(&mut *v_t_13, member(&(p_parseRefs_checkSchema_value(&[], &[])?), &*v_keyword)?);
            crate::rt::put_v(&mut *v_r_14, p_parseRefs_parseRefs(&[], &[v_schemaCond.clone(), (*v_context).clone(), (if (truthy(&*v_t_13)) { v_t_13.clone() } else { v_recursive.clone() }), member_lit(&member_lit(&*v_scope_2, "res")?, "pending")?])?);
            if (kind_is(&*v_r_14, "error")) {
            } else {
                crate::rt::put_v(&mut *v_resCheckSchema, v_r_14.clone());
                crate::rt::put_v(&mut *v_obj_15, member_lit(&*v_scope_2, "res")?);
                crate::rt::put_v(&mut *v_port_16, adapters::lib_method("immutable.set", &[member_lit(&member_lit(&*v_scope_2, "res")?, "schema")?, v_keyword.clone(), member_lit(&*v_resCheckSchema, "schema")?], "res.schema.set")?);
                let _ = put(&*v_obj_15, &crate::lit!("schema"), v_port_16.clone()).map(|_| V::Null)?;
                crate::rt::put_v(&mut *v_obj_17, member_lit(&*v_scope_2, "res")?);
                let _ = put(&*v_obj_17, &crate::lit!("pending"), member_lit(&*v_resCheckSchema, "pending")?).map(|_| V::Null)?;
                *v_i_5 = add(&*v_i_5, &n(1.0_f64))?;
                continue;
            }
            return Ok(v_r_14.clone());
        }
        crate::rt::put_v(&mut *v_r_19, p_parseRefs_handleResolve(&[], &[(p_parseRefs_checkConditionalNestedMapSchema_value(&[], &[])?), crate::rt::with_typed(proc_value(p_parseRefs_parseRefsInConditionalKeywords_lambda_248, vec![], ""), 2209869151, t_parseRefs_parseRefsInConditionalKeywords_lambda_248 as usize), member_lit(&member_lit(&*v_scope_2, "res")?, "schema")?, (*v_context).clone(), V::Bool(true), member_lit(&member_lit(&*v_scope_2, "res")?, "pending")?])?);
        if (kind_is(&*v_r_19, "error")) {
            return Ok(v_r_19.clone());
        } else {
            let _ = put(&*v_scope_2, &crate::lit!("res"), v_r_19.clone()).map(|_| V::Null)?;
            crate::rt::put_v(&mut *v_r_21, p_parseRefs_handleResolve(&[], &[(p_parseRefs_checkConditionalNestedArraySchema_value(&[], &[])?), crate::rt::with_typed(proc_value(p_parseRefs_parseRefsInConditionalKeywords_lambda_249, vec![], ""), 2209869151, t_parseRefs_parseRefsInConditionalKeywords_lambda_249 as usize), member_lit(&member_lit(&*v_scope_2, "res")?, "schema")?, (*v_context).clone(), v_recursive.clone(), member_lit(&member_lit(&*v_scope_2, "res")?, "pending")?])?);
            if (kind_is(&*v_r_21, "error")) {
                return Ok(v_r_21.clone());
            } else {
                let _ = put(&*v_scope_2, &crate::lit!("res"), v_r_21.clone()).map(|_| V::Null)?;
                crate::rt::put_v(&mut *v_items, (adapters::im_get(&(member_lit(&member_lit(&*v_scope_2, "res")?, "schema")?), &(crate::lit!("items")), "res.schema.get")?));
                crate::rt::put_v(&mut *v_t_24, v_items.clone());
                if (truthy(&*v_t_24)) {
                    crate::rt::put_v(&mut *v_t_24, (adapters::is_map_of(&*v_items)?));
                }
                if (truthy(&*v_t_24)) {
                    crate::rt::put_v(&mut *v_r_25, p_parseRefs_parseRefs(&[], &[v_items.clone(), (*v_context).clone(), v_recursive.clone(), member_lit(&member_lit(&*v_scope_2, "res")?, "pending")?])?);
                    if (kind_is(&*v_r_25, "error")) {
                        return Ok(v_r_25.clone());
                    } else {
                        crate::rt::put_v(&mut *v_itemsSchema, v_r_25.clone());
                        crate::rt::put_v(&mut *v_obj_26, member_lit(&*v_scope_2, "res")?);
                        crate::rt::put_v(&mut *v_port_27, adapters::lib_method("immutable.set", &[member_lit(&member_lit(&*v_scope_2, "res")?, "schema")?, crate::lit!("items"), member_lit(&*v_itemsSchema, "schema")?], "res.schema.set")?);
                        let _ = put(&*v_obj_26, &crate::lit!("schema"), v_port_27.clone()).map(|_| V::Null)?;
                        crate::rt::put_v(&mut *v_obj_28, member_lit(&*v_scope_2, "res")?);
                        let _ = put(&*v_obj_28, &crate::lit!("pending"), member_lit(&*v_itemsSchema, "pending")?).map(|_| V::Null)?;
                    }
                }
                return Ok(member_lit(&*v_scope_2, "res")?);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of parseRefs_parseRefsInRenderingKeywords (&V, &V, bool, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_parseRefs_parseRefsInRenderingKeywords(bound: &[V], a_0: &V, a_1: &V, a_2: bool, a_3: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_parseRefs_parseRefsInRenderingKeywords(bound, a_0, a_1, a_2, a_3)); }
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Bool(a_2), a_3.clone()];
    let args: &[V] = &ao_typed_args;
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_context = args.get(1).unwrap_or(&V::Undef);
    let mut v_recursive = arg(args, 2);
    let mut v_pending = arg(args, 3);
    let mut v_r_5 = crate::rt::Lv::undef();
    if matches!(v_recursive, V::Undef) {
        crate::rt::put_v(&mut v_recursive, V::Bool(false));
    }
    if matches!(v_pending, V::Undef) {
        crate::rt::put_v(&mut v_pending, (adapters::port("immutable.Map", &[], "Map")?));
    }
    let mut v_res = crate::rt::Lv::of(obj_lit(vec![("schema", (*v_schema).clone()), ("pending", v_pending.clone())]));
    let mut v_r_3 = crate::rt::Lv::of(p_parseRefs_handleResolve(&[], &[(p_parseRefs_checkNestedMapSchema_value(&[], &[])?), crate::rt::with_typed(proc_value(p_parseRefs_parseRefsInRenderingKeywords_lambda_250, vec![], ""), 2209869151, t_parseRefs_parseRefsInRenderingKeywords_lambda_250 as usize), member_lit(&*v_res, "schema")?, (*v_context).clone(), v_recursive.clone(), member_lit(&*v_res, "pending")?])?);
    if (kind_is(&*v_r_3, "error")) {
        return Ok(v_r_3.clone());
    } else {
        crate::rt::put_v(&mut *v_res, v_r_3.clone());
        crate::rt::put_v(&mut *v_r_5, p_parseRefs_handleResolve(&[], &[(p_parseRefs_checkNestedArraySchema_value(&[], &[])?), crate::rt::with_typed(proc_value(p_parseRefs_parseRefsInRenderingKeywords_lambda_251, vec![], ""), 2209869151, t_parseRefs_parseRefsInRenderingKeywords_lambda_251 as usize), member_lit(&*v_res, "schema")?, (*v_context).clone(), v_recursive.clone(), member_lit(&*v_res, "pending")?])?);
        if (kind_is(&*v_r_5, "error")) {
            return Ok(v_r_5.clone());
        } else {
            crate::rt::put_v(&mut *v_res, v_r_5.clone());
            return Ok(v_res.clone());
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// parseRefsInRenderingKeywords (packages/react/src/ReferencingHandler/parseRefs.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:57#parseRefsInRenderingKeywords
pub fn p_parseRefs_parseRefsInRenderingKeywords(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_context = args.get(1).unwrap_or(&V::Undef);
    let mut v_recursive = arg(args, 2);
    let mut v_pending = arg(args, 3);
    let mut v_r_5 = crate::rt::Lv::undef();
    if matches!(v_recursive, V::Undef) {
        crate::rt::put_v(&mut v_recursive, V::Bool(false));
    }
    if matches!(v_pending, V::Undef) {
        crate::rt::put_v(&mut v_pending, (adapters::port("immutable.Map", &[], "Map")?));
    }
    let mut v_res = crate::rt::Lv::of(obj_lit(vec![("schema", (*v_schema).clone()), ("pending", v_pending.clone())]));
    let mut v_r_3 = crate::rt::Lv::of(p_parseRefs_handleResolve(&[], &[(p_parseRefs_checkNestedMapSchema_value(&[], &[])?), crate::rt::with_typed(proc_value(p_parseRefs_parseRefsInRenderingKeywords_lambda_250, vec![], ""), 2209869151, t_parseRefs_parseRefsInRenderingKeywords_lambda_250 as usize), member_lit(&*v_res, "schema")?, (*v_context).clone(), v_recursive.clone(), member_lit(&*v_res, "pending")?])?);
    if (kind_is(&*v_r_3, "error")) {
        return Ok(v_r_3.clone());
    } else {
        crate::rt::put_v(&mut *v_res, v_r_3.clone());
        crate::rt::put_v(&mut *v_r_5, p_parseRefs_handleResolve(&[], &[(p_parseRefs_checkNestedArraySchema_value(&[], &[])?), crate::rt::with_typed(proc_value(p_parseRefs_parseRefsInRenderingKeywords_lambda_251, vec![], ""), 2209869151, t_parseRefs_parseRefsInRenderingKeywords_lambda_251 as usize), member_lit(&*v_res, "schema")?, (*v_context).clone(), v_recursive.clone(), member_lit(&*v_res, "pending")?])?);
        if (kind_is(&*v_r_5, "error")) {
            return Ok(v_r_5.clone());
        } else {
            crate::rt::put_v(&mut *v_res, v_r_5.clone());
            return Ok(v_res.clone());
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of resolveRef_resolveRef_lambda_80 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_resolveRef_resolveRef_lambda_80(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_resolveRef_resolveRef_lambda_80(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_def: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_ref = V::Undef;
    let v_ref: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_ref) };
    let mut v_t_3 = crate::rt::Lv::of(V::Bool(strict_eq(&(method_call(&v_def, &crate::lit!("get"), &[crate::lit!("id")], false, false, "def.get")?), &v_ref)));
    if truthy(&not(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, V::Bool(strict_eq(&(method_call(&v_def, &crate::lit!("get"), &[crate::lit!("$id")], false, false, "def.get")?), &v_ref)));
    }
    let mut v_t_5 = crate::rt::Lv::of(v_t_3.clone());
    if !(truthy(&*v_t_5)) {
        crate::rt::put_v(&mut *v_t_5, V::Bool(strict_eq(&(method_call(&v_def, &crate::lit!("get"), &[crate::lit!("$anchor")], false, false, "def.get")?), &substring(&v_ref, &n(2.0_f64), &V::Undef)?)));
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// resolveRef_resolveRef_lambda_80 (packages/react/src/ReferencingHandler/resolveRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/resolveRef.ts:69#resolveRef_resolveRef_lambda_80
pub fn p_resolveRef_resolveRef_lambda_80(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_def: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_ref = V::Undef;
    let v_ref: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_ref) };
    let mut v_t_3 = crate::rt::Lv::of(V::Bool(strict_eq(&(method_call(&v_def, &crate::lit!("get"), &[crate::lit!("id")], false, false, "def.get")?), &v_ref)));
    if truthy(&not(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, V::Bool(strict_eq(&(method_call(&v_def, &crate::lit!("get"), &[crate::lit!("$id")], false, false, "def.get")?), &v_ref)));
    }
    let mut v_t_5 = crate::rt::Lv::of(v_t_3.clone());
    if !(truthy(&*v_t_5)) {
        crate::rt::put_v(&mut *v_t_5, V::Bool(strict_eq(&(method_call(&v_def, &crate::lit!("get"), &[crate::lit!("$anchor")], false, false, "def.get")?), &substring(&v_ref, &n(2.0_f64), &V::Undef)?)));
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of schemaRefUtils_removeFragmentFromRevUrl (&std::rc::Rc<str>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_schemaRefUtils_removeFragmentFromRevUrl(bound: &[V], a_0: &std::rc::Rc<str>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_schemaRefUtils_removeFragmentFromRevUrl(bound, a_0)); }
    let ao_typed_args = [V::Str(a_0.clone())];
    let args: &[V] = &ao_typed_args;
    let v_url = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    if (!strict_eq(&(method_call(v_url, &crate::lit!("indexOf"), &[crate::lit!("#/")], false, false, "url.indexOf")?), &n(-1.0_f64))) {
        crate::rt::put_v(&mut *v_t_7, add(&(method_call(v_url, &crate::lit!("indexOf"), &[crate::lit!("#/")], false, false, "url.indexOf")?), &n(2.0_f64))?);
    } else {
        if (!strict_eq(&(method_call(v_url, &crate::lit!("indexOf"), &[crate::lit!("#")], false, false, "url.indexOf")?), &n(-1.0_f64))) {
            crate::rt::put_v(&mut *v_t_6, add(&(method_call(v_url, &crate::lit!("indexOf"), &[crate::lit!("#")], false, false, "url.indexOf")?), &n(1.0_f64))?);
        } else {
            crate::rt::put_v(&mut *v_t_6, n(0.0_f64));
        }
        crate::rt::put_v(&mut *v_t_7, v_t_6.clone());
    }
    return Ok((method_call(v_url, &crate::lit!("slice"), &[v_t_7.clone()], false, false, "url.slice")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// removeFragmentFromRevUrl (packages/react/src/ReferencingHandler/schemaRefUtils.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/schemaRefUtils.ts:15#removeFragmentFromRevUrl
pub fn p_schemaRefUtils_removeFragmentFromRevUrl(bound: &[V], args: &[V]) -> R {
    let v_url = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    if (!strict_eq(&(method_call(v_url, &crate::lit!("indexOf"), &[crate::lit!("#/")], false, false, "url.indexOf")?), &n(-1.0_f64))) {
        crate::rt::put_v(&mut *v_t_7, add(&(method_call(v_url, &crate::lit!("indexOf"), &[crate::lit!("#/")], false, false, "url.indexOf")?), &n(2.0_f64))?);
    } else {
        if (!strict_eq(&(method_call(v_url, &crate::lit!("indexOf"), &[crate::lit!("#")], false, false, "url.indexOf")?), &n(-1.0_f64))) {
            crate::rt::put_v(&mut *v_t_6, add(&(method_call(v_url, &crate::lit!("indexOf"), &[crate::lit!("#")], false, false, "url.indexOf")?), &n(1.0_f64))?);
        } else {
            crate::rt::put_v(&mut *v_t_6, n(0.0_f64));
        }
        crate::rt::put_v(&mut *v_t_7, v_t_6.clone());
    }
    return Ok((method_call(v_url, &crate::lit!("slice"), &[v_t_7.clone()], false, false, "url.slice")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useSchemaNetworkRef_useSchemaNetworkRef_lambda_81 (packages/react/src/ReferencingHandler/useSchemaNetworkRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/useSchemaNetworkRef.ts:34#useSchemaNetworkRef_useSchemaNetworkRef_lambda_81
pub fn p_useSchemaNetworkRef_useSchemaNetworkRef_lambda_81(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_ref: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_rootId = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_versions = if bound.is_empty() { arg(args, 2) } else { arg(args, 2) };
    let mut ao_h_id = V::Undef;
    let v_id: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_id) };
    let mut ao_h_loader = V::Undef;
    let v_loader: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_loader) };
    let mut v_called_5 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    if matches!(v_rootId, V::Undef) {
        crate::rt::put_v(&mut v_rootId, crate::lit!("#"));
    }
    if matches!(v_versions, V::Undef) {
        crate::rt::put_v(&mut v_versions, V::Undef);
    }
    let mut v_r_1 = crate::rt::Lv::of(p_useSchemaNetworkRef_getUrls(&[], &[v_ref.clone(), (if (strict_eq(&v_rootId, &crate::lit!("#"))) { v_id.clone() } else { v_rootId.clone() })])?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_r_1, &crate::lit!("cleanUrl"), &V::Null)?);
    let mut v_cleanUrl = crate::rt::Lv::of((member_lit(&*v_r_1, "cleanUrl")?));
    if ((truthy(&v_loader)) && (truthy(&*v_cleanUrl))) {
        crate::rt::put_v(&mut *v_called_5, method_call(&(call_text(&v_loader, &[v_cleanUrl.clone(), v_versions.clone()], "loader")?), &crate::lit!("then"), &[], false, false, "")?);
    }
    if !(truthy(&v_loader)) {
        if (strict_eq(&(crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?), &crate::lit!("development"))) {
            crate::rt::put_v(&mut *v_port_7, adapters::port("js.console.error", &[crate::lit!("ReferencingNetworkLoader `loadSchema` not defined, maybe missing `UIApiProvider`")], "console.error")?);
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useSchemaNetworkRef_useSchemaNetworkRef_lambda_82 (packages/react/src/ReferencingHandler/useSchemaNetworkRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/useSchemaNetworkRef.ts:48#useSchemaNetworkRef_useSchemaNetworkRef_lambda_82
pub fn p_useSchemaNetworkRef_useSchemaNetworkRef_lambda_82(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_ref: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_rootId = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_version = if bound.is_empty() { arg(args, 2) } else { arg(args, 2) };
    let mut ao_h_id = V::Undef;
    let v_id: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_id) };
    let mut v_currentSchemas = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 1) };
    let mut v_opt_7 = crate::rt::Lv::undef();
    let mut v_opt_10 = crate::rt::Lv::undef();
    let mut v_tmpSchema = crate::rt::Lv::undef();
    let mut v_fragment = crate::rt::Lv::undef();
    let mut v_t_15 = crate::rt::Lv::undef();
    let mut v_called_17 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    if matches!(v_rootId, V::Undef) {
        crate::rt::put_v(&mut v_rootId, crate::lit!("#"));
    }
    if matches!(v_version, V::Undef) {
        crate::rt::put_v(&mut v_version, V::Undef);
    }
    let mut v_r_1 = crate::rt::Lv::of(p_useSchemaNetworkRef_getUrls(&[], &[v_ref.clone(), (if (strict_eq(&v_rootId, &crate::lit!("#"))) { v_id.clone() } else { v_rootId.clone() })])?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_r_1, &crate::lit!("cleanUrl"), &V::Null)?);
    let mut v_cleanUrl = crate::rt::Lv::of((member_lit(&*v_r_1, "cleanUrl")?));
    let mut v_schemaUrl = crate::rt::Lv::of((member_lit(&*v_r_1, "schemaUrl")?));
    let mut v_schema = crate::rt::Lv::of(V::Null);
    let mut v_t_5 = crate::rt::Lv::of(V::Bool(type_is(&*v_cleanUrl, "string")));
    let mut v_t_8 = crate::rt::Lv::of((if truthy(&*v_t_5) { v_schemaUrl.clone() } else { v_t_5.clone() }));
    if (truthy(&*v_t_8)) {
        if ((strict_eq(&v_currentSchemas, &V::Null)) || matches!(v_currentSchemas, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_7, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_7, (method_call(&v_currentSchemas, &crate::lit!("has"), &[v_cleanUrl.clone()], true, false, "currentSchemas?.has")?));
        }
        crate::rt::put_v(&mut *v_t_8, v_opt_7.clone());
    }
    if (truthy(&*v_t_8)) {
        if ((strict_eq(&v_currentSchemas, &V::Null)) || matches!(v_currentSchemas, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_10, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_10, (method_call(&v_currentSchemas, &crate::lit!("get"), &[v_cleanUrl.clone()], true, false, "currentSchemas?.get")?));
        }
        crate::rt::put_v(&mut *v_tmpSchema, v_opt_10.clone());
        crate::rt::put_v(&mut *v_fragment, (p_schemaRefUtils_getFragmentFromUrl(&[], &[v_schemaUrl.clone()])?));
        if ((truthy(&*v_tmpSchema)) && (truthy(&*v_fragment))) {
            *v_tmpSchema = (p_resolvePointer_resolvePointer(&[], &[add(&crate::lit!("#/"), &*v_fragment)?, v_tmpSchema.clone()])?);
        }
        if !(truthy(&*v_tmpSchema)) {
            return Ok(V::Null);
        } else {
            crate::rt::put_v(&mut *v_t_15, is_undefined(&v_version));
            if truthy(&not(&*v_t_15)) {
                crate::rt::put_v(&mut *v_t_15, V::Bool(strict_eq(&(v_version.clone()), &(method_call(&*v_tmpSchema, &crate::lit!("get"), &[crate::lit!("version")], false, false, "tmpSchema.get")?))));
            }
            if ((truthy(&*v_t_15)) || (strict_eq(&v_version, &crate::lit!("*")))) {
                crate::rt::put_v(&mut *v_schema, v_tmpSchema.clone());
            } else {
                if (strict_eq(&(crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?), &crate::lit!("development"))) {
                    crate::rt::put_v(&mut *v_called_17, method_call(&*v_tmpSchema, &crate::lit!("get"), &[crate::lit!("version")], false, false, "tmpSchema.get")?);
                    crate::rt::put_v(&mut *v_port_18, adapters::port("js.console.log", &[crate::lit!("getSchema.not-found-version"), v_ref.clone(), v_rootId.clone(), v_version.clone(), v_called_17.clone()], "console.log")?);
                }
            }
        }
    }
    return Ok(v_schema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useSchemaRef_useSchemaRef_lambda_83 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useSchemaRef_useSchemaRef_lambda_83(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useSchemaRef_useSchemaRef_lambda_83(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_definitions = V::Undef;
    let v_definitions: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_definitions) };
    let mut ao_h_isRoot = V::Undef;
    let v_isRoot: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_isRoot) };
    let mut ao_h_maybeRootSchema = V::Undef;
    let v_maybeRootSchema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_maybeRootSchema) };
    let mut ao_h_getSchema = V::Undef;
    let v_getSchema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_getSchema) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_scope_1) };
    let mut v_r_1 = crate::rt::Lv::of(p_parseRefs_parseRefs(&[], &[member_lit(&v_scope_1, "schema")?, obj_lit(vec![("defs", v_definitions.clone()), ("root", (if (truthy(&v_isRoot)) { member_lit(&v_scope_1, "schema")? } else { v_maybeRootSchema.clone() })), ("getLoadedSchema", v_getSchema.clone())]), V::Undef, V::Undef])?);
    if (kind_is(&*v_r_1, "error")) {
        return Ok(v_r_1.clone());
    } else {
        return Ok(v_r_1.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useSchemaRef_useSchemaRef_lambda_83 (packages/react/src/ReferencingHandler/useSchemaRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/useSchemaRef.ts:21#useSchemaRef_useSchemaRef_lambda_83
pub fn p_useSchemaRef_useSchemaRef_lambda_83(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_definitions = V::Undef;
    let v_definitions: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_definitions) };
    let mut ao_h_isRoot = V::Undef;
    let v_isRoot: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_isRoot) };
    let mut ao_h_maybeRootSchema = V::Undef;
    let v_maybeRootSchema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_maybeRootSchema) };
    let mut ao_h_getSchema = V::Undef;
    let v_getSchema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_getSchema) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_scope_1) };
    let mut v_r_1 = crate::rt::Lv::of(p_parseRefs_parseRefs(&[], &[member_lit(&v_scope_1, "schema")?, obj_lit(vec![("defs", v_definitions.clone()), ("root", (if (truthy(&v_isRoot)) { member_lit(&v_scope_1, "schema")? } else { v_maybeRootSchema.clone() })), ("getLoadedSchema", v_getSchema.clone())]), V::Undef, V::Undef])?);
    if (kind_is(&*v_r_1, "error")) {
        return Ok(v_r_1.clone());
    } else {
        return Ok(v_r_1.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useSchemaRef_useSchemaRef_lambda_84 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useSchemaRef_useSchemaRef_lambda_84(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useSchemaRef_useSchemaRef_lambda_84(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_refsPending = V::Undef;
    let v_refsPending: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_refsPending) };
    let mut ao_h_loadSchema = V::Undef;
    let v_loadSchema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_loadSchema) };
    let mut v_called_1 = crate::rt::Lv::undef();
    if truthy(&compare("gt", &member_lit(&v_refsPending, "size")?, &n(0.0_f64))?) {
        crate::rt::put_v(&mut *v_called_1, method_call(&v_refsPending, &crate::lit!("forEach"), &[proc_value(p_useSchemaRef_useSchemaRef_lambda_84_lambda_253, vec![v_loadSchema.clone()], "")], false, false, "refsPending.forEach")?);
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useSchemaRef_useSchemaRef_lambda_84 (packages/react/src/ReferencingHandler/useSchemaRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/useSchemaRef.ts:35#useSchemaRef_useSchemaRef_lambda_84
pub fn p_useSchemaRef_useSchemaRef_lambda_84(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_refsPending = V::Undef;
    let v_refsPending: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_refsPending) };
    let mut ao_h_loadSchema = V::Undef;
    let v_loadSchema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_loadSchema) };
    let mut v_called_1 = crate::rt::Lv::undef();
    if truthy(&compare("gt", &member_lit(&v_refsPending, "size")?, &n(0.0_f64))?) {
        crate::rt::put_v(&mut *v_called_1, method_call(&v_refsPending, &crate::lit!("forEach"), &[proc_value(p_useSchemaRef_useSchemaRef_lambda_84_lambda_253, vec![v_loadSchema.clone()], "")], false, false, "refsPending.forEach")?);
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaLayer_SchemaLayerGroupBase (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaLayer_SchemaLayerGroupBase(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaLayer_SchemaLayerGroupBase(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_onSchema = crate::rt::Lv::of((member_lit(v_arg_0, "onSchema")?));
    let mut v_currentSchema = crate::rt::Lv::of((p_useImmutable_useImmutable(&[], &[v_schema.clone()])?));
    let mut v_port_6 = crate::rt::Lv::of(adapters::effect(&[proc_value(p_SchemaLayer_SchemaLayerGroupBase_lambda_254, vec![v_onSchema.clone(), v_currentSchema.clone()], ""), arr(vec![v_onSchema.clone(), v_currentSchema.clone()])]) /* effect.after-commit */?);
    return Ok(v_children.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaLayerGroupBase (packages/react/src/SchemaLayer/SchemaLayer.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaLayer/SchemaLayer.tsx:12#SchemaLayerGroupBase
pub fn p_SchemaLayer_SchemaLayerGroupBase(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_SchemaLayer_SchemaLayerGroupBase(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_onSchema = crate::rt::Lv::of((member_lit(v_arg_0, "onSchema")?));
    let mut v_currentSchema = crate::rt::Lv::of((p_useImmutable_useImmutable(&[], &[v_schema.clone()])?));
    let mut v_port_6 = crate::rt::Lv::of(adapters::effect(&[proc_value(p_SchemaLayer_SchemaLayerGroupBase_lambda_254, vec![v_onSchema.clone(), v_currentSchema.clone()], ""), arr(vec![v_onSchema.clone(), v_currentSchema.clone()])]) /* effect.after-commit */?);
    return Ok(v_children.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaRootProvider_SchemaRootProviderBase_lambda_85 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaRootProvider_SchemaRootProviderBase_lambda_85(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaRootProvider_SchemaRootProviderBase_lambda_85(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_id = V::Undef;
    let v_id: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_id) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_schema) };
    let mut ao_h_further = V::Undef;
    let v_further: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_further) };
    return Ok(merge_list(&[obj_lit(vec![("id", v_id.clone()), ("schema", v_schema.clone())]), v_further.clone()])?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaRootProvider_SchemaRootProviderBase_lambda_85 (packages/react/src/SchemaRootProvider/SchemaRootProvider.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaRootProvider/SchemaRootProvider.tsx:37#SchemaRootProvider_SchemaRootProviderBase_lambda_85
pub fn p_SchemaRootProvider_SchemaRootProviderBase_lambda_85(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_id = V::Undef;
    let v_id: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_id) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_schema) };
    let mut ao_h_further = V::Undef;
    let v_further: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_further) };
    return Ok(merge_list(&[obj_lit(vec![("id", v_id.clone()), ("schema", v_schema.clone())]), v_further.clone()])?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaRootContext (made once)
/// @origin @ui-schema/react@0.0.0/SchemaRootProvider/SchemaRootProvider.tsx:27#SchemaRootContext (made once)
pub fn p_SchemaRootProvider_SchemaRootContext_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("SchemaRootProvider_SchemaRootContext_value"))?) {
        return Ok(property(&v_app, &crate::lit!("SchemaRootProvider_SchemaRootContext_value"))?);
    } else {
        crate::rt::put_v(&mut *v_port_1, adapters::context_new(&[obj_lit(vec![("id", V::Undef), ("schema", V::Undef)])]) /* state.context */?);
        let _ = put(&v_app, &crate::lit!("SchemaRootProvider_SchemaRootContext_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("SchemaRootProvider_SchemaRootContext_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of VirtualWidgetRenderer_VirtualArrayRenderer_lambda_86 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_VirtualWidgetRenderer_VirtualArrayRenderer_lambda_86(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_VirtualWidgetRenderer_VirtualArrayRenderer_lambda_86(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v__val: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_i: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_items = V::Undef;
    let v_items: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_items) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_schema) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_storeKeys) };
    let mut ao_h_virtualWidgets = V::Undef;
    let v_virtualWidgets: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_virtualWidgets) };
    let mut ao_h_binding = V::Undef;
    let v_binding: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_binding) };
    let mut v_t_3 = crate::rt::Lv::undef();
    if (truthy(&(adapters::is_list_of(&v_items)?))) {
        crate::rt::put_v(&mut *v_t_3, (adapters::im_get(&v_items, &v_i, "items.get")?));
    } else {
        crate::rt::put_v(&mut *v_t_3, v_items.clone());
    }
    let mut v_port_4 = crate::rt::Lv::of(adapters::lib_method("immutable.push", &[v_storeKeys.clone(), v_i.clone()], "storeKeys.push")?);
    return Ok((adapters::element(declared_value(crate::rt::with_typed(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), 2209869151, t_WidgetEngine_WidgetEngine as usize), p_WidgetEngine_WidgetEngine as ProcFn), &[("key", v_i.clone()), ("schema", v_t_3.clone()), ("parentSchema", v_schema.clone()), ("storeKeys", v_port_4.clone()), ("virtualWidgets", v_virtualWidgets.clone()), ("binding", v_binding.clone()), ("isVirtual", V::Bool(true))], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// VirtualWidgetRenderer_VirtualArrayRenderer_lambda_86 (packages/react/src/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx:25#VirtualWidgetRenderer_VirtualArrayRenderer_lambda_86
pub fn p_VirtualWidgetRenderer_VirtualArrayRenderer_lambda_86(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v__val: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_i: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_items = V::Undef;
    let v_items: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_items) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_schema) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_storeKeys) };
    let mut ao_h_virtualWidgets = V::Undef;
    let v_virtualWidgets: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_virtualWidgets) };
    let mut ao_h_binding = V::Undef;
    let v_binding: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_binding) };
    let mut v_t_3 = crate::rt::Lv::undef();
    if (truthy(&(adapters::is_list_of(&v_items)?))) {
        crate::rt::put_v(&mut *v_t_3, (adapters::im_get(&v_items, &v_i, "items.get")?));
    } else {
        crate::rt::put_v(&mut *v_t_3, v_items.clone());
    }
    let mut v_port_4 = crate::rt::Lv::of(adapters::lib_method("immutable.push", &[v_storeKeys.clone(), v_i.clone()], "storeKeys.push")?);
    return Ok((adapters::element(declared_value(crate::rt::with_typed(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), 2209869151, t_WidgetEngine_WidgetEngine as usize), p_WidgetEngine_WidgetEngine as ProcFn), &[("key", v_i.clone()), ("schema", v_t_3.clone()), ("parentSchema", v_schema.clone()), ("storeKeys", v_port_4.clone()), ("virtualWidgets", v_virtualWidgets.clone()), ("binding", v_binding.clone()), ("isVirtual", V::Bool(true))], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_arg_0: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_schemaPlugins = V::Undef;
    let v_schemaPlugins: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schemaPlugins) };
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("Next"), &V::Null)?);
    let mut v_Next = crate::rt::Lv::of((member_lit(&v_arg_0, "Next")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[v_arg_0.clone(), arr(vec![crate::lit!("Next")])], "")?));
    let mut v_r_4 = crate::rt::Lv::of(p_SchemaResourceProvider_useSchemaResource(&[], &[])?);
    let mut v_check_5 = crate::rt::Lv::of(destructure(&*v_r_4, &crate::lit!("resource"), &V::Null)?);
    let mut v_resource = crate::rt::Lv::of((member_lit(&*v_r_4, "resource")?));
    let mut v_changedProps = crate::rt::Lv::of((p_useMemoWithObject_useMemoWithObject(&[], &[crate::rt::with_typed(proc_value(p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87_lambda_255, vec![v_schemaPlugins.clone(), v_resource.clone(), v_props.clone()], ""), 2876370679, t_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87_lambda_255 as usize), merge_list(&[obj_lit(vec![("resource", v_resource.clone())]), v_props.clone()])?])?));
    return Ok((adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_list(&[v_changedProps.clone()])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87 (packages/react/src/SchemaPluginsAdapter/SchemaPluginsAdapter.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaPluginsAdapter/SchemaPluginsAdapter.tsx:9#SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87
pub fn p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_arg_0: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_schemaPlugins = V::Undef;
    let v_schemaPlugins: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schemaPlugins) };
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("Next"), &V::Null)?);
    let mut v_Next = crate::rt::Lv::of((member_lit(&v_arg_0, "Next")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[v_arg_0.clone(), arr(vec![crate::lit!("Next")])], "")?));
    let mut v_r_4 = crate::rt::Lv::of(p_SchemaResourceProvider_useSchemaResource(&[], &[])?);
    let mut v_check_5 = crate::rt::Lv::of(destructure(&*v_r_4, &crate::lit!("resource"), &V::Null)?);
    let mut v_resource = crate::rt::Lv::of((member_lit(&*v_r_4, "resource")?));
    let mut v_changedProps = crate::rt::Lv::of((p_useMemoWithObject_useMemoWithObject(&[], &[crate::rt::with_typed(proc_value(p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87_lambda_255, vec![v_schemaPlugins.clone(), v_resource.clone(), v_props.clone()], ""), 2876370679, t_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87_lambda_255 as usize), merge_list(&[obj_lit(vec![("resource", v_resource.clone())]), v_props.clone()])?])?));
    return Ok((adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_list(&[v_changedProps.clone()])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of isInvalid_searchRecursive (&V, bool) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_isInvalid_searchRecursive(bound: &[V], a_0: &V, a_1: bool) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_isInvalid_searchRecursive(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), V::Bool(a_1)];
    let args: &[V] = &ao_typed_args;
    let v_immutable = args.get(0).unwrap_or(&V::Undef);
    let v_count_ = args.get(1).unwrap_or(&V::Undef);
    let mut v_found = crate::rt::Lv::undef();
    let mut v_further = crate::rt::Lv::undef();
    let mut v_value = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_children = crate::rt::Lv::undef();
    let mut v_port_4 = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_called_7 = crate::rt::Lv::undef();
    if !(truthy(v_immutable)) {
        return Ok(n(0.0_f64));
    } else {
        crate::rt::put_v(&mut *v_found, n(0.0_f64));
        crate::rt::put_v(&mut *v_further, arr(vec![(*v_immutable).clone()]));
        while (true) {
            if !(truthy(&length_of(&*v_further))) {
            } else {
                crate::rt::put_v(&mut *v_value, (method_call(&*v_further, &crate::lit!("pop"), &[], false, false, "further.pop")?));
                if !(truthy(&*v_value)) {
                    continue;
                } else {
                    if (strict_eq(&(adapters::im_get_slot(&*v_value, crate::slot!("valid"), &crate::lit!("valid"), "value.get")?), &V::Bool(false))) {
                        *v_found = increment(&to_numeric(&*v_found)?)?;
                        if !(truthy(v_count_)) {
                        } else {
                            crate::rt::put_v(&mut *v_port_3, adapters::im_get_slot(&*v_value, crate::slot!("children"), &crate::lit!("children"), "value.get")?);
                            crate::rt::put_v(&mut *v_children, v_port_3.clone());
                            crate::rt::put_v(&mut *v_port_4, adapters::is_map_of(&*v_children)?);
                            crate::rt::put_v(&mut *v_t_6, v_port_4.clone());
                            if !(truthy(&*v_t_6)) {
                                crate::rt::put_v(&mut *v_port_5, adapters::is_list_of(&*v_children)?);
                                crate::rt::put_v(&mut *v_t_6, v_port_5.clone());
                            }
                            if (truthy(&*v_t_6)) {
                                crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.values", &[v_children.clone()], "children.values")?);
                                crate::rt::put_v(&mut *v_port_9, adapters::port("js.Array.from", &[v_port_8.clone()], "Array.from")?);
                                crate::rt::put_v(&mut *v_called_7, method_call(&*v_further, &crate::lit!("concat"), &[v_port_9.clone()], false, false, "further.concat")?);
                                crate::rt::put_v(&mut *v_further, v_called_7.clone());
                            }
                            continue;
                        }
                    } else {
                        crate::rt::put_v(&mut *v_port_3, adapters::im_get_slot(&*v_value, crate::slot!("children"), &crate::lit!("children"), "value.get")?);
                        crate::rt::put_v(&mut *v_children, v_port_3.clone());
                        crate::rt::put_v(&mut *v_port_4, adapters::is_map_of(&*v_children)?);
                        crate::rt::put_v(&mut *v_t_6, v_port_4.clone());
                        if !(truthy(&*v_t_6)) {
                            crate::rt::put_v(&mut *v_port_5, adapters::is_list_of(&*v_children)?);
                            crate::rt::put_v(&mut *v_t_6, v_port_5.clone());
                        }
                        if (truthy(&*v_t_6)) {
                            crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.values", &[v_children.clone()], "children.values")?);
                            crate::rt::put_v(&mut *v_port_9, adapters::port("js.Array.from", &[v_port_8.clone()], "Array.from")?);
                            crate::rt::put_v(&mut *v_called_7, method_call(&*v_further, &crate::lit!("concat"), &[v_port_9.clone()], false, false, "further.concat")?);
                            crate::rt::put_v(&mut *v_further, v_called_7.clone());
                        }
                        continue;
                    }
                }
            }
            break;
        }
        return Ok(v_found.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// searchRecursive (packages/react/src/isInvalid/isInvalid.ts)
/// @origin @ui-schema/react@0.0.0/isInvalid/isInvalid.ts:4#searchRecursive
pub fn p_isInvalid_searchRecursive(bound: &[V], args: &[V]) -> R {
    let v_immutable = args.get(0).unwrap_or(&V::Undef);
    let v_count_ = args.get(1).unwrap_or(&V::Undef);
    let mut v_found = crate::rt::Lv::undef();
    let mut v_further = crate::rt::Lv::undef();
    let mut v_value = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_children = crate::rt::Lv::undef();
    let mut v_port_4 = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_called_7 = crate::rt::Lv::undef();
    if !(truthy(v_immutable)) {
        return Ok(n(0.0_f64));
    } else {
        crate::rt::put_v(&mut *v_found, n(0.0_f64));
        crate::rt::put_v(&mut *v_further, arr(vec![(*v_immutable).clone()]));
        while (true) {
            if !(truthy(&length_of(&*v_further))) {
            } else {
                crate::rt::put_v(&mut *v_value, (method_call(&*v_further, &crate::lit!("pop"), &[], false, false, "further.pop")?));
                if !(truthy(&*v_value)) {
                    continue;
                } else {
                    if (strict_eq(&(adapters::im_get_slot(&*v_value, crate::slot!("valid"), &crate::lit!("valid"), "value.get")?), &V::Bool(false))) {
                        *v_found = increment(&to_numeric(&*v_found)?)?;
                        if !(truthy(v_count_)) {
                        } else {
                            crate::rt::put_v(&mut *v_port_3, adapters::im_get_slot(&*v_value, crate::slot!("children"), &crate::lit!("children"), "value.get")?);
                            crate::rt::put_v(&mut *v_children, v_port_3.clone());
                            crate::rt::put_v(&mut *v_port_4, adapters::is_map_of(&*v_children)?);
                            crate::rt::put_v(&mut *v_t_6, v_port_4.clone());
                            if !(truthy(&*v_t_6)) {
                                crate::rt::put_v(&mut *v_port_5, adapters::is_list_of(&*v_children)?);
                                crate::rt::put_v(&mut *v_t_6, v_port_5.clone());
                            }
                            if (truthy(&*v_t_6)) {
                                crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.values", &[v_children.clone()], "children.values")?);
                                crate::rt::put_v(&mut *v_port_9, adapters::port("js.Array.from", &[v_port_8.clone()], "Array.from")?);
                                crate::rt::put_v(&mut *v_called_7, method_call(&*v_further, &crate::lit!("concat"), &[v_port_9.clone()], false, false, "further.concat")?);
                                crate::rt::put_v(&mut *v_further, v_called_7.clone());
                            }
                            continue;
                        }
                    } else {
                        crate::rt::put_v(&mut *v_port_3, adapters::im_get_slot(&*v_value, crate::slot!("children"), &crate::lit!("children"), "value.get")?);
                        crate::rt::put_v(&mut *v_children, v_port_3.clone());
                        crate::rt::put_v(&mut *v_port_4, adapters::is_map_of(&*v_children)?);
                        crate::rt::put_v(&mut *v_t_6, v_port_4.clone());
                        if !(truthy(&*v_t_6)) {
                            crate::rt::put_v(&mut *v_port_5, adapters::is_list_of(&*v_children)?);
                            crate::rt::put_v(&mut *v_t_6, v_port_5.clone());
                        }
                        if (truthy(&*v_t_6)) {
                            crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.values", &[v_children.clone()], "children.values")?);
                            crate::rt::put_v(&mut *v_port_9, adapters::port("js.Array.from", &[v_port_8.clone()], "Array.from")?);
                            crate::rt::put_v(&mut *v_called_7, method_call(&*v_further, &crate::lit!("concat"), &[v_port_9.clone()], false, false, "further.concat")?);
                            crate::rt::put_v(&mut *v_further, v_called_7.clone());
                        }
                        continue;
                    }
                }
            }
            break;
        }
        return Ok(v_found.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIMeta_UIMetaContextObj_value_lambda_221 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIMeta_UIMetaContextObj_value_lambda_221(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIMeta_UIMetaContextObj_value_lambda_221(bound, a_0)); }
    let v_text: &V = a_0;
    return Ok((*v_text).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIMeta_UIMetaContextObj_value_lambda_221 (packages/react/src/UIMeta/UIMeta.tsx)
/// @origin @ui-schema/react@0.0.0/UIMeta/UIMeta.tsx:41#UIMeta_UIMetaContextObj_value_lambda_221
pub fn p_UIMeta_UIMetaContextObj_value_lambda_221(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIMeta_UIMetaContextObj_value_lambda_221(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_text = args.get(0).unwrap_or(&V::Undef);
    return Ok((*v_text).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIMeta_UIMetaContextObj_value_lambda_222 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIMeta_UIMetaContextObj_value_lambda_222(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIMeta_UIMetaContextObj_value_lambda_222(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("WidgetOverride"), &V::Null)?);
    let mut v_WidgetOverride = crate::rt::Lv::of((member_lit(v_arg_0, "WidgetOverride")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("WidgetOverride")])], "")?));
    if (truthy(&*v_WidgetOverride)) {
        crate::rt::put_v(&mut *v_t_5, (adapters::port("framework.element", &[v_WidgetOverride.clone(), merge_list(&[v_props.clone()])?], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_5, V::Null);
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIMeta_UIMetaContextObj_value_lambda_222 (packages/react/src/UIMeta/UIMeta.tsx)
/// @origin @ui-schema/react@0.0.0/UIMeta/UIMeta.tsx:48#UIMeta_UIMetaContextObj_value_lambda_222
pub fn p_UIMeta_UIMetaContextObj_value_lambda_222(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIMeta_UIMetaContextObj_value_lambda_222(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("WidgetOverride"), &V::Null)?);
    let mut v_WidgetOverride = crate::rt::Lv::of((member_lit(v_arg_0, "WidgetOverride")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("WidgetOverride")])], "")?));
    if (truthy(&*v_WidgetOverride)) {
        crate::rt::put_v(&mut *v_t_5, (adapters::port("framework.element", &[v_WidgetOverride.clone(), merge_list(&[v_props.clone()])?], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_5, V::Null);
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of storeUpdater_createActionsReducer_lambda_48_lambda_228 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_storeUpdater_createActionsReducer_lambda_48_lambda_228(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_storeUpdater_createActionsReducer_lambda_48_lambda_228(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_oldStore: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_handlersMap = V::Undef;
    let v_handlersMap: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_handlersMap) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_scope_1) };
    let mut v_action = crate::rt::Lv::undef();
    let mut v_ret_3 = crate::rt::Lv::undef();
    let mut v_actionHandler = crate::rt::Lv::undef();
    let mut v_called_5 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_list_1 = crate::rt::Lv::of(member_lit(&v_scope_1, "actionsList")?);
    let mut v_nextStore = crate::rt::Lv::of(v_oldStore.clone());
    let mut v_i_2 = crate::rt::Lv::of(n(1.0_f64));
    while truthy(&compare("le", &*v_i_2, &count(&coalesce(&*v_list_1, &arr(vec![])))?)?) {
        crate::rt::put_v(&mut *v_action, at(&*v_list_1, &*v_i_2)?);
        crate::rt::put_v(&mut *v_ret_3, V::Null);
        if (true) {
            crate::rt::put_v(&mut *v_actionHandler, member(&v_handlersMap, &member_lit(&*v_action, "type")?)?);
            if (truthy(&*v_actionHandler)) {
                *v_nextStore = (call_text(&*v_actionHandler, &[v_nextStore.clone(), v_action.clone()], "actionHandler")?);
                if (truthy(&member_lit(&*v_action, "effect")?)) {
                    crate::rt::put_v(&mut *v_called_5, method_call(&*v_action, &crate::lit!("effect"), &[(p_storeUpdater_getScopedData(&[], &[v_nextStore.clone(), arr(vec![crate::lit!("value"), crate::lit!("internal"), crate::lit!("valid"), crate::lit!("meta")]), member_lit(&*v_action, "storeKeys")?])?), v_nextStore.clone()], false, false, "action.effect")?);
                }
            } else {
                crate::rt::put_v(&mut *v_port_7, adapters::port("js.console.log", &[add(&crate::lit!("store updater for type not found: "), &(if truthy(&has_property(&*v_action, &crate::lit!("type"))?) { member_lit(&*v_action, "type")? } else { crate::lit!("missing type") }))?, v_action.clone()], "console.log")?);
            }
            crate::rt::put_v(&mut *v_ret_3, v_nextStore.clone());
        }
        crate::rt::put_v(&mut *v_nextStore, v_ret_3.clone());
        *v_i_2 = add(&*v_i_2, &n(1.0_f64))?;
    }
    return Ok(v_nextStore.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// storeUpdater_createActionsReducer_lambda_48_lambda_228 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:285#storeUpdater_createActionsReducer_lambda_48_lambda_228
pub fn p_storeUpdater_createActionsReducer_lambda_48_lambda_228(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_oldStore: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_handlersMap = V::Undef;
    let v_handlersMap: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_handlersMap) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_scope_1) };
    let mut v_action = crate::rt::Lv::undef();
    let mut v_ret_3 = crate::rt::Lv::undef();
    let mut v_actionHandler = crate::rt::Lv::undef();
    let mut v_called_5 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_list_1 = crate::rt::Lv::of(member_lit(&v_scope_1, "actionsList")?);
    let mut v_nextStore = crate::rt::Lv::of(v_oldStore.clone());
    let mut v_i_2 = crate::rt::Lv::of(n(1.0_f64));
    while truthy(&compare("le", &*v_i_2, &count(&coalesce(&*v_list_1, &arr(vec![])))?)?) {
        crate::rt::put_v(&mut *v_action, at(&*v_list_1, &*v_i_2)?);
        crate::rt::put_v(&mut *v_ret_3, V::Null);
        if (true) {
            crate::rt::put_v(&mut *v_actionHandler, member(&v_handlersMap, &member_lit(&*v_action, "type")?)?);
            if (truthy(&*v_actionHandler)) {
                *v_nextStore = (call_text(&*v_actionHandler, &[v_nextStore.clone(), v_action.clone()], "actionHandler")?);
                if (truthy(&member_lit(&*v_action, "effect")?)) {
                    crate::rt::put_v(&mut *v_called_5, method_call(&*v_action, &crate::lit!("effect"), &[(p_storeUpdater_getScopedData(&[], &[v_nextStore.clone(), arr(vec![crate::lit!("value"), crate::lit!("internal"), crate::lit!("valid"), crate::lit!("meta")]), member_lit(&*v_action, "storeKeys")?])?), v_nextStore.clone()], false, false, "action.effect")?);
                }
            } else {
                crate::rt::put_v(&mut *v_port_7, adapters::port("js.console.log", &[add(&crate::lit!("store updater for type not found: "), &(if truthy(&has_property(&*v_action, &crate::lit!("type"))?) { member_lit(&*v_action, "type")? } else { crate::lit!("missing type") }))?, v_action.clone()], "console.log")?);
            }
            crate::rt::put_v(&mut *v_ret_3, v_nextStore.clone());
        }
        crate::rt::put_v(&mut *v_nextStore, v_ret_3.clone());
        *v_i_2 = add(&*v_i_2, &n(1.0_f64))?;
    }
    return Ok(v_nextStore.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of storeUpdater_storeActionHandlersMap_value_lambda_229 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_storeUpdater_storeActionHandlersMap_value_lambda_229(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_storeUpdater_storeActionHandlersMap_value_lambda_229(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), a_1.clone()];
    let args: &[V] = &ao_typed_args;
    let mut v_store = arg(args, 0);
    let v_action = args.get(1).unwrap_or(&V::Undef);
    let mut v_was_2 = crate::rt::Lv::undef();
    let mut v_port_4 = crate::rt::Lv::undef();
    let mut v_schema = crate::rt::Lv::undef();
    let mut v_opt_6 = crate::rt::Lv::undef();
    let mut v_items = crate::rt::Lv::undef();
    let mut v_opt_8 = crate::rt::Lv::undef();
    let mut v_type = crate::rt::Lv::undef();
    let mut v_opt_10 = crate::rt::Lv::undef();
    let mut v_itemDefault = crate::rt::Lv::undef();
    let mut v_was_11 = crate::rt::Lv::undef();
    let mut v_t_26 = crate::rt::Lv::undef();
    let mut v_t_25 = crate::rt::Lv::undef();
    let mut v_t_17 = crate::rt::Lv::undef();
    let mut v_t_24 = crate::rt::Lv::undef();
    let mut v_t_23 = crate::rt::Lv::undef();
    let mut v_t_22 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_data = crate::rt::Lv::of((p_storeUpdater_getScopedData(&[], &[v_store.clone(), arr(vec![crate::lit!("value")]), member_lit(v_action, "storeKeys")?])?));
    if truthy(&has_property(v_action, &crate::lit!("itemValue"))?) {
        crate::rt::put_v(&mut *v_was_2, member_lit(&*v_data, "value")?);
        if !(truthy(&*v_was_2)) {
            crate::rt::put_v(&mut *v_was_2, (adapters::port("immutable.List", &[], "List")?));
            let _ = put(&*v_data, &crate::lit!("value"), v_was_2.clone()).map(|_| V::Null)?;
        }
        crate::rt::put_v(&mut *v_port_4, adapters::lib_method("immutable.push", &[member_lit(&*v_data, "value")?, member_lit(v_action, "itemValue")?], "data.value.push")?);
        let _ = put(&*v_data, &crate::lit!("value"), v_port_4.clone()).map(|_| V::Null)?;
    } else {
        crate::rt::put_v(&mut *v_schema, member_lit(v_action, "schema")?);
        if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_6, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_6, (adapters::im_get_slot(&*v_schema, crate::slot!("items"), &crate::lit!("items"), "schema?.get")?));
        }
        crate::rt::put_v(&mut *v_items, v_opt_6.clone());
        if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_8, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_8, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("type")])], "schema?.getIn")?));
        }
        crate::rt::put_v(&mut *v_type, v_opt_8.clone());
        if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_10, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_10, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("default")])], "schema?.getIn")?));
        }
        crate::rt::put_v(&mut *v_itemDefault, v_opt_10.clone());
        crate::rt::put_v(&mut *v_was_11, member_lit(&*v_data, "value")?);
        if !(truthy(&*v_was_11)) {
            crate::rt::put_v(&mut *v_was_11, (adapters::port("immutable.List", &[], "List")?));
            let _ = put(&*v_data, &crate::lit!("value"), v_was_11.clone()).map(|_| V::Null)?;
        }
        if truthy(&not(&is_undefined(&*v_itemDefault))) {
            crate::rt::put_v(&mut *v_t_26, v_itemDefault.clone());
        } else {
            if (truthy(&(p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("object")])?))) {
                crate::rt::put_v(&mut *v_t_25, (adapters::port("immutable.OrderedMap", &[], "OrderedMap")?));
            } else {
                crate::rt::put_v(&mut *v_t_17, (adapters::is_list_of(&*v_items)?));
                if !(truthy(&*v_t_17)) {
                    crate::rt::put_v(&mut *v_t_17, (p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("array")])?));
                }
                if (truthy(&*v_t_17)) {
                    crate::rt::put_v(&mut *v_t_24, (adapters::port("immutable.List", &[], "List")?));
                } else {
                    if (truthy(&(p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("string")])?))) {
                        crate::rt::put_v(&mut *v_t_23, crate::lit!(""));
                    } else {
                        if (truthy(&(p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("number")])?))) {
                            crate::rt::put_v(&mut *v_t_22, crate::lit!(""));
                        } else {
                            crate::rt::put_v(&mut *v_t_22, (if (truthy(&(p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("boolean")])?))) { V::Bool(false) } else { V::Null }));
                        }
                        crate::rt::put_v(&mut *v_t_23, v_t_22.clone());
                    }
                    crate::rt::put_v(&mut *v_t_24, v_t_23.clone());
                }
                crate::rt::put_v(&mut *v_t_25, v_t_24.clone());
            }
            crate::rt::put_v(&mut *v_t_26, v_t_25.clone());
        }
        crate::rt::put_v(&mut *v_port_27, adapters::lib_method("immutable.push", &[member_lit(&*v_data, "value")?, v_t_26.clone()], "data.value.push")?);
        let _ = put(&*v_data, &crate::lit!("value"), v_port_27.clone()).map(|_| V::Null)?;
    }
    v_store = (p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, member_lit(&*v_data, "value")?, crate::lit!("set")])?);
    v_store = (p_scopeUpdaterInternals_scopeUpdaterInternals2(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, crate::lit!("set"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325, vec![v_data.clone()], "")])?);
    return Ok(v_store.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// storeUpdater_storeActionHandlersMap_value_lambda_229 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:80#storeUpdater_storeActionHandlersMap_value_lambda_229
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_229(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let v_action = args.get(1).unwrap_or(&V::Undef);
    let mut v_was_2 = crate::rt::Lv::undef();
    let mut v_port_4 = crate::rt::Lv::undef();
    let mut v_schema = crate::rt::Lv::undef();
    let mut v_opt_6 = crate::rt::Lv::undef();
    let mut v_items = crate::rt::Lv::undef();
    let mut v_opt_8 = crate::rt::Lv::undef();
    let mut v_type = crate::rt::Lv::undef();
    let mut v_opt_10 = crate::rt::Lv::undef();
    let mut v_itemDefault = crate::rt::Lv::undef();
    let mut v_was_11 = crate::rt::Lv::undef();
    let mut v_t_26 = crate::rt::Lv::undef();
    let mut v_t_25 = crate::rt::Lv::undef();
    let mut v_t_17 = crate::rt::Lv::undef();
    let mut v_t_24 = crate::rt::Lv::undef();
    let mut v_t_23 = crate::rt::Lv::undef();
    let mut v_t_22 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_data = crate::rt::Lv::of((p_storeUpdater_getScopedData(&[], &[v_store.clone(), arr(vec![crate::lit!("value")]), member_lit(v_action, "storeKeys")?])?));
    if truthy(&has_property(v_action, &crate::lit!("itemValue"))?) {
        crate::rt::put_v(&mut *v_was_2, member_lit(&*v_data, "value")?);
        if !(truthy(&*v_was_2)) {
            crate::rt::put_v(&mut *v_was_2, (adapters::port("immutable.List", &[], "List")?));
            let _ = put(&*v_data, &crate::lit!("value"), v_was_2.clone()).map(|_| V::Null)?;
        }
        crate::rt::put_v(&mut *v_port_4, adapters::lib_method("immutable.push", &[member_lit(&*v_data, "value")?, member_lit(v_action, "itemValue")?], "data.value.push")?);
        let _ = put(&*v_data, &crate::lit!("value"), v_port_4.clone()).map(|_| V::Null)?;
    } else {
        crate::rt::put_v(&mut *v_schema, member_lit(v_action, "schema")?);
        if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_6, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_6, (adapters::im_get_slot(&*v_schema, crate::slot!("items"), &crate::lit!("items"), "schema?.get")?));
        }
        crate::rt::put_v(&mut *v_items, v_opt_6.clone());
        if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_8, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_8, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("type")])], "schema?.getIn")?));
        }
        crate::rt::put_v(&mut *v_type, v_opt_8.clone());
        if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_10, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_10, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("default")])], "schema?.getIn")?));
        }
        crate::rt::put_v(&mut *v_itemDefault, v_opt_10.clone());
        crate::rt::put_v(&mut *v_was_11, member_lit(&*v_data, "value")?);
        if !(truthy(&*v_was_11)) {
            crate::rt::put_v(&mut *v_was_11, (adapters::port("immutable.List", &[], "List")?));
            let _ = put(&*v_data, &crate::lit!("value"), v_was_11.clone()).map(|_| V::Null)?;
        }
        if truthy(&not(&is_undefined(&*v_itemDefault))) {
            crate::rt::put_v(&mut *v_t_26, v_itemDefault.clone());
        } else {
            if (truthy(&(p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("object")])?))) {
                crate::rt::put_v(&mut *v_t_25, (adapters::port("immutable.OrderedMap", &[], "OrderedMap")?));
            } else {
                crate::rt::put_v(&mut *v_t_17, (adapters::is_list_of(&*v_items)?));
                if !(truthy(&*v_t_17)) {
                    crate::rt::put_v(&mut *v_t_17, (p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("array")])?));
                }
                if (truthy(&*v_t_17)) {
                    crate::rt::put_v(&mut *v_t_24, (adapters::port("immutable.List", &[], "List")?));
                } else {
                    if (truthy(&(p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("string")])?))) {
                        crate::rt::put_v(&mut *v_t_23, crate::lit!(""));
                    } else {
                        if (truthy(&(p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("number")])?))) {
                            crate::rt::put_v(&mut *v_t_22, crate::lit!(""));
                        } else {
                            crate::rt::put_v(&mut *v_t_22, (if (truthy(&(p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("boolean")])?))) { V::Bool(false) } else { V::Null }));
                        }
                        crate::rt::put_v(&mut *v_t_23, v_t_22.clone());
                    }
                    crate::rt::put_v(&mut *v_t_24, v_t_23.clone());
                }
                crate::rt::put_v(&mut *v_t_25, v_t_24.clone());
            }
            crate::rt::put_v(&mut *v_t_26, v_t_25.clone());
        }
        crate::rt::put_v(&mut *v_port_27, adapters::lib_method("immutable.push", &[member_lit(&*v_data, "value")?, v_t_26.clone()], "data.value.push")?);
        let _ = put(&*v_data, &crate::lit!("value"), v_port_27.clone()).map(|_| V::Null)?;
    }
    v_store = (p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, member_lit(&*v_data, "value")?, crate::lit!("set")])?);
    v_store = (p_scopeUpdaterInternals_scopeUpdaterInternals2(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, crate::lit!("set"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325, vec![v_data.clone()], "")])?);
    return Ok(v_store.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of storeUpdater_storeActionHandlersMap_value_lambda_230 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_storeUpdater_storeActionHandlersMap_value_lambda_230(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_storeUpdater_storeActionHandlersMap_value_lambda_230(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), a_1.clone()];
    let args: &[V] = &ao_typed_args;
    let mut v_store = arg(args, 0);
    let v_action = args.get(1).unwrap_or(&V::Undef);
    let mut v_data = crate::rt::Lv::of((p_storeUpdater_getScopedData(&[], &[v_store.clone(), arr(vec![crate::lit!("value")]), member_lit(v_action, "storeKeys")?])?));
    let mut v_was_2 = crate::rt::Lv::of(member_lit(&*v_data, "value")?);
    if !(truthy(&*v_was_2)) {
        crate::rt::put_v(&mut *v_was_2, (adapters::port("immutable.List", &[], "List")?));
        let _ = put(&*v_data, &crate::lit!("value"), v_was_2.clone()).map(|_| V::Null)?;
    }
    let mut v_port_4 = crate::rt::Lv::of(adapters::lib_method("immutable.splice", &[member_lit(&*v_data, "value")?, member_lit(v_action, "index")?, n(1.0_f64)], "data.value.splice")?);
    let _ = put(&*v_data, &crate::lit!("value"), v_port_4.clone()).map(|_| V::Null)?;
    v_store = (p_scopeUpdaterInternals_scopeUpdaterInternals2(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, crate::lit!("delete"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326, vec![(*v_action).clone()], "")])?);
    if (truthy(&(p_storeUpdater_shouldDelete(&[], &[member_lit(&*v_data, "value")?, (*v_action).clone()])?))) {
        v_store = (p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, member_lit(&*v_data, "value")?, crate::lit!("delete")])?);
        return Ok(v_store.clone());
    } else {
        v_store = (p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, member_lit(&*v_data, "value")?, crate::lit!("set")])?);
        return Ok(v_store.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// storeUpdater_storeActionHandlersMap_value_lambda_230 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:132#storeUpdater_storeActionHandlersMap_value_lambda_230
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_230(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let v_action = args.get(1).unwrap_or(&V::Undef);
    let mut v_data = crate::rt::Lv::of((p_storeUpdater_getScopedData(&[], &[v_store.clone(), arr(vec![crate::lit!("value")]), member_lit(v_action, "storeKeys")?])?));
    let mut v_was_2 = crate::rt::Lv::of(member_lit(&*v_data, "value")?);
    if !(truthy(&*v_was_2)) {
        crate::rt::put_v(&mut *v_was_2, (adapters::port("immutable.List", &[], "List")?));
        let _ = put(&*v_data, &crate::lit!("value"), v_was_2.clone()).map(|_| V::Null)?;
    }
    let mut v_port_4 = crate::rt::Lv::of(adapters::lib_method("immutable.splice", &[member_lit(&*v_data, "value")?, member_lit(v_action, "index")?, n(1.0_f64)], "data.value.splice")?);
    let _ = put(&*v_data, &crate::lit!("value"), v_port_4.clone()).map(|_| V::Null)?;
    v_store = (p_scopeUpdaterInternals_scopeUpdaterInternals2(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, crate::lit!("delete"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326, vec![(*v_action).clone()], "")])?);
    if (truthy(&(p_storeUpdater_shouldDelete(&[], &[member_lit(&*v_data, "value")?, (*v_action).clone()])?))) {
        v_store = (p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, member_lit(&*v_data, "value")?, crate::lit!("delete")])?);
        return Ok(v_store.clone());
    } else {
        v_store = (p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, member_lit(&*v_data, "value")?, crate::lit!("set")])?);
        return Ok(v_store.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of storeUpdater_storeActionHandlersMap_value_lambda_231 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_storeUpdater_storeActionHandlersMap_value_lambda_231(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_storeUpdater_storeActionHandlersMap_value_lambda_231(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), a_1.clone()];
    let args: &[V] = &ao_typed_args;
    let mut v_store = arg(args, 0);
    let v_action = args.get(1).unwrap_or(&V::Undef);
    let mut v_data = crate::rt::Lv::of((p_storeUpdater_getScopedData(&[], &[v_store.clone(), arr(vec![crate::lit!("value")]), member_lit(v_action, "storeKeys")?])?));
    let mut v_was_2 = crate::rt::Lv::of(member_lit(&*v_data, "value")?);
    if !(truthy(&*v_was_2)) {
        crate::rt::put_v(&mut *v_was_2, (adapters::port("immutable.List", &[], "List")?));
        let _ = put(&*v_data, &crate::lit!("value"), v_was_2.clone()).map(|_| V::Null)?;
    }
    let mut v_r_4 = crate::rt::Lv::of(p_moveItem_moveItem(&[], &[member_lit(&*v_data, "value")?, member_lit(v_action, "fromIndex")?, member_lit(v_action, "toIndex")?])?);
    let _ = put(&*v_data, &crate::lit!("value"), v_r_4.clone()).map(|_| V::Null)?;
    v_store = (p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, member_lit(&*v_data, "value")?, crate::lit!("set")])?);
    v_store = (p_scopeUpdaterInternals_scopeUpdaterInternals2(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, crate::lit!("set"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327, vec![(*v_action).clone()], "")])?);
    return Ok(v_store.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// storeUpdater_storeActionHandlersMap_value_lambda_231 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:154#storeUpdater_storeActionHandlersMap_value_lambda_231
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_231(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let v_action = args.get(1).unwrap_or(&V::Undef);
    let mut v_data = crate::rt::Lv::of((p_storeUpdater_getScopedData(&[], &[v_store.clone(), arr(vec![crate::lit!("value")]), member_lit(v_action, "storeKeys")?])?));
    let mut v_was_2 = crate::rt::Lv::of(member_lit(&*v_data, "value")?);
    if !(truthy(&*v_was_2)) {
        crate::rt::put_v(&mut *v_was_2, (adapters::port("immutable.List", &[], "List")?));
        let _ = put(&*v_data, &crate::lit!("value"), v_was_2.clone()).map(|_| V::Null)?;
    }
    let mut v_r_4 = crate::rt::Lv::of(p_moveItem_moveItem(&[], &[member_lit(&*v_data, "value")?, member_lit(v_action, "fromIndex")?, member_lit(v_action, "toIndex")?])?);
    let _ = put(&*v_data, &crate::lit!("value"), v_r_4.clone()).map(|_| V::Null)?;
    v_store = (p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, member_lit(&*v_data, "value")?, crate::lit!("set")])?);
    v_store = (p_scopeUpdaterInternals_scopeUpdaterInternals2(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, crate::lit!("set"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327, vec![(*v_action).clone()], "")])?);
    return Ok(v_store.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of storeUpdater_storeActionHandlersMap_value_lambda_232 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_storeUpdater_storeActionHandlersMap_value_lambda_232(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_storeUpdater_storeActionHandlersMap_value_lambda_232(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), a_1.clone()];
    let args: &[V] = &ao_typed_args;
    let mut v_store = arg(args, 0);
    let v_action = args.get(1).unwrap_or(&V::Undef);
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_opt_7 = crate::rt::Lv::undef();
    if ((strict_eq(&member_lit(v_action, "scopes")?, &V::Null)) || matches!(member_lit(v_action, "scopes")?, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (adapters::lib_method("immutable.includes", &[member_lit(v_action, "scopes")?, crate::lit!("value")], "action.scopes?.includes")?));
    }
    let mut v_t_4 = crate::rt::Lv::of(v_opt_2.clone());
    if (truthy(&*v_t_4)) {
        crate::rt::put_v(&mut *v_t_4, (p_storeUpdater_shouldDelete(&[], &[member_lit(&member_lit(v_action, "data")?, "value")?, (*v_action).clone()])?));
    }
    if (truthy(&*v_t_4)) {
        v_store = (p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, V::Undef, crate::lit!("delete")])?);
        if ((strict_eq(&member_lit(v_action, "scopes")?, &V::Null)) || matches!(member_lit(v_action, "scopes")?, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_7, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_7, (adapters::lib_method("immutable.filter", &[member_lit(v_action, "scopes")?, crate::rt::with_typed(proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_232_lambda_328, vec![], ""), 2209869151, t_storeUpdater_storeActionHandlersMap_value_lambda_232_lambda_328 as usize)], "action.scopes?.filter")?));
        }
        return Ok((p_storeUpdater_updateScopedData(&[], &[v_store.clone(), v_opt_7.clone(), member_lit(v_action, "storeKeys")?, member_lit(v_action, "data")?, crate::lit!("set")])?));
    } else {
        return Ok((p_storeUpdater_updateScopedData(&[], &[v_store.clone(), member_lit(v_action, "scopes")?, member_lit(v_action, "storeKeys")?, member_lit(v_action, "data")?, crate::lit!("set")])?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// storeUpdater_storeActionHandlersMap_value_lambda_232 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:186#storeUpdater_storeActionHandlersMap_value_lambda_232
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_232(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let v_action = args.get(1).unwrap_or(&V::Undef);
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_opt_7 = crate::rt::Lv::undef();
    if ((strict_eq(&member_lit(v_action, "scopes")?, &V::Null)) || matches!(member_lit(v_action, "scopes")?, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (adapters::lib_method("immutable.includes", &[member_lit(v_action, "scopes")?, crate::lit!("value")], "action.scopes?.includes")?));
    }
    let mut v_t_4 = crate::rt::Lv::of(v_opt_2.clone());
    if (truthy(&*v_t_4)) {
        crate::rt::put_v(&mut *v_t_4, (p_storeUpdater_shouldDelete(&[], &[member_lit(&member_lit(v_action, "data")?, "value")?, (*v_action).clone()])?));
    }
    if (truthy(&*v_t_4)) {
        v_store = (p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, V::Undef, crate::lit!("delete")])?);
        if ((strict_eq(&member_lit(v_action, "scopes")?, &V::Null)) || matches!(member_lit(v_action, "scopes")?, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_7, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_7, (adapters::lib_method("immutable.filter", &[member_lit(v_action, "scopes")?, crate::rt::with_typed(proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_232_lambda_328, vec![], ""), 2209869151, t_storeUpdater_storeActionHandlersMap_value_lambda_232_lambda_328 as usize)], "action.scopes?.filter")?));
        }
        return Ok((p_storeUpdater_updateScopedData(&[], &[v_store.clone(), v_opt_7.clone(), member_lit(v_action, "storeKeys")?, member_lit(v_action, "data")?, crate::lit!("set")])?));
    } else {
        return Ok((p_storeUpdater_updateScopedData(&[], &[v_store.clone(), member_lit(v_action, "scopes")?, member_lit(v_action, "storeKeys")?, member_lit(v_action, "data")?, crate::lit!("set")])?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of storeUpdater_storeActionHandlersMap_value_lambda_233 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_storeUpdater_storeActionHandlersMap_value_lambda_233(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_storeUpdater_storeActionHandlersMap_value_lambda_233(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), a_1.clone()];
    let args: &[V] = &ao_typed_args;
    let mut v_store = arg(args, 0);
    let v_action = args.get(1).unwrap_or(&V::Undef);
    let mut v_opt_4 = crate::rt::Lv::undef();
    let mut v_opt_9 = crate::rt::Lv::undef();
    let mut v_data = crate::rt::Lv::of((method_call(v_action, &crate::lit!("updater"), &[(p_storeUpdater_getScopedData(&[], &[v_store.clone(), member_lit(v_action, "scopes")?, member_lit(v_action, "storeKeys")?])?)], false, false, "action.updater")?));
    if ((strict_eq(&member_lit(v_action, "scopes")?, &V::Null)) || matches!(member_lit(v_action, "scopes")?, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_4, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_4, (adapters::lib_method("immutable.includes", &[member_lit(v_action, "scopes")?, crate::lit!("value")], "action.scopes?.includes")?));
    }
    let mut v_t_6 = crate::rt::Lv::of(v_opt_4.clone());
    if (truthy(&*v_t_6)) {
        crate::rt::put_v(&mut *v_t_6, (p_storeUpdater_shouldDelete(&[], &[member_lit(&*v_data, "value")?, (*v_action).clone()])?));
    }
    if (truthy(&*v_t_6)) {
        v_store = (p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, V::Undef, crate::lit!("delete")])?);
        if ((strict_eq(&member_lit(v_action, "scopes")?, &V::Null)) || matches!(member_lit(v_action, "scopes")?, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_9, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_9, (adapters::lib_method("immutable.filter", &[member_lit(v_action, "scopes")?, crate::rt::with_typed(proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_233_lambda_329, vec![], ""), 2209869151, t_storeUpdater_storeActionHandlersMap_value_lambda_233_lambda_329 as usize)], "action.scopes?.filter")?));
        }
        return Ok((p_storeUpdater_updateScopedData(&[], &[v_store.clone(), v_opt_9.clone(), member_lit(v_action, "storeKeys")?, v_data.clone(), crate::lit!("set")])?));
    } else {
        return Ok((p_storeUpdater_updateScopedData(&[], &[v_store.clone(), member_lit(v_action, "scopes")?, member_lit(v_action, "storeKeys")?, v_data.clone(), crate::lit!("set")])?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// storeUpdater_storeActionHandlersMap_value_lambda_233 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:210#storeUpdater_storeActionHandlersMap_value_lambda_233
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_233(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let v_action = args.get(1).unwrap_or(&V::Undef);
    let mut v_opt_4 = crate::rt::Lv::undef();
    let mut v_opt_9 = crate::rt::Lv::undef();
    let mut v_data = crate::rt::Lv::of((method_call(v_action, &crate::lit!("updater"), &[(p_storeUpdater_getScopedData(&[], &[v_store.clone(), member_lit(v_action, "scopes")?, member_lit(v_action, "storeKeys")?])?)], false, false, "action.updater")?));
    if ((strict_eq(&member_lit(v_action, "scopes")?, &V::Null)) || matches!(member_lit(v_action, "scopes")?, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_4, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_4, (adapters::lib_method("immutable.includes", &[member_lit(v_action, "scopes")?, crate::lit!("value")], "action.scopes?.includes")?));
    }
    let mut v_t_6 = crate::rt::Lv::of(v_opt_4.clone());
    if (truthy(&*v_t_6)) {
        crate::rt::put_v(&mut *v_t_6, (p_storeUpdater_shouldDelete(&[], &[member_lit(&*v_data, "value")?, (*v_action).clone()])?));
    }
    if (truthy(&*v_t_6)) {
        v_store = (p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, V::Undef, crate::lit!("delete")])?);
        if ((strict_eq(&member_lit(v_action, "scopes")?, &V::Null)) || matches!(member_lit(v_action, "scopes")?, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_9, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_9, (adapters::lib_method("immutable.filter", &[member_lit(v_action, "scopes")?, crate::rt::with_typed(proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_233_lambda_329, vec![], ""), 2209869151, t_storeUpdater_storeActionHandlersMap_value_lambda_233_lambda_329 as usize)], "action.scopes?.filter")?));
        }
        return Ok((p_storeUpdater_updateScopedData(&[], &[v_store.clone(), v_opt_9.clone(), member_lit(v_action, "storeKeys")?, v_data.clone(), crate::lit!("set")])?));
    } else {
        return Ok((p_storeUpdater_updateScopedData(&[], &[v_store.clone(), member_lit(v_action, "scopes")?, member_lit(v_action, "storeKeys")?, v_data.clone(), crate::lit!("set")])?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of storeUpdater_storeActionHandlersMap_value_lambda_234 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_storeUpdater_storeActionHandlersMap_value_lambda_234(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_storeUpdater_storeActionHandlersMap_value_lambda_234(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), a_1.clone()];
    let args: &[V] = &ao_typed_args;
    let mut v_store = arg(args, 0);
    let v_action = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_data = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_opt_7 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_opt_11 = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_t_17 = crate::rt::Lv::undef();
    let mut v_opt_16 = crate::rt::Lv::undef();
    if !(truthy(&member_lit(&member_lit(v_action, "storeKeys")?, "size")?)) {
        return Err((adapters::port("js.new.Error", &[crate::lit!("Can not delete root value.")], "")?));
    } else {
        crate::rt::put_v(&mut *v_port_2, adapters::lib_method("immutable.slice", &[member_lit(v_action, "storeKeys")?, n(0.0_f64), n(-1.0_f64)], "action.storeKeys.slice")?);
        crate::rt::put_v(&mut *v_data, (p_storeUpdater_getScopedData(&[], &[v_store.clone(), arr(vec![crate::lit!("value")]), v_port_2.clone()])?));
        if matches!(member_lit(&*v_data, "value")?, V::Undef) {
            return Ok(v_store.clone());
        } else {
            if !(truthy(&(adapters::is_map_of(&(member_lit(&*v_data, "value")?))?))) {
                return Err((adapters::port("js.new.Error", &[crate::lit!("Can only delete in object values.")], "")?));
            } else {
                crate::rt::put_v(&mut *v_t_8, not(&V::Bool(truthy(&member_lit(v_action, "scopes")?))));
                if truthy(&not(&*v_t_8)) {
                    if ((strict_eq(&member_lit(v_action, "scopes")?, &V::Null)) || matches!(member_lit(v_action, "scopes")?, V::Undef)) {
                        crate::rt::put_v(&mut *v_opt_7, V::Undef);
                    } else {
                        crate::rt::put_v(&mut *v_opt_7, (adapters::lib_method("immutable.includes", &[member_lit(v_action, "scopes")?, crate::lit!("value")], "action.scopes?.includes")?));
                    }
                    crate::rt::put_v(&mut *v_t_8, v_opt_7.clone());
                }
                if (truthy(&*v_t_8)) {
                    v_store = (p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, V::Undef, crate::lit!("delete")])?);
                }
                crate::rt::put_v(&mut *v_t_12, not(&V::Bool(truthy(&member_lit(v_action, "scopes")?))));
                if truthy(&not(&*v_t_12)) {
                    if ((strict_eq(&member_lit(v_action, "scopes")?, &V::Null)) || matches!(member_lit(v_action, "scopes")?, V::Undef)) {
                        crate::rt::put_v(&mut *v_opt_11, V::Undef);
                    } else {
                        crate::rt::put_v(&mut *v_opt_11, (adapters::lib_method("immutable.includes", &[member_lit(v_action, "scopes")?, crate::lit!("internal")], "action.scopes?.includes")?));
                    }
                    crate::rt::put_v(&mut *v_t_12, v_opt_11.clone());
                }
                if (truthy(&*v_t_12)) {
                    crate::rt::put_v(&mut *v_port_13, adapters::port("immutable.Map", &[], "Map")?);
                    v_store = (p_scopeUpdaterInternals_scopeUpdaterInternals(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, v_port_13.clone(), crate::lit!("delete")])?);
                }
                crate::rt::put_v(&mut *v_t_17, not(&V::Bool(truthy(&member_lit(v_action, "scopes")?))));
                if truthy(&not(&*v_t_17)) {
                    if ((strict_eq(&member_lit(v_action, "scopes")?, &V::Null)) || matches!(member_lit(v_action, "scopes")?, V::Undef)) {
                        crate::rt::put_v(&mut *v_opt_16, V::Undef);
                    } else {
                        crate::rt::put_v(&mut *v_opt_16, (adapters::lib_method("immutable.includes", &[member_lit(v_action, "scopes")?, crate::lit!("valid")], "action.scopes?.includes")?));
                    }
                    crate::rt::put_v(&mut *v_t_17, v_opt_16.clone());
                }
                if (truthy(&*v_t_17)) {
                    v_store = (p_scopeUpdaterValidity_scopeUpdaterValidity(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, V::Undef, crate::lit!("delete")])?);
                }
                return Ok(v_store.clone());
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// storeUpdater_storeActionHandlersMap_value_lambda_234 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:239#storeUpdater_storeActionHandlersMap_value_lambda_234
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_234(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let v_action = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_data = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_opt_7 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_opt_11 = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_t_17 = crate::rt::Lv::undef();
    let mut v_opt_16 = crate::rt::Lv::undef();
    if !(truthy(&member_lit(&member_lit(v_action, "storeKeys")?, "size")?)) {
        return Err((adapters::port("js.new.Error", &[crate::lit!("Can not delete root value.")], "")?));
    } else {
        crate::rt::put_v(&mut *v_port_2, adapters::lib_method("immutable.slice", &[member_lit(v_action, "storeKeys")?, n(0.0_f64), n(-1.0_f64)], "action.storeKeys.slice")?);
        crate::rt::put_v(&mut *v_data, (p_storeUpdater_getScopedData(&[], &[v_store.clone(), arr(vec![crate::lit!("value")]), v_port_2.clone()])?));
        if matches!(member_lit(&*v_data, "value")?, V::Undef) {
            return Ok(v_store.clone());
        } else {
            if !(truthy(&(adapters::is_map_of(&(member_lit(&*v_data, "value")?))?))) {
                return Err((adapters::port("js.new.Error", &[crate::lit!("Can only delete in object values.")], "")?));
            } else {
                crate::rt::put_v(&mut *v_t_8, not(&V::Bool(truthy(&member_lit(v_action, "scopes")?))));
                if truthy(&not(&*v_t_8)) {
                    if ((strict_eq(&member_lit(v_action, "scopes")?, &V::Null)) || matches!(member_lit(v_action, "scopes")?, V::Undef)) {
                        crate::rt::put_v(&mut *v_opt_7, V::Undef);
                    } else {
                        crate::rt::put_v(&mut *v_opt_7, (adapters::lib_method("immutable.includes", &[member_lit(v_action, "scopes")?, crate::lit!("value")], "action.scopes?.includes")?));
                    }
                    crate::rt::put_v(&mut *v_t_8, v_opt_7.clone());
                }
                if (truthy(&*v_t_8)) {
                    v_store = (p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, V::Undef, crate::lit!("delete")])?);
                }
                crate::rt::put_v(&mut *v_t_12, not(&V::Bool(truthy(&member_lit(v_action, "scopes")?))));
                if truthy(&not(&*v_t_12)) {
                    if ((strict_eq(&member_lit(v_action, "scopes")?, &V::Null)) || matches!(member_lit(v_action, "scopes")?, V::Undef)) {
                        crate::rt::put_v(&mut *v_opt_11, V::Undef);
                    } else {
                        crate::rt::put_v(&mut *v_opt_11, (adapters::lib_method("immutable.includes", &[member_lit(v_action, "scopes")?, crate::lit!("internal")], "action.scopes?.includes")?));
                    }
                    crate::rt::put_v(&mut *v_t_12, v_opt_11.clone());
                }
                if (truthy(&*v_t_12)) {
                    crate::rt::put_v(&mut *v_port_13, adapters::port("immutable.Map", &[], "Map")?);
                    v_store = (p_scopeUpdaterInternals_scopeUpdaterInternals(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, v_port_13.clone(), crate::lit!("delete")])?);
                }
                crate::rt::put_v(&mut *v_t_17, not(&V::Bool(truthy(&member_lit(v_action, "scopes")?))));
                if truthy(&not(&*v_t_17)) {
                    if ((strict_eq(&member_lit(v_action, "scopes")?, &V::Null)) || matches!(member_lit(v_action, "scopes")?, V::Undef)) {
                        crate::rt::put_v(&mut *v_opt_16, V::Undef);
                    } else {
                        crate::rt::put_v(&mut *v_opt_16, (adapters::lib_method("immutable.includes", &[member_lit(v_action, "scopes")?, crate::lit!("valid")], "action.scopes?.includes")?));
                    }
                    crate::rt::put_v(&mut *v_t_17, v_opt_16.clone());
                }
                if (truthy(&*v_t_17)) {
                    v_store = (p_scopeUpdaterValidity_scopeUpdaterValidity(&[], &[v_store.clone(), member_lit(v_action, "storeKeys")?, V::Undef, crate::lit!("delete")])?);
                }
                return Ok(v_store.clone());
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIApi_reducer_lambda_235 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIApi_reducer_lambda_235(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIApi_reducer_lambda_235(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_state = V::Undef;
    let v_state: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_state) };
    let mut ao_h_action = V::Undef;
    let v_action: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_action) };
    let mut v_schemas = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_opt_13 = crate::rt::Lv::undef();
    let mut v_value_10 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_r_1 = crate::rt::Lv::of(p_createMap_createOrderedMap(&[], &[member_lit(&v_action, "value")?])?);
    let mut v_tmpState = crate::rt::Lv::of((adapters::lib_method("immutable.setIn", &[v_state.clone(), arr(vec![crate::lit!("schemas"), member_lit(&v_action, "id")?]), v_r_1.clone()], "state.setIn")?));
    if !(truthy(&member_lit(&v_action, "noCache")?)) {
        crate::rt::put_v(&mut *v_schemas, (adapters::im_get_slot(&*v_tmpState, crate::slot!("schemas"), &crate::lit!("schemas"), "tmpState.get")?));
        crate::rt::put_v(&mut *v_t_5, v_schemas.clone());
        if (truthy(&*v_t_5)) {
            crate::rt::put_v(&mut *v_t_5, not(&is_undefined(&(adapters::port("js.global.window", &[], "")?))));
        }
        crate::rt::put_v(&mut *v_t_7, v_t_5.clone());
        if (truthy(&*v_t_7)) {
            crate::rt::put_v(&mut *v_t_7, not(&is_undefined(&member_lit(&(adapters::port("js.global.window", &[], "")?), "localStorage")?)));
        }
        if (truthy(&*v_t_7)) {
            crate::rt::put_v(&mut *v_port_8, adapters::port("js.global.window", &[], "")?);
            if ((strict_eq(&*v_port_8, &V::Null)) || matches!(*v_port_8, V::Undef)) {
                crate::rt::put_v(&mut *v_opt_13, V::Undef);
            } else if ((strict_eq(&member_lit(&*v_port_8, "localStorage")?, &V::Null)) || matches!(member_lit(&*v_port_8, "localStorage")?, V::Undef)) {
                crate::rt::put_v(&mut *v_opt_13, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_value_10, p_UIApi_schemaLocalCachePath_value(&[], &[])?);
                crate::rt::put_v(&mut *v_port_12, adapters::port("js.JSON.stringify", &[(adapters::lib_method("immutable.toJS", &[v_schemas.clone()], "schemas.toJS")?)], "JSON.stringify")?);
                crate::rt::put_v(&mut *v_opt_13, (method_call(&member_lit(&*v_port_8, "localStorage")?, &crate::lit!("setItem"), &[v_value_10.clone(), v_port_12.clone()], true, false, "window?.localStorage?.setItem")?));
            }
        }
    }
    return Ok(v_tmpState.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIApi_reducer_lambda_235 (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:99#UIApi_reducer_lambda_235
pub fn p_UIApi_reducer_lambda_235(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_state = V::Undef;
    let v_state: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_state) };
    let mut ao_h_action = V::Undef;
    let v_action: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_action) };
    let mut v_schemas = crate::rt::Lv::undef();
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_opt_13 = crate::rt::Lv::undef();
    let mut v_value_10 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_r_1 = crate::rt::Lv::of(p_createMap_createOrderedMap(&[], &[member_lit(&v_action, "value")?])?);
    let mut v_tmpState = crate::rt::Lv::of((adapters::lib_method("immutable.setIn", &[v_state.clone(), arr(vec![crate::lit!("schemas"), member_lit(&v_action, "id")?]), v_r_1.clone()], "state.setIn")?));
    if !(truthy(&member_lit(&v_action, "noCache")?)) {
        crate::rt::put_v(&mut *v_schemas, (adapters::im_get_slot(&*v_tmpState, crate::slot!("schemas"), &crate::lit!("schemas"), "tmpState.get")?));
        crate::rt::put_v(&mut *v_t_5, v_schemas.clone());
        if (truthy(&*v_t_5)) {
            crate::rt::put_v(&mut *v_t_5, not(&is_undefined(&(adapters::port("js.global.window", &[], "")?))));
        }
        crate::rt::put_v(&mut *v_t_7, v_t_5.clone());
        if (truthy(&*v_t_7)) {
            crate::rt::put_v(&mut *v_t_7, not(&is_undefined(&member_lit(&(adapters::port("js.global.window", &[], "")?), "localStorage")?)));
        }
        if (truthy(&*v_t_7)) {
            crate::rt::put_v(&mut *v_port_8, adapters::port("js.global.window", &[], "")?);
            if ((strict_eq(&*v_port_8, &V::Null)) || matches!(*v_port_8, V::Undef)) {
                crate::rt::put_v(&mut *v_opt_13, V::Undef);
            } else if ((strict_eq(&member_lit(&*v_port_8, "localStorage")?, &V::Null)) || matches!(member_lit(&*v_port_8, "localStorage")?, V::Undef)) {
                crate::rt::put_v(&mut *v_opt_13, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_value_10, p_UIApi_schemaLocalCachePath_value(&[], &[])?);
                crate::rt::put_v(&mut *v_port_12, adapters::port("js.JSON.stringify", &[(adapters::lib_method("immutable.toJS", &[v_schemas.clone()], "schemas.toJS")?)], "JSON.stringify")?);
                crate::rt::put_v(&mut *v_opt_13, (method_call(&member_lit(&*v_port_8, "localStorage")?, &crate::lit!("setItem"), &[v_value_10.clone(), v_port_12.clone()], true, false, "window?.localStorage?.setItem")?));
            }
        }
    }
    return Ok(v_tmpState.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemasLoaded (made once)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:114#schemasLoaded (made once)
pub fn p_UIApi_schemasLoaded_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_UIApi_schemasLoaded_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_UIApi_schemasLoaded_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIApi_schemasLoaded_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIApi_schemasLoaded_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("UIApi_schemasLoaded_value"), obj_lit(vec![("schemas", obj(vec![]))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIApi_schemasLoaded_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIApi_UIApiProvider_lambda_49_lambda_236 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIApi_UIApiProvider_lambda_49_lambda_236(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIApi_UIApiProvider_lambda_49_lambda_236(bound, a_0)); }
    let v_loadedSchema: &V = a_0;
    let mut ao_h_url = V::Undef;
    let v_url: &V = bound_lent(bound, 0, &mut ao_h_url);
    let mut ao_h_dispatch = V::Undef;
    let v_dispatch: &V = bound_lent(bound, 1, &mut ao_h_dispatch);
    let mut ao_h_noCache = V::Undef;
    let v_noCache: &V = bound_lent(bound, 2, &mut ao_h_noCache);
    let mut t_obj_2: Option<std::rc::Rc<R_UIApischemasLoaded>> = None;
    let mut g_obj_2 = crate::rt::Lv::undef();
    { let x = member_lit(&(p_UIApi_schemasLoaded_value(&[], &[])?), "schemas")?; match R_UIApischemasLoaded::from_v(&x) { Some(r) => { t_obj_2 = Some(r); } None => { t_obj_2 = None; *g_obj_2 = x; } } }
    let _ = put(&(match &t_obj_2 { Some(r) => r.to_v(), None => g_obj_2.clone() }), &v_url, V::Bool(true)).map(|_| V::Null)?;
    let mut v_called_3 = crate::rt::Lv::of((match crate::rt::typed_entry(&v_dispatch, 2209869151) { Some((e, b)) => { let ao_a0: &V = &obj_lit(vec![("type", crate::lit!("SCHEMA_LOADED")), ("id", v_url.clone()), ("value", v_loadedSchema.clone()), ("noCache", v_noCache.clone())]); if crate::rt::typed_skips(&v_dispatch, ao_a0) { Ok(V::Undef) } else { let t: fn(&[V], &V) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &V) -> R>(e) }; t(b, ao_a0) } } None => (match crate::rt::typed_entry(&v_dispatch, 2876370679) { Some((e, b)) => { let t: fn(&[V]) -> R = unsafe { std::mem::transmute::<usize, fn(&[V]) -> R>(e) }; t(b) } None => call_text(&v_dispatch, &[obj_lit(vec![("type", crate::lit!("SCHEMA_LOADED")), ("id", v_url.clone()), ("value", v_loadedSchema.clone()), ("noCache", v_noCache.clone())])], "dispatch") }) })?);
    return Ok(V::Bool(true));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIApi_UIApiProvider_lambda_49_lambda_236 (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:150#UIApi_UIApiProvider_lambda_49_lambda_236
pub fn p_UIApi_UIApiProvider_lambda_49_lambda_236(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_UIApi_UIApiProvider_lambda_49_lambda_236(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_loadedSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_url = V::Undef;
    let v_url: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_url) };
    let mut ao_h_dispatch = V::Undef;
    let v_dispatch: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_dispatch) };
    let mut ao_h_noCache = V::Undef;
    let v_noCache: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_noCache) };
    let mut v_obj_2 = crate::rt::Lv::of(member_lit(&(p_UIApi_schemasLoaded_value(&[], &[])?), "schemas")?);
    let _ = put(&*v_obj_2, &v_url, V::Bool(true)).map(|_| V::Null)?;
    let mut v_called_3 = crate::rt::Lv::of(call_text(&v_dispatch, &[obj_lit(vec![("type", crate::lit!("SCHEMA_LOADED")), ("id", v_url.clone()), ("value", v_loadedSchema.clone()), ("noCache", v_noCache.clone())])], "dispatch")?);
    return Ok(V::Bool(true));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIApi_UIApiProvider_lambda_49_lambda_237 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIApi_UIApiProvider_lambda_49_lambda_237(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIApi_UIApiProvider_lambda_49_lambda_237(bound)); }
    let mut ao_h_url = V::Undef;
    let v_url: &V = bound_lent(bound, 0, &mut ao_h_url);
    let mut t_obj_2: Option<std::rc::Rc<R_UIApischemasLoaded>> = None;
    let mut g_obj_2 = crate::rt::Lv::undef();
    { let x = member_lit(&(p_UIApi_schemasLoaded_value(&[], &[])?), "schemas")?; match R_UIApischemasLoaded::from_v(&x) { Some(r) => { t_obj_2 = Some(r); } None => { t_obj_2 = None; *g_obj_2 = x; } } }
    let _ = put(&(match &t_obj_2 { Some(r) => r.to_v(), None => g_obj_2.clone() }), &v_url, crate::lit!("error")).map(|_| V::Null)?;
    return Ok(crate::lit!("error"));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIApi_UIApiProvider_lambda_49_lambda_237 (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:160#UIApi_UIApiProvider_lambda_49_lambda_237
pub fn p_UIApi_UIApiProvider_lambda_49_lambda_237(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_UIApi_UIApiProvider_lambda_49_lambda_237(bound);
        }
    }
    let mut ao_h_url = V::Undef;
    let v_url: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_url) };
    let mut v_obj_2 = crate::rt::Lv::of(member_lit(&(p_UIApi_schemasLoaded_value(&[], &[])?), "schemas")?);
    let _ = put(&*v_obj_2, &v_url, crate::lit!("error")).map(|_| V::Null)?;
    return Ok(crate::lit!("error"));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useDebounceValue_useDebounceValue_lambda_62_lambda_238 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useDebounceValue_useDebounceValue_lambda_62_lambda_238(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useDebounceValue_useDebounceValue_lambda_62_lambda_238(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_timer = V::Undef;
    let v_timer: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_timer) };
    return Ok((adapters::port("js.clearTimeout", &[member_lit(&v_timer, "current")?], "clearTimeout")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useDebounceValue_useDebounceValue_lambda_62_lambda_238 (packages/react/src/Utils/useDebounceValue/useDebounceValue.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useDebounceValue/useDebounceValue.ts:29#useDebounceValue_useDebounceValue_lambda_62_lambda_238
pub fn p_useDebounceValue_useDebounceValue_lambda_62_lambda_238(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_timer = V::Undef;
    let v_timer: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_timer) };
    return Ok((adapters::port("js.clearTimeout", &[member_lit(&v_timer, "current")?], "clearTimeout")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useDebounceValue_useDebounceValue_lambda_63_lambda_239 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useDebounceValue_useDebounceValue_lambda_63_lambda_239(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useDebounceValue_useDebounceValue_lambda_63_lambda_239(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_setter = V::Undef;
    let v_setter: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setter) };
    let mut ao_h_bounceVal = V::Undef;
    let v_bounceVal: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_bounceVal) };
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_setter, &[member_lit(&v_bounceVal, "value")?], "setter")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useDebounceValue_useDebounceValue_lambda_63_lambda_239 (packages/react/src/Utils/useDebounceValue/useDebounceValue.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useDebounceValue/useDebounceValue.ts:34#useDebounceValue_useDebounceValue_lambda_63_lambda_239
pub fn p_useDebounceValue_useDebounceValue_lambda_63_lambda_239(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_setter = V::Undef;
    let v_setter: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setter) };
    let mut ao_h_bounceVal = V::Undef;
    let v_bounceVal: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_bounceVal) };
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_setter, &[member_lit(&v_bounceVal, "value")?], "setter")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useDebounceValue_useDebounceValue_lambda_63_lambda_240 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useDebounceValue_useDebounceValue_lambda_63_lambda_240(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useDebounceValue_useDebounceValue_lambda_63_lambda_240(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_timer = V::Undef;
    let v_timer: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_timer) };
    return Ok((adapters::port("js.clearTimeout", &[member_lit(&v_timer, "current")?], "clearTimeout")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useDebounceValue_useDebounceValue_lambda_63_lambda_240 (packages/react/src/Utils/useDebounceValue/useDebounceValue.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useDebounceValue/useDebounceValue.ts:37#useDebounceValue_useDebounceValue_lambda_63_lambda_240
pub fn p_useDebounceValue_useDebounceValue_lambda_63_lambda_240(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_timer = V::Undef;
    let v_timer: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_timer) };
    return Ok((adapters::port("js.clearTimeout", &[member_lit(&v_timer, "current")?], "clearTimeout")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ValidityReporter_ValidityReporter_lambda_67_lambda_242 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ValidityReporter_ValidityReporter_lambda_67_lambda_242(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ValidityReporter_ValidityReporter_lambda_67_lambda_242(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("type", crate::lit!("set")), ("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("valid")])), ("data", obj_lit(vec![("valid", V::Undef)]))])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ValidityReporter_ValidityReporter_lambda_67_lambda_242 (packages/react/src/ValidityReporter/ValidityReporter.tsx)
/// @origin @ui-schema/react@0.0.0/ValidityReporter/ValidityReporter.tsx:33#ValidityReporter_ValidityReporter_lambda_67_lambda_242
pub fn p_ValidityReporter_ValidityReporter_lambda_67_lambda_242(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("type", crate::lit!("set")), ("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("valid")])), ("data", obj_lit(vec![("valid", V::Undef)]))])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useSchemaCombine_handleSchemaCombine_lambda_74_lambda_243 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useSchemaCombine_handleSchemaCombine_lambda_74_lambda_243(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useSchemaCombine_handleSchemaCombine_lambda_74_lambda_243(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_subSchema1: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_value) };
    let mut ao_h_validate = V::Undef;
    let v_validate: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_validate) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_scope_1) };
    let mut v_left_4 = crate::rt::Lv::of(member_lit(&v_scope_1, "schema")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[v_subSchema1.clone(), crate::lit!("if")], "subSchema1.delete")?), crate::lit!("else")], "")?), crate::lit!("then")], "")?);
    let mut v_r_5 = crate::rt::Lv::of(p_mergeSchema_mergeSchema(&[], &[v_left_4.clone(), v_port_3.clone()])?);
    let _ = put(&v_scope_1, &crate::lit!("schema"), v_r_5.clone()).map(|_| V::Null)?;
    let mut v_r_6 = crate::rt::Lv::of(p_handleIfElseThen_handleIfElseThen(&[], &[v_subSchema1.clone(), v_value.clone(), member_lit(&v_scope_1, "schema")?, obj_lit(vec![("validate", v_validate.clone())])])?);
    let _ = put(&v_scope_1, &crate::lit!("schema"), v_r_6.clone()).map(|_| V::Null)?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useSchemaCombine_handleSchemaCombine_lambda_74_lambda_243 (packages/react/src/CombiningHandler/useSchemaCombine.ts)
/// @origin @ui-schema/react@0.0.0/CombiningHandler/useSchemaCombine.ts:27#useSchemaCombine_handleSchemaCombine_lambda_74_lambda_243
pub fn p_useSchemaCombine_handleSchemaCombine_lambda_74_lambda_243(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_subSchema1: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_value) };
    let mut ao_h_validate = V::Undef;
    let v_validate: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_validate) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_scope_1) };
    let mut v_left_4 = crate::rt::Lv::of(member_lit(&v_scope_1, "schema")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[(adapters::lib_method("immutable.delete", &[v_subSchema1.clone(), crate::lit!("if")], "subSchema1.delete")?), crate::lit!("else")], "")?), crate::lit!("then")], "")?);
    let mut v_r_5 = crate::rt::Lv::of(p_mergeSchema_mergeSchema(&[], &[v_left_4.clone(), v_port_3.clone()])?);
    let _ = put(&v_scope_1, &crate::lit!("schema"), v_r_5.clone()).map(|_| V::Null)?;
    let mut v_r_6 = crate::rt::Lv::of(p_handleIfElseThen_handleIfElseThen(&[], &[v_subSchema1.clone(), v_value.clone(), member_lit(&v_scope_1, "schema")?, obj_lit(vec![("validate", v_validate.clone())])])?);
    let _ = put(&v_scope_1, &crate::lit!("schema"), v_r_6.clone()).map(|_| V::Null)?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DefaultHandler_DefaultHandler_lambda_76_lambda_245 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DefaultHandler_DefaultHandler_lambda_76_lambda_245(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DefaultHandler_DefaultHandler_lambda_76_lambda_245(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_arg_0: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_defaultVal = V::Undef;
    let v_defaultVal: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_defaultVal) };
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("internal"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(&v_arg_0, "internal")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, (adapters::port("immutable.Map", &[], "Map")?));
    }
    let mut v_port_4 = crate::rt::Lv::of(adapters::lib_method("immutable.set", &[(v_part_2.clone()), crate::lit!("defaultHandled"), V::Bool(true)], "internal.set")?);
    return Ok(obj_lit(vec![("value", v_defaultVal.clone()), ("internal", v_port_4.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DefaultHandler_DefaultHandler_lambda_76_lambda_245 (packages/react/src/DefaultHandler/DefaultHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DefaultHandler/DefaultHandler.tsx:31#DefaultHandler_DefaultHandler_lambda_76_lambda_245
pub fn p_DefaultHandler_DefaultHandler_lambda_76_lambda_245(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_arg_0: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_defaultVal = V::Undef;
    let v_defaultVal: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_defaultVal) };
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("internal"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(&v_arg_0, "internal")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, (adapters::port("immutable.Map", &[], "Map")?));
    }
    let mut v_port_4 = crate::rt::Lv::of(adapters::lib_method("immutable.set", &[(v_part_2.clone()), crate::lit!("defaultHandled"), V::Bool(true)], "internal.set")?);
    return Ok(obj_lit(vec![("value", v_defaultVal.clone()), ("internal", v_port_4.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DefaultHandler_DefaultHandler_lambda_76_lambda_246 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DefaultHandler_DefaultHandler_lambda_76_lambda_246(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DefaultHandler_DefaultHandler_lambda_76_lambda_246(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("internal"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(v_arg_0, "internal")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, (adapters::port("immutable.Map", &[], "Map")?));
    }
    return Ok(obj_lit(vec![("internal", (adapters::lib_method("immutable.set", &[(v_part_2.clone()), crate::lit!("defaultHandled"), V::Bool(true)], "internal.set")?))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DefaultHandler_DefaultHandler_lambda_76_lambda_246 (packages/react/src/DefaultHandler/DefaultHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DefaultHandler/DefaultHandler.tsx:41#DefaultHandler_DefaultHandler_lambda_76_lambda_246
pub fn p_DefaultHandler_DefaultHandler_lambda_76_lambda_246(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_DefaultHandler_DefaultHandler_lambda_76_lambda_246(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("internal"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(v_arg_0, "internal")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, (adapters::port("immutable.Map", &[], "Map")?));
    }
    return Ok(obj_lit(vec![("internal", (adapters::lib_method("immutable.set", &[(v_part_2.clone()), crate::lit!("defaultHandled"), V::Bool(true)], "internal.set")?))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DependentHandler_DependentRenderer_lambda_247 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DependentHandler_DependentRenderer_lambda_247(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DependentHandler_DependentRenderer_lambda_247(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    let mut ao_h_currentValues = V::Undef;
    let v_currentValues: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_currentValues) };
    let mut ao_h_dependencies = V::Undef;
    let v_dependencies: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_dependencies) };
    let mut ao_h_dependentSchemas = V::Undef;
    let v_dependentSchemas: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_dependentSchemas) };
    let mut ao_h_dependentRequired = V::Undef;
    let v_dependentRequired: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_dependentRequired) };
    let mut ao_h_scope_7 = V::Undef;
    let v_scope_7: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_scope_7) };
    let mut v_port_4 = crate::rt::Lv::undef();
    let mut v_scope_2 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_2, &crate::lit!("parsedSchema"), v_schema.clone()).map(|_| V::Null)?;
    if !(truthy(&v_currentValues)) {
        return Ok(member_lit(&*v_scope_2, "parsedSchema")?);
    } else {
        crate::rt::put_v(&mut *v_port_4, adapters::walk_direct("immutable.forEach", &(adapters::lib_method("immutable.keySeq", &[v_currentValues.clone()], "currentValues.keySeq")?), p_DependentHandler_DependentRenderer_lambda_247_lambda_332, &[v_dependencies.clone(), v_dependentSchemas.clone(), v_dependentRequired.clone(), v_currentValues.clone(), v_scope_2.clone()], &[], "")?);
        return Ok(member_lit(&*v_scope_2, "parsedSchema")?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DependentHandler_DependentRenderer_lambda_247 (packages/react/src/DependentHandler/DependentHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DependentHandler/DependentHandler.tsx:18#DependentHandler_DependentRenderer_lambda_247
pub fn p_DependentHandler_DependentRenderer_lambda_247(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    let mut ao_h_currentValues = V::Undef;
    let v_currentValues: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_currentValues) };
    let mut ao_h_dependencies = V::Undef;
    let v_dependencies: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_dependencies) };
    let mut ao_h_dependentSchemas = V::Undef;
    let v_dependentSchemas: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_dependentSchemas) };
    let mut ao_h_dependentRequired = V::Undef;
    let v_dependentRequired: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_dependentRequired) };
    let mut ao_h_scope_7 = V::Undef;
    let v_scope_7: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_scope_7) };
    let mut v_port_4 = crate::rt::Lv::undef();
    let mut v_scope_2 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_2, &crate::lit!("parsedSchema"), v_schema.clone()).map(|_| V::Null)?;
    if !(truthy(&v_currentValues)) {
        return Ok(member_lit(&*v_scope_2, "parsedSchema")?);
    } else {
        crate::rt::put_v(&mut *v_port_4, adapters::walk_direct("immutable.forEach", &(adapters::lib_method("immutable.keySeq", &[v_currentValues.clone()], "currentValues.keySeq")?), p_DependentHandler_DependentRenderer_lambda_247_lambda_332, &[v_dependencies.clone(), v_dependentSchemas.clone(), v_dependentRequired.clone(), v_currentValues.clone(), v_scope_2.clone()], &[], "")?);
        return Ok(member_lit(&*v_scope_2, "parsedSchema")?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// checkSchema (made once)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:95#checkSchema (made once)
pub fn p_parseRefs_checkSchema_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_parseRefs_checkSchema_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_parseRefs_checkSchema_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("parseRefs_checkSchema_value"))?) {
        return Ok(property(&v_app, &crate::lit!("parseRefs_checkSchema_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("parseRefs_checkSchema_value"), obj_lit(vec![("if", V::Bool(true)), ("else", V::Bool(false)), ("then", V::Bool(false)), ("not", V::Bool(false)), ("propertyNames", V::Bool(true)), ("contains", V::Bool(true))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("parseRefs_checkSchema_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of parseRefs_handleResolve (&V, &V, &V, &V, bool, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_parseRefs_handleResolve(bound: &[V], a_0: &V, a_1: &V, a_2: &V, a_3: &V, a_4: bool, a_5: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_parseRefs_handleResolve(bound, a_0, a_1, a_2, a_3, a_4, a_5)); }
    let ao_typed_args = [a_0.clone(), a_1.clone(), a_2.clone(), a_3.clone(), V::Bool(a_4), a_5.clone()];
    let args: &[V] = &ao_typed_args;
    let v_keywords = args.get(0).unwrap_or(&V::Undef);
    let v_condition = args.get(1).unwrap_or(&V::Undef);
    let v_schema = args.get(2).unwrap_or(&V::Undef);
    let v_context = args.get(3).unwrap_or(&V::Undef);
    let v_recursive = args.get(4).unwrap_or(&V::Undef);
    let v_pending = args.get(5).unwrap_or(&V::Undef);
    let mut v_acc_4 = crate::rt::Lv::undef();
    let mut v_i_3 = crate::rt::Lv::undef();
    let mut v_keyword = crate::rt::Lv::undef();
    let mut v_ret_6 = crate::rt::Lv::undef();
    let mut v_schemaMap = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_1, &crate::lit!("schema"), (*v_schema).clone()).map(|_| V::Null)?;
    let _ = put(&*v_scope_1, &crate::lit!("pending"), (*v_pending).clone()).map(|_| V::Null)?;
    let mut v_list_2 = crate::rt::Lv::of(keys_of(v_keywords)?);
    if (!(kind_is(&*v_list_2, "list")) && !(kind_is(&property(&*v_list_2, &crate::lit!("forEach"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("Object.keys(keywords).forEach is not a function")], "")?));
    } else {
        crate::rt::put_v(&mut *v_acc_4, V::Null);
        crate::rt::put_v(&mut *v_i_3, n(1.0_f64));
        while truthy(&compare("le", &*v_i_3, &count(&coalesce(&*v_list_2, &arr(vec![])))?)?) {
            crate::rt::put_v(&mut *v_keyword, at(&*v_list_2, &*v_i_3)?);
            crate::rt::put_v(&mut *v_ret_6, V::Null);
            if (true) {
                crate::rt::put_v(&mut *v_schemaMap, (adapters::im_get(&(member_lit(&*v_scope_1, "schema")?), &*v_keyword, "schema.get")?));
                crate::rt::put_v(&mut *v_t_9, v_schemaMap.clone());
                if (truthy(&*v_t_9)) {
                    crate::rt::put_v(&mut *v_t_9, (call_text(v_condition, &[v_schemaMap.clone()], "condition")?));
                }
                if (truthy(&*v_t_9)) {
                    crate::rt::put_v(&mut *v_port_10, adapters::lib_method("immutable.map", &[v_schemaMap.clone(), proc_value(p_parseRefs_handleResolve_lambda_333, vec![(*v_context).clone(), (*v_keywords).clone(), v_keyword.clone(), (*v_recursive).clone(), v_scope_1.clone()], "")], "schemaMap.map")?);
                    crate::rt::put_v(&mut *v_port_11, adapters::lib_method("immutable.set", &[member_lit(&*v_scope_1, "schema")?, v_keyword.clone(), v_port_10.clone()], "schema.set")?);
                    let _ = put(&*v_scope_1, &crate::lit!("schema"), v_port_11.clone()).map(|_| V::Null)?;
                }
            }
            *v_i_3 = add(&*v_i_3, &n(1.0_f64))?;
        }
        return Ok(obj_lit(vec![("schema", member_lit(&*v_scope_1, "schema")?), ("pending", member_lit(&*v_scope_1, "pending")?)]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// handleResolve (packages/react/src/ReferencingHandler/parseRefs.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:33#handleResolve
pub fn p_parseRefs_handleResolve(bound: &[V], args: &[V]) -> R {
    let v_keywords = args.get(0).unwrap_or(&V::Undef);
    let v_condition = args.get(1).unwrap_or(&V::Undef);
    let v_schema = args.get(2).unwrap_or(&V::Undef);
    let v_context = args.get(3).unwrap_or(&V::Undef);
    let v_recursive = args.get(4).unwrap_or(&V::Undef);
    let v_pending = args.get(5).unwrap_or(&V::Undef);
    let mut v_acc_4 = crate::rt::Lv::undef();
    let mut v_i_3 = crate::rt::Lv::undef();
    let mut v_keyword = crate::rt::Lv::undef();
    let mut v_ret_6 = crate::rt::Lv::undef();
    let mut v_schemaMap = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_1, &crate::lit!("schema"), (*v_schema).clone()).map(|_| V::Null)?;
    let _ = put(&*v_scope_1, &crate::lit!("pending"), (*v_pending).clone()).map(|_| V::Null)?;
    let mut v_list_2 = crate::rt::Lv::of(keys_of(v_keywords)?);
    if (!(kind_is(&*v_list_2, "list")) && !(kind_is(&property(&*v_list_2, &crate::lit!("forEach"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("Object.keys(keywords).forEach is not a function")], "")?));
    } else {
        crate::rt::put_v(&mut *v_acc_4, V::Null);
        crate::rt::put_v(&mut *v_i_3, n(1.0_f64));
        while truthy(&compare("le", &*v_i_3, &count(&coalesce(&*v_list_2, &arr(vec![])))?)?) {
            crate::rt::put_v(&mut *v_keyword, at(&*v_list_2, &*v_i_3)?);
            crate::rt::put_v(&mut *v_ret_6, V::Null);
            if (true) {
                crate::rt::put_v(&mut *v_schemaMap, (adapters::im_get(&(member_lit(&*v_scope_1, "schema")?), &*v_keyword, "schema.get")?));
                crate::rt::put_v(&mut *v_t_9, v_schemaMap.clone());
                if (truthy(&*v_t_9)) {
                    crate::rt::put_v(&mut *v_t_9, (call_text(v_condition, &[v_schemaMap.clone()], "condition")?));
                }
                if (truthy(&*v_t_9)) {
                    crate::rt::put_v(&mut *v_port_10, adapters::lib_method("immutable.map", &[v_schemaMap.clone(), proc_value(p_parseRefs_handleResolve_lambda_333, vec![(*v_context).clone(), (*v_keywords).clone(), v_keyword.clone(), (*v_recursive).clone(), v_scope_1.clone()], "")], "schemaMap.map")?);
                    crate::rt::put_v(&mut *v_port_11, adapters::lib_method("immutable.set", &[member_lit(&*v_scope_1, "schema")?, v_keyword.clone(), v_port_10.clone()], "schema.set")?);
                    let _ = put(&*v_scope_1, &crate::lit!("schema"), v_port_11.clone()).map(|_| V::Null)?;
                }
            }
            *v_i_3 = add(&*v_i_3, &n(1.0_f64))?;
        }
        return Ok(obj_lit(vec![("schema", member_lit(&*v_scope_1, "schema")?), ("pending", member_lit(&*v_scope_1, "pending")?)]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// checkConditionalNestedMapSchema (made once)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:80#checkConditionalNestedMapSchema (made once)
pub fn p_parseRefs_checkConditionalNestedMapSchema_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_parseRefs_checkConditionalNestedMapSchema_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_parseRefs_checkConditionalNestedMapSchema_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("parseRefs_checkConditionalNestedMapSchema_value"))?) {
        return Ok(property(&v_app, &crate::lit!("parseRefs_checkConditionalNestedMapSchema_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("parseRefs_checkConditionalNestedMapSchema_value"), obj_lit(vec![("patternProperties", V::Bool(true)), ("dependencies", V::Bool(false)), ("dependentSchemas", V::Bool(false))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("parseRefs_checkConditionalNestedMapSchema_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of parseRefs_parseRefsInConditionalKeywords_lambda_248 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_parseRefs_parseRefsInConditionalKeywords_lambda_248(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_parseRefs_parseRefsInConditionalKeywords_lambda_248(bound, a_0)); }
    let v_schemaMap: &V = a_0;
    return Ok((adapters::is_map_of(&(*v_schemaMap))?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// parseRefs_parseRefsInConditionalKeywords_lambda_248 (packages/react/src/ReferencingHandler/parseRefs.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:134#parseRefs_parseRefsInConditionalKeywords_lambda_248
pub fn p_parseRefs_parseRefsInConditionalKeywords_lambda_248(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_parseRefs_parseRefsInConditionalKeywords_lambda_248(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_schemaMap = args.get(0).unwrap_or(&V::Undef);
    return Ok((adapters::is_map_of(&(*v_schemaMap))?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// checkConditionalNestedArraySchema (made once)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:87#checkConditionalNestedArraySchema (made once)
pub fn p_parseRefs_checkConditionalNestedArraySchema_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_parseRefs_checkConditionalNestedArraySchema_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_parseRefs_checkConditionalNestedArraySchema_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("parseRefs_checkConditionalNestedArraySchema_value"))?) {
        return Ok(property(&v_app, &crate::lit!("parseRefs_checkConditionalNestedArraySchema_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("parseRefs_checkConditionalNestedArraySchema_value"), obj_lit(vec![("allOf", V::Bool(false)), ("oneOf", V::Bool(false)), ("anyOf", V::Bool(false)), ("items", V::Bool(false))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("parseRefs_checkConditionalNestedArraySchema_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of parseRefs_parseRefsInConditionalKeywords_lambda_249 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_parseRefs_parseRefsInConditionalKeywords_lambda_249(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_parseRefs_parseRefsInConditionalKeywords_lambda_249(bound, a_0)); }
    let v_schemaList: &V = a_0;
    return Ok((adapters::is_list_of(&(*v_schemaList))?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// parseRefs_parseRefsInConditionalKeywords_lambda_249 (packages/react/src/ReferencingHandler/parseRefs.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:139#parseRefs_parseRefsInConditionalKeywords_lambda_249
pub fn p_parseRefs_parseRefsInConditionalKeywords_lambda_249(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_parseRefs_parseRefsInConditionalKeywords_lambda_249(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_schemaList = args.get(0).unwrap_or(&V::Undef);
    return Ok((adapters::is_list_of(&(*v_schemaList))?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// checkNestedMapSchema (made once)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:50#checkNestedMapSchema (made once)
pub fn p_parseRefs_checkNestedMapSchema_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_parseRefs_checkNestedMapSchema_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_parseRefs_checkNestedMapSchema_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("parseRefs_checkNestedMapSchema_value"))?) {
        return Ok(property(&v_app, &crate::lit!("parseRefs_checkNestedMapSchema_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("parseRefs_checkNestedMapSchema_value"), obj_lit(vec![("properties", V::Bool(false))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("parseRefs_checkNestedMapSchema_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of parseRefs_parseRefsInRenderingKeywords_lambda_250 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_parseRefs_parseRefsInRenderingKeywords_lambda_250(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_parseRefs_parseRefsInRenderingKeywords_lambda_250(bound, a_0)); }
    let v_schemaMap: &V = a_0;
    return Ok((adapters::is_map_of(&(*v_schemaMap))?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// parseRefs_parseRefsInRenderingKeywords_lambda_250 (packages/react/src/ReferencingHandler/parseRefs.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:67#parseRefs_parseRefsInRenderingKeywords_lambda_250
pub fn p_parseRefs_parseRefsInRenderingKeywords_lambda_250(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_parseRefs_parseRefsInRenderingKeywords_lambda_250(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_schemaMap = args.get(0).unwrap_or(&V::Undef);
    return Ok((adapters::is_map_of(&(*v_schemaMap))?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// checkNestedArraySchema (made once)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:55#checkNestedArraySchema (made once)
pub fn p_parseRefs_checkNestedArraySchema_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_parseRefs_checkNestedArraySchema_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_parseRefs_checkNestedArraySchema_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("parseRefs_checkNestedArraySchema_value"))?) {
        return Ok(property(&v_app, &crate::lit!("parseRefs_checkNestedArraySchema_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("parseRefs_checkNestedArraySchema_value"), obj(vec![])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("parseRefs_checkNestedArraySchema_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of parseRefs_parseRefsInRenderingKeywords_lambda_251 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_parseRefs_parseRefsInRenderingKeywords_lambda_251(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_parseRefs_parseRefsInRenderingKeywords_lambda_251(bound, a_0)); }
    let v_schemaList: &V = a_0;
    return Ok((adapters::is_list_of(&(*v_schemaList))?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// parseRefs_parseRefsInRenderingKeywords_lambda_251 (packages/react/src/ReferencingHandler/parseRefs.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:72#parseRefs_parseRefsInRenderingKeywords_lambda_251
pub fn p_parseRefs_parseRefsInRenderingKeywords_lambda_251(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_parseRefs_parseRefsInRenderingKeywords_lambda_251(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_schemaList = args.get(0).unwrap_or(&V::Undef);
    return Ok((adapters::is_list_of(&(*v_schemaList))?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getUrls (packages/react/src/ReferencingHandler/useSchemaNetworkRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/useSchemaNetworkRef.ts:10#getUrls
pub fn p_useSchemaNetworkRef_getUrls(bound: &[V], args: &[V]) -> R {
    let v_schemaRef = args.get(0).unwrap_or(&V::Undef);
    let v_id = args.get(1).unwrap_or(&V::Undef);
    let mut v_schemaUrl = crate::rt::Lv::of((*v_schemaRef).clone());
    if (truthy(&(p_schemaRefUtils_isRelUrl(&[], &[(*v_schemaRef).clone()])?))) {
        crate::rt::put_v(&mut *v_schemaUrl, (p_schemaRefUtils_makeUrlFromRef(&[], &[(*v_schemaRef).clone(), (*v_id).clone()])?));
    }
    return Ok(obj_lit(vec![("cleanUrl", ((p_schemaRefUtils_getCleanRefUrl(&[], &[v_schemaUrl.clone()])?))), ("schemaUrl", v_schemaUrl.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useSchemaRef_useSchemaRef_lambda_84_lambda_253 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useSchemaRef_useSchemaRef_lambda_84_lambda_253(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useSchemaRef_useSchemaRef_lambda_84_lambda_253(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_refs: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_rootId: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_loadSchema = V::Undef;
    let v_loadSchema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_loadSchema) };
    let mut v_called_1 = crate::rt::Lv::of(method_call(&v_refs, &crate::lit!("forEach"), &[proc_value(p_useSchemaRef_useSchemaRef_lambda_84_lambda_253_lambda_334, vec![v_loadSchema.clone(), v_rootId.clone()], "")], false, false, "refs.forEach")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useSchemaRef_useSchemaRef_lambda_84_lambda_253 (packages/react/src/ReferencingHandler/useSchemaRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/useSchemaRef.ts:37#useSchemaRef_useSchemaRef_lambda_84_lambda_253
pub fn p_useSchemaRef_useSchemaRef_lambda_84_lambda_253(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_refs: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_rootId: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_loadSchema = V::Undef;
    let v_loadSchema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_loadSchema) };
    let mut v_called_1 = crate::rt::Lv::of(method_call(&v_refs, &crate::lit!("forEach"), &[proc_value(p_useSchemaRef_useSchemaRef_lambda_84_lambda_253_lambda_334, vec![v_loadSchema.clone(), v_rootId.clone()], "")], false, false, "refs.forEach")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaLayer_SchemaLayerGroupBase_lambda_254 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaLayer_SchemaLayerGroupBase_lambda_254(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaLayer_SchemaLayerGroupBase_lambda_254(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_onSchema = V::Undef;
    let v_onSchema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onSchema) };
    let mut ao_h_currentSchema = V::Undef;
    let v_currentSchema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_currentSchema) };
    let mut v_called_1 = crate::rt::Lv::undef();
    if (truthy(&v_onSchema)) {
        crate::rt::put_v(&mut *v_called_1, call_text(&v_onSchema, &[v_currentSchema.clone()], "onSchema")?);
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaLayer_SchemaLayerGroupBase_lambda_254 (packages/react/src/SchemaLayer/SchemaLayer.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaLayer/SchemaLayer.tsx:15#SchemaLayer_SchemaLayerGroupBase_lambda_254
pub fn p_SchemaLayer_SchemaLayerGroupBase_lambda_254(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_onSchema = V::Undef;
    let v_onSchema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onSchema) };
    let mut ao_h_currentSchema = V::Undef;
    let v_currentSchema: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_currentSchema) };
    let mut v_called_1 = crate::rt::Lv::undef();
    if (truthy(&v_onSchema)) {
        crate::rt::put_v(&mut *v_called_1, call_text(&v_onSchema, &[v_currentSchema.clone()], "onSchema")?);
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87_lambda_255 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87_lambda_255(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87_lambda_255(bound)); }
    let mut v_schemaPlugins = if bound.is_empty() { V::Undef } else { bound_arg(bound, 0) };
    let mut ao_h_resource = V::Undef;
    let v_resource: &V = bound_lent(bound, 1, &mut ao_h_resource);
    let mut ao_h_props = V::Undef;
    let v_props: &V = bound_lent(bound, 2, &mut ao_h_props);
    let mut v_t_2 = crate::rt::Lv::undef();
    let mut t_r_1: Option<std::rc::Rc<R_RequiredPluginrequiredPlugin_RequiredValidErrors>> = None;
    let mut g_r_1 = crate::rt::Lv::undef();
    if (truthy(&(if ((strict_eq(&v_schemaPlugins, &V::Null)) || matches!(v_schemaPlugins, V::Undef)) { V::Undef } else { member_lit(&v_schemaPlugins, "length")? }))) {
        { let x = p_SchemaPluginStack_SchemaPluginStack(&[], &[merge_list(&[obj_lit(vec![("resource", v_resource.clone())]), v_props.clone()])?, v_schemaPlugins.clone()])?; match R_RequiredPluginrequiredPlugin_RequiredValidErrors::from_v(&x) { Some(r) => { t_r_1 = Some(r); } None => { t_r_1 = None; *g_r_1 = x; } } }
        if (kind_is(&(match &t_r_1 { Some(r) => r.to_v(), None => g_r_1.clone() }), "error")) {
            return Ok((match &t_r_1 { Some(r) => r.to_v(), None => g_r_1.clone() }));
        } else {
            crate::rt::put_v(&mut *v_t_2, (match &t_r_1 { Some(r) => r.to_v(), None => g_r_1.clone() }));
        }
    } else {
        crate::rt::put_v(&mut *v_t_2, v_props.clone());
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87_lambda_255 (packages/react/src/SchemaPluginsAdapter/SchemaPluginsAdapter.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaPluginsAdapter/SchemaPluginsAdapter.tsx:14#SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87_lambda_255
pub fn p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87_lambda_255(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87_lambda_255(bound);
        }
    }
    let mut v_schemaPlugins = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut ao_h_resource = V::Undef;
    let v_resource: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_resource) };
    let mut ao_h_props = V::Undef;
    let v_props: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_props) };
    let mut v_r_1 = crate::rt::Lv::undef();
    let mut v_t_2 = crate::rt::Lv::undef();
    if (truthy(&(if ((strict_eq(&v_schemaPlugins, &V::Null)) || matches!(v_schemaPlugins, V::Undef)) { V::Undef } else { member_lit(&v_schemaPlugins, "length")? }))) {
        crate::rt::put_v(&mut *v_r_1, p_SchemaPluginStack_SchemaPluginStack(&[], &[merge_list(&[obj_lit(vec![("resource", v_resource.clone())]), v_props.clone()])?, v_schemaPlugins.clone()])?);
        if (kind_is(&*v_r_1, "error")) {
            return Ok(v_r_1.clone());
        } else {
            crate::rt::put_v(&mut *v_t_2, v_r_1.clone());
        }
    } else {
        crate::rt::put_v(&mut *v_t_2, v_props.clone());
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getScopedData (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:10#getScopedData
pub fn p_storeUpdater_getScopedData(bound: &[V], args: &[V]) -> R {
    let v_store = args.get(0).unwrap_or(&V::Undef);
    let v_scopes = args.get(1).unwrap_or(&V::Undef);
    let v_storeKeys = args.get(2).unwrap_or(&V::Undef);
    let mut v_opt_3 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_opt_8 = crate::rt::Lv::undef();
    let mut v_r_6 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_opt_11 = crate::rt::Lv::undef();
    let mut v_called_14 = crate::rt::Lv::undef();
    let mut v_validity = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_r_16 = crate::rt::Lv::undef();
    let mut v_r_17 = crate::rt::Lv::undef();
    let mut v_data = crate::rt::Lv::of(obj(vec![]));
    if (truthy(&(method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("value")], false, false, "scopes.includes")?))) {
        if (truthy(&member_lit(v_storeKeys, "size")?)) {
            if ((strict_eq(&member_lit(v_store, "values")?, &V::Null)) || matches!(member_lit(v_store, "values")?, V::Undef)) {
                crate::rt::put_v(&mut *v_opt_3, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_opt_3, (adapters::lib_method("immutable.getIn", &[member_lit(v_store, "values")?, (*v_storeKeys).clone()], "store.values?.getIn")?));
            }
            crate::rt::put_v(&mut *v_t_4, v_opt_3.clone());
        } else {
            crate::rt::put_v(&mut *v_t_4, member_lit(v_store, "values")?);
        }
        let _ = put(&*v_data, &crate::lit!("value"), v_t_4.clone()).map(|_| V::Null)?;
    }
    if (truthy(&(method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("internal")], false, false, "scopes.includes")?))) {
        if (truthy(&member_lit(v_storeKeys, "size")?)) {
            if ((strict_eq(&member_lit(v_store, "internals")?, &V::Null)) || matches!(member_lit(v_store, "internals")?, V::Undef)) {
                crate::rt::put_v(&mut *v_opt_8, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_r_6, p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?);
                crate::rt::put_v(&mut *v_opt_8, (adapters::lib_method("immutable.getIn", &[member_lit(v_store, "internals")?, v_r_6.clone()], "store.internals?.getIn")?));
            }
            crate::rt::put_v(&mut *v_t_12, (p_storeUpdater_getSelf(&[], &[v_opt_8.clone(), crate::lit!("self")])?));
        } else {
            if ((strict_eq(&member_lit(v_store, "internals")?, &V::Null)) || matches!(member_lit(v_store, "internals")?, V::Undef)) {
                crate::rt::put_v(&mut *v_opt_11, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_opt_11, (adapters::im_get(&(member_lit(v_store, "internals")?), &(crate::lit!("self")), "store.internals?.get")?));
            }
            crate::rt::put_v(&mut *v_t_12, v_opt_11.clone());
        }
        let _ = put(&*v_data, &crate::lit!("internal"), v_t_12.clone()).map(|_| V::Null)?;
    }
    if (truthy(&(method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("valid")], false, false, "scopes.includes")?))) {
        crate::rt::put_v(&mut *v_called_14, method_call(v_store, &crate::lit!("getValidity"), &[], false, false, "store.getValidity")?);
        crate::rt::put_v(&mut *v_validity, (p_getValidity_getValidity(&[], &[(*v_storeKeys).clone(), v_called_14.clone()])?));
        if (matches!(*v_validity, V::Undef) || (strict_eq(&*v_validity, &V::Null))) {
            crate::rt::put_v(&mut *v_t_18, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_r_16, p_storeUpdater_getSelf(&[], &[v_validity.clone(), crate::lit!("valid")])?);
            crate::rt::put_v(&mut *v_r_17, p_storeUpdater_getSelf(&[], &[v_validity.clone(), crate::lit!("errors")])?);
            crate::rt::put_v(&mut *v_t_18, obj_lit(vec![("valid", V::Bool(truthy(&*v_r_16))), ("errors", v_r_17.clone())]));
        }
        let _ = put(&*v_data, &crate::lit!("valid"), v_t_18.clone()).map(|_| V::Null)?;
    }
    if (truthy(&(method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("meta")], false, false, "scopes.includes")?))) {
        let _ = put(&*v_data, &crate::lit!("meta"), member_lit(v_store, "meta")?).map(|_| V::Null)?;
    }
    return Ok(v_data.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_internal: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_data = V::Undef;
    let v_data: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_data) };
    let mut v_t_2 = crate::rt::Lv::of(v_internal.clone());
    if !(truthy(&*v_t_2)) {
        crate::rt::put_v(&mut *v_t_2, (adapters::port("immutable.Map", &[], "Map")?));
    }
    return Ok((adapters::lib_method("immutable.update", &[v_t_2.clone(), crate::lit!("children"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325_lambda_373, vec![v_data.clone()], "")], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:120#storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_internal: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_data = V::Undef;
    let v_data: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_data) };
    let mut v_t_2 = crate::rt::Lv::of(v_internal.clone());
    if !(truthy(&*v_t_2)) {
        crate::rt::put_v(&mut *v_t_2, (adapters::port("immutable.Map", &[], "Map")?));
    }
    return Ok((adapters::lib_method("immutable.update", &[v_t_2.clone(), crate::lit!("children"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325_lambda_373, vec![v_data.clone()], "")], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_internal = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_action = V::Undef;
    let v_action: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_action) };
    let mut v_opt_2 = crate::rt::Lv::undef();
    if ((strict_eq(&v_internal, &V::Null)) || matches!(v_internal, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (adapters::lib_method("immutable.update", &[v_internal.clone(), crate::lit!("children"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326_lambda_374, vec![v_action.clone()], "")], "internal?.update")?));
    }
    return Ok(v_opt_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:140#storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut v_internal = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_action = V::Undef;
    let v_action: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_action) };
    let mut v_opt_2 = crate::rt::Lv::undef();
    if ((strict_eq(&v_internal, &V::Null)) || matches!(v_internal, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (adapters::lib_method("immutable.update", &[v_internal.clone(), crate::lit!("children"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326_lambda_374, vec![v_action.clone()], "")], "internal?.update")?));
    }
    return Ok(v_opt_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// shouldDelete (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:74#shouldDelete
pub fn p_storeUpdater_shouldDelete(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let v_action = args.get(1).unwrap_or(&V::Undef);
    let mut v_opt_2 = crate::rt::Lv::undef();
    let mut v_opt_4 = crate::rt::Lv::undef();
    if ((strict_eq(v_action, &V::Null)) || truthy(&is_undefined(v_action))) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else if ((strict_eq(&member_lit(v_action, "schema")?, &V::Null)) || matches!(member_lit(v_action, "schema")?, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_2, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_2, (adapters::im_get(&(member_lit(v_action, "schema")?), &(crate::lit!("deleteOnEmpty")), "action?.schema?.get")?));
    }
    if ((strict_eq(v_action, &V::Null)) || truthy(&is_undefined(v_action))) {
        crate::rt::put_v(&mut *v_opt_4, V::Undef);
    } else if ((strict_eq(&member_lit(v_action, "schema")?, &V::Null)) || matches!(member_lit(v_action, "schema")?, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_4, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_4, (adapters::im_get(&(member_lit(v_action, "schema")?), &(crate::lit!("type")), "action?.schema?.get")?));
    }
    return Ok((p_UIStore_shouldDeleteOnEmpty(&[], &[(*v_value).clone(), (if (truthy(&*v_opt_2)) { v_opt_2.clone() } else { (if ((strict_eq(v_action, &V::Null)) || truthy(&is_undefined(v_action))) { V::Undef } else { member_lit(v_action, "required")? }) }), v_opt_4.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_value = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_action = V::Undef;
    let v_action: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_action) };
    if matches!(v_value, V::Undef) {
        crate::rt::put_v(&mut v_value, (adapters::port("immutable.Map", &[], "Map")?));
    }
    let mut v_t_3 = crate::rt::Lv::of(v_value.clone());
    if !(truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.Map", &[], "Map")?));
    }
    return Ok((adapters::lib_method("immutable.update", &[v_t_3.clone(), crate::lit!("children"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327_lambda_375, vec![v_action.clone()], "")], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:163#storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut v_value = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_action = V::Undef;
    let v_action: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_action) };
    if matches!(v_value, V::Undef) {
        crate::rt::put_v(&mut v_value, (adapters::port("immutable.Map", &[], "Map")?));
    }
    let mut v_t_3 = crate::rt::Lv::of(v_value.clone());
    if !(truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, (adapters::port("immutable.Map", &[], "Map")?));
    }
    return Ok((adapters::lib_method("immutable.update", &[v_t_3.clone(), crate::lit!("children"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327_lambda_375, vec![v_action.clone()], "")], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of storeUpdater_updateScopedData (&V, &V, &V, &V, &std::rc::Rc<str>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_storeUpdater_updateScopedData(bound: &[V], a_0: &V, a_1: &V, a_2: &V, a_3: &V, a_4: &std::rc::Rc<str>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_storeUpdater_updateScopedData(bound, a_0, a_1, a_2, a_3, a_4)); }
    let ao_typed_args = [a_0.clone(), a_1.clone(), a_2.clone(), a_3.clone(), V::Str(a_4.clone())];
    let args: &[V] = &ao_typed_args;
    let mut v_store = arg(args, 0);
    let v_scopes = args.get(1).unwrap_or(&V::Undef);
    let v_storeKeys = args.get(2).unwrap_or(&V::Undef);
    let v_data = args.get(3).unwrap_or(&V::Undef);
    let v_op = args.get(4).unwrap_or(&V::Undef);
    if (truthy(&(method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("value")], false, false, "scopes.includes")?))) {
        v_store = (p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), (*v_storeKeys).clone(), member_lit(v_data, "value")?, (*v_op).clone()])?);
    }
    if (truthy(&(method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("internal")], false, false, "scopes.includes")?))) {
        v_store = (p_scopeUpdaterInternals_scopeUpdaterInternals(&[], &[v_store.clone(), (*v_storeKeys).clone(), member_lit(v_data, "internal")?, (*v_op).clone()])?);
    }
    if (truthy(&(method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("valid")], false, false, "scopes.includes")?))) {
        v_store = (p_scopeUpdaterValidity_scopeUpdaterValidity(&[], &[v_store.clone(), (*v_storeKeys).clone(), member_lit(v_data, "valid")?, (*v_op).clone()])?);
    }
    if (truthy(&(method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("meta")], false, false, "scopes.includes")?))) {
        v_store = (adapters::lib_method("immutable.set", &[v_store.clone(), crate::lit!("meta"), member_lit(v_data, "meta")?], "store.set")?);
    }
    return Ok(v_store.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// updateScopedData (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:48#updateScopedData
pub fn p_storeUpdater_updateScopedData(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let v_scopes = args.get(1).unwrap_or(&V::Undef);
    let v_storeKeys = args.get(2).unwrap_or(&V::Undef);
    let v_data = args.get(3).unwrap_or(&V::Undef);
    let v_op = args.get(4).unwrap_or(&V::Undef);
    if (truthy(&(method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("value")], false, false, "scopes.includes")?))) {
        v_store = (p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), (*v_storeKeys).clone(), member_lit(v_data, "value")?, (*v_op).clone()])?);
    }
    if (truthy(&(method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("internal")], false, false, "scopes.includes")?))) {
        v_store = (p_scopeUpdaterInternals_scopeUpdaterInternals(&[], &[v_store.clone(), (*v_storeKeys).clone(), member_lit(v_data, "internal")?, (*v_op).clone()])?);
    }
    if (truthy(&(method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("valid")], false, false, "scopes.includes")?))) {
        v_store = (p_scopeUpdaterValidity_scopeUpdaterValidity(&[], &[v_store.clone(), (*v_storeKeys).clone(), member_lit(v_data, "valid")?, (*v_op).clone()])?);
    }
    if (truthy(&(method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("meta")], false, false, "scopes.includes")?))) {
        v_store = (adapters::lib_method("immutable.set", &[v_store.clone(), crate::lit!("meta"), member_lit(v_data, "meta")?], "store.set")?);
    }
    return Ok(v_store.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of storeUpdater_storeActionHandlersMap_value_lambda_232_lambda_328 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_storeUpdater_storeActionHandlersMap_value_lambda_232_lambda_328(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_storeUpdater_storeActionHandlersMap_value_lambda_232_lambda_328(bound, a_0)); }
    let v_s: &V = a_0;
    return Ok((match v_s { V::Str(value) => V::Bool(value.as_ref() != "value"), _ => V::Bool(!strict_eq(v_s, &crate::lit!("value"))) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// storeUpdater_storeActionHandlersMap_value_lambda_232_lambda_328 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:191#storeUpdater_storeActionHandlersMap_value_lambda_232_lambda_328
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_232_lambda_328(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_storeUpdater_storeActionHandlersMap_value_lambda_232_lambda_328(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_s = args.get(0).unwrap_or(&V::Undef);
    return Ok((match v_s { V::Str(value) => V::Bool(value.as_ref() != "value"), _ => V::Bool(!strict_eq(v_s, &crate::lit!("value"))) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of storeUpdater_storeActionHandlersMap_value_lambda_233_lambda_329 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_storeUpdater_storeActionHandlersMap_value_lambda_233_lambda_329(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_storeUpdater_storeActionHandlersMap_value_lambda_233_lambda_329(bound, a_0)); }
    let v_s: &V = a_0;
    return Ok((match v_s { V::Str(value) => V::Bool(value.as_ref() != "value"), _ => V::Bool(!strict_eq(v_s, &crate::lit!("value"))) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// storeUpdater_storeActionHandlersMap_value_lambda_233_lambda_329 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:218#storeUpdater_storeActionHandlersMap_value_lambda_233_lambda_329
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_233_lambda_329(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_storeUpdater_storeActionHandlersMap_value_lambda_233_lambda_329(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_s = args.get(0).unwrap_or(&V::Undef);
    return Ok((match v_s { V::Str(value) => V::Bool(value.as_ref() != "value"), _ => V::Bool(!strict_eq(v_s, &crate::lit!("value"))) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DependentHandler_DependentRenderer_lambda_247_lambda_332 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DependentHandler_DependentRenderer_lambda_247_lambda_332(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DependentHandler_DependentRenderer_lambda_247_lambda_332(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_key: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_dependencies = V::Undef;
    let v_dependencies: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_dependencies) };
    let mut ao_h_dependentSchemas = V::Undef;
    let v_dependentSchemas: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_dependentSchemas) };
    let mut ao_h_dependentRequired = V::Undef;
    let v_dependentRequired: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_dependentRequired) };
    let mut ao_h_currentValues = V::Undef;
    let v_currentValues: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_currentValues) };
    let mut ao_h_scope_2 = V::Undef;
    let v_scope_2: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_scope_2) };
    let mut v_t_2 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_r_12 = crate::rt::Lv::undef();
    let mut v_r_13 = crate::rt::Lv::undef();
    let mut v_t_16 = crate::rt::Lv::undef();
    let mut v_t_19 = crate::rt::Lv::undef();
    let mut v_currentRequired = crate::rt::Lv::undef();
    let mut v_port_21 = crate::rt::Lv::undef();
    let mut v_port_22 = crate::rt::Lv::undef();
    let mut v_port_23 = crate::rt::Lv::undef();
    let mut v_port_24 = crate::rt::Lv::undef();
    if (truthy(&v_dependencies)) {
        crate::rt::put_v(&mut *v_t_2, (adapters::im_get(&v_dependencies, &v_key, "dependencies.get")?));
    } else {
        crate::rt::put_v(&mut *v_t_2, V::Undef);
    }
    let mut v_key_dependencies = crate::rt::Lv::of(v_t_2.clone());
    if (truthy(&v_dependentSchemas)) {
        crate::rt::put_v(&mut *v_t_4, (adapters::im_get(&v_dependentSchemas, &v_key, "dependentSchemas.get")?));
    } else {
        crate::rt::put_v(&mut *v_t_4, V::Undef);
    }
    let mut v_key_dependentSchemas = crate::rt::Lv::of(v_t_4.clone());
    if (truthy(&v_dependentRequired)) {
        crate::rt::put_v(&mut *v_t_6, (adapters::im_get(&v_dependentRequired, &v_key, "dependentRequired.get")?));
    } else {
        crate::rt::put_v(&mut *v_t_6, V::Undef);
    }
    let mut v_key_dependentRequired = crate::rt::Lv::of(v_t_6.clone());
    if truthy(&not(&is_undefined(&(adapters::im_get(&v_currentValues, &v_key, "currentValues.get")?)))) {
        crate::rt::put_v(&mut *v_t_10, (adapters::is_map_of(&*v_key_dependencies)?));
        if !(truthy(&*v_t_10)) {
            crate::rt::put_v(&mut *v_t_10, (adapters::is_map_of(&*v_key_dependentSchemas)?));
        }
        if (truthy(&*v_t_10)) {
            if (truthy(&(adapters::is_map_of(&*v_key_dependencies)?))) {
                crate::rt::put_v(&mut *v_r_12, p_mergeSchema_mergeSchema(&[], &[member_lit(&v_scope_2, "parsedSchema")?, v_key_dependencies.clone()])?);
                let _ = put(&v_scope_2, &crate::lit!("parsedSchema"), v_r_12.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_r_13, p_mergeSchema_mergeSchema(&[], &[member_lit(&v_scope_2, "parsedSchema")?, v_key_dependentSchemas.clone()])?);
                let _ = put(&v_scope_2, &crate::lit!("parsedSchema"), v_r_13.clone()).map(|_| V::Null)?;
            }
        }
        crate::rt::put_v(&mut *v_t_16, (adapters::is_list_of(&*v_key_dependencies)?));
        if !(truthy(&*v_t_16)) {
            crate::rt::put_v(&mut *v_t_16, (adapters::is_list_of(&*v_key_dependentRequired)?));
        }
        if (truthy(&*v_t_16)) {
            crate::rt::put_v(&mut *v_t_19, (adapters::im_get_slot(&(member_lit(&v_scope_2, "parsedSchema")?), crate::slot!("required"), &crate::lit!("required"), "parsedSchema.get")?));
            if !(truthy(&*v_t_19)) {
                crate::rt::put_v(&mut *v_t_19, (adapters::port("immutable.List", &[], "List")?));
            }
            crate::rt::put_v(&mut *v_currentRequired, v_t_19.clone());
            if (truthy(&(adapters::is_list_of(&*v_key_dependencies)?))) {
                crate::rt::put_v(&mut *v_port_21, adapters::lib_method("immutable.concat", &[v_currentRequired.clone(), v_key_dependencies.clone()], "currentRequired.concat")?);
                crate::rt::put_v(&mut *v_port_22, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "parsedSchema")?, crate::lit!("required"), v_port_21.clone()], "parsedSchema.set")?);
                let _ = put(&v_scope_2, &crate::lit!("parsedSchema"), v_port_22.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_port_23, adapters::lib_method("immutable.concat", &[v_currentRequired.clone(), v_key_dependentRequired.clone()], "currentRequired.concat")?);
                crate::rt::put_v(&mut *v_port_24, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "parsedSchema")?, crate::lit!("required"), v_port_23.clone()], "parsedSchema.set")?);
                let _ = put(&v_scope_2, &crate::lit!("parsedSchema"), v_port_24.clone()).map(|_| V::Null)?;
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DependentHandler_DependentRenderer_lambda_247_lambda_332 (packages/react/src/DependentHandler/DependentHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DependentHandler/DependentHandler.tsx:21#DependentHandler_DependentRenderer_lambda_247_lambda_332
pub fn p_DependentHandler_DependentRenderer_lambda_247_lambda_332(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_key: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_dependencies = V::Undef;
    let v_dependencies: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_dependencies) };
    let mut ao_h_dependentSchemas = V::Undef;
    let v_dependentSchemas: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_dependentSchemas) };
    let mut ao_h_dependentRequired = V::Undef;
    let v_dependentRequired: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_dependentRequired) };
    let mut ao_h_currentValues = V::Undef;
    let v_currentValues: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_currentValues) };
    let mut ao_h_scope_2 = V::Undef;
    let v_scope_2: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_scope_2) };
    let mut v_t_2 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_r_12 = crate::rt::Lv::undef();
    let mut v_r_13 = crate::rt::Lv::undef();
    let mut v_t_16 = crate::rt::Lv::undef();
    let mut v_t_19 = crate::rt::Lv::undef();
    let mut v_currentRequired = crate::rt::Lv::undef();
    let mut v_port_21 = crate::rt::Lv::undef();
    let mut v_port_22 = crate::rt::Lv::undef();
    let mut v_port_23 = crate::rt::Lv::undef();
    let mut v_port_24 = crate::rt::Lv::undef();
    if (truthy(&v_dependencies)) {
        crate::rt::put_v(&mut *v_t_2, (adapters::im_get(&v_dependencies, &v_key, "dependencies.get")?));
    } else {
        crate::rt::put_v(&mut *v_t_2, V::Undef);
    }
    let mut v_key_dependencies = crate::rt::Lv::of(v_t_2.clone());
    if (truthy(&v_dependentSchemas)) {
        crate::rt::put_v(&mut *v_t_4, (adapters::im_get(&v_dependentSchemas, &v_key, "dependentSchemas.get")?));
    } else {
        crate::rt::put_v(&mut *v_t_4, V::Undef);
    }
    let mut v_key_dependentSchemas = crate::rt::Lv::of(v_t_4.clone());
    if (truthy(&v_dependentRequired)) {
        crate::rt::put_v(&mut *v_t_6, (adapters::im_get(&v_dependentRequired, &v_key, "dependentRequired.get")?));
    } else {
        crate::rt::put_v(&mut *v_t_6, V::Undef);
    }
    let mut v_key_dependentRequired = crate::rt::Lv::of(v_t_6.clone());
    if truthy(&not(&is_undefined(&(adapters::im_get(&v_currentValues, &v_key, "currentValues.get")?)))) {
        crate::rt::put_v(&mut *v_t_10, (adapters::is_map_of(&*v_key_dependencies)?));
        if !(truthy(&*v_t_10)) {
            crate::rt::put_v(&mut *v_t_10, (adapters::is_map_of(&*v_key_dependentSchemas)?));
        }
        if (truthy(&*v_t_10)) {
            if (truthy(&(adapters::is_map_of(&*v_key_dependencies)?))) {
                crate::rt::put_v(&mut *v_r_12, p_mergeSchema_mergeSchema(&[], &[member_lit(&v_scope_2, "parsedSchema")?, v_key_dependencies.clone()])?);
                let _ = put(&v_scope_2, &crate::lit!("parsedSchema"), v_r_12.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_r_13, p_mergeSchema_mergeSchema(&[], &[member_lit(&v_scope_2, "parsedSchema")?, v_key_dependentSchemas.clone()])?);
                let _ = put(&v_scope_2, &crate::lit!("parsedSchema"), v_r_13.clone()).map(|_| V::Null)?;
            }
        }
        crate::rt::put_v(&mut *v_t_16, (adapters::is_list_of(&*v_key_dependencies)?));
        if !(truthy(&*v_t_16)) {
            crate::rt::put_v(&mut *v_t_16, (adapters::is_list_of(&*v_key_dependentRequired)?));
        }
        if (truthy(&*v_t_16)) {
            crate::rt::put_v(&mut *v_t_19, (adapters::im_get_slot(&(member_lit(&v_scope_2, "parsedSchema")?), crate::slot!("required"), &crate::lit!("required"), "parsedSchema.get")?));
            if !(truthy(&*v_t_19)) {
                crate::rt::put_v(&mut *v_t_19, (adapters::port("immutable.List", &[], "List")?));
            }
            crate::rt::put_v(&mut *v_currentRequired, v_t_19.clone());
            if (truthy(&(adapters::is_list_of(&*v_key_dependencies)?))) {
                crate::rt::put_v(&mut *v_port_21, adapters::lib_method("immutable.concat", &[v_currentRequired.clone(), v_key_dependencies.clone()], "currentRequired.concat")?);
                crate::rt::put_v(&mut *v_port_22, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "parsedSchema")?, crate::lit!("required"), v_port_21.clone()], "parsedSchema.set")?);
                let _ = put(&v_scope_2, &crate::lit!("parsedSchema"), v_port_22.clone()).map(|_| V::Null)?;
            } else {
                crate::rt::put_v(&mut *v_port_23, adapters::lib_method("immutable.concat", &[v_currentRequired.clone(), v_key_dependentRequired.clone()], "currentRequired.concat")?);
                crate::rt::put_v(&mut *v_port_24, adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "parsedSchema")?, crate::lit!("required"), v_port_23.clone()], "parsedSchema.set")?);
                let _ = put(&v_scope_2, &crate::lit!("parsedSchema"), v_port_24.clone()).map(|_| V::Null)?;
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of parseRefs_handleResolve_lambda_333 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_parseRefs_handleResolve_lambda_333(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_parseRefs_handleResolve_lambda_333(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_subSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_context = V::Undef;
    let v_context: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_context) };
    let mut ao_h_keywords = V::Undef;
    let v_keywords: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_keywords) };
    let mut ao_h_keyword = V::Undef;
    let v_keyword: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_keyword) };
    let mut ao_h_recursive = V::Undef;
    let v_recursive: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_recursive) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_scope_1) };
    let mut v_res = crate::rt::Lv::undef();
    let mut v_t_1 = crate::rt::Lv::of(member(&v_keywords, &v_keyword)?);
    let mut v_r_2 = crate::rt::Lv::of(p_parseRefs_parseRefs(&[], &[v_subSchema.clone(), v_context.clone(), (if (truthy(&*v_t_1)) { v_t_1.clone() } else { v_recursive.clone() }), member_lit(&v_scope_1, "pending")?])?);
    if (kind_is(&*v_r_2, "error")) {
        return Ok(v_r_2.clone());
    } else {
        crate::rt::put_v(&mut *v_res, v_r_2.clone());
        let _ = put(&v_scope_1, &crate::lit!("pending"), member_lit(&*v_res, "pending")?).map(|_| V::Null)?;
        return Ok(member_lit(&*v_res, "schema")?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// parseRefs_handleResolve_lambda_333 (packages/react/src/ReferencingHandler/parseRefs.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:38#parseRefs_handleResolve_lambda_333
pub fn p_parseRefs_handleResolve_lambda_333(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_subSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_context = V::Undef;
    let v_context: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_context) };
    let mut ao_h_keywords = V::Undef;
    let v_keywords: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_keywords) };
    let mut ao_h_keyword = V::Undef;
    let v_keyword: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_keyword) };
    let mut ao_h_recursive = V::Undef;
    let v_recursive: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_recursive) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_scope_1) };
    let mut v_res = crate::rt::Lv::undef();
    let mut v_t_1 = crate::rt::Lv::of(member(&v_keywords, &v_keyword)?);
    let mut v_r_2 = crate::rt::Lv::of(p_parseRefs_parseRefs(&[], &[v_subSchema.clone(), v_context.clone(), (if (truthy(&*v_t_1)) { v_t_1.clone() } else { v_recursive.clone() }), member_lit(&v_scope_1, "pending")?])?);
    if (kind_is(&*v_r_2, "error")) {
        return Ok(v_r_2.clone());
    } else {
        crate::rt::put_v(&mut *v_res, v_r_2.clone());
        let _ = put(&v_scope_1, &crate::lit!("pending"), member_lit(&*v_res, "pending")?).map(|_| V::Null)?;
        return Ok(member_lit(&*v_res, "schema")?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useSchemaRef_useSchemaRef_lambda_84_lambda_253_lambda_334 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useSchemaRef_useSchemaRef_lambda_84_lambda_253_lambda_334(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useSchemaRef_useSchemaRef_lambda_84_lambda_253_lambda_334(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_versions = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let v_refId: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_loadSchema = V::Undef;
    let v_loadSchema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_loadSchema) };
    let mut ao_h_rootId = V::Undef;
    let v_rootId: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_rootId) };
    let mut v_opt_3 = crate::rt::Lv::undef();
    if ((strict_eq(&v_versions, &V::Null)) || matches!(v_versions, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_3, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_3, (method_call(&v_versions, &crate::lit!("toArray"), &[], true, false, "versions?.toArray")?));
    }
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_loadSchema, &[v_refId.clone(), v_rootId.clone(), v_opt_3.clone()], "loadSchema")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useSchemaRef_useSchemaRef_lambda_84_lambda_253_lambda_334 (packages/react/src/ReferencingHandler/useSchemaRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/useSchemaRef.ts:38#useSchemaRef_useSchemaRef_lambda_84_lambda_253_lambda_334
pub fn p_useSchemaRef_useSchemaRef_lambda_84_lambda_253_lambda_334(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut v_versions = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let v_refId: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_loadSchema = V::Undef;
    let v_loadSchema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_loadSchema) };
    let mut ao_h_rootId = V::Undef;
    let v_rootId: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_rootId) };
    let mut v_opt_3 = crate::rt::Lv::undef();
    if ((strict_eq(&v_versions, &V::Null)) || matches!(v_versions, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_3, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_3, (method_call(&v_versions, &crate::lit!("toArray"), &[], true, false, "versions?.toArray")?));
    }
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_loadSchema, &[v_refId.clone(), v_rootId.clone(), v_opt_3.clone()], "loadSchema")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of storeUpdater_getSelf (&V, &std::rc::Rc<str>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_storeUpdater_getSelf(bound: &[V], a_0: &V, a_1: &std::rc::Rc<str>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_storeUpdater_getSelf(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), V::Str(a_1.clone())];
    let args: &[V] = &ao_typed_args;
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let mut v_selfKey = arg(args, 1);
    if matches!(v_selfKey, V::Undef) {
        crate::rt::put_v(&mut v_selfKey, crate::lit!("self"));
    }
    if (truthy(&(adapters::is_map_of(&(*v_value))?))) {
        return Ok((adapters::im_get(&(*v_value), &v_selfKey, "value.get")?));
    } else {
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// getSelf (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:41#getSelf
pub fn p_storeUpdater_getSelf(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let mut v_selfKey = arg(args, 1);
    if matches!(v_selfKey, V::Undef) {
        crate::rt::put_v(&mut v_selfKey, crate::lit!("self"));
    }
    if (truthy(&(adapters::is_map_of(&(*v_value))?))) {
        return Ok((adapters::im_get(&(*v_value), &v_selfKey, "value.get")?));
    } else {
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325_lambda_373 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325_lambda_373(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325_lambda_373(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_internalInternals = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_data = V::Undef;
    let v_data: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_data) };
    if matches!(v_internalInternals, V::Undef) {
        crate::rt::put_v(&mut v_internalInternals, (adapters::port("immutable.List", &[], "List")?));
    }
    let mut v_port_3 = crate::rt::Lv::of(adapters::port("immutable.Map", &[obj_lit(vec![("self", (adapters::port("immutable.Map", &[obj_lit(vec![("defaultHandled", V::Bool(true))])], "Map")?))])], "Map")?);
    return Ok((adapters::lib_method("immutable.set", &[v_internalInternals.clone(), arith("sub", &member_lit(&member_lit(&v_data, "value")?, "size")?, &n(1.0_f64))?, v_port_3.clone()], "internalInternals.set")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325_lambda_373 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:121#storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325_lambda_373
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325_lambda_373(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut v_internalInternals = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_data = V::Undef;
    let v_data: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_data) };
    if matches!(v_internalInternals, V::Undef) {
        crate::rt::put_v(&mut v_internalInternals, (adapters::port("immutable.List", &[], "List")?));
    }
    let mut v_port_3 = crate::rt::Lv::of(adapters::port("immutable.Map", &[obj_lit(vec![("self", (adapters::port("immutable.Map", &[obj_lit(vec![("defaultHandled", V::Bool(true))])], "Map")?))])], "Map")?);
    return Ok((adapters::lib_method("immutable.set", &[v_internalInternals.clone(), arith("sub", &member_lit(&member_lit(&v_data, "value")?, "size")?, &n(1.0_f64))?, v_port_3.clone()], "internalInternals.set")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326_lambda_374 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326_lambda_374(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326_lambda_374(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_internalInternals = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_action = V::Undef;
    let v_action: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_action) };
    if matches!(v_internalInternals, V::Undef) {
        crate::rt::put_v(&mut v_internalInternals, (adapters::port("immutable.List", &[], "List")?));
    }
    return Ok((adapters::lib_method("immutable.splice", &[v_internalInternals.clone(), member_lit(&v_action, "index")?, n(1.0_f64)], "internalInternals.splice")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326_lambda_374 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:140#storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326_lambda_374
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326_lambda_374(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut v_internalInternals = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_action = V::Undef;
    let v_action: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_action) };
    if matches!(v_internalInternals, V::Undef) {
        crate::rt::put_v(&mut v_internalInternals, (adapters::port("immutable.List", &[], "List")?));
    }
    return Ok((adapters::lib_method("immutable.splice", &[v_internalInternals.clone(), member_lit(&v_action, "index")?, n(1.0_f64)], "internalInternals.splice")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327_lambda_375 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327_lambda_375(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327_lambda_375(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_internalInternals = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_action = V::Undef;
    let v_action: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_action) };
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    if matches!(v_internalInternals, V::Undef) {
        crate::rt::put_v(&mut v_internalInternals, (adapters::port("immutable.List", &[], "List")?));
    }
    if truthy(&compare("lt", &arith("sub", &member_lit(&v_internalInternals, "size")?, &n(1.0_f64))?, &member_lit(&v_action, "toIndex")?)?) {
        crate::rt::put_v(&mut *v_t_5, (adapters::lib_method("immutable.set", &[v_internalInternals.clone(), member_lit(&v_action, "toIndex")?, V::Undef], "internalInternals.set")?));
    } else {
        if truthy(&compare("lt", &arith("sub", &member_lit(&v_internalInternals, "size")?, &n(1.0_f64))?, &member_lit(&v_action, "fromIndex")?)?) {
            crate::rt::put_v(&mut *v_t_4, (adapters::lib_method("immutable.set", &[v_internalInternals.clone(), member_lit(&v_action, "fromIndex")?, V::Undef], "internalInternals.set")?));
        } else {
            crate::rt::put_v(&mut *v_t_4, v_internalInternals.clone());
        }
        crate::rt::put_v(&mut *v_t_5, v_t_4.clone());
    }
    return Ok((p_moveItem_moveItem(&[], &[v_t_5.clone(), member_lit(&v_action, "fromIndex")?, member_lit(&v_action, "toIndex")?])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327_lambda_375 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:164#storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327_lambda_375
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327_lambda_375(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut v_internalInternals = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_action = V::Undef;
    let v_action: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_action) };
    let mut v_t_5 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    if matches!(v_internalInternals, V::Undef) {
        crate::rt::put_v(&mut v_internalInternals, (adapters::port("immutable.List", &[], "List")?));
    }
    if truthy(&compare("lt", &arith("sub", &member_lit(&v_internalInternals, "size")?, &n(1.0_f64))?, &member_lit(&v_action, "toIndex")?)?) {
        crate::rt::put_v(&mut *v_t_5, (adapters::lib_method("immutable.set", &[v_internalInternals.clone(), member_lit(&v_action, "toIndex")?, V::Undef], "internalInternals.set")?));
    } else {
        if truthy(&compare("lt", &arith("sub", &member_lit(&v_internalInternals, "size")?, &n(1.0_f64))?, &member_lit(&v_action, "fromIndex")?)?) {
            crate::rt::put_v(&mut *v_t_4, (adapters::lib_method("immutable.set", &[v_internalInternals.clone(), member_lit(&v_action, "fromIndex")?, V::Undef], "internalInternals.set")?));
        } else {
            crate::rt::put_v(&mut *v_t_4, v_internalInternals.clone());
        }
        crate::rt::put_v(&mut *v_t_5, v_t_4.clone());
    }
    return Ok((p_moveItem_moveItem(&[], &[v_t_5.clone(), member_lit(&v_action, "fromIndex")?, member_lit(&v_action, "toIndex")?])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// PROGRESS_NONE (made once)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:10#PROGRESS_NONE (made once)
pub fn p_UIApi_PROGRESS_NONE_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_UIApi_PROGRESS_NONE_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_UIApi_PROGRESS_NONE_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIApi_PROGRESS_NONE_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIApi_PROGRESS_NONE_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("UIApi_PROGRESS_NONE_value"), V::Bool(false)).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIApi_PROGRESS_NONE_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// PROGRESS_START (made once)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:14#PROGRESS_START (made once)
pub fn p_UIApi_PROGRESS_START_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_UIApi_PROGRESS_START_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_UIApi_PROGRESS_START_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIApi_PROGRESS_START_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIApi_PROGRESS_START_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("UIApi_PROGRESS_START_value"), crate::lit!("start")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIApi_PROGRESS_START_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// PROGRESS_DONE (made once)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:18#PROGRESS_DONE (made once)
pub fn p_UIApi_PROGRESS_DONE_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_UIApi_PROGRESS_DONE_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_UIApi_PROGRESS_DONE_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIApi_PROGRESS_DONE_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIApi_PROGRESS_DONE_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("UIApi_PROGRESS_DONE_value"), V::Bool(true)).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIApi_PROGRESS_DONE_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// PROGRESS_ERROR (made once)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:22#PROGRESS_ERROR (made once)
pub fn p_UIApi_PROGRESS_ERROR_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_UIApi_PROGRESS_ERROR_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_UIApi_PROGRESS_ERROR_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIApi_PROGRESS_ERROR_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIApi_PROGRESS_ERROR_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("UIApi_PROGRESS_ERROR_value"), crate::lit!("error")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIApi_PROGRESS_ERROR_value"))?);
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
        "UIMeta_UIMetaProvider" => Some((p_UIMeta_UIMetaProvider as ProcFn, &["arg_0"])),
        "UIStoreProvider_UIStoreProvider" => Some((p_UIStoreProvider_UIStoreProvider as ProcFn, &["arg_0"])),
        "WidgetEngine_WidgetEngine" => Some((p_WidgetEngine_WidgetEngine as ProcFn, &["props"])),
        "applyWidgetEngine_applyWidgetEngine" => Some((p_applyWidgetEngine_applyWidgetEngine as ProcFn, &["CustomWidget"])),
        "applyWidgetEngine_injectWidgetEngine" => Some((p_applyWidgetEngine_injectWidgetEngine as ProcFn, &["Wrapper", "CustomWidget"])),
        "ExtractStorePlugin_ExtractStorePlugin_value" => Some((p_ExtractStorePlugin_ExtractStorePlugin_value as ProcFn, &[])),
        "NoWidget_NoWidget" => Some((p_NoWidget_NoWidget as ProcFn, &["arg_0"])),
        "SchemaResourceProvider_SchemaResourceProviderBase" => Some((p_SchemaResourceProvider_SchemaResourceProviderBase as ProcFn, &["props"])),
        "SchemaResourceProvider_SchemaResourceProvider_value" => Some((p_SchemaResourceProvider_SchemaResourceProvider_value as ProcFn, &[])),
        "SchemaResourceProvider_useSchemaResource" => Some((p_SchemaResourceProvider_useSchemaResource as ProcFn, &[])),
        "buildScopeTree_buildScopeTree" => Some((p_buildScopeTree_buildScopeTree as ProcFn, &["storeKeys", "root", "onMiss", "onMissWrapper"])),
        "buildTree_buildTree" => Some((p_buildTree_buildTree as ProcFn, &["storeKeys", "root", "onMiss"])),
        "storeBuildScopeTree_storeBuildScopeTree" => Some((p_storeBuildScopeTree_storeBuildScopeTree as ProcFn, &["storeKeys", "scope", "store", "onMiss", "onMissWrapper"])),
        "scopeUpdaterInternals_scopeUpdaterInternals" => Some((p_scopeUpdaterInternals_scopeUpdaterInternals as ProcFn, &["store", "storeKeys", "newValue", "op"])),
        "scopeUpdaterInternals_scopeUpdaterInternals2" => Some((p_scopeUpdaterInternals_scopeUpdaterInternals2 as ProcFn, &["store", "storeKeys", "op", "updater"])),
        "scopeUpdaterValidity_scopeUpdaterValidity" => Some((p_scopeUpdaterValidity_scopeUpdaterValidity as ProcFn, &["store", "storeKeys", "newValue", "op"])),
        "scopeUpdaterValues_scopeUpdaterValues" => Some((p_scopeUpdaterValues_scopeUpdaterValues as ProcFn, &["store", "storeKeys", "newValue", "op"])),
        "updateStoreScope_updateStoreScope" => Some((p_updateStoreScope_updateStoreScope as ProcFn, &["store", "scope", "storeKeys", "newValue"])),
        "storeUpdater_createActionsReducer" => Some((p_storeUpdater_createActionsReducer as ProcFn, &["handlersMap"])),
        "storeUpdater_storeUpdater_value" => Some((p_storeUpdater_storeUpdater_value as ProcFn, &[])),
        "Translate_Translate" => Some((p_Translate_Translate as ProcFn, &["arg_0"])),
        "TranslateTitle_TranslateTitle" => Some((p_TranslateTitle_TranslateTitle as ProcFn, &["arg_0"])),
        "UIApi_useProgress" => Some((p_UIApi_useProgress as ProcFn, &[])),
        "UIApi_UIApiContext_value" => Some((p_UIApi_UIApiContext_value as ProcFn, &[])),
        "UIApi_useUIApi" => Some((p_UIApi_useUIApi as ProcFn, &[])),
        "UIApi_schemaLocalCachePath_value" => Some((p_UIApi_schemaLocalCachePath_value as ProcFn, &[])),
        "UIApi_isLoaded" => Some((p_UIApi_isLoaded as ProcFn, &["schemas", "ref", "version"])),
        "UIApi_UIApiProvider" => Some((p_UIApi_UIApiProvider as ProcFn, &["arg_0"])),
        "UIMeta_useUIMeta" => Some((p_UIMeta_useUIMeta as ProcFn, &[])),
        "extractValidity_extractValidity" => Some((p_extractValidity_extractValidity as ProcFn, &["Component"])),
        "extractValue_extractValue" => Some((p_extractValue_extractValue as ProcFn, &["Component"])),
        "getValues_getValues" => Some((p_getValues_getValues as ProcFn, &["storeKeys", "store"])),
        "getValues_doExtractValues_value" => Some((p_getValues_doExtractValues_value as ProcFn, &[])),
        "getValidity_getValidity" => Some((p_getValidity_getValidity as ProcFn, &["storeKeys", "validity"])),
        "getValidity_doExtractValidity_value" => Some((p_getValidity_doExtractValidity_value as ProcFn, &[])),
        "UIStore_UIStore_value" => Some((p_UIStore_UIStore_value as ProcFn, &[])),
        "UIStore_createStore" => Some((p_UIStore_createStore as ProcFn, &["values"])),
        "UIStore_createEmptyStore" => Some((p_UIStore_createEmptyStore as ProcFn, &["type"])),
        "UIStore_prependKey" => Some((p_UIStore_prependKey as ProcFn, &["storeKeys", "key"])),
        "UIStore_shouldDeleteOnEmpty" => Some((p_UIStore_shouldDeleteOnEmpty as ProcFn, &["value", "force", "type"])),
        "UIStore_addNestKey" => Some((p_UIStore_addNestKey as ProcFn, &["storeKeysNestedKey", "storeKeys"])),
        "UIStoreProvider_UIConfigProvider" => Some((p_UIStoreProvider_UIConfigProvider as ProcFn, &["arg_0"])),
        "UIStoreProvider_useUIStore" => Some((p_UIStoreProvider_useUIStore as ProcFn, &[])),
        "UIStoreProvider_useUIConfig" => Some((p_UIStoreProvider_useUIConfig as ProcFn, &[])),
        "UIStoreActions_isAffectingValue" => Some((p_UIStoreActions_isAffectingValue as ProcFn, &["action"])),
        "UIStoreActionsProvider_UIStoreActionsProvider" => Some((p_UIStoreActionsProvider_UIStoreActionsProvider as ProcFn, &["arg_0"])),
        "UIStoreActionsProvider_useUIStoreActions" => Some((p_UIStoreActionsProvider_useUIStoreActions as ProcFn, &[])),
        "memo_memo" => Some((p_memo_memo as ProcFn, &["Component"])),
        "getDisplayName_getDisplayName" => Some((p_getDisplayName_getDisplayName as ProcFn, &["WrappedComponent"])),
        "useDebounceValue_useDebounceValue" => Some((p_useDebounceValue_useDebounceValue as ProcFn, &["value", "debounceTime", "setter"])),
        "useImmutable_useImmutable" => Some((p_useImmutable_useImmutable as ProcFn, &["value"])),
        "useMemoObject_useMemoObject" => Some((p_useMemoObject_useMemoObject as ProcFn, &["currentObject"])),
        "useMemoWithObject_useMemoWithObject" => Some((p_useMemoWithObject_useMemoWithObject as ProcFn, &["factory", "dependencyObject"])),
        "ValidityReporter_ValidityReporter" => Some((p_ValidityReporter_ValidityReporter as ProcFn, &["props"])),
        "NextPlugin_useNext" => Some((p_NextPlugin_useNext as ProcFn, &["WidgetRenderer", "widgetPlugins"])),
        "NextPlugin_makeNext" => Some((p_NextPlugin_makeNext as ProcFn, &["WidgetRenderer", "widgetPlugins"])),
        "NextPlugin_NextPlugin" => Some((p_NextPlugin_NextPlugin as ProcFn, &["props"])),
        "NextPlugin_NextPluginMemo_value" => Some((p_NextPlugin_NextPluginMemo_value as ProcFn, &[])),
        "WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_static_getDerivedStateFromError" => Some((p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_static_getDerivedStateFromError as ProcFn, &["error_"])),
        "WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_componentDidCatch" => Some((p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_componentDidCatch as ProcFn, &["this", "error_", "info"])),
        "WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_render" => Some((p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_render as ProcFn, &["this"])),
        "WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_init" => Some((p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_init as ProcFn, &["this"])),
        "WidgetRenderer_WidgetRenderer" => Some((p_WidgetRenderer_WidgetRenderer as ProcFn, &["arg_0"])),
        "CombiningHandler_CombiningHandler" => Some((p_CombiningHandler_CombiningHandler as ProcFn, &["arg_0"])),
        "useSchemaCombine_handleSchemaCombine" => Some((p_useSchemaCombine_handleSchemaCombine as ProcFn, &["validate", "schema", "value"])),
        "useSchemaCombine_useSchemaCombine" => Some((p_useSchemaCombine_useSchemaCombine as ProcFn, &["validate", "schema", "value"])),
        "ConditionalHandler_ConditionalHandler" => Some((p_ConditionalHandler_ConditionalHandler as ProcFn, &["props"])),
        "handleIfElseThen_handleIfElseThen" => Some((p_handleIfElseThen_handleIfElseThen as ProcFn, &["schema", "value", "distSchema", "state"])),
        "DefaultHandler_DefaultHandler" => Some((p_DefaultHandler_DefaultHandler as ProcFn, &["props"])),
        "DependentHandler_DependentHandler" => Some((p_DependentHandler_DependentHandler as ProcFn, &["props"])),
        "InjectSplitSchemaPlugin_InjectSplitSchemaPlugin" => Some((p_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin as ProcFn, &["props"])),
        "ObjectRenderer_ObjectRendererBase" => Some((p_ObjectRenderer_ObjectRendererBase as ProcFn, &["arg_0"])),
        "ObjectRenderer_ObjectRenderer_value" => Some((p_ObjectRenderer_ObjectRenderer_value as ProcFn, &[])),
        "parseRefs_parseRefs" => Some((p_parseRefs_parseRefs as ProcFn, &["schema", "context", "recursive", "pending"])),
        "ReferencingHandler_ReferencingHandler" => Some((p_ReferencingHandler_ReferencingHandler as ProcFn, &["arg_0"])),
        "resolveRef_SchemaRefPending_init" => Some((p_resolveRef_SchemaRefPending_init as ProcFn, &["this"])),
        "resolveRef_resolveRef" => Some((p_resolveRef_resolveRef as ProcFn, &["ref", "context", "schemaVersion"])),
        "schemaRefUtils_isRelUrl" => Some((p_schemaRefUtils_isRelUrl as ProcFn, &["schemaRef"])),
        "schemaRefUtils_getFragmentFromUrl" => Some((p_schemaRefUtils_getFragmentFromUrl as ProcFn, &["url"])),
        "schemaRefUtils_getCleanRefUrl" => Some((p_schemaRefUtils_getCleanRefUrl as ProcFn, &["schemaRef"])),
        "schemaRefUtils_makeUrlFromRef" => Some((p_schemaRefUtils_makeUrlFromRef as ProcFn, &["schemaRef", "id"])),
        "useSchemaNetworkRef_useSchemaNetworkRef" => Some((p_useSchemaNetworkRef_useSchemaNetworkRef as ProcFn, &[])),
        "useSchemaRef_useSchemaRef" => Some((p_useSchemaRef_useSchemaRef as ProcFn, &["maybeRootSchema", "definitions", "isRoot", "schema"])),
        "SchemaLayer_SchemaLayer_value" => Some((p_SchemaLayer_SchemaLayer_value as ProcFn, &[])),
        "SchemaRootProvider_isRootSchema" => Some((p_SchemaRootProvider_isRootSchema as ProcFn, &["schema"])),
        "SchemaRootProvider_SchemaRootProviderBase" => Some((p_SchemaRootProvider_SchemaRootProviderBase as ProcFn, &["props"])),
        "SchemaRootProvider_SchemaRootProvider_value" => Some((p_SchemaRootProvider_SchemaRootProvider_value as ProcFn, &[])),
        "SchemaRootProvider_useSchemaRoot" => Some((p_SchemaRootProvider_useSchemaRoot as ProcFn, &[])),
        "VirtualWidgetRenderer_VirtualArrayRenderer" => Some((p_VirtualWidgetRenderer_VirtualArrayRenderer as ProcFn, &["arg_0"])),
        "VirtualWidgetRenderer_defaultVirtualWidgets_value" => Some((p_VirtualWidgetRenderer_defaultVirtualWidgets_value as ProcFn, &[])),
        "VirtualWidgetRenderer_VirtualWidgetRenderer" => Some((p_VirtualWidgetRenderer_VirtualWidgetRenderer as ProcFn, &["props"])),
        "SchemaPluginsAdapter_schemaPluginsAdapterBuilder" => Some((p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder as ProcFn, &["schemaPlugins"])),
        "isInvalid_isInvalid" => Some((p_isInvalid_isInvalid as ProcFn, &["validity", "count_"])),
        "UIMeta_UIMetaProvider_lambda_6" => Some((p_UIMeta_UIMetaProvider_lambda_6 as ProcFn, &["props"])),
        "UIMeta_UIMetaContextObj_value" => Some((p_UIMeta_UIMetaContextObj_value as ProcFn, &[])),
        "UIStoreProvider_UIStoreProvider_lambda_7" => Some((p_UIStoreProvider_UIStoreProvider_lambda_7 as ProcFn, &["showValidity", "store"])),
        "UIStoreProvider_UIStoreContextObj_value" => Some((p_UIStoreProvider_UIStoreContextObj_value as ProcFn, &[])),
        "WidgetEngine_isRootProps" => Some((p_WidgetEngine_isRootProps as ProcFn, &["props"])),
        "applyWidgetEngine_applyWidgetEngine_lambda_38" => Some((p_applyWidgetEngine_applyWidgetEngine_lambda_38 as ProcFn, &["p", "CustomWidget"])),
        "applyWidgetEngine_injectWidgetEngine_lambda_39" => Some((p_applyWidgetEngine_injectWidgetEngine_lambda_39 as ProcFn, &["p", "Wrapper", "CustomWidget"])),
        "SchemaResourceProvider_SchemaResourceProviderBase_lambda_40" => Some((p_SchemaResourceProvider_SchemaResourceProviderBase_lambda_40 as ProcFn, &["resources", "resource", "schema"])),
        "SchemaResourceProvider_SchemaResourceContext_value" => Some((p_SchemaResourceProvider_SchemaResourceContext_value as ProcFn, &[])),
        "scopeUpdaterInternals_scopeUpdaterInternals_lambda_41" => Some((p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_41 as ProcFn, &["key"])),
        "scopeUpdaterInternals_scopeUpdaterInternals_lambda_42" => Some((p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_42 as ProcFn, &[])),
        "scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43" => Some((p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43 as ProcFn, &["key"])),
        "scopeUpdaterInternals_scopeUpdaterInternals2_lambda_44" => Some((p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_44 as ProcFn, &[])),
        "scopeUpdaterValidity_scopeUpdaterValidity_lambda_45" => Some((p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_45 as ProcFn, &["key"])),
        "scopeUpdaterValidity_scopeUpdaterValidity_lambda_46" => Some((p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_46 as ProcFn, &[])),
        "scopeUpdaterValues_scopeUpdaterValues_lambda_47" => Some((p_scopeUpdaterValues_scopeUpdaterValues_lambda_47 as ProcFn, &["key"])),
        "storeUpdater_createActionsReducer_lambda_48" => Some((p_storeUpdater_createActionsReducer_lambda_48 as ProcFn, &["actions", "handlersMap"])),
        "storeUpdater_storeActionHandlersMap_value" => Some((p_storeUpdater_storeActionHandlersMap_value as ProcFn, &[])),
        "UIApi_reducer" => Some((p_UIApi_reducer as ProcFn, &["state", "action"])),
        "UIApi_initialState" => Some((p_UIApi_initialState as ProcFn, &["arg_0"])),
        "UIApi_UIApiProvider_lambda_49" => Some((p_UIApi_UIApiProvider_lambda_49 as ProcFn, &["url", "loadSchema", "dispatch", "noCache"])),
        "UIApi_UIApiProvider_lambda_50" => Some((p_UIApi_UIApiProvider_lambda_50 as ProcFn, &["state", "loadSchemaFn"])),
        "extractValidity_extractValidity_lambda_51" => Some((p_extractValidity_extractValidity_lambda_51 as ProcFn, &["p", "Component"])),
        "extractValue_extractValue_lambda_52" => Some((p_extractValue_extractValue_lambda_52 as ProcFn, &["p", "Component"])),
        "UIStore_UIStore_value_lambda_53" => Some((p_UIStore_UIStore_value_lambda_53 as ProcFn, &["this"])),
        "UIStore_UIStore_value_lambda_54" => Some((p_UIStore_UIStore_value_lambda_54 as ProcFn, &["this"])),
        "UIStore_UIStore_value_lambda_55" => Some((p_UIStore_UIStore_value_lambda_55 as ProcFn, &["this"])),
        "UIStore_UIStore_value_lambda_56" => Some((p_UIStore_UIStore_value_lambda_56 as ProcFn, &["this"])),
        "UIStore_UIStore_value_lambda_57" => Some((p_UIStore_UIStore_value_lambda_57 as ProcFn, &["this", "storeKeys"])),
        "UIStore_UIStore_value_lambda_58" => Some((p_UIStore_UIStore_value_lambda_58 as ProcFn, &["this", "storeKeys"])),
        "UIStore_addNestKey_lambda_59" => Some((p_UIStore_addNestKey_lambda_59 as ProcFn, &["nk", "sk", "i", "maxI", "storeKeysNestedKey"])),
        "UIStoreProvider_UIConfigProvider_lambda_60" => Some((p_UIStoreProvider_UIConfigProvider_lambda_60 as ProcFn, &["props"])),
        "UIStoreProvider_UIConfigContextObj_value" => Some((p_UIStoreProvider_UIConfigContextObj_value as ProcFn, &[])),
        "UIStoreActionsProvider_UIStoreActionsProvider_lambda_61" => Some((p_UIStoreActionsProvider_UIStoreActionsProvider_lambda_61 as ProcFn, &["onChange"])),
        "UIStoreActionsProvider_UIStoreActionsContextObj_value" => Some((p_UIStoreActionsProvider_UIStoreActionsContextObj_value as ProcFn, &[])),
        "useDebounceValue_useIsomorphicLayoutEffect_value" => Some((p_useDebounceValue_useIsomorphicLayoutEffect_value as ProcFn, &[])),
        "useDebounceValue_useDebounceValue_lambda_62" => Some((p_useDebounceValue_useDebounceValue_lambda_62 as ProcFn, &["setBounceVal", "value", "timer"])),
        "useDebounceValue_useDebounceValue_lambda_63" => Some((p_useDebounceValue_useDebounceValue_lambda_63 as ProcFn, &["bounceVal", "timer", "setter", "debounceTime"])),
        "useDebounceValue_useDebounceValue_lambda_64" => Some((p_useDebounceValue_useDebounceValue_lambda_64 as ProcFn, &["currentVal", "bounceVal", "timer", "setter"])),
        "useDebounceValue_useDebounceValue_lambda_65" => Some((p_useDebounceValue_useDebounceValue_lambda_65 as ProcFn, &["nextVal", "setBounceVal"])),
        "ValidityReporter_ValidityReporter_lambda_66" => Some((p_ValidityReporter_ValidityReporter_lambda_66 as ProcFn, &["onChange", "storeKeys", "realValid", "errorsRef"])),
        "ValidityReporter_ValidityReporter_lambda_67" => Some((p_ValidityReporter_ValidityReporter_lambda_67 as ProcFn, &["onChange", "storeKeys"])),
        "NextPlugin_useNext_lambda_68" => Some((p_NextPlugin_useNext_lambda_68 as ProcFn, &["WidgetRenderer", "widgetPlugins"])),
        "NextPlugin_makeNext_lambda_69" => Some((p_NextPlugin_makeNext_lambda_69 as ProcFn, &["i"])),
        "NextPlugin_makeNext_lambda_70" => Some((p_NextPlugin_makeNext_lambda_70 as ProcFn, &["props", "Next", "NextNextComponent"])),
        "NextPlugin_makeNext_lambda_71" => Some((p_NextPlugin_makeNext_lambda_71 as ProcFn, &[])),
        "WidgetRenderer_WidgetRenderer_lambda_72" => Some((p_WidgetRenderer_WidgetRenderer_lambda_72 as ProcFn, &["onErrors", "currentErrors"])),
        "WidgetRenderer_WidgetRenderer_lambda_73" => Some((p_WidgetRenderer_WidgetRenderer_lambda_73 as ProcFn, &["isVirtual", "binding", "WidgetOverride", "widgetName", "schemaType"])),
        "useSchemaCombine_handleSchemaCombine_lambda_74" => Some((p_useSchemaCombine_handleSchemaCombine_lambda_74 as ProcFn, &["subSchema", "value", "validate", "scope_1"])),
        "useSchemaCombine_useSchemaCombine_lambda_75" => Some((p_useSchemaCombine_useSchemaCombine_lambda_75 as ProcFn, &["validate", "value", "schema"])),
        "DefaultHandler_DefaultHandler_lambda_76" => Some((p_DefaultHandler_DefaultHandler_lambda_76 as ProcFn, &["defaultHandled", "defaultVal", "valRef", "onChange", "storeKeys"])),
        "DependentHandler_DependentRenderer" => Some((p_DependentHandler_DependentRenderer as ProcFn, &["arg_0"])),
        "InjectSplitSchemaPlugin_InjectSplitSchemaPlugin_lambda_77" => Some((p_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin_lambda_77 as ProcFn, &["k"])),
        "ObjectRenderer_ObjectRendererBase_lambda_78" => Some((p_ObjectRenderer_ObjectRendererBase_lambda_78 as ProcFn, &["childSchema", "childKey", "props", "schema", "storeKeys"])),
        "parseRefs_parseRefs_lambda_79" => Some((p_parseRefs_parseRefs_lambda_79 as ProcFn, &["refPref", "scope_2"])),
        "parseRefs_parseRefsInConditionalKeywords" => Some((p_parseRefs_parseRefsInConditionalKeywords as ProcFn, &["schema", "context", "recursive", "pending"])),
        "parseRefs_parseRefsInRenderingKeywords" => Some((p_parseRefs_parseRefsInRenderingKeywords as ProcFn, &["schema", "context", "recursive", "pending"])),
        "resolveRef_resolveRef_lambda_80" => Some((p_resolveRef_resolveRef_lambda_80 as ProcFn, &["def", "ref"])),
        "schemaRefUtils_removeFragmentFromRevUrl" => Some((p_schemaRefUtils_removeFragmentFromRevUrl as ProcFn, &["url"])),
        "useSchemaNetworkRef_useSchemaNetworkRef_lambda_81" => Some((p_useSchemaNetworkRef_useSchemaNetworkRef_lambda_81 as ProcFn, &["ref", "rootId", "versions", "id", "loader"])),
        "useSchemaNetworkRef_useSchemaNetworkRef_lambda_82" => Some((p_useSchemaNetworkRef_useSchemaNetworkRef_lambda_82 as ProcFn, &["ref", "rootId", "version", "id", "currentSchemas"])),
        "useSchemaRef_useSchemaRef_lambda_83" => Some((p_useSchemaRef_useSchemaRef_lambda_83 as ProcFn, &["definitions", "isRoot", "maybeRootSchema", "getSchema", "scope_1"])),
        "useSchemaRef_useSchemaRef_lambda_84" => Some((p_useSchemaRef_useSchemaRef_lambda_84 as ProcFn, &["refsPending", "loadSchema"])),
        "SchemaLayer_SchemaLayerGroupBase" => Some((p_SchemaLayer_SchemaLayerGroupBase as ProcFn, &["arg_0"])),
        "SchemaRootProvider_SchemaRootProviderBase_lambda_85" => Some((p_SchemaRootProvider_SchemaRootProviderBase_lambda_85 as ProcFn, &["id", "schema", "further"])),
        "SchemaRootProvider_SchemaRootContext_value" => Some((p_SchemaRootProvider_SchemaRootContext_value as ProcFn, &[])),
        "VirtualWidgetRenderer_VirtualArrayRenderer_lambda_86" => Some((p_VirtualWidgetRenderer_VirtualArrayRenderer_lambda_86 as ProcFn, &["_val", "i", "items", "schema", "storeKeys", "virtualWidgets", "binding"])),
        "SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87" => Some((p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87 as ProcFn, &["arg_0", "schemaPlugins"])),
        "isInvalid_searchRecursive" => Some((p_isInvalid_searchRecursive as ProcFn, &["immutable", "count_"])),
        "UIMeta_UIMetaContextObj_value_lambda_221" => Some((p_UIMeta_UIMetaContextObj_value_lambda_221 as ProcFn, &["text"])),
        "UIMeta_UIMetaContextObj_value_lambda_222" => Some((p_UIMeta_UIMetaContextObj_value_lambda_222 as ProcFn, &["arg_0"])),
        "storeUpdater_createActionsReducer_lambda_48_lambda_228" => Some((p_storeUpdater_createActionsReducer_lambda_48_lambda_228 as ProcFn, &["oldStore", "handlersMap", "scope_1"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_229" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_229 as ProcFn, &["store", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_230" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_230 as ProcFn, &["store", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_231" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_231 as ProcFn, &["store", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_232" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_232 as ProcFn, &["store", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_233" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_233 as ProcFn, &["store", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_234" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_234 as ProcFn, &["store", "action"])),
        "UIApi_reducer_lambda_235" => Some((p_UIApi_reducer_lambda_235 as ProcFn, &["state", "action"])),
        "UIApi_schemasLoaded_value" => Some((p_UIApi_schemasLoaded_value as ProcFn, &[])),
        "UIApi_UIApiProvider_lambda_49_lambda_236" => Some((p_UIApi_UIApiProvider_lambda_49_lambda_236 as ProcFn, &["loadedSchema", "url", "dispatch", "noCache"])),
        "UIApi_UIApiProvider_lambda_49_lambda_237" => Some((p_UIApi_UIApiProvider_lambda_49_lambda_237 as ProcFn, &["url"])),
        "useDebounceValue_useDebounceValue_lambda_62_lambda_238" => Some((p_useDebounceValue_useDebounceValue_lambda_62_lambda_238 as ProcFn, &["timer"])),
        "useDebounceValue_useDebounceValue_lambda_63_lambda_239" => Some((p_useDebounceValue_useDebounceValue_lambda_63_lambda_239 as ProcFn, &["setter", "bounceVal"])),
        "useDebounceValue_useDebounceValue_lambda_63_lambda_240" => Some((p_useDebounceValue_useDebounceValue_lambda_63_lambda_240 as ProcFn, &["timer"])),
        "ValidityReporter_ValidityReporter_lambda_67_lambda_242" => Some((p_ValidityReporter_ValidityReporter_lambda_67_lambda_242 as ProcFn, &["onChange", "storeKeys"])),
        "useSchemaCombine_handleSchemaCombine_lambda_74_lambda_243" => Some((p_useSchemaCombine_handleSchemaCombine_lambda_74_lambda_243 as ProcFn, &["subSchema1", "value", "validate", "scope_1"])),
        "DefaultHandler_DefaultHandler_lambda_76_lambda_245" => Some((p_DefaultHandler_DefaultHandler_lambda_76_lambda_245 as ProcFn, &["arg_0", "defaultVal"])),
        "DefaultHandler_DefaultHandler_lambda_76_lambda_246" => Some((p_DefaultHandler_DefaultHandler_lambda_76_lambda_246 as ProcFn, &["arg_0"])),
        "DependentHandler_DependentRenderer_lambda_247" => Some((p_DependentHandler_DependentRenderer_lambda_247 as ProcFn, &["schema", "currentValues", "dependencies", "dependentSchemas", "dependentRequired", "scope_7"])),
        "parseRefs_checkSchema_value" => Some((p_parseRefs_checkSchema_value as ProcFn, &[])),
        "parseRefs_handleResolve" => Some((p_parseRefs_handleResolve as ProcFn, &["keywords", "condition", "schema", "context", "recursive", "pending"])),
        "parseRefs_checkConditionalNestedMapSchema_value" => Some((p_parseRefs_checkConditionalNestedMapSchema_value as ProcFn, &[])),
        "parseRefs_parseRefsInConditionalKeywords_lambda_248" => Some((p_parseRefs_parseRefsInConditionalKeywords_lambda_248 as ProcFn, &["schemaMap"])),
        "parseRefs_checkConditionalNestedArraySchema_value" => Some((p_parseRefs_checkConditionalNestedArraySchema_value as ProcFn, &[])),
        "parseRefs_parseRefsInConditionalKeywords_lambda_249" => Some((p_parseRefs_parseRefsInConditionalKeywords_lambda_249 as ProcFn, &["schemaList"])),
        "parseRefs_checkNestedMapSchema_value" => Some((p_parseRefs_checkNestedMapSchema_value as ProcFn, &[])),
        "parseRefs_parseRefsInRenderingKeywords_lambda_250" => Some((p_parseRefs_parseRefsInRenderingKeywords_lambda_250 as ProcFn, &["schemaMap"])),
        "parseRefs_checkNestedArraySchema_value" => Some((p_parseRefs_checkNestedArraySchema_value as ProcFn, &[])),
        "parseRefs_parseRefsInRenderingKeywords_lambda_251" => Some((p_parseRefs_parseRefsInRenderingKeywords_lambda_251 as ProcFn, &["schemaList"])),
        "useSchemaNetworkRef_getUrls" => Some((p_useSchemaNetworkRef_getUrls as ProcFn, &["schemaRef", "id"])),
        "useSchemaRef_useSchemaRef_lambda_84_lambda_253" => Some((p_useSchemaRef_useSchemaRef_lambda_84_lambda_253 as ProcFn, &["refs", "rootId", "loadSchema"])),
        "SchemaLayer_SchemaLayerGroupBase_lambda_254" => Some((p_SchemaLayer_SchemaLayerGroupBase_lambda_254 as ProcFn, &["onSchema", "currentSchema"])),
        "SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87_lambda_255" => Some((p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_87_lambda_255 as ProcFn, &["schemaPlugins", "resource", "props"])),
        "storeUpdater_getScopedData" => Some((p_storeUpdater_getScopedData as ProcFn, &["store", "scopes", "storeKeys"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325 as ProcFn, &["internal", "data"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326 as ProcFn, &["internal", "action"])),
        "storeUpdater_shouldDelete" => Some((p_storeUpdater_shouldDelete as ProcFn, &["value", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327 as ProcFn, &["value", "action"])),
        "storeUpdater_updateScopedData" => Some((p_storeUpdater_updateScopedData as ProcFn, &["store", "scopes", "storeKeys", "data", "op"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_232_lambda_328" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_232_lambda_328 as ProcFn, &["s"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_233_lambda_329" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_233_lambda_329 as ProcFn, &["s"])),
        "DependentHandler_DependentRenderer_lambda_247_lambda_332" => Some((p_DependentHandler_DependentRenderer_lambda_247_lambda_332 as ProcFn, &["key", "dependencies", "dependentSchemas", "dependentRequired", "currentValues", "scope_2"])),
        "parseRefs_handleResolve_lambda_333" => Some((p_parseRefs_handleResolve_lambda_333 as ProcFn, &["subSchema", "context", "keywords", "keyword", "recursive", "scope_1"])),
        "useSchemaRef_useSchemaRef_lambda_84_lambda_253_lambda_334" => Some((p_useSchemaRef_useSchemaRef_lambda_84_lambda_253_lambda_334 as ProcFn, &["versions", "refId", "loadSchema", "rootId"])),
        "storeUpdater_getSelf" => Some((p_storeUpdater_getSelf as ProcFn, &["value", "selfKey"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325_lambda_373" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325_lambda_373 as ProcFn, &["internalInternals", "data"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326_lambda_374" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326_lambda_374 as ProcFn, &["internalInternals", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327_lambda_375" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327_lambda_375 as ProcFn, &["internalInternals", "action"])),
        "UIApi_PROGRESS_NONE_value" => Some((p_UIApi_PROGRESS_NONE_value as ProcFn, &[])),
        "UIApi_PROGRESS_START_value" => Some((p_UIApi_PROGRESS_START_value as ProcFn, &[])),
        "UIApi_PROGRESS_DONE_value" => Some((p_UIApi_PROGRESS_DONE_value as ProcFn, &[])),
        "UIApi_PROGRESS_ERROR_value" => Some((p_UIApi_PROGRESS_ERROR_value as ProcFn, &[])),
        _ => None,
    }
}

/// class WidgetEngineErrorBoundary
pub fn class_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary() -> std::rc::Rc<Class> {
    thread_local! { static C: std::rc::Rc<Class> = std::rc::Rc::new(Class { id: "WidgetEngineErrorBoundary_WidgetEngineErrorBoundary", name: "WidgetEngineErrorBoundary", extends: Some("react.Component"), parent: None, super_args: None, init: Some(p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_init as ProcFn), methods: &[("componentDidCatch", p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_componentDidCatch as ProcFn), ("render", p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_render as ProcFn)], callable: false, no_super: false, statics: &[("getDerivedStateFromError", p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_static_getDerivedStateFromError as ProcFn, false)] }); }
    C.with(|c| c.clone())
}

/// class SchemaRefPending
pub fn class_resolveRef_SchemaRefPending() -> std::rc::Rc<Class> {
    thread_local! { static C: std::rc::Rc<Class> = std::rc::Rc::new(Class { id: "resolveRef_SchemaRefPending", name: "SchemaRefPending", extends: Some("js.Error"), parent: None, super_args: None, init: Some(p_resolveRef_SchemaRefPending_init as ProcFn), methods: &[], callable: false, no_super: false, statics: &[] }); }
    C.with(|c| c.clone())
}

/// the error boundary handler (static getDerivedStateFromError) of a React class component, by its model id
pub fn react_error_handler(id: &str) -> Option<ProcFn> {
    match id {
        "WidgetEngineErrorBoundary_WidgetEngineErrorBoundary" => Some(p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_static_getDerivedStateFromError as ProcFn),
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
        "WidgetEngineErrorBoundary_WidgetEngineErrorBoundary" => Some(class_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary()),
        "resolveRef_SchemaRefPending" => Some(class_resolveRef_SchemaRefPending()),
        _ => None,
    }
}
