// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;

// typed record R_AreaRendererAreaRendererBase_ItemAllowedTypesRefRoot {
/// the library's own record AreaRendererAreaRendererBase_ItemAllowedTypesRefRoot (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_AreaRendererAreaRendererBase_ItemAllowedTypesRefRoot {
    pub f_item: Option<V>,
    pub f_allowedTypes: Option<V>,
    pub f_refRoot: Option<V>,
    pub f_scope: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 4), an extra key by 4 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_AreaRendererAreaRendererBase_ItemAllowedTypesRefRoot {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_AreaRendererAreaRendererBase_ItemAllowedTypesRefRoot { f_item: None, f_allowedTypes: None, f_refRoot: None, f_scope: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_AreaRendererAreaRendererBase_ItemAllowedTypesRefRoot {
    pub const KEYS: [&'static str; 4] = ["item", "allowedTypes", "refRoot", "scope"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_item.as_ref().map(|x| (*x).clone()),
            1 => self.f_allowedTypes.as_ref().map(|x| (*x).clone()),
            2 => self.f_refRoot.as_ref().map(|x| (*x).clone()),
            3 => self.f_scope.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_item = Some(x.clone()); }
                    1 => { r.f_allowedTypes = Some(x.clone()); }
                    2 => { r.f_refRoot = Some(x.clone()); }
                    3 => { r.f_scope = Some(x.clone()); }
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
                Some(0) => { r.f_item = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_allowedTypes = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_refRoot = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_scope = Some(x.clone()); order.push(3); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((4 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_AreaRendererAreaRendererBase_ItemAllowedTypesRefRoot }
// typed record R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue {
/// the library's own record DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue {
    pub f_storeKeys: Option<V>,
    pub f_type: Option<V>,
    pub f_itemValue: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 3), an extra key by 3 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue { f_storeKeys: None, f_type: None, f_itemValue: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue {
    pub const KEYS: [&'static str; 3] = ["storeKeys", "type", "itemValue"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_storeKeys.as_ref().map(|x| (*x).clone()),
            1 => self.f_type.as_ref().map(|x| (*x).clone()),
            2 => self.f_itemValue.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_storeKeys = Some(x.clone()); }
                    1 => { r.f_type = Some(x.clone()); }
                    2 => { r.f_itemValue = Some(x.clone()); }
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
                Some(0) => { r.f_storeKeys = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_type = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_itemValue = Some(x.clone()); order.push(2); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((3 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue }
// typed record R_aoscreen_EdgeSize {
/// the library's own record aoscreen_EdgeSize (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_aoscreen_EdgeSize {
    pub f_edgeSize: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 1), an extra key by 1 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_aoscreen_EdgeSize {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_aoscreen_EdgeSize { f_edgeSize: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_aoscreen_EdgeSize {
    pub const KEYS: [&'static str; 1] = ["edgeSize"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_edgeSize.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_edgeSize = Some(x.clone()); }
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
                Some(0) => { r.f_edgeSize = Some(x.clone()); order.push(0); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((1 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_aoscreen_EdgeSize }
// typed record R_useOnIntentuseOnIntent_ToIndexToDataKeysFromIndex {
/// the library's own record useOnIntentuseOnIntent_ToIndexToDataKeysFromIndex (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_useOnIntentuseOnIntent_ToIndexToDataKeysFromIndex {
    pub f_toIndex: Option<V>,
    pub f_toDataKeys: Option<V>,
    pub f_fromIndex: Option<V>,
    pub f_fromDataKeys: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 4), an extra key by 4 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_useOnIntentuseOnIntent_ToIndexToDataKeysFromIndex {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_useOnIntentuseOnIntent_ToIndexToDataKeysFromIndex { f_toIndex: None, f_toDataKeys: None, f_fromIndex: None, f_fromDataKeys: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_useOnIntentuseOnIntent_ToIndexToDataKeysFromIndex {
    pub const KEYS: [&'static str; 4] = ["toIndex", "toDataKeys", "fromIndex", "fromDataKeys"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_toIndex.as_ref().map(|x| (*x).clone()),
            1 => self.f_toDataKeys.as_ref().map(|x| (*x).clone()),
            2 => self.f_fromIndex.as_ref().map(|x| (*x).clone()),
            3 => self.f_fromDataKeys.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_toIndex = Some(x.clone()); }
                    1 => { r.f_toDataKeys = Some(x.clone()); }
                    2 => { r.f_fromIndex = Some(x.clone()); }
                    3 => { r.f_fromDataKeys = Some(x.clone()); }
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
                Some(0) => { r.f_toIndex = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_toDataKeys = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_fromIndex = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_fromDataKeys = Some(x.clone()); order.push(3); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((4 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_useOnIntentuseOnIntent_ToIndexToDataKeysFromIndex }
// typed record R_useOnIntentuseOnIntent_ColsEdgeSize {
/// the library's own record useOnIntentuseOnIntent_ColsEdgeSize (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_useOnIntentuseOnIntent_ColsEdgeSize {
    pub f_cols: Option<V>,
    pub f_edgeSize: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 2), an extra key by 2 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_useOnIntentuseOnIntent_ColsEdgeSize {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_useOnIntentuseOnIntent_ColsEdgeSize { f_cols: None, f_edgeSize: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_useOnIntentuseOnIntent_ColsEdgeSize {
    pub const KEYS: [&'static str; 2] = ["cols", "edgeSize"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_cols.as_ref().map(|x| (*x).clone()),
            1 => self.f_edgeSize.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_cols = Some(x.clone()); }
                    1 => { r.f_edgeSize = Some(x.clone()); }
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
                Some(0) => { r.f_cols = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_edgeSize = Some(x.clone()); order.push(1); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((2 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_useOnIntentuseOnIntent_ColsEdgeSize }
// typed record R_useOnIntentuseOnIntent_ToIndexToDataKeysFromDataKeys {
/// the library's own record useOnIntentuseOnIntent_ToIndexToDataKeysFromDataKeys (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_useOnIntentuseOnIntent_ToIndexToDataKeysFromDataKeys {
    pub f_toIndex: Option<V>,
    pub f_toDataKeys: Option<V>,
    pub f_fromDataKeys: Option<V>,
    pub f_fromIndex: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 4), an extra key by 4 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_useOnIntentuseOnIntent_ToIndexToDataKeysFromDataKeys {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_useOnIntentuseOnIntent_ToIndexToDataKeysFromDataKeys { f_toIndex: None, f_toDataKeys: None, f_fromDataKeys: None, f_fromIndex: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_useOnIntentuseOnIntent_ToIndexToDataKeysFromDataKeys {
    pub const KEYS: [&'static str; 4] = ["toIndex", "toDataKeys", "fromDataKeys", "fromIndex"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_toIndex.as_ref().map(|x| (*x).clone()),
            1 => self.f_toDataKeys.as_ref().map(|x| (*x).clone()),
            2 => self.f_fromDataKeys.as_ref().map(|x| (*x).clone()),
            3 => self.f_fromIndex.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_toIndex = Some(x.clone()); }
                    1 => { r.f_toDataKeys = Some(x.clone()); }
                    2 => { r.f_fromDataKeys = Some(x.clone()); }
                    3 => { r.f_fromIndex = Some(x.clone()); }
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
                Some(0) => { r.f_toIndex = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_toDataKeys = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_fromDataKeys = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_fromIndex = Some(x.clone()); order.push(3); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((4 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_useOnIntentuseOnIntent_ToIndexToDataKeysFromDataKeys }
// typed record R_useOnIntentuseOnIntent_InitialClientXInitialClientYClientX {
/// the library's own record useOnIntentuseOnIntent_InitialClientXInitialClientYClientX (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_useOnIntentuseOnIntent_InitialClientXInitialClientYClientX {
    pub f_initialClientX: Option<V>,
    pub f_initialClientY: Option<V>,
    pub f_clientX: Option<V>,
    pub f_clientY: Option<V>,
    pub f_targetHeight: Option<V>,
    pub f_targetWidth: Option<V>,
    pub f_targetX: Option<V>,
    pub f_targetY: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 8), an extra key by 8 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_useOnIntentuseOnIntent_InitialClientXInitialClientYClientX {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_useOnIntentuseOnIntent_InitialClientXInitialClientYClientX { f_initialClientX: None, f_initialClientY: None, f_clientX: None, f_clientY: None, f_targetHeight: None, f_targetWidth: None, f_targetX: None, f_targetY: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_useOnIntentuseOnIntent_InitialClientXInitialClientYClientX {
    pub const KEYS: [&'static str; 8] = ["initialClientX", "initialClientY", "clientX", "clientY", "targetHeight", "targetWidth", "targetX", "targetY"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_initialClientX.as_ref().map(|x| (*x).clone()),
            1 => self.f_initialClientY.as_ref().map(|x| (*x).clone()),
            2 => self.f_clientX.as_ref().map(|x| (*x).clone()),
            3 => self.f_clientY.as_ref().map(|x| (*x).clone()),
            4 => self.f_targetHeight.as_ref().map(|x| (*x).clone()),
            5 => self.f_targetWidth.as_ref().map(|x| (*x).clone()),
            6 => self.f_targetX.as_ref().map(|x| (*x).clone()),
            7 => self.f_targetY.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_initialClientX = Some(x.clone()); }
                    1 => { r.f_initialClientY = Some(x.clone()); }
                    2 => { r.f_clientX = Some(x.clone()); }
                    3 => { r.f_clientY = Some(x.clone()); }
                    4 => { r.f_targetHeight = Some(x.clone()); }
                    5 => { r.f_targetWidth = Some(x.clone()); }
                    6 => { r.f_targetX = Some(x.clone()); }
                    7 => { r.f_targetY = Some(x.clone()); }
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
                Some(0) => { r.f_initialClientX = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_initialClientY = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_clientX = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_clientY = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_targetHeight = Some(x.clone()); order.push(4); }
                Some(5) => { r.f_targetWidth = Some(x.clone()); order.push(5); }
                Some(6) => { r.f_targetX = Some(x.clone()); order.push(6); }
                Some(7) => { r.f_targetY = Some(x.clone()); order.push(7); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((8 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_useOnIntentuseOnIntent_InitialClientXInitialClientYClientX }

/// typed entry of calcIntentPos_calcIntentPos (&std::rc::Rc<R_useOnIntentuseOnIntent_InitialClientXInitialClientYClientX>, &std::rc::Rc<R_useOnIntentuseOnIntent_ColsEdgeSize>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_calcIntentPos_calcIntentPos(bound: &[V], a_0: &std::rc::Rc<R_useOnIntentuseOnIntent_InitialClientXInitialClientYClientX>, a_1: &std::rc::Rc<R_useOnIntentuseOnIntent_ColsEdgeSize>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_calcIntentPos_calcIntentPos(bound, a_0, a_1)); }
    let mut t_event: Option<std::rc::Rc<R_useOnIntentuseOnIntent_InitialClientXInitialClientYClientX>> = Some(a_0.clone());
    let mut g_event = crate::rt::Lv::undef();
    let mut t_options: Option<std::rc::Rc<R_useOnIntentuseOnIntent_ColsEdgeSize>> = Some(a_1.clone());
    let mut g_options = crate::rt::Lv::undef();
    let mut v_value_21 = crate::rt::Lv::undef();
    let mut v_value_22 = crate::rt::Lv::undef();
    let mut v_value_23 = crate::rt::Lv::undef();
    let mut v_value_24 = crate::rt::Lv::undef();
    if (t_options.is_none() && matches!(*g_options, V::Undef)) {
        t_options = Some({ let mut r: R_useOnIntentuseOnIntent_ColsEdgeSize = R_useOnIntentuseOnIntent_ColsEdgeSize { f_cols: None, f_edgeSize: None, ..Default::default() }; std::rc::Rc::new(r) });
    }
    let mut v_check_1 = crate::rt::Lv::of(destructure(&(match &t_event { Some(r) => r.to_v(), None => g_event.clone() }), &crate::lit!("clientY"), &crate::lit!("event"))?);
    let mut v_clientY = crate::rt::Lv::of(((match &t_event { Some(r) => r.f_clientY.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_event, "clientY")? })));
    let mut v_clientX = crate::rt::Lv::of(((match &t_event { Some(r) => r.f_clientX.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_event, "clientX")? })));
    let mut v_initialClientX = crate::rt::Lv::of(((match &t_event { Some(r) => r.f_initialClientX.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_event, "initialClientX")? })));
    let mut v_initialClientY = crate::rt::Lv::of(((match &t_event { Some(r) => r.f_initialClientY.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_event, "initialClientY")? })));
    let mut v_part_6 = crate::rt::Lv::of((match &t_event { Some(r) => r.f_targetWidth.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_event, "targetWidth")? }));
    if matches!(*v_part_6, V::Undef) {
        crate::rt::put_v(&mut *v_part_6, n(0.0_f64));
    }
    let mut v_targetWidth = crate::rt::Lv::of(v_part_6.clone());
    let mut v_part_7 = crate::rt::Lv::of((match &t_event { Some(r) => r.f_targetHeight.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_event, "targetHeight")? }));
    if matches!(*v_part_7, V::Undef) {
        crate::rt::put_v(&mut *v_part_7, n(0.0_f64));
    }
    let mut v_targetHeight = crate::rt::Lv::of(v_part_7.clone());
    let mut v_part_8 = crate::rt::Lv::of((match &t_event { Some(r) => r.f_targetX.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_event, "targetX")? }));
    if matches!(*v_part_8, V::Undef) {
        crate::rt::put_v(&mut *v_part_8, n(0.0_f64));
    }
    let mut v_targetX = crate::rt::Lv::of(v_part_8.clone());
    let mut v_part_9 = crate::rt::Lv::of((match &t_event { Some(r) => r.f_targetY.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_event, "targetY")? }));
    if matches!(*v_part_9, V::Undef) {
        crate::rt::put_v(&mut *v_part_9, n(0.0_f64));
    }
    let mut v_targetY = crate::rt::Lv::of(v_part_9.clone());
    let mut v_check_10 = crate::rt::Lv::of(destructure(&(match &t_options { Some(r) => r.to_v(), None => g_options.clone() }), &crate::lit!("cols"), &crate::lit!("options"))?);
    let mut v_part_11 = crate::rt::Lv::of((match &t_options { Some(r) => r.f_cols.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_options, "cols")? }));
    if matches!(*v_part_11, V::Undef) {
        crate::rt::put_v(&mut *v_part_11, n(12.0_f64));
    }
    let mut v_cols = crate::rt::Lv::of(v_part_11.clone());
    let mut v_part_12 = crate::rt::Lv::of((match &t_options { Some(r) => r.f_edgeSize.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_options, "edgeSize")? }));
    if matches!(*v_part_12, V::Undef) {
        crate::rt::put_v(&mut *v_part_12, n(8.0_f64));
    }
    let mut v_edgeSize = crate::rt::Lv::of(v_part_12.clone());
    let mut v_value_13 = crate::rt::Lv::of(p_KitDnd_DndIntents_value(&[], &[])?);
    let mut v_value_14 = crate::rt::Lv::of(p_KitDnd_DndIntents_value(&[], &[])?);
    let mut v_intent = crate::rt::Lv::of(obj_lit(vec![("x", member_lit(&*v_value_13, "same")?), ("y", member_lit(&*v_value_14, "same")?), ("colX", n(0.0_f64)), ("colY", n(0.0_f64)), ("edgeY", V::Undef), ("edgeX", V::Undef), ("posQuarter", V::Undef)]));
    let mut v_offsetX = crate::rt::Lv::of((match (&*v_clientX, &*v_targetX,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) - (*scalar_1))), _ => arith("sub", &*v_clientX, &*v_targetX)? }));
    let mut v_offsetY = crate::rt::Lv::of((match (&*v_clientY, &*v_targetY,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) - (*scalar_1))), _ => arith("sub", &*v_clientY, &*v_targetY)? }));
    let mut v_port_17 = crate::rt::Lv::of(adapters::port("js.Math.ceil", &[(adapters::port("js.Number", &[(method_call(&(match (&*v_offsetX, &*v_targetWidth, &*v_cols,) { (V::Num(scalar_0), V::Num(scalar_1), V::Num(scalar_2),) => V::Num(((*scalar_0) / ((*scalar_1) / (*scalar_2)))), _ => arith("div", &*v_offsetX, &arith("div", &*v_targetWidth, &*v_cols)?)? }), &crate::lit!("toFixed"), &[n(0.0_f64)], false, false, "")?)], "Number")?)], "Math.ceil")?);
    let _ = put(&*v_intent, &crate::lit!("colX"), v_port_17.clone()).map(|_| V::Null)?;
    let mut v_port_20 = crate::rt::Lv::of(adapters::port("js.Math.ceil", &[(adapters::port("js.Number", &[(method_call(&(match (&*v_offsetY, &*v_targetHeight, &*v_cols,) { (V::Num(scalar_0), V::Num(scalar_1), V::Num(scalar_2),) => V::Num(((*scalar_0) / ((*scalar_1) / (*scalar_2)))), _ => arith("div", &*v_offsetY, &arith("div", &*v_targetHeight, &*v_cols)?)? }), &crate::lit!("toFixed"), &[n(0.0_f64)], false, false, "")?)], "Number")?)], "Math.ceil")?);
    let _ = put(&*v_intent, &crate::lit!("colY"), v_port_20.clone()).map(|_| V::Null)?;
    if (truthy(&compare("gt", &member_lit(&*v_intent, "colX")?, &n(6.0_f64))?) && truthy(&compare("le", &member_lit(&*v_intent, "colY")?, &n(6.0_f64))?)) {
        let _ = put(&*v_intent, &crate::lit!("posQuarter"), crate::lit!("top-right")).map(|_| V::Null)?;
    } else if (truthy(&compare("le", &member_lit(&*v_intent, "colX")?, &n(6.0_f64))?) && truthy(&compare("le", &member_lit(&*v_intent, "colY")?, &n(6.0_f64))?)) {
        let _ = put(&*v_intent, &crate::lit!("posQuarter"), crate::lit!("top-left")).map(|_| V::Null)?;
    } else if (truthy(&compare("le", &member_lit(&*v_intent, "colX")?, &n(6.0_f64))?) && truthy(&compare("gt", &member_lit(&*v_intent, "colY")?, &n(6.0_f64))?)) {
        let _ = put(&*v_intent, &crate::lit!("posQuarter"), crate::lit!("bottom-left")).map(|_| V::Null)?;
    } else if (truthy(&compare("gt", &member_lit(&*v_intent, "colX")?, &n(6.0_f64))?) && truthy(&compare("gt", &member_lit(&*v_intent, "colY")?, &n(6.0_f64))?)) {
        let _ = put(&*v_intent, &crate::lit!("posQuarter"), crate::lit!("bottom-right")).map(|_| V::Null)?;
    }
    if (match (&*v_offsetX, &*v_edgeSize,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &*v_offsetX, &*v_edgeSize)?) }) {
        let _ = put(&*v_intent, &crate::lit!("edgeX"), crate::lit!("left")).map(|_| V::Null)?;
    } else if (match (&*v_targetWidth, &*v_offsetX, &*v_edgeSize,) { (V::Num(scalar_0), V::Num(scalar_1), V::Num(scalar_2),) => (((*scalar_0) - (*scalar_1)) < (*scalar_2)), _ => truthy(&compare("lt", &arith("sub", &*v_targetWidth, &*v_offsetX)?, &*v_edgeSize)?) }) {
        let _ = put(&*v_intent, &crate::lit!("edgeX"), crate::lit!("right")).map(|_| V::Null)?;
    }
    if (match (&*v_offsetY, &*v_edgeSize,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &*v_offsetY, &*v_edgeSize)?) }) {
        let _ = put(&*v_intent, &crate::lit!("edgeY"), crate::lit!("top")).map(|_| V::Null)?;
    } else if (match (&*v_targetHeight, &*v_offsetY, &*v_edgeSize,) { (V::Num(scalar_0), V::Num(scalar_1), V::Num(scalar_2),) => (((*scalar_0) - (*scalar_1)) < (*scalar_2)), _ => truthy(&compare("lt", &arith("sub", &*v_targetHeight, &*v_offsetY)?, &*v_edgeSize)?) }) {
        let _ = put(&*v_intent, &crate::lit!("edgeY"), crate::lit!("bottom")).map(|_| V::Null)?;
    }
    if (match (&*v_clientX, &*v_initialClientX,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) > (*scalar_1)), _ => truthy(&compare("gt", &*v_clientX, &*v_initialClientX)?) }) {
        crate::rt::put_v(&mut *v_value_21, p_KitDnd_DndIntents_value(&[], &[])?);
        let _ = put(&*v_intent, &crate::lit!("x"), member_lit(&*v_value_21, "right")?).map(|_| V::Null)?;
    } else if (match (&*v_clientX, &*v_initialClientX,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &*v_clientX, &*v_initialClientX)?) }) {
        crate::rt::put_v(&mut *v_value_22, p_KitDnd_DndIntents_value(&[], &[])?);
        let _ = put(&*v_intent, &crate::lit!("x"), member_lit(&*v_value_22, "left")?).map(|_| V::Null)?;
    }
    if (match (&*v_clientY, &*v_initialClientY,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) > (*scalar_1)), _ => truthy(&compare("gt", &*v_clientY, &*v_initialClientY)?) }) {
        crate::rt::put_v(&mut *v_value_23, p_KitDnd_DndIntents_value(&[], &[])?);
        let _ = put(&*v_intent, &crate::lit!("y"), member_lit(&*v_value_23, "down")?).map(|_| V::Null)?;
    } else if (match (&*v_clientY, &*v_initialClientY,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &*v_clientY, &*v_initialClientY)?) }) {
        crate::rt::put_v(&mut *v_value_24, p_KitDnd_DndIntents_value(&[], &[])?);
        let _ = put(&*v_intent, &crate::lit!("y"), member_lit(&*v_value_24, "up")?).map(|_| V::Null)?;
    }
    return Ok(v_intent.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// calcIntentPos (packages/kit-dnd/src/calcIntentPos/calcIntentPos.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/calcIntentPos/calcIntentPos.ts:21#calcIntentPos
pub fn p_calcIntentPos_calcIntentPos(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_useOnIntentuseOnIntent_InitialClientXInitialClientYClientX::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            let Some(a_1) = R_useOnIntentuseOnIntent_ColsEdgeSize::from_v(args.get(1).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_calcIntentPos_calcIntentPos(bound, &a_0, &a_1);
        }
    }
    let v_event = args.get(0).unwrap_or(&V::Undef);
    let mut v_options = arg(args, 1);
    let mut v_value_21 = crate::rt::Lv::undef();
    let mut v_value_22 = crate::rt::Lv::undef();
    let mut v_value_23 = crate::rt::Lv::undef();
    let mut v_value_24 = crate::rt::Lv::undef();
    if matches!(v_options, V::Undef) {
        crate::rt::put_v(&mut v_options, obj(vec![]));
    }
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_event, &crate::lit!("clientY"), &crate::lit!("event"))?);
    let mut v_clientY = crate::rt::Lv::of((member_lit(v_event, "clientY")?));
    let mut v_clientX = crate::rt::Lv::of((member_lit(v_event, "clientX")?));
    let mut v_initialClientX = crate::rt::Lv::of((member_lit(v_event, "initialClientX")?));
    let mut v_initialClientY = crate::rt::Lv::of((member_lit(v_event, "initialClientY")?));
    let mut v_part_6 = crate::rt::Lv::of(member_lit(v_event, "targetWidth")?);
    if matches!(*v_part_6, V::Undef) {
        crate::rt::put_v(&mut *v_part_6, n(0.0_f64));
    }
    let mut v_targetWidth = crate::rt::Lv::of(v_part_6.clone());
    let mut v_part_7 = crate::rt::Lv::of(member_lit(v_event, "targetHeight")?);
    if matches!(*v_part_7, V::Undef) {
        crate::rt::put_v(&mut *v_part_7, n(0.0_f64));
    }
    let mut v_targetHeight = crate::rt::Lv::of(v_part_7.clone());
    let mut v_part_8 = crate::rt::Lv::of(member_lit(v_event, "targetX")?);
    if matches!(*v_part_8, V::Undef) {
        crate::rt::put_v(&mut *v_part_8, n(0.0_f64));
    }
    let mut v_targetX = crate::rt::Lv::of(v_part_8.clone());
    let mut v_part_9 = crate::rt::Lv::of(member_lit(v_event, "targetY")?);
    if matches!(*v_part_9, V::Undef) {
        crate::rt::put_v(&mut *v_part_9, n(0.0_f64));
    }
    let mut v_targetY = crate::rt::Lv::of(v_part_9.clone());
    let mut v_check_10 = crate::rt::Lv::of(destructure(&v_options, &crate::lit!("cols"), &crate::lit!("options"))?);
    let mut v_part_11 = crate::rt::Lv::of(member_lit(&v_options, "cols")?);
    if matches!(*v_part_11, V::Undef) {
        crate::rt::put_v(&mut *v_part_11, n(12.0_f64));
    }
    let mut v_cols = crate::rt::Lv::of(v_part_11.clone());
    let mut v_part_12 = crate::rt::Lv::of(member_lit(&v_options, "edgeSize")?);
    if matches!(*v_part_12, V::Undef) {
        crate::rt::put_v(&mut *v_part_12, n(8.0_f64));
    }
    let mut v_edgeSize = crate::rt::Lv::of(v_part_12.clone());
    let mut v_value_13 = crate::rt::Lv::of(p_KitDnd_DndIntents_value(&[], &[])?);
    let mut v_value_14 = crate::rt::Lv::of(p_KitDnd_DndIntents_value(&[], &[])?);
    let mut v_intent = crate::rt::Lv::of(obj_lit(vec![("x", member_lit(&*v_value_13, "same")?), ("y", member_lit(&*v_value_14, "same")?), ("colX", n(0.0_f64)), ("colY", n(0.0_f64)), ("edgeY", V::Undef), ("edgeX", V::Undef), ("posQuarter", V::Undef)]));
    let mut v_offsetX = crate::rt::Lv::of((match (&*v_clientX, &*v_targetX,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) - (*scalar_1))), _ => arith("sub", &*v_clientX, &*v_targetX)? }));
    let mut v_offsetY = crate::rt::Lv::of((match (&*v_clientY, &*v_targetY,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) - (*scalar_1))), _ => arith("sub", &*v_clientY, &*v_targetY)? }));
    let mut v_port_17 = crate::rt::Lv::of(adapters::port("js.Math.ceil", &[(adapters::port("js.Number", &[(method_call(&(match (&*v_offsetX, &*v_targetWidth, &*v_cols,) { (V::Num(scalar_0), V::Num(scalar_1), V::Num(scalar_2),) => V::Num(((*scalar_0) / ((*scalar_1) / (*scalar_2)))), _ => arith("div", &*v_offsetX, &arith("div", &*v_targetWidth, &*v_cols)?)? }), &crate::lit!("toFixed"), &[n(0.0_f64)], false, false, "")?)], "Number")?)], "Math.ceil")?);
    let _ = put(&*v_intent, &crate::lit!("colX"), v_port_17.clone()).map(|_| V::Null)?;
    let mut v_port_20 = crate::rt::Lv::of(adapters::port("js.Math.ceil", &[(adapters::port("js.Number", &[(method_call(&(match (&*v_offsetY, &*v_targetHeight, &*v_cols,) { (V::Num(scalar_0), V::Num(scalar_1), V::Num(scalar_2),) => V::Num(((*scalar_0) / ((*scalar_1) / (*scalar_2)))), _ => arith("div", &*v_offsetY, &arith("div", &*v_targetHeight, &*v_cols)?)? }), &crate::lit!("toFixed"), &[n(0.0_f64)], false, false, "")?)], "Number")?)], "Math.ceil")?);
    let _ = put(&*v_intent, &crate::lit!("colY"), v_port_20.clone()).map(|_| V::Null)?;
    if (truthy(&compare("gt", &member_lit(&*v_intent, "colX")?, &n(6.0_f64))?) && truthy(&compare("le", &member_lit(&*v_intent, "colY")?, &n(6.0_f64))?)) {
        let _ = put(&*v_intent, &crate::lit!("posQuarter"), crate::lit!("top-right")).map(|_| V::Null)?;
    } else if (truthy(&compare("le", &member_lit(&*v_intent, "colX")?, &n(6.0_f64))?) && truthy(&compare("le", &member_lit(&*v_intent, "colY")?, &n(6.0_f64))?)) {
        let _ = put(&*v_intent, &crate::lit!("posQuarter"), crate::lit!("top-left")).map(|_| V::Null)?;
    } else if (truthy(&compare("le", &member_lit(&*v_intent, "colX")?, &n(6.0_f64))?) && truthy(&compare("gt", &member_lit(&*v_intent, "colY")?, &n(6.0_f64))?)) {
        let _ = put(&*v_intent, &crate::lit!("posQuarter"), crate::lit!("bottom-left")).map(|_| V::Null)?;
    } else if (truthy(&compare("gt", &member_lit(&*v_intent, "colX")?, &n(6.0_f64))?) && truthy(&compare("gt", &member_lit(&*v_intent, "colY")?, &n(6.0_f64))?)) {
        let _ = put(&*v_intent, &crate::lit!("posQuarter"), crate::lit!("bottom-right")).map(|_| V::Null)?;
    }
    if (match (&*v_offsetX, &*v_edgeSize,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &*v_offsetX, &*v_edgeSize)?) }) {
        let _ = put(&*v_intent, &crate::lit!("edgeX"), crate::lit!("left")).map(|_| V::Null)?;
    } else if (match (&*v_targetWidth, &*v_offsetX, &*v_edgeSize,) { (V::Num(scalar_0), V::Num(scalar_1), V::Num(scalar_2),) => (((*scalar_0) - (*scalar_1)) < (*scalar_2)), _ => truthy(&compare("lt", &arith("sub", &*v_targetWidth, &*v_offsetX)?, &*v_edgeSize)?) }) {
        let _ = put(&*v_intent, &crate::lit!("edgeX"), crate::lit!("right")).map(|_| V::Null)?;
    }
    if (match (&*v_offsetY, &*v_edgeSize,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &*v_offsetY, &*v_edgeSize)?) }) {
        let _ = put(&*v_intent, &crate::lit!("edgeY"), crate::lit!("top")).map(|_| V::Null)?;
    } else if (match (&*v_targetHeight, &*v_offsetY, &*v_edgeSize,) { (V::Num(scalar_0), V::Num(scalar_1), V::Num(scalar_2),) => (((*scalar_0) - (*scalar_1)) < (*scalar_2)), _ => truthy(&compare("lt", &arith("sub", &*v_targetHeight, &*v_offsetY)?, &*v_edgeSize)?) }) {
        let _ = put(&*v_intent, &crate::lit!("edgeY"), crate::lit!("bottom")).map(|_| V::Null)?;
    }
    if (match (&*v_clientX, &*v_initialClientX,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) > (*scalar_1)), _ => truthy(&compare("gt", &*v_clientX, &*v_initialClientX)?) }) {
        crate::rt::put_v(&mut *v_value_21, p_KitDnd_DndIntents_value(&[], &[])?);
        let _ = put(&*v_intent, &crate::lit!("x"), member_lit(&*v_value_21, "right")?).map(|_| V::Null)?;
    } else if (match (&*v_clientX, &*v_initialClientX,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &*v_clientX, &*v_initialClientX)?) }) {
        crate::rt::put_v(&mut *v_value_22, p_KitDnd_DndIntents_value(&[], &[])?);
        let _ = put(&*v_intent, &crate::lit!("x"), member_lit(&*v_value_22, "left")?).map(|_| V::Null)?;
    }
    if (match (&*v_clientY, &*v_initialClientY,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) > (*scalar_1)), _ => truthy(&compare("gt", &*v_clientY, &*v_initialClientY)?) }) {
        crate::rt::put_v(&mut *v_value_23, p_KitDnd_DndIntents_value(&[], &[])?);
        let _ = put(&*v_intent, &crate::lit!("y"), member_lit(&*v_value_23, "down")?).map(|_| V::Null)?;
    } else if (match (&*v_clientY, &*v_initialClientY,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &*v_clientY, &*v_initialClientY)?) }) {
        crate::rt::put_v(&mut *v_value_24, p_KitDnd_DndIntents_value(&[], &[])?);
        let _ = put(&*v_intent, &crate::lit!("y"), member_lit(&*v_value_24, "up")?).map(|_| V::Null)?;
    }
    return Ok(v_intent.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of calcIntentDataKeys_calcIntentDataKeys (&std::rc::Rc<R_useOnIntentuseOnIntent_ToIndexToDataKeysFromDataKeys>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_calcIntentDataKeys_calcIntentDataKeys(bound: &[V], a_0: &std::rc::Rc<R_useOnIntentuseOnIntent_ToIndexToDataKeysFromDataKeys>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_calcIntentDataKeys_calcIntentDataKeys(bound, a_0)); }
    let mut t_arg_0: Option<std::rc::Rc<R_useOnIntentuseOnIntent_ToIndexToDataKeysFromDataKeys>> = Some(a_0.clone());
    let mut g_arg_0 = crate::rt::Lv::undef();
    let mut v_toRelativeLeadingKeys = crate::rt::Lv::undef();
    let mut v_toIndexRelativeFirst = crate::rt::Lv::undef();
    let mut v_willBeParent = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_wasBeforeRelative = crate::rt::Lv::undef();
    let mut v_value_13 = crate::rt::Lv::undef();
    let mut v_t_15 = crate::rt::Lv::undef();
    let mut v_willBeDirectRoot = crate::rt::Lv::undef();
    let mut v_value_20 = crate::rt::Lv::undef();
    let mut v_value_23 = crate::rt::Lv::undef();
    let mut v_t_26 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&(match &t_arg_0 { Some(r) => r.to_v(), None => g_arg_0.clone() }), &crate::lit!("toIndex"), &V::Null)?);
    let mut v_toIndex = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_toIndex.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "toIndex")? })));
    let mut v_toDataKeys = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_toDataKeys.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "toDataKeys")? })));
    let mut v_fromIndex = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_fromIndex.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "fromIndex")? })));
    let mut v_fromDataKeys = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_fromDataKeys.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "fromDataKeys")? })));
    if truthy(&compare("lt", &member_lit(&*v_fromDataKeys, "size")?, &member_lit(&*v_toDataKeys, "size")?)?) {
        crate::rt::put_v(&mut *v_toRelativeLeadingKeys, (method_call(&*v_toDataKeys, &crate::lit!("slice"), &[n(0.0_f64), add(&member_lit(&*v_fromDataKeys, "size")?, &n(1.0_f64))?], false, false, "toDataKeys.slice")?));
        crate::rt::put_v(&mut *v_toIndexRelativeFirst, (method_call(&*v_toRelativeLeadingKeys, &crate::lit!("last"), &[], false, false, "toRelativeLeadingKeys.last")?));
        crate::rt::put_v(&mut *v_willBeParent, (method_call(&*v_toRelativeLeadingKeys, &crate::lit!("equals"), &[(method_call(&*v_fromDataKeys, &crate::lit!("push"), &[v_fromIndex.clone()], false, false, "fromDataKeys.push")?)], false, false, "toRelativeLeadingKeys.equals")?));
        crate::rt::put_v(&mut *v_t_12, V::Bool(type_is(&*v_toIndexRelativeFirst, "number")));
        if truthy(&*v_t_12) {
            crate::rt::put_v(&mut *v_t_12, (method_call(&(method_call(&*v_toRelativeLeadingKeys, &crate::lit!("splice"), &[n(-1.0_f64), n(1.0_f64)], false, false, "toRelativeLeadingKeys.splice")?), &crate::lit!("equals"), &[v_fromDataKeys.clone()], false, false, "")?));
        }
        crate::rt::put_v(&mut *v_wasBeforeRelative, (if (truthy(&*v_t_12)) { (match (&*v_fromIndex, &*v_toIndexRelativeFirst,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", &*v_fromIndex, &*v_toIndexRelativeFirst)? }) } else { v_t_12.clone() }));
        crate::rt::put_v(&mut *v_value_13, p_KitDnd_DndIntents_value(&[], &[])?);
        return Ok(obj_lit(vec![("wasBeforeRelative", v_wasBeforeRelative.clone()), ("willBeParent", v_willBeParent.clone()), ("level", member_lit(&*v_value_13, "down")?)]));
    } else if truthy(&compare("gt", &member_lit(&*v_fromDataKeys, "size")?, &member_lit(&*v_toDataKeys, "size")?)?) {
        crate::rt::put_v(&mut *v_t_15, member_lit(&*v_toDataKeys, "size")?);
        crate::rt::put_v(&mut *v_willBeParent, (method_call(&(method_call(&*v_fromDataKeys, &crate::lit!("slice"), &[n(0.0_f64), add(&(if (truthy(&*v_t_15)) { v_t_15.clone() } else { n(0.0_f64) }), &n(1.0_f64))?], false, false, "fromDataKeys.slice")?), &crate::lit!("equals"), &[(method_call(&*v_toDataKeys, &crate::lit!("push"), &[v_toIndex.clone()], false, false, "toDataKeys.push")?)], false, false, "")?));
        crate::rt::put_v(&mut *v_willBeDirectRoot, (method_call(&*v_fromDataKeys, &crate::lit!("equals"), &[(method_call(&*v_toDataKeys, &crate::lit!("push"), &[v_toIndex.clone()], false, false, "toDataKeys.push")?)], false, false, "fromDataKeys.equals")?));
        crate::rt::put_v(&mut *v_value_20, p_KitDnd_DndIntents_value(&[], &[])?);
        return Ok(obj_lit(vec![("isParent", (if (truthy(&*v_willBeParent)) { V::Bool(strict_eq(&arith("sub", &member_lit(&*v_fromDataKeys, "size")?, &member_lit(&*v_toDataKeys, "size")?)?, &n(1.0_f64))) } else { v_willBeParent.clone() })), ("willBeParent", v_willBeParent.clone()), ("willBeDirectRoot", v_willBeDirectRoot.clone()), ("level", member_lit(&*v_value_20, "up")?)]));
    } else {
        if !(truthy(&((method_call(&*v_fromDataKeys, &crate::lit!("equals"), &[v_toDataKeys.clone()], false, false, "fromDataKeys.equals")?)))) {
            return Ok(obj_lit(vec![("level", member_lit(&(p_KitDnd_DndIntents_value(&[], &[])?), "switch")?)]));
        } else if (match (&*v_fromIndex, &*v_toIndex,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) == (*scalar_1)), _ => (strict_eq(&*v_fromIndex, &*v_toIndex)) }) {
            return Ok(V::Undef);
        } else {
            crate::rt::put_v(&mut *v_wasBeforeRelative, (match (&*v_fromIndex, &*v_toIndex,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", &*v_fromIndex, &*v_toIndex)? }));
            crate::rt::put_v(&mut *v_value_23, p_KitDnd_DndIntents_value(&[], &[])?);
            if (truthy(&*v_wasBeforeRelative)) {
                crate::rt::put_v(&mut *v_t_26, member_lit(&(p_KitDnd_DndIntents_value(&[], &[])?), "down")?);
            } else {
                crate::rt::put_v(&mut *v_t_26, member_lit(&(p_KitDnd_DndIntents_value(&[], &[])?), "up")?);
            }
            return Ok(obj_lit(vec![("wasBeforeRelative", v_wasBeforeRelative.clone()), ("level", member_lit(&*v_value_23, "same")?), ("container", v_t_26.clone())]));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// calcIntentDataKeys (packages/kit-dnd/src/calcIntentDataKeys/calcIntentDataKeys.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/calcIntentDataKeys/calcIntentDataKeys.ts:11#calcIntentDataKeys
pub fn p_calcIntentDataKeys_calcIntentDataKeys(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_useOnIntentuseOnIntent_ToIndexToDataKeysFromDataKeys::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_calcIntentDataKeys_calcIntentDataKeys(bound, &a_0);
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_toRelativeLeadingKeys = crate::rt::Lv::undef();
    let mut v_toIndexRelativeFirst = crate::rt::Lv::undef();
    let mut v_willBeParent = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_wasBeforeRelative = crate::rt::Lv::undef();
    let mut v_value_13 = crate::rt::Lv::undef();
    let mut v_t_15 = crate::rt::Lv::undef();
    let mut v_willBeDirectRoot = crate::rt::Lv::undef();
    let mut v_value_20 = crate::rt::Lv::undef();
    let mut v_value_23 = crate::rt::Lv::undef();
    let mut v_t_26 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("toIndex"), &V::Null)?);
    let mut v_toIndex = crate::rt::Lv::of((member_lit(v_arg_0, "toIndex")?));
    let mut v_toDataKeys = crate::rt::Lv::of((member_lit(v_arg_0, "toDataKeys")?));
    let mut v_fromIndex = crate::rt::Lv::of((member_lit(v_arg_0, "fromIndex")?));
    let mut v_fromDataKeys = crate::rt::Lv::of((member_lit(v_arg_0, "fromDataKeys")?));
    if truthy(&compare("lt", &member_lit(&*v_fromDataKeys, "size")?, &member_lit(&*v_toDataKeys, "size")?)?) {
        crate::rt::put_v(&mut *v_toRelativeLeadingKeys, (method_call(&*v_toDataKeys, &crate::lit!("slice"), &[n(0.0_f64), add(&member_lit(&*v_fromDataKeys, "size")?, &n(1.0_f64))?], false, false, "toDataKeys.slice")?));
        crate::rt::put_v(&mut *v_toIndexRelativeFirst, (method_call(&*v_toRelativeLeadingKeys, &crate::lit!("last"), &[], false, false, "toRelativeLeadingKeys.last")?));
        crate::rt::put_v(&mut *v_willBeParent, (method_call(&*v_toRelativeLeadingKeys, &crate::lit!("equals"), &[(method_call(&*v_fromDataKeys, &crate::lit!("push"), &[v_fromIndex.clone()], false, false, "fromDataKeys.push")?)], false, false, "toRelativeLeadingKeys.equals")?));
        crate::rt::put_v(&mut *v_t_12, V::Bool(type_is(&*v_toIndexRelativeFirst, "number")));
        if truthy(&*v_t_12) {
            crate::rt::put_v(&mut *v_t_12, (method_call(&(method_call(&*v_toRelativeLeadingKeys, &crate::lit!("splice"), &[n(-1.0_f64), n(1.0_f64)], false, false, "toRelativeLeadingKeys.splice")?), &crate::lit!("equals"), &[v_fromDataKeys.clone()], false, false, "")?));
        }
        crate::rt::put_v(&mut *v_wasBeforeRelative, (if (truthy(&*v_t_12)) { (match (&*v_fromIndex, &*v_toIndexRelativeFirst,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", &*v_fromIndex, &*v_toIndexRelativeFirst)? }) } else { v_t_12.clone() }));
        crate::rt::put_v(&mut *v_value_13, p_KitDnd_DndIntents_value(&[], &[])?);
        return Ok(obj_lit(vec![("wasBeforeRelative", v_wasBeforeRelative.clone()), ("willBeParent", v_willBeParent.clone()), ("level", member_lit(&*v_value_13, "down")?)]));
    } else if truthy(&compare("gt", &member_lit(&*v_fromDataKeys, "size")?, &member_lit(&*v_toDataKeys, "size")?)?) {
        crate::rt::put_v(&mut *v_t_15, member_lit(&*v_toDataKeys, "size")?);
        crate::rt::put_v(&mut *v_willBeParent, (method_call(&(method_call(&*v_fromDataKeys, &crate::lit!("slice"), &[n(0.0_f64), add(&(if (truthy(&*v_t_15)) { v_t_15.clone() } else { n(0.0_f64) }), &n(1.0_f64))?], false, false, "fromDataKeys.slice")?), &crate::lit!("equals"), &[(method_call(&*v_toDataKeys, &crate::lit!("push"), &[v_toIndex.clone()], false, false, "toDataKeys.push")?)], false, false, "")?));
        crate::rt::put_v(&mut *v_willBeDirectRoot, (method_call(&*v_fromDataKeys, &crate::lit!("equals"), &[(method_call(&*v_toDataKeys, &crate::lit!("push"), &[v_toIndex.clone()], false, false, "toDataKeys.push")?)], false, false, "fromDataKeys.equals")?));
        crate::rt::put_v(&mut *v_value_20, p_KitDnd_DndIntents_value(&[], &[])?);
        return Ok(obj_lit(vec![("isParent", (if (truthy(&*v_willBeParent)) { V::Bool(strict_eq(&arith("sub", &member_lit(&*v_fromDataKeys, "size")?, &member_lit(&*v_toDataKeys, "size")?)?, &n(1.0_f64))) } else { v_willBeParent.clone() })), ("willBeParent", v_willBeParent.clone()), ("willBeDirectRoot", v_willBeDirectRoot.clone()), ("level", member_lit(&*v_value_20, "up")?)]));
    } else {
        if !(truthy(&((method_call(&*v_fromDataKeys, &crate::lit!("equals"), &[v_toDataKeys.clone()], false, false, "fromDataKeys.equals")?)))) {
            return Ok(obj_lit(vec![("level", member_lit(&(p_KitDnd_DndIntents_value(&[], &[])?), "switch")?)]));
        } else if (match (&*v_fromIndex, &*v_toIndex,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) == (*scalar_1)), _ => (strict_eq(&*v_fromIndex, &*v_toIndex)) }) {
            return Ok(V::Undef);
        } else {
            crate::rt::put_v(&mut *v_wasBeforeRelative, (match (&*v_fromIndex, &*v_toIndex,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", &*v_fromIndex, &*v_toIndex)? }));
            crate::rt::put_v(&mut *v_value_23, p_KitDnd_DndIntents_value(&[], &[])?);
            if (truthy(&*v_wasBeforeRelative)) {
                crate::rt::put_v(&mut *v_t_26, member_lit(&(p_KitDnd_DndIntents_value(&[], &[])?), "down")?);
            } else {
                crate::rt::put_v(&mut *v_t_26, member_lit(&(p_KitDnd_DndIntents_value(&[], &[])?), "up")?);
            }
            return Ok(obj_lit(vec![("wasBeforeRelative", v_wasBeforeRelative.clone()), ("level", member_lit(&*v_value_23, "same")?), ("container", v_t_26.clone())]));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of genId_genId (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_genId_genId(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_genId_genId(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_length = arg(args, 0);
    let mut v_prefix = arg(args, 1);
    if matches!(v_length, V::Undef) {
        crate::rt::put_v(&mut v_length, n(9.0_f64));
    }
    if matches!(v_prefix, V::Undef) {
        crate::rt::put_v(&mut v_prefix, crate::lit!("_"));
    }
    return Ok(add(&(v_prefix.clone()), &(method_call(&(method_call(&(adapters::port("js.Math.random", &[], "Math.random")?), &crate::lit!("toString"), &[n(36.0_f64)], false, false, "")?), &crate::lit!("slice"), &[n(2.0_f64), v_length.clone()], false, false, "")?))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// genId (packages/kit-dnd/src/genId/genId.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/genId/genId.ts:19#genId
pub fn p_genId_genId(bound: &[V], args: &[V]) -> R {
    let mut v_length = arg(args, 0);
    let mut v_prefix = arg(args, 1);
    if matches!(v_length, V::Undef) {
        crate::rt::put_v(&mut v_length, n(9.0_f64));
    }
    if matches!(v_prefix, V::Undef) {
        crate::rt::put_v(&mut v_prefix, crate::lit!("_"));
    }
    return Ok(add(&(v_prefix.clone()), &(method_call(&(method_call(&(adapters::port("js.Math.random", &[], "Math.random")?), &crate::lit!("toString"), &[n(36.0_f64)], false, false, "")?), &crate::lit!("slice"), &[n(2.0_f64), v_length.clone()], false, false, "")?))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DndIntents (made once)
/// @origin @ui-schema/kit-dnd@0.0.0/KitDnd/KitDnd.ts:35#DndIntents (made once)
pub fn p_KitDnd_DndIntents_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_KitDnd_DndIntents_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_KitDnd_DndIntents_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("KitDnd_DndIntents_value"))?) {
        return Ok(property(&v_app, &crate::lit!("KitDnd_DndIntents_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("KitDnd_DndIntents_value"), obj_lit(vec![("switch", crate::lit!("switch")), ("same", crate::lit!("same")), ("up", crate::lit!("up")), ("down", crate::lit!("down")), ("left", crate::lit!("left")), ("right", crate::lit!("right"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("KitDnd_DndIntents_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// KitDndProviderContext (made once)
/// @origin @ui-schema/kit-dnd@0.0.0/KitDndProvider/KitDndProvider.tsx:12#KitDndProviderContext (made once)
pub fn p_KitDndProvider_KitDndProviderContext_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("KitDndProvider_KitDndProviderContext_value"))?) {
        return Ok(property(&v_app, &crate::lit!("KitDndProvider_KitDndProviderContext_value"))?);
    } else {
        crate::rt::put_v(&mut *v_port_1, adapters::context_new(&[V::Undef]) /* state.context */?);
        let _ = put(&v_app, &crate::lit!("KitDndProvider_KitDndProviderContext_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("KitDndProvider_KitDndProviderContext_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of KitDndProvider_useKitDnd () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_KitDndProvider_useKitDnd(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_KitDndProvider_useKitDnd(bound)); }
    return Ok((adapters::context_read(&[(p_KitDndProvider_KitDndProviderContext_value(&[], &[])?)]) /* state.read */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useKitDnd (packages/kit-dnd/src/KitDndProvider/KitDndProvider.tsx)
/// @origin @ui-schema/kit-dnd@0.0.0/KitDndProvider/KitDndProvider.tsx:14#useKitDnd
pub fn p_KitDndProvider_useKitDnd(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_KitDndProvider_useKitDnd(bound);
        }
    }
    return Ok((adapters::context_read(&[(p_KitDndProvider_KitDndProviderContext_value(&[], &[])?)]) /* state.read */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of KitDndProvider_KitDndProvider (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_KitDndProvider_KitDndProvider(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_KitDndProvider_KitDndProvider(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("children"), &V::Null)?);
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_onMove = crate::rt::Lv::of((member_lit(v_arg_0, "onMove")?));
    let mut v_scope = crate::rt::Lv::of((member_lit(v_arg_0, "scope")?));
    let mut v_ctx = crate::rt::Lv::of((adapters::derived(&[proc_value(p_KitDndProvider_KitDndProvider_lambda_156, vec![v_onMove.clone(), v_scope.clone()], ""), arr(vec![v_onMove.clone(), v_scope.clone()])]) /* state.derived */?));
    return Ok((adapters::element(member_lit(&(p_KitDndProvider_KitDndProviderContext_value(&[], &[])?), "Provider")?, &[("value", v_ctx.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// KitDndProvider (packages/kit-dnd/src/KitDndProvider/KitDndProvider.tsx)
/// @origin @ui-schema/kit-dnd@0.0.0/KitDndProvider/KitDndProvider.tsx:16#KitDndProvider
pub fn p_KitDndProvider_KitDndProvider(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_KitDndProvider_KitDndProvider(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("children"), &V::Null)?);
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_onMove = crate::rt::Lv::of((member_lit(v_arg_0, "onMove")?));
    let mut v_scope = crate::rt::Lv::of((member_lit(v_arg_0, "scope")?));
    let mut v_ctx = crate::rt::Lv::of((adapters::derived(&[proc_value(p_KitDndProvider_KitDndProvider_lambda_156, vec![v_onMove.clone(), v_scope.clone()], ""), arr(vec![v_onMove.clone(), v_scope.clone()])]) /* state.derived */?));
    return Ok((adapters::element(member_lit(&(p_KitDndProvider_KitDndProviderContext_value(&[], &[])?), "Provider")?, &[("value", v_ctx.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useDraggable_useDraggable (&std::rc::Rc<R_AreaRendererAreaRendererBase_ItemAllowedTypesRefRoot>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useDraggable_useDraggable(bound: &[V], a_0: &std::rc::Rc<R_AreaRendererAreaRendererBase_ItemAllowedTypesRefRoot>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useDraggable_useDraggable(bound, a_0)); }
    let mut t_arg_0: Option<std::rc::Rc<R_AreaRendererAreaRendererBase_ItemAllowedTypesRefRoot>> = Some(a_0.clone());
    let mut g_arg_0 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_port_22 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_port_28 = crate::rt::Lv::undef();
    let mut v_port_33 = crate::rt::Lv::undef();
    let mut v_port_38 = crate::rt::Lv::undef();
    let mut v_port_40 = crate::rt::Lv::undef();
    let mut v_port_41 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&(match &t_arg_0 { Some(r) => r.to_v(), None => g_arg_0.clone() }), &crate::lit!("item"), &V::Null)?);
    let mut v_item = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_item.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "item")? })));
    let mut v_allowedTypes = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_allowedTypes.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "allowedTypes")? })));
    let mut v_localScope = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_scope.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "scope")? })));
    let mut v_refRoot = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_refRoot.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "refRoot")? })));
    let mut v_port_7 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[V::Bool(false)]) /* state.cell */)?)], "")?);
    let mut v_done_8 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_9 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_8)) {
        crate::rt::put_v(&mut *v_port_10, adapters::loop_port("next", &[v_port_7.clone()], "")?);
        if truthy(&member_lit(&*v_port_10, "done")?) {
            crate::rt::put_v(&mut *v_done_8, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_9, member_lit(&*v_port_10, "value")?);
        }
    }
    let mut v_disableDrag = crate::rt::Lv::of(v_part_9.clone());
    let mut v_part_11 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_8)) {
        crate::rt::put_v(&mut *v_port_12, adapters::loop_port("next", &[v_port_7.clone()], "")?);
        if truthy(&member_lit(&*v_port_12, "done")?) {
            crate::rt::put_v(&mut *v_done_8, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_11, member_lit(&*v_port_12, "value")?);
        }
    }
    let mut v_setDisableDrag = crate::rt::Lv::of(v_part_11.clone());
    if truthy(&not(&*v_done_8)) {
        crate::rt::put_v(&mut *v_port_13, adapters::port("js.iteratorClose", &[v_port_7.clone()], "")?);
    }
    let mut v_r_14 = crate::rt::Lv::of(p_KitDndProvider_useKitDnd(&[], &[])?);
    let mut v_check_15 = crate::rt::Lv::of(destructure(&*v_r_14, &crate::lit!("onMove"), &V::Null)?);
    let mut v_onMove = crate::rt::Lv::of((member_lit(&*v_r_14, "onMove")?));
    let mut v_scope = crate::rt::Lv::of((member_lit(&*v_r_14, "scope")?));
    let mut v_port_19 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::dnd_port("react-dnd.useDrop", &[proc_value(p_useDraggable_useDraggable_lambda_157, vec![v_localScope.clone(), v_scope.clone(), v_item.clone(), v_allowedTypes.clone(), v_onMove.clone(), v_refRoot.clone()], ""), arr(vec![v_item.clone(), v_localScope.clone(), v_scope.clone(), v_allowedTypes.clone(), v_refRoot.clone()])], "useDrop"))?)], "")?);
    let mut v_done_20 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_21 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_20)) {
        crate::rt::put_v(&mut *v_port_22, adapters::loop_port("next", &[v_port_19.clone()], "")?);
        if truthy(&member_lit(&*v_port_22, "done")?) {
            crate::rt::put_v(&mut *v_done_20, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_21, member_lit(&*v_port_22, "value")?);
        }
    }
    let mut v_check_23 = crate::rt::Lv::of(destructure(&*v_part_21, &crate::lit!("isOver"), &V::Null)?);
    let mut v_isOver = crate::rt::Lv::of((member_lit(&*v_part_21, "isOver")?));
    let mut v_canDrop = crate::rt::Lv::of((member_lit(&*v_part_21, "canDrop")?));
    let mut v_part_26 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_20)) {
        crate::rt::put_v(&mut *v_port_27, adapters::loop_port("next", &[v_port_19.clone()], "")?);
        if truthy(&member_lit(&*v_port_27, "done")?) {
            crate::rt::put_v(&mut *v_done_20, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_26, member_lit(&*v_port_27, "value")?);
        }
    }
    let mut v_drop = crate::rt::Lv::of(v_part_26.clone());
    if truthy(&not(&*v_done_20)) {
        crate::rt::put_v(&mut *v_port_28, adapters::port("js.iteratorClose", &[v_port_19.clone()], "")?);
    }
    let mut v_port_30 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::dnd_port("react-dnd.useDrag", &[proc_value(p_useDraggable_useDraggable_lambda_158, vec![v_localScope.clone(), v_scope.clone(), v_item.clone(), v_disableDrag.clone()], ""), arr(vec![v_item.clone(), v_localScope.clone(), v_scope.clone(), v_disableDrag.clone()])], "useDrag"))?)], "")?);
    let mut v_done_31 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_32 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_31)) {
        crate::rt::put_v(&mut *v_port_33, adapters::loop_port("next", &[v_port_30.clone()], "")?);
        if truthy(&member_lit(&*v_port_33, "done")?) {
            crate::rt::put_v(&mut *v_done_31, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_32, member_lit(&*v_port_33, "value")?);
        }
    }
    let mut v_check_34 = crate::rt::Lv::of(destructure(&*v_part_32, &crate::lit!("canDrag"), &V::Null)?);
    let mut v_canDrag = crate::rt::Lv::of((member_lit(&*v_part_32, "canDrag")?));
    let mut v_isDragging = crate::rt::Lv::of((member_lit(&*v_part_32, "isDragging")?));
    let mut v_part_37 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_31)) {
        crate::rt::put_v(&mut *v_port_38, adapters::loop_port("next", &[v_port_30.clone()], "")?);
        if truthy(&member_lit(&*v_port_38, "done")?) {
            crate::rt::put_v(&mut *v_done_31, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_37, member_lit(&*v_port_38, "value")?);
        }
    }
    let mut v_drag = crate::rt::Lv::of(v_part_37.clone());
    let mut v_part_39 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_31)) {
        crate::rt::put_v(&mut *v_port_40, adapters::loop_port("next", &[v_port_30.clone()], "")?);
        if truthy(&member_lit(&*v_port_40, "done")?) {
            crate::rt::put_v(&mut *v_done_31, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_39, member_lit(&*v_port_40, "value")?);
        }
    }
    let mut v_preview = crate::rt::Lv::of(v_part_39.clone());
    if truthy(&not(&*v_done_31)) {
        crate::rt::put_v(&mut *v_port_41, adapters::port("js.iteratorClose", &[v_port_30.clone()], "")?);
    }
    return Ok(obj_lit(vec![("isOver", v_isOver.clone()), ("canDrop", v_canDrop.clone()), ("drop", v_drop.clone()), ("isDragging", v_isDragging.clone()), ("drag", v_drag.clone()), ("preview", v_preview.clone()), ("setDisableDrag", v_setDisableDrag.clone()), ("canDrag", (if (truthy(&*v_canDrag)) { not(&V::Bool(truthy(&*v_disableDrag))) } else { v_canDrag.clone() }))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useDraggable (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:25#useDraggable
pub fn p_useDraggable_useDraggable(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AreaRendererAreaRendererBase_ItemAllowedTypesRefRoot::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_useDraggable_useDraggable(bound, &a_0);
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_port_22 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_port_28 = crate::rt::Lv::undef();
    let mut v_port_33 = crate::rt::Lv::undef();
    let mut v_port_38 = crate::rt::Lv::undef();
    let mut v_port_40 = crate::rt::Lv::undef();
    let mut v_port_41 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("item"), &V::Null)?);
    let mut v_item = crate::rt::Lv::of((member_lit(v_arg_0, "item")?));
    let mut v_allowedTypes = crate::rt::Lv::of((member_lit(v_arg_0, "allowedTypes")?));
    let mut v_localScope = crate::rt::Lv::of((member_lit(v_arg_0, "scope")?));
    let mut v_refRoot = crate::rt::Lv::of((member_lit(v_arg_0, "refRoot")?));
    let mut v_port_7 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[V::Bool(false)]) /* state.cell */)?)], "")?);
    let mut v_done_8 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_9 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_8)) {
        crate::rt::put_v(&mut *v_port_10, adapters::loop_port("next", &[v_port_7.clone()], "")?);
        if truthy(&member_lit(&*v_port_10, "done")?) {
            crate::rt::put_v(&mut *v_done_8, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_9, member_lit(&*v_port_10, "value")?);
        }
    }
    let mut v_disableDrag = crate::rt::Lv::of(v_part_9.clone());
    let mut v_part_11 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_8)) {
        crate::rt::put_v(&mut *v_port_12, adapters::loop_port("next", &[v_port_7.clone()], "")?);
        if truthy(&member_lit(&*v_port_12, "done")?) {
            crate::rt::put_v(&mut *v_done_8, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_11, member_lit(&*v_port_12, "value")?);
        }
    }
    let mut v_setDisableDrag = crate::rt::Lv::of(v_part_11.clone());
    if truthy(&not(&*v_done_8)) {
        crate::rt::put_v(&mut *v_port_13, adapters::port("js.iteratorClose", &[v_port_7.clone()], "")?);
    }
    let mut v_r_14 = crate::rt::Lv::of(p_KitDndProvider_useKitDnd(&[], &[])?);
    let mut v_check_15 = crate::rt::Lv::of(destructure(&*v_r_14, &crate::lit!("onMove"), &V::Null)?);
    let mut v_onMove = crate::rt::Lv::of((member_lit(&*v_r_14, "onMove")?));
    let mut v_scope = crate::rt::Lv::of((member_lit(&*v_r_14, "scope")?));
    let mut v_port_19 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::dnd_port("react-dnd.useDrop", &[proc_value(p_useDraggable_useDraggable_lambda_157, vec![v_localScope.clone(), v_scope.clone(), v_item.clone(), v_allowedTypes.clone(), v_onMove.clone(), v_refRoot.clone()], ""), arr(vec![v_item.clone(), v_localScope.clone(), v_scope.clone(), v_allowedTypes.clone(), v_refRoot.clone()])], "useDrop"))?)], "")?);
    let mut v_done_20 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_21 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_20)) {
        crate::rt::put_v(&mut *v_port_22, adapters::loop_port("next", &[v_port_19.clone()], "")?);
        if truthy(&member_lit(&*v_port_22, "done")?) {
            crate::rt::put_v(&mut *v_done_20, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_21, member_lit(&*v_port_22, "value")?);
        }
    }
    let mut v_check_23 = crate::rt::Lv::of(destructure(&*v_part_21, &crate::lit!("isOver"), &V::Null)?);
    let mut v_isOver = crate::rt::Lv::of((member_lit(&*v_part_21, "isOver")?));
    let mut v_canDrop = crate::rt::Lv::of((member_lit(&*v_part_21, "canDrop")?));
    let mut v_part_26 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_20)) {
        crate::rt::put_v(&mut *v_port_27, adapters::loop_port("next", &[v_port_19.clone()], "")?);
        if truthy(&member_lit(&*v_port_27, "done")?) {
            crate::rt::put_v(&mut *v_done_20, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_26, member_lit(&*v_port_27, "value")?);
        }
    }
    let mut v_drop = crate::rt::Lv::of(v_part_26.clone());
    if truthy(&not(&*v_done_20)) {
        crate::rt::put_v(&mut *v_port_28, adapters::port("js.iteratorClose", &[v_port_19.clone()], "")?);
    }
    let mut v_port_30 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::dnd_port("react-dnd.useDrag", &[proc_value(p_useDraggable_useDraggable_lambda_158, vec![v_localScope.clone(), v_scope.clone(), v_item.clone(), v_disableDrag.clone()], ""), arr(vec![v_item.clone(), v_localScope.clone(), v_scope.clone(), v_disableDrag.clone()])], "useDrag"))?)], "")?);
    let mut v_done_31 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_32 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_31)) {
        crate::rt::put_v(&mut *v_port_33, adapters::loop_port("next", &[v_port_30.clone()], "")?);
        if truthy(&member_lit(&*v_port_33, "done")?) {
            crate::rt::put_v(&mut *v_done_31, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_32, member_lit(&*v_port_33, "value")?);
        }
    }
    let mut v_check_34 = crate::rt::Lv::of(destructure(&*v_part_32, &crate::lit!("canDrag"), &V::Null)?);
    let mut v_canDrag = crate::rt::Lv::of((member_lit(&*v_part_32, "canDrag")?));
    let mut v_isDragging = crate::rt::Lv::of((member_lit(&*v_part_32, "isDragging")?));
    let mut v_part_37 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_31)) {
        crate::rt::put_v(&mut *v_port_38, adapters::loop_port("next", &[v_port_30.clone()], "")?);
        if truthy(&member_lit(&*v_port_38, "done")?) {
            crate::rt::put_v(&mut *v_done_31, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_37, member_lit(&*v_port_38, "value")?);
        }
    }
    let mut v_drag = crate::rt::Lv::of(v_part_37.clone());
    let mut v_part_39 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_31)) {
        crate::rt::put_v(&mut *v_port_40, adapters::loop_port("next", &[v_port_30.clone()], "")?);
        if truthy(&member_lit(&*v_port_40, "done")?) {
            crate::rt::put_v(&mut *v_done_31, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_39, member_lit(&*v_port_40, "value")?);
        }
    }
    let mut v_preview = crate::rt::Lv::of(v_part_39.clone());
    if truthy(&not(&*v_done_31)) {
        crate::rt::put_v(&mut *v_port_41, adapters::port("js.iteratorClose", &[v_port_30.clone()], "")?);
    }
    return Ok(obj_lit(vec![("isOver", v_isOver.clone()), ("canDrop", v_canDrop.clone()), ("drop", v_drop.clone()), ("isDragging", v_isDragging.clone()), ("drag", v_drag.clone()), ("preview", v_preview.clone()), ("setDisableDrag", v_setDisableDrag.clone()), ("canDrag", (if (truthy(&*v_canDrag)) { not(&V::Bool(truthy(&*v_disableDrag))) } else { v_canDrag.clone() }))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useOnIntent_useOnIntent (&std::rc::Rc<R_aoscreen_EdgeSize>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useOnIntent_useOnIntent(bound: &[V], a_0: &std::rc::Rc<R_aoscreen_EdgeSize>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useOnIntent_useOnIntent(bound, a_0)); }
    let mut t_arg_0: Option<std::rc::Rc<R_aoscreen_EdgeSize>> = Some(a_0.clone());
    let mut g_arg_0 = crate::rt::Lv::undef();
    if (t_arg_0.is_none() && matches!(*g_arg_0, V::Undef)) {
        t_arg_0 = Some({ let mut r: R_aoscreen_EdgeSize = R_aoscreen_EdgeSize { f_edgeSize: None, ..Default::default() }; std::rc::Rc::new(r) });
    }
    let mut v_check_1 = crate::rt::Lv::of(destructure(&(match &t_arg_0 { Some(r) => r.to_v(), None => g_arg_0.clone() }), &crate::lit!("cols"), &V::Null)?);
    let mut v_cols = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.get_dyn("cols"), None => member_lit(&*g_arg_0, "cols")? })));
    let mut v_edgeSize = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_edgeSize.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "edgeSize")? })));
    return Ok(obj_lit(vec![("onIntent", ((adapters::derived_fn(&[proc_value(p_useOnIntent_useOnIntent_lambda_159, vec![((adapters::ref_cell(&[V::Undef]) /* state.ref */?)), v_cols.clone(), v_edgeSize.clone()], ""), arr(vec![v_cols.clone(), v_edgeSize.clone()])]) /* state.derived-function */?)))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useOnIntent (packages/kit-dnd/src/useOnIntent/useOnIntent.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useOnIntent/useOnIntent.ts:21#useOnIntent
pub fn p_useOnIntent_useOnIntent(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_aoscreen_EdgeSize::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_useOnIntent_useOnIntent(bound, &a_0);
        }
    }
    let mut v_arg_0 = arg(args, 0);
    if matches!(v_arg_0, V::Undef) {
        crate::rt::put_v(&mut v_arg_0, obj(vec![]));
    }
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("cols"), &V::Null)?);
    let mut v_cols = crate::rt::Lv::of((member_lit(&v_arg_0, "cols")?));
    let mut v_edgeSize = crate::rt::Lv::of((member_lit(&v_arg_0, "edgeSize")?));
    return Ok(obj_lit(vec![("onIntent", ((adapters::derived_fn(&[proc_value(p_useOnIntent_useOnIntent_lambda_159, vec![((adapters::ref_cell(&[V::Undef]) /* state.ref */?)), v_cols.clone(), v_edgeSize.clone()], ""), arr(vec![v_cols.clone(), v_edgeSize.clone()])]) /* state.derived-function */?)))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of addNestKey_addNestKey (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_addNestKey_addNestKey(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_addNestKey_addNestKey(bound, a_0, a_1)); }
    let v_nestKey: &V = a_0;
    let v_keys: &V = a_1;
    let mut v_port_1 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::undef();
    if (truthy(v_nestKey)) {
        crate::rt::put_v(&mut *v_port_1, adapters::port("immutable.List", &[arr(vec![])], "List")?);
        crate::rt::put_v(&mut *v_t_3, (adapters::walk_direct("immutable.reduce", &(*v_keys).clone(), p_addNestKey_addNestKey_lambda_160, &[(*v_nestKey).clone()], &[v_port_1.clone()], "keys.reduce")?));
    } else {
        crate::rt::put_v(&mut *v_t_3, (*v_keys).clone());
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// addNestKey (packages/kit-dnd/src/Utils/addNestKey/addNestKey.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/Utils/addNestKey/addNestKey.ts:3#addNestKey
pub fn p_addNestKey_addNestKey(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_addNestKey_addNestKey(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_nestKey = args.get(0).unwrap_or(&V::Undef);
    let v_keys = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::undef();
    if (truthy(v_nestKey)) {
        crate::rt::put_v(&mut *v_port_1, adapters::port("immutable.List", &[arr(vec![])], "List")?);
        crate::rt::put_v(&mut *v_t_3, (adapters::walk_direct("immutable.reduce", &(*v_keys).clone(), p_addNestKey_addNestKey_lambda_160, &[(*v_nestKey).clone()], &[v_port_1.clone()], "keys.reduce")?));
    } else {
        crate::rt::put_v(&mut *v_t_3, (*v_keys).clone());
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of checkIsOtherTarget_checkIsOtherTarget (&std::rc::Rc<R_useOnIntentuseOnIntent_ToIndexToDataKeysFromIndex>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_checkIsOtherTarget_checkIsOtherTarget(bound: &[V], a_0: &std::rc::Rc<R_useOnIntentuseOnIntent_ToIndexToDataKeysFromIndex>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_checkIsOtherTarget_checkIsOtherTarget(bound, a_0)); }
    let mut t_arg_0: Option<std::rc::Rc<R_useOnIntentuseOnIntent_ToIndexToDataKeysFromIndex>> = Some(a_0.clone());
    let mut g_arg_0 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&(match &t_arg_0 { Some(r) => r.to_v(), None => g_arg_0.clone() }), &crate::lit!("toIndex"), &V::Null)?);
    let mut v_toIndex = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_toIndex.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "toIndex")? })));
    let mut v_toDataKeys = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_toDataKeys.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "toDataKeys")? })));
    let mut v_fromIndex = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_fromIndex.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "fromIndex")? })));
    return Ok({ let t = not(&V::Bool(truthy(&((method_call(&(((match &t_arg_0 { Some(r) => r.f_fromDataKeys.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "fromDataKeys")? }))), &crate::lit!("equals"), &[v_toDataKeys.clone()], false, false, "fromDataKeys.equals")?))))); if truthy(&t) { t } else { (match (&*v_toIndex, &*v_fromIndex,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) != (*scalar_1))), _ => V::Bool(!strict_eq(&*v_toIndex, &*v_fromIndex)) }) } });
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// checkIsOtherTarget (packages/kit-dnd/src/Utils/checkIsOtherTarget/checkIsOtherTarget.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/Utils/checkIsOtherTarget/checkIsOtherTarget.ts:3#checkIsOtherTarget
pub fn p_checkIsOtherTarget_checkIsOtherTarget(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_useOnIntentuseOnIntent_ToIndexToDataKeysFromIndex::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_checkIsOtherTarget_checkIsOtherTarget(bound, &a_0);
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("toIndex"), &V::Null)?);
    let mut v_toIndex = crate::rt::Lv::of((member_lit(v_arg_0, "toIndex")?));
    let mut v_toDataKeys = crate::rt::Lv::of((member_lit(v_arg_0, "toDataKeys")?));
    let mut v_fromIndex = crate::rt::Lv::of((member_lit(v_arg_0, "fromIndex")?));
    return Ok({ let t = not(&V::Bool(truthy(&((method_call(&((member_lit(v_arg_0, "fromDataKeys")?)), &crate::lit!("equals"), &[v_toDataKeys.clone()], false, false, "fromDataKeys.equals")?))))); if truthy(&t) { t } else { (match (&*v_toIndex, &*v_fromIndex,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) != (*scalar_1))), _ => V::Bool(!strict_eq(&*v_toIndex, &*v_fromIndex)) }) } });
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// moveDraggedValue (packages/kit-dnd/src/Utils/moveDraggedValue/moveDraggedValue.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/Utils/moveDraggedValue/moveDraggedValue.ts:12#moveDraggedValue
pub fn p_moveDraggedValue_moveDraggedValue(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let v_fromKeys = args.get(1).unwrap_or(&V::Undef);
    let v_fromIndex = args.get(2).unwrap_or(&V::Undef);
    let v_toKeys = args.get(3).unwrap_or(&V::Undef);
    let v_toIndex = args.get(4).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::lib_method("immutable.push", &[(*v_fromKeys).clone(), (*v_fromIndex).clone()], "fromKeys.push")?);
    let mut v_item = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_store.clone(), v_port_1.clone()], "store.getIn")?));
    v_store = (adapters::lib_method("immutable.updateIn", &[(adapters::lib_method("immutable.updateIn", &[v_store.clone(), (*v_fromKeys).clone(), proc_value(p_moveDraggedValue_moveDraggedValue_lambda_161, vec![(*v_fromIndex).clone(), (*v_fromKeys).clone()], "")], "")?), (*v_toKeys).clone(), proc_value(p_moveDraggedValue_moveDraggedValue_lambda_162, vec![(*v_toIndex).clone(), v_item.clone(), (*v_toKeys).clone()], "")], "")?);
    return Ok(v_store.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of KitDndProvider_KitDndProvider_lambda_156 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_KitDndProvider_KitDndProvider_lambda_156(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_KitDndProvider_KitDndProvider_lambda_156(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_onMove = V::Undef;
    let v_onMove: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onMove) };
    let mut ao_h_scope = V::Undef;
    let v_scope: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_scope) };
    return Ok(obj_lit(vec![("onMove", v_onMove.clone()), ("scope", v_scope.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// KitDndProvider_KitDndProvider_lambda_156 (packages/kit-dnd/src/KitDndProvider/KitDndProvider.tsx)
/// @origin @ui-schema/kit-dnd@0.0.0/KitDndProvider/KitDndProvider.tsx:23#KitDndProvider_KitDndProvider_lambda_156
pub fn p_KitDndProvider_KitDndProvider_lambda_156(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_onMove = V::Undef;
    let v_onMove: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onMove) };
    let mut ao_h_scope = V::Undef;
    let v_scope: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_scope) };
    return Ok(obj_lit(vec![("onMove", v_onMove.clone()), ("scope", v_scope.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useDraggable_useDraggable_lambda_157 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useDraggable_useDraggable_lambda_157(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useDraggable_useDraggable_lambda_157(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_localScope = V::Undef;
    let v_localScope: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_localScope) };
    let mut ao_h_scope = V::Undef;
    let v_scope: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_scope) };
    let mut ao_h_item = V::Undef;
    let v_item: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_item) };
    let mut ao_h_allowedTypes = V::Undef;
    let v_allowedTypes: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_allowedTypes) };
    let mut ao_h_onMove = V::Undef;
    let v_onMove: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_onMove) };
    let mut ao_h_refRoot = V::Undef;
    let v_refRoot: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_refRoot) };
    let mut v_method_1 = crate::rt::Lv::of(proc_value(p_useDraggable_useDraggable_lambda_157_lambda_281, vec![v_onMove.clone(), v_refRoot.clone(), v_item.clone()], "hover"));
    return Ok(obj_lit(vec![("accept", (if (truthy(&v_localScope)) { v_localScope.clone() } else { (if (truthy(&v_scope)) { add(&crate::lit!("_"), &v_scope)? } else { crate::lit!("_") }) })), ("options", obj(vec![])), ("collect", crate::rt::with_typed(proc_value(p_useDraggable_useDraggable_lambda_157_lambda_279, vec![], "collect"), 4124473496, t_useDraggable_useDraggable_lambda_157_lambda_279 as usize)), ("canDrop", proc_value(p_useDraggable_useDraggable_lambda_157_lambda_280, vec![v_item.clone(), v_allowedTypes.clone()], "canDrop")), ("hover", v_method_1.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useDraggable_useDraggable_lambda_157 (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:51#useDraggable_useDraggable_lambda_157
pub fn p_useDraggable_useDraggable_lambda_157(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_localScope = V::Undef;
    let v_localScope: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_localScope) };
    let mut ao_h_scope = V::Undef;
    let v_scope: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_scope) };
    let mut ao_h_item = V::Undef;
    let v_item: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_item) };
    let mut ao_h_allowedTypes = V::Undef;
    let v_allowedTypes: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_allowedTypes) };
    let mut ao_h_onMove = V::Undef;
    let v_onMove: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_onMove) };
    let mut ao_h_refRoot = V::Undef;
    let v_refRoot: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_refRoot) };
    let mut v_method_1 = crate::rt::Lv::of(proc_value(p_useDraggable_useDraggable_lambda_157_lambda_281, vec![v_onMove.clone(), v_refRoot.clone(), v_item.clone()], "hover"));
    return Ok(obj_lit(vec![("accept", (if (truthy(&v_localScope)) { v_localScope.clone() } else { (if (truthy(&v_scope)) { add(&crate::lit!("_"), &v_scope)? } else { crate::lit!("_") }) })), ("options", obj(vec![])), ("collect", crate::rt::with_typed(proc_value(p_useDraggable_useDraggable_lambda_157_lambda_279, vec![], "collect"), 4124473496, t_useDraggable_useDraggable_lambda_157_lambda_279 as usize)), ("canDrop", proc_value(p_useDraggable_useDraggable_lambda_157_lambda_280, vec![v_item.clone(), v_allowedTypes.clone()], "canDrop")), ("hover", v_method_1.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useDraggable_useDraggable_lambda_158 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useDraggable_useDraggable_lambda_158(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useDraggable_useDraggable_lambda_158(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_localScope = V::Undef;
    let v_localScope: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_localScope) };
    let mut ao_h_scope = V::Undef;
    let v_scope: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_scope) };
    let mut ao_h_item = V::Undef;
    let v_item: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_item) };
    let mut ao_h_disableDrag = V::Undef;
    let v_disableDrag: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_disableDrag) };
    return Ok(obj_lit(vec![("type", (if (truthy(&v_localScope)) { v_localScope.clone() } else { (if (truthy(&v_scope)) { add(&crate::lit!("_"), &v_scope)? } else { crate::lit!("_") }) })), ("item", merge_list(&[v_item.clone()])?), ("collect", crate::rt::with_typed(proc_value(p_useDraggable_useDraggable_lambda_158_lambda_282, vec![], "collect"), 4124473496, t_useDraggable_useDraggable_lambda_158_lambda_282 as usize)), ("canDrag", proc_value(p_useDraggable_useDraggable_lambda_158_lambda_283, vec![v_disableDrag.clone()], "canDrag")), ("isDragging", crate::rt::with_typed(proc_value(p_useDraggable_useDraggable_lambda_158_lambda_284, vec![v_item.clone()], "isDragging"), 4124473496, t_useDraggable_useDraggable_lambda_158_lambda_284 as usize))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useDraggable_useDraggable_lambda_158 (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:83#useDraggable_useDraggable_lambda_158
pub fn p_useDraggable_useDraggable_lambda_158(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_localScope = V::Undef;
    let v_localScope: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_localScope) };
    let mut ao_h_scope = V::Undef;
    let v_scope: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_scope) };
    let mut ao_h_item = V::Undef;
    let v_item: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_item) };
    let mut ao_h_disableDrag = V::Undef;
    let v_disableDrag: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_disableDrag) };
    return Ok(obj_lit(vec![("type", (if (truthy(&v_localScope)) { v_localScope.clone() } else { (if (truthy(&v_scope)) { add(&crate::lit!("_"), &v_scope)? } else { crate::lit!("_") }) })), ("item", merge_list(&[v_item.clone()])?), ("collect", crate::rt::with_typed(proc_value(p_useDraggable_useDraggable_lambda_158_lambda_282, vec![], "collect"), 4124473496, t_useDraggable_useDraggable_lambda_158_lambda_282 as usize)), ("canDrag", proc_value(p_useDraggable_useDraggable_lambda_158_lambda_283, vec![v_disableDrag.clone()], "canDrag")), ("isDragging", crate::rt::with_typed(proc_value(p_useDraggable_useDraggable_lambda_158_lambda_284, vec![v_item.clone()], "isDragging"), 4124473496, t_useDraggable_useDraggable_lambda_158_lambda_284 as usize))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useOnIntent_useOnIntent_lambda_159 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useOnIntent_useOnIntent_lambda_159(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useOnIntent_useOnIntent_lambda_159(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_cb: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_initialHoverClientOffset = V::Undef;
    let v_initialHoverClientOffset: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_initialHoverClientOffset) };
    let mut ao_h_cols = V::Undef;
    let v_cols: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_cols) };
    let mut ao_h_edgeSize = V::Undef;
    let v_edgeSize: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_edgeSize) };
    return Ok(crate::rt::with_typed(proc_value(p_useOnIntent_useOnIntent_lambda_159_lambda_285, vec![v_initialHoverClientOffset.clone(), v_cols.clone(), v_edgeSize.clone(), v_cb.clone()], ""), 2209869151, t_useOnIntent_useOnIntent_lambda_159_lambda_285 as usize));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useOnIntent_useOnIntent_lambda_159 (packages/kit-dnd/src/useOnIntent/useOnIntent.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useOnIntent/useOnIntent.ts:29#useOnIntent_useOnIntent_lambda_159
pub fn p_useOnIntent_useOnIntent_lambda_159(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_cb: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_initialHoverClientOffset = V::Undef;
    let v_initialHoverClientOffset: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_initialHoverClientOffset) };
    let mut ao_h_cols = V::Undef;
    let v_cols: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_cols) };
    let mut ao_h_edgeSize = V::Undef;
    let v_edgeSize: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_edgeSize) };
    return Ok(crate::rt::with_typed(proc_value(p_useOnIntent_useOnIntent_lambda_159_lambda_285, vec![v_initialHoverClientOffset.clone(), v_cols.clone(), v_edgeSize.clone(), v_cb.clone()], ""), 2209869151, t_useOnIntent_useOnIntent_lambda_159_lambda_285 as usize));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of addNestKey_addNestKey_lambda_160 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_addNestKey_addNestKey_lambda_160(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_addNestKey_addNestKey_lambda_160(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_nk: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_sk: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_nestKey = V::Undef;
    let v_nestKey: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_nestKey) };
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("immutable.List", &[arr(vec![v_nestKey.clone()])], "List")?);
    return Ok((adapters::lib_method("immutable.concat", &[v_nk.clone(), v_sk.clone(), v_port_1.clone()], "nk.concat")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// addNestKey_addNestKey_lambda_160 (packages/kit-dnd/src/Utils/addNestKey/addNestKey.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/Utils/addNestKey/addNestKey.ts:6#addNestKey_addNestKey_lambda_160
pub fn p_addNestKey_addNestKey_lambda_160(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_nk: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_sk: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_nestKey = V::Undef;
    let v_nestKey: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_nestKey) };
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("immutable.List", &[arr(vec![v_nestKey.clone()])], "List")?);
    return Ok((adapters::lib_method("immutable.concat", &[v_nk.clone(), v_sk.clone(), v_port_1.clone()], "nk.concat")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of moveDraggedValue_moveDraggedValue_lambda_161 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_moveDraggedValue_moveDraggedValue_lambda_161(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_moveDraggedValue_moveDraggedValue_lambda_161(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_list = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_fromIndex = V::Undef;
    let v_fromIndex: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_fromIndex) };
    let mut ao_h_fromKeys = V::Undef;
    let v_fromKeys: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_fromKeys) };
    if matches!(v_list, V::Undef) {
        crate::rt::put_v(&mut v_list, (adapters::port("immutable.List", &[], "List")?));
    }
    if truthy(&has_property(&v_list, &crate::lit!("splice"))?) {
        return Ok((adapters::lib_method("immutable.splice", &[v_list.clone(), v_fromIndex.clone(), n(1.0_f64)], "list.splice")?));
    } else {
        return Err((adapters::port("js.new.Error", &[add(&crate::lit!("try to move item from list, which is not of type list "), &string_join(&(adapters::lib_method("immutable.toJS", &[(adapters::lib_method("immutable.push", &[v_fromKeys.clone(), v_fromIndex.clone()], "fromKeys.push")?)], "")?), &crate::lit!("."))?)?], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// moveDraggedValue_moveDraggedValue_lambda_161 (packages/kit-dnd/src/Utils/moveDraggedValue/moveDraggedValue.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/Utils/moveDraggedValue/moveDraggedValue.ts:26#moveDraggedValue_moveDraggedValue_lambda_161
pub fn p_moveDraggedValue_moveDraggedValue_lambda_161(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut v_list = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_fromIndex = V::Undef;
    let v_fromIndex: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_fromIndex) };
    let mut ao_h_fromKeys = V::Undef;
    let v_fromKeys: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_fromKeys) };
    if matches!(v_list, V::Undef) {
        crate::rt::put_v(&mut v_list, (adapters::port("immutable.List", &[], "List")?));
    }
    if truthy(&has_property(&v_list, &crate::lit!("splice"))?) {
        return Ok((adapters::lib_method("immutable.splice", &[v_list.clone(), v_fromIndex.clone(), n(1.0_f64)], "list.splice")?));
    } else {
        return Err((adapters::port("js.new.Error", &[add(&crate::lit!("try to move item from list, which is not of type list "), &string_join(&(adapters::lib_method("immutable.toJS", &[(adapters::lib_method("immutable.push", &[v_fromKeys.clone(), v_fromIndex.clone()], "fromKeys.push")?)], "")?), &crate::lit!("."))?)?], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of moveDraggedValue_moveDraggedValue_lambda_162 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_moveDraggedValue_moveDraggedValue_lambda_162(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_moveDraggedValue_moveDraggedValue_lambda_162(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_list = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_toIndex = V::Undef;
    let v_toIndex: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_toIndex) };
    let mut ao_h_item = V::Undef;
    let v_item: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_item) };
    let mut ao_h_toKeys = V::Undef;
    let v_toKeys: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_toKeys) };
    if matches!(v_list, V::Undef) {
        crate::rt::put_v(&mut v_list, (adapters::port("immutable.List", &[], "List")?));
    }
    if truthy(&has_property(&v_list, &crate::lit!("splice"))?) {
        return Ok((adapters::lib_method("immutable.splice", &[v_list.clone(), v_toIndex.clone(), n(0.0_f64), v_item.clone()], "list.splice")?));
    } else {
        return Err((adapters::port("js.new.Error", &[add(&crate::lit!("try to move item to list, which is not of type list "), &string_join(&(adapters::lib_method("immutable.toJS", &[(adapters::lib_method("immutable.push", &[v_toKeys.clone(), v_toIndex.clone()], "toKeys.push")?)], "")?), &crate::lit!("."))?)?], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// moveDraggedValue_moveDraggedValue_lambda_162 (packages/kit-dnd/src/Utils/moveDraggedValue/moveDraggedValue.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/Utils/moveDraggedValue/moveDraggedValue.ts:38#moveDraggedValue_moveDraggedValue_lambda_162
pub fn p_moveDraggedValue_moveDraggedValue_lambda_162(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut v_list = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_toIndex = V::Undef;
    let v_toIndex: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_toIndex) };
    let mut ao_h_item = V::Undef;
    let v_item: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_item) };
    let mut ao_h_toKeys = V::Undef;
    let v_toKeys: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_toKeys) };
    if matches!(v_list, V::Undef) {
        crate::rt::put_v(&mut v_list, (adapters::port("immutable.List", &[], "List")?));
    }
    if truthy(&has_property(&v_list, &crate::lit!("splice"))?) {
        return Ok((adapters::lib_method("immutable.splice", &[v_list.clone(), v_toIndex.clone(), n(0.0_f64), v_item.clone()], "list.splice")?));
    } else {
        return Err((adapters::port("js.new.Error", &[add(&crate::lit!("try to move item to list, which is not of type list "), &string_join(&(adapters::lib_method("immutable.toJS", &[(adapters::lib_method("immutable.push", &[v_toKeys.clone(), v_toIndex.clone()], "toKeys.push")?)], "")?), &crate::lit!("."))?)?], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useDraggable_useDraggable_lambda_157_lambda_279 (&std::rc::Rc<R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useDraggable_useDraggable_lambda_157_lambda_279(bound: &[V], a_0: &std::rc::Rc<R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useDraggable_useDraggable_lambda_157_lambda_279(bound, a_0)); }
    let mut t_monitor: Option<std::rc::Rc<R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue>> = Some(a_0.clone());
    let mut g_monitor = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::dnd_port("react-dnd.isOver", &[(match &t_monitor { Some(r) => r.to_v(), None => g_monitor.clone() }), obj_lit(vec![("shallow", V::Bool(true))])], "monitor.isOver")?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::dnd_port("react-dnd.canDrop", &[(match &t_monitor { Some(r) => r.to_v(), None => g_monitor.clone() })], "monitor.canDrop")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::dnd_port("react-dnd.getHandlerId", &[(match &t_monitor { Some(r) => r.to_v(), None => g_monitor.clone() })], "monitor.getHandlerId")?);
    return Ok(obj_lit(vec![("isOver", v_port_1.clone()), ("canDrop", v_port_2.clone()), ("handlerId", v_port_3.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useDraggable_useDraggable_lambda_157_lambda_279 (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:54#useDraggable_useDraggable_lambda_157_lambda_279
pub fn p_useDraggable_useDraggable_lambda_157_lambda_279(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_useDraggable_useDraggable_lambda_157_lambda_279(bound, &a_0);
        }
    }
    let v_monitor = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::dnd_port("react-dnd.isOver", &[(*v_monitor).clone(), obj_lit(vec![("shallow", V::Bool(true))])], "monitor.isOver")?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::dnd_port("react-dnd.canDrop", &[(*v_monitor).clone()], "monitor.canDrop")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::dnd_port("react-dnd.getHandlerId", &[(*v_monitor).clone()], "monitor.getHandlerId")?);
    return Ok(obj_lit(vec![("isOver", v_port_1.clone()), ("canDrop", v_port_2.clone()), ("handlerId", v_port_3.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useDraggable_useDraggable_lambda_157_lambda_280 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useDraggable_useDraggable_lambda_157_lambda_280(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useDraggable_useDraggable_lambda_157_lambda_280(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_fromItem: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_monitor: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_item = V::Undef;
    let v_item: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_item) };
    let mut ao_h_allowedTypes = V::Undef;
    let v_allowedTypes: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_allowedTypes) };
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::dnd_port("react-dnd.isOver", &[v_monitor.clone(), obj_lit(vec![("shallow", V::Bool(true))])], "monitor.isOver")?))) {
        return Ok(V::Bool(false));
    } else {
        crate::rt::put_v(&mut *v_port_2, adapters::lib_method("immutable.push", &[member_lit(&v_fromItem, "dataKeys")?, member_lit(&v_fromItem, "index")?], "fromItem.dataKeys.push")?);
        crate::rt::put_v(&mut *v_port_3, adapters::lib_method("immutable.push", &[member_lit(&v_item, "dataKeys")?, member_lit(&v_item, "index")?], "item.dataKeys.push")?);
        crate::rt::put_v(&mut *v_t_7, { let t = not(&V::Bool(truthy(&(adapters::lib_method("immutable.equals", &[v_port_2.clone(), v_port_3.clone()], "")?)))); if truthy(&t) { V::Bool(!strict_eq(&member_lit(&v_fromItem, "id")?, &member_lit(&v_item, "id")?)) } else { t } });
        if truthy(&*v_t_7) {
            crate::rt::put_v(&mut *v_t_6, not(&V::Bool(truthy(&v_allowedTypes))));
            if truthy(&not(&*v_t_6)) {
                crate::rt::put_v(&mut *v_t_6, V::Bool(!strict_eq(&(adapters::lib_method("immutable.indexOf", &[v_allowedTypes.clone(), member_lit(&v_fromItem, "type")?], "allowedTypes.indexOf")?), &n(-1.0_f64))));
            }
            crate::rt::put_v(&mut *v_t_7, v_t_6.clone());
        }
        return Ok(v_t_7.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useDraggable_useDraggable_lambda_157_lambda_280 (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:59#useDraggable_useDraggable_lambda_157_lambda_280
pub fn p_useDraggable_useDraggable_lambda_157_lambda_280(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_fromItem: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_monitor: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_item = V::Undef;
    let v_item: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_item) };
    let mut ao_h_allowedTypes = V::Undef;
    let v_allowedTypes: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_allowedTypes) };
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::dnd_port("react-dnd.isOver", &[v_monitor.clone(), obj_lit(vec![("shallow", V::Bool(true))])], "monitor.isOver")?))) {
        return Ok(V::Bool(false));
    } else {
        crate::rt::put_v(&mut *v_port_2, adapters::lib_method("immutable.push", &[member_lit(&v_fromItem, "dataKeys")?, member_lit(&v_fromItem, "index")?], "fromItem.dataKeys.push")?);
        crate::rt::put_v(&mut *v_port_3, adapters::lib_method("immutable.push", &[member_lit(&v_item, "dataKeys")?, member_lit(&v_item, "index")?], "item.dataKeys.push")?);
        crate::rt::put_v(&mut *v_t_7, { let t = not(&V::Bool(truthy(&(adapters::lib_method("immutable.equals", &[v_port_2.clone(), v_port_3.clone()], "")?)))); if truthy(&t) { V::Bool(!strict_eq(&member_lit(&v_fromItem, "id")?, &member_lit(&v_item, "id")?)) } else { t } });
        if truthy(&*v_t_7) {
            crate::rt::put_v(&mut *v_t_6, not(&V::Bool(truthy(&v_allowedTypes))));
            if truthy(&not(&*v_t_6)) {
                crate::rt::put_v(&mut *v_t_6, V::Bool(!strict_eq(&(adapters::lib_method("immutable.indexOf", &[v_allowedTypes.clone(), member_lit(&v_fromItem, "type")?], "allowedTypes.indexOf")?), &n(-1.0_f64))));
            }
            crate::rt::put_v(&mut *v_t_7, v_t_6.clone());
        }
        return Ok(v_t_7.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useDraggable_useDraggable_lambda_157_lambda_281 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useDraggable_useDraggable_lambda_157_lambda_281(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useDraggable_useDraggable_lambda_157_lambda_281(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_fromItem: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_monitor: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_onMove = V::Undef;
    let v_onMove: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onMove) };
    let mut ao_h_refRoot = V::Undef;
    let v_refRoot: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_refRoot) };
    let mut ao_h_item = V::Undef;
    let v_item: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_item) };
    let mut v_called_2 = crate::rt::Lv::undef();
    if (truthy(&(adapters::dnd_port("react-dnd.canDrop", &[v_monitor.clone()], "monitor.canDrop")?))) {
        crate::rt::put_v(&mut *v_called_2, call_text(&v_onMove, &[obj_lit(vec![("targetElement", member_lit(&v_refRoot, "current")?), ("toItem", v_item.clone()), ("fromItem", v_fromItem.clone()), ("monitor", v_monitor.clone())])], "onMove")?);
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useDraggable_useDraggable_lambda_157_lambda_281 (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:71#useDraggable_useDraggable_lambda_157_lambda_281
pub fn p_useDraggable_useDraggable_lambda_157_lambda_281(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_fromItem: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_monitor: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_onMove = V::Undef;
    let v_onMove: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onMove) };
    let mut ao_h_refRoot = V::Undef;
    let v_refRoot: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_refRoot) };
    let mut ao_h_item = V::Undef;
    let v_item: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_item) };
    let mut v_called_2 = crate::rt::Lv::undef();
    if (truthy(&(adapters::dnd_port("react-dnd.canDrop", &[v_monitor.clone()], "monitor.canDrop")?))) {
        crate::rt::put_v(&mut *v_called_2, call_text(&v_onMove, &[obj_lit(vec![("targetElement", member_lit(&v_refRoot, "current")?), ("toItem", v_item.clone()), ("fromItem", v_fromItem.clone()), ("monitor", v_monitor.clone())])], "onMove")?);
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useDraggable_useDraggable_lambda_158_lambda_282 (&std::rc::Rc<R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useDraggable_useDraggable_lambda_158_lambda_282(bound: &[V], a_0: &std::rc::Rc<R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useDraggable_useDraggable_lambda_158_lambda_282(bound, a_0)); }
    let mut t_monitor: Option<std::rc::Rc<R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue>> = Some(a_0.clone());
    let mut g_monitor = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::dnd_port("react-dnd.isDragging", &[(match &t_monitor { Some(r) => r.to_v(), None => g_monitor.clone() })], "monitor.isDragging")?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::dnd_port("react-dnd.canDrag", &[(match &t_monitor { Some(r) => r.to_v(), None => g_monitor.clone() })], "monitor.canDrag")?);
    return Ok(obj_lit(vec![("isDragging", v_port_1.clone()), ("canDrag", v_port_2.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useDraggable_useDraggable_lambda_158_lambda_282 (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:86#useDraggable_useDraggable_lambda_158_lambda_282
pub fn p_useDraggable_useDraggable_lambda_158_lambda_282(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_useDraggable_useDraggable_lambda_158_lambda_282(bound, &a_0);
        }
    }
    let v_monitor = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::dnd_port("react-dnd.isDragging", &[(*v_monitor).clone()], "monitor.isDragging")?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::dnd_port("react-dnd.canDrag", &[(*v_monitor).clone()], "monitor.canDrag")?);
    return Ok(obj_lit(vec![("isDragging", v_port_1.clone()), ("canDrag", v_port_2.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useDraggable_useDraggable_lambda_158_lambda_283 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useDraggable_useDraggable_lambda_158_lambda_283(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useDraggable_useDraggable_lambda_158_lambda_283(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_disableDrag = V::Undef;
    let v_disableDrag: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_disableDrag) };
    return Ok(not(&V::Bool(truthy(&v_disableDrag))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useDraggable_useDraggable_lambda_158_lambda_283 (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:90#useDraggable_useDraggable_lambda_158_lambda_283
pub fn p_useDraggable_useDraggable_lambda_158_lambda_283(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_disableDrag = V::Undef;
    let v_disableDrag: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_disableDrag) };
    return Ok(not(&V::Bool(truthy(&v_disableDrag))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useDraggable_useDraggable_lambda_158_lambda_284 (&std::rc::Rc<R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useDraggable_useDraggable_lambda_158_lambda_284(bound: &[V], a_0: &std::rc::Rc<R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useDraggable_useDraggable_lambda_158_lambda_284(bound, a_0)); }
    let mut t_monitor: Option<std::rc::Rc<R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue>> = Some(a_0.clone());
    let mut g_monitor = crate::rt::Lv::undef();
    let mut ao_h_item = V::Undef;
    let v_item: &V = bound_lent(bound, 0, &mut ao_h_item);
    let mut v_itemDataKeys = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_t_14 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_item, &crate::lit!("index"), &crate::lit!("item"))?);
    let mut v_index = crate::rt::Lv::of((member_lit(&v_item, "index")?));
    let mut v_dataKeys = crate::rt::Lv::of((member_lit(&v_item, "dataKeys")?));
    let mut v_tmpItem = crate::rt::Lv::of((adapters::dnd_port("react-dnd.getItem", &[(match &t_monitor { Some(r) => r.to_v(), None => g_monitor.clone() })], "monitor.getItem")?));
    if !(truthy(&*v_tmpItem)) {
        return Ok(V::Bool(false));
    } else {
        crate::rt::put_v(&mut *v_itemDataKeys, member_lit(&*v_tmpItem, "dataKeys")?);
        if !(truthy(&(adapters::is_list_of(&*v_itemDataKeys)?))) {
            *v_itemDataKeys = (adapters::port("immutable.List", &[v_itemDataKeys.clone()], "List")?);
        }
        crate::rt::put_v(&mut *v_port_7, adapters::lib_method("immutable.push", &[member_lit(&*v_tmpItem, "dataKeys")?, member_lit(&*v_tmpItem, "index")?], "tmpItem.dataKeys.push")?);
        crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.push", &[v_dataKeys.clone(), v_index.clone()], "dataKeys.push")?);
        crate::rt::put_v(&mut *v_t_14, (adapters::lib_method("immutable.equals", &[v_port_7.clone(), v_port_8.clone()], "")?));
        if (truthy(&*v_t_14)) {
            if !(truthy(&(adapters::is_list_of(&*v_dataKeys)?))) {
                crate::rt::put_v(&mut *v_t_12, (adapters::port("immutable.List", &[v_dataKeys.clone()], "List")?));
            } else {
                crate::rt::put_v(&mut *v_t_12, v_dataKeys.clone());
            }
            crate::rt::put_v(&mut *v_t_14, (adapters::lib_method("immutable.equals", &[v_itemDataKeys.clone(), v_t_12.clone()], "itemDataKeys.equals")?));
        }
        return Ok(v_t_14.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useDraggable_useDraggable_lambda_158_lambda_284 (packages/kit-dnd/src/useDraggable/useDraggable.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useDraggable/useDraggable.ts:93#useDraggable_useDraggable_lambda_158_lambda_284
pub fn p_useDraggable_useDraggable_lambda_158_lambda_284(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            let Some(a_0) = R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_useDraggable_useDraggable_lambda_158_lambda_284(bound, &a_0);
        }
    }
    let v_monitor: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_item = V::Undef;
    let v_item: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_item) };
    let mut v_itemDataKeys = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_t_14 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_item, &crate::lit!("index"), &crate::lit!("item"))?);
    let mut v_index = crate::rt::Lv::of((member_lit(&v_item, "index")?));
    let mut v_dataKeys = crate::rt::Lv::of((member_lit(&v_item, "dataKeys")?));
    let mut v_tmpItem = crate::rt::Lv::of((adapters::dnd_port("react-dnd.getItem", &[v_monitor.clone()], "monitor.getItem")?));
    if !(truthy(&*v_tmpItem)) {
        return Ok(V::Bool(false));
    } else {
        crate::rt::put_v(&mut *v_itemDataKeys, member_lit(&*v_tmpItem, "dataKeys")?);
        if !(truthy(&(adapters::is_list_of(&*v_itemDataKeys)?))) {
            *v_itemDataKeys = (adapters::port("immutable.List", &[v_itemDataKeys.clone()], "List")?);
        }
        crate::rt::put_v(&mut *v_port_7, adapters::lib_method("immutable.push", &[member_lit(&*v_tmpItem, "dataKeys")?, member_lit(&*v_tmpItem, "index")?], "tmpItem.dataKeys.push")?);
        crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.push", &[v_dataKeys.clone(), v_index.clone()], "dataKeys.push")?);
        crate::rt::put_v(&mut *v_t_14, (adapters::lib_method("immutable.equals", &[v_port_7.clone(), v_port_8.clone()], "")?));
        if (truthy(&*v_t_14)) {
            if !(truthy(&(adapters::is_list_of(&*v_dataKeys)?))) {
                crate::rt::put_v(&mut *v_t_12, (adapters::port("immutable.List", &[v_dataKeys.clone()], "List")?));
            } else {
                crate::rt::put_v(&mut *v_t_12, v_dataKeys.clone());
            }
            crate::rt::put_v(&mut *v_t_14, (adapters::lib_method("immutable.equals", &[v_itemDataKeys.clone(), v_t_12.clone()], "itemDataKeys.equals")?));
        }
        return Ok(v_t_14.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useOnIntent_useOnIntent_lambda_159_lambda_285 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useOnIntent_useOnIntent_lambda_159_lambda_285(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useOnIntent_useOnIntent_lambda_159_lambda_285(bound, a_0)); }
    let v_details: &V = a_0;
    let mut ao_h_initialHoverClientOffset = V::Undef;
    let v_initialHoverClientOffset: &V = bound_lent(bound, 0, &mut ao_h_initialHoverClientOffset);
    let mut ao_h_cols = V::Undef;
    let v_cols: &V = bound_lent(bound, 1, &mut ao_h_cols);
    let mut ao_h_edgeSize = V::Undef;
    let v_edgeSize: &V = bound_lent(bound, 2, &mut ao_h_edgeSize);
    let mut ao_h_cb = V::Undef;
    let v_cb: &V = bound_lent(bound, 3, &mut ao_h_cb);
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_t_14 = crate::rt::Lv::undef();
    let mut v_t_16 = crate::rt::Lv::undef();
    let mut v_t_17 = crate::rt::Lv::undef();
    let mut v_initialClientOffset = crate::rt::Lv::undef();
    let mut v_opt_19 = crate::rt::Lv::undef();
    let mut v_boundingClientRect = crate::rt::Lv::undef();
    let mut v_t_20 = crate::rt::Lv::undef();
    let mut v_t_21 = crate::rt::Lv::undef();
    let mut v_t_22 = crate::rt::Lv::undef();
    let mut v_t_23 = crate::rt::Lv::undef();
    let mut v_t_24 = crate::rt::Lv::undef();
    let mut v_t_25 = crate::rt::Lv::undef();
    let mut v_t_26 = crate::rt::Lv::undef();
    let mut v_t_27 = crate::rt::Lv::undef();
    let mut v_intent = crate::rt::Lv::undef();
    let mut v_intentKeys = crate::rt::Lv::undef();
    let mut v_done = crate::rt::Lv::undef();
    let mut v_called_30 = crate::rt::Lv::undef();
    let mut t_intentNumbers: Option<std::rc::Rc<R_useOnIntentuseOnIntent_InitialClientXInitialClientYClientX>> = None;
    let mut g_intentNumbers = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_details, &crate::lit!("fromItem"), &crate::lit!("details"))?);
    let mut v_fromItem = crate::rt::Lv::of((member_lit(&v_details, "fromItem")?));
    let mut v_toItem = crate::rt::Lv::of((member_lit(&v_details, "toItem")?));
    let mut v_monitor = crate::rt::Lv::of((member_lit(&v_details, "monitor")?));
    let mut v_targetElement = crate::rt::Lv::of((member_lit(&v_details, "targetElement")?));
    let mut v_check_6 = crate::rt::Lv::of(destructure(&*v_toItem, &crate::lit!("dataKeys"), &crate::lit!("toItem"))?);
    let mut v_toDataKeys = crate::rt::Lv::of((member_lit(&*v_toItem, "dataKeys")?));
    let mut v_toIndex = crate::rt::Lv::of((member_lit(&*v_toItem, "index")?));
    let mut v_check_9 = crate::rt::Lv::of(destructure(&*v_fromItem, &crate::lit!("dataKeys"), &crate::lit!("fromItem"))?);
    let mut v_fromDataKeys = crate::rt::Lv::of((member_lit(&*v_fromItem, "dataKeys")?));
    let mut v_fromIndex = crate::rt::Lv::of((member_lit(&*v_fromItem, "index")?));
    let mut v_clientOffset = crate::rt::Lv::of((method_call(&*v_monitor, &crate::lit!("getClientOffset"), &[], false, false, "monitor.getClientOffset")?));
    if !(truthy(&member_lit(&v_initialHoverClientOffset, "current")?)) {
        crate::rt::put_v(&mut *v_t_13, (if ((strict_eq(&*v_clientOffset, &V::Null)) || matches!(*v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&*v_clientOffset, "x")? }));
        crate::rt::put_v(&mut *v_t_14, (if ((strict_eq(&*v_clientOffset, &V::Null)) || matches!(*v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&*v_clientOffset, "y")? }));
        let _ = put(&v_initialHoverClientOffset, &crate::lit!("current"), obj_lit(vec![("x", (if (truthy(&*v_t_13)) { v_t_13.clone() } else { n(0.0_f64) })), ("y", (if (truthy(&*v_t_14)) { v_t_14.clone() } else { n(0.0_f64) }))])).map(|_| V::Null)?;
    }
    if !(truthy(&(t_checkIsOtherTarget_checkIsOtherTarget(&[], &{ let s0 = v_toIndex.clone(); let s1 = v_toDataKeys.clone(); let s2 = v_fromIndex.clone(); let s3 = v_fromDataKeys.clone(); let mut r: R_useOnIntentuseOnIntent_ToIndexToDataKeysFromIndex = R_useOnIntentuseOnIntent_ToIndexToDataKeysFromIndex { f_toIndex: Some(s0), f_toDataKeys: Some(s1), f_fromIndex: Some(s2), f_fromDataKeys: Some(s3), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2, 3]), ..Default::default() }; std::rc::Rc::new(r) })?))) {
        crate::rt::put_v(&mut *v_t_16, (if ((strict_eq(&*v_clientOffset, &V::Null)) || matches!(*v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&*v_clientOffset, "x")? }));
        crate::rt::put_v(&mut *v_t_17, (if ((strict_eq(&*v_clientOffset, &V::Null)) || matches!(*v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&*v_clientOffset, "y")? }));
        let _ = put(&v_initialHoverClientOffset, &crate::lit!("current"), obj_lit(vec![("x", (if (truthy(&*v_t_16)) { v_t_16.clone() } else { n(0.0_f64) })), ("y", (if (truthy(&*v_t_17)) { v_t_17.clone() } else { n(0.0_f64) }))])).map(|_| V::Null)?;
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_initialClientOffset, member_lit(&v_initialHoverClientOffset, "current")?);
        if ((strict_eq(&*v_targetElement, &V::Null)) || matches!(*v_targetElement, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_19, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_19, (method_call(&*v_targetElement, &crate::lit!("getBoundingClientRect"), &[], true, false, "targetElement?.getBoundingClientRect")?));
        }
        crate::rt::put_v(&mut *v_boundingClientRect, v_opt_19.clone());
        crate::rt::put_v(&mut *v_t_20, (if ((strict_eq(&*v_initialClientOffset, &V::Null)) || matches!(*v_initialClientOffset, V::Undef)) { V::Undef } else { member_lit(&*v_initialClientOffset, "x")? }));
        crate::rt::put_v(&mut *v_t_21, (if ((strict_eq(&*v_initialClientOffset, &V::Null)) || matches!(*v_initialClientOffset, V::Undef)) { V::Undef } else { member_lit(&*v_initialClientOffset, "y")? }));
        crate::rt::put_v(&mut *v_t_22, (if ((strict_eq(&*v_clientOffset, &V::Null)) || matches!(*v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&*v_clientOffset, "x")? }));
        crate::rt::put_v(&mut *v_t_23, (if ((strict_eq(&*v_clientOffset, &V::Null)) || matches!(*v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&*v_clientOffset, "y")? }));
        crate::rt::put_v(&mut *v_t_24, (if ((strict_eq(&*v_boundingClientRect, &V::Null)) || matches!(*v_boundingClientRect, V::Undef)) { V::Undef } else { member_lit(&*v_boundingClientRect, "height")? }));
        crate::rt::put_v(&mut *v_t_25, (if ((strict_eq(&*v_boundingClientRect, &V::Null)) || matches!(*v_boundingClientRect, V::Undef)) { V::Undef } else { member_lit(&*v_boundingClientRect, "width")? }));
        crate::rt::put_v(&mut *v_t_26, (if ((strict_eq(&*v_boundingClientRect, &V::Null)) || matches!(*v_boundingClientRect, V::Undef)) { V::Undef } else { member_lit(&*v_boundingClientRect, "x")? }));
        crate::rt::put_v(&mut *v_t_27, (if ((strict_eq(&*v_boundingClientRect, &V::Null)) || matches!(*v_boundingClientRect, V::Undef)) { V::Undef } else { member_lit(&*v_boundingClientRect, "y")? }));
        t_intentNumbers = Some({ let s0 = (if (truthy(&*v_t_20)) { v_t_20.clone() } else { n(-1.0_f64) }); let s1 = (if (truthy(&*v_t_21)) { v_t_21.clone() } else { n(-1.0_f64) }); let s2 = (if (truthy(&*v_t_22)) { v_t_22.clone() } else { n(-1.0_f64) }); let s3 = (if (truthy(&*v_t_23)) { v_t_23.clone() } else { n(-1.0_f64) }); let s4 = (if (truthy(&*v_t_24)) { v_t_24.clone() } else { n(-1.0_f64) }); let s5 = (if (truthy(&*v_t_25)) { v_t_25.clone() } else { n(-1.0_f64) }); let s6 = (if (truthy(&*v_t_26)) { v_t_26.clone() } else { n(-1.0_f64) }); let s7 = (if (truthy(&*v_t_27)) { v_t_27.clone() } else { n(-1.0_f64) }); let mut r: R_useOnIntentuseOnIntent_InitialClientXInitialClientYClientX = R_useOnIntentuseOnIntent_InitialClientXInitialClientYClientX { f_initialClientX: Some(s0), f_initialClientY: Some(s1), f_clientX: Some(s2), f_clientY: Some(s3), f_targetHeight: Some(s4), f_targetWidth: Some(s5), f_targetX: Some(s6), f_targetY: Some(s7), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2, 3, 4, 5, 6, 7]), ..Default::default() }; std::rc::Rc::new(r) });
        crate::rt::put_v(&mut *v_intent, ((match &t_intentNumbers { Some(ra0) => t_calcIntentPos_calcIntentPos(&[], ra0, &{ let s0 = v_cols.clone(); let s1 = v_edgeSize.clone(); let mut r: R_useOnIntentuseOnIntent_ColsEdgeSize = R_useOnIntentuseOnIntent_ColsEdgeSize { f_cols: Some(s0), f_edgeSize: Some(s1), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1]), ..Default::default() }; std::rc::Rc::new(r) }), None => p_calcIntentPos_calcIntentPos(&[], &[(match &t_intentNumbers { Some(r) => r.to_v(), None => g_intentNumbers.clone() }), obj_lit(vec![("cols", v_cols.clone()), ("edgeSize", v_edgeSize.clone())])]) })?));
        crate::rt::put_v(&mut *v_intentKeys, (t_calcIntentDataKeys_calcIntentDataKeys(&[], &{ let s0 = v_toIndex.clone(); let s1 = v_toDataKeys.clone(); let s2 = v_fromDataKeys.clone(); let s3 = v_fromIndex.clone(); let mut r: R_useOnIntentuseOnIntent_ToIndexToDataKeysFromDataKeys = R_useOnIntentuseOnIntent_ToIndexToDataKeysFromDataKeys { f_toIndex: Some(s0), f_toDataKeys: Some(s1), f_fromDataKeys: Some(s2), f_fromIndex: Some(s3), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2, 3]), ..Default::default() }; std::rc::Rc::new(r) })?));
        crate::rt::put_v(&mut *v_done, proc_value(p_useOnIntent_useOnIntent_lambda_159_lambda_285_lambda_354, vec![v_initialHoverClientOffset.clone(), v_clientOffset.clone(), v_fromItem.clone(), v_toDataKeys.clone(), v_toIndex.clone()], "done"));
        crate::rt::put_v(&mut *v_called_30, call_text(&v_cb, &[v_details.clone(), v_intent.clone(), v_intentKeys.clone(), v_done.clone()], "cb")?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useOnIntent_useOnIntent_lambda_159_lambda_285 (packages/kit-dnd/src/useOnIntent/useOnIntent.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useOnIntent/useOnIntent.ts:30#useOnIntent_useOnIntent_lambda_159_lambda_285
pub fn p_useOnIntent_useOnIntent_lambda_159_lambda_285(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_useOnIntent_useOnIntent_lambda_159_lambda_285(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_details: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_initialHoverClientOffset = V::Undef;
    let v_initialHoverClientOffset: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_initialHoverClientOffset) };
    let mut ao_h_cols = V::Undef;
    let v_cols: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_cols) };
    let mut ao_h_edgeSize = V::Undef;
    let v_edgeSize: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_edgeSize) };
    let mut ao_h_cb = V::Undef;
    let v_cb: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_cb) };
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_t_14 = crate::rt::Lv::undef();
    let mut v_t_16 = crate::rt::Lv::undef();
    let mut v_t_17 = crate::rt::Lv::undef();
    let mut v_initialClientOffset = crate::rt::Lv::undef();
    let mut v_opt_19 = crate::rt::Lv::undef();
    let mut v_boundingClientRect = crate::rt::Lv::undef();
    let mut v_t_20 = crate::rt::Lv::undef();
    let mut v_t_21 = crate::rt::Lv::undef();
    let mut v_t_22 = crate::rt::Lv::undef();
    let mut v_t_23 = crate::rt::Lv::undef();
    let mut v_t_24 = crate::rt::Lv::undef();
    let mut v_t_25 = crate::rt::Lv::undef();
    let mut v_t_26 = crate::rt::Lv::undef();
    let mut v_t_27 = crate::rt::Lv::undef();
    let mut v_intent = crate::rt::Lv::undef();
    let mut v_intentKeys = crate::rt::Lv::undef();
    let mut v_done = crate::rt::Lv::undef();
    let mut v_called_30 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_details, &crate::lit!("fromItem"), &crate::lit!("details"))?);
    let mut v_fromItem = crate::rt::Lv::of((member_lit(&v_details, "fromItem")?));
    let mut v_toItem = crate::rt::Lv::of((member_lit(&v_details, "toItem")?));
    let mut v_monitor = crate::rt::Lv::of((member_lit(&v_details, "monitor")?));
    let mut v_targetElement = crate::rt::Lv::of((member_lit(&v_details, "targetElement")?));
    let mut v_check_6 = crate::rt::Lv::of(destructure(&*v_toItem, &crate::lit!("dataKeys"), &crate::lit!("toItem"))?);
    let mut v_toDataKeys = crate::rt::Lv::of((member_lit(&*v_toItem, "dataKeys")?));
    let mut v_toIndex = crate::rt::Lv::of((member_lit(&*v_toItem, "index")?));
    let mut v_check_9 = crate::rt::Lv::of(destructure(&*v_fromItem, &crate::lit!("dataKeys"), &crate::lit!("fromItem"))?);
    let mut v_fromDataKeys = crate::rt::Lv::of((member_lit(&*v_fromItem, "dataKeys")?));
    let mut v_fromIndex = crate::rt::Lv::of((member_lit(&*v_fromItem, "index")?));
    let mut v_clientOffset = crate::rt::Lv::of((method_call(&*v_monitor, &crate::lit!("getClientOffset"), &[], false, false, "monitor.getClientOffset")?));
    if !(truthy(&member_lit(&v_initialHoverClientOffset, "current")?)) {
        crate::rt::put_v(&mut *v_t_13, (if ((strict_eq(&*v_clientOffset, &V::Null)) || matches!(*v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&*v_clientOffset, "x")? }));
        crate::rt::put_v(&mut *v_t_14, (if ((strict_eq(&*v_clientOffset, &V::Null)) || matches!(*v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&*v_clientOffset, "y")? }));
        let _ = put(&v_initialHoverClientOffset, &crate::lit!("current"), obj_lit(vec![("x", (if (truthy(&*v_t_13)) { v_t_13.clone() } else { n(0.0_f64) })), ("y", (if (truthy(&*v_t_14)) { v_t_14.clone() } else { n(0.0_f64) }))])).map(|_| V::Null)?;
    }
    if !(truthy(&(p_checkIsOtherTarget_checkIsOtherTarget(&[], &[obj_lit(vec![("toIndex", v_toIndex.clone()), ("toDataKeys", v_toDataKeys.clone()), ("fromIndex", v_fromIndex.clone()), ("fromDataKeys", v_fromDataKeys.clone())])])?))) {
        crate::rt::put_v(&mut *v_t_16, (if ((strict_eq(&*v_clientOffset, &V::Null)) || matches!(*v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&*v_clientOffset, "x")? }));
        crate::rt::put_v(&mut *v_t_17, (if ((strict_eq(&*v_clientOffset, &V::Null)) || matches!(*v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&*v_clientOffset, "y")? }));
        let _ = put(&v_initialHoverClientOffset, &crate::lit!("current"), obj_lit(vec![("x", (if (truthy(&*v_t_16)) { v_t_16.clone() } else { n(0.0_f64) })), ("y", (if (truthy(&*v_t_17)) { v_t_17.clone() } else { n(0.0_f64) }))])).map(|_| V::Null)?;
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_initialClientOffset, member_lit(&v_initialHoverClientOffset, "current")?);
        if ((strict_eq(&*v_targetElement, &V::Null)) || matches!(*v_targetElement, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_19, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_19, (method_call(&*v_targetElement, &crate::lit!("getBoundingClientRect"), &[], true, false, "targetElement?.getBoundingClientRect")?));
        }
        crate::rt::put_v(&mut *v_boundingClientRect, v_opt_19.clone());
        crate::rt::put_v(&mut *v_t_20, (if ((strict_eq(&*v_initialClientOffset, &V::Null)) || matches!(*v_initialClientOffset, V::Undef)) { V::Undef } else { member_lit(&*v_initialClientOffset, "x")? }));
        crate::rt::put_v(&mut *v_t_21, (if ((strict_eq(&*v_initialClientOffset, &V::Null)) || matches!(*v_initialClientOffset, V::Undef)) { V::Undef } else { member_lit(&*v_initialClientOffset, "y")? }));
        crate::rt::put_v(&mut *v_t_22, (if ((strict_eq(&*v_clientOffset, &V::Null)) || matches!(*v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&*v_clientOffset, "x")? }));
        crate::rt::put_v(&mut *v_t_23, (if ((strict_eq(&*v_clientOffset, &V::Null)) || matches!(*v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&*v_clientOffset, "y")? }));
        crate::rt::put_v(&mut *v_t_24, (if ((strict_eq(&*v_boundingClientRect, &V::Null)) || matches!(*v_boundingClientRect, V::Undef)) { V::Undef } else { member_lit(&*v_boundingClientRect, "height")? }));
        crate::rt::put_v(&mut *v_t_25, (if ((strict_eq(&*v_boundingClientRect, &V::Null)) || matches!(*v_boundingClientRect, V::Undef)) { V::Undef } else { member_lit(&*v_boundingClientRect, "width")? }));
        crate::rt::put_v(&mut *v_t_26, (if ((strict_eq(&*v_boundingClientRect, &V::Null)) || matches!(*v_boundingClientRect, V::Undef)) { V::Undef } else { member_lit(&*v_boundingClientRect, "x")? }));
        crate::rt::put_v(&mut *v_t_27, (if ((strict_eq(&*v_boundingClientRect, &V::Null)) || matches!(*v_boundingClientRect, V::Undef)) { V::Undef } else { member_lit(&*v_boundingClientRect, "y")? }));
        crate::rt::put_v(&mut *v_intent, (p_calcIntentPos_calcIntentPos(&[], &[(obj_lit(vec![("initialClientX", (if (truthy(&*v_t_20)) { v_t_20.clone() } else { n(-1.0_f64) })), ("initialClientY", (if (truthy(&*v_t_21)) { v_t_21.clone() } else { n(-1.0_f64) })), ("clientX", (if (truthy(&*v_t_22)) { v_t_22.clone() } else { n(-1.0_f64) })), ("clientY", (if (truthy(&*v_t_23)) { v_t_23.clone() } else { n(-1.0_f64) })), ("targetHeight", (if (truthy(&*v_t_24)) { v_t_24.clone() } else { n(-1.0_f64) })), ("targetWidth", (if (truthy(&*v_t_25)) { v_t_25.clone() } else { n(-1.0_f64) })), ("targetX", (if (truthy(&*v_t_26)) { v_t_26.clone() } else { n(-1.0_f64) })), ("targetY", (if (truthy(&*v_t_27)) { v_t_27.clone() } else { n(-1.0_f64) }))])), obj_lit(vec![("cols", v_cols.clone()), ("edgeSize", v_edgeSize.clone())])])?));
        crate::rt::put_v(&mut *v_intentKeys, (p_calcIntentDataKeys_calcIntentDataKeys(&[], &[obj_lit(vec![("toIndex", v_toIndex.clone()), ("toDataKeys", v_toDataKeys.clone()), ("fromDataKeys", v_fromDataKeys.clone()), ("fromIndex", v_fromIndex.clone())])])?));
        crate::rt::put_v(&mut *v_done, proc_value(p_useOnIntent_useOnIntent_lambda_159_lambda_285_lambda_354, vec![v_initialHoverClientOffset.clone(), v_clientOffset.clone(), v_fromItem.clone(), v_toDataKeys.clone(), v_toIndex.clone()], "done"));
        crate::rt::put_v(&mut *v_called_30, call_text(&v_cb, &[v_details.clone(), v_intent.clone(), v_intentKeys.clone(), v_done.clone()], "cb")?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useOnIntent_useOnIntent_lambda_159_lambda_285_lambda_354 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useOnIntent_useOnIntent_lambda_159_lambda_285_lambda_354(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useOnIntent_useOnIntent_lambda_159_lambda_285_lambda_354(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_keys = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let v_ix: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_initialHoverClientOffset = V::Undef;
    let v_initialHoverClientOffset: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_initialHoverClientOffset) };
    let mut v_clientOffset = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut ao_h_fromItem = V::Undef;
    let v_fromItem: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_fromItem) };
    let mut ao_h_toDataKeys = V::Undef;
    let v_toDataKeys: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_toDataKeys) };
    let mut ao_h_toIndex = V::Undef;
    let v_toIndex: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_toIndex) };
    let mut v_t_1 = crate::rt::Lv::of((if ((strict_eq(&v_clientOffset, &V::Null)) || matches!(v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&v_clientOffset, "x")? }));
    let mut v_t_2 = crate::rt::Lv::of((if ((strict_eq(&v_clientOffset, &V::Null)) || matches!(v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&v_clientOffset, "y")? }));
    let _ = put(&v_initialHoverClientOffset, &crate::lit!("current"), obj_lit(vec![("x", (if (truthy(&*v_t_1)) { v_t_1.clone() } else { n(0.0_f64) })), ("y", (if (truthy(&*v_t_2)) { v_t_2.clone() } else { n(0.0_f64) }))])).map(|_| V::Null)?;
    let _ = put(&v_fromItem, &crate::lit!("dataKeys"), (if matches!(v_keys, V::Undef) { v_toDataKeys.clone() } else { v_keys.clone() })).map(|_| V::Null)?;
    let _ = put(&v_fromItem, &crate::lit!("index"), (if matches!(v_keys, V::Undef) { v_toIndex.clone() } else { (if (type_is(&v_ix, "number")) { v_ix.clone() } else { v_toIndex.clone() }) })).map(|_| V::Null)?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useOnIntent_useOnIntent_lambda_159_lambda_285_lambda_354 (packages/kit-dnd/src/useOnIntent/useOnIntent.ts)
/// @origin @ui-schema/kit-dnd@0.0.0/useOnIntent/useOnIntent.ts:82#useOnIntent_useOnIntent_lambda_159_lambda_285_lambda_354
pub fn p_useOnIntent_useOnIntent_lambda_159_lambda_285_lambda_354(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut v_keys = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let v_ix: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_initialHoverClientOffset = V::Undef;
    let v_initialHoverClientOffset: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_initialHoverClientOffset) };
    let mut v_clientOffset = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut ao_h_fromItem = V::Undef;
    let v_fromItem: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_fromItem) };
    let mut ao_h_toDataKeys = V::Undef;
    let v_toDataKeys: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_toDataKeys) };
    let mut ao_h_toIndex = V::Undef;
    let v_toIndex: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_toIndex) };
    let mut v_t_1 = crate::rt::Lv::of((if ((strict_eq(&v_clientOffset, &V::Null)) || matches!(v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&v_clientOffset, "x")? }));
    let mut v_t_2 = crate::rt::Lv::of((if ((strict_eq(&v_clientOffset, &V::Null)) || matches!(v_clientOffset, V::Undef)) { V::Undef } else { member_lit(&v_clientOffset, "y")? }));
    let _ = put(&v_initialHoverClientOffset, &crate::lit!("current"), obj_lit(vec![("x", (if (truthy(&*v_t_1)) { v_t_1.clone() } else { n(0.0_f64) })), ("y", (if (truthy(&*v_t_2)) { v_t_2.clone() } else { n(0.0_f64) }))])).map(|_| V::Null)?;
    let _ = put(&v_fromItem, &crate::lit!("dataKeys"), (if matches!(v_keys, V::Undef) { v_toDataKeys.clone() } else { v_keys.clone() })).map(|_| V::Null)?;
    let _ = put(&v_fromItem, &crate::lit!("index"), (if matches!(v_keys, V::Undef) { v_toIndex.clone() } else { (if (type_is(&v_ix, "number")) { v_ix.clone() } else { v_toIndex.clone() }) })).map(|_| V::Null)?;
    return Ok(V::Undef);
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
        "calcIntentPos_calcIntentPos" => Some((p_calcIntentPos_calcIntentPos as ProcFn, &["event", "options"])),
        "calcIntentDataKeys_calcIntentDataKeys" => Some((p_calcIntentDataKeys_calcIntentDataKeys as ProcFn, &["arg_0"])),
        "genId_genId" => Some((p_genId_genId as ProcFn, &["length", "prefix"])),
        "KitDnd_DndIntents_value" => Some((p_KitDnd_DndIntents_value as ProcFn, &[])),
        "KitDndProvider_KitDndProviderContext_value" => Some((p_KitDndProvider_KitDndProviderContext_value as ProcFn, &[])),
        "KitDndProvider_useKitDnd" => Some((p_KitDndProvider_useKitDnd as ProcFn, &[])),
        "KitDndProvider_KitDndProvider" => Some((p_KitDndProvider_KitDndProvider as ProcFn, &["arg_0"])),
        "useDraggable_useDraggable" => Some((p_useDraggable_useDraggable as ProcFn, &["arg_0"])),
        "useOnIntent_useOnIntent" => Some((p_useOnIntent_useOnIntent as ProcFn, &["arg_0"])),
        "addNestKey_addNestKey" => Some((p_addNestKey_addNestKey as ProcFn, &["nestKey", "keys"])),
        "checkIsOtherTarget_checkIsOtherTarget" => Some((p_checkIsOtherTarget_checkIsOtherTarget as ProcFn, &["arg_0"])),
        "moveDraggedValue_moveDraggedValue" => Some((p_moveDraggedValue_moveDraggedValue as ProcFn, &["store", "fromKeys", "fromIndex", "toKeys", "toIndex"])),
        "KitDndProvider_KitDndProvider_lambda_156" => Some((p_KitDndProvider_KitDndProvider_lambda_156 as ProcFn, &["onMove", "scope"])),
        "useDraggable_useDraggable_lambda_157" => Some((p_useDraggable_useDraggable_lambda_157 as ProcFn, &["localScope", "scope", "item", "allowedTypes", "onMove", "refRoot"])),
        "useDraggable_useDraggable_lambda_158" => Some((p_useDraggable_useDraggable_lambda_158 as ProcFn, &["localScope", "scope", "item", "disableDrag"])),
        "useOnIntent_useOnIntent_lambda_159" => Some((p_useOnIntent_useOnIntent_lambda_159 as ProcFn, &["cb", "initialHoverClientOffset", "cols", "edgeSize"])),
        "addNestKey_addNestKey_lambda_160" => Some((p_addNestKey_addNestKey_lambda_160 as ProcFn, &["nk", "sk", "nestKey"])),
        "moveDraggedValue_moveDraggedValue_lambda_161" => Some((p_moveDraggedValue_moveDraggedValue_lambda_161 as ProcFn, &["list", "fromIndex", "fromKeys"])),
        "moveDraggedValue_moveDraggedValue_lambda_162" => Some((p_moveDraggedValue_moveDraggedValue_lambda_162 as ProcFn, &["list", "toIndex", "item", "toKeys"])),
        "useDraggable_useDraggable_lambda_157_lambda_279" => Some((p_useDraggable_useDraggable_lambda_157_lambda_279 as ProcFn, &["monitor"])),
        "useDraggable_useDraggable_lambda_157_lambda_280" => Some((p_useDraggable_useDraggable_lambda_157_lambda_280 as ProcFn, &["fromItem", "monitor", "item", "allowedTypes"])),
        "useDraggable_useDraggable_lambda_157_lambda_281" => Some((p_useDraggable_useDraggable_lambda_157_lambda_281 as ProcFn, &["fromItem", "monitor", "onMove", "refRoot", "item"])),
        "useDraggable_useDraggable_lambda_158_lambda_282" => Some((p_useDraggable_useDraggable_lambda_158_lambda_282 as ProcFn, &["monitor"])),
        "useDraggable_useDraggable_lambda_158_lambda_283" => Some((p_useDraggable_useDraggable_lambda_158_lambda_283 as ProcFn, &["disableDrag"])),
        "useDraggable_useDraggable_lambda_158_lambda_284" => Some((p_useDraggable_useDraggable_lambda_158_lambda_284 as ProcFn, &["monitor", "item"])),
        "useOnIntent_useOnIntent_lambda_159_lambda_285" => Some((p_useOnIntent_useOnIntent_lambda_159_lambda_285 as ProcFn, &["details", "initialHoverClientOffset", "cols", "edgeSize", "cb"])),
        "useOnIntent_useOnIntent_lambda_159_lambda_285_lambda_354" => Some((p_useOnIntent_useOnIntent_lambda_159_lambda_285_lambda_354 as ProcFn, &["keys", "ix", "initialHoverClientOffset", "clientOffset", "fromItem", "toDataKeys", "toIndex"])),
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
