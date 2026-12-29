// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_dictionary::model::*;
#[cfg(feature = "bootstrap")]
#[allow(unused_imports)]
pub use ui_schema_rust_ds_bootstrap::model::*;
#[cfg(not(feature = "bootstrap"))]
#[allow(unused_imports)]
pub use crate::off_ui_schema_rust_ds_bootstrap::*;
#[allow(unused_imports)]
pub use ui_schema_rust_ds_material::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_engine::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_json_pointer::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_json_schema::model::*;
#[cfg(feature = "drag")]
#[allow(unused_imports)]
pub use ui_schema_rust_kit_dnd::model::*;
#[cfg(not(feature = "drag"))]
#[allow(unused_imports)]
pub use crate::off_ui_schema_rust_kit_dnd::*;
#[cfg(feature = "drag")]
#[allow(unused_imports)]
pub use ui_schema_rust_material_dnd::model::*;
#[cfg(not(feature = "drag"))]
#[allow(unused_imports)]
pub use crate::off_ui_schema_rust_material_dnd::*;
#[cfg(feature = "pickers")]
#[allow(unused_imports)]
pub use ui_schema_rust_material_pickers::model::*;
#[cfg(not(feature = "pickers"))]
#[allow(unused_imports)]
pub use crate::off_ui_schema_rust_material_pickers::*;
#[allow(unused_imports)]
pub use ui_schema_rust_pro::model::*;

// typed record R_aoscreen_StringNumberInteger {
/// the library's own record aoscreen_StringNumberInteger (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_aoscreen_StringNumberInteger {
    pub f_string: Option<V>,
    pub f_number: Option<V>,
    pub f_integer: Option<V>,
    pub f_Text: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 4), an extra key by 4 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_aoscreen_StringNumberInteger {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_aoscreen_StringNumberInteger { f_string: None, f_number: None, f_integer: None, f_Text: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_aoscreen_StringNumberInteger {
    pub const KEYS: [&'static str; 4] = ["string", "number", "integer", "Text"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_string.as_ref().map(|x| (*x).clone()),
            1 => self.f_number.as_ref().map(|x| (*x).clone()),
            2 => self.f_integer.as_ref().map(|x| (*x).clone()),
            3 => self.f_Text.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_string = Some(x.clone()); }
                    1 => { r.f_number = Some(x.clone()); }
                    2 => { r.f_integer = Some(x.clone()); }
                    3 => { r.f_Text = Some(x.clone()); }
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
                Some(0) => { r.f_string = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_number = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_integer = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_Text = Some(x.clone()); order.push(3); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((4 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_aoscreen_StringNumberInteger }
// typed record R_useOnDirectedMoveuseOnDirectedMove_OnMove {
/// the library's own record useOnDirectedMoveuseOnDirectedMove_OnMove (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_useOnDirectedMoveuseOnDirectedMove_OnMove {
    pub f_onMove: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 1), an extra key by 1 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_useOnDirectedMoveuseOnDirectedMove_OnMove {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_useOnDirectedMoveuseOnDirectedMove_OnMove { f_onMove: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_useOnDirectedMoveuseOnDirectedMove_OnMove {
    pub const KEYS: [&'static str; 1] = ["onMove"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_onMove.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_onMove = Some(x.clone()); }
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
                Some(0) => { r.f_onMove = Some(x.clone()); order.push(0); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((1 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_useOnDirectedMoveuseOnDirectedMove_OnMove }
// typed record R_useOnIntentuseOnIntent_OnIntent {
/// the library's own record useOnIntentuseOnIntent_OnIntent (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_useOnIntentuseOnIntent_OnIntent {
    pub f_onIntent: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 1), an extra key by 1 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_useOnIntentuseOnIntent_OnIntent {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_useOnIntentuseOnIntent_OnIntent { f_onIntent: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_useOnIntentuseOnIntent_OnIntent {
    pub const KEYS: [&'static str; 1] = ["onIntent"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_onIntent.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_onIntent = Some(x.clone()); }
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
                Some(0) => { r.f_onIntent = Some(x.clone()); order.push(0); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((1 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_useOnIntentuseOnIntent_OnIntent }

/// Screen (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:109#Screen
pub fn p_ao_screen_host_src_index_Screen(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_v = crate::rt::Lv::undef();
    let mut v_t_19 = crate::rt::Lv::undef();
    let mut v_called_17 = crate::rt::Lv::undef();
    let mut v_t_23 = crate::rt::Lv::undef();
    let mut v_called_21 = crate::rt::Lv::undef();
    let mut v_value_24 = crate::rt::Lv::undef();
    let mut v_value_25 = crate::rt::Lv::undef();
    let mut v_port_26 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_port_28 = crate::rt::Lv::undef();
    let mut v_value_30 = crate::rt::Lv::undef();
    let mut v_value_31 = crate::rt::Lv::undef();
    let mut v_port_32 = crate::rt::Lv::undef();
    let mut v_port_33 = crate::rt::Lv::undef();
    let mut v_t_37 = crate::rt::Lv::undef();
    let mut v_port_35 = crate::rt::Lv::undef();
    let mut v_port_38 = crate::rt::Lv::undef();
    let mut v_form = crate::rt::Lv::undef();
    let mut v_port_40 = crate::rt::Lv::undef();
    let mut v_port_41 = crate::rt::Lv::undef();
    let mut v_t_43 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("screen"), &V::Null)?);
    let mut v_screen = crate::rt::Lv::of((member_lit(v_arg_0, "screen")?));
    let mut v_onStore = crate::rt::Lv::of((member_lit(v_arg_0, "onStore")?));
    let mut v_onValidity = crate::rt::Lv::of((member_lit(v_arg_0, "onValidity")?));
    let mut v_port_6 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[proc_value(p_ao_screen_host_src_index_Screen_lambda_1, vec![v_screen.clone()], "")]) /* state.cell */)?)], "")?);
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
    let mut v_store = crate::rt::Lv::of(v_part_8.clone());
    let mut v_part_10 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_7)) {
        crate::rt::put_v(&mut *v_port_11, adapters::loop_port("next", &[v_port_6.clone()], "")?);
        if truthy(&member_lit(&*v_port_11, "done")?) {
            crate::rt::put_v(&mut *v_done_7, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_10, member_lit(&*v_port_11, "value")?);
        }
    }
    let mut v_setStore = crate::rt::Lv::of(v_part_10.clone());
    if truthy(&not(&*v_done_7)) {
        crate::rt::put_v(&mut *v_port_12, adapters::port("js.iteratorClose", &[v_port_6.clone()], "")?);
    }
    let mut v_schema = crate::rt::Lv::of((adapters::derived(&[proc_value(p_ao_screen_host_src_index_Screen_lambda_2, vec![v_screen.clone()], ""), arr(vec![v_screen.clone()])]) /* state.derived */?));
    let mut v_onChange = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_ao_screen_host_src_index_Screen_lambda_3, vec![v_setStore.clone()], ""), arr(vec![])]) /* state.derived-function */?));
    let mut v_validateWith = crate::rt::Lv::of((adapters::derived(&[proc_value(p_ao_screen_host_src_index_Screen_lambda_4, vec![v_screen.clone()], ""), arr(vec![v_screen.clone()])]) /* state.derived */?));
    if (truthy(&*v_onStore)) {
        crate::rt::put_v(&mut *v_v, (method_call(&*v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?));
        if (truthy(&(if (truthy(&*v_v)) { member_lit(&*v_v, "toJS")? } else { v_v.clone() }))) {
            crate::rt::put_v(&mut *v_t_19, (method_call(&*v_v, &crate::lit!("toJS"), &[], false, false, "v.toJS")?));
        } else {
            crate::rt::put_v(&mut *v_t_19, (if ((strict_eq(&*v_v, &V::Null)) || matches!(*v_v, V::Undef)) { V::Null } else { v_v.clone() }));
        }
        crate::rt::put_v(&mut *v_called_17, call_text(&*v_onStore, &[v_t_19.clone()], "onStore")?);
    }
    if (truthy(&*v_onValidity)) {
        crate::rt::put_v(&mut *v_v, (method_call(&*v_store, &crate::lit!("getValidity"), &[], false, false, "store.getValidity")?));
        if (truthy(&(if (truthy(&*v_v)) { member_lit(&*v_v, "toJS")? } else { v_v.clone() }))) {
            crate::rt::put_v(&mut *v_t_23, (method_call(&*v_v, &crate::lit!("toJS"), &[], false, false, "v.toJS")?));
        } else {
            crate::rt::put_v(&mut *v_t_23, (if ((strict_eq(&*v_v, &V::Null)) || matches!(*v_v, V::Undef)) { V::Null } else { v_v.clone() }));
        }
        crate::rt::put_v(&mut *v_called_21, call_text(&*v_onValidity, &[v_t_23.clone()], "onValidity")?);
    }
    if (strict_eq(&member_lit(&*v_screen, "look")?, &crate::lit!("bootstrap"))) {
        crate::rt::put_v(&mut *v_value_24, p_ao_screen_host_src_index_bootstrapBinding_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_25, p_ao_screen_host_src_index_t_value(&[], &[])?);
        crate::rt::put_v(&mut *v_port_26, adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("isRoot", V::Bool(true)), ("schema", v_schema.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_port_27, adapters::port("framework.element", &[declared_value(proc_value(p_ds_bootstrap_src_GridContainer_GridContainer_GridContainer, vec![], "GridContainer"), p_ds_bootstrap_src_GridContainer_GridContainer_GridContainer as ProcFn), V::Null, v_port_26.clone()], "")?);
        crate::rt::put_v(&mut *v_port_28, adapters::element(declared_value(proc_value(p_UIStoreProvider_UIStoreProvider, vec![], "UIStoreProvider"), p_UIStoreProvider_UIStoreProvider as ProcFn), &[("store", v_store.clone()), ("onChange", v_onChange.clone()), ("showValidity", not(&not(&V::Bool(truthy(&member_lit(&*v_screen, "showValidity")?)))))], &[v_port_27.clone()], "")?);
        return Ok((adapters::element(declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn), &[("binding", v_value_24.clone()), ("t", v_value_25.clone()), ("validate", v_validateWith.clone())], &[v_port_28.clone()], "")?));
    } else {
        crate::rt::put_v(&mut *v_value_30, p_ao_screen_host_src_index_binding_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_31, p_ao_screen_host_src_index_t_value(&[], &[])?);
        if (truthy(&member_lit(&*v_screen, "dnd")?)) {
            crate::rt::put_v(&mut *v_port_32, adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("isRoot", V::Bool(true)), ("schema", v_schema.clone())], &[], "")?);
            crate::rt::put_v(&mut *v_port_33, adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_GridContainer_GridContainer_GridContainer, vec![], "GridContainer"), p_ds_material_src_GridContainer_GridContainer_GridContainer as ProcFn), V::Null, v_port_32.clone()], "")?);
            crate::rt::put_v(&mut *v_t_37, (adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ao_screen_host_src_index_DndScreen, vec![], "DndScreen"), 2209869151, t_ao_screen_host_src_index_DndScreen as usize), p_ao_screen_host_src_index_DndScreen as ProcFn), &[("onChange", v_onChange.clone())], &[v_port_33.clone()], "")?));
        } else {
            crate::rt::put_v(&mut *v_port_35, adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("isRoot", V::Bool(true)), ("schema", v_schema.clone())], &[], "")?);
            crate::rt::put_v(&mut *v_t_37, (adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_GridContainer_GridContainer_GridContainer, vec![], "GridContainer"), p_ds_material_src_GridContainer_GridContainer_GridContainer as ProcFn), V::Null, v_port_35.clone()], "")?));
        }
        crate::rt::put_v(&mut *v_port_38, adapters::element(declared_value(proc_value(p_UIStoreProvider_UIStoreProvider, vec![], "UIStoreProvider"), p_UIStoreProvider_UIStoreProvider as ProcFn), &[("store", v_store.clone()), ("onChange", v_onChange.clone()), ("showValidity", not(&not(&V::Bool(truthy(&member_lit(&*v_screen, "showValidity")?)))))], &[v_t_37.clone()], "")?);
        crate::rt::put_v(&mut *v_form, (adapters::element(declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn), &[("binding", v_value_30.clone()), ("t", v_value_31.clone()), ("validate", v_validateWith.clone())], &[v_port_38.clone()], "")?));
        if (truthy(&member_lit(&*v_screen, "pickers")?)) {
            crate::rt::put_v(&mut *v_port_40, adapters::port("@mui/x-date-pickers/LocalizationProvider.value.LocalizationProvider", &[], "")?);
            crate::rt::put_v(&mut *v_port_41, adapters::port("@mui/x-date-pickers/AdapterLuxon.value.AdapterLuxon", &[], "")?);
            crate::rt::put_v(&mut *v_t_43, (adapters::element(v_port_40.clone(), &[("dateAdapter", v_port_41.clone())], &[v_form.clone()], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_43, v_form.clone());
        }
        return Ok(v_t_43.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_dictionary (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:155#__package_dictionary (made once)
pub fn p_ao_screen_host_src_index___package_dictionary_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = crate::rt::Lv::undef();
    let mut v_value_2 = crate::rt::Lv::undef();
    let mut v_value_3 = crate::rt::Lv::undef();
    let mut v_value_4 = crate::rt::Lv::undef();
    let mut v_value_5 = crate::rt::Lv::undef();
    let mut v_value_6 = crate::rt::Lv::undef();
    let mut v_value_7 = crate::rt::Lv::undef();
    let mut v_value_8 = crate::rt::Lv::undef();
    let mut v_value_9 = crate::rt::Lv::undef();
    let mut v_value_10 = crate::rt::Lv::undef();
    let mut v_value_11 = crate::rt::Lv::undef();
    let mut v_value_12 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index___package_dictionary_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_dictionary_value"))?);
    } else {
        crate::rt::put_v(&mut *v_value_1, p_de_dnd_dnd_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_2, p_de_errors_errors_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_3, p_de_formats_formats_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_4, p_de_labels_labels_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_5, p_de_pagination_pagination_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_6, p_de_richText_richText_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_7, p_en_dnd_dnd_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_8, p_en_errors_errors_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_9, p_en_formats_formats_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_10, p_en_labels_labels_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_11, p_en_pagination_pagination_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_12, p_en_richText_richText_value(&[], &[])?);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index___package_dictionary_value"), arr(vec![declared_value(proc_value(p_typeToString_typeToString, vec![], "typeToString"), p_typeToString_typeToString as ProcFn), v_value_1.clone(), v_value_2.clone(), v_value_3.clone(), v_value_4.clone(), v_value_5.clone(), v_value_6.clone(), v_value_7.clone(), v_value_8.clone(), v_value_9.clone(), v_value_10.clone(), v_value_11.clone(), v_value_12.clone()])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_dictionary_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_engine (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:211#__package_engine (made once)
pub fn p_ao_screen_host_src_index___package_engine_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = crate::rt::Lv::undef();
    let mut v_value_2 = crate::rt::Lv::undef();
    let mut v_value_3 = crate::rt::Lv::undef();
    let mut v_value_4 = crate::rt::Lv::undef();
    let mut v_value_5 = crate::rt::Lv::undef();
    let mut v_value_6 = crate::rt::Lv::undef();
    let mut v_value_7 = crate::rt::Lv::undef();
    let mut v_value_8 = crate::rt::Lv::undef();
    let mut v_value_9 = crate::rt::Lv::undef();
    let mut v_value_10 = crate::rt::Lv::undef();
    let mut v_value_11 = crate::rt::Lv::undef();
    let mut v_value_12 = crate::rt::Lv::undef();
    let mut v_value_13 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_port_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_port_17 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    let mut v_port_19 = crate::rt::Lv::undef();
    let mut v_port_20 = crate::rt::Lv::undef();
    let mut v_port_21 = crate::rt::Lv::undef();
    let mut v_port_22 = crate::rt::Lv::undef();
    let mut v_port_23 = crate::rt::Lv::undef();
    let mut v_port_24 = crate::rt::Lv::undef();
    let mut v_port_25 = crate::rt::Lv::undef();
    let mut v_port_26 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_port_28 = crate::rt::Lv::undef();
    let mut v_port_29 = crate::rt::Lv::undef();
    let mut v_port_30 = crate::rt::Lv::undef();
    let mut v_port_31 = crate::rt::Lv::undef();
    let mut v_port_32 = crate::rt::Lv::undef();
    let mut v_port_33 = crate::rt::Lv::undef();
    let mut v_port_34 = crate::rt::Lv::undef();
    let mut v_port_35 = crate::rt::Lv::undef();
    let mut v_port_36 = crate::rt::Lv::undef();
    let mut v_port_37 = crate::rt::Lv::undef();
    let mut v_port_38 = crate::rt::Lv::undef();
    let mut v_port_39 = crate::rt::Lv::undef();
    let mut v_port_40 = crate::rt::Lv::undef();
    let mut v_port_41 = crate::rt::Lv::undef();
    let mut v_port_42 = crate::rt::Lv::undef();
    let mut v_port_43 = crate::rt::Lv::undef();
    let mut v_port_44 = crate::rt::Lv::undef();
    let mut v_port_45 = crate::rt::Lv::undef();
    let mut v_port_46 = crate::rt::Lv::undef();
    let mut v_port_47 = crate::rt::Lv::undef();
    let mut v_port_48 = crate::rt::Lv::undef();
    let mut v_port_49 = crate::rt::Lv::undef();
    let mut v_port_50 = crate::rt::Lv::undef();
    let mut v_port_51 = crate::rt::Lv::undef();
    let mut v_port_52 = crate::rt::Lv::undef();
    let mut v_port_53 = crate::rt::Lv::undef();
    let mut v_port_54 = crate::rt::Lv::undef();
    let mut v_port_55 = crate::rt::Lv::undef();
    let mut v_port_56 = crate::rt::Lv::undef();
    let mut v_port_57 = crate::rt::Lv::undef();
    let mut v_port_58 = crate::rt::Lv::undef();
    let mut v_port_59 = crate::rt::Lv::undef();
    let mut v_port_60 = crate::rt::Lv::undef();
    let mut v_port_61 = crate::rt::Lv::undef();
    let mut v_port_62 = crate::rt::Lv::undef();
    let mut v_port_63 = crate::rt::Lv::undef();
    let mut v_port_64 = crate::rt::Lv::undef();
    let mut v_port_65 = crate::rt::Lv::undef();
    let mut v_port_66 = crate::rt::Lv::undef();
    let mut v_port_67 = crate::rt::Lv::undef();
    let mut v_port_68 = crate::rt::Lv::undef();
    let mut v_port_69 = crate::rt::Lv::undef();
    let mut v_port_70 = crate::rt::Lv::undef();
    let mut v_port_71 = crate::rt::Lv::undef();
    let mut v_port_72 = crate::rt::Lv::undef();
    let mut v_port_73 = crate::rt::Lv::undef();
    let mut v_port_74 = crate::rt::Lv::undef();
    let mut v_port_75 = crate::rt::Lv::undef();
    let mut v_port_76 = crate::rt::Lv::undef();
    let mut v_port_77 = crate::rt::Lv::undef();
    let mut v_port_78 = crate::rt::Lv::undef();
    let mut v_port_79 = crate::rt::Lv::undef();
    let mut v_port_80 = crate::rt::Lv::undef();
    let mut v_port_81 = crate::rt::Lv::undef();
    let mut v_port_82 = crate::rt::Lv::undef();
    let mut v_port_83 = crate::rt::Lv::undef();
    let mut v_port_84 = crate::rt::Lv::undef();
    let mut v_port_85 = crate::rt::Lv::undef();
    let mut v_port_86 = crate::rt::Lv::undef();
    let mut v_item_87 = crate::rt::Lv::undef();
    let mut v_item_88 = crate::rt::Lv::undef();
    let mut v_item_89 = crate::rt::Lv::undef();
    let mut v_item_90 = crate::rt::Lv::undef();
    let mut v_item_91 = crate::rt::Lv::undef();
    let mut v_item_92 = crate::rt::Lv::undef();
    let mut v_item_93 = crate::rt::Lv::undef();
    let mut v_item_94 = crate::rt::Lv::undef();
    let mut v_item_95 = crate::rt::Lv::undef();
    let mut v_item_96 = crate::rt::Lv::undef();
    let mut v_item_97 = crate::rt::Lv::undef();
    let mut v_item_98 = crate::rt::Lv::undef();
    let mut v_item_99 = crate::rt::Lv::undef();
    let mut v_item_100 = crate::rt::Lv::undef();
    let mut v_item_101 = crate::rt::Lv::undef();
    let mut v_item_102 = crate::rt::Lv::undef();
    let mut v_item_103 = crate::rt::Lv::undef();
    let mut v_item_104 = crate::rt::Lv::undef();
    let mut v_item_105 = crate::rt::Lv::undef();
    let mut v_item_106 = crate::rt::Lv::undef();
    let mut v_item_107 = crate::rt::Lv::undef();
    let mut v_item_108 = crate::rt::Lv::undef();
    let mut v_item_109 = crate::rt::Lv::undef();
    let mut v_item_110 = crate::rt::Lv::undef();
    let mut v_item_111 = crate::rt::Lv::undef();
    let mut v_item_112 = crate::rt::Lv::undef();
    let mut v_item_113 = crate::rt::Lv::undef();
    let mut v_item_114 = crate::rt::Lv::undef();
    let mut v_item_115 = crate::rt::Lv::undef();
    let mut v_item_116 = crate::rt::Lv::undef();
    let mut v_item_117 = crate::rt::Lv::undef();
    let mut v_item_118 = crate::rt::Lv::undef();
    let mut v_item_119 = crate::rt::Lv::undef();
    let mut v_item_120 = crate::rt::Lv::undef();
    let mut v_item_121 = crate::rt::Lv::undef();
    let mut v_item_122 = crate::rt::Lv::undef();
    let mut v_item_123 = crate::rt::Lv::undef();
    let mut v_item_124 = crate::rt::Lv::undef();
    let mut v_item_125 = crate::rt::Lv::undef();
    let mut v_item_126 = crate::rt::Lv::undef();
    let mut v_item_127 = crate::rt::Lv::undef();
    let mut v_item_128 = crate::rt::Lv::undef();
    let mut v_item_129 = crate::rt::Lv::undef();
    let mut v_item_130 = crate::rt::Lv::undef();
    let mut v_item_131 = crate::rt::Lv::undef();
    let mut v_item_132 = crate::rt::Lv::undef();
    let mut v_item_133 = crate::rt::Lv::undef();
    let mut v_item_134 = crate::rt::Lv::undef();
    let mut v_item_135 = crate::rt::Lv::undef();
    let mut v_item_136 = crate::rt::Lv::undef();
    let mut v_item_137 = crate::rt::Lv::undef();
    let mut v_item_138 = crate::rt::Lv::undef();
    let mut v_item_139 = crate::rt::Lv::undef();
    let mut v_item_140 = crate::rt::Lv::undef();
    let mut v_item_141 = crate::rt::Lv::undef();
    let mut v_item_142 = crate::rt::Lv::undef();
    let mut v_item_143 = crate::rt::Lv::undef();
    let mut v_item_144 = crate::rt::Lv::undef();
    let mut v_item_145 = crate::rt::Lv::undef();
    let mut v_item_146 = crate::rt::Lv::undef();
    let mut v_item_147 = crate::rt::Lv::undef();
    let mut v_item_148 = crate::rt::Lv::undef();
    let mut v_item_149 = crate::rt::Lv::undef();
    let mut v_item_150 = crate::rt::Lv::undef();
    let mut v_item_151 = crate::rt::Lv::undef();
    let mut v_item_152 = crate::rt::Lv::undef();
    let mut v_item_153 = crate::rt::Lv::undef();
    let mut v_item_154 = crate::rt::Lv::undef();
    let mut v_item_155 = crate::rt::Lv::undef();
    let mut v_item_156 = crate::rt::Lv::undef();
    let mut v_item_157 = crate::rt::Lv::undef();
    let mut v_item_158 = crate::rt::Lv::undef();
    let mut v_item_159 = crate::rt::Lv::undef();
    let mut v_item_160 = crate::rt::Lv::undef();
    let mut v_item_161 = crate::rt::Lv::undef();
    let mut v_item_162 = crate::rt::Lv::undef();
    let mut v_item_163 = crate::rt::Lv::undef();
    let mut v_items_164 = crate::rt::Lv::undef();
    let mut v_items_165 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index___package_engine_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_engine_value"))?);
    } else {
        crate::rt::put_v(&mut *v_value_1, p_ExtractStorePlugin_ExtractStorePlugin_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_2, p_SchemaResourceProvider_SchemaResourceProvider_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_3, p_storeUpdater_storeUpdater_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_4, p_UIApi_UIApiContext_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_5, p_UIApi_schemaLocalCachePath_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_6, p_getValues_doExtractValues_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_7, p_getValidity_doExtractValidity_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_8, p_UIStore_UIStore_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_9, p_NextPlugin_NextPluginMemo_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_10, p_ObjectRenderer_ObjectRenderer_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_11, p_SchemaLayer_SchemaLayer_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_12, p_SchemaRootProvider_SchemaRootProvider_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_13, p_VirtualWidgetRenderer_defaultVirtualWidgets_value(&[], &[])?);
        crate::rt::put_v(&mut *v_port_14, adapters::port("js.globalNamed", &[crate::lit!("__engine_94")], "")?);
        crate::rt::put_v(&mut *v_port_15, adapters::port("js.globalNamed", &[crate::lit!("__engine_95")], "")?);
        crate::rt::put_v(&mut *v_port_16, adapters::port("js.globalNamed", &[crate::lit!("__engine_96")], "")?);
        crate::rt::put_v(&mut *v_port_17, adapters::port("js.globalNamed", &[crate::lit!("__engine_97")], "")?);
        crate::rt::put_v(&mut *v_port_18, adapters::port("js.globalNamed", &[crate::lit!("__engine_98")], "")?);
        crate::rt::put_v(&mut *v_port_19, adapters::port("js.globalNamed", &[crate::lit!("__engine_99")], "")?);
        crate::rt::put_v(&mut *v_port_20, adapters::port("js.globalNamed", &[crate::lit!("__engine_100")], "")?);
        crate::rt::put_v(&mut *v_port_21, adapters::port("js.globalNamed", &[crate::lit!("__engine_101")], "")?);
        crate::rt::put_v(&mut *v_port_22, adapters::port("js.globalNamed", &[crate::lit!("__engine_102")], "")?);
        crate::rt::put_v(&mut *v_port_23, adapters::port("js.globalNamed", &[crate::lit!("__engine_103")], "")?);
        crate::rt::put_v(&mut *v_port_24, adapters::port("js.globalNamed", &[crate::lit!("__engine_104")], "")?);
        crate::rt::put_v(&mut *v_port_25, adapters::port("js.globalNamed", &[crate::lit!("__engine_105")], "")?);
        crate::rt::put_v(&mut *v_port_26, adapters::port("js.globalNamed", &[crate::lit!("__engine_106")], "")?);
        crate::rt::put_v(&mut *v_port_27, adapters::port("js.globalNamed", &[crate::lit!("__engine_107")], "")?);
        crate::rt::put_v(&mut *v_port_28, adapters::port("js.globalNamed", &[crate::lit!("__engine_108")], "")?);
        crate::rt::put_v(&mut *v_port_29, adapters::port("js.globalNamed", &[crate::lit!("__engine_109")], "")?);
        crate::rt::put_v(&mut *v_port_30, adapters::port("js.globalNamed", &[crate::lit!("__engine_110")], "")?);
        crate::rt::put_v(&mut *v_port_31, adapters::port("js.globalNamed", &[crate::lit!("__engine_111")], "")?);
        crate::rt::put_v(&mut *v_port_32, adapters::port("js.globalNamed", &[crate::lit!("__engine_112")], "")?);
        crate::rt::put_v(&mut *v_port_33, adapters::port("js.globalNamed", &[crate::lit!("__engine_113")], "")?);
        crate::rt::put_v(&mut *v_port_34, adapters::port("js.globalNamed", &[crate::lit!("__engine_114")], "")?);
        crate::rt::put_v(&mut *v_port_35, adapters::port("js.globalNamed", &[crate::lit!("__engine_115")], "")?);
        crate::rt::put_v(&mut *v_port_36, adapters::port("js.globalNamed", &[crate::lit!("__engine_116")], "")?);
        crate::rt::put_v(&mut *v_port_37, adapters::port("js.globalNamed", &[crate::lit!("__engine_117")], "")?);
        crate::rt::put_v(&mut *v_port_38, adapters::port("js.globalNamed", &[crate::lit!("__engine_118")], "")?);
        crate::rt::put_v(&mut *v_port_39, adapters::port("js.globalNamed", &[crate::lit!("__engine_119")], "")?);
        crate::rt::put_v(&mut *v_port_40, adapters::port("js.globalNamed", &[crate::lit!("__engine_120")], "")?);
        crate::rt::put_v(&mut *v_port_41, adapters::port("js.globalNamed", &[crate::lit!("__engine_121")], "")?);
        crate::rt::put_v(&mut *v_port_42, adapters::port("js.globalNamed", &[crate::lit!("__engine_122")], "")?);
        crate::rt::put_v(&mut *v_port_43, adapters::port("js.globalNamed", &[crate::lit!("__engine_123")], "")?);
        crate::rt::put_v(&mut *v_port_44, adapters::port("js.globalNamed", &[crate::lit!("__engine_124")], "")?);
        crate::rt::put_v(&mut *v_port_45, adapters::port("js.globalNamed", &[crate::lit!("__engine_125")], "")?);
        crate::rt::put_v(&mut *v_port_46, adapters::port("js.globalNamed", &[crate::lit!("__engine_126")], "")?);
        crate::rt::put_v(&mut *v_port_47, adapters::port("js.globalNamed", &[crate::lit!("__engine_127")], "")?);
        crate::rt::put_v(&mut *v_port_48, adapters::port("js.globalNamed", &[crate::lit!("__engine_128")], "")?);
        crate::rt::put_v(&mut *v_port_49, adapters::port("js.globalNamed", &[crate::lit!("__engine_129")], "")?);
        crate::rt::put_v(&mut *v_port_50, adapters::port("js.globalNamed", &[crate::lit!("__engine_130")], "")?);
        crate::rt::put_v(&mut *v_port_51, adapters::port("js.globalNamed", &[crate::lit!("__engine_131")], "")?);
        crate::rt::put_v(&mut *v_port_52, adapters::port("js.globalNamed", &[crate::lit!("__engine_132")], "")?);
        crate::rt::put_v(&mut *v_port_53, adapters::port("js.globalNamed", &[crate::lit!("__engine_133")], "")?);
        crate::rt::put_v(&mut *v_port_54, adapters::port("js.globalNamed", &[crate::lit!("__engine_134")], "")?);
        crate::rt::put_v(&mut *v_port_55, adapters::port("js.globalNamed", &[crate::lit!("__engine_135")], "")?);
        crate::rt::put_v(&mut *v_port_56, adapters::port("js.globalNamed", &[crate::lit!("__engine_136")], "")?);
        crate::rt::put_v(&mut *v_port_57, adapters::port("js.globalNamed", &[crate::lit!("__engine_137")], "")?);
        crate::rt::put_v(&mut *v_port_58, adapters::port("js.globalNamed", &[crate::lit!("__engine_138")], "")?);
        crate::rt::put_v(&mut *v_port_59, adapters::port("js.globalNamed", &[crate::lit!("__engine_139")], "")?);
        crate::rt::put_v(&mut *v_port_60, adapters::port("js.globalNamed", &[crate::lit!("__engine_140")], "")?);
        crate::rt::put_v(&mut *v_port_61, adapters::port("js.globalNamed", &[crate::lit!("__engine_141")], "")?);
        crate::rt::put_v(&mut *v_port_62, adapters::port("js.globalNamed", &[crate::lit!("__engine_142")], "")?);
        crate::rt::put_v(&mut *v_port_63, adapters::port("js.globalNamed", &[crate::lit!("__engine_143")], "")?);
        crate::rt::put_v(&mut *v_port_64, adapters::port("js.globalNamed", &[crate::lit!("__engine_144")], "")?);
        crate::rt::put_v(&mut *v_port_65, adapters::port("js.globalNamed", &[crate::lit!("__engine_145")], "")?);
        crate::rt::put_v(&mut *v_port_66, adapters::port("js.globalNamed", &[crate::lit!("__engine_146")], "")?);
        crate::rt::put_v(&mut *v_port_67, adapters::port("js.globalNamed", &[crate::lit!("__engine_147")], "")?);
        crate::rt::put_v(&mut *v_port_68, adapters::port("js.globalNamed", &[crate::lit!("__engine_148")], "")?);
        crate::rt::put_v(&mut *v_port_69, adapters::port("js.globalNamed", &[crate::lit!("__engine_149")], "")?);
        crate::rt::put_v(&mut *v_port_70, adapters::port("js.globalNamed", &[crate::lit!("__engine_150")], "")?);
        crate::rt::put_v(&mut *v_port_71, adapters::port("js.globalNamed", &[crate::lit!("__engine_151")], "")?);
        crate::rt::put_v(&mut *v_port_72, adapters::port("js.globalNamed", &[crate::lit!("__engine_152")], "")?);
        crate::rt::put_v(&mut *v_port_73, adapters::port("js.globalNamed", &[crate::lit!("__engine_153")], "")?);
        crate::rt::put_v(&mut *v_port_74, adapters::port("js.globalNamed", &[crate::lit!("__engine_154")], "")?);
        crate::rt::put_v(&mut *v_port_75, adapters::port("js.globalNamed", &[crate::lit!("__engine_155")], "")?);
        crate::rt::put_v(&mut *v_port_76, adapters::port("js.globalNamed", &[crate::lit!("__engine_156")], "")?);
        crate::rt::put_v(&mut *v_port_77, adapters::port("js.globalNamed", &[crate::lit!("__engine_157")], "")?);
        crate::rt::put_v(&mut *v_port_78, adapters::port("js.globalNamed", &[crate::lit!("__engine_158")], "")?);
        crate::rt::put_v(&mut *v_port_79, adapters::port("js.globalNamed", &[crate::lit!("__engine_159")], "")?);
        crate::rt::put_v(&mut *v_port_80, adapters::port("js.globalNamed", &[crate::lit!("__engine_160")], "")?);
        crate::rt::put_v(&mut *v_port_81, adapters::port("js.globalNamed", &[crate::lit!("__engine_161")], "")?);
        crate::rt::put_v(&mut *v_port_82, adapters::port("js.globalNamed", &[crate::lit!("__engine_162")], "")?);
        crate::rt::put_v(&mut *v_port_83, adapters::port("js.globalNamed", &[crate::lit!("__engine_163")], "")?);
        crate::rt::put_v(&mut *v_port_84, adapters::port("js.globalNamed", &[crate::lit!("__engine_164")], "")?);
        crate::rt::put_v(&mut *v_port_85, adapters::port("js.globalNamed", &[crate::lit!("__engine_165")], "")?);
        crate::rt::put_v(&mut *v_port_86, adapters::port("js.globalNamed", &[crate::lit!("__engine_166")], "")?);
        crate::rt::put_v(&mut *v_item_87, declared_value(proc_value(p_applyWidgetEngine_applyWidgetEngine, vec![], "applyWidgetEngine"), p_applyWidgetEngine_applyWidgetEngine as ProcFn));
        crate::rt::put_v(&mut *v_item_88, declared_value(proc_value(p_applyWidgetEngine_injectWidgetEngine, vec![], "injectWidgetEngine"), p_applyWidgetEngine_injectWidgetEngine as ProcFn));
        crate::rt::put_v(&mut *v_item_89, declared_value(proc_value(p_NoWidget_NoWidget, vec![], "NoWidget"), p_NoWidget_NoWidget as ProcFn));
        crate::rt::put_v(&mut *v_item_90, declared_value(proc_value(p_SchemaResourceProvider_SchemaResourceProviderBase, vec![], "SchemaResourceProviderBase"), p_SchemaResourceProvider_SchemaResourceProviderBase as ProcFn));
        crate::rt::put_v(&mut *v_item_91, declared_value(proc_value(p_SchemaResourceProvider_useSchemaResource, vec![], "useSchemaResource"), p_SchemaResourceProvider_useSchemaResource as ProcFn));
        crate::rt::put_v(&mut *v_item_92, declared_value(proc_value(p_buildScopeTree_buildScopeTree, vec![], "buildScopeTree"), p_buildScopeTree_buildScopeTree as ProcFn));
        crate::rt::put_v(&mut *v_item_93, declared_value(proc_value(p_buildTree_buildTree, vec![], "buildTree"), p_buildTree_buildTree as ProcFn));
        crate::rt::put_v(&mut *v_item_94, declared_value(proc_value(p_storeBuildScopeTree_storeBuildScopeTree, vec![], "storeBuildScopeTree"), p_storeBuildScopeTree_storeBuildScopeTree as ProcFn));
        crate::rt::put_v(&mut *v_item_95, declared_value(proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals, vec![], "scopeUpdaterInternals"), p_scopeUpdaterInternals_scopeUpdaterInternals as ProcFn));
        crate::rt::put_v(&mut *v_item_96, declared_value(proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals2, vec![], "scopeUpdaterInternals2"), p_scopeUpdaterInternals_scopeUpdaterInternals2 as ProcFn));
        crate::rt::put_v(&mut *v_item_97, declared_value(proc_value(p_scopeUpdaterValidity_scopeUpdaterValidity, vec![], "scopeUpdaterValidity"), p_scopeUpdaterValidity_scopeUpdaterValidity as ProcFn));
        crate::rt::put_v(&mut *v_item_98, declared_value(proc_value(p_scopeUpdaterValues_scopeUpdaterValues, vec![], "scopeUpdaterValues"), p_scopeUpdaterValues_scopeUpdaterValues as ProcFn));
        crate::rt::put_v(&mut *v_item_99, declared_value(proc_value(p_updateStoreScope_updateStoreScope, vec![], "updateStoreScope"), p_updateStoreScope_updateStoreScope as ProcFn));
        crate::rt::put_v(&mut *v_item_100, declared_value(proc_value(p_storeUpdater_createActionsReducer, vec![], "createActionsReducer"), p_storeUpdater_createActionsReducer as ProcFn));
        crate::rt::put_v(&mut *v_item_101, declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn));
        crate::rt::put_v(&mut *v_item_102, declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn));
        crate::rt::put_v(&mut *v_item_103, declared_value(proc_value(p_UIApi_useProgress, vec![], "useProgress"), p_UIApi_useProgress as ProcFn));
        crate::rt::put_v(&mut *v_item_104, declared_value(proc_value(p_UIApi_useUIApi, vec![], "useUIApi"), p_UIApi_useUIApi as ProcFn));
        crate::rt::put_v(&mut *v_item_105, declared_value(proc_value(p_UIApi_isLoaded, vec![], "isLoaded"), p_UIApi_isLoaded as ProcFn));
        crate::rt::put_v(&mut *v_item_106, declared_value(proc_value(p_UIApi_UIApiProvider, vec![], "UIApiProvider"), p_UIApi_UIApiProvider as ProcFn));
        crate::rt::put_v(&mut *v_item_107, declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn));
        crate::rt::put_v(&mut *v_item_108, declared_value(proc_value(p_UIMeta_useUIMeta, vec![], "useUIMeta"), p_UIMeta_useUIMeta as ProcFn));
        crate::rt::put_v(&mut *v_item_109, declared_value(proc_value(p_extractValidity_extractValidity, vec![], "extractValidity"), p_extractValidity_extractValidity as ProcFn));
        crate::rt::put_v(&mut *v_item_110, declared_value(proc_value(p_extractValue_extractValue, vec![], "extractValue"), p_extractValue_extractValue as ProcFn));
        crate::rt::put_v(&mut *v_item_111, declared_value(proc_value(p_getValues_getValues, vec![], "getValues"), p_getValues_getValues as ProcFn));
        crate::rt::put_v(&mut *v_item_112, declared_value(proc_value(p_getValidity_getValidity, vec![], "getValidity"), p_getValidity_getValidity as ProcFn));
        crate::rt::put_v(&mut *v_item_113, declared_value(proc_value(p_UIStore_createStore, vec![], "createStore"), p_UIStore_createStore as ProcFn));
        crate::rt::put_v(&mut *v_item_114, declared_value(proc_value(p_UIStore_createEmptyStore, vec![], "createEmptyStore"), p_UIStore_createEmptyStore as ProcFn));
        crate::rt::put_v(&mut *v_item_115, declared_value(proc_value(p_UIStore_prependKey, vec![], "prependKey"), p_UIStore_prependKey as ProcFn));
        crate::rt::put_v(&mut *v_item_116, declared_value(proc_value(p_UIStore_shouldDeleteOnEmpty, vec![], "shouldDeleteOnEmpty"), p_UIStore_shouldDeleteOnEmpty as ProcFn));
        crate::rt::put_v(&mut *v_item_117, declared_value(proc_value(p_UIStore_addNestKey, vec![], "addNestKey"), p_UIStore_addNestKey as ProcFn));
        crate::rt::put_v(&mut *v_item_118, declared_value(proc_value(p_UIStoreProvider_UIConfigProvider, vec![], "UIConfigProvider"), p_UIStoreProvider_UIConfigProvider as ProcFn));
        crate::rt::put_v(&mut *v_item_119, declared_value(proc_value(p_UIStoreProvider_UIStoreProvider, vec![], "UIStoreProvider"), p_UIStoreProvider_UIStoreProvider as ProcFn));
        crate::rt::put_v(&mut *v_item_120, declared_value(proc_value(p_UIStoreProvider_useUIStore, vec![], "useUIStore"), p_UIStoreProvider_useUIStore as ProcFn));
        crate::rt::put_v(&mut *v_item_121, declared_value(proc_value(p_UIStoreProvider_useUIConfig, vec![], "useUIConfig"), p_UIStoreProvider_useUIConfig as ProcFn));
        crate::rt::put_v(&mut *v_item_122, declared_value(proc_value(p_UIStoreActions_isAffectingValue, vec![], "isAffectingValue"), p_UIStoreActions_isAffectingValue as ProcFn));
        crate::rt::put_v(&mut *v_item_123, declared_value(proc_value(p_UIStoreActionsProvider_UIStoreActionsProvider, vec![], "UIStoreActionsProvider"), p_UIStoreActionsProvider_UIStoreActionsProvider as ProcFn));
        crate::rt::put_v(&mut *v_item_124, declared_value(proc_value(p_UIStoreActionsProvider_useUIStoreActions, vec![], "useUIStoreActions"), p_UIStoreActionsProvider_useUIStoreActions as ProcFn));
        crate::rt::put_v(&mut *v_item_125, declared_value(proc_value(p_memo_memo, vec![], "memo"), p_memo_memo as ProcFn));
        crate::rt::put_v(&mut *v_item_126, declared_value(proc_value(p_getDisplayName_getDisplayName, vec![], "getDisplayName"), p_getDisplayName_getDisplayName as ProcFn));
        crate::rt::put_v(&mut *v_item_127, declared_value(proc_value(p_useDebounceValue_useDebounceValue, vec![], "useDebounceValue"), p_useDebounceValue_useDebounceValue as ProcFn));
        crate::rt::put_v(&mut *v_item_128, declared_value(proc_value(p_useImmutable_useImmutable, vec![], "useImmutable"), p_useImmutable_useImmutable as ProcFn));
        crate::rt::put_v(&mut *v_item_129, declared_value(proc_value(p_useMemoObject_useMemoObject, vec![], "useMemoObject"), p_useMemoObject_useMemoObject as ProcFn));
        crate::rt::put_v(&mut *v_item_130, declared_value(proc_value(p_useMemoWithObject_useMemoWithObject, vec![], "useMemoWithObject"), p_useMemoWithObject_useMemoWithObject as ProcFn));
        crate::rt::put_v(&mut *v_item_131, declared_value(proc_value(p_ValidityReporter_ValidityReporter, vec![], "ValidityReporter"), p_ValidityReporter_ValidityReporter as ProcFn));
        crate::rt::put_v(&mut *v_item_132, declared_value(proc_value(p_NextPlugin_useNext, vec![], "useNext"), p_NextPlugin_useNext as ProcFn));
        crate::rt::put_v(&mut *v_item_133, declared_value(proc_value(p_NextPlugin_makeNext, vec![], "makeNext"), p_NextPlugin_makeNext as ProcFn));
        crate::rt::put_v(&mut *v_item_134, declared_value(proc_value(p_NextPlugin_NextPlugin, vec![], "NextPlugin"), p_NextPlugin_NextPlugin as ProcFn));
        crate::rt::put_v(&mut *v_item_135, declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn));
        crate::rt::put_v(&mut *v_item_136, class_value_of(&crate::lit!("WidgetEngineErrorBoundary_WidgetEngineErrorBoundary")));
        crate::rt::put_v(&mut *v_item_137, declared_value(proc_value(p_WidgetRenderer_WidgetRenderer, vec![], "WidgetRenderer"), p_WidgetRenderer_WidgetRenderer as ProcFn));
        crate::rt::put_v(&mut *v_item_138, declared_value(proc_value(p_CombiningHandler_CombiningHandler, vec![], "CombiningHandler"), p_CombiningHandler_CombiningHandler as ProcFn));
        crate::rt::put_v(&mut *v_item_139, declared_value(proc_value(p_useSchemaCombine_handleSchemaCombine, vec![], "handleSchemaCombine"), p_useSchemaCombine_handleSchemaCombine as ProcFn));
        crate::rt::put_v(&mut *v_item_140, declared_value(proc_value(p_useSchemaCombine_useSchemaCombine, vec![], "useSchemaCombine"), p_useSchemaCombine_useSchemaCombine as ProcFn));
        crate::rt::put_v(&mut *v_item_141, declared_value(proc_value(p_ConditionalHandler_ConditionalHandler, vec![], "ConditionalHandler"), p_ConditionalHandler_ConditionalHandler as ProcFn));
        crate::rt::put_v(&mut *v_item_142, declared_value(proc_value(p_handleIfElseThen_handleIfElseThen, vec![], "handleIfElseThen"), p_handleIfElseThen_handleIfElseThen as ProcFn));
        crate::rt::put_v(&mut *v_item_143, declared_value(proc_value(p_DefaultHandler_DefaultHandler, vec![], "DefaultHandler"), p_DefaultHandler_DefaultHandler as ProcFn));
        crate::rt::put_v(&mut *v_item_144, declared_value(proc_value(p_DependentHandler_DependentHandler, vec![], "DependentHandler"), p_DependentHandler_DependentHandler as ProcFn));
        crate::rt::put_v(&mut *v_item_145, declared_value(proc_value(p_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin, vec![], "InjectSplitSchemaPlugin"), p_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin as ProcFn));
        crate::rt::put_v(&mut *v_item_146, declared_value(proc_value(p_ObjectRenderer_ObjectRendererBase, vec![], "ObjectRendererBase"), p_ObjectRenderer_ObjectRendererBase as ProcFn));
        crate::rt::put_v(&mut *v_item_147, declared_value(proc_value(p_parseRefs_parseRefs, vec![], "parseRefs"), p_parseRefs_parseRefs as ProcFn));
        crate::rt::put_v(&mut *v_item_148, declared_value(proc_value(p_ReferencingHandler_ReferencingHandler, vec![], "ReferencingHandler"), p_ReferencingHandler_ReferencingHandler as ProcFn));
        crate::rt::put_v(&mut *v_item_149, class_value_of(&crate::lit!("resolveRef_SchemaRefPending")));
        crate::rt::put_v(&mut *v_item_150, declared_value(proc_value(p_resolveRef_resolveRef, vec![], "resolveRef"), p_resolveRef_resolveRef as ProcFn));
        crate::rt::put_v(&mut *v_item_151, declared_value(proc_value(p_schemaRefUtils_isRelUrl, vec![], "isRelUrl"), p_schemaRefUtils_isRelUrl as ProcFn));
        crate::rt::put_v(&mut *v_item_152, declared_value(proc_value(p_schemaRefUtils_getFragmentFromUrl, vec![], "getFragmentFromUrl"), p_schemaRefUtils_getFragmentFromUrl as ProcFn));
        crate::rt::put_v(&mut *v_item_153, declared_value(proc_value(p_schemaRefUtils_getCleanRefUrl, vec![], "getCleanRefUrl"), p_schemaRefUtils_getCleanRefUrl as ProcFn));
        crate::rt::put_v(&mut *v_item_154, declared_value(proc_value(p_schemaRefUtils_makeUrlFromRef, vec![], "makeUrlFromRef"), p_schemaRefUtils_makeUrlFromRef as ProcFn));
        crate::rt::put_v(&mut *v_item_155, declared_value(proc_value(p_useSchemaNetworkRef_useSchemaNetworkRef, vec![], "useSchemaNetworkRef"), p_useSchemaNetworkRef_useSchemaNetworkRef as ProcFn));
        crate::rt::put_v(&mut *v_item_156, declared_value(proc_value(p_useSchemaRef_useSchemaRef, vec![], "useSchemaRef"), p_useSchemaRef_useSchemaRef as ProcFn));
        crate::rt::put_v(&mut *v_item_157, declared_value(proc_value(p_SchemaRootProvider_isRootSchema, vec![], "isRootSchema"), p_SchemaRootProvider_isRootSchema as ProcFn));
        crate::rt::put_v(&mut *v_item_158, declared_value(proc_value(p_SchemaRootProvider_SchemaRootProviderBase, vec![], "SchemaRootProviderBase"), p_SchemaRootProvider_SchemaRootProviderBase as ProcFn));
        crate::rt::put_v(&mut *v_item_159, declared_value(proc_value(p_SchemaRootProvider_useSchemaRoot, vec![], "useSchemaRoot"), p_SchemaRootProvider_useSchemaRoot as ProcFn));
        crate::rt::put_v(&mut *v_item_160, declared_value(proc_value(p_VirtualWidgetRenderer_VirtualArrayRenderer, vec![], "VirtualArrayRenderer"), p_VirtualWidgetRenderer_VirtualArrayRenderer as ProcFn));
        crate::rt::put_v(&mut *v_item_161, declared_value(proc_value(p_VirtualWidgetRenderer_VirtualWidgetRenderer, vec![], "VirtualWidgetRenderer"), p_VirtualWidgetRenderer_VirtualWidgetRenderer as ProcFn));
        crate::rt::put_v(&mut *v_item_162, declared_value(proc_value(p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder, vec![], "schemaPluginsAdapterBuilder"), p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder as ProcFn));
        crate::rt::put_v(&mut *v_item_163, declared_value(proc_value(p_isInvalid_isInvalid, vec![], "isInvalid"), p_isInvalid_isInvalid as ProcFn));
        crate::rt::put_v(&mut *v_items_164, arr(vec![v_item_87.clone(), v_item_88.clone(), v_value_1.clone(), v_item_89.clone(), v_item_90.clone(), v_value_2.clone(), v_item_91.clone(), v_item_92.clone(), v_item_93.clone(), v_item_94.clone(), v_item_95.clone(), v_item_96.clone(), v_item_97.clone(), v_item_98.clone(), v_item_99.clone(), v_item_100.clone(), v_value_3.clone(), v_item_101.clone(), v_item_102.clone(), V::Bool(false), crate::lit!("start"), V::Bool(true), crate::lit!("error"), v_item_103.clone(), v_value_4.clone(), v_item_104.clone(), v_value_5.clone(), v_item_105.clone(), v_item_106.clone(), v_item_107.clone(), v_item_108.clone(), v_item_109.clone(), v_item_110.clone(), v_item_111.clone(), v_value_6.clone(), v_item_112.clone(), v_value_7.clone(), v_value_8.clone(), v_item_113.clone(), v_item_114.clone(), v_item_115.clone(), v_item_116.clone(), v_item_117.clone(), v_item_118.clone(), v_item_119.clone(), v_item_120.clone(), v_item_121.clone(), v_item_122.clone(), v_item_123.clone(), v_item_124.clone(), v_item_125.clone(), v_item_126.clone(), v_item_127.clone(), v_item_128.clone(), v_item_129.clone(), v_item_130.clone(), v_item_131.clone(), v_item_132.clone(), v_item_133.clone(), v_item_134.clone(), v_value_9.clone(), v_item_135.clone(), v_item_136.clone(), v_item_137.clone(), v_item_138.clone(), v_item_139.clone(), v_item_140.clone(), v_item_141.clone(), v_item_142.clone(), v_item_143.clone(), v_item_144.clone(), v_item_145.clone(), v_item_146.clone(), v_value_10.clone(), v_item_147.clone(), v_item_148.clone(), v_item_149.clone(), v_item_150.clone(), v_item_151.clone(), v_item_152.clone(), v_item_153.clone(), v_item_154.clone(), v_item_155.clone(), v_item_156.clone(), v_value_11.clone(), v_item_157.clone(), v_item_158.clone(), v_value_12.clone(), v_item_159.clone(), v_item_160.clone(), v_value_13.clone(), v_item_161.clone(), v_item_162.clone(), v_item_163.clone(), v_port_14.clone(), v_port_15.clone(), v_port_16.clone(), v_port_17.clone(), v_port_18.clone(), v_port_19.clone(), v_port_20.clone(), v_port_21.clone(), v_port_22.clone(), v_port_23.clone(), v_port_24.clone(), v_port_25.clone(), v_port_26.clone(), v_port_27.clone(), v_port_28.clone(), v_port_29.clone(), v_port_30.clone(), v_port_31.clone(), v_port_32.clone(), v_port_33.clone(), v_port_34.clone(), v_port_35.clone(), v_port_36.clone(), v_port_37.clone(), v_port_38.clone(), v_port_39.clone(), v_port_40.clone(), v_port_41.clone(), v_port_42.clone(), v_port_43.clone(), v_port_44.clone(), v_port_45.clone()]));
        crate::rt::put_v(&mut *v_items_165, arr(vec![v_port_46.clone(), v_port_47.clone(), v_port_48.clone(), v_port_49.clone(), v_port_50.clone(), v_port_51.clone(), v_port_52.clone(), v_port_53.clone(), v_port_54.clone(), v_port_55.clone(), v_port_56.clone(), v_port_57.clone(), v_port_58.clone(), v_port_59.clone(), v_port_60.clone(), v_port_61.clone(), v_port_62.clone(), v_port_63.clone(), v_port_64.clone(), v_port_65.clone(), v_port_66.clone(), v_port_67.clone(), v_port_68.clone(), v_port_69.clone(), v_port_70.clone(), v_port_71.clone(), v_port_72.clone(), v_port_73.clone(), v_port_74.clone(), v_port_75.clone(), v_port_76.clone(), v_port_77.clone(), v_port_78.clone(), v_port_79.clone(), v_port_80.clone(), v_port_81.clone(), v_port_82.clone(), v_port_83.clone(), v_port_84.clone(), v_port_85.clone(), v_port_86.clone()]));
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index___package_engine_value"), concatenate(&[v_items_164.clone(), v_items_165.clone()])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_engine_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_ds_material (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:264#__package_ds_material (made once)
pub fn p_ao_screen_host_src_index___package_ds_material_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = crate::rt::Lv::undef();
    let mut v_value_2 = crate::rt::Lv::undef();
    let mut v_value_3 = crate::rt::Lv::undef();
    let mut v_value_4 = crate::rt::Lv::undef();
    let mut v_value_5 = crate::rt::Lv::undef();
    let mut v_value_6 = crate::rt::Lv::undef();
    let mut v_value_7 = crate::rt::Lv::undef();
    let mut v_value_8 = crate::rt::Lv::undef();
    let mut v_value_9 = crate::rt::Lv::undef();
    let mut v_value_10 = crate::rt::Lv::undef();
    let mut v_value_11 = crate::rt::Lv::undef();
    let mut v_value_12 = crate::rt::Lv::undef();
    let mut v_value_13 = crate::rt::Lv::undef();
    let mut v_value_14 = crate::rt::Lv::undef();
    let mut v_value_15 = crate::rt::Lv::undef();
    let mut v_value_16 = crate::rt::Lv::undef();
    let mut v_value_17 = crate::rt::Lv::undef();
    let mut v_value_18 = crate::rt::Lv::undef();
    let mut v_value_19 = crate::rt::Lv::undef();
    let mut v_value_20 = crate::rt::Lv::undef();
    let mut v_value_21 = crate::rt::Lv::undef();
    let mut v_port_22 = crate::rt::Lv::undef();
    let mut v_port_23 = crate::rt::Lv::undef();
    let mut v_port_24 = crate::rt::Lv::undef();
    let mut v_port_25 = crate::rt::Lv::undef();
    let mut v_port_26 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_port_28 = crate::rt::Lv::undef();
    let mut v_port_29 = crate::rt::Lv::undef();
    let mut v_port_30 = crate::rt::Lv::undef();
    let mut v_port_31 = crate::rt::Lv::undef();
    let mut v_port_32 = crate::rt::Lv::undef();
    let mut v_port_33 = crate::rt::Lv::undef();
    let mut v_port_34 = crate::rt::Lv::undef();
    let mut v_port_35 = crate::rt::Lv::undef();
    let mut v_port_36 = crate::rt::Lv::undef();
    let mut v_port_37 = crate::rt::Lv::undef();
    let mut v_port_38 = crate::rt::Lv::undef();
    let mut v_port_39 = crate::rt::Lv::undef();
    let mut v_port_40 = crate::rt::Lv::undef();
    let mut v_port_41 = crate::rt::Lv::undef();
    let mut v_port_42 = crate::rt::Lv::undef();
    let mut v_port_43 = crate::rt::Lv::undef();
    let mut v_port_44 = crate::rt::Lv::undef();
    let mut v_port_45 = crate::rt::Lv::undef();
    let mut v_port_46 = crate::rt::Lv::undef();
    let mut v_port_47 = crate::rt::Lv::undef();
    let mut v_port_48 = crate::rt::Lv::undef();
    let mut v_port_49 = crate::rt::Lv::undef();
    let mut v_port_50 = crate::rt::Lv::undef();
    let mut v_port_51 = crate::rt::Lv::undef();
    let mut v_port_52 = crate::rt::Lv::undef();
    let mut v_port_53 = crate::rt::Lv::undef();
    let mut v_port_54 = crate::rt::Lv::undef();
    let mut v_port_55 = crate::rt::Lv::undef();
    let mut v_port_56 = crate::rt::Lv::undef();
    let mut v_port_57 = crate::rt::Lv::undef();
    let mut v_port_58 = crate::rt::Lv::undef();
    let mut v_port_59 = crate::rt::Lv::undef();
    let mut v_port_60 = crate::rt::Lv::undef();
    let mut v_port_61 = crate::rt::Lv::undef();
    let mut v_port_62 = crate::rt::Lv::undef();
    let mut v_port_63 = crate::rt::Lv::undef();
    let mut v_port_64 = crate::rt::Lv::undef();
    let mut v_port_65 = crate::rt::Lv::undef();
    let mut v_port_66 = crate::rt::Lv::undef();
    let mut v_port_67 = crate::rt::Lv::undef();
    let mut v_item_68 = crate::rt::Lv::undef();
    let mut v_item_69 = crate::rt::Lv::undef();
    let mut v_item_70 = crate::rt::Lv::undef();
    let mut v_item_71 = crate::rt::Lv::undef();
    let mut v_item_72 = crate::rt::Lv::undef();
    let mut v_item_73 = crate::rt::Lv::undef();
    let mut v_item_74 = crate::rt::Lv::undef();
    let mut v_item_75 = crate::rt::Lv::undef();
    let mut v_item_76 = crate::rt::Lv::undef();
    let mut v_item_77 = crate::rt::Lv::undef();
    let mut v_item_78 = crate::rt::Lv::undef();
    let mut v_item_79 = crate::rt::Lv::undef();
    let mut v_item_80 = crate::rt::Lv::undef();
    let mut v_item_81 = crate::rt::Lv::undef();
    let mut v_item_82 = crate::rt::Lv::undef();
    let mut v_item_83 = crate::rt::Lv::undef();
    let mut v_item_84 = crate::rt::Lv::undef();
    let mut v_item_85 = crate::rt::Lv::undef();
    let mut v_item_86 = crate::rt::Lv::undef();
    let mut v_item_87 = crate::rt::Lv::undef();
    let mut v_item_88 = crate::rt::Lv::undef();
    let mut v_item_89 = crate::rt::Lv::undef();
    let mut v_item_90 = crate::rt::Lv::undef();
    let mut v_item_91 = crate::rt::Lv::undef();
    let mut v_item_92 = crate::rt::Lv::undef();
    let mut v_item_93 = crate::rt::Lv::undef();
    let mut v_item_94 = crate::rt::Lv::undef();
    let mut v_item_95 = crate::rt::Lv::undef();
    let mut v_item_96 = crate::rt::Lv::undef();
    let mut v_item_97 = crate::rt::Lv::undef();
    let mut v_item_98 = crate::rt::Lv::undef();
    let mut v_item_99 = crate::rt::Lv::undef();
    let mut v_item_100 = crate::rt::Lv::undef();
    let mut v_item_101 = crate::rt::Lv::undef();
    let mut v_item_102 = crate::rt::Lv::undef();
    let mut v_item_103 = crate::rt::Lv::undef();
    let mut v_item_104 = crate::rt::Lv::undef();
    let mut v_item_105 = crate::rt::Lv::undef();
    let mut v_item_106 = crate::rt::Lv::undef();
    let mut v_item_107 = crate::rt::Lv::undef();
    let mut v_item_108 = crate::rt::Lv::undef();
    let mut v_item_109 = crate::rt::Lv::undef();
    let mut v_item_110 = crate::rt::Lv::undef();
    let mut v_item_111 = crate::rt::Lv::undef();
    let mut v_item_112 = crate::rt::Lv::undef();
    let mut v_item_113 = crate::rt::Lv::undef();
    let mut v_item_114 = crate::rt::Lv::undef();
    let mut v_item_115 = crate::rt::Lv::undef();
    let mut v_item_116 = crate::rt::Lv::undef();
    let mut v_item_117 = crate::rt::Lv::undef();
    let mut v_item_118 = crate::rt::Lv::undef();
    let mut v_item_119 = crate::rt::Lv::undef();
    let mut v_item_120 = crate::rt::Lv::undef();
    let mut v_item_121 = crate::rt::Lv::undef();
    let mut v_item_122 = crate::rt::Lv::undef();
    let mut v_item_123 = crate::rt::Lv::undef();
    let mut v_item_124 = crate::rt::Lv::undef();
    let mut v_item_125 = crate::rt::Lv::undef();
    let mut v_item_126 = crate::rt::Lv::undef();
    let mut v_item_127 = crate::rt::Lv::undef();
    let mut v_item_128 = crate::rt::Lv::undef();
    let mut v_item_129 = crate::rt::Lv::undef();
    let mut v_item_130 = crate::rt::Lv::undef();
    let mut v_item_131 = crate::rt::Lv::undef();
    let mut v_item_132 = crate::rt::Lv::undef();
    let mut v_item_133 = crate::rt::Lv::undef();
    let mut v_item_134 = crate::rt::Lv::undef();
    let mut v_items_135 = crate::rt::Lv::undef();
    let mut v_items_136 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index___package_ds_material_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_ds_material_value"))?);
    } else {
        crate::rt::put_v(&mut *v_value_1, p_TableContext_TableContext_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_2, p_TableFooter_TableFooterErrors_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_3, p_TableFooter_TableFooter_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_4, p_TableRenderer_TableRendererBaseMemo_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_5, p_TableRenderer_TableRendererMemo_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_6, p_TableRenderer_TableRenderer_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_7, p_GenericListItem_GenericListItem_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_8, p_ds_material_src_Binding_Components_Components_bindingComponents_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_9, p_ds_material_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_10, p_ds_material_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_11, p_Accordions_AccordionStack_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_12, p_Accordions_AccordionsRenderer_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_13, p_FormGroup_FormGroup_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_14, p_GenericList_GenericListContentMemo_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_15, p_ds_material_src_Widgets_Select_SelectMulti_SelectMulti_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_16, p_SelectChips_SelectChips_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_17, p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItem_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_18, p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListBase_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_19, p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleList_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_20, p_TableAdvanced_TableAdvanced_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_21, p_WidgetChipsRead_WidgetChipsRead_value(&[], &[])?);
        crate::rt::put_v(&mut *v_port_22, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_88")], "")?);
        crate::rt::put_v(&mut *v_port_23, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_89")], "")?);
        crate::rt::put_v(&mut *v_port_24, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_90")], "")?);
        crate::rt::put_v(&mut *v_port_25, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_91")], "")?);
        crate::rt::put_v(&mut *v_port_26, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_92")], "")?);
        crate::rt::put_v(&mut *v_port_27, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_93")], "")?);
        crate::rt::put_v(&mut *v_port_28, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_94")], "")?);
        crate::rt::put_v(&mut *v_port_29, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_95")], "")?);
        crate::rt::put_v(&mut *v_port_30, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_96")], "")?);
        crate::rt::put_v(&mut *v_port_31, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_97")], "")?);
        crate::rt::put_v(&mut *v_port_32, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_98")], "")?);
        crate::rt::put_v(&mut *v_port_33, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_99")], "")?);
        crate::rt::put_v(&mut *v_port_34, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_100")], "")?);
        crate::rt::put_v(&mut *v_port_35, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_101")], "")?);
        crate::rt::put_v(&mut *v_port_36, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_102")], "")?);
        crate::rt::put_v(&mut *v_port_37, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_103")], "")?);
        crate::rt::put_v(&mut *v_port_38, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_104")], "")?);
        crate::rt::put_v(&mut *v_port_39, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_105")], "")?);
        crate::rt::put_v(&mut *v_port_40, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_106")], "")?);
        crate::rt::put_v(&mut *v_port_41, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_107")], "")?);
        crate::rt::put_v(&mut *v_port_42, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_108")], "")?);
        crate::rt::put_v(&mut *v_port_43, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_109")], "")?);
        crate::rt::put_v(&mut *v_port_44, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_110")], "")?);
        crate::rt::put_v(&mut *v_port_45, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_111")], "")?);
        crate::rt::put_v(&mut *v_port_46, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_112")], "")?);
        crate::rt::put_v(&mut *v_port_47, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_113")], "")?);
        crate::rt::put_v(&mut *v_port_48, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_114")], "")?);
        crate::rt::put_v(&mut *v_port_49, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_115")], "")?);
        crate::rt::put_v(&mut *v_port_50, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_116")], "")?);
        crate::rt::put_v(&mut *v_port_51, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_117")], "")?);
        crate::rt::put_v(&mut *v_port_52, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_118")], "")?);
        crate::rt::put_v(&mut *v_port_53, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_119")], "")?);
        crate::rt::put_v(&mut *v_port_54, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_120")], "")?);
        crate::rt::put_v(&mut *v_port_55, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_121")], "")?);
        crate::rt::put_v(&mut *v_port_56, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_122")], "")?);
        crate::rt::put_v(&mut *v_port_57, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_123")], "")?);
        crate::rt::put_v(&mut *v_port_58, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_124")], "")?);
        crate::rt::put_v(&mut *v_port_59, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_125")], "")?);
        crate::rt::put_v(&mut *v_port_60, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_126")], "")?);
        crate::rt::put_v(&mut *v_port_61, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_127")], "")?);
        crate::rt::put_v(&mut *v_port_62, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_128")], "")?);
        crate::rt::put_v(&mut *v_port_63, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_129")], "")?);
        crate::rt::put_v(&mut *v_port_64, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_130")], "")?);
        crate::rt::put_v(&mut *v_port_65, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_131")], "")?);
        crate::rt::put_v(&mut *v_port_66, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_132")], "")?);
        crate::rt::put_v(&mut *v_port_67, adapters::port("js.globalNamed", &[crate::lit!("__ds_material_133")], "")?);
        crate::rt::put_v(&mut *v_item_68, declared_value(proc_value(p_TableContext_withTable, vec![], "withTable"), p_TableContext_withTable as ProcFn));
        crate::rt::put_v(&mut *v_item_69, declared_value(proc_value(p_TableContext_useTable, vec![], "useTable"), p_TableContext_useTable as ProcFn));
        crate::rt::put_v(&mut *v_item_70, declared_value(proc_value(p_TableFooter_TableFooterErrorsBase, vec![], "TableFooterErrorsBase"), p_TableFooter_TableFooterErrorsBase as ProcFn));
        crate::rt::put_v(&mut *v_item_71, declared_value(proc_value(p_TableFooter_TableFooterBase, vec![], "TableFooterBase"), p_TableFooter_TableFooterBase as ProcFn));
        crate::rt::put_v(&mut *v_item_72, declared_value(proc_value(p_TableHeader_TableHeader, vec![], "TableHeader"), p_TableHeader_TableHeader as ProcFn));
        crate::rt::put_v(&mut *v_item_73, declared_value(proc_value(p_TablePaginationActions_TablePaginationActions, vec![], "TablePaginationActions"), p_TablePaginationActions_TablePaginationActions as ProcFn));
        crate::rt::put_v(&mut *v_item_74, declared_value(proc_value(p_TableRenderer_TableRendererBase, vec![], "TableRendererBase"), p_TableRenderer_TableRendererBase as ProcFn));
        crate::rt::put_v(&mut *v_item_75, declared_value(proc_value(p_TableRenderer_TableRendererExtractor, vec![], "TableRendererExtractor"), p_TableRenderer_TableRendererExtractor as ProcFn));
        crate::rt::put_v(&mut *v_item_76, declared_value(proc_value(p_TableRowActionDelete_TableRowActionDelete, vec![], "TableRowActionDelete"), p_TableRowActionDelete_TableRowActionDelete as ProcFn));
        crate::rt::put_v(&mut *v_item_77, declared_value(proc_value(p_TableRowRenderer_TableRowRenderer, vec![], "TableRowRenderer"), p_TableRowRenderer_TableRowRenderer as ProcFn));
        crate::rt::put_v(&mut *v_item_78, declared_value(proc_value(p_GenericListContent_GenericListContent, vec![], "GenericListContent"), p_GenericListContent_GenericListContent as ProcFn));
        crate::rt::put_v(&mut *v_item_79, declared_value(proc_value(p_GenericListFooter_GenericListFooter, vec![], "GenericListFooter"), p_GenericListFooter_GenericListFooter as ProcFn));
        crate::rt::put_v(&mut *v_item_80, declared_value(proc_value(p_GenericListItem_GenericListItemBase, vec![], "GenericListItemBase"), p_GenericListItem_GenericListItemBase as ProcFn));
        crate::rt::put_v(&mut *v_item_81, declared_value(proc_value(p_GenericListItemMore_GenericListItemMore, vec![], "GenericListItemMore"), p_GenericListItemMore_GenericListItemMore as ProcFn));
        crate::rt::put_v(&mut *v_item_82, declared_value(proc_value(p_GenericListItemPos_GenericListItemPos, vec![], "GenericListItemPos"), p_GenericListItemPos_GenericListItemPos as ProcFn));
        crate::rt::put_v(&mut *v_item_83, declared_value(proc_value(p_InfoRenderer_InfoRenderer, vec![], "InfoRenderer"), p_InfoRenderer_InfoRenderer as ProcFn));
        crate::rt::put_v(&mut *v_item_84, declared_value(proc_value(p_ListButton_ListButton, vec![], "ListButton"), p_ListButton_ListButton as ProcFn));
        crate::rt::put_v(&mut *v_item_85, declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText, vec![], "LocaleHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText as ProcFn));
        crate::rt::put_v(&mut *v_item_86, declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn));
        crate::rt::put_v(&mut *v_item_87, declared_value(proc_value(p_TitleBoxRead_TitleBoxRead, vec![], "TitleBoxRead"), p_TitleBoxRead_TitleBoxRead as ProcFn));
        crate::rt::put_v(&mut *v_item_88, declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn));
        crate::rt::put_v(&mut *v_item_89, declared_value(proc_value(p_ErrorFallback_ErrorFallback, vec![], "ErrorFallback"), p_ErrorFallback_ErrorFallback as ProcFn));
        crate::rt::put_v(&mut *v_item_90, declared_value(proc_value(p_ds_material_src_Grid_Grid_SchemaGridItemLegacy, vec![], "SchemaGridItemLegacy"), p_ds_material_src_Grid_Grid_SchemaGridItemLegacy as ProcFn));
        crate::rt::put_v(&mut *v_item_91, declared_value(proc_value(p_ds_material_src_Grid_Grid_SchemaGridHandler, vec![], "SchemaGridHandler"), p_ds_material_src_Grid_Grid_SchemaGridHandler as ProcFn));
        crate::rt::put_v(&mut *v_item_92, declared_value(proc_value(p_ds_material_src_GridContainer_GridContainer_GridContainer, vec![], "GridContainer"), p_ds_material_src_GridContainer_GridContainer_GridContainer as ProcFn));
        crate::rt::put_v(&mut *v_item_93, declared_value(proc_value(p_convertStringToNumber_convertStringToNumber, vec![], "convertStringToNumber"), p_convertStringToNumber_convertStringToNumber as ProcFn));
        crate::rt::put_v(&mut *v_item_94, declared_value(proc_value(p_forbidInvalidNumber_forbidInvalidNumber, vec![], "forbidInvalidNumber"), p_forbidInvalidNumber_forbidInvalidNumber as ProcFn));
        crate::rt::put_v(&mut *v_item_95, declared_value(proc_value(p_useOptionsFromSchema_getOptionsFromSchema, vec![], "getOptionsFromSchema"), p_useOptionsFromSchema_getOptionsFromSchema as ProcFn));
        crate::rt::put_v(&mut *v_item_96, declared_value(proc_value(p_useOptionsFromSchema_useOptionsFromSchema, vec![], "useOptionsFromSchema"), p_useOptionsFromSchema_useOptionsFromSchema as ProcFn));
        crate::rt::put_v(&mut *v_item_97, declared_value(proc_value(p_Accordions_AccordionsRendererBase, vec![], "AccordionsRendererBase"), p_Accordions_AccordionsRendererBase as ProcFn));
        crate::rt::put_v(&mut *v_item_98, declared_value(proc_value(p_Card_CardRenderer, vec![], "CardRenderer"), p_Card_CardRenderer as ProcFn));
        crate::rt::put_v(&mut *v_item_99, declared_value(proc_value(p_FormGroup_FormGroupBase, vec![], "FormGroupBase"), p_FormGroup_FormGroupBase as ProcFn));
        crate::rt::put_v(&mut *v_item_100, declared_value(proc_value(p_GenericList_GenericList, vec![], "GenericList"), p_GenericList_GenericList as ProcFn));
        crate::rt::put_v(&mut *v_item_101, declared_value(proc_value(p_LabelBox_LabelBox, vec![], "LabelBox"), p_LabelBox_LabelBox as ProcFn));
        crate::rt::put_v(&mut *v_item_102, declared_value(proc_value(p_NumberSlider_NumberSlider, vec![], "NumberSlider"), p_NumberSlider_NumberSlider as ProcFn));
        crate::rt::put_v(&mut *v_item_103, declared_value(proc_value(p_ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer, vec![], "BoolRenderer"), p_ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer as ProcFn));
        crate::rt::put_v(&mut *v_item_104, declared_value(proc_value(p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck, vec![], "OptionsCheck"), p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck as ProcFn));
        crate::rt::put_v(&mut *v_item_105, declared_value(proc_value(p_ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio, vec![], "OptionsRadio"), p_ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio as ProcFn));
        crate::rt::put_v(&mut *v_item_106, declared_value(proc_value(p_ds_material_src_Widgets_Select_Select_Select, vec![], "Select"), p_ds_material_src_Widgets_Select_Select_Select as ProcFn));
        crate::rt::put_v(&mut *v_item_107, declared_value(proc_value(p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase, vec![], "SelectMultiBase"), p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase as ProcFn));
        crate::rt::put_v(&mut *v_item_108, declared_value(proc_value(p_SelectChips_SelectChipsBase, vec![], "SelectChipsBase"), p_SelectChips_SelectChipsBase as ProcFn));
        crate::rt::put_v(&mut *v_item_109, declared_value(proc_value(p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItemBase, vec![], "SimpleListItemBase"), p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItemBase as ProcFn));
        crate::rt::put_v(&mut *v_item_110, declared_value(proc_value(p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListInner, vec![], "SimpleListInner"), p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListInner as ProcFn));
        crate::rt::put_v(&mut *v_item_111, declared_value(proc_value(p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListWrapper, vec![], "SimpleListWrapper"), p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListWrapper as ProcFn));
        crate::rt::put_v(&mut *v_item_112, declared_value(proc_value(p_Table_Table, vec![], "Table"), p_Table_Table as ProcFn));
        crate::rt::put_v(&mut *v_item_113, declared_value(proc_value(p_TableAdvanced_TableAdvancedBase, vec![], "TableAdvancedBase"), p_TableAdvanced_TableAdvancedBase as ProcFn));
        crate::rt::put_v(&mut *v_item_114, declared_value(proc_value(p_ds_material_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), p_ds_material_src_Widgets_TextField_TextField_StringRenderer as ProcFn));
        crate::rt::put_v(&mut *v_item_115, declared_value(proc_value(p_ds_material_src_Widgets_TextField_TextField_TextRenderer, vec![], "TextRenderer"), p_ds_material_src_Widgets_TextField_TextField_TextRenderer as ProcFn));
        crate::rt::put_v(&mut *v_item_116, declared_value(proc_value(p_ds_material_src_Widgets_TextField_TextField_NumberRenderer, vec![], "NumberRenderer"), p_ds_material_src_Widgets_TextField_TextField_NumberRenderer as ProcFn));
        crate::rt::put_v(&mut *v_item_117, declared_value(proc_value(p_TextFieldCell_StringRendererCell, vec![], "StringRendererCell"), p_TextFieldCell_StringRendererCell as ProcFn));
        crate::rt::put_v(&mut *v_item_118, declared_value(proc_value(p_TextFieldCell_TextRendererCell, vec![], "TextRendererCell"), p_TextFieldCell_TextRendererCell as ProcFn));
        crate::rt::put_v(&mut *v_item_119, declared_value(proc_value(p_TextFieldCell_NumberRendererCell, vec![], "NumberRendererCell"), p_TextFieldCell_NumberRendererCell as ProcFn));
        crate::rt::put_v(&mut *v_item_120, declared_value(proc_value(p_TextFieldDebounced_StringRendererDebounced, vec![], "StringRendererDebounced"), p_TextFieldDebounced_StringRendererDebounced as ProcFn));
        crate::rt::put_v(&mut *v_item_121, declared_value(proc_value(p_TextFieldDebounced_TextRendererDebounced, vec![], "TextRendererDebounced"), p_TextFieldDebounced_TextRendererDebounced as ProcFn));
        crate::rt::put_v(&mut *v_item_122, declared_value(proc_value(p_TextFieldDebounced_NumberRendererDebounced, vec![], "NumberRendererDebounced"), p_TextFieldDebounced_NumberRendererDebounced as ProcFn));
        crate::rt::put_v(&mut *v_item_123, declared_value(proc_value(p_TextFieldIcon_StringIconRenderer, vec![], "StringIconRenderer"), p_TextFieldIcon_StringIconRenderer as ProcFn));
        crate::rt::put_v(&mut *v_item_124, declared_value(proc_value(p_TextFieldIcon_TextIconRenderer, vec![], "TextIconRenderer"), p_TextFieldIcon_TextIconRenderer as ProcFn));
        crate::rt::put_v(&mut *v_item_125, declared_value(proc_value(p_TextFieldIcon_NumberIconRenderer, vec![], "NumberIconRenderer"), p_TextFieldIcon_NumberIconRenderer as ProcFn));
        crate::rt::put_v(&mut *v_item_126, declared_value(proc_value(p_WidgetBooleanRead_WidgetBooleanRead, vec![], "WidgetBooleanRead"), p_WidgetBooleanRead_WidgetBooleanRead as ProcFn));
        crate::rt::put_v(&mut *v_item_127, declared_value(proc_value(p_WidgetChipsRead_WidgetChipsReadBase, vec![], "WidgetChipsReadBase"), p_WidgetChipsRead_WidgetChipsReadBase as ProcFn));
        crate::rt::put_v(&mut *v_item_128, declared_value(proc_value(p_WidgetOptionsRead_WidgetOptionsRead, vec![], "WidgetOptionsRead"), p_WidgetOptionsRead_WidgetOptionsRead as ProcFn));
        crate::rt::put_v(&mut *v_item_129, declared_value(proc_value(p_WidgetTextFieldRead_StringRendererRead, vec![], "StringRendererRead"), p_WidgetTextFieldRead_StringRendererRead as ProcFn));
        crate::rt::put_v(&mut *v_item_130, declared_value(proc_value(p_WidgetTextFieldRead_TextRendererRead, vec![], "TextRendererRead"), p_WidgetTextFieldRead_TextRendererRead as ProcFn));
        crate::rt::put_v(&mut *v_item_131, declared_value(proc_value(p_WidgetTextFieldRead_NumberRendererRead, vec![], "NumberRendererRead"), p_WidgetTextFieldRead_NumberRendererRead as ProcFn));
        crate::rt::put_v(&mut *v_item_132, declared_value(proc_value(p_GridItemPlugin_SchemaGridItem, vec![], "SchemaGridItem"), p_GridItemPlugin_SchemaGridItem as ProcFn));
        crate::rt::put_v(&mut *v_item_133, declared_value(proc_value(p_GridItemPlugin_GridItemPlugin, vec![], "GridItemPlugin"), p_GridItemPlugin_GridItemPlugin as ProcFn));
        crate::rt::put_v(&mut *v_item_134, declared_value(proc_value(p_GroupRenderer_GroupRenderer, vec![], "GroupRenderer"), p_GroupRenderer_GroupRenderer as ProcFn));
        crate::rt::put_v(&mut *v_items_135, arr(vec![v_value_1.clone(), v_item_68.clone(), v_item_69.clone(), v_item_70.clone(), v_value_2.clone(), v_item_71.clone(), v_value_3.clone(), v_item_72.clone(), v_item_73.clone(), v_item_74.clone(), v_value_4.clone(), v_item_75.clone(), v_value_5.clone(), v_value_6.clone(), v_item_76.clone(), v_item_77.clone(), v_item_78.clone(), v_item_79.clone(), v_item_80.clone(), v_value_7.clone(), v_item_81.clone(), v_item_82.clone(), v_value_8.clone(), v_value_9.clone(), v_value_10.clone(), v_item_83.clone(), v_item_84.clone(), v_item_85.clone(), v_item_86.clone(), v_item_87.clone(), v_item_88.clone(), v_item_89.clone(), v_item_90.clone(), v_item_91.clone(), v_item_92.clone(), v_item_93.clone(), v_item_94.clone(), v_item_95.clone(), v_item_96.clone(), v_value_11.clone(), v_item_97.clone(), v_value_12.clone(), v_item_98.clone(), v_item_99.clone(), v_value_13.clone(), v_value_14.clone(), v_item_100.clone(), v_item_101.clone(), v_item_102.clone(), v_item_103.clone(), v_item_104.clone(), v_item_105.clone(), v_item_106.clone(), v_item_107.clone(), v_value_15.clone(), v_item_108.clone(), v_value_16.clone(), v_item_109.clone(), v_value_17.clone(), v_item_110.clone(), v_value_18.clone(), v_item_111.clone(), v_value_19.clone(), v_item_112.clone(), v_item_113.clone(), v_value_20.clone(), v_item_114.clone(), v_item_115.clone(), v_item_116.clone(), v_item_117.clone(), v_item_118.clone(), v_item_119.clone(), v_item_120.clone(), v_item_121.clone(), v_item_122.clone(), v_item_123.clone(), v_item_124.clone(), v_item_125.clone(), v_item_126.clone(), v_item_127.clone(), v_value_21.clone(), v_item_128.clone(), v_item_129.clone(), v_item_130.clone(), v_item_131.clone(), v_item_132.clone(), v_item_133.clone(), v_item_134.clone(), v_port_22.clone(), v_port_23.clone(), v_port_24.clone(), v_port_25.clone(), v_port_26.clone(), v_port_27.clone(), v_port_28.clone(), v_port_29.clone(), v_port_30.clone(), v_port_31.clone(), v_port_32.clone(), v_port_33.clone(), v_port_34.clone(), v_port_35.clone(), v_port_36.clone(), v_port_37.clone(), v_port_38.clone(), v_port_39.clone(), v_port_40.clone(), v_port_41.clone(), v_port_42.clone(), v_port_43.clone(), v_port_44.clone(), v_port_45.clone(), v_port_46.clone(), v_port_47.clone(), v_port_48.clone(), v_port_49.clone(), v_port_50.clone(), v_port_51.clone(), v_port_52.clone(), v_port_53.clone(), v_port_54.clone(), v_port_55.clone(), v_port_56.clone(), v_port_57.clone(), v_port_58.clone(), v_port_59.clone(), v_port_60.clone(), v_port_61.clone()]));
        crate::rt::put_v(&mut *v_items_136, arr(vec![v_port_62.clone(), v_port_63.clone(), v_port_64.clone(), v_port_65.clone(), v_port_66.clone(), v_port_67.clone()]));
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index___package_ds_material_value"), concatenate(&[v_items_135.clone(), v_items_136.clone()])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_ds_material_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_pro (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:266#__package_pro (made once)
pub fn p_ao_screen_host_src_index___package_pro_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_ao_screen_host_src_index___package_pro_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_ao_screen_host_src_index___package_pro_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index___package_pro_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_pro_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index___package_pro_value"), arr(vec![class_value_of(&crate::lit!("UIStorePro_UIStorePro")), declared_value(proc_value(p_UIStorePro_makeStorePro, vec![], "makeStorePro"), p_UIStorePro_makeStorePro as ProcFn), declared_value(proc_value(p_UIStorePro_toHistory, vec![], "toHistory"), p_UIStorePro_toHistory as ProcFn), declared_value(proc_value(p_UIStorePro_useStorePro, vec![], "useStorePro"), p_UIStorePro_useStorePro as ProcFn)])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_pro_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_kit_dnd (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:277#__package_kit_dnd (made once)
pub fn p_ao_screen_host_src_index___package_kit_dnd_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = crate::rt::Lv::undef();
    let mut v_value_2 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index___package_kit_dnd_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_kit_dnd_value"))?);
    } else {
        crate::rt::put_v(&mut *v_value_1, p_KitDnd_DndIntents_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_2, p_KitDndProvider_KitDndProviderContext_value(&[], &[])?);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index___package_kit_dnd_value"), arr(vec![declared_value(proc_value(p_calcIntentPos_calcIntentPos, vec![], "calcIntentPos"), p_calcIntentPos_calcIntentPos as ProcFn), declared_value(proc_value(p_calcIntentDataKeys_calcIntentDataKeys, vec![], "calcIntentDataKeys"), p_calcIntentDataKeys_calcIntentDataKeys as ProcFn), declared_value(proc_value(p_genId_genId, vec![], "genId"), p_genId_genId as ProcFn), v_value_1.clone(), v_value_2.clone(), declared_value(proc_value(p_KitDndProvider_useKitDnd, vec![], "useKitDnd"), p_KitDndProvider_useKitDnd as ProcFn), declared_value(proc_value(p_KitDndProvider_KitDndProvider, vec![], "KitDndProvider"), p_KitDndProvider_KitDndProvider as ProcFn), declared_value(proc_value(p_useDraggable_useDraggable, vec![], "useDraggable"), p_useDraggable_useDraggable as ProcFn), declared_value(proc_value(p_useOnIntent_useOnIntent, vec![], "useOnIntent"), p_useOnIntent_useOnIntent as ProcFn), declared_value(proc_value(p_addNestKey_addNestKey, vec![], "addNestKey"), p_addNestKey_addNestKey as ProcFn), declared_value(proc_value(p_checkIsOtherTarget_checkIsOtherTarget, vec![], "checkIsOtherTarget"), p_checkIsOtherTarget_checkIsOtherTarget as ProcFn), declared_value(proc_value(p_moveDraggedValue_moveDraggedValue, vec![], "moveDraggedValue"), p_moveDraggedValue_moveDraggedValue as ProcFn)])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_kit_dnd_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_material_pickers (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:281#__package_material_pickers (made once)
pub fn p_ao_screen_host_src_index___package_material_pickers_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_ao_screen_host_src_index___package_material_pickers_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_ao_screen_host_src_index___package_material_pickers_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index___package_material_pickers_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_material_pickers_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index___package_material_pickers_value"), arr(vec![declared_value(proc_value(p_WidgetDatePicker_WidgetDatePicker, vec![], "WidgetDatePicker"), p_WidgetDatePicker_WidgetDatePicker as ProcFn), declared_value(proc_value(p_WidgetDateTimePicker_WidgetDateTimePicker, vec![], "WidgetDateTimePicker"), p_WidgetDateTimePicker_WidgetDateTimePicker as ProcFn), declared_value(proc_value(p_WidgetTimePicker_WidgetTimePicker, vec![], "WidgetTimePicker"), p_WidgetTimePicker_WidgetTimePicker as ProcFn)])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_material_pickers_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_material_dnd (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:295#__package_material_dnd (made once)
pub fn p_ao_screen_host_src_index___package_material_dnd_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = crate::rt::Lv::undef();
    let mut v_value_2 = crate::rt::Lv::undef();
    let mut v_value_3 = crate::rt::Lv::undef();
    let mut v_value_4 = crate::rt::Lv::undef();
    let mut v_value_5 = crate::rt::Lv::undef();
    let mut v_value_6 = crate::rt::Lv::undef();
    let mut v_value_7 = crate::rt::Lv::undef();
    let mut v_value_8 = crate::rt::Lv::undef();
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
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index___package_material_dnd_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_material_dnd_value"))?);
    } else {
        crate::rt::put_v(&mut *v_value_1, p_DndBlocksRenderer_DndBlocksRenderer_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_2, p_DndListRenderer_DndListRenderer_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_3, p_DragDropBlockProvider_DragDropBlockContext_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_4, p_DragDropArea_DragDropArea_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_5, p_DropArea_DropArea_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_6, p_SortableList_SortableList_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_7, p_AreaRenderer_AreaRenderer_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_8, p_SortableListItem_SortableListItem_value(&[], &[])?);
        crate::rt::put_v(&mut *v_item_9, declared_value(proc_value(p_DndBlocksRenderer_DndBlocksRendererBase, vec![], "DndBlocksRendererBase"), p_DndBlocksRenderer_DndBlocksRendererBase as ProcFn));
        crate::rt::put_v(&mut *v_item_10, declared_value(proc_value(p_matchBlock_matchBlock, vec![], "matchBlock"), p_matchBlock_matchBlock as ProcFn));
        crate::rt::put_v(&mut *v_item_11, declared_value(proc_value(p_DndListRenderer_DndListRendererBase, vec![], "DndListRendererBase"), p_DndListRenderer_DndListRendererBase as ProcFn));
        crate::rt::put_v(&mut *v_item_12, declared_value(proc_value(p_DragDropBlockProvider_useBlocks, vec![], "useBlocks"), p_DragDropBlockProvider_useBlocks as ProcFn));
        crate::rt::put_v(&mut *v_item_13, declared_value(proc_value(p_DragDropBlockProvider_DragDropBlockProvider, vec![], "DragDropBlockProvider"), p_DragDropBlockProvider_DragDropBlockProvider as ProcFn));
        crate::rt::put_v(&mut *v_item_14, declared_value(proc_value(p_DragDropBlockSelector_DragDropBlockSelector, vec![], "DragDropBlockSelector"), p_DragDropBlockSelector_DragDropBlockSelector as ProcFn));
        crate::rt::put_v(&mut *v_item_15, declared_value(proc_value(p_handleMouseMoveInDraggable_handleMouseMoveInDraggable, vec![], "handleMouseMoveInDraggable"), p_handleMouseMoveInDraggable_handleMouseMoveInDraggable as ProcFn));
        crate::rt::put_v(&mut *v_item_16, declared_value(proc_value(p_injectBlock_injectBlock, vec![], "injectBlock"), p_injectBlock_injectBlock as ProcFn));
        crate::rt::put_v(&mut *v_item_17, declared_value(proc_value(p_useOnDirectedMove_useOnDirectedMove, vec![], "useOnDirectedMove"), p_useOnDirectedMove_useOnDirectedMove as ProcFn));
        crate::rt::put_v(&mut *v_item_18, declared_value(proc_value(p_DragDropArea_DragDropAreaBase, vec![], "DragDropAreaBase"), p_DragDropArea_DragDropAreaBase as ProcFn));
        crate::rt::put_v(&mut *v_item_19, declared_value(proc_value(p_DropArea_DropAreaBase, vec![], "DropAreaBase"), p_DropArea_DropAreaBase as ProcFn));
        crate::rt::put_v(&mut *v_item_20, declared_value(proc_value(p_SortableList_SortableListBase, vec![], "SortableListBase"), p_SortableList_SortableListBase as ProcFn));
        crate::rt::put_v(&mut *v_item_21, declared_value(proc_value(p_AreaRenderer_AreaRendererBase, vec![], "AreaRendererBase"), p_AreaRenderer_AreaRendererBase as ProcFn));
        crate::rt::put_v(&mut *v_item_22, declared_value(proc_value(p_SortableListItem_SortableListItemBase, vec![], "SortableListItemBase"), p_SortableListItem_SortableListItemBase as ProcFn));
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index___package_material_dnd_value"), arr(vec![v_item_9.clone(), v_value_1.clone(), v_item_10.clone(), v_item_11.clone(), v_value_2.clone(), v_value_3.clone(), v_item_12.clone(), v_item_13.clone(), v_item_14.clone(), v_item_15.clone(), v_item_16.clone(), v_item_17.clone(), v_item_18.clone(), v_value_4.clone(), v_item_19.clone(), v_value_5.clone(), v_item_20.clone(), v_value_6.clone(), v_item_21.clone(), v_value_7.clone(), v_item_22.clone(), v_value_8.clone()])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_material_dnd_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_ds_bootstrap (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:312#__package_ds_bootstrap (made once)
pub fn p_ao_screen_host_src_index___package_ds_bootstrap_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = crate::rt::Lv::undef();
    let mut v_value_2 = crate::rt::Lv::undef();
    let mut v_value_3 = crate::rt::Lv::undef();
    let mut v_value_4 = crate::rt::Lv::undef();
    let mut v_value_5 = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_item_14 = crate::rt::Lv::undef();
    let mut v_item_15 = crate::rt::Lv::undef();
    let mut v_item_16 = crate::rt::Lv::undef();
    let mut v_item_17 = crate::rt::Lv::undef();
    let mut v_item_18 = crate::rt::Lv::undef();
    let mut v_item_19 = crate::rt::Lv::undef();
    let mut v_item_20 = crate::rt::Lv::undef();
    let mut v_item_21 = crate::rt::Lv::undef();
    let mut v_item_22 = crate::rt::Lv::undef();
    let mut v_item_23 = crate::rt::Lv::undef();
    let mut v_item_24 = crate::rt::Lv::undef();
    let mut v_item_25 = crate::rt::Lv::undef();
    let mut v_item_26 = crate::rt::Lv::undef();
    let mut v_item_27 = crate::rt::Lv::undef();
    let mut v_item_28 = crate::rt::Lv::undef();
    let mut v_item_29 = crate::rt::Lv::undef();
    let mut v_item_30 = crate::rt::Lv::undef();
    let mut v_item_31 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index___package_ds_bootstrap_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_ds_bootstrap_value"))?);
    } else {
        crate::rt::put_v(&mut *v_value_1, p_ds_bootstrap_src_Binding_Components_Components_bindingComponents_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_2, p_ds_bootstrap_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_3, p_ds_bootstrap_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_4, p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_5, p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value(&[], &[])?);
        crate::rt::put_v(&mut *v_port_6, adapters::port("js.globalNamed", &[crate::lit!("__ds_bootstrap_23")], "")?);
        crate::rt::put_v(&mut *v_port_7, adapters::port("js.globalNamed", &[crate::lit!("__ds_bootstrap_24")], "")?);
        crate::rt::put_v(&mut *v_port_8, adapters::port("js.globalNamed", &[crate::lit!("__ds_bootstrap_25")], "")?);
        crate::rt::put_v(&mut *v_port_9, adapters::port("js.globalNamed", &[crate::lit!("__ds_bootstrap_26")], "")?);
        crate::rt::put_v(&mut *v_port_10, adapters::port("js.globalNamed", &[crate::lit!("__ds_bootstrap_27")], "")?);
        crate::rt::put_v(&mut *v_port_11, adapters::port("js.globalNamed", &[crate::lit!("__ds_bootstrap_28")], "")?);
        crate::rt::put_v(&mut *v_port_12, adapters::port("js.globalNamed", &[crate::lit!("__ds_bootstrap_29")], "")?);
        crate::rt::put_v(&mut *v_port_13, adapters::port("js.globalNamed", &[crate::lit!("__ds_bootstrap_30")], "")?);
        crate::rt::put_v(&mut *v_item_14, declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText, vec![], "LocaleHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText as ProcFn));
        crate::rt::put_v(&mut *v_item_15, declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn));
        crate::rt::put_v(&mut *v_item_16, declared_value(proc_value(p_Icons_IconPlus, vec![], "IconPlus"), p_Icons_IconPlus as ProcFn));
        crate::rt::put_v(&mut *v_item_17, declared_value(proc_value(p_Icons_IconMinus, vec![], "IconMinus"), p_Icons_IconMinus as ProcFn));
        crate::rt::put_v(&mut *v_item_18, declared_value(proc_value(p_Required_Required, vec![], "Required"), p_Required_Required as ProcFn));
        crate::rt::put_v(&mut *v_item_19, declared_value(proc_value(p_ds_bootstrap_src_Grid_Grid_getGridClasses, vec![], "getGridClasses"), p_ds_bootstrap_src_Grid_Grid_getGridClasses as ProcFn));
        crate::rt::put_v(&mut *v_item_20, declared_value(proc_value(p_ds_bootstrap_src_Grid_Grid_SchemaGridHandler, vec![], "SchemaGridHandler"), p_ds_bootstrap_src_Grid_Grid_SchemaGridHandler as ProcFn));
        crate::rt::put_v(&mut *v_item_21, declared_value(proc_value(p_ds_bootstrap_src_Grid_Grid_SchemaGridItem, vec![], "SchemaGridItem"), p_ds_bootstrap_src_Grid_Grid_SchemaGridItem as ProcFn));
        crate::rt::put_v(&mut *v_item_22, declared_value(proc_value(p_ds_bootstrap_src_Grid_Grid_GroupRenderer, vec![], "GroupRenderer"), p_ds_bootstrap_src_Grid_Grid_GroupRenderer as ProcFn));
        crate::rt::put_v(&mut *v_item_23, declared_value(proc_value(p_ds_bootstrap_src_GridContainer_GridContainer_GridContainer, vec![], "GridContainer"), p_ds_bootstrap_src_GridContainer_GridContainer_GridContainer as ProcFn));
        crate::rt::put_v(&mut *v_item_24, declared_value(proc_value(p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer, vec![], "BoolRenderer"), p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer as ProcFn));
        crate::rt::put_v(&mut *v_item_25, declared_value(proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck, vec![], "OptionsCheck"), p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck as ProcFn));
        crate::rt::put_v(&mut *v_item_26, declared_value(proc_value(p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio, vec![], "OptionsRadio"), p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio as ProcFn));
        crate::rt::put_v(&mut *v_item_27, declared_value(proc_value(p_ds_bootstrap_src_Widgets_Select_Select_Select, vec![], "Select"), p_ds_bootstrap_src_Widgets_Select_Select_Select as ProcFn));
        crate::rt::put_v(&mut *v_item_28, declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_convertStringToNumber, vec![], "convertStringToNumber"), p_ds_bootstrap_src_Widgets_TextField_TextField_convertStringToNumber as ProcFn));
        crate::rt::put_v(&mut *v_item_29, declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer as ProcFn));
        crate::rt::put_v(&mut *v_item_30, declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer, vec![], "NumberRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer as ProcFn));
        crate::rt::put_v(&mut *v_item_31, declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer, vec![], "TextRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer as ProcFn));
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index___package_ds_bootstrap_value"), arr(vec![v_value_1.clone(), v_value_2.clone(), v_value_3.clone(), v_item_14.clone(), v_item_15.clone(), v_item_16.clone(), v_item_17.clone(), v_item_18.clone(), v_item_19.clone(), v_item_20.clone(), v_item_21.clone(), v_item_22.clone(), v_item_23.clone(), v_item_24.clone(), v_item_25.clone(), v_item_26.clone(), v_item_27.clone(), v_value_4.clone(), v_value_5.clone(), v_item_28.clone(), v_item_29.clone(), v_item_30.clone(), v_item_31.clone(), v_port_6.clone(), v_port_7.clone(), v_port_8.clone(), v_port_9.clone(), v_port_10.clone(), v_port_11.clone(), v_port_12.clone(), v_port_13.clone()])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_ds_bootstrap_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_src_index_Screen_lambda_1 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_src_index_Screen_lambda_1(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_src_index_Screen_lambda_1(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_screen = V::Undef;
    let v_screen: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_screen) };
    let mut v_opt_1 = crate::rt::Lv::undef();
    let mut v_opt_3 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_t_2 = crate::rt::Lv::of(member_lit(&v_screen, "data")?);
    if ((strict_eq(&*v_t_2, &V::Null)) || matches!(*v_t_2, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_1, member_lit(&v_screen, "schema")?);
        crate::rt::put_v(&mut *v_t_2, (if ((strict_eq(&*v_opt_1, &V::Null)) || matches!(*v_opt_1, V::Undef)) { V::Undef } else { member_lit(&*v_opt_1, "default")? }));
    }
    let mut v_data = crate::rt::Lv::of(v_t_2.clone());
    if (matches!(*v_data, V::Undef) || (strict_eq(&*v_data, &V::Null))) {
        crate::rt::put_v(&mut *v_opt_3, member_lit(&v_screen, "schema")?);
        crate::rt::put_v(&mut *v_t_8, (p_UIStore_createEmptyStore(&[], &[(if ((strict_eq(&*v_opt_3, &V::Null)) || matches!(*v_opt_3, V::Undef)) { V::Undef } else { member_lit(&*v_opt_3, "type")? })])?));
    } else {
        if ((kind_is(&*v_data, "list")) || (type_is(&*v_data, "object"))) {
            crate::rt::put_v(&mut *v_t_6, (p_createMap_createOrdered(&[], &[v_data.clone()])?));
        } else {
            crate::rt::put_v(&mut *v_t_6, v_data.clone());
        }
        crate::rt::put_v(&mut *v_t_8, (p_UIStore_createStore(&[], &[v_t_6.clone()])?));
    }
    return Ok(v_t_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_src_index_Screen_lambda_1 (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:114#ao_screen_host_src_index_Screen_lambda_1
pub fn p_ao_screen_host_src_index_Screen_lambda_1(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_screen = V::Undef;
    let v_screen: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_screen) };
    let mut v_opt_1 = crate::rt::Lv::undef();
    let mut v_opt_3 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_t_2 = crate::rt::Lv::of(member_lit(&v_screen, "data")?);
    if ((strict_eq(&*v_t_2, &V::Null)) || matches!(*v_t_2, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_1, member_lit(&v_screen, "schema")?);
        crate::rt::put_v(&mut *v_t_2, (if ((strict_eq(&*v_opt_1, &V::Null)) || matches!(*v_opt_1, V::Undef)) { V::Undef } else { member_lit(&*v_opt_1, "default")? }));
    }
    let mut v_data = crate::rt::Lv::of(v_t_2.clone());
    if (matches!(*v_data, V::Undef) || (strict_eq(&*v_data, &V::Null))) {
        crate::rt::put_v(&mut *v_opt_3, member_lit(&v_screen, "schema")?);
        crate::rt::put_v(&mut *v_t_8, (p_UIStore_createEmptyStore(&[], &[(if ((strict_eq(&*v_opt_3, &V::Null)) || matches!(*v_opt_3, V::Undef)) { V::Undef } else { member_lit(&*v_opt_3, "type")? })])?));
    } else {
        if ((kind_is(&*v_data, "list")) || (type_is(&*v_data, "object"))) {
            crate::rt::put_v(&mut *v_t_6, (p_createMap_createOrdered(&[], &[v_data.clone()])?));
        } else {
            crate::rt::put_v(&mut *v_t_6, v_data.clone());
        }
        crate::rt::put_v(&mut *v_t_8, (p_UIStore_createStore(&[], &[v_t_6.clone()])?));
    }
    return Ok(v_t_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_src_index_Screen_lambda_2 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_src_index_Screen_lambda_2(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_src_index_Screen_lambda_2(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_screen = V::Undef;
    let v_screen: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_screen) };
    return Ok((p_createMap_createOrderedMap(&[], &[member_lit(&v_screen, "schema")?])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_src_index_Screen_lambda_2 (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:119#ao_screen_host_src_index_Screen_lambda_2
pub fn p_ao_screen_host_src_index_Screen_lambda_2(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_screen = V::Undef;
    let v_screen: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_screen) };
    return Ok((p_createMap_createOrderedMap(&[], &[member_lit(&v_screen, "schema")?])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_src_index_Screen_lambda_3 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_src_index_Screen_lambda_3(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_src_index_Screen_lambda_3(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_actions: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setStore) };
    return Ok((call_text(&v_setStore, &[proc_value(p_ao_screen_host_src_index_Screen_lambda_3_lambda_5, vec![v_actions.clone()], "")], "setStore")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_src_index_Screen_lambda_3 (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:120#ao_screen_host_src_index_Screen_lambda_3
pub fn p_ao_screen_host_src_index_Screen_lambda_3(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_actions: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setStore) };
    return Ok((call_text(&v_setStore, &[proc_value(p_ao_screen_host_src_index_Screen_lambda_3_lambda_5, vec![v_actions.clone()], "")], "setStore")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_src_index_Screen_lambda_4 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_src_index_Screen_lambda_4(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_src_index_Screen_lambda_4(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_screen = V::Undef;
    let v_screen: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_screen) };
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_value_4 = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_opt_1 = crate::rt::Lv::of(member_lit(&v_screen, "validators")?);
    if (truthy(&(if ((strict_eq(&*v_opt_1, &V::Null)) || matches!(*v_opt_1, V::Undef)) { V::Undef } else { member_lit(&*v_opt_1, "length")? }))) {
        crate::rt::put_v(&mut *v_port_3, adapters::loop_port("items", &[(p_StandardValidators_standardValidators_value(&[], &[])?)], "standardValidators")?);
        crate::rt::put_v(&mut *v_value_4, p_RequiredValidatorLegacy_requiredValidatorLegacy_value(&[], &[])?);
        crate::rt::put_v(&mut *v_port_5, adapters::loop_port("items", &[member_lit(&v_screen, "validators")?], "screen.validators")?);
        crate::rt::put_v(&mut *v_t_8, member_lit(&(p_Validator_Validator(&[], &[concatenate(&[v_port_3.clone(), arr(vec![v_value_4.clone()]), v_port_5.clone()])])?), "validate")?);
    } else {
        crate::rt::put_v(&mut *v_t_8, (p_ao_screen_host_src_index_validate_value(&[], &[])?));
    }
    return Ok(v_t_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_src_index_Screen_lambda_4 (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:123#ao_screen_host_src_index_Screen_lambda_4
pub fn p_ao_screen_host_src_index_Screen_lambda_4(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_screen = V::Undef;
    let v_screen: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_screen) };
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_value_4 = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_opt_1 = crate::rt::Lv::of(member_lit(&v_screen, "validators")?);
    if (truthy(&(if ((strict_eq(&*v_opt_1, &V::Null)) || matches!(*v_opt_1, V::Undef)) { V::Undef } else { member_lit(&*v_opt_1, "length")? }))) {
        crate::rt::put_v(&mut *v_port_3, adapters::loop_port("items", &[(p_StandardValidators_standardValidators_value(&[], &[])?)], "standardValidators")?);
        crate::rt::put_v(&mut *v_value_4, p_RequiredValidatorLegacy_requiredValidatorLegacy_value(&[], &[])?);
        crate::rt::put_v(&mut *v_port_5, adapters::loop_port("items", &[member_lit(&v_screen, "validators")?], "screen.validators")?);
        crate::rt::put_v(&mut *v_t_8, member_lit(&(p_Validator_Validator(&[], &[concatenate(&[v_port_3.clone(), arr(vec![v_value_4.clone()]), v_port_5.clone()])])?), "validate")?);
    } else {
        crate::rt::put_v(&mut *v_t_8, (p_ao_screen_host_src_index_validate_value(&[], &[])?));
    }
    return Ok(v_t_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// bootstrapBinding (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:80#bootstrapBinding (made once)
pub fn p_ao_screen_host_src_index_bootstrapBinding_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = crate::rt::Lv::undef();
    let mut v_value_2 = crate::rt::Lv::undef();
    let mut v_value_3 = crate::rt::Lv::undef();
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_field_5 = crate::rt::Lv::undef();
    let mut v_value_6 = crate::rt::Lv::undef();
    let mut v_value_7 = crate::rt::Lv::undef();
    let mut v_value_8 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index_bootstrapBinding_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_bootstrapBinding_value"))?);
    } else {
        crate::rt::put_v(&mut *v_value_1, p_ds_bootstrap_src_Binding_Components_Components_bindingComponents_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_2, p_ValidatorPlugin_validatorPlugin_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_3, p_RequiredPlugin_requiredPlugin_value(&[], &[])?);
        crate::rt::put_v(&mut *v_r_4, p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder(&[], &[arr(vec![v_value_2.clone(), v_value_3.clone()])])?);
        crate::rt::put_v(&mut *v_field_5, arr(vec![declared_value(proc_value(p_DefaultHandler_DefaultHandler, vec![], "DefaultHandler"), p_DefaultHandler_DefaultHandler as ProcFn), v_r_4.clone(), declared_value(proc_value(p_ds_bootstrap_src_Grid_Grid_SchemaGridHandler, vec![], "SchemaGridHandler"), p_ds_bootstrap_src_Grid_Grid_SchemaGridHandler as ProcFn), declared_value(proc_value(p_ValidityReporter_ValidityReporter, vec![], "ValidityReporter"), p_ValidityReporter_ValidityReporter as ProcFn)]));
        crate::rt::put_v(&mut *v_value_6, p_ds_bootstrap_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_7, p_ds_bootstrap_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_8, p_ds_bootstrap_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value(&[], &[])?);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index_bootstrapBinding_value"), merge_then(&[v_value_1.clone()], vec![("widgetPlugins", v_field_5.clone()), ("widgets", merge_then(&[v_value_6.clone(), v_value_7.clone()], vec![("array", member_lit(&*v_value_8, "SimpleList")?)])?), ("matchWidget", declared_value(proc_value(p_matchWidget_matchWidget, vec![], "matchWidget"), p_matchWidget_matchWidget as ProcFn))])?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_bootstrapBinding_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// t (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:98#t (made once)
pub fn p_ao_screen_host_src_index_t_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index_t_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_t_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_2, p_makeTranslator_makeTranslator(&[], &[(p_ao_screen_host_src_index_dicEN_value(&[], &[])?), crate::lit!("en")])?);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index_t_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_t_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// binding (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:74#binding (made once)
pub fn p_ao_screen_host_src_index_binding_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = crate::rt::Lv::undef();
    let mut v_value_2 = crate::rt::Lv::undef();
    let mut v_value_3 = crate::rt::Lv::undef();
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_field_5 = crate::rt::Lv::undef();
    let mut v_value_6 = crate::rt::Lv::undef();
    let mut v_value_7 = crate::rt::Lv::undef();
    let mut v_value_8 = crate::rt::Lv::undef();
    let mut v_value_9 = crate::rt::Lv::undef();
    let mut v_value_10 = crate::rt::Lv::undef();
    let mut v_field_11 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index_binding_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_binding_value"))?);
    } else {
        crate::rt::put_v(&mut *v_value_1, p_ds_material_src_Binding_Components_Components_bindingComponents_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_2, p_ValidatorPlugin_validatorPlugin_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_3, p_RequiredPlugin_requiredPlugin_value(&[], &[])?);
        crate::rt::put_v(&mut *v_r_4, p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder(&[], &[arr(vec![v_value_2.clone(), v_value_3.clone()])])?);
        crate::rt::put_v(&mut *v_field_5, arr(vec![declared_value(proc_value(p_DefaultHandler_DefaultHandler, vec![], "DefaultHandler"), p_DefaultHandler_DefaultHandler as ProcFn), v_r_4.clone(), declared_value(proc_value(p_GridItemPlugin_GridItemPlugin, vec![], "GridItemPlugin"), p_GridItemPlugin_GridItemPlugin as ProcFn), declared_value(proc_value(p_ValidityReporter_ValidityReporter, vec![], "ValidityReporter"), p_ValidityReporter_ValidityReporter as ProcFn)]));
        crate::rt::put_v(&mut *v_value_6, p_ds_material_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_7, p_ds_material_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_8, p_ds_material_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_9, p_TableAdvanced_TableAdvanced_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_10, p_SortableList_SortableList_value(&[], &[])?);
        crate::rt::put_v(&mut *v_field_11, merge_then(&[v_value_6.clone(), v_value_7.clone()], vec![("array", member_lit(&*v_value_8, "GenericList")?), ("SelectChips", declared_value(proc_value(p_SelectChips_SelectChipsBase, vec![], "SelectChipsBase"), p_SelectChips_SelectChipsBase as ProcFn)), ("Table", declared_value(crate::rt::with_typed(proc_value(p_ao_screen_host_src_index_CustomTable, vec![], "CustomTable"), 2209869151, t_ao_screen_host_src_index_CustomTable as usize), p_ao_screen_host_src_index_CustomTable as ProcFn)), ("TableAdvanced", v_value_9.clone()), ("DatePicker", declared_value(crate::rt::with_typed(proc_value(p_ao_screen_host_src_index_DatePicker, vec![], "DatePicker"), 2209869151, t_ao_screen_host_src_index_DatePicker as usize), p_ao_screen_host_src_index_DatePicker as ProcFn)), ("DateTimePicker", declared_value(crate::rt::with_typed(proc_value(p_ao_screen_host_src_index_DateTimePicker, vec![], "DateTimePicker"), 2209869151, t_ao_screen_host_src_index_DateTimePicker as usize), p_ao_screen_host_src_index_DateTimePicker as ProcFn)), ("TimePicker", declared_value(crate::rt::with_typed(proc_value(p_ao_screen_host_src_index_TimePicker, vec![], "TimePicker"), 2209869151, t_ao_screen_host_src_index_TimePicker as usize), p_ao_screen_host_src_index_TimePicker as ProcFn)), ("SortableList", v_value_10.clone())])?);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index_binding_value"), merge_then(&[v_value_1.clone()], vec![("InfoRenderer", declared_value(proc_value(p_InfoRenderer_InfoRenderer, vec![], "InfoRenderer"), p_InfoRenderer_InfoRenderer as ProcFn)), ("widgetPlugins", v_field_5.clone()), ("widgets", v_field_11.clone()), ("matchWidget", declared_value(proc_value(p_matchWidget_matchWidget, vec![], "matchWidget"), p_matchWidget_matchWidget as ProcFn)), ("GroupRenderer", declared_value(proc_value(p_GroupRenderer_GroupRenderer, vec![], "GroupRenderer"), p_GroupRenderer_GroupRenderer as ProcFn))])?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_binding_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_src_index_DndScreen (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_src_index_DndScreen(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_src_index_DndScreen(bound, a_0)); }
    crate::rt::reuse_call_with(p_ao_screen_host_src_index_DndScreen_site(), bound, || [a_0.clone()], usize::MAX, "", || false, |_, _| t_ao_screen_host_src_index_DndScreen_run(bound, a_0))
}
fn t_ao_screen_host_src_index_DndScreen_run(bound: &[V], a_0: &V) -> R {
    let v_arg_0: &V = a_0;
    let mut t_r_4: Option<std::rc::Rc<R_useOnIntentuseOnIntent_OnIntent>> = None;
    let mut g_r_4 = crate::rt::Lv::undef();
    let mut t_r_7: Option<std::rc::Rc<R_useOnDirectedMoveuseOnDirectedMove_OnMove>> = None;
    let mut g_r_7 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("onChange"), &V::Null)?);
    let mut v_onChange = crate::rt::Lv::of((member_lit(&v_arg_0, "onChange")?));
    let mut v_children = crate::rt::Lv::of((member_lit(&v_arg_0, "children")?));
    { let x = p_useOnIntent_useOnIntent(&[], &[obj_lit(vec![("edgeSize", n(12.0_f64))])])?; match R_useOnIntentuseOnIntent_OnIntent::from_v(&x) { Some(r) => { t_r_4 = Some(r); } None => { t_r_4 = None; *g_r_4 = x; } } }
    let mut v_check_5 = crate::rt::Lv::of(destructure(&(match &t_r_4 { Some(r) => r.to_v(), None => g_r_4.clone() }), &crate::lit!("onIntent"), &V::Null)?);
    { let x = p_useOnDirectedMove_useOnDirectedMove(&[], &[(((match &t_r_4 { Some(r) => r.f_onIntent.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_4, "onIntent")? }))), v_onChange.clone(), V::Undef])?; match R_useOnDirectedMoveuseOnDirectedMove_OnMove::from_v(&x) { Some(r) => { t_r_7 = Some(r); } None => { t_r_7 = None; *g_r_7 = x; } } }
    let mut v_check_8 = crate::rt::Lv::of(destructure(&(match &t_r_7 { Some(r) => r.to_v(), None => g_r_7.clone() }), &crate::lit!("onMove"), &V::Null)?);
    let mut v_onMove = crate::rt::Lv::of(((match &t_r_7 { Some(r) => r.f_onMove.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_7, "onMove")? })));
    let mut v_port_10 = crate::rt::Lv::of(adapters::dnd_port("react-dnd.value.DndProvider", &[], "")?);
    let mut v_port_11 = crate::rt::Lv::of(adapters::dnd_port("react-dnd-multi-backend.value.MultiBackend", &[], "")?);
    let mut v_port_12 = crate::rt::Lv::of(adapters::dnd_port("rdndmb-html5-to-touch.value.HTML5toTouch", &[], "")?);
    let mut v_port_13 = crate::rt::Lv::of(adapters::element(v_port_10.clone(), &[("backend", v_port_11.clone()), ("options", v_port_12.clone())], &[v_children.clone()], "")?);
    return Ok((adapters::element(declared_value(proc_value(p_KitDndProvider_KitDndProvider, vec![], "KitDndProvider"), p_KitDndProvider_KitDndProvider as ProcFn), &[("onMove", v_onMove.clone())], &[v_port_13.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DndScreen (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:103#DndScreen
fn p_ao_screen_host_src_index_DndScreen_site() -> usize { static SITE: u8 = 0; &SITE as *const u8 as usize }
pub fn p_ao_screen_host_src_index_DndScreen(bound: &[V], args: &[V]) -> R {
    crate::rt::reuse_call(p_ao_screen_host_src_index_DndScreen_site(), bound, args, usize::MAX, "", p_ao_screen_host_src_index_DndScreen_run)
}
fn p_ao_screen_host_src_index_DndScreen_run(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ao_screen_host_src_index_DndScreen_run(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("onChange"), &V::Null)?);
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_r_4 = crate::rt::Lv::of(p_useOnIntent_useOnIntent(&[], &[obj_lit(vec![("edgeSize", n(12.0_f64))])])?);
    let mut v_check_5 = crate::rt::Lv::of(destructure(&*v_r_4, &crate::lit!("onIntent"), &V::Null)?);
    let mut v_r_7 = crate::rt::Lv::of(p_useOnDirectedMove_useOnDirectedMove(&[], &[((member_lit(&*v_r_4, "onIntent")?)), v_onChange.clone(), V::Undef])?);
    let mut v_check_8 = crate::rt::Lv::of(destructure(&*v_r_7, &crate::lit!("onMove"), &V::Null)?);
    let mut v_onMove = crate::rt::Lv::of((member_lit(&*v_r_7, "onMove")?));
    let mut v_port_10 = crate::rt::Lv::of(adapters::dnd_port("react-dnd.value.DndProvider", &[], "")?);
    let mut v_port_11 = crate::rt::Lv::of(adapters::dnd_port("react-dnd-multi-backend.value.MultiBackend", &[], "")?);
    let mut v_port_12 = crate::rt::Lv::of(adapters::dnd_port("rdndmb-html5-to-touch.value.HTML5toTouch", &[], "")?);
    let mut v_port_13 = crate::rt::Lv::of(adapters::element(v_port_10.clone(), &[("backend", v_port_11.clone()), ("options", v_port_12.clone())], &[v_children.clone()], "")?);
    return Ok((adapters::element(declared_value(proc_value(p_KitDndProvider_KitDndProvider, vec![], "KitDndProvider"), p_KitDndProvider_KitDndProvider as ProcFn), &[("onMove", v_onMove.clone())], &[v_port_13.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_src_index_Screen_lambda_3_lambda_5 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_src_index_Screen_lambda_3_lambda_5(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_src_index_Screen_lambda_3_lambda_5(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_prev: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_actions = V::Undef;
    let v_actions: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_actions) };
    return Ok((call_text(&(call_text(&(p_storeUpdater_storeUpdater_value(&[], &[])?), &[v_actions.clone()], "fn_1")?), &[v_prev.clone()], "called_2")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_src_index_Screen_lambda_3_lambda_5 (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:120#ao_screen_host_src_index_Screen_lambda_3_lambda_5
pub fn p_ao_screen_host_src_index_Screen_lambda_3_lambda_5(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_prev: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_actions = V::Undef;
    let v_actions: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_actions) };
    return Ok((call_text(&(call_text(&(p_storeUpdater_storeUpdater_value(&[], &[])?), &[v_actions.clone()], "fn_1")?), &[v_prev.clone()], "called_2")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validate (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:86#validate (made once)
pub fn p_ao_screen_host_src_index_validate_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_value_3 = crate::rt::Lv::undef();
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index_validate_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_validate_value"))?);
    } else {
        crate::rt::put_v(&mut *v_port_2, adapters::spread_src(&[(p_StandardValidators_standardValidators_value(&[], &[])?)], "standardValidators")?);
        crate::rt::put_v(&mut *v_value_3, p_RequiredValidatorLegacy_requiredValidatorLegacy_value(&[], &[])?);
        crate::rt::put_v(&mut *v_r_4, p_Validator_Validator(&[], &[concat_then(&[v_port_2.clone()], [v_value_3.clone()])])?);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index_validate_value"), member_lit(&*v_r_4, "validate")?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_validate_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// dicEN (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:89#dicEN (made once)
pub fn p_ao_screen_host_src_index_dicEN_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = crate::rt::Lv::undef();
    let mut v_value_2 = crate::rt::Lv::undef();
    let mut v_value_3 = crate::rt::Lv::undef();
    let mut v_value_4 = crate::rt::Lv::undef();
    let mut v_value_5 = crate::rt::Lv::undef();
    let mut v_value_6 = crate::rt::Lv::undef();
    let mut v_r_7 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index_dicEN_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_dicEN_value"))?);
    } else {
        crate::rt::put_v(&mut *v_value_1, p_en_errors_errors_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_2, p_en_labels_labels_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_3, p_en_richText_richText_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_4, p_en_dnd_dnd_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_5, p_en_formats_formats_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_6, p_en_pagination_pagination_value(&[], &[])?);
        crate::rt::put_v(&mut *v_r_7, p_createMap_createMap(&[], &[obj_lit(vec![("error", v_value_1.clone()), ("labels", merge_list(&[v_value_2.clone(), v_value_3.clone(), v_value_4.clone()])?), ("formats", merge_list(&[v_value_5.clone()])?), ("pagination", merge_list(&[v_value_6.clone()])?), ("icons", obj_lit(vec![("AccountBox", crate::rt::with_typed(proc_value(p_ao_screen_host_src_index_dicEN_value_lambda_226, vec![], "AccountBox"), 2876370679, t_ao_screen_host_src_index_dicEN_value_lambda_226 as usize))])), ("widget", obj_lit(vec![("stepper", obj_lit(vec![("step-1", obj_lit(vec![("email", obj_lit(vec![("title", crate::lit!("Email"))])), ("date", obj_lit(vec![("title", crate::lit!("Date"))]))]))]))])), ("titles", obj_lit(vec![("simple-number", crate::lit!("Simple Number"))]))])])?);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index_dicEN_value"), v_r_7.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_dicEN_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_src_index_CustomTable (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_src_index_CustomTable(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_src_index_CustomTable(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("binding"), &V::Null)?);
    let mut v_binding = crate::rt::Lv::of((member_lit(v_arg_0, "binding")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("binding")])], "")?));
    let mut v_cells = crate::rt::Lv::of((adapters::derived(&[crate::rt::with_typed(proc_value(p_ao_screen_host_src_index_CustomTable_lambda_227, vec![v_binding.clone()], ""), 2876370679, t_ao_screen_host_src_index_CustomTable_lambda_227 as usize), arr(vec![v_binding.clone()])]) /* state.derived */?));
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_Table_Table, vec![], "Table"), p_Table_Table as ProcFn), merge_then(&[v_props.clone()], vec![("binding", v_cells.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// CustomTable (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:64#CustomTable
pub fn p_ao_screen_host_src_index_CustomTable(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ao_screen_host_src_index_CustomTable(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("binding"), &V::Null)?);
    let mut v_binding = crate::rt::Lv::of((member_lit(v_arg_0, "binding")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("binding")])], "")?));
    let mut v_cells = crate::rt::Lv::of((adapters::derived(&[crate::rt::with_typed(proc_value(p_ao_screen_host_src_index_CustomTable_lambda_227, vec![v_binding.clone()], ""), 2876370679, t_ao_screen_host_src_index_CustomTable_lambda_227 as usize), arr(vec![v_binding.clone()])]) /* state.derived */?));
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_Table_Table, vec![], "Table"), p_Table_Table as ProcFn), merge_then(&[v_props.clone()], vec![("binding", v_cells.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_src_index_DatePicker (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_src_index_DatePicker(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_src_index_DatePicker(bound, a_0)); }
    let v_props: &V = a_0;
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/x-date-pickers/DesktopDatePicker.value.DesktopDatePicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetDatePicker_WidgetDatePicker, vec![], "WidgetDatePicker"), p_WidgetDatePicker_WidgetDatePicker as ProcFn), merge_then(&[(*v_props).clone()], vec![("Picker", v_port_1.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DatePicker (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:70#DatePicker
pub fn p_ao_screen_host_src_index_DatePicker(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ao_screen_host_src_index_DatePicker(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/x-date-pickers/DesktopDatePicker.value.DesktopDatePicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetDatePicker_WidgetDatePicker, vec![], "WidgetDatePicker"), p_WidgetDatePicker_WidgetDatePicker as ProcFn), merge_then(&[(*v_props).clone()], vec![("Picker", v_port_1.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_src_index_DateTimePicker (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_src_index_DateTimePicker(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_src_index_DateTimePicker(bound, a_0)); }
    let v_props: &V = a_0;
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/x-date-pickers/DesktopDateTimePicker.value.DesktopDateTimePicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetDateTimePicker_WidgetDateTimePicker, vec![], "WidgetDateTimePicker"), p_WidgetDateTimePicker_WidgetDateTimePicker as ProcFn), merge_then(&[(*v_props).clone()], vec![("Picker", v_port_1.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DateTimePicker (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:71#DateTimePicker
pub fn p_ao_screen_host_src_index_DateTimePicker(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ao_screen_host_src_index_DateTimePicker(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/x-date-pickers/DesktopDateTimePicker.value.DesktopDateTimePicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetDateTimePicker_WidgetDateTimePicker, vec![], "WidgetDateTimePicker"), p_WidgetDateTimePicker_WidgetDateTimePicker as ProcFn), merge_then(&[(*v_props).clone()], vec![("Picker", v_port_1.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_src_index_TimePicker (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_src_index_TimePicker(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_src_index_TimePicker(bound, a_0)); }
    let v_props: &V = a_0;
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/x-date-pickers/DesktopTimePicker.value.DesktopTimePicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetTimePicker_WidgetTimePicker, vec![], "WidgetTimePicker"), p_WidgetTimePicker_WidgetTimePicker as ProcFn), merge_then(&[(*v_props).clone()], vec![("Picker", v_port_1.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// TimePicker (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:72#TimePicker
pub fn p_ao_screen_host_src_index_TimePicker(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ao_screen_host_src_index_TimePicker(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/x-date-pickers/DesktopTimePicker.value.DesktopTimePicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetTimePicker_WidgetTimePicker, vec![], "WidgetTimePicker"), p_WidgetTimePicker_WidgetTimePicker as ProcFn), merge_then(&[(*v_props).clone()], vec![("Picker", v_port_1.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_src_index_dicEN_value_lambda_226 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_src_index_dicEN_value_lambda_226(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_src_index_dicEN_value_lambda_226(bound)); }
    return Ok((adapters::port("framework.element", &[(adapters::port("@mui/icons-material/AccountBox.value.AccountBox", &[], "")?), V::Null], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_src_index_dicEN_value_lambda_226 (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:94#ao_screen_host_src_index_dicEN_value_lambda_226
pub fn p_ao_screen_host_src_index_dicEN_value_lambda_226(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ao_screen_host_src_index_dicEN_value_lambda_226(bound);
        }
    }
    return Ok((adapters::port("framework.element", &[(adapters::port("@mui/icons-material/AccountBox.value.AccountBox", &[], "")?), V::Null], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_src_index_CustomTable_lambda_227 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_src_index_CustomTable_lambda_227(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_src_index_CustomTable_lambda_227(bound)); }
    crate::rt::reuse_call_with(p_ao_screen_host_src_index_CustomTable_lambda_227_site(), bound, || [], usize::MAX, "", || false, |_, _| t_ao_screen_host_src_index_CustomTable_lambda_227_run(bound))
}
fn t_ao_screen_host_src_index_CustomTable_lambda_227_run(bound: &[V]) -> R {
    let mut v_binding = if bound.is_empty() { V::Undef } else { bound_arg(bound, 0) };
    let mut t_field_1: Option<std::rc::Rc<R_aoscreen_StringNumberInteger>> = None;
    let mut g_field_1 = crate::rt::Lv::undef();
    { let x = merge_then(&[(if ((strict_eq(&v_binding, &V::Null)) || matches!(v_binding, V::Undef)) { V::Undef } else { member_lit(&v_binding, "widgets")? })], vec![("string", declared_value(proc_value(p_TextFieldCell_StringRendererCell, vec![], "StringRendererCell"), p_TextFieldCell_StringRendererCell as ProcFn)), ("number", declared_value(proc_value(p_TextFieldCell_NumberRendererCell, vec![], "NumberRendererCell"), p_TextFieldCell_NumberRendererCell as ProcFn)), ("integer", declared_value(proc_value(p_TextFieldCell_NumberRendererCell, vec![], "NumberRendererCell"), p_TextFieldCell_NumberRendererCell as ProcFn)), ("Text", declared_value(proc_value(p_TextFieldCell_TextRendererCell, vec![], "TextRendererCell"), p_TextFieldCell_TextRendererCell as ProcFn))])?; match R_aoscreen_StringNumberInteger::from_v(&x) { Some(r) => { t_field_1 = Some(r); } None => { t_field_1 = None; *g_field_1 = x; } } }
    return Ok(merge_then(&[v_binding.clone()], vec![("widgets", (match &t_field_1 { Some(r) => r.to_v(), None => g_field_1.clone() }))])?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_src_index_CustomTable_lambda_227 (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:65#ao_screen_host_src_index_CustomTable_lambda_227
fn p_ao_screen_host_src_index_CustomTable_lambda_227_site() -> usize { static SITE: u8 = 0; &SITE as *const u8 as usize }
pub fn p_ao_screen_host_src_index_CustomTable_lambda_227(bound: &[V], args: &[V]) -> R {
    crate::rt::reuse_call(p_ao_screen_host_src_index_CustomTable_lambda_227_site(), bound, args, usize::MAX, "", p_ao_screen_host_src_index_CustomTable_lambda_227_run)
}
fn p_ao_screen_host_src_index_CustomTable_lambda_227_run(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_ao_screen_host_src_index_CustomTable_lambda_227_run(bound);
        }
    }
    let mut v_binding = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_field_1 = crate::rt::Lv::of(merge_then(&[(if ((strict_eq(&v_binding, &V::Null)) || matches!(v_binding, V::Undef)) { V::Undef } else { member_lit(&v_binding, "widgets")? })], vec![("string", declared_value(proc_value(p_TextFieldCell_StringRendererCell, vec![], "StringRendererCell"), p_TextFieldCell_StringRendererCell as ProcFn)), ("number", declared_value(proc_value(p_TextFieldCell_NumberRendererCell, vec![], "NumberRendererCell"), p_TextFieldCell_NumberRendererCell as ProcFn)), ("integer", declared_value(proc_value(p_TextFieldCell_NumberRendererCell, vec![], "NumberRendererCell"), p_TextFieldCell_NumberRendererCell as ProcFn)), ("Text", declared_value(proc_value(p_TextFieldCell_TextRendererCell, vec![], "TextRendererCell"), p_TextFieldCell_TextRendererCell as ProcFn))])?);
    return Ok(merge_then(&[v_binding.clone()], vec![("widgets", v_field_1.clone())])?);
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
        "ao_screen_host_src_index_Screen" => Some((p_ao_screen_host_src_index_Screen as ProcFn, &["arg_0"])),
        "ao_screen_host_src_index___package_dictionary_value" => Some((p_ao_screen_host_src_index___package_dictionary_value as ProcFn, &[])),
        "ao_screen_host_src_index___package_engine_value" => Some((p_ao_screen_host_src_index___package_engine_value as ProcFn, &[])),
        "ao_screen_host_src_index___package_ds_material_value" => Some((p_ao_screen_host_src_index___package_ds_material_value as ProcFn, &[])),
        "ao_screen_host_src_index___package_pro_value" => Some((p_ao_screen_host_src_index___package_pro_value as ProcFn, &[])),
        "ao_screen_host_src_index___package_kit_dnd_value" => Some((p_ao_screen_host_src_index___package_kit_dnd_value as ProcFn, &[])),
        "ao_screen_host_src_index___package_material_pickers_value" => Some((p_ao_screen_host_src_index___package_material_pickers_value as ProcFn, &[])),
        "ao_screen_host_src_index___package_material_dnd_value" => Some((p_ao_screen_host_src_index___package_material_dnd_value as ProcFn, &[])),
        "ao_screen_host_src_index___package_ds_bootstrap_value" => Some((p_ao_screen_host_src_index___package_ds_bootstrap_value as ProcFn, &[])),
        "ao_screen_host_src_index_Screen_lambda_1" => Some((p_ao_screen_host_src_index_Screen_lambda_1 as ProcFn, &["screen"])),
        "ao_screen_host_src_index_Screen_lambda_2" => Some((p_ao_screen_host_src_index_Screen_lambda_2 as ProcFn, &["screen"])),
        "ao_screen_host_src_index_Screen_lambda_3" => Some((p_ao_screen_host_src_index_Screen_lambda_3 as ProcFn, &["actions", "setStore"])),
        "ao_screen_host_src_index_Screen_lambda_4" => Some((p_ao_screen_host_src_index_Screen_lambda_4 as ProcFn, &["screen"])),
        "ao_screen_host_src_index_bootstrapBinding_value" => Some((p_ao_screen_host_src_index_bootstrapBinding_value as ProcFn, &[])),
        "ao_screen_host_src_index_t_value" => Some((p_ao_screen_host_src_index_t_value as ProcFn, &[])),
        "ao_screen_host_src_index_binding_value" => Some((p_ao_screen_host_src_index_binding_value as ProcFn, &[])),
        "ao_screen_host_src_index_DndScreen" => Some((p_ao_screen_host_src_index_DndScreen as ProcFn, &["arg_0"])),
        "ao_screen_host_src_index_Screen_lambda_3_lambda_5" => Some((p_ao_screen_host_src_index_Screen_lambda_3_lambda_5 as ProcFn, &["prev", "actions"])),
        "ao_screen_host_src_index_validate_value" => Some((p_ao_screen_host_src_index_validate_value as ProcFn, &[])),
        "ao_screen_host_src_index_dicEN_value" => Some((p_ao_screen_host_src_index_dicEN_value as ProcFn, &[])),
        "ao_screen_host_src_index_CustomTable" => Some((p_ao_screen_host_src_index_CustomTable as ProcFn, &["arg_0"])),
        "ao_screen_host_src_index_DatePicker" => Some((p_ao_screen_host_src_index_DatePicker as ProcFn, &["props"])),
        "ao_screen_host_src_index_DateTimePicker" => Some((p_ao_screen_host_src_index_DateTimePicker as ProcFn, &["props"])),
        "ao_screen_host_src_index_TimePicker" => Some((p_ao_screen_host_src_index_TimePicker as ProcFn, &["props"])),
        "ao_screen_host_src_index_dicEN_value_lambda_226" => Some((p_ao_screen_host_src_index_dicEN_value_lambda_226 as ProcFn, &[])),
        "ao_screen_host_src_index_CustomTable_lambda_227" => Some((p_ao_screen_host_src_index_CustomTable_lambda_227 as ProcFn, &["binding"])),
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
