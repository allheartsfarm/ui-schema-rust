// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust_ds_material::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_kit_dnd::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_engine::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust::model::*;

/// the library's own record AreaRendererAreaRendererBase_PaddingDisplayAlignItems (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_AreaRendererAreaRendererBase_PaddingDisplayAlignItems {
    pub f_padding: Option<V>,
    pub f_display: Option<V>,
    pub f_alignItems: Option<V>,
    pub f_opacity: Option<V>,
    pub f_flexGrow: Option<V>,
    pub f_transition: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 6), an extra key by 6 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_AreaRendererAreaRendererBase_PaddingDisplayAlignItems {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_AreaRendererAreaRendererBase_PaddingDisplayAlignItems { f_padding: None, f_display: None, f_alignItems: None, f_opacity: None, f_flexGrow: None, f_transition: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_AreaRendererAreaRendererBase_PaddingDisplayAlignItems {
    pub const KEYS: [&'static str; 6] = ["padding", "display", "alignItems", "opacity", "flexGrow", "transition"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_padding.as_ref().map(|x| (*x).clone()),
            1 => self.f_display.as_ref().map(|x| (*x).clone()),
            2 => self.f_alignItems.as_ref().map(|x| (*x).clone()),
            3 => self.f_opacity.as_ref().map(|x| (*x).clone()),
            4 => self.f_flexGrow.as_ref().map(|x| (*x).clone()),
            5 => self.f_transition.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(6 + self.extra.len() - 1) as u16]);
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
            if c < 6 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 6) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_padding = Some(x.clone()); }
                    1 => { r.f_display = Some(x.clone()); }
                    2 => { r.f_alignItems = Some(x.clone()); }
                    3 => { r.f_opacity = Some(x.clone()); }
                    4 => { r.f_flexGrow = Some(x.clone()); }
                    5 => { r.f_transition = Some(x.clone()); }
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
                Some(0) => { r.f_padding = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_display = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_alignItems = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_opacity = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_flexGrow = Some(x.clone()); order.push(4); }
                Some(5) => { r.f_transition = Some(x.clone()); order.push(5); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((6 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record DragDropAreaDragDropAreaBase (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_DragDropAreaDragDropAreaBase {

    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 0), an extra key by 0 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_DragDropAreaDragDropAreaBase {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_DragDropAreaDragDropAreaBase { extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_DragDropAreaDragDropAreaBase {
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
/// the library's own record DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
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
/// the library's own record DropAreaDropAreaBase (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_DropAreaDropAreaBase {

    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 0), an extra key by 0 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_DropAreaDropAreaBase {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_DropAreaDropAreaBase { extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_DropAreaDropAreaBase {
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
/// the library's own record DropAreaDropAreaBase_StoreKeysTypeItemValue (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_DropAreaDropAreaBase_StoreKeysTypeItemValue {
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
impl Default for R_DropAreaDropAreaBase_StoreKeysTypeItemValue {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_DropAreaDropAreaBase_StoreKeysTypeItemValue { f_storeKeys: None, f_type: None, f_itemValue: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_DropAreaDropAreaBase_StoreKeysTypeItemValue {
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
/// the library's own record SortableListItemSortableListItemBase_PaddingDisplayAlignItems (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_SortableListItemSortableListItemBase_PaddingDisplayAlignItems {
    pub f_padding: Option<V>,
    pub f_display: Option<V>,
    pub f_alignItems: Option<V>,
    pub f_opacity: Option<V>,
    pub f_flexGrow: Option<V>,
    pub f_transition: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 6), an extra key by 6 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_SortableListItemSortableListItemBase_PaddingDisplayAlignItems {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_SortableListItemSortableListItemBase_PaddingDisplayAlignItems { f_padding: None, f_display: None, f_alignItems: None, f_opacity: None, f_flexGrow: None, f_transition: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_SortableListItemSortableListItemBase_PaddingDisplayAlignItems {
    pub const KEYS: [&'static str; 6] = ["padding", "display", "alignItems", "opacity", "flexGrow", "transition"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_padding.as_ref().map(|x| (*x).clone()),
            1 => self.f_display.as_ref().map(|x| (*x).clone()),
            2 => self.f_alignItems.as_ref().map(|x| (*x).clone()),
            3 => self.f_opacity.as_ref().map(|x| (*x).clone()),
            4 => self.f_flexGrow.as_ref().map(|x| (*x).clone()),
            5 => self.f_transition.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(6 + self.extra.len() - 1) as u16]);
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
            if c < 6 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 6) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_padding = Some(x.clone()); }
                    1 => { r.f_display = Some(x.clone()); }
                    2 => { r.f_alignItems = Some(x.clone()); }
                    3 => { r.f_opacity = Some(x.clone()); }
                    4 => { r.f_flexGrow = Some(x.clone()); }
                    5 => { r.f_transition = Some(x.clone()); }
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
                Some(0) => { r.f_padding = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_display = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_alignItems = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_opacity = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_flexGrow = Some(x.clone()); order.push(4); }
                Some(5) => { r.f_transition = Some(x.clone()); order.push(5); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((6 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record SortableListSortableListBase (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_SortableListSortableListBase {

    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 0), an extra key by 0 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_SortableListSortableListBase {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_SortableListSortableListBase { extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_SortableListSortableListBase {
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
/// the library's own record SortableListSortableListBase_StoreKeysTypeItemValue (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_SortableListSortableListBase_StoreKeysTypeItemValue {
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
impl Default for R_SortableListSortableListBase_StoreKeysTypeItemValue {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_SortableListSortableListBase_StoreKeysTypeItemValue { f_storeKeys: None, f_type: None, f_itemValue: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_SortableListSortableListBase_StoreKeysTypeItemValue {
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
/// the library's own record useDraggableuseDraggable_IsOverCanDropDrop (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_useDraggableuseDraggable_IsOverCanDropDrop {
    pub f_isOver: Option<V>,
    pub f_canDrop: Option<V>,
    pub f_drop: Option<V>,
    pub f_isDragging: Option<V>,
    pub f_drag: Option<V>,
    pub f_preview: Option<V>,
    pub f_setDisableDrag: Option<V>,
    pub f_canDrag: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 8), an extra key by 8 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_useDraggableuseDraggable_IsOverCanDropDrop {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_useDraggableuseDraggable_IsOverCanDropDrop { f_isOver: None, f_canDrop: None, f_drop: None, f_isDragging: None, f_drag: None, f_preview: None, f_setDisableDrag: None, f_canDrag: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_useDraggableuseDraggable_IsOverCanDropDrop {
    pub const KEYS: [&'static str; 8] = ["isOver", "canDrop", "drop", "isDragging", "drag", "preview", "setDisableDrag", "canDrag"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_isOver.as_ref().map(|x| (*x).clone()),
            1 => self.f_canDrop.as_ref().map(|x| (*x).clone()),
            2 => self.f_drop.as_ref().map(|x| (*x).clone()),
            3 => self.f_isDragging.as_ref().map(|x| (*x).clone()),
            4 => self.f_drag.as_ref().map(|x| (*x).clone()),
            5 => self.f_preview.as_ref().map(|x| (*x).clone()),
            6 => self.f_setDisableDrag.as_ref().map(|x| (*x).clone()),
            7 => self.f_canDrag.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_isOver = Some(x.clone()); }
                    1 => { r.f_canDrop = Some(x.clone()); }
                    2 => { r.f_drop = Some(x.clone()); }
                    3 => { r.f_isDragging = Some(x.clone()); }
                    4 => { r.f_drag = Some(x.clone()); }
                    5 => { r.f_preview = Some(x.clone()); }
                    6 => { r.f_setDisableDrag = Some(x.clone()); }
                    7 => { r.f_canDrag = Some(x.clone()); }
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
                Some(0) => { r.f_isOver = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_canDrop = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_drop = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_isDragging = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_drag = Some(x.clone()); order.push(4); }
                Some(5) => { r.f_preview = Some(x.clone()); order.push(5); }
                Some(6) => { r.f_setDisableDrag = Some(x.clone()); order.push(6); }
                Some(7) => { r.f_canDrag = Some(x.clone()); order.push(7); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((8 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record useOnDirectedMoveuseOnDirectedMove_LevelContainerIsParent (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_useOnDirectedMoveuseOnDirectedMove_LevelContainerIsParent {
    pub f_level: Option<V>,
    pub f_container: Option<V>,
    pub f_isParent: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 3), an extra key by 3 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_useOnDirectedMoveuseOnDirectedMove_LevelContainerIsParent {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_useOnDirectedMoveuseOnDirectedMove_LevelContainerIsParent { f_level: None, f_container: None, f_isParent: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_useOnDirectedMoveuseOnDirectedMove_LevelContainerIsParent {
    pub const KEYS: [&'static str; 3] = ["level", "container", "isParent"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_level.as_ref().map(|x| (*x).clone()),
            1 => self.f_container.as_ref().map(|x| (*x).clone()),
            2 => self.f_isParent.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_level = Some(x.clone()); }
                    1 => { r.f_container = Some(x.clone()); }
                    2 => { r.f_isParent = Some(x.clone()); }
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
                Some(0) => { r.f_level = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_container = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_isParent = Some(x.clone()); order.push(2); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((3 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record useOnDirectedMoveuseOnDirectedMove_StoreKeysScopesType_2 (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_useOnDirectedMoveuseOnDirectedMove_StoreKeysScopesType_2 {
    pub f_storeKeys: Option<V>,
    pub f_scopes: Option<V>,
    pub f_type: Option<V>,
    pub f_updater: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 4), an extra key by 4 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_useOnDirectedMoveuseOnDirectedMove_StoreKeysScopesType_2 {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_useOnDirectedMoveuseOnDirectedMove_StoreKeysScopesType_2 { f_storeKeys: None, f_scopes: None, f_type: None, f_updater: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_useOnDirectedMoveuseOnDirectedMove_StoreKeysScopesType_2 {
    pub const KEYS: [&'static str; 4] = ["storeKeys", "scopes", "type", "updater"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_storeKeys.as_ref().map(|x| (*x).clone()),
            1 => self.f_scopes.as_ref().map(|x| (*x).clone()),
            2 => self.f_type.as_ref().map(|x| (*x).clone()),
            3 => self.f_updater.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_storeKeys = Some(x.clone()); }
                    1 => { r.f_scopes = Some(x.clone()); }
                    2 => { r.f_type = Some(x.clone()); }
                    3 => { r.f_updater = Some(x.clone()); }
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
                Some(1) => { r.f_scopes = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_type = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_updater = Some(x.clone()); order.push(3); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((4 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}

/// typed entry of DndBlocksRenderer_DndBlocksRendererBase (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DndBlocksRenderer_DndBlocksRendererBase(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DndBlocksRenderer_DndBlocksRendererBase(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_acc_15 = crate::rt::Lv::undef();
    let mut v_i_14 = crate::rt::Lv::undef();
    let mut v_info = crate::rt::Lv::undef();
    let mut v_j = crate::rt::Lv::undef();
    let mut v_ret_17 = crate::rt::Lv::undef();
    let mut v_check_18 = crate::rt::Lv::undef();
    let mut v_block = crate::rt::Lv::undef();
    let mut v_id = crate::rt::Lv::undef();
    let mut v_port_21 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_internalValue = crate::rt::Lv::of((member_lit(v_arg_0, "internalValue")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_Item = crate::rt::Lv::of((member_lit(v_arg_0, "Item")?));
    let mut v_listSchema = crate::rt::Lv::of((member_lit(v_arg_0, "listSchema")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_r_9 = crate::rt::Lv::of(p_DragDropBlockProvider_useBlocks(&[], &[])?);
    let mut v_check_10 = crate::rt::Lv::of(destructure(&*v_r_9, &crate::lit!("blocks"), &V::Null)?);
    let mut v_blocks = crate::rt::Lv::of((member_lit(&*v_r_9, "blocks")?));
    let mut v_matched = crate::rt::Lv::of((adapters::derived(&[proc_value(p_DndBlocksRenderer_DndBlocksRendererBase_lambda_172, vec![v_value.clone(), v_storeKeys.clone(), v_blocks.clone()], ""), arr(vec![v_blocks.clone(), v_value.clone(), v_storeKeys.clone()])]) /* state.derived */?));
    let mut v_port_13 = crate::rt::Lv::of(adapters::port("framework.fragment", &[], "")?);
    if truthy(&{ let t = { let t = not(&V::Bool(kind_is(&*v_matched, "list"))); if truthy(&t) { not(&V::Bool(kind_is(&property(&*v_matched, &crate::lit!("map"))?, "function"))) } else { t } }; if truthy(&t) { not(&{ let t = V::Bool(strict_eq(&*v_matched, &V::Null)); if truthy(&t) { t } else { is_undefined(&*v_matched) } }) } else { t } }) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("matched?.map is not a function")], "matched?.map")?));
    } else {
        crate::rt::put_v(&mut *v_acc_15, (if (strict_eq(&*v_matched, &V::Null)) { V::Null } else { arr(vec![]) }));
        crate::rt::put_v(&mut *v_i_14, n(1.0_f64));
        while truthy(&compare("le", &*v_i_14, &count(&coalesce(&*v_matched, &arr(vec![])))?)?) {
            crate::rt::put_v(&mut *v_info, at(&*v_matched, &*v_i_14)?);
            crate::rt::put_v(&mut *v_j, (match (&*v_i_14,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &*v_i_14, &n(1.0_f64))? }));
            crate::rt::put_v(&mut *v_ret_17, V::Null);
            if (true) {
                if (!(truthy(&*v_info)) || !(truthy(&member_lit(&*v_info, "block")?))) {
                    crate::rt::put_v(&mut *v_ret_17, V::Null);
                } else {
                    crate::rt::put_v(&mut *v_check_18, destructure(&*v_info, &crate::lit!("block"), &crate::lit!("info"))?);
                    crate::rt::put_v(&mut *v_block, (member_lit(&*v_info, "block")?));
                    crate::rt::put_v(&mut *v_id, (member_lit(&*v_info, "id")?));
                    crate::rt::put_v(&mut *v_port_21, adapters::lib_method("immutable.push", &[v_storeKeys.clone(), v_j.clone()], "storeKeys.push")?);
                    crate::rt::put_v(&mut *v_ret_17, (adapters::element(v_Item.clone(), &[("key", v_id.clone()), ("id", v_id.clone()), ("index", v_j.clone()), ("isLast", compare("ge", &*v_j, &arith("sub", &length_of(&*v_matched), &n(1.0_f64))?)?), ("isFirst", V::Bool(strict_eq(&*v_j, &n(0.0_f64)))), ("storeKeys", v_port_21.clone()), ("listSchema", v_listSchema.clone()), ("block", v_block.clone()), ("onChange", v_onChange.clone()), ("required", v_required.clone())], &[], "")?));
                }
            }
            append_in_place(&mut *v_acc_15, &[v_ret_17.clone()])?;
            *v_i_14 = add(&*v_i_14, &n(1.0_f64))?;
        }
        return Ok((adapters::port("framework.element", &[v_port_13.clone(), V::Null, v_acc_15.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DndBlocksRendererBase (packages/material-dnd/src/DndBlocksRenderer/DndBlocksRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DndBlocksRenderer/DndBlocksRenderer.tsx:27#DndBlocksRendererBase
pub fn p_DndBlocksRenderer_DndBlocksRendererBase(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_DndBlocksRenderer_DndBlocksRendererBase(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_acc_15 = crate::rt::Lv::undef();
    let mut v_i_14 = crate::rt::Lv::undef();
    let mut v_info = crate::rt::Lv::undef();
    let mut v_j = crate::rt::Lv::undef();
    let mut v_ret_17 = crate::rt::Lv::undef();
    let mut v_check_18 = crate::rt::Lv::undef();
    let mut v_block = crate::rt::Lv::undef();
    let mut v_id = crate::rt::Lv::undef();
    let mut v_port_21 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_internalValue = crate::rt::Lv::of((member_lit(v_arg_0, "internalValue")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_Item = crate::rt::Lv::of((member_lit(v_arg_0, "Item")?));
    let mut v_listSchema = crate::rt::Lv::of((member_lit(v_arg_0, "listSchema")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_r_9 = crate::rt::Lv::of(p_DragDropBlockProvider_useBlocks(&[], &[])?);
    let mut v_check_10 = crate::rt::Lv::of(destructure(&*v_r_9, &crate::lit!("blocks"), &V::Null)?);
    let mut v_blocks = crate::rt::Lv::of((member_lit(&*v_r_9, "blocks")?));
    let mut v_matched = crate::rt::Lv::of((adapters::derived(&[proc_value(p_DndBlocksRenderer_DndBlocksRendererBase_lambda_172, vec![v_value.clone(), v_storeKeys.clone(), v_blocks.clone()], ""), arr(vec![v_blocks.clone(), v_value.clone(), v_storeKeys.clone()])]) /* state.derived */?));
    let mut v_port_13 = crate::rt::Lv::of(adapters::port("framework.fragment", &[], "")?);
    if truthy(&{ let t = { let t = not(&V::Bool(kind_is(&*v_matched, "list"))); if truthy(&t) { not(&V::Bool(kind_is(&property(&*v_matched, &crate::lit!("map"))?, "function"))) } else { t } }; if truthy(&t) { not(&{ let t = V::Bool(strict_eq(&*v_matched, &V::Null)); if truthy(&t) { t } else { is_undefined(&*v_matched) } }) } else { t } }) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("matched?.map is not a function")], "matched?.map")?));
    } else {
        crate::rt::put_v(&mut *v_acc_15, (if (strict_eq(&*v_matched, &V::Null)) { V::Null } else { arr(vec![]) }));
        crate::rt::put_v(&mut *v_i_14, n(1.0_f64));
        while truthy(&compare("le", &*v_i_14, &count(&coalesce(&*v_matched, &arr(vec![])))?)?) {
            crate::rt::put_v(&mut *v_info, at(&*v_matched, &*v_i_14)?);
            crate::rt::put_v(&mut *v_j, (match (&*v_i_14,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &*v_i_14, &n(1.0_f64))? }));
            crate::rt::put_v(&mut *v_ret_17, V::Null);
            if (true) {
                if (!(truthy(&*v_info)) || !(truthy(&member_lit(&*v_info, "block")?))) {
                    crate::rt::put_v(&mut *v_ret_17, V::Null);
                } else {
                    crate::rt::put_v(&mut *v_check_18, destructure(&*v_info, &crate::lit!("block"), &crate::lit!("info"))?);
                    crate::rt::put_v(&mut *v_block, (member_lit(&*v_info, "block")?));
                    crate::rt::put_v(&mut *v_id, (member_lit(&*v_info, "id")?));
                    crate::rt::put_v(&mut *v_port_21, adapters::lib_method("immutable.push", &[v_storeKeys.clone(), v_j.clone()], "storeKeys.push")?);
                    crate::rt::put_v(&mut *v_ret_17, (adapters::element(v_Item.clone(), &[("key", v_id.clone()), ("id", v_id.clone()), ("index", v_j.clone()), ("isLast", compare("ge", &*v_j, &arith("sub", &length_of(&*v_matched), &n(1.0_f64))?)?), ("isFirst", V::Bool(strict_eq(&*v_j, &n(0.0_f64)))), ("storeKeys", v_port_21.clone()), ("listSchema", v_listSchema.clone()), ("block", v_block.clone()), ("onChange", v_onChange.clone()), ("required", v_required.clone())], &[], "")?));
                }
            }
            append_in_place(&mut *v_acc_15, &[v_ret_17.clone()])?;
            *v_i_14 = add(&*v_i_14, &n(1.0_f64))?;
        }
        return Ok((adapters::port("framework.element", &[v_port_13.clone(), V::Null, v_acc_15.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DndBlocksRenderer (made once)
/// @origin @ui-schema/material-dnd@0.0.0/DndBlocksRenderer/DndBlocksRenderer.tsx:80#DndBlocksRenderer (made once)
pub fn p_DndBlocksRenderer_DndBlocksRenderer_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("DndBlocksRenderer_DndBlocksRenderer_value"))?) {
        return Ok(property(&v_app, &crate::lit!("DndBlocksRenderer_DndBlocksRenderer_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_2, p_extractValue_extractValue(&[], &[(p_memo_memo(&[], &[declared_value(crate::rt::with_typed(proc_value(p_DndBlocksRenderer_DndBlocksRendererBase, vec![], "DndBlocksRendererBase"), 2209869151, t_DndBlocksRenderer_DndBlocksRendererBase as usize), p_DndBlocksRenderer_DndBlocksRendererBase as ProcFn)])?)])?);
        let _ = put(&v_app, &crate::lit!("DndBlocksRenderer_DndBlocksRenderer_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("DndBlocksRenderer_DndBlocksRenderer_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of matchBlock_matchBlock (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_matchBlock_matchBlock(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_matchBlock_matchBlock(bound, a_0, a_1)); }
    let v_blocks: &V = a_0;
    let v_val: &V = a_1;
    let mut v_blockId = crate::rt::Lv::undef();
    let mut v_obj_3 = crate::rt::Lv::undef();
    let mut v_check_4 = crate::rt::Lv::undef();
    let mut v_idKey = crate::rt::Lv::undef();
    let mut v_typeKey = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_block = crate::rt::Lv::undef();
    let mut v_keys_1 = crate::rt::Lv::of(keys_in(v_blocks)?);
    let mut v_i_2 = crate::rt::Lv::of(n(1.0_f64));
    while truthy(&compare("le", &*v_i_2, &count(&*v_keys_1)?)?) {
        crate::rt::put_v(&mut *v_blockId, at(&*v_keys_1, &*v_i_2)?);
        crate::rt::put_v(&mut *v_obj_3, member(v_blocks, &*v_blockId)?);
        crate::rt::put_v(&mut *v_check_4, destructure(&*v_obj_3, &crate::lit!("idKey"), &crate::lit!("blocks[blockId]"))?);
        crate::rt::put_v(&mut *v_idKey, (member_lit(&*v_obj_3, "idKey")?));
        crate::rt::put_v(&mut *v_typeKey, (member_lit(&*v_obj_3, "typeKey")?));
        crate::rt::put_v(&mut *v_t_9, (adapters::im_has(&(*v_val), &*v_typeKey, "val.has")?));
        if (truthy(&*v_t_9)) {
            crate::rt::put_v(&mut *v_t_9, (adapters::im_has(&(*v_val), &*v_idKey, "val.has")?));
        }
        crate::rt::put_v(&mut *v_t_11, v_t_9.clone());
        if (truthy(&*v_t_11)) {
            crate::rt::put_v(&mut *v_t_11, V::Bool(strict_eq(&(adapters::im_get(&(*v_val), &*v_typeKey, "val.get")?), &*v_blockId)));
        }
        if (truthy(&*v_t_11)) {
            crate::rt::put_v(&mut *v_block, member(v_blocks, &*v_blockId)?);
        } else {
            *v_i_2 = add(&*v_i_2, &n(1.0_f64))?;
            continue;
        }
        break;
    }
    if !(truthy(&*v_block)) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_port_12, adapters::im_get(&(*v_val), &(member_lit(&*v_block, "idKey")?), "val.get")?);
        return Ok(obj_lit(vec![("block", v_block.clone()), ("id", v_port_12.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// matchBlock (packages/material-dnd/src/DndBlocksRenderer/matchBlock.ts)
/// @origin @ui-schema/material-dnd@0.0.0/DndBlocksRenderer/matchBlock.ts:4#matchBlock
pub fn p_matchBlock_matchBlock(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_matchBlock_matchBlock(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_blocks = args.get(0).unwrap_or(&V::Undef);
    let v_val = args.get(1).unwrap_or(&V::Undef);
    let mut v_blockId = crate::rt::Lv::undef();
    let mut v_obj_3 = crate::rt::Lv::undef();
    let mut v_check_4 = crate::rt::Lv::undef();
    let mut v_idKey = crate::rt::Lv::undef();
    let mut v_typeKey = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_block = crate::rt::Lv::undef();
    let mut v_keys_1 = crate::rt::Lv::of(keys_in(v_blocks)?);
    let mut v_i_2 = crate::rt::Lv::of(n(1.0_f64));
    while truthy(&compare("le", &*v_i_2, &count(&*v_keys_1)?)?) {
        crate::rt::put_v(&mut *v_blockId, at(&*v_keys_1, &*v_i_2)?);
        crate::rt::put_v(&mut *v_obj_3, member(v_blocks, &*v_blockId)?);
        crate::rt::put_v(&mut *v_check_4, destructure(&*v_obj_3, &crate::lit!("idKey"), &crate::lit!("blocks[blockId]"))?);
        crate::rt::put_v(&mut *v_idKey, (member_lit(&*v_obj_3, "idKey")?));
        crate::rt::put_v(&mut *v_typeKey, (member_lit(&*v_obj_3, "typeKey")?));
        crate::rt::put_v(&mut *v_t_9, (adapters::im_has(&(*v_val), &*v_typeKey, "val.has")?));
        if (truthy(&*v_t_9)) {
            crate::rt::put_v(&mut *v_t_9, (adapters::im_has(&(*v_val), &*v_idKey, "val.has")?));
        }
        crate::rt::put_v(&mut *v_t_11, v_t_9.clone());
        if (truthy(&*v_t_11)) {
            crate::rt::put_v(&mut *v_t_11, V::Bool(strict_eq(&(adapters::im_get(&(*v_val), &*v_typeKey, "val.get")?), &*v_blockId)));
        }
        if (truthy(&*v_t_11)) {
            crate::rt::put_v(&mut *v_block, member(v_blocks, &*v_blockId)?);
        } else {
            *v_i_2 = add(&*v_i_2, &n(1.0_f64))?;
            continue;
        }
        break;
    }
    if !(truthy(&*v_block)) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_port_12, adapters::im_get(&(*v_val), &(member_lit(&*v_block, "idKey")?), "val.get")?);
        return Ok(obj_lit(vec![("block", v_block.clone()), ("id", v_port_12.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DndListRenderer_DndListRendererBase (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DndListRenderer_DndListRendererBase(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DndListRenderer_DndListRendererBase(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_opt_15 = crate::rt::Lv::undef();
    let mut v_opt_17 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("idKey"), &V::Null)?);
    let mut v_idKey = crate::rt::Lv::of((member_lit(v_arg_0, "idKey")?));
    let mut v_scoped = crate::rt::Lv::of((member_lit(v_arg_0, "scoped")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_internalValue = crate::rt::Lv::of((member_lit(v_arg_0, "internalValue")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_Item = crate::rt::Lv::of((member_lit(v_arg_0, "Item")?));
    let mut v_parentSchema = crate::rt::Lv::of((member_lit(v_arg_0, "parentSchema")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_itemsSchema = crate::rt::Lv::of((member_lit(v_arg_0, "itemsSchema")?));
    let mut v_itemType = crate::rt::Lv::of((member_lit(v_arg_0, "itemType")?));
    if !(truthy(&(adapters::is_list_of(&*v_value)?))) {
        return Ok(V::Null);
    } else {
        if ((strict_eq(&*v_value, &V::Null)) || matches!(*v_value, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_15, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_15, (adapters::lib_method("immutable.map", &[v_value.clone(), proc_value(p_DndListRenderer_DndListRendererBase_lambda_173, vec![v_storeKeys.clone(), v_value.clone(), v_idKey.clone(), v_Item.clone(), v_scoped.clone(), v_itemType.clone(), v_itemsSchema.clone(), v_parentSchema.clone(), v_onChange.clone(), v_required.clone()], "")], "value?.map")?));
        }
        if ((strict_eq(&*v_value, &V::Null)) || matches!(*v_value, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_17, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_17, (adapters::lib_method("immutable.valueSeq", &[v_opt_15.clone()], "")?));
        }
        return Ok((if (truthy(&*v_opt_17)) { v_opt_17.clone() } else { V::Null }));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DndListRendererBase (packages/material-dnd/src/DndListRenderer/DndListRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DndListRenderer/DndListRenderer.tsx:42#DndListRendererBase
pub fn p_DndListRenderer_DndListRendererBase(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_DndListRenderer_DndListRendererBase(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_15 = crate::rt::Lv::undef();
    let mut v_opt_17 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("idKey"), &V::Null)?);
    let mut v_idKey = crate::rt::Lv::of((member_lit(v_arg_0, "idKey")?));
    let mut v_scoped = crate::rt::Lv::of((member_lit(v_arg_0, "scoped")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_internalValue = crate::rt::Lv::of((member_lit(v_arg_0, "internalValue")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_Item = crate::rt::Lv::of((member_lit(v_arg_0, "Item")?));
    let mut v_parentSchema = crate::rt::Lv::of((member_lit(v_arg_0, "parentSchema")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_itemsSchema = crate::rt::Lv::of((member_lit(v_arg_0, "itemsSchema")?));
    let mut v_itemType = crate::rt::Lv::of((member_lit(v_arg_0, "itemType")?));
    if !(truthy(&(adapters::is_list_of(&*v_value)?))) {
        return Ok(V::Null);
    } else {
        if ((strict_eq(&*v_value, &V::Null)) || matches!(*v_value, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_15, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_15, (adapters::lib_method("immutable.map", &[v_value.clone(), proc_value(p_DndListRenderer_DndListRendererBase_lambda_173, vec![v_storeKeys.clone(), v_value.clone(), v_idKey.clone(), v_Item.clone(), v_scoped.clone(), v_itemType.clone(), v_itemsSchema.clone(), v_parentSchema.clone(), v_onChange.clone(), v_required.clone()], "")], "value?.map")?));
        }
        if ((strict_eq(&*v_value, &V::Null)) || matches!(*v_value, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_17, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_17, (adapters::lib_method("immutable.valueSeq", &[v_opt_15.clone()], "")?));
        }
        return Ok((if (truthy(&*v_opt_17)) { v_opt_17.clone() } else { V::Null }));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DndListRenderer (made once)
/// @origin @ui-schema/material-dnd@0.0.0/DndListRenderer/DndListRenderer.tsx:90#DndListRenderer (made once)
pub fn p_DndListRenderer_DndListRenderer_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("DndListRenderer_DndListRenderer_value"))?) {
        return Ok(property(&v_app, &crate::lit!("DndListRenderer_DndListRenderer_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_2, p_extractValue_extractValue(&[], &[(p_memo_memo(&[], &[declared_value(crate::rt::with_typed(proc_value(p_DndListRenderer_DndListRendererBase, vec![], "DndListRendererBase"), 2209869151, t_DndListRenderer_DndListRendererBase as usize), p_DndListRenderer_DndListRendererBase as ProcFn)])?)])?);
        let _ = put(&v_app, &crate::lit!("DndListRenderer_DndListRenderer_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("DndListRenderer_DndListRenderer_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropBlockContext (made once)
/// @origin @ui-schema/material-dnd@0.0.0/DragDropBlockProvider/DragDropBlockProvider.tsx:26#DragDropBlockContext (made once)
pub fn p_DragDropBlockProvider_DragDropBlockContext_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("DragDropBlockProvider_DragDropBlockContext_value"))?) {
        return Ok(property(&v_app, &crate::lit!("DragDropBlockProvider_DragDropBlockContext_value"))?);
    } else {
        crate::rt::put_v(&mut *v_port_1, adapters::context_new(&[obj(vec![])]) /* state.context */?);
        let _ = put(&v_app, &crate::lit!("DragDropBlockProvider_DragDropBlockContext_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("DragDropBlockProvider_DragDropBlockContext_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DragDropBlockProvider_useBlocks () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DragDropBlockProvider_useBlocks(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DragDropBlockProvider_useBlocks(bound)); }
    return Ok((adapters::context_read(&[(p_DragDropBlockProvider_DragDropBlockContext_value(&[], &[])?)]) /* state.read */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useBlocks (packages/material-dnd/src/DragDropBlockProvider/DragDropBlockProvider.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DragDropBlockProvider/DragDropBlockProvider.tsx:28#useBlocks
pub fn p_DragDropBlockProvider_useBlocks(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_DragDropBlockProvider_useBlocks(bound);
        }
    }
    return Ok((adapters::context_read(&[(p_DragDropBlockProvider_DragDropBlockContext_value(&[], &[])?)]) /* state.read */?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DragDropBlockProvider_DragDropBlockProvider (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DragDropBlockProvider_DragDropBlockProvider(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DragDropBlockProvider_DragDropBlockProvider(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("blocks"), &V::Null)?);
    let mut v_blocks = crate::rt::Lv::of((member_lit(v_arg_0, "blocks")?));
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_ctx = crate::rt::Lv::of((adapters::derived(&[proc_value(p_DragDropBlockProvider_DragDropBlockProvider_lambda_174, vec![v_blocks.clone()], ""), arr(vec![v_blocks.clone()])]) /* state.derived */?));
    return Ok((adapters::element(member_lit(&(p_DragDropBlockProvider_DragDropBlockContext_value(&[], &[])?), "Provider")?, &[("value", v_ctx.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DragDropBlockProvider (packages/material-dnd/src/DragDropBlockProvider/DragDropBlockProvider.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DragDropBlockProvider/DragDropBlockProvider.tsx:30#DragDropBlockProvider
pub fn p_DragDropBlockProvider_DragDropBlockProvider(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_DragDropBlockProvider_DragDropBlockProvider(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("blocks"), &V::Null)?);
    let mut v_blocks = crate::rt::Lv::of((member_lit(v_arg_0, "blocks")?));
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_ctx = crate::rt::Lv::of((adapters::derived(&[proc_value(p_DragDropBlockProvider_DragDropBlockProvider_lambda_174, vec![v_blocks.clone()], ""), arr(vec![v_blocks.clone()])]) /* state.derived */?));
    return Ok((adapters::element(member_lit(&(p_DragDropBlockProvider_DragDropBlockContext_value(&[], &[])?), "Provider")?, &[("value", v_ctx.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DragDropBlockSelector_DragDropBlockSelector (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DragDropBlockSelector_DragDropBlockSelector(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DragDropBlockSelector_DragDropBlockSelector(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_acc_10 = crate::rt::Lv::undef();
    let mut v_i_9 = crate::rt::Lv::undef();
    let mut v_blockId = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_prop_13 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_r_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("onSelect"), &V::Null)?);
    let mut v_onSelect = crate::rt::Lv::of((member_lit(v_arg_0, "onSelect")?));
    let mut v_r_3 = crate::rt::Lv::of(p_DragDropBlockProvider_useBlocks(&[], &[])?);
    let mut v_check_4 = crate::rt::Lv::of(destructure(&*v_r_3, &crate::lit!("blocks"), &V::Null)?);
    let mut v_blocks = crate::rt::Lv::of((member_lit(&*v_r_3, "blocks")?));
    let mut v_port_6 = crate::rt::Lv::of(adapters::port("framework.fragment", &[], "")?);
    let mut v_port_7 = crate::rt::Lv::of(adapters::port("@mui/material/List.value.MuiList", &[], "")?);
    let mut v_list_8 = crate::rt::Lv::of(keys_of(&*v_blocks)?);
    if (!(kind_is(&*v_list_8, "list")) && !(kind_is(&property(&*v_list_8, &crate::lit!("map"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("Object.keys(blocks).map is not a function")], "")?));
    } else {
        crate::rt::put_v(&mut *v_acc_10, arr(vec![]));
        crate::rt::put_v(&mut *v_i_9, n(1.0_f64));
        while truthy(&compare("le", &*v_i_9, &count(&coalesce(&*v_list_8, &arr(vec![])))?)?) {
            crate::rt::put_v(&mut *v_blockId, at(&*v_list_8, &*v_i_9)?);
            crate::rt::put_v(&mut *v_port_12, adapters::port("@mui/material/ListItemButton.value.ListItemButton", &[], "")?);
            crate::rt::put_v(&mut *v_prop_13, proc_value(p_DragDropBlockSelector_DragDropBlockSelector_lambda_175, vec![v_onSelect.clone(), v_blocks.clone(), v_blockId.clone()], ""));
            crate::rt::put_v(&mut *v_port_14, adapters::port("@mui/material/ListItemText.value.ListItemText", &[], "")?);
            crate::rt::put_v(&mut *v_r_15, p_beautify_beautifyKey(&[], &[v_blockId.clone(), V::Undef])?);
            crate::rt::put_v(&mut *v_port_16, adapters::element(v_port_14.clone(), &[("primary", v_r_15.clone())], &[], "")?);
            append_in_place(&mut *v_acc_10, &[(adapters::element(v_port_12.clone(), &[("key", v_blockId.clone()), ("dense", V::Bool(true)), ("onClick", v_prop_13.clone())], &[v_port_16.clone()], "")?)])?;
            *v_i_9 = add(&*v_i_9, &n(1.0_f64))?;
        }
        crate::rt::put_v(&mut *v_port_18, adapters::port("framework.element", &[v_port_7.clone(), V::Null, v_acc_10.clone()], "")?);
        return Ok((adapters::port("framework.element", &[v_port_6.clone(), V::Null, v_port_18.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DragDropBlockSelector (packages/material-dnd/src/DragDropBlockSelector/DragDropBlockSelector.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DragDropBlockSelector/DragDropBlockSelector.tsx:8#DragDropBlockSelector
pub fn p_DragDropBlockSelector_DragDropBlockSelector(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_DragDropBlockSelector_DragDropBlockSelector(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_acc_10 = crate::rt::Lv::undef();
    let mut v_i_9 = crate::rt::Lv::undef();
    let mut v_blockId = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_prop_13 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_r_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("onSelect"), &V::Null)?);
    let mut v_onSelect = crate::rt::Lv::of((member_lit(v_arg_0, "onSelect")?));
    let mut v_r_3 = crate::rt::Lv::of(p_DragDropBlockProvider_useBlocks(&[], &[])?);
    let mut v_check_4 = crate::rt::Lv::of(destructure(&*v_r_3, &crate::lit!("blocks"), &V::Null)?);
    let mut v_blocks = crate::rt::Lv::of((member_lit(&*v_r_3, "blocks")?));
    let mut v_port_6 = crate::rt::Lv::of(adapters::port("framework.fragment", &[], "")?);
    let mut v_port_7 = crate::rt::Lv::of(adapters::port("@mui/material/List.value.MuiList", &[], "")?);
    let mut v_list_8 = crate::rt::Lv::of(keys_of(&*v_blocks)?);
    if (!(kind_is(&*v_list_8, "list")) && !(kind_is(&property(&*v_list_8, &crate::lit!("map"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("Object.keys(blocks).map is not a function")], "")?));
    } else {
        crate::rt::put_v(&mut *v_acc_10, arr(vec![]));
        crate::rt::put_v(&mut *v_i_9, n(1.0_f64));
        while truthy(&compare("le", &*v_i_9, &count(&coalesce(&*v_list_8, &arr(vec![])))?)?) {
            crate::rt::put_v(&mut *v_blockId, at(&*v_list_8, &*v_i_9)?);
            crate::rt::put_v(&mut *v_port_12, adapters::port("@mui/material/ListItemButton.value.ListItemButton", &[], "")?);
            crate::rt::put_v(&mut *v_prop_13, proc_value(p_DragDropBlockSelector_DragDropBlockSelector_lambda_175, vec![v_onSelect.clone(), v_blocks.clone(), v_blockId.clone()], ""));
            crate::rt::put_v(&mut *v_port_14, adapters::port("@mui/material/ListItemText.value.ListItemText", &[], "")?);
            crate::rt::put_v(&mut *v_r_15, p_beautify_beautifyKey(&[], &[v_blockId.clone(), V::Undef])?);
            crate::rt::put_v(&mut *v_port_16, adapters::element(v_port_14.clone(), &[("primary", v_r_15.clone())], &[], "")?);
            append_in_place(&mut *v_acc_10, &[(adapters::element(v_port_12.clone(), &[("key", v_blockId.clone()), ("dense", V::Bool(true)), ("onClick", v_prop_13.clone())], &[v_port_16.clone()], "")?)])?;
            *v_i_9 = add(&*v_i_9, &n(1.0_f64))?;
        }
        crate::rt::put_v(&mut *v_port_18, adapters::port("framework.element", &[v_port_7.clone(), V::Null, v_acc_10.clone()], "")?);
        return Ok((adapters::port("framework.element", &[v_port_6.clone(), V::Null, v_port_18.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// handleMouseMoveInDraggable (packages/material-dnd/src/handleMouseMoveInDraggable/handleMouseMoveInDraggable.ts)
/// @origin @ui-schema/material-dnd@0.0.0/handleMouseMoveInDraggable/handleMouseMoveInDraggable.ts:3#handleMouseMoveInDraggable
pub fn p_handleMouseMoveInDraggable_handleMouseMoveInDraggable(bound: &[V], args: &[V]) -> R {
    let v_noDragOnNodes = args.get(0).unwrap_or(&V::Undef);
    let v_canDrag = args.get(1).unwrap_or(&V::Undef);
    let v_setDisableDrag = args.get(2).unwrap_or(&V::Undef);
    return Ok(proc_value(p_handleMouseMoveInDraggable_handleMouseMoveInDraggable_lambda_176, vec![(*v_noDragOnNodes).clone(), (*v_canDrag).clone(), (*v_setDisableDrag).clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of injectBlock_injectBlock (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_injectBlock_injectBlock(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_injectBlock_injectBlock(bound, a_0)); }
    let v_Component: &V = a_0;
    let mut v_InjectBlock = crate::rt::Lv::of(proc_value(p_injectBlock_injectBlock_lambda_177, vec![(*v_Component).clone()], "InjectBlock"));
    let mut v_r_1 = crate::rt::Lv::of(p_getDisplayName_getDisplayName(&[], &[(*v_Component).clone()])?);
    let _ = put(&*v_InjectBlock, &crate::lit!("displayName"), add(&add(&crate::lit!("InjectBlock("), &string_of(&*v_r_1)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    return Ok(v_InjectBlock.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// injectBlock (packages/material-dnd/src/injectBlock/injectBlock.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/injectBlock/injectBlock.tsx:13#injectBlock
pub fn p_injectBlock_injectBlock(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_injectBlock_injectBlock(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_Component = args.get(0).unwrap_or(&V::Undef);
    let mut v_InjectBlock = crate::rt::Lv::of(proc_value(p_injectBlock_injectBlock_lambda_177, vec![(*v_Component).clone()], "InjectBlock"));
    let mut v_r_1 = crate::rt::Lv::of(p_getDisplayName_getDisplayName(&[], &[(*v_Component).clone()])?);
    let _ = put(&*v_InjectBlock, &crate::lit!("displayName"), add(&add(&crate::lit!("InjectBlock("), &string_of(&*v_r_1)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    return Ok(v_InjectBlock.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useOnDirectedMove_useOnDirectedMove (&V, &V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useOnDirectedMove_useOnDirectedMove(bound: &[V], a_0: &V, a_1: &V, a_2: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useOnDirectedMove_useOnDirectedMove(bound, a_0, a_1, a_2)); }
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_onIntent = args.get(0).unwrap_or(&V::Undef);
    let v_onChange = args.get(1).unwrap_or(&V::Undef);
    let v_debug = args.get(2).unwrap_or(&V::Undef);
    let mut v_lastMergeTag = crate::rt::Lv::of((adapters::ref_cell(&[obj_lit(vec![("time", n(0.0_f64)), ("timer", V::Undef), ("merge", V::Undef), ("id", V::Undef)])]) /* state.ref */?));
    return Ok(obj_lit(vec![("onMove", ((adapters::derived(&[proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_178, vec![(*v_onIntent).clone(), v_lastMergeTag.clone(), (*v_debug).clone(), (*v_onChange).clone()], ""), arr(vec![(*v_onChange).clone(), (*v_onIntent).clone(), v_lastMergeTag.clone(), (*v_debug).clone()])]) /* state.derived */?)))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useOnDirectedMove (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:8#useOnDirectedMove
pub fn p_useOnDirectedMove_useOnDirectedMove(bound: &[V], args: &[V]) -> R {
    let v_onIntent = args.get(0).unwrap_or(&V::Undef);
    let v_onChange = args.get(1).unwrap_or(&V::Undef);
    let v_debug = args.get(2).unwrap_or(&V::Undef);
    let mut v_lastMergeTag = crate::rt::Lv::of((adapters::ref_cell(&[obj_lit(vec![("time", n(0.0_f64)), ("timer", V::Undef), ("merge", V::Undef), ("id", V::Undef)])]) /* state.ref */?));
    return Ok(obj_lit(vec![("onMove", ((adapters::derived(&[proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_178, vec![(*v_onIntent).clone(), v_lastMergeTag.clone(), (*v_debug).clone(), (*v_onChange).clone()], ""), arr(vec![(*v_onChange).clone(), (*v_onIntent).clone(), v_lastMergeTag.clone(), (*v_debug).clone()])]) /* state.derived */?)))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DragDropArea_DragDropAreaBase (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DragDropArea_DragDropAreaBase(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DragDropArea_DragDropAreaBase(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_storeKeysList = crate::rt::Lv::undef();
    let mut v_port_22 = crate::rt::Lv::undef();
    let mut v_port_24 = crate::rt::Lv::undef();
    let mut v_port_25 = crate::rt::Lv::undef();
    let mut v_port_26 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_t_29 = crate::rt::Lv::undef();
    let mut v_value_30 = crate::rt::Lv::undef();
    let mut v_value_31 = crate::rt::Lv::undef();
    let mut v_port_32 = crate::rt::Lv::undef();
    let mut v_port_33 = crate::rt::Lv::undef();
    let mut v_port_34 = crate::rt::Lv::undef();
    let mut v_t_36 = crate::rt::Lv::undef();
    let mut v_port_37 = crate::rt::Lv::undef();
    let mut v_t_39 = crate::rt::Lv::undef();
    let mut v_port_40 = crate::rt::Lv::undef();
    let mut v_port_41 = crate::rt::Lv::undef();
    let mut v_port_43 = crate::rt::Lv::undef();
    let mut v_port_44 = crate::rt::Lv::undef();
    let mut v_t_46 = crate::rt::Lv::undef();
    let mut v_port_47 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("binding"), &V::Null)?);
    let mut v_binding = crate::rt::Lv::of((member_lit(v_arg_0, "binding")?));
    let mut v_block = crate::rt::Lv::of((member_lit(v_arg_0, "block")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("binding"), crate::lit!("block")])], "")?));
    let mut v_port_6 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[V::Bool(false)]) /* state.cell */)?)], "")?);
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
    let mut v_showSelector = crate::rt::Lv::of(v_part_8.clone());
    let mut v_part_10 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_7)) {
        crate::rt::put_v(&mut *v_port_11, adapters::loop_port("next", &[v_port_6.clone()], "")?);
        if truthy(&member_lit(&*v_port_11, "done")?) {
            crate::rt::put_v(&mut *v_done_7, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_10, member_lit(&*v_port_11, "value")?);
        }
    }
    let mut v_setShowSelector = crate::rt::Lv::of(v_part_10.clone());
    if truthy(&not(&*v_done_7)) {
        crate::rt::put_v(&mut *v_port_12, adapters::port("js.iteratorClose", &[v_port_6.clone()], "")?);
    }
    let mut v_check_13 = crate::rt::Lv::of(destructure(&*v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(&*v_props, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(&*v_props, "storeKeys")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(&*v_props, "onChange")?));
    let mut v_required = crate::rt::Lv::of((member_lit(&*v_props, "required")?));
    let mut v_port_18 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnSize")])], "schema.getIn")?);
    let mut v_btnSize = crate::rt::Lv::of((if (truthy(&*v_port_18)) { v_port_18.clone() } else { crate::lit!("medium") }));
    let mut v_notAddable = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("notAddable"), &crate::lit!("notAddable"), "schema.get")?));
    let mut v_Selector = crate::rt::Lv::of((if ((strict_eq(&*v_binding, &V::Null)) || matches!(*v_binding, V::Undef)) { V::Undef } else { member_lit(&*v_binding, "DndBlockSelector")? }));
    if !(truthy(&*v_block)) {
        return Err((adapters::port("js.new.Error", &[crate::lit!("Missing `block` in DragDropArea")], "")?));
    } else {
        crate::rt::put_v(&mut *v_storeKeysList, (adapters::lib_method("immutable.push", &[v_storeKeys.clone(), (if ((strict_eq(&*v_block, &V::Null)) || matches!(*v_block, V::Undef)) { V::Undef } else { member_lit(&*v_block, "listKey")? })], "storeKeys.push")?));
        crate::rt::put_v(&mut *v_port_22, adapters::port("framework.fragment", &[], "")?);
        if (truthy(&(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("showTitle")])], "schema.getIn")?))) {
            crate::rt::put_v(&mut *v_port_24, adapters::port("@mui/material/Typography.value.Typography", &[], "")?);
            crate::rt::put_v(&mut *v_port_25, adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], "schema.getIn")?);
            crate::rt::put_v(&mut *v_port_26, adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleComp")])], "schema.getIn")?);
            crate::rt::put_v(&mut *v_port_27, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
            crate::rt::put_v(&mut *v_t_29, (adapters::element(v_port_24.clone(), &[("variant", (if (truthy(&*v_port_25)) { v_port_25.clone() } else { crate::lit!("h5") })), ("component", (if (truthy(&*v_port_26)) { v_port_26.clone() } else { crate::lit!("p") })), ("gutterBottom", V::Bool(true))], &[v_port_27.clone()], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_29, V::Null);
        }
        crate::rt::put_v(&mut *v_value_30, p_DndBlocksRenderer_DndBlocksRenderer_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_31, p_AreaRenderer_AreaRenderer_value(&[], &[])?);
        crate::rt::put_v(&mut *v_port_32, adapters::element(v_value_30.clone(), &[("listSchema", v_schema.clone()), ("storeKeys", v_storeKeysList.clone()), ("required", v_required.clone()), ("Item", v_value_31.clone())], &[], "")?);
        if (truthy(&*v_Selector)) {
            crate::rt::put_v(&mut *v_port_33, adapters::port("@mui/material/Dialog.value.Dialog", &[], "")?);
            crate::rt::put_v(&mut *v_port_34, adapters::element(v_Selector.clone(), &[("onSelect", crate::rt::with_typed(proc_value(p_DragDropArea_DragDropAreaBase_lambda_180, vec![v_onChange.clone(), v_storeKeysList.clone()], ""), 2209869151, t_DragDropArea_DragDropAreaBase_lambda_180 as usize))], &[], "")?);
            crate::rt::put_v(&mut *v_t_36, (adapters::element(v_port_33.clone(), &[("open", v_showSelector.clone()), ("onClose", proc_value(p_DragDropArea_DragDropAreaBase_lambda_179, vec![v_setShowSelector.clone()], ""))], &[v_port_34.clone()], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_36, V::Null);
        }
        crate::rt::put_v(&mut *v_port_37, adapters::port("@mui/material/Box.value.Box", &[], "")?);
        crate::rt::put_v(&mut *v_t_39, { let t = not(&V::Bool(truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("readOnly"), &crate::lit!("readOnly"), "schema.get")?)))); if truthy(&t) { not(&V::Bool(truthy(&*v_notAddable))) } else { t } });
        if (truthy(&(if truthy(&*v_t_39) { v_Selector.clone() } else { v_t_39.clone() }))) {
            crate::rt::put_v(&mut *v_port_40, adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?);
            crate::rt::put_v(&mut *v_port_41, adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", crate::lit!("labels.add-item"))], &[], "")?);
            crate::rt::put_v(&mut *v_port_43, adapters::element((adapters::port("@mui/icons-material/Add.value.Add", &[], "")?), &[("fontSize", crate::lit!("inherit"))], &[], "")?);
            crate::rt::put_v(&mut *v_port_44, adapters::element(declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), &[("title", v_port_41.clone())], &[v_port_43.clone()], "")?);
            crate::rt::put_v(&mut *v_t_46, (adapters::element(v_port_40.clone(), &[("onClick", proc_value(p_DragDropArea_DragDropAreaBase_lambda_181, vec![v_setShowSelector.clone()], "")), ("size", v_btnSize.clone())], &[v_port_44.clone()], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_46, V::Null);
        }
        crate::rt::put_v(&mut *v_port_47, adapters::element(v_port_37.clone(), &[("mt", n(1.0_f64))], &[v_t_46.clone()], "")?);
        return Ok((adapters::port("framework.element", &[v_port_22.clone(), V::Null, v_t_29.clone(), v_port_32.clone(), v_t_36.clone(), v_port_47.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DragDropAreaBase (packages/material-dnd/src/Widgets/DragDropArea/DragDropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DragDropArea/DragDropArea.tsx:21#DragDropAreaBase
pub fn p_DragDropArea_DragDropAreaBase(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_DragDropArea_DragDropAreaBase(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_storeKeysList = crate::rt::Lv::undef();
    let mut v_port_22 = crate::rt::Lv::undef();
    let mut v_port_24 = crate::rt::Lv::undef();
    let mut v_port_25 = crate::rt::Lv::undef();
    let mut v_port_26 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_t_29 = crate::rt::Lv::undef();
    let mut v_value_30 = crate::rt::Lv::undef();
    let mut v_value_31 = crate::rt::Lv::undef();
    let mut v_port_32 = crate::rt::Lv::undef();
    let mut v_port_33 = crate::rt::Lv::undef();
    let mut v_port_34 = crate::rt::Lv::undef();
    let mut v_t_36 = crate::rt::Lv::undef();
    let mut v_port_37 = crate::rt::Lv::undef();
    let mut v_t_39 = crate::rt::Lv::undef();
    let mut v_port_40 = crate::rt::Lv::undef();
    let mut v_port_41 = crate::rt::Lv::undef();
    let mut v_port_43 = crate::rt::Lv::undef();
    let mut v_port_44 = crate::rt::Lv::undef();
    let mut v_t_46 = crate::rt::Lv::undef();
    let mut v_port_47 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("binding"), &V::Null)?);
    let mut v_binding = crate::rt::Lv::of((member_lit(v_arg_0, "binding")?));
    let mut v_block = crate::rt::Lv::of((member_lit(v_arg_0, "block")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("binding"), crate::lit!("block")])], "")?));
    let mut v_port_6 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[V::Bool(false)]) /* state.cell */)?)], "")?);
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
    let mut v_showSelector = crate::rt::Lv::of(v_part_8.clone());
    let mut v_part_10 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_7)) {
        crate::rt::put_v(&mut *v_port_11, adapters::loop_port("next", &[v_port_6.clone()], "")?);
        if truthy(&member_lit(&*v_port_11, "done")?) {
            crate::rt::put_v(&mut *v_done_7, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_10, member_lit(&*v_port_11, "value")?);
        }
    }
    let mut v_setShowSelector = crate::rt::Lv::of(v_part_10.clone());
    if truthy(&not(&*v_done_7)) {
        crate::rt::put_v(&mut *v_port_12, adapters::port("js.iteratorClose", &[v_port_6.clone()], "")?);
    }
    let mut v_check_13 = crate::rt::Lv::of(destructure(&*v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(&*v_props, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(&*v_props, "storeKeys")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(&*v_props, "onChange")?));
    let mut v_required = crate::rt::Lv::of((member_lit(&*v_props, "required")?));
    let mut v_port_18 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnSize")])], "schema.getIn")?);
    let mut v_btnSize = crate::rt::Lv::of((if (truthy(&*v_port_18)) { v_port_18.clone() } else { crate::lit!("medium") }));
    let mut v_notAddable = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("notAddable"), &crate::lit!("notAddable"), "schema.get")?));
    let mut v_Selector = crate::rt::Lv::of((if ((strict_eq(&*v_binding, &V::Null)) || matches!(*v_binding, V::Undef)) { V::Undef } else { member_lit(&*v_binding, "DndBlockSelector")? }));
    if !(truthy(&*v_block)) {
        return Err((adapters::port("js.new.Error", &[crate::lit!("Missing `block` in DragDropArea")], "")?));
    } else {
        crate::rt::put_v(&mut *v_storeKeysList, (adapters::lib_method("immutable.push", &[v_storeKeys.clone(), (if ((strict_eq(&*v_block, &V::Null)) || matches!(*v_block, V::Undef)) { V::Undef } else { member_lit(&*v_block, "listKey")? })], "storeKeys.push")?));
        crate::rt::put_v(&mut *v_port_22, adapters::port("framework.fragment", &[], "")?);
        if (truthy(&(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("showTitle")])], "schema.getIn")?))) {
            crate::rt::put_v(&mut *v_port_24, adapters::port("@mui/material/Typography.value.Typography", &[], "")?);
            crate::rt::put_v(&mut *v_port_25, adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], "schema.getIn")?);
            crate::rt::put_v(&mut *v_port_26, adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleComp")])], "schema.getIn")?);
            crate::rt::put_v(&mut *v_port_27, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
            crate::rt::put_v(&mut *v_t_29, (adapters::element(v_port_24.clone(), &[("variant", (if (truthy(&*v_port_25)) { v_port_25.clone() } else { crate::lit!("h5") })), ("component", (if (truthy(&*v_port_26)) { v_port_26.clone() } else { crate::lit!("p") })), ("gutterBottom", V::Bool(true))], &[v_port_27.clone()], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_29, V::Null);
        }
        crate::rt::put_v(&mut *v_value_30, p_DndBlocksRenderer_DndBlocksRenderer_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_31, p_AreaRenderer_AreaRenderer_value(&[], &[])?);
        crate::rt::put_v(&mut *v_port_32, adapters::element(v_value_30.clone(), &[("listSchema", v_schema.clone()), ("storeKeys", v_storeKeysList.clone()), ("required", v_required.clone()), ("Item", v_value_31.clone())], &[], "")?);
        if (truthy(&*v_Selector)) {
            crate::rt::put_v(&mut *v_port_33, adapters::port("@mui/material/Dialog.value.Dialog", &[], "")?);
            crate::rt::put_v(&mut *v_port_34, adapters::element(v_Selector.clone(), &[("onSelect", crate::rt::with_typed(proc_value(p_DragDropArea_DragDropAreaBase_lambda_180, vec![v_onChange.clone(), v_storeKeysList.clone()], ""), 2209869151, t_DragDropArea_DragDropAreaBase_lambda_180 as usize))], &[], "")?);
            crate::rt::put_v(&mut *v_t_36, (adapters::element(v_port_33.clone(), &[("open", v_showSelector.clone()), ("onClose", proc_value(p_DragDropArea_DragDropAreaBase_lambda_179, vec![v_setShowSelector.clone()], ""))], &[v_port_34.clone()], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_36, V::Null);
        }
        crate::rt::put_v(&mut *v_port_37, adapters::port("@mui/material/Box.value.Box", &[], "")?);
        crate::rt::put_v(&mut *v_t_39, { let t = not(&V::Bool(truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("readOnly"), &crate::lit!("readOnly"), "schema.get")?)))); if truthy(&t) { not(&V::Bool(truthy(&*v_notAddable))) } else { t } });
        if (truthy(&(if truthy(&*v_t_39) { v_Selector.clone() } else { v_t_39.clone() }))) {
            crate::rt::put_v(&mut *v_port_40, adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?);
            crate::rt::put_v(&mut *v_port_41, adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", crate::lit!("labels.add-item"))], &[], "")?);
            crate::rt::put_v(&mut *v_port_43, adapters::element((adapters::port("@mui/icons-material/Add.value.Add", &[], "")?), &[("fontSize", crate::lit!("inherit"))], &[], "")?);
            crate::rt::put_v(&mut *v_port_44, adapters::element(declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), &[("title", v_port_41.clone())], &[v_port_43.clone()], "")?);
            crate::rt::put_v(&mut *v_t_46, (adapters::element(v_port_40.clone(), &[("onClick", proc_value(p_DragDropArea_DragDropAreaBase_lambda_181, vec![v_setShowSelector.clone()], "")), ("size", v_btnSize.clone())], &[v_port_44.clone()], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_46, V::Null);
        }
        crate::rt::put_v(&mut *v_port_47, adapters::element(v_port_37.clone(), &[("mt", n(1.0_f64))], &[v_t_46.clone()], "")?);
        return Ok((adapters::port("framework.element", &[v_port_22.clone(), V::Null, v_t_29.clone(), v_port_32.clone(), v_t_36.clone(), v_port_47.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DragDropArea (made once)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DragDropArea/DragDropArea.tsx:86#DragDropArea (made once)
pub fn p_DragDropArea_DragDropArea_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("DragDropArea_DragDropArea_value"))?) {
        return Ok(property(&v_app, &crate::lit!("DragDropArea_DragDropArea_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_2, p_injectBlock_injectBlock(&[], &[(p_memo_memo(&[], &[declared_value(crate::rt::with_typed(proc_value(p_DragDropArea_DragDropAreaBase, vec![], "DragDropAreaBase"), 2209869151, t_DragDropArea_DragDropAreaBase as usize), p_DragDropArea_DragDropAreaBase as ProcFn)])?)])?);
        let _ = put(&v_app, &crate::lit!("DragDropArea_DragDropArea_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("DragDropArea_DragDropArea_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DropArea_DropAreaBase (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DropArea_DropAreaBase(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DropArea_DropAreaBase(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_21 = crate::rt::Lv::undef();
    let mut v_port_22 = crate::rt::Lv::undef();
    let mut v_port_23 = crate::rt::Lv::undef();
    let mut v_port_24 = crate::rt::Lv::undef();
    let mut v_t_26 = crate::rt::Lv::undef();
    let mut v_port_30 = crate::rt::Lv::undef();
    let mut v_port_31 = crate::rt::Lv::undef();
    let mut v_t_33 = crate::rt::Lv::undef();
    let mut v_port_37 = crate::rt::Lv::undef();
    let mut v_port_38 = crate::rt::Lv::undef();
    let mut v_port_40 = crate::rt::Lv::undef();
    let mut v_port_41 = crate::rt::Lv::undef();
    let mut v_t_43 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("binding"), &V::Null)?);
    let mut v_binding = crate::rt::Lv::of((member_lit(v_arg_0, "binding")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("binding")])], "")?));
    let mut v_port_5 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[V::Bool(false)]) /* state.cell */)?)], "")?);
    let mut v_done_6 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_7 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_6)) {
        crate::rt::put_v(&mut *v_port_8, adapters::loop_port("next", &[v_port_5.clone()], "")?);
        if truthy(&member_lit(&*v_port_8, "done")?) {
            crate::rt::put_v(&mut *v_done_6, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_7, member_lit(&*v_port_8, "value")?);
        }
    }
    let mut v_showSelector = crate::rt::Lv::of(v_part_7.clone());
    let mut v_part_9 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_6)) {
        crate::rt::put_v(&mut *v_port_10, adapters::loop_port("next", &[v_port_5.clone()], "")?);
        if truthy(&member_lit(&*v_port_10, "done")?) {
            crate::rt::put_v(&mut *v_done_6, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_9, member_lit(&*v_port_10, "value")?);
        }
    }
    let mut v_setShowSelector = crate::rt::Lv::of(v_part_9.clone());
    if truthy(&not(&*v_done_6)) {
        crate::rt::put_v(&mut *v_port_11, adapters::port("js.iteratorClose", &[v_port_5.clone()], "")?);
    }
    let mut v_check_12 = crate::rt::Lv::of(destructure(&*v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(&*v_props, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(&*v_props, "storeKeys")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(&*v_props, "onChange")?));
    let mut v_required = crate::rt::Lv::of((member_lit(&*v_props, "required")?));
    let mut v_port_17 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnSize")])], "schema.getIn")?);
    let mut v_btnSize = crate::rt::Lv::of((if (truthy(&*v_port_17)) { v_port_17.clone() } else { crate::lit!("medium") }));
    let mut v_notAddable = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("notAddable"), &crate::lit!("notAddable"), "schema.get")?));
    let mut v_Selector = crate::rt::Lv::of((if ((strict_eq(&*v_binding, &V::Null)) || matches!(*v_binding, V::Undef)) { V::Undef } else { member_lit(&*v_binding, "DndBlockSelector")? }));
    let mut v_port_19 = crate::rt::Lv::of(adapters::port("framework.fragment", &[], "")?);
    if (truthy(&(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("showTitle")])], "schema.getIn")?))) {
        crate::rt::put_v(&mut *v_port_21, adapters::port("@mui/material/Typography.value.Typography", &[], "")?);
        crate::rt::put_v(&mut *v_port_22, adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], "schema.getIn")?);
        crate::rt::put_v(&mut *v_port_23, adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleComp")])], "schema.getIn")?);
        crate::rt::put_v(&mut *v_port_24, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_t_26, (adapters::element(v_port_21.clone(), &[("variant", (if (truthy(&*v_port_22)) { v_port_22.clone() } else { crate::lit!("h5") })), ("component", (if (truthy(&*v_port_23)) { v_port_23.clone() } else { crate::lit!("p") })), ("gutterBottom", V::Bool(true))], &[v_port_24.clone()], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_26, V::Null);
    }
    let mut v_value_27 = crate::rt::Lv::of(p_DndBlocksRenderer_DndBlocksRenderer_value(&[], &[])?);
    let mut v_value_28 = crate::rt::Lv::of(p_AreaRenderer_AreaRenderer_value(&[], &[])?);
    let mut v_port_29 = crate::rt::Lv::of(adapters::element(v_value_27.clone(), &[("listSchema", v_schema.clone()), ("storeKeys", v_storeKeys.clone()), ("required", v_required.clone()), ("Item", v_value_28.clone())], &[], "")?);
    if (truthy(&*v_Selector)) {
        crate::rt::put_v(&mut *v_port_30, adapters::port("@mui/material/Dialog.value.Dialog", &[], "")?);
        crate::rt::put_v(&mut *v_port_31, adapters::element(v_Selector.clone(), &[("onSelect", crate::rt::with_typed(proc_value(p_DropArea_DropAreaBase_lambda_183, vec![v_onChange.clone(), v_storeKeys.clone()], ""), 2209869151, t_DropArea_DropAreaBase_lambda_183 as usize))], &[], "")?);
        crate::rt::put_v(&mut *v_t_33, (adapters::element(v_port_30.clone(), &[("open", v_showSelector.clone()), ("onClose", proc_value(p_DropArea_DropAreaBase_lambda_182, vec![v_setShowSelector.clone()], ""))], &[v_port_31.clone()], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_33, V::Null);
    }
    let mut v_port_34 = crate::rt::Lv::of(adapters::port("@mui/material/Box.value.Box", &[], "")?);
    let mut v_t_36 = crate::rt::Lv::of({ let t = not(&V::Bool(truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("readOnly"), &crate::lit!("readOnly"), "schema.get")?)))); if truthy(&t) { not(&V::Bool(truthy(&*v_notAddable))) } else { t } });
    if (truthy(&(if truthy(&*v_t_36) { v_Selector.clone() } else { v_t_36.clone() }))) {
        crate::rt::put_v(&mut *v_port_37, adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?);
        crate::rt::put_v(&mut *v_port_38, adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", crate::lit!("labels.add-item"))], &[], "")?);
        crate::rt::put_v(&mut *v_port_40, adapters::element((adapters::port("@mui/icons-material/Add.value.Add", &[], "")?), &[("fontSize", crate::lit!("inherit"))], &[], "")?);
        crate::rt::put_v(&mut *v_port_41, adapters::element(declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), &[("title", v_port_38.clone())], &[v_port_40.clone()], "")?);
        crate::rt::put_v(&mut *v_t_43, (adapters::element(v_port_37.clone(), &[("onClick", proc_value(p_DropArea_DropAreaBase_lambda_184, vec![v_setShowSelector.clone()], "")), ("size", v_btnSize.clone())], &[v_port_41.clone()], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_43, V::Null);
    }
    let mut v_port_44 = crate::rt::Lv::of(adapters::element(v_port_34.clone(), &[("mt", n(1.0_f64))], &[v_t_43.clone()], "")?);
    return Ok((adapters::port("framework.element", &[v_port_19.clone(), V::Null, v_t_26.clone(), v_port_29.clone(), v_t_33.clone(), v_port_44.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DropAreaBase (packages/material-dnd/src/Widgets/DropArea/DropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DropArea/DropArea.tsx:20#DropAreaBase
pub fn p_DropArea_DropAreaBase(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_DropArea_DropAreaBase(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_21 = crate::rt::Lv::undef();
    let mut v_port_22 = crate::rt::Lv::undef();
    let mut v_port_23 = crate::rt::Lv::undef();
    let mut v_port_24 = crate::rt::Lv::undef();
    let mut v_t_26 = crate::rt::Lv::undef();
    let mut v_port_30 = crate::rt::Lv::undef();
    let mut v_port_31 = crate::rt::Lv::undef();
    let mut v_t_33 = crate::rt::Lv::undef();
    let mut v_port_37 = crate::rt::Lv::undef();
    let mut v_port_38 = crate::rt::Lv::undef();
    let mut v_port_40 = crate::rt::Lv::undef();
    let mut v_port_41 = crate::rt::Lv::undef();
    let mut v_t_43 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("binding"), &V::Null)?);
    let mut v_binding = crate::rt::Lv::of((member_lit(v_arg_0, "binding")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("binding")])], "")?));
    let mut v_port_5 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[V::Bool(false)]) /* state.cell */)?)], "")?);
    let mut v_done_6 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_7 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_6)) {
        crate::rt::put_v(&mut *v_port_8, adapters::loop_port("next", &[v_port_5.clone()], "")?);
        if truthy(&member_lit(&*v_port_8, "done")?) {
            crate::rt::put_v(&mut *v_done_6, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_7, member_lit(&*v_port_8, "value")?);
        }
    }
    let mut v_showSelector = crate::rt::Lv::of(v_part_7.clone());
    let mut v_part_9 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_6)) {
        crate::rt::put_v(&mut *v_port_10, adapters::loop_port("next", &[v_port_5.clone()], "")?);
        if truthy(&member_lit(&*v_port_10, "done")?) {
            crate::rt::put_v(&mut *v_done_6, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_9, member_lit(&*v_port_10, "value")?);
        }
    }
    let mut v_setShowSelector = crate::rt::Lv::of(v_part_9.clone());
    if truthy(&not(&*v_done_6)) {
        crate::rt::put_v(&mut *v_port_11, adapters::port("js.iteratorClose", &[v_port_5.clone()], "")?);
    }
    let mut v_check_12 = crate::rt::Lv::of(destructure(&*v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(&*v_props, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(&*v_props, "storeKeys")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(&*v_props, "onChange")?));
    let mut v_required = crate::rt::Lv::of((member_lit(&*v_props, "required")?));
    let mut v_port_17 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnSize")])], "schema.getIn")?);
    let mut v_btnSize = crate::rt::Lv::of((if (truthy(&*v_port_17)) { v_port_17.clone() } else { crate::lit!("medium") }));
    let mut v_notAddable = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("notAddable"), &crate::lit!("notAddable"), "schema.get")?));
    let mut v_Selector = crate::rt::Lv::of((if ((strict_eq(&*v_binding, &V::Null)) || matches!(*v_binding, V::Undef)) { V::Undef } else { member_lit(&*v_binding, "DndBlockSelector")? }));
    let mut v_port_19 = crate::rt::Lv::of(adapters::port("framework.fragment", &[], "")?);
    if (truthy(&(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("showTitle")])], "schema.getIn")?))) {
        crate::rt::put_v(&mut *v_port_21, adapters::port("@mui/material/Typography.value.Typography", &[], "")?);
        crate::rt::put_v(&mut *v_port_22, adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], "schema.getIn")?);
        crate::rt::put_v(&mut *v_port_23, adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleComp")])], "schema.getIn")?);
        crate::rt::put_v(&mut *v_port_24, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_t_26, (adapters::element(v_port_21.clone(), &[("variant", (if (truthy(&*v_port_22)) { v_port_22.clone() } else { crate::lit!("h5") })), ("component", (if (truthy(&*v_port_23)) { v_port_23.clone() } else { crate::lit!("p") })), ("gutterBottom", V::Bool(true))], &[v_port_24.clone()], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_26, V::Null);
    }
    let mut v_value_27 = crate::rt::Lv::of(p_DndBlocksRenderer_DndBlocksRenderer_value(&[], &[])?);
    let mut v_value_28 = crate::rt::Lv::of(p_AreaRenderer_AreaRenderer_value(&[], &[])?);
    let mut v_port_29 = crate::rt::Lv::of(adapters::element(v_value_27.clone(), &[("listSchema", v_schema.clone()), ("storeKeys", v_storeKeys.clone()), ("required", v_required.clone()), ("Item", v_value_28.clone())], &[], "")?);
    if (truthy(&*v_Selector)) {
        crate::rt::put_v(&mut *v_port_30, adapters::port("@mui/material/Dialog.value.Dialog", &[], "")?);
        crate::rt::put_v(&mut *v_port_31, adapters::element(v_Selector.clone(), &[("onSelect", crate::rt::with_typed(proc_value(p_DropArea_DropAreaBase_lambda_183, vec![v_onChange.clone(), v_storeKeys.clone()], ""), 2209869151, t_DropArea_DropAreaBase_lambda_183 as usize))], &[], "")?);
        crate::rt::put_v(&mut *v_t_33, (adapters::element(v_port_30.clone(), &[("open", v_showSelector.clone()), ("onClose", proc_value(p_DropArea_DropAreaBase_lambda_182, vec![v_setShowSelector.clone()], ""))], &[v_port_31.clone()], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_33, V::Null);
    }
    let mut v_port_34 = crate::rt::Lv::of(adapters::port("@mui/material/Box.value.Box", &[], "")?);
    let mut v_t_36 = crate::rt::Lv::of({ let t = not(&V::Bool(truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("readOnly"), &crate::lit!("readOnly"), "schema.get")?)))); if truthy(&t) { not(&V::Bool(truthy(&*v_notAddable))) } else { t } });
    if (truthy(&(if truthy(&*v_t_36) { v_Selector.clone() } else { v_t_36.clone() }))) {
        crate::rt::put_v(&mut *v_port_37, adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?);
        crate::rt::put_v(&mut *v_port_38, adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", crate::lit!("labels.add-item"))], &[], "")?);
        crate::rt::put_v(&mut *v_port_40, adapters::element((adapters::port("@mui/icons-material/Add.value.Add", &[], "")?), &[("fontSize", crate::lit!("inherit"))], &[], "")?);
        crate::rt::put_v(&mut *v_port_41, adapters::element(declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), &[("title", v_port_38.clone())], &[v_port_40.clone()], "")?);
        crate::rt::put_v(&mut *v_t_43, (adapters::element(v_port_37.clone(), &[("onClick", proc_value(p_DropArea_DropAreaBase_lambda_184, vec![v_setShowSelector.clone()], "")), ("size", v_btnSize.clone())], &[v_port_41.clone()], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_43, V::Null);
    }
    let mut v_port_44 = crate::rt::Lv::of(adapters::element(v_port_34.clone(), &[("mt", n(1.0_f64))], &[v_t_43.clone()], "")?);
    return Ok((adapters::port("framework.element", &[v_port_19.clone(), V::Null, v_t_26.clone(), v_port_29.clone(), v_t_33.clone(), v_port_44.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DropArea (made once)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DropArea/DropArea.tsx:81#DropArea (made once)
pub fn p_DropArea_DropArea_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("DropArea_DropArea_value"))?) {
        return Ok(property(&v_app, &crate::lit!("DropArea_DropArea_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_1, p_memo_memo(&[], &[declared_value(crate::rt::with_typed(proc_value(p_DropArea_DropAreaBase, vec![], "DropAreaBase"), 2209869151, t_DropArea_DropAreaBase as usize), p_DropArea_DropAreaBase as ProcFn)])?);
        let _ = put(&v_app, &crate::lit!("DropArea_DropArea_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("DropArea_DropArea_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SortableList_SortableListBase (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SortableList_SortableListBase(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SortableList_SortableListBase(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_t_19 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_port_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_port_17 = crate::rt::Lv::undef();
    let mut v_port_26 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_port_29 = crate::rt::Lv::undef();
    let mut v_port_30 = crate::rt::Lv::undef();
    let mut v_t_32 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("idKey"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(v_arg_0, "idKey")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, crate::lit!("_bid"));
    }
    let mut v_idKey = crate::rt::Lv::of(v_part_2.clone());
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("idKey")])], "")?));
    let mut v_uid = crate::rt::Lv::of((adapters::state_id(&[]) /* state.id */?));
    let mut v_check_5 = crate::rt::Lv::of(destructure(&*v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(&*v_props, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(&*v_props, "storeKeys")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(&*v_props, "onChange")?));
    let mut v_port_9 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnSize")])], "schema.getIn")?);
    let mut v_btnSize = crate::rt::Lv::of((if (truthy(&*v_port_9)) { v_port_9.clone() } else { crate::lit!("medium") }));
    let mut v_notAddable = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("notAddable"), &crate::lit!("notAddable"), "schema.get")?));
    let mut v_itemsSchema = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("items"), &crate::lit!("items"), "schema.get")?));
    let mut v_port_12 = crate::rt::Lv::of(adapters::port("framework.fragment", &[], "")?);
    if (truthy(&(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], "schema.getIn")?))) {
        crate::rt::put_v(&mut *v_t_19, V::Null);
    } else {
        crate::rt::put_v(&mut *v_port_14, adapters::port("@mui/material/Typography.value.Typography", &[], "")?);
        crate::rt::put_v(&mut *v_port_15, adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], "schema.getIn")?);
        crate::rt::put_v(&mut *v_port_16, adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleComp")])], "schema.getIn")?);
        crate::rt::put_v(&mut *v_port_17, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_t_19, (adapters::element(v_port_14.clone(), &[("variant", (if (truthy(&*v_port_15)) { v_port_15.clone() } else { crate::lit!("h5") })), ("component", (if (truthy(&*v_port_16)) { v_port_16.clone() } else { crate::lit!("p") })), ("gutterBottom", V::Bool(true))], &[v_port_17.clone()], "")?));
    }
    let mut v_value_20 = crate::rt::Lv::of(p_DndListRenderer_DndListRenderer_value(&[], &[])?);
    let mut v_value_21 = crate::rt::Lv::of(p_SortableListItem_SortableListItem_value(&[], &[])?);
    let mut v_port_22 = crate::rt::Lv::of(adapters::im_get_slot(&*v_schema, crate::slot!("widget"), &crate::lit!("widget"), "schema.get")?);
    let mut v_port_23 = crate::rt::Lv::of(adapters::port("framework.element", &[v_value_20.clone(), merge_then(&[v_props.clone()], vec![("Item", v_value_21.clone()), ("idKey", v_idKey.clone()), ("scoped", add(&crate::lit!("#"), &*v_uid)?), ("itemsSchema", v_itemsSchema.clone()), ("parentSchema", v_schema.clone()), ("itemType", v_port_22.clone())])?], "")?);
    let mut v_port_24 = crate::rt::Lv::of(adapters::port("@mui/material/Box.value.Box", &[], "")?);
    if (!(truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("readOnly"), &crate::lit!("readOnly"), "schema.get")?))) && !(truthy(&*v_notAddable))) {
        crate::rt::put_v(&mut *v_port_26, adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?);
        crate::rt::put_v(&mut *v_port_27, adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", crate::lit!("labels.add-item"))], &[], "")?);
        crate::rt::put_v(&mut *v_port_29, adapters::element((adapters::port("@mui/icons-material/Add.value.Add", &[], "")?), &[("fontSize", crate::lit!("inherit"))], &[], "")?);
        crate::rt::put_v(&mut *v_port_30, adapters::element(declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), &[("title", v_port_27.clone())], &[v_port_29.clone()], "")?);
        crate::rt::put_v(&mut *v_t_32, (adapters::element(v_port_26.clone(), &[("onClick", crate::rt::with_typed(proc_value(p_SortableList_SortableListBase_lambda_185, vec![v_onChange.clone(), v_storeKeys.clone(), v_idKey.clone()], ""), 2876370679, t_SortableList_SortableListBase_lambda_185 as usize)), ("size", v_btnSize.clone())], &[v_port_30.clone()], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_32, V::Null);
    }
    let mut v_port_33 = crate::rt::Lv::of(adapters::element(v_port_24.clone(), &[("mt", n(1.0_f64))], &[v_t_32.clone()], "")?);
    return Ok((adapters::port("framework.element", &[v_port_12.clone(), V::Null, v_t_19.clone(), v_port_23.clone(), v_port_33.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SortableListBase (packages/material-dnd/src/Widgets/SortableList/SortableList.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/SortableList/SortableList.tsx:24#SortableListBase
pub fn p_SortableList_SortableListBase(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_SortableList_SortableListBase(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_19 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_port_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_port_17 = crate::rt::Lv::undef();
    let mut v_port_26 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_port_29 = crate::rt::Lv::undef();
    let mut v_port_30 = crate::rt::Lv::undef();
    let mut v_t_32 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("idKey"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(v_arg_0, "idKey")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, crate::lit!("_bid"));
    }
    let mut v_idKey = crate::rt::Lv::of(v_part_2.clone());
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("idKey")])], "")?));
    let mut v_uid = crate::rt::Lv::of((adapters::state_id(&[]) /* state.id */?));
    let mut v_check_5 = crate::rt::Lv::of(destructure(&*v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(&*v_props, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(&*v_props, "storeKeys")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(&*v_props, "onChange")?));
    let mut v_port_9 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnSize")])], "schema.getIn")?);
    let mut v_btnSize = crate::rt::Lv::of((if (truthy(&*v_port_9)) { v_port_9.clone() } else { crate::lit!("medium") }));
    let mut v_notAddable = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("notAddable"), &crate::lit!("notAddable"), "schema.get")?));
    let mut v_itemsSchema = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("items"), &crate::lit!("items"), "schema.get")?));
    let mut v_port_12 = crate::rt::Lv::of(adapters::port("framework.fragment", &[], "")?);
    if (truthy(&(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], "schema.getIn")?))) {
        crate::rt::put_v(&mut *v_t_19, V::Null);
    } else {
        crate::rt::put_v(&mut *v_port_14, adapters::port("@mui/material/Typography.value.Typography", &[], "")?);
        crate::rt::put_v(&mut *v_port_15, adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], "schema.getIn")?);
        crate::rt::put_v(&mut *v_port_16, adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleComp")])], "schema.getIn")?);
        crate::rt::put_v(&mut *v_port_17, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_t_19, (adapters::element(v_port_14.clone(), &[("variant", (if (truthy(&*v_port_15)) { v_port_15.clone() } else { crate::lit!("h5") })), ("component", (if (truthy(&*v_port_16)) { v_port_16.clone() } else { crate::lit!("p") })), ("gutterBottom", V::Bool(true))], &[v_port_17.clone()], "")?));
    }
    let mut v_value_20 = crate::rt::Lv::of(p_DndListRenderer_DndListRenderer_value(&[], &[])?);
    let mut v_value_21 = crate::rt::Lv::of(p_SortableListItem_SortableListItem_value(&[], &[])?);
    let mut v_port_22 = crate::rt::Lv::of(adapters::im_get_slot(&*v_schema, crate::slot!("widget"), &crate::lit!("widget"), "schema.get")?);
    let mut v_port_23 = crate::rt::Lv::of(adapters::port("framework.element", &[v_value_20.clone(), merge_then(&[v_props.clone()], vec![("Item", v_value_21.clone()), ("idKey", v_idKey.clone()), ("scoped", add(&crate::lit!("#"), &*v_uid)?), ("itemsSchema", v_itemsSchema.clone()), ("parentSchema", v_schema.clone()), ("itemType", v_port_22.clone())])?], "")?);
    let mut v_port_24 = crate::rt::Lv::of(adapters::port("@mui/material/Box.value.Box", &[], "")?);
    if (!(truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("readOnly"), &crate::lit!("readOnly"), "schema.get")?))) && !(truthy(&*v_notAddable))) {
        crate::rt::put_v(&mut *v_port_26, adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?);
        crate::rt::put_v(&mut *v_port_27, adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", crate::lit!("labels.add-item"))], &[], "")?);
        crate::rt::put_v(&mut *v_port_29, adapters::element((adapters::port("@mui/icons-material/Add.value.Add", &[], "")?), &[("fontSize", crate::lit!("inherit"))], &[], "")?);
        crate::rt::put_v(&mut *v_port_30, adapters::element(declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn), &[("title", v_port_27.clone())], &[v_port_29.clone()], "")?);
        crate::rt::put_v(&mut *v_t_32, (adapters::element(v_port_26.clone(), &[("onClick", crate::rt::with_typed(proc_value(p_SortableList_SortableListBase_lambda_185, vec![v_onChange.clone(), v_storeKeys.clone(), v_idKey.clone()], ""), 2876370679, t_SortableList_SortableListBase_lambda_185 as usize)), ("size", v_btnSize.clone())], &[v_port_30.clone()], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_32, V::Null);
    }
    let mut v_port_33 = crate::rt::Lv::of(adapters::element(v_port_24.clone(), &[("mt", n(1.0_f64))], &[v_t_32.clone()], "")?);
    return Ok((adapters::port("framework.element", &[v_port_12.clone(), V::Null, v_t_19.clone(), v_port_23.clone(), v_port_33.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortableList (made once)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/SortableList/SortableList.tsx:79#SortableList (made once)
pub fn p_SortableList_SortableList_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("SortableList_SortableList_value"))?) {
        return Ok(property(&v_app, &crate::lit!("SortableList_SortableList_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_1, p_memo_memo(&[], &[declared_value(crate::rt::with_typed(proc_value(p_SortableList_SortableListBase, vec![], "SortableListBase"), 2209869151, t_SortableList_SortableListBase as usize), p_SortableList_SortableListBase as ProcFn)])?);
        let _ = put(&v_app, &crate::lit!("SortableList_SortableList_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("SortableList_SortableList_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of AreaRenderer_AreaRendererBase (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_AreaRenderer_AreaRendererBase(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_AreaRenderer_AreaRendererBase(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_opt_17 = crate::rt::Lv::undef();
    let mut v_opt_19 = crate::rt::Lv::undef();
    let mut v_opt_21 = crate::rt::Lv::undef();
    let mut v_t_22 = crate::rt::Lv::undef();
    let mut t_r_24: Option<std::rc::Rc<R_useDraggableuseDraggable_IsOverCanDropDrop>> = None;
    let mut g_r_24 = crate::rt::Lv::undef();
    let mut t_prop_36: Option<std::rc::Rc<R_AreaRendererAreaRendererBase_PaddingDisplayAlignItems>> = None;
    let mut g_prop_36 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("id"), &V::Null)?);
    let mut v_id = crate::rt::Lv::of((member_lit(&v_arg_0, "id")?));
    let mut v_index = crate::rt::Lv::of((member_lit(&v_arg_0, "index")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(&v_arg_0, "onChange")?));
    let mut v_required = crate::rt::Lv::of((member_lit(&v_arg_0, "required")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(&v_arg_0, "storeKeys")?));
    let mut v_listSchema = crate::rt::Lv::of((member_lit(&v_arg_0, "listSchema")?));
    let mut v_block = crate::rt::Lv::of((member_lit(&v_arg_0, "block")?));
    let mut v_part_9 = crate::rt::Lv::of(member_lit(&v_arg_0, "noDragOnNodes")?);
    if matches!(*v_part_9, V::Undef) {
        crate::rt::put_v(&mut *v_part_9, arr(vec![crate::lit!("INPUT")]));
    }
    let mut v_noDragOnNodes = crate::rt::Lv::of(v_part_9.clone());
    let mut v_refRoot = crate::rt::Lv::of((adapters::ref_cell(&[V::Null]) /* state.ref */?));
    let mut v_check_11 = crate::rt::Lv::of(destructure(&*v_block, &crate::lit!("schema"), &crate::lit!("block"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(&*v_block, "schema")?));
    let mut v_type = crate::rt::Lv::of((member_lit(&*v_block, "type")?));
    let mut v_listKey = crate::rt::Lv::of((member_lit(&*v_block, "listKey")?));
    let mut v_isDroppable = crate::rt::Lv::of((member_lit(&*v_block, "isDroppable")?));
    if ((strict_eq(&*v_listSchema, &V::Null)) || matches!(*v_listSchema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_17, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_17, (adapters::lib_method("immutable.getIn", &[v_listSchema.clone(), arr(vec![crate::lit!("dragDrop"), crate::lit!("allowed")])], "listSchema?.getIn")?));
    }
    let mut v_allowedTypesList = crate::rt::Lv::of(v_opt_17.clone());
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_19, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_19, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("dragDrop"), crate::lit!("allowed")])], "schema?.getIn")?));
    }
    let mut v_allowedTypesBlock = crate::rt::Lv::of(v_opt_19.clone());
    if (truthy(&*v_allowedTypesList)) {
        if ((strict_eq(&*v_allowedTypesBlock, &V::Null)) || matches!(*v_allowedTypesBlock, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_21, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_21, (adapters::lib_method("immutable.concat", &[v_allowedTypesBlock.clone(), v_allowedTypesList.clone()], "allowedTypesBlock?.concat")?));
        }
        crate::rt::put_v(&mut *v_t_22, (if (truthy(&*v_opt_21)) { v_opt_21.clone() } else { v_allowedTypesList.clone() }));
    } else {
        crate::rt::put_v(&mut *v_t_22, v_allowedTypesBlock.clone());
    }
    let mut v_allowedTypes = crate::rt::Lv::of(v_t_22.clone());
    { let x = p_useDraggable_useDraggable(&[], &[obj_lit(vec![("item", ((adapters::derived(&[proc_value(p_AreaRenderer_AreaRendererBase_lambda_186, vec![v_type.clone(), v_id.clone(), v_storeKeys.clone(), v_listKey.clone(), v_isDroppable.clone(), v_index.clone()], ""), arr(vec![v_type.clone(), v_listKey.clone(), v_id.clone(), v_index.clone(), v_storeKeys.clone(), v_isDroppable.clone()])]) /* state.derived */?))), ("allowedTypes", v_allowedTypes.clone()), ("refRoot", v_refRoot.clone())])])?; match R_useDraggableuseDraggable_IsOverCanDropDrop::from_v(&x) { Some(r) => { t_r_24 = Some(r); } None => { t_r_24 = None; *g_r_24 = x; } } }
    let mut v_check_25 = crate::rt::Lv::of(destructure(&(match &t_r_24 { Some(r) => r.to_v(), None => g_r_24.clone() }), &crate::lit!("drop"), &V::Null)?);
    let mut v_drop = crate::rt::Lv::of(((match &t_r_24 { Some(r) => r.f_drop.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_24, "drop")? })));
    let mut v_preview = crate::rt::Lv::of(((match &t_r_24 { Some(r) => r.f_preview.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_24, "preview")? })));
    let mut v_drag = crate::rt::Lv::of(((match &t_r_24 { Some(r) => r.f_drag.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_24, "drag")? })));
    let mut v_isDragging = crate::rt::Lv::of(((match &t_r_24 { Some(r) => r.f_isDragging.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_24, "isDragging")? })));
    let mut v_setDisableDrag = crate::rt::Lv::of(((match &t_r_24 { Some(r) => r.f_setDisableDrag.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_24, "setDisableDrag")? })));
    let mut v_canDrag = crate::rt::Lv::of(((match &t_r_24 { Some(r) => r.f_canDrag.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_24, "canDrag")? })));
    let mut v_called_32 = crate::rt::Lv::of(call_text(&*v_drop, &[(call_text(&*v_preview, &[v_refRoot.clone()], "preview")?)], "drop")?);
    let mut v_called_34 = crate::rt::Lv::of(call_text(&*v_drag, &[v_refRoot.clone()], "drag")?);
    let mut v_port_35 = crate::rt::Lv::of(adapters::port("@mui/material/Paper.value.Paper", &[], "")?);
    t_prop_36 = Some({ let s0 = n(6.0_f64); let s1 = crate::lit!("flex"); let s2 = crate::lit!("center"); let s3 = (if (truthy(&*v_isDragging)) { n(0.4_f64) } else { n(1.0_f64) }); let s4 = n(1.0_f64); let s5 = crate::lit!("opacity 0.25s ease-out"); let mut r: R_AreaRendererAreaRendererBase_PaddingDisplayAlignItems = R_AreaRendererAreaRendererBase_PaddingDisplayAlignItems { f_padding: Some(s0), f_display: Some(s1), f_alignItems: Some(s2), f_opacity: Some(s3), f_flexGrow: Some(s4), f_transition: Some(s5), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2, 3, 4, 5]), ..Default::default() }; std::rc::Rc::new(r) });
    let mut v_port_37 = crate::rt::Lv::of(adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?);
    let mut v_port_39 = crate::rt::Lv::of(adapters::port("framework.element", &[(adapters::port("@mui/icons-material/DragHandle.value.IcDrag", &[], "")?), V::Null], "")?);
    let mut v_port_40 = crate::rt::Lv::of(adapters::element(v_port_37.clone(), &[("style", obj_lit(vec![("cursor", crate::lit!("grab")), ("padding", n(6.0_f64))]))], &[v_port_39.clone()], "")?);
    let mut v_port_41 = crate::rt::Lv::of(adapters::port("@mui/material/Box.value.Box", &[], "")?);
    let mut v_r_42 = crate::rt::Lv::of(p_handleMouseMoveInDraggable_handleMouseMoveInDraggable(&[], &[v_noDragOnNodes.clone(), v_canDrag.clone(), v_setDisableDrag.clone()])?);
    let mut v_port_43 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("schema", v_schema.clone()), ("parentSchema", v_listSchema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
    let mut v_port_44 = crate::rt::Lv::of(adapters::element(v_port_41.clone(), &[("style", obj_lit(vec![("flexGrow", n(1.0_f64))])), ("mx", n(1.0_f64)), ("my", n(2.0_f64)), ("onMouseMoveCapture", v_r_42.clone()), ("onMouseLeave", proc_value(p_AreaRenderer_AreaRendererBase_lambda_187, vec![v_setDisableDrag.clone()], ""))], &[v_port_43.clone()], "")?);
    let mut v_port_45 = crate::rt::Lv::of(adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?);
    let mut v_prop_46 = crate::rt::Lv::of(proc_value(p_AreaRenderer_AreaRendererBase_lambda_188, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""));
    let mut v_port_48 = crate::rt::Lv::of(adapters::port("framework.element", &[(adapters::port("@mui/icons-material/Delete.value.IcDelete", &[], "")?), V::Null], "")?);
    let mut v_port_49 = crate::rt::Lv::of(adapters::element(v_port_45.clone(), &[("style", obj_lit(vec![("padding", n(6.0_f64))])), ("onClick", v_prop_46.clone())], &[v_port_48.clone()], "")?);
    let mut v_port_50 = crate::rt::Lv::of(adapters::element(v_port_35.clone(), &[("variant", crate::lit!("outlined")), ("style", (match &t_prop_36 { Some(r) => r.to_v(), None => g_prop_36.clone() }))], &[v_port_40.clone(), v_port_44.clone(), v_port_49.clone()], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("ref", v_called_34.clone()), ("data-item-id", v_id.clone()), ("draggable", v_canDrag.clone()), ("style", obj_lit(vec![("flexBasis", crate::lit!("100%")), ("padding", n(3.0_f64)), ("margin", n(0.0_f64)), ("display", crate::lit!("flex"))]))], &[v_port_50.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// AreaRendererBase (packages/material-dnd/src/WidgetsBase/AreaRenderer/AreaRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/AreaRenderer/AreaRenderer.tsx:16#AreaRendererBase
pub fn p_AreaRenderer_AreaRendererBase(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_AreaRenderer_AreaRendererBase(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_17 = crate::rt::Lv::undef();
    let mut v_opt_19 = crate::rt::Lv::undef();
    let mut v_opt_21 = crate::rt::Lv::undef();
    let mut v_t_22 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("id"), &V::Null)?);
    let mut v_id = crate::rt::Lv::of((member_lit(v_arg_0, "id")?));
    let mut v_index = crate::rt::Lv::of((member_lit(v_arg_0, "index")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_listSchema = crate::rt::Lv::of((member_lit(v_arg_0, "listSchema")?));
    let mut v_block = crate::rt::Lv::of((member_lit(v_arg_0, "block")?));
    let mut v_part_9 = crate::rt::Lv::of(member_lit(v_arg_0, "noDragOnNodes")?);
    if matches!(*v_part_9, V::Undef) {
        crate::rt::put_v(&mut *v_part_9, arr(vec![crate::lit!("INPUT")]));
    }
    let mut v_noDragOnNodes = crate::rt::Lv::of(v_part_9.clone());
    let mut v_refRoot = crate::rt::Lv::of((adapters::ref_cell(&[V::Null]) /* state.ref */?));
    let mut v_check_11 = crate::rt::Lv::of(destructure(&*v_block, &crate::lit!("schema"), &crate::lit!("block"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(&*v_block, "schema")?));
    let mut v_type = crate::rt::Lv::of((member_lit(&*v_block, "type")?));
    let mut v_listKey = crate::rt::Lv::of((member_lit(&*v_block, "listKey")?));
    let mut v_isDroppable = crate::rt::Lv::of((member_lit(&*v_block, "isDroppable")?));
    if ((strict_eq(&*v_listSchema, &V::Null)) || matches!(*v_listSchema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_17, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_17, (adapters::lib_method("immutable.getIn", &[v_listSchema.clone(), arr(vec![crate::lit!("dragDrop"), crate::lit!("allowed")])], "listSchema?.getIn")?));
    }
    let mut v_allowedTypesList = crate::rt::Lv::of(v_opt_17.clone());
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_19, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_19, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("dragDrop"), crate::lit!("allowed")])], "schema?.getIn")?));
    }
    let mut v_allowedTypesBlock = crate::rt::Lv::of(v_opt_19.clone());
    if (truthy(&*v_allowedTypesList)) {
        if ((strict_eq(&*v_allowedTypesBlock, &V::Null)) || matches!(*v_allowedTypesBlock, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_21, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_21, (adapters::lib_method("immutable.concat", &[v_allowedTypesBlock.clone(), v_allowedTypesList.clone()], "allowedTypesBlock?.concat")?));
        }
        crate::rt::put_v(&mut *v_t_22, (if (truthy(&*v_opt_21)) { v_opt_21.clone() } else { v_allowedTypesList.clone() }));
    } else {
        crate::rt::put_v(&mut *v_t_22, v_allowedTypesBlock.clone());
    }
    let mut v_allowedTypes = crate::rt::Lv::of(v_t_22.clone());
    let mut v_r_24 = crate::rt::Lv::of(p_useDraggable_useDraggable(&[], &[obj_lit(vec![("item", ((adapters::derived(&[proc_value(p_AreaRenderer_AreaRendererBase_lambda_186, vec![v_type.clone(), v_id.clone(), v_storeKeys.clone(), v_listKey.clone(), v_isDroppable.clone(), v_index.clone()], ""), arr(vec![v_type.clone(), v_listKey.clone(), v_id.clone(), v_index.clone(), v_storeKeys.clone(), v_isDroppable.clone()])]) /* state.derived */?))), ("allowedTypes", v_allowedTypes.clone()), ("refRoot", v_refRoot.clone())])])?);
    let mut v_check_25 = crate::rt::Lv::of(destructure(&*v_r_24, &crate::lit!("drop"), &V::Null)?);
    let mut v_drop = crate::rt::Lv::of((member_lit(&*v_r_24, "drop")?));
    let mut v_preview = crate::rt::Lv::of((member_lit(&*v_r_24, "preview")?));
    let mut v_drag = crate::rt::Lv::of((member_lit(&*v_r_24, "drag")?));
    let mut v_isDragging = crate::rt::Lv::of((member_lit(&*v_r_24, "isDragging")?));
    let mut v_setDisableDrag = crate::rt::Lv::of((member_lit(&*v_r_24, "setDisableDrag")?));
    let mut v_canDrag = crate::rt::Lv::of((member_lit(&*v_r_24, "canDrag")?));
    let mut v_called_32 = crate::rt::Lv::of(call_text(&*v_drop, &[(call_text(&*v_preview, &[v_refRoot.clone()], "preview")?)], "drop")?);
    let mut v_called_34 = crate::rt::Lv::of(call_text(&*v_drag, &[v_refRoot.clone()], "drag")?);
    let mut v_port_35 = crate::rt::Lv::of(adapters::port("@mui/material/Paper.value.Paper", &[], "")?);
    let mut v_prop_36 = crate::rt::Lv::of(obj_lit(vec![("padding", n(6.0_f64)), ("display", crate::lit!("flex")), ("alignItems", crate::lit!("center")), ("opacity", (if (truthy(&*v_isDragging)) { n(0.4_f64) } else { n(1.0_f64) })), ("flexGrow", n(1.0_f64)), ("transition", crate::lit!("opacity 0.25s ease-out"))]));
    let mut v_port_37 = crate::rt::Lv::of(adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?);
    let mut v_port_39 = crate::rt::Lv::of(adapters::port("framework.element", &[(adapters::port("@mui/icons-material/DragHandle.value.IcDrag", &[], "")?), V::Null], "")?);
    let mut v_port_40 = crate::rt::Lv::of(adapters::element(v_port_37.clone(), &[("style", obj_lit(vec![("cursor", crate::lit!("grab")), ("padding", n(6.0_f64))]))], &[v_port_39.clone()], "")?);
    let mut v_port_41 = crate::rt::Lv::of(adapters::port("@mui/material/Box.value.Box", &[], "")?);
    let mut v_r_42 = crate::rt::Lv::of(p_handleMouseMoveInDraggable_handleMouseMoveInDraggable(&[], &[v_noDragOnNodes.clone(), v_canDrag.clone(), v_setDisableDrag.clone()])?);
    let mut v_port_43 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("schema", v_schema.clone()), ("parentSchema", v_listSchema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
    let mut v_port_44 = crate::rt::Lv::of(adapters::element(v_port_41.clone(), &[("style", obj_lit(vec![("flexGrow", n(1.0_f64))])), ("mx", n(1.0_f64)), ("my", n(2.0_f64)), ("onMouseMoveCapture", v_r_42.clone()), ("onMouseLeave", proc_value(p_AreaRenderer_AreaRendererBase_lambda_187, vec![v_setDisableDrag.clone()], ""))], &[v_port_43.clone()], "")?);
    let mut v_port_45 = crate::rt::Lv::of(adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?);
    let mut v_prop_46 = crate::rt::Lv::of(proc_value(p_AreaRenderer_AreaRendererBase_lambda_188, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""));
    let mut v_port_48 = crate::rt::Lv::of(adapters::port("framework.element", &[(adapters::port("@mui/icons-material/Delete.value.IcDelete", &[], "")?), V::Null], "")?);
    let mut v_port_49 = crate::rt::Lv::of(adapters::element(v_port_45.clone(), &[("style", obj_lit(vec![("padding", n(6.0_f64))])), ("onClick", v_prop_46.clone())], &[v_port_48.clone()], "")?);
    let mut v_port_50 = crate::rt::Lv::of(adapters::element(v_port_35.clone(), &[("variant", crate::lit!("outlined")), ("style", v_prop_36.clone())], &[v_port_40.clone(), v_port_44.clone(), v_port_49.clone()], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("ref", v_called_34.clone()), ("data-item-id", v_id.clone()), ("draggable", v_canDrag.clone()), ("style", obj_lit(vec![("flexBasis", crate::lit!("100%")), ("padding", n(3.0_f64)), ("margin", n(0.0_f64)), ("display", crate::lit!("flex"))]))], &[v_port_50.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// AreaRenderer (made once)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/AreaRenderer/AreaRenderer.tsx:130#AreaRenderer (made once)
pub fn p_AreaRenderer_AreaRenderer_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("AreaRenderer_AreaRenderer_value"))?) {
        return Ok(property(&v_app, &crate::lit!("AreaRenderer_AreaRenderer_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_1, p_memo_memo(&[], &[declared_value(crate::rt::with_typed(proc_value(p_AreaRenderer_AreaRendererBase, vec![], "AreaRendererBase"), 2209869151, t_AreaRenderer_AreaRendererBase as usize), p_AreaRenderer_AreaRendererBase as ProcFn)])?);
        let _ = put(&v_app, &crate::lit!("AreaRenderer_AreaRenderer_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("AreaRenderer_AreaRenderer_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SortableListItem_SortableListItemBase (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SortableListItem_SortableListItemBase(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SortableListItem_SortableListItemBase(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_opt_16 = crate::rt::Lv::undef();
    let mut v_t_29 = crate::rt::Lv::undef();
    let mut v_port_39 = crate::rt::Lv::undef();
    let mut v_port_40 = crate::rt::Lv::undef();
    let mut v_port_41 = crate::rt::Lv::undef();
    let mut v_port_42 = crate::rt::Lv::undef();
    let mut v_t_44 = crate::rt::Lv::undef();
    let mut t_r_18: Option<std::rc::Rc<R_useDraggableuseDraggable_IsOverCanDropDrop>> = None;
    let mut g_r_18 = crate::rt::Lv::undef();
    let mut t_prop_31: Option<std::rc::Rc<R_SortableListItemSortableListItemBase_PaddingDisplayAlignItems>> = None;
    let mut g_prop_31 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("id"), &V::Null)?);
    let mut v_id = crate::rt::Lv::of((member_lit(&v_arg_0, "id")?));
    let mut v_index = crate::rt::Lv::of((member_lit(&v_arg_0, "index")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(&v_arg_0, "onChange")?));
    let mut v_required = crate::rt::Lv::of((member_lit(&v_arg_0, "required")?));
    let mut v_fullDrag = crate::rt::Lv::of((member_lit(&v_arg_0, "fullDrag")?));
    let mut v_itemType = crate::rt::Lv::of((member_lit(&v_arg_0, "itemType")?));
    let mut v_dataKeys = crate::rt::Lv::of((member_lit(&v_arg_0, "dataKeys")?));
    let mut v_scope = crate::rt::Lv::of((member_lit(&v_arg_0, "scope")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(&v_arg_0, "storeKeys")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(&v_arg_0, "schema")?));
    let mut v_parentSchema = crate::rt::Lv::of((member_lit(&v_arg_0, "parentSchema")?));
    let mut v_part_13 = crate::rt::Lv::of(member_lit(&v_arg_0, "noDragOnNodes")?);
    if matches!(*v_part_13, V::Undef) {
        crate::rt::put_v(&mut *v_part_13, arr(vec![crate::lit!("INPUT")]));
    }
    let mut v_noDragOnNodes = crate::rt::Lv::of(v_part_13.clone());
    let mut v_refRoot = crate::rt::Lv::of((adapters::ref_cell(&[V::Null]) /* state.ref */?));
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_16, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_16, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("dragDrop"), crate::lit!("allowed")])], "schema?.getIn")?));
    }
    let mut v_allowedTypes = crate::rt::Lv::of(v_opt_16.clone());
    { let x = p_useDraggable_useDraggable(&[], &[obj_lit(vec![("item", ((adapters::derived(&[proc_value(p_SortableListItem_SortableListItemBase_lambda_189, vec![v_itemType.clone(), v_id.clone(), v_dataKeys.clone(), v_index.clone()], ""), arr(vec![v_itemType.clone(), v_id.clone(), v_dataKeys.clone(), v_index.clone()])]) /* state.derived */?))), ("allowedTypes", v_allowedTypes.clone()), ("scope", v_scope.clone()), ("refRoot", v_refRoot.clone())])])?; match R_useDraggableuseDraggable_IsOverCanDropDrop::from_v(&x) { Some(r) => { t_r_18 = Some(r); } None => { t_r_18 = None; *g_r_18 = x; } } }
    let mut v_check_19 = crate::rt::Lv::of(destructure(&(match &t_r_18 { Some(r) => r.to_v(), None => g_r_18.clone() }), &crate::lit!("drop"), &V::Null)?);
    let mut v_drop = crate::rt::Lv::of(((match &t_r_18 { Some(r) => r.f_drop.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_18, "drop")? })));
    let mut v_preview = crate::rt::Lv::of(((match &t_r_18 { Some(r) => r.f_preview.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_18, "preview")? })));
    let mut v_drag = crate::rt::Lv::of(((match &t_r_18 { Some(r) => r.f_drag.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_18, "drag")? })));
    let mut v_isDragging = crate::rt::Lv::of(((match &t_r_18 { Some(r) => r.f_isDragging.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_18, "isDragging")? })));
    let mut v_setDisableDrag = crate::rt::Lv::of(((match &t_r_18 { Some(r) => r.f_setDisableDrag.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_18, "setDisableDrag")? })));
    let mut v_canDrag = crate::rt::Lv::of(((match &t_r_18 { Some(r) => r.f_canDrag.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_r_18, "canDrag")? })));
    let mut v_called_26 = crate::rt::Lv::of(call_text(&*v_drop, &[(call_text(&*v_preview, &[v_refRoot.clone()], "preview")?)], "drop")?);
    if (truthy(&*v_fullDrag)) {
        crate::rt::put_v(&mut *v_t_29, (call_text(&*v_drag, &[v_refRoot.clone()], "drag")?));
    } else {
        crate::rt::put_v(&mut *v_t_29, v_refRoot.clone());
    }
    let mut v_rr = crate::rt::Lv::of(v_t_29.clone());
    let mut v_port_30 = crate::rt::Lv::of(adapters::port("@mui/material/Paper.value.Paper", &[], "")?);
    t_prop_31 = Some({ let s0 = n(6.0_f64); let s1 = crate::lit!("flex"); let s2 = crate::lit!("center"); let s3 = (if (truthy(&*v_isDragging)) { n(0.4_f64) } else { n(1.0_f64) }); let s4 = n(1.0_f64); let s5 = crate::lit!("opacity 0.25s ease-out, background 0.16s ease-in"); let mut r: R_SortableListItemSortableListItemBase_PaddingDisplayAlignItems = R_SortableListItemSortableListItemBase_PaddingDisplayAlignItems { f_padding: Some(s0), f_display: Some(s1), f_alignItems: Some(s2), f_opacity: Some(s3), f_flexGrow: Some(s4), f_transition: Some(s5), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2, 3, 4, 5]), ..Default::default() }; std::rc::Rc::new(r) });
    let mut v_port_32 = crate::rt::Lv::of(adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?);
    let mut v_port_34 = crate::rt::Lv::of(adapters::port("framework.element", &[(adapters::port("@mui/icons-material/DragHandle.value.IcDrag", &[], "")?), V::Null], "")?);
    let mut v_port_35 = crate::rt::Lv::of(adapters::element(v_port_32.clone(), &[("ref", (if (truthy(&*v_fullDrag)) { V::Undef } else { v_drag.clone() })), ("style", obj_lit(vec![("cursor", crate::lit!("grab")), ("padding", n(6.0_f64))]))], &[v_port_34.clone()], "")?);
    let mut v_port_36 = crate::rt::Lv::of(adapters::port("@mui/material/Box.value.Box", &[], "")?);
    let mut v_r_37 = crate::rt::Lv::of(p_handleMouseMoveInDraggable_handleMouseMoveInDraggable(&[], &[v_noDragOnNodes.clone(), v_canDrag.clone(), v_setDisableDrag.clone()])?);
    if (truthy(&(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("showTitle")])], "schema.getIn")?))) {
        crate::rt::put_v(&mut *v_port_39, adapters::port("@mui/material/Typography.value.Typography", &[], "")?);
        crate::rt::put_v(&mut *v_port_40, adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], "schema.getIn")?);
        crate::rt::put_v(&mut *v_port_41, adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleComp")])], "schema.getIn")?);
        crate::rt::put_v(&mut *v_port_42, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_t_44, (adapters::element(v_port_39.clone(), &[("variant", (if (truthy(&*v_port_40)) { v_port_40.clone() } else { crate::lit!("subtitle1") })), ("component", (if (truthy(&*v_port_41)) { v_port_41.clone() } else { crate::lit!("p") })), ("gutterBottom", V::Bool(true))], &[v_port_42.clone()], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_44, V::Null);
    }
    let mut v_port_45 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("schema", v_schema.clone()), ("parentSchema", v_parentSchema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
    let mut v_port_46 = crate::rt::Lv::of(adapters::element(v_port_36.clone(), &[("style", obj_lit(vec![("flexGrow", n(1.0_f64))])), ("mx", n(1.0_f64)), ("my", n(2.0_f64)), ("onMouseMoveCapture", v_r_37.clone()), ("onMouseLeave", proc_value(p_SortableListItem_SortableListItemBase_lambda_190, vec![v_setDisableDrag.clone()], ""))], &[v_t_44.clone(), v_port_45.clone()], "")?);
    let mut v_port_47 = crate::rt::Lv::of(adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?);
    let mut v_prop_48 = crate::rt::Lv::of(proc_value(p_SortableListItem_SortableListItemBase_lambda_191, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""));
    let mut v_port_50 = crate::rt::Lv::of(adapters::port("framework.element", &[(adapters::port("@mui/icons-material/Delete.value.IcDelete", &[], "")?), V::Null], "")?);
    let mut v_port_51 = crate::rt::Lv::of(adapters::element(v_port_47.clone(), &[("style", obj_lit(vec![("padding", n(6.0_f64))])), ("onClick", v_prop_48.clone())], &[v_port_50.clone()], "")?);
    let mut v_port_52 = crate::rt::Lv::of(adapters::element(v_port_30.clone(), &[("variant", crate::lit!("outlined")), ("style", (match &t_prop_31 { Some(r) => r.to_v(), None => g_prop_31.clone() }))], &[v_port_35.clone(), v_port_46.clone(), v_port_51.clone()], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("ref", v_rr.clone()), ("data-item-id", v_id.clone()), ("style", obj_lit(vec![("flexBasis", crate::lit!("100%")), ("padding", n(3.0_f64)), ("margin", n(0.0_f64)), ("display", crate::lit!("flex"))]))], &[v_port_52.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SortableListItemBase (packages/material-dnd/src/WidgetsBase/SortableListItem/SortableListItem.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/SortableListItem/SortableListItem.tsx:17#SortableListItemBase
pub fn p_SortableListItem_SortableListItemBase(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_SortableListItem_SortableListItemBase(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_16 = crate::rt::Lv::undef();
    let mut v_t_29 = crate::rt::Lv::undef();
    let mut v_port_39 = crate::rt::Lv::undef();
    let mut v_port_40 = crate::rt::Lv::undef();
    let mut v_port_41 = crate::rt::Lv::undef();
    let mut v_port_42 = crate::rt::Lv::undef();
    let mut v_t_44 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("id"), &V::Null)?);
    let mut v_id = crate::rt::Lv::of((member_lit(v_arg_0, "id")?));
    let mut v_index = crate::rt::Lv::of((member_lit(v_arg_0, "index")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_fullDrag = crate::rt::Lv::of((member_lit(v_arg_0, "fullDrag")?));
    let mut v_itemType = crate::rt::Lv::of((member_lit(v_arg_0, "itemType")?));
    let mut v_dataKeys = crate::rt::Lv::of((member_lit(v_arg_0, "dataKeys")?));
    let mut v_scope = crate::rt::Lv::of((member_lit(v_arg_0, "scope")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_parentSchema = crate::rt::Lv::of((member_lit(v_arg_0, "parentSchema")?));
    let mut v_part_13 = crate::rt::Lv::of(member_lit(v_arg_0, "noDragOnNodes")?);
    if matches!(*v_part_13, V::Undef) {
        crate::rt::put_v(&mut *v_part_13, arr(vec![crate::lit!("INPUT")]));
    }
    let mut v_noDragOnNodes = crate::rt::Lv::of(v_part_13.clone());
    let mut v_refRoot = crate::rt::Lv::of((adapters::ref_cell(&[V::Null]) /* state.ref */?));
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_16, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_16, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("dragDrop"), crate::lit!("allowed")])], "schema?.getIn")?));
    }
    let mut v_allowedTypes = crate::rt::Lv::of(v_opt_16.clone());
    let mut v_r_18 = crate::rt::Lv::of(p_useDraggable_useDraggable(&[], &[obj_lit(vec![("item", ((adapters::derived(&[proc_value(p_SortableListItem_SortableListItemBase_lambda_189, vec![v_itemType.clone(), v_id.clone(), v_dataKeys.clone(), v_index.clone()], ""), arr(vec![v_itemType.clone(), v_id.clone(), v_dataKeys.clone(), v_index.clone()])]) /* state.derived */?))), ("allowedTypes", v_allowedTypes.clone()), ("scope", v_scope.clone()), ("refRoot", v_refRoot.clone())])])?);
    let mut v_check_19 = crate::rt::Lv::of(destructure(&*v_r_18, &crate::lit!("drop"), &V::Null)?);
    let mut v_drop = crate::rt::Lv::of((member_lit(&*v_r_18, "drop")?));
    let mut v_preview = crate::rt::Lv::of((member_lit(&*v_r_18, "preview")?));
    let mut v_drag = crate::rt::Lv::of((member_lit(&*v_r_18, "drag")?));
    let mut v_isDragging = crate::rt::Lv::of((member_lit(&*v_r_18, "isDragging")?));
    let mut v_setDisableDrag = crate::rt::Lv::of((member_lit(&*v_r_18, "setDisableDrag")?));
    let mut v_canDrag = crate::rt::Lv::of((member_lit(&*v_r_18, "canDrag")?));
    let mut v_called_26 = crate::rt::Lv::of(call_text(&*v_drop, &[(call_text(&*v_preview, &[v_refRoot.clone()], "preview")?)], "drop")?);
    if (truthy(&*v_fullDrag)) {
        crate::rt::put_v(&mut *v_t_29, (call_text(&*v_drag, &[v_refRoot.clone()], "drag")?));
    } else {
        crate::rt::put_v(&mut *v_t_29, v_refRoot.clone());
    }
    let mut v_rr = crate::rt::Lv::of(v_t_29.clone());
    let mut v_port_30 = crate::rt::Lv::of(adapters::port("@mui/material/Paper.value.Paper", &[], "")?);
    let mut v_prop_31 = crate::rt::Lv::of(obj_lit(vec![("padding", n(6.0_f64)), ("display", crate::lit!("flex")), ("alignItems", crate::lit!("center")), ("opacity", (if (truthy(&*v_isDragging)) { n(0.4_f64) } else { n(1.0_f64) })), ("flexGrow", n(1.0_f64)), ("transition", crate::lit!("opacity 0.25s ease-out, background 0.16s ease-in"))]));
    let mut v_port_32 = crate::rt::Lv::of(adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?);
    let mut v_port_34 = crate::rt::Lv::of(adapters::port("framework.element", &[(adapters::port("@mui/icons-material/DragHandle.value.IcDrag", &[], "")?), V::Null], "")?);
    let mut v_port_35 = crate::rt::Lv::of(adapters::element(v_port_32.clone(), &[("ref", (if (truthy(&*v_fullDrag)) { V::Undef } else { v_drag.clone() })), ("style", obj_lit(vec![("cursor", crate::lit!("grab")), ("padding", n(6.0_f64))]))], &[v_port_34.clone()], "")?);
    let mut v_port_36 = crate::rt::Lv::of(adapters::port("@mui/material/Box.value.Box", &[], "")?);
    let mut v_r_37 = crate::rt::Lv::of(p_handleMouseMoveInDraggable_handleMouseMoveInDraggable(&[], &[v_noDragOnNodes.clone(), v_canDrag.clone(), v_setDisableDrag.clone()])?);
    if (truthy(&(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("showTitle")])], "schema.getIn")?))) {
        crate::rt::put_v(&mut *v_port_39, adapters::port("@mui/material/Typography.value.Typography", &[], "")?);
        crate::rt::put_v(&mut *v_port_40, adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleVariant")])], "schema.getIn")?);
        crate::rt::put_v(&mut *v_port_41, adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("titleComp")])], "schema.getIn")?);
        crate::rt::put_v(&mut *v_port_42, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_t_44, (adapters::element(v_port_39.clone(), &[("variant", (if (truthy(&*v_port_40)) { v_port_40.clone() } else { crate::lit!("subtitle1") })), ("component", (if (truthy(&*v_port_41)) { v_port_41.clone() } else { crate::lit!("p") })), ("gutterBottom", V::Bool(true))], &[v_port_42.clone()], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_44, V::Null);
    }
    let mut v_port_45 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("schema", v_schema.clone()), ("parentSchema", v_parentSchema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
    let mut v_port_46 = crate::rt::Lv::of(adapters::element(v_port_36.clone(), &[("style", obj_lit(vec![("flexGrow", n(1.0_f64))])), ("mx", n(1.0_f64)), ("my", n(2.0_f64)), ("onMouseMoveCapture", v_r_37.clone()), ("onMouseLeave", proc_value(p_SortableListItem_SortableListItemBase_lambda_190, vec![v_setDisableDrag.clone()], ""))], &[v_t_44.clone(), v_port_45.clone()], "")?);
    let mut v_port_47 = crate::rt::Lv::of(adapters::port("@mui/material/IconButton.value.IconButton", &[], "")?);
    let mut v_prop_48 = crate::rt::Lv::of(proc_value(p_SortableListItem_SortableListItemBase_lambda_191, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""));
    let mut v_port_50 = crate::rt::Lv::of(adapters::port("framework.element", &[(adapters::port("@mui/icons-material/Delete.value.IcDelete", &[], "")?), V::Null], "")?);
    let mut v_port_51 = crate::rt::Lv::of(adapters::element(v_port_47.clone(), &[("style", obj_lit(vec![("padding", n(6.0_f64))])), ("onClick", v_prop_48.clone())], &[v_port_50.clone()], "")?);
    let mut v_port_52 = crate::rt::Lv::of(adapters::element(v_port_30.clone(), &[("variant", crate::lit!("outlined")), ("style", v_prop_31.clone())], &[v_port_35.clone(), v_port_46.clone(), v_port_51.clone()], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("ref", v_rr.clone()), ("data-item-id", v_id.clone()), ("style", obj_lit(vec![("flexBasis", crate::lit!("100%")), ("padding", n(3.0_f64)), ("margin", n(0.0_f64)), ("display", crate::lit!("flex"))]))], &[v_port_52.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortableListItem (made once)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/SortableListItem/SortableListItem.tsx:135#SortableListItem (made once)
pub fn p_SortableListItem_SortableListItem_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("SortableListItem_SortableListItem_value"))?) {
        return Ok(property(&v_app, &crate::lit!("SortableListItem_SortableListItem_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_1, p_memo_memo(&[], &[declared_value(crate::rt::with_typed(proc_value(p_SortableListItem_SortableListItemBase, vec![], "SortableListItemBase"), 2209869151, t_SortableListItem_SortableListItemBase as usize), p_SortableListItem_SortableListItemBase as ProcFn)])?);
        let _ = put(&v_app, &crate::lit!("SortableListItem_SortableListItem_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("SortableListItem_SortableListItem_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DndBlocksRenderer_DndBlocksRendererBase_lambda_172 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DndBlocksRenderer_DndBlocksRendererBase_lambda_172(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DndBlocksRenderer_DndBlocksRendererBase_lambda_172(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_value = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_blocks = V::Undef;
    let v_blocks: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_blocks) };
    let mut v_opt_3 = crate::rt::Lv::undef();
    let mut v_opt_5 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::is_list_of(&v_value)?))) {
        return Ok(arr(vec![]));
    } else {
        if ((strict_eq(&v_value, &V::Null)) || matches!(v_value, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_3, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_3, (adapters::lib_method("immutable.map", &[v_value.clone(), proc_value(p_DndBlocksRenderer_DndBlocksRendererBase_lambda_172_lambda_286, vec![v_storeKeys.clone(), v_blocks.clone()], "")], "value?.map")?));
        }
        if ((strict_eq(&v_value, &V::Null)) || matches!(v_value, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_5, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_5, (adapters::lib_method("immutable.toArray", &[v_opt_3.clone()], "")?));
        }
        return Ok(v_opt_5.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DndBlocksRenderer_DndBlocksRendererBase_lambda_172 (packages/material-dnd/src/DndBlocksRenderer/DndBlocksRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DndBlocksRenderer/DndBlocksRenderer.tsx:46#DndBlocksRenderer_DndBlocksRendererBase_lambda_172
pub fn p_DndBlocksRenderer_DndBlocksRendererBase_lambda_172(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut v_value = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_blocks = V::Undef;
    let v_blocks: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_blocks) };
    let mut v_opt_3 = crate::rt::Lv::undef();
    let mut v_opt_5 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::is_list_of(&v_value)?))) {
        return Ok(arr(vec![]));
    } else {
        if ((strict_eq(&v_value, &V::Null)) || matches!(v_value, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_3, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_3, (adapters::lib_method("immutable.map", &[v_value.clone(), proc_value(p_DndBlocksRenderer_DndBlocksRendererBase_lambda_172_lambda_286, vec![v_storeKeys.clone(), v_blocks.clone()], "")], "value?.map")?));
        }
        if ((strict_eq(&v_value, &V::Null)) || matches!(v_value, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_5, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_5, (adapters::lib_method("immutable.toArray", &[v_opt_3.clone()], "")?));
        }
        return Ok(v_opt_5.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DndListRenderer_DndListRendererBase_lambda_173 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DndListRenderer_DndListRendererBase_lambda_173(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DndListRenderer_DndListRendererBase_lambda_173(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_val: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_j: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_storeKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_value) };
    let mut ao_h_idKey = V::Undef;
    let v_idKey: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_idKey) };
    let mut ao_h_Item = V::Undef;
    let v_Item: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_Item) };
    let mut ao_h_scoped = V::Undef;
    let v_scoped: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_scoped) };
    let mut ao_h_itemType = V::Undef;
    let v_itemType: &V = if bound.is_empty() { args.get(7).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_itemType) };
    let mut ao_h_itemsSchema = V::Undef;
    let v_itemsSchema: &V = if bound.is_empty() { args.get(8).unwrap_or(&ao_undef) } else { bound_lent(bound, 6, &mut ao_h_itemsSchema) };
    let mut ao_h_parentSchema = V::Undef;
    let v_parentSchema: &V = if bound.is_empty() { args.get(9).unwrap_or(&ao_undef) } else { bound_lent(bound, 7, &mut ao_h_parentSchema) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(10).unwrap_or(&ao_undef) } else { bound_lent(bound, 8, &mut ao_h_onChange) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(11).unwrap_or(&ao_undef) } else { bound_lent(bound, 9, &mut ao_h_required) };
    let mut v_opt_5 = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_itemCount = crate::rt::Lv::undef();
    let mut v_blockId = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::of(not(&V::Bool(truthy(&(adapters::port("immutable.OrderedMap.isOrderedMap", &[v_val.clone()], "OrderedMap.isOrderedMap")?)))));
    if truthy(&*v_t_3) {
        crate::rt::put_v(&mut *v_t_3, not(&V::Bool(truthy(&(adapters::is_map_of(&v_val)?)))));
    }
    if (truthy(&*v_t_3)) {
        if ((strict_eq(&v_storeKeys, &V::Null)) || matches!(v_storeKeys, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_5, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_5, (adapters::lib_method("immutable.toJS", &[v_storeKeys.clone()], "storeKeys?.toJS")?));
        }
        crate::rt::put_v(&mut *v_port_6, adapters::port("js.console.error", &[crate::lit!("Detected non-object in DndListRenderer, atm. only objects are supported as list elements."), v_opt_5.clone()], "console.error")?);
        return Ok(V::Null);
    } else {
        crate::rt::put_v(&mut *v_itemCount, (adapters::port("immutable.size", &[v_value.clone()], "")?));
        crate::rt::put_v(&mut *v_blockId, (adapters::im_get(&v_val, &v_idKey, "val.get")?));
        crate::rt::put_v(&mut *v_port_9, adapters::lib_method("immutable.push", &[v_storeKeys.clone(), v_j.clone()], "storeKeys.push")?);
        return Ok((adapters::element(v_Item.clone(), &[("key", v_blockId.clone()), ("id", v_blockId.clone()), ("isLast", (match (&v_j, &*v_itemCount,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) >= ((*scalar_1) - 1.0_f64))), _ => compare("ge", &v_j, &arith("sub", &*v_itemCount, &n(1.0_f64))?)? })), ("isFirst", (match (&v_j,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) == 0.0_f64)), _ => V::Bool(strict_eq(&v_j, &n(0.0_f64))) })), ("index", v_j.clone()), ("dataKeys", v_storeKeys.clone()), ("scope", v_scoped.clone()), ("itemType", v_itemType.clone()), ("storeKeys", v_port_9.clone()), ("schema", v_itemsSchema.clone()), ("parentSchema", v_parentSchema.clone()), ("onChange", v_onChange.clone()), ("required", v_required.clone())], &[], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DndListRenderer_DndListRendererBase_lambda_173 (packages/material-dnd/src/DndListRenderer/DndListRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DndListRenderer/DndListRenderer.tsx:59#DndListRenderer_DndListRendererBase_lambda_173
pub fn p_DndListRenderer_DndListRendererBase_lambda_173(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_val: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_j: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_storeKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_value) };
    let mut ao_h_idKey = V::Undef;
    let v_idKey: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_idKey) };
    let mut ao_h_Item = V::Undef;
    let v_Item: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_Item) };
    let mut ao_h_scoped = V::Undef;
    let v_scoped: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_scoped) };
    let mut ao_h_itemType = V::Undef;
    let v_itemType: &V = if bound.is_empty() { args.get(7).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_itemType) };
    let mut ao_h_itemsSchema = V::Undef;
    let v_itemsSchema: &V = if bound.is_empty() { args.get(8).unwrap_or(&ao_undef) } else { bound_lent(bound, 6, &mut ao_h_itemsSchema) };
    let mut ao_h_parentSchema = V::Undef;
    let v_parentSchema: &V = if bound.is_empty() { args.get(9).unwrap_or(&ao_undef) } else { bound_lent(bound, 7, &mut ao_h_parentSchema) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(10).unwrap_or(&ao_undef) } else { bound_lent(bound, 8, &mut ao_h_onChange) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(11).unwrap_or(&ao_undef) } else { bound_lent(bound, 9, &mut ao_h_required) };
    let mut v_opt_5 = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_itemCount = crate::rt::Lv::undef();
    let mut v_blockId = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::of(not(&V::Bool(truthy(&(adapters::port("immutable.OrderedMap.isOrderedMap", &[v_val.clone()], "OrderedMap.isOrderedMap")?)))));
    if truthy(&*v_t_3) {
        crate::rt::put_v(&mut *v_t_3, not(&V::Bool(truthy(&(adapters::is_map_of(&v_val)?)))));
    }
    if (truthy(&*v_t_3)) {
        if ((strict_eq(&v_storeKeys, &V::Null)) || matches!(v_storeKeys, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_5, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_5, (adapters::lib_method("immutable.toJS", &[v_storeKeys.clone()], "storeKeys?.toJS")?));
        }
        crate::rt::put_v(&mut *v_port_6, adapters::port("js.console.error", &[crate::lit!("Detected non-object in DndListRenderer, atm. only objects are supported as list elements."), v_opt_5.clone()], "console.error")?);
        return Ok(V::Null);
    } else {
        crate::rt::put_v(&mut *v_itemCount, (adapters::port("immutable.size", &[v_value.clone()], "")?));
        crate::rt::put_v(&mut *v_blockId, (adapters::im_get(&v_val, &v_idKey, "val.get")?));
        crate::rt::put_v(&mut *v_port_9, adapters::lib_method("immutable.push", &[v_storeKeys.clone(), v_j.clone()], "storeKeys.push")?);
        return Ok((adapters::element(v_Item.clone(), &[("key", v_blockId.clone()), ("id", v_blockId.clone()), ("isLast", (match (&v_j, &*v_itemCount,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) >= ((*scalar_1) - 1.0_f64))), _ => compare("ge", &v_j, &arith("sub", &*v_itemCount, &n(1.0_f64))?)? })), ("isFirst", (match (&v_j,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) == 0.0_f64)), _ => V::Bool(strict_eq(&v_j, &n(0.0_f64))) })), ("index", v_j.clone()), ("dataKeys", v_storeKeys.clone()), ("scope", v_scoped.clone()), ("itemType", v_itemType.clone()), ("storeKeys", v_port_9.clone()), ("schema", v_itemsSchema.clone()), ("parentSchema", v_parentSchema.clone()), ("onChange", v_onChange.clone()), ("required", v_required.clone())], &[], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DragDropBlockProvider_DragDropBlockProvider_lambda_174 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DragDropBlockProvider_DragDropBlockProvider_lambda_174(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DragDropBlockProvider_DragDropBlockProvider_lambda_174(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_blocks = V::Undef;
    let v_blocks: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_blocks) };
    return Ok(obj_lit(vec![("blocks", (method_call(&v_blocks, &crate::lit!("reduce"), &[crate::rt::with_typed(proc_value(p_DragDropBlockProvider_DragDropBlockProvider_lambda_174_lambda_287, vec![], ""), 591552515, t_DragDropBlockProvider_DragDropBlockProvider_lambda_174_lambda_287 as usize), obj(vec![])], false, false, "blocks.reduce")?))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DragDropBlockProvider_DragDropBlockProvider_lambda_174 (packages/material-dnd/src/DragDropBlockProvider/DragDropBlockProvider.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DragDropBlockProvider/DragDropBlockProvider.tsx:36#DragDropBlockProvider_DragDropBlockProvider_lambda_174
pub fn p_DragDropBlockProvider_DragDropBlockProvider_lambda_174(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_blocks = V::Undef;
    let v_blocks: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_blocks) };
    return Ok(obj_lit(vec![("blocks", (method_call(&v_blocks, &crate::lit!("reduce"), &[crate::rt::with_typed(proc_value(p_DragDropBlockProvider_DragDropBlockProvider_lambda_174_lambda_287, vec![], ""), 591552515, t_DragDropBlockProvider_DragDropBlockProvider_lambda_174_lambda_287 as usize), obj(vec![])], false, false, "blocks.reduce")?))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DragDropBlockSelector_DragDropBlockSelector_lambda_175 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DragDropBlockSelector_DragDropBlockSelector_lambda_175(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DragDropBlockSelector_DragDropBlockSelector_lambda_175(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_onSelect = V::Undef;
    let v_onSelect: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onSelect) };
    let mut ao_h_blocks = V::Undef;
    let v_blocks: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_blocks) };
    let mut ao_h_blockId = V::Undef;
    let v_blockId: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_blockId) };
    return Ok((call_text(&v_onSelect, &[member(&v_blocks, &v_blockId)?], "onSelect")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DragDropBlockSelector_DragDropBlockSelector_lambda_175 (packages/material-dnd/src/DragDropBlockSelector/DragDropBlockSelector.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DragDropBlockSelector/DragDropBlockSelector.tsx:16#DragDropBlockSelector_DragDropBlockSelector_lambda_175
pub fn p_DragDropBlockSelector_DragDropBlockSelector_lambda_175(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_onSelect = V::Undef;
    let v_onSelect: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onSelect) };
    let mut ao_h_blocks = V::Undef;
    let v_blocks: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_blocks) };
    let mut ao_h_blockId = V::Undef;
    let v_blockId: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_blockId) };
    return Ok((call_text(&v_onSelect, &[member(&v_blocks, &v_blockId)?], "onSelect")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of handleMouseMoveInDraggable_handleMouseMoveInDraggable_lambda_176 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_handleMouseMoveInDraggable_handleMouseMoveInDraggable_lambda_176(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_handleMouseMoveInDraggable_handleMouseMoveInDraggable_lambda_176(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_noDragOnNodes = V::Undef;
    let v_noDragOnNodes: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_noDragOnNodes) };
    let mut ao_h_canDrag = V::Undef;
    let v_canDrag: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_canDrag) };
    let mut ao_h_setDisableDrag = V::Undef;
    let v_setDisableDrag: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_setDisableDrag) };
    let mut v_called_2 = crate::rt::Lv::undef();
    let mut v_called_3 = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    if (!(truthy(&v_noDragOnNodes)) || (strict_eq(&member_lit(&v_noDragOnNodes, "length")?, &n(0.0_f64)))) {
        return Ok(V::Undef);
    } else {
        if (strict_eq(&(method_call(&v_noDragOnNodes, &crate::lit!("indexOf"), &[member_lit(&member_lit(&v_e, "target")?, "nodeName")?], false, false, "noDragOnNodes.indexOf")?), &n(-1.0_f64))) {
            if !(truthy(&v_canDrag)) {
                crate::rt::put_v(&mut *v_called_2, call_text(&v_setDisableDrag, &[V::Bool(false)], "setDisableDrag")?);
            }
            return Ok(V::Undef);
        } else {
            crate::rt::put_v(&mut *v_called_3, method_call(&v_e, &crate::lit!("stopPropagation"), &[], false, false, "e.stopPropagation")?);
            if (truthy(&v_canDrag)) {
                crate::rt::put_v(&mut *v_called_4, call_text(&v_setDisableDrag, &[V::Bool(true)], "setDisableDrag")?);
            }
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// handleMouseMoveInDraggable_handleMouseMoveInDraggable_lambda_176 (packages/material-dnd/src/handleMouseMoveInDraggable/handleMouseMoveInDraggable.ts)
/// @origin @ui-schema/material-dnd@0.0.0/handleMouseMoveInDraggable/handleMouseMoveInDraggable.ts:8#handleMouseMoveInDraggable_handleMouseMoveInDraggable_lambda_176
pub fn p_handleMouseMoveInDraggable_handleMouseMoveInDraggable_lambda_176(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_noDragOnNodes = V::Undef;
    let v_noDragOnNodes: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_noDragOnNodes) };
    let mut ao_h_canDrag = V::Undef;
    let v_canDrag: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_canDrag) };
    let mut ao_h_setDisableDrag = V::Undef;
    let v_setDisableDrag: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_setDisableDrag) };
    let mut v_called_2 = crate::rt::Lv::undef();
    let mut v_called_3 = crate::rt::Lv::undef();
    let mut v_called_4 = crate::rt::Lv::undef();
    if (!(truthy(&v_noDragOnNodes)) || (strict_eq(&member_lit(&v_noDragOnNodes, "length")?, &n(0.0_f64)))) {
        return Ok(V::Undef);
    } else {
        if (strict_eq(&(method_call(&v_noDragOnNodes, &crate::lit!("indexOf"), &[member_lit(&member_lit(&v_e, "target")?, "nodeName")?], false, false, "noDragOnNodes.indexOf")?), &n(-1.0_f64))) {
            if !(truthy(&v_canDrag)) {
                crate::rt::put_v(&mut *v_called_2, call_text(&v_setDisableDrag, &[V::Bool(false)], "setDisableDrag")?);
            }
            return Ok(V::Undef);
        } else {
            crate::rt::put_v(&mut *v_called_3, method_call(&v_e, &crate::lit!("stopPropagation"), &[], false, false, "e.stopPropagation")?);
            if (truthy(&v_canDrag)) {
                crate::rt::put_v(&mut *v_called_4, call_text(&v_setDisableDrag, &[V::Bool(true)], "setDisableDrag")?);
            }
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of injectBlock_injectBlock_lambda_177 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_injectBlock_injectBlock_lambda_177(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_injectBlock_injectBlock_lambda_177(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_p: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_Component = V::Undef;
    let v_Component: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_Component) };
    let mut v_opt_8 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_r_1 = crate::rt::Lv::of(p_DragDropBlockProvider_useBlocks(&[], &[])?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_r_1, &crate::lit!("blocks"), &V::Null)?);
    let mut v_blocks = crate::rt::Lv::of((member_lit(&*v_r_1, "blocks")?));
    let mut v_r_4 = crate::rt::Lv::of(p_UIStoreProvider_useUIStore(&[], &[])?);
    let mut v_check_5 = crate::rt::Lv::of(destructure(&*v_r_4, &crate::lit!("store"), &V::Null)?);
    let mut v_store = crate::rt::Lv::of((member_lit(&*v_r_4, "store")?));
    if ((strict_eq(&*v_store, &V::Null)) || matches!(*v_store, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_8, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_8, (method_call(&*v_store, &crate::lit!("extractValues"), &[member_lit(&v_p, "storeKeys")?], true, false, "store?.extractValues")?));
    }
    let mut v_val = crate::rt::Lv::of(v_opt_8.clone());
    let mut v_storeKeys = crate::rt::Lv::of(member_lit(&v_p, "storeKeys")?);
    let mut v_block = crate::rt::Lv::of((adapters::derived(&[proc_value(p_injectBlock_injectBlock_lambda_177_lambda_288, vec![v_val.clone(), v_storeKeys.clone(), v_blocks.clone()], ""), arr(vec![v_val.clone(), v_blocks.clone(), v_storeKeys.clone()])]) /* state.derived */?));
    if (truthy(&*v_store)) {
        crate::rt::put_v(&mut *v_t_11, (adapters::port("framework.element", &[v_Component.clone(), merge_then(&[v_p.clone()], vec![("block", (if ((strict_eq(&*v_block, &V::Null)) || matches!(*v_block, V::Undef)) { V::Undef } else { member_lit(&*v_block, "block")? })), ("blockId", (if ((strict_eq(&*v_block, &V::Null)) || matches!(*v_block, V::Undef)) { V::Undef } else { member_lit(&*v_block, "id")? }))])?], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_11, V::Null);
    }
    return Ok(v_t_11.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// injectBlock_injectBlock_lambda_177 (packages/material-dnd/src/injectBlock/injectBlock.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/injectBlock/injectBlock.tsx:16#injectBlock_injectBlock_lambda_177
pub fn p_injectBlock_injectBlock_lambda_177(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_p: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_Component = V::Undef;
    let v_Component: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_Component) };
    let mut v_opt_8 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    let mut v_r_1 = crate::rt::Lv::of(p_DragDropBlockProvider_useBlocks(&[], &[])?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_r_1, &crate::lit!("blocks"), &V::Null)?);
    let mut v_blocks = crate::rt::Lv::of((member_lit(&*v_r_1, "blocks")?));
    let mut v_r_4 = crate::rt::Lv::of(p_UIStoreProvider_useUIStore(&[], &[])?);
    let mut v_check_5 = crate::rt::Lv::of(destructure(&*v_r_4, &crate::lit!("store"), &V::Null)?);
    let mut v_store = crate::rt::Lv::of((member_lit(&*v_r_4, "store")?));
    if ((strict_eq(&*v_store, &V::Null)) || matches!(*v_store, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_8, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_8, (method_call(&*v_store, &crate::lit!("extractValues"), &[member_lit(&v_p, "storeKeys")?], true, false, "store?.extractValues")?));
    }
    let mut v_val = crate::rt::Lv::of(v_opt_8.clone());
    let mut v_storeKeys = crate::rt::Lv::of(member_lit(&v_p, "storeKeys")?);
    let mut v_block = crate::rt::Lv::of((adapters::derived(&[proc_value(p_injectBlock_injectBlock_lambda_177_lambda_288, vec![v_val.clone(), v_storeKeys.clone(), v_blocks.clone()], ""), arr(vec![v_val.clone(), v_blocks.clone(), v_storeKeys.clone()])]) /* state.derived */?));
    if (truthy(&*v_store)) {
        crate::rt::put_v(&mut *v_t_11, (adapters::port("framework.element", &[v_Component.clone(), merge_then(&[v_p.clone()], vec![("block", (if ((strict_eq(&*v_block, &V::Null)) || matches!(*v_block, V::Undef)) { V::Undef } else { member_lit(&*v_block, "block")? })), ("blockId", (if ((strict_eq(&*v_block, &V::Null)) || matches!(*v_block, V::Undef)) { V::Undef } else { member_lit(&*v_block, "id")? }))])?], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_11, V::Null);
    }
    return Ok(v_t_11.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useOnDirectedMove_useOnDirectedMove_lambda_178 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useOnDirectedMove_useOnDirectedMove_lambda_178(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useOnDirectedMove_useOnDirectedMove_lambda_178(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_onIntent = V::Undef;
    let v_onIntent: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onIntent) };
    let mut ao_h_lastMergeTag = V::Undef;
    let v_lastMergeTag: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_lastMergeTag) };
    let mut ao_h_debug = V::Undef;
    let v_debug: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_debug) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_onChange) };
    return Ok((call_text(&v_onIntent, &[proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289, vec![v_lastMergeTag.clone(), v_debug.clone(), v_onChange.clone()], "")], "onIntent")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useOnDirectedMove_useOnDirectedMove_lambda_178 (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:22#useOnDirectedMove_useOnDirectedMove_lambda_178
pub fn p_useOnDirectedMove_useOnDirectedMove_lambda_178(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_onIntent = V::Undef;
    let v_onIntent: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onIntent) };
    let mut ao_h_lastMergeTag = V::Undef;
    let v_lastMergeTag: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_lastMergeTag) };
    let mut ao_h_debug = V::Undef;
    let v_debug: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_debug) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_onChange) };
    return Ok((call_text(&v_onIntent, &[proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289, vec![v_lastMergeTag.clone(), v_debug.clone(), v_onChange.clone()], "")], "onIntent")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DragDropArea_DragDropAreaBase_lambda_179 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DragDropArea_DragDropAreaBase_lambda_179(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DragDropArea_DragDropAreaBase_lambda_179(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_setShowSelector = V::Undef;
    let v_setShowSelector: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setShowSelector) };
    return Ok((call_text(&v_setShowSelector, &[V::Bool(false)], "setShowSelector")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DragDropArea_DragDropAreaBase_lambda_179 (packages/material-dnd/src/Widgets/DragDropArea/DragDropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DragDropArea/DragDropArea.tsx:59#DragDropArea_DragDropAreaBase_lambda_179
pub fn p_DragDropArea_DragDropAreaBase_lambda_179(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_setShowSelector = V::Undef;
    let v_setShowSelector: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setShowSelector) };
    return Ok((call_text(&v_setShowSelector, &[V::Bool(false)], "setShowSelector")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DragDropArea_DragDropAreaBase_lambda_180 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DragDropArea_DragDropAreaBase_lambda_180(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DragDropArea_DragDropAreaBase_lambda_180(bound, a_0)); }
    let v_block: &V = a_0;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = bound_lent(bound, 0, &mut ao_h_onChange);
    let mut ao_h_storeKeysList = V::Undef;
    let v_storeKeysList: &V = bound_lent(bound, 1, &mut ao_h_storeKeysList);
    let mut t_map_4: Option<std::rc::Rc<R_DragDropAreaDragDropAreaBase>> = None;
    let mut g_map_4 = crate::rt::Lv::undef();
    let mut t_map_7: Option<std::rc::Rc<R_DragDropAreaDragDropAreaBase>> = None;
    let mut g_map_7 = crate::rt::Lv::undef();
    let mut v_key_2 = crate::rt::Lv::of(property_key(&member_lit(&v_block, "idKey")?)?);
    let mut v_r_3 = crate::rt::Lv::of(p_genId_genId(&[], &[V::Undef, V::Undef])?);
    t_map_4 = Some({ let mut r: R_DragDropAreaDragDropAreaBase = R_DragDropAreaDragDropAreaBase { ..Default::default() }; std::rc::Rc::new(r) });
    let _ = put(&(match &t_map_4 { Some(r) => r.to_v(), None => g_map_4.clone() }), &*v_key_2, v_r_3.clone()).map(|_| V::Null)?;
    let mut v_key_5 = crate::rt::Lv::of(property_key(&member_lit(&v_block, "typeKey")?)?);
    let mut v_field_6 = crate::rt::Lv::of(member_lit(&v_block, "type")?);
    t_map_7 = Some({ let mut r: R_DragDropAreaDragDropAreaBase = R_DragDropAreaDragDropAreaBase { ..Default::default() }; std::rc::Rc::new(r) });
    let _ = put(&(match &t_map_7 { Some(r) => r.to_v(), None => g_map_7.clone() }), &*v_key_5, v_field_6.clone()).map(|_| V::Null)?;
    let mut v_port_8 = crate::rt::Lv::of(adapters::port("immutable.OrderedMap", &[merge_list(&[(match &t_map_4 { Some(r) => r.to_v(), None => g_map_4.clone() }), (match &t_map_7 { Some(r) => r.to_v(), None => g_map_7.clone() })])?], "OrderedMap")?);
    return Ok(((match crate::rt::typed_entry(&v_onChange, 4124473496) { Some((e, b)) => { let t: fn(&[V], &std::rc::Rc<R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &std::rc::Rc<R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue>) -> R>(e) }; t(b, &{ let s0 = v_storeKeysList.clone(); let s1 = crate::lit!("list-item-add"); let s2 = v_port_8.clone(); let mut r: R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue = R_DragDropAreaDragDropAreaBase_StoreKeysTypeItemValue { f_storeKeys: Some(s0), f_type: Some(s1), f_itemValue: Some(s2), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2]), ..Default::default() }; std::rc::Rc::new(r) }) } None => (match crate::rt::typed_entry(&v_onChange, 2876370679) { Some((e, b)) => { let t: fn(&[V]) -> R = unsafe { std::mem::transmute::<usize, fn(&[V]) -> R>(e) }; t(b) } None => call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeysList.clone()), ("type", crate::lit!("list-item-add")), ("itemValue", v_port_8.clone())])], "onChange") }) })?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DragDropArea_DragDropAreaBase_lambda_180 (packages/material-dnd/src/Widgets/DragDropArea/DragDropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DragDropArea/DragDropArea.tsx:62#DragDropArea_DragDropAreaBase_lambda_180
pub fn p_DragDropArea_DragDropAreaBase_lambda_180(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_DragDropArea_DragDropAreaBase_lambda_180(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_block: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeysList = V::Undef;
    let v_storeKeysList: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeysList) };
    let mut v_key_2 = crate::rt::Lv::of(property_key(&member_lit(&v_block, "idKey")?)?);
    let mut v_r_3 = crate::rt::Lv::of(p_genId_genId(&[], &[V::Undef, V::Undef])?);
    let mut v_map_4 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_map_4, &*v_key_2, v_r_3.clone()).map(|_| V::Null)?;
    let mut v_key_5 = crate::rt::Lv::of(property_key(&member_lit(&v_block, "typeKey")?)?);
    let mut v_field_6 = crate::rt::Lv::of(member_lit(&v_block, "type")?);
    let mut v_map_7 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_map_7, &*v_key_5, v_field_6.clone()).map(|_| V::Null)?;
    let mut v_port_8 = crate::rt::Lv::of(adapters::port("immutable.OrderedMap", &[merge_list(&[v_map_4.clone(), v_map_7.clone()])?], "OrderedMap")?);
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeysList.clone()), ("type", crate::lit!("list-item-add")), ("itemValue", v_port_8.clone())])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DragDropArea_DragDropAreaBase_lambda_181 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DragDropArea_DragDropAreaBase_lambda_181(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DragDropArea_DragDropAreaBase_lambda_181(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_setShowSelector = V::Undef;
    let v_setShowSelector: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setShowSelector) };
    return Ok((call_text(&v_setShowSelector, &[crate::rt::with_typed(proc_value(p_DragDropArea_DragDropAreaBase_lambda_181_lambda_290, vec![], ""), 2209869151, t_DragDropArea_DragDropAreaBase_lambda_181_lambda_290 as usize)], "setShowSelector")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DragDropArea_DragDropAreaBase_lambda_181 (packages/material-dnd/src/Widgets/DragDropArea/DragDropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DragDropArea/DragDropArea.tsx:76#DragDropArea_DragDropAreaBase_lambda_181
pub fn p_DragDropArea_DragDropAreaBase_lambda_181(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_setShowSelector = V::Undef;
    let v_setShowSelector: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setShowSelector) };
    return Ok((call_text(&v_setShowSelector, &[crate::rt::with_typed(proc_value(p_DragDropArea_DragDropAreaBase_lambda_181_lambda_290, vec![], ""), 2209869151, t_DragDropArea_DragDropAreaBase_lambda_181_lambda_290 as usize)], "setShowSelector")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DropArea_DropAreaBase_lambda_182 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DropArea_DropAreaBase_lambda_182(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DropArea_DropAreaBase_lambda_182(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_setShowSelector = V::Undef;
    let v_setShowSelector: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setShowSelector) };
    return Ok((call_text(&v_setShowSelector, &[V::Bool(false)], "setShowSelector")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DropArea_DropAreaBase_lambda_182 (packages/material-dnd/src/Widgets/DropArea/DropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DropArea/DropArea.tsx:54#DropArea_DropAreaBase_lambda_182
pub fn p_DropArea_DropAreaBase_lambda_182(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_setShowSelector = V::Undef;
    let v_setShowSelector: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setShowSelector) };
    return Ok((call_text(&v_setShowSelector, &[V::Bool(false)], "setShowSelector")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DropArea_DropAreaBase_lambda_183 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DropArea_DropAreaBase_lambda_183(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DropArea_DropAreaBase_lambda_183(bound, a_0)); }
    let v_block: &V = a_0;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = bound_lent(bound, 0, &mut ao_h_onChange);
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = bound_lent(bound, 1, &mut ao_h_storeKeys);
    let mut t_map_4: Option<std::rc::Rc<R_DropAreaDropAreaBase>> = None;
    let mut g_map_4 = crate::rt::Lv::undef();
    let mut t_map_7: Option<std::rc::Rc<R_DropAreaDropAreaBase>> = None;
    let mut g_map_7 = crate::rt::Lv::undef();
    let mut v_key_2 = crate::rt::Lv::of(property_key(&member_lit(&v_block, "idKey")?)?);
    let mut v_r_3 = crate::rt::Lv::of(p_genId_genId(&[], &[V::Undef, V::Undef])?);
    t_map_4 = Some({ let mut r: R_DropAreaDropAreaBase = R_DropAreaDropAreaBase { ..Default::default() }; std::rc::Rc::new(r) });
    let _ = put(&(match &t_map_4 { Some(r) => r.to_v(), None => g_map_4.clone() }), &*v_key_2, v_r_3.clone()).map(|_| V::Null)?;
    let mut v_key_5 = crate::rt::Lv::of(property_key(&member_lit(&v_block, "typeKey")?)?);
    let mut v_field_6 = crate::rt::Lv::of(member_lit(&v_block, "type")?);
    t_map_7 = Some({ let mut r: R_DropAreaDropAreaBase = R_DropAreaDropAreaBase { ..Default::default() }; std::rc::Rc::new(r) });
    let _ = put(&(match &t_map_7 { Some(r) => r.to_v(), None => g_map_7.clone() }), &*v_key_5, v_field_6.clone()).map(|_| V::Null)?;
    let mut v_port_8 = crate::rt::Lv::of(adapters::port("immutable.OrderedMap", &[merge_list(&[(match &t_map_4 { Some(r) => r.to_v(), None => g_map_4.clone() }), (match &t_map_7 { Some(r) => r.to_v(), None => g_map_7.clone() })])?], "OrderedMap")?);
    return Ok(((match crate::rt::typed_entry(&v_onChange, 2382194528) { Some((e, b)) => { let t: fn(&[V], &std::rc::Rc<R_DropAreaDropAreaBase_StoreKeysTypeItemValue>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &std::rc::Rc<R_DropAreaDropAreaBase_StoreKeysTypeItemValue>) -> R>(e) }; t(b, &{ let s0 = v_storeKeys.clone(); let s1 = crate::lit!("list-item-add"); let s2 = v_port_8.clone(); let mut r: R_DropAreaDropAreaBase_StoreKeysTypeItemValue = R_DropAreaDropAreaBase_StoreKeysTypeItemValue { f_storeKeys: Some(s0), f_type: Some(s1), f_itemValue: Some(s2), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2]), ..Default::default() }; std::rc::Rc::new(r) }) } None => (match crate::rt::typed_entry(&v_onChange, 2876370679) { Some((e, b)) => { let t: fn(&[V]) -> R = unsafe { std::mem::transmute::<usize, fn(&[V]) -> R>(e) }; t(b) } None => call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("type", crate::lit!("list-item-add")), ("itemValue", v_port_8.clone())])], "onChange") }) })?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DropArea_DropAreaBase_lambda_183 (packages/material-dnd/src/Widgets/DropArea/DropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DropArea/DropArea.tsx:57#DropArea_DropAreaBase_lambda_183
pub fn p_DropArea_DropAreaBase_lambda_183(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_DropArea_DropAreaBase_lambda_183(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_block: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut v_key_2 = crate::rt::Lv::of(property_key(&member_lit(&v_block, "idKey")?)?);
    let mut v_r_3 = crate::rt::Lv::of(p_genId_genId(&[], &[V::Undef, V::Undef])?);
    let mut v_map_4 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_map_4, &*v_key_2, v_r_3.clone()).map(|_| V::Null)?;
    let mut v_key_5 = crate::rt::Lv::of(property_key(&member_lit(&v_block, "typeKey")?)?);
    let mut v_field_6 = crate::rt::Lv::of(member_lit(&v_block, "type")?);
    let mut v_map_7 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_map_7, &*v_key_5, v_field_6.clone()).map(|_| V::Null)?;
    let mut v_port_8 = crate::rt::Lv::of(adapters::port("immutable.OrderedMap", &[merge_list(&[v_map_4.clone(), v_map_7.clone()])?], "OrderedMap")?);
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("type", crate::lit!("list-item-add")), ("itemValue", v_port_8.clone())])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DropArea_DropAreaBase_lambda_184 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DropArea_DropAreaBase_lambda_184(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DropArea_DropAreaBase_lambda_184(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_setShowSelector = V::Undef;
    let v_setShowSelector: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setShowSelector) };
    return Ok((call_text(&v_setShowSelector, &[crate::rt::with_typed(proc_value(p_DropArea_DropAreaBase_lambda_184_lambda_291, vec![], ""), 2209869151, t_DropArea_DropAreaBase_lambda_184_lambda_291 as usize)], "setShowSelector")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DropArea_DropAreaBase_lambda_184 (packages/material-dnd/src/Widgets/DropArea/DropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DropArea/DropArea.tsx:71#DropArea_DropAreaBase_lambda_184
pub fn p_DropArea_DropAreaBase_lambda_184(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_setShowSelector = V::Undef;
    let v_setShowSelector: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setShowSelector) };
    return Ok((call_text(&v_setShowSelector, &[crate::rt::with_typed(proc_value(p_DropArea_DropAreaBase_lambda_184_lambda_291, vec![], ""), 2209869151, t_DropArea_DropAreaBase_lambda_184_lambda_291 as usize)], "setShowSelector")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SortableList_SortableListBase_lambda_185 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SortableList_SortableListBase_lambda_185(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SortableList_SortableListBase_lambda_185(bound)); }
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = bound_lent(bound, 0, &mut ao_h_onChange);
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = bound_lent(bound, 1, &mut ao_h_storeKeys);
    let mut ao_h_idKey = V::Undef;
    let v_idKey: &V = bound_lent(bound, 2, &mut ao_h_idKey);
    let mut t_map_4: Option<std::rc::Rc<R_SortableListSortableListBase>> = None;
    let mut g_map_4 = crate::rt::Lv::undef();
    let mut v_key_2 = crate::rt::Lv::of(property_key(&v_idKey)?);
    let mut v_r_3 = crate::rt::Lv::of(p_genId_genId(&[], &[V::Undef, V::Undef])?);
    t_map_4 = Some({ let mut r: R_SortableListSortableListBase = R_SortableListSortableListBase { ..Default::default() }; std::rc::Rc::new(r) });
    let _ = put(&(match &t_map_4 { Some(r) => r.to_v(), None => g_map_4.clone() }), &*v_key_2, v_r_3.clone()).map(|_| V::Null)?;
    let mut v_port_5 = crate::rt::Lv::of(adapters::port("immutable.OrderedMap", &[merge_list(&[(match &t_map_4 { Some(r) => r.to_v(), None => g_map_4.clone() })])?], "OrderedMap")?);
    let mut v_called_1 = crate::rt::Lv::of((match crate::rt::typed_entry(&v_onChange, 4049508144) { Some((e, b)) => { let t: fn(&[V], &std::rc::Rc<R_SortableListSortableListBase_StoreKeysTypeItemValue>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &std::rc::Rc<R_SortableListSortableListBase_StoreKeysTypeItemValue>) -> R>(e) }; t(b, &{ let s0 = v_storeKeys.clone(); let s1 = crate::lit!("list-item-add"); let s2 = v_port_5.clone(); let mut r: R_SortableListSortableListBase_StoreKeysTypeItemValue = R_SortableListSortableListBase_StoreKeysTypeItemValue { f_storeKeys: Some(s0), f_type: Some(s1), f_itemValue: Some(s2), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2]), ..Default::default() }; std::rc::Rc::new(r) }) } None => (match crate::rt::typed_entry(&v_onChange, 2876370679) { Some((e, b)) => { let t: fn(&[V]) -> R = unsafe { std::mem::transmute::<usize, fn(&[V]) -> R>(e) }; t(b) } None => call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("type", crate::lit!("list-item-add")), ("itemValue", v_port_5.clone())])], "onChange") }) })?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SortableList_SortableListBase_lambda_185 (packages/material-dnd/src/Widgets/SortableList/SortableList.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/SortableList/SortableList.tsx:61#SortableList_SortableListBase_lambda_185
pub fn p_SortableList_SortableListBase_lambda_185(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_SortableList_SortableListBase_lambda_185(bound);
        }
    }
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_idKey = V::Undef;
    let v_idKey: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_idKey) };
    let mut v_key_2 = crate::rt::Lv::of(property_key(&v_idKey)?);
    let mut v_r_3 = crate::rt::Lv::of(p_genId_genId(&[], &[V::Undef, V::Undef])?);
    let mut v_map_4 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_map_4, &*v_key_2, v_r_3.clone()).map(|_| V::Null)?;
    let mut v_port_5 = crate::rt::Lv::of(adapters::port("immutable.OrderedMap", &[merge_list(&[v_map_4.clone()])?], "OrderedMap")?);
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("type", crate::lit!("list-item-add")), ("itemValue", v_port_5.clone())])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of AreaRenderer_AreaRendererBase_lambda_186 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_AreaRenderer_AreaRendererBase_lambda_186(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_AreaRenderer_AreaRendererBase_lambda_186(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_type = V::Undef;
    let v_type: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_type) };
    let mut ao_h_id = V::Undef;
    let v_id: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_id) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_storeKeys) };
    let mut ao_h_listKey = V::Undef;
    let v_listKey: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_listKey) };
    let mut ao_h_isDroppable = V::Undef;
    let v_isDroppable: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_isDroppable) };
    let mut ao_h_index = V::Undef;
    let v_index: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_index) };
    let mut v_port_1 = crate::rt::Lv::of(adapters::lib_method("immutable.splice", &[v_storeKeys.clone(), n(-1.0_f64), n(1.0_f64)], "storeKeys.splice")?);
    return Ok(obj_lit(vec![("type", v_type.clone()), ("id", v_id.clone()), ("dataKeys", v_port_1.clone()), ("listKey", v_listKey.clone()), ("isDroppable", v_isDroppable.clone()), ("index", v_index.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// AreaRenderer_AreaRendererBase_lambda_186 (packages/material-dnd/src/WidgetsBase/AreaRenderer/AreaRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/AreaRenderer/AreaRenderer.tsx:36#AreaRenderer_AreaRendererBase_lambda_186
pub fn p_AreaRenderer_AreaRendererBase_lambda_186(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_type = V::Undef;
    let v_type: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_type) };
    let mut ao_h_id = V::Undef;
    let v_id: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_id) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_storeKeys) };
    let mut ao_h_listKey = V::Undef;
    let v_listKey: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_listKey) };
    let mut ao_h_isDroppable = V::Undef;
    let v_isDroppable: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_isDroppable) };
    let mut ao_h_index = V::Undef;
    let v_index: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_index) };
    let mut v_port_1 = crate::rt::Lv::of(adapters::lib_method("immutable.splice", &[v_storeKeys.clone(), n(-1.0_f64), n(1.0_f64)], "storeKeys.splice")?);
    return Ok(obj_lit(vec![("type", v_type.clone()), ("id", v_id.clone()), ("dataKeys", v_port_1.clone()), ("listKey", v_listKey.clone()), ("isDroppable", v_isDroppable.clone()), ("index", v_index.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of AreaRenderer_AreaRendererBase_lambda_187 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_AreaRenderer_AreaRendererBase_lambda_187(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_AreaRenderer_AreaRendererBase_lambda_187(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_setDisableDrag = V::Undef;
    let v_setDisableDrag: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setDisableDrag) };
    let mut v_called_1 = crate::rt::Lv::of(method_call(&v_e, &crate::lit!("stopPropagation"), &[], false, false, "e.stopPropagation")?);
    let mut v_called_2 = crate::rt::Lv::of(call_text(&v_setDisableDrag, &[V::Bool(false)], "setDisableDrag")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// AreaRenderer_AreaRendererBase_lambda_187 (packages/material-dnd/src/WidgetsBase/AreaRenderer/AreaRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/AreaRenderer/AreaRenderer.tsx:104#AreaRenderer_AreaRendererBase_lambda_187
pub fn p_AreaRenderer_AreaRendererBase_lambda_187(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_setDisableDrag = V::Undef;
    let v_setDisableDrag: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setDisableDrag) };
    let mut v_called_1 = crate::rt::Lv::of(method_call(&v_e, &crate::lit!("stopPropagation"), &[], false, false, "e.stopPropagation")?);
    let mut v_called_2 = crate::rt::Lv::of(call_text(&v_setDisableDrag, &[V::Bool(false)], "setDisableDrag")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of AreaRenderer_AreaRendererBase_lambda_188 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_AreaRenderer_AreaRendererBase_lambda_188(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_AreaRenderer_AreaRendererBase_lambda_188(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_required) };
    let mut v_port_2 = crate::rt::Lv::of(adapters::lib_method("immutable.splice", &[v_storeKeys.clone(), n(-1.0_f64), n(1.0_f64)], "storeKeys.splice")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::lib_method("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?);
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_port_2.clone()), ("type", crate::lit!("list-item-delete")), ("index", v_port_3.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// AreaRenderer_AreaRendererBase_lambda_188 (packages/material-dnd/src/WidgetsBase/AreaRenderer/AreaRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/AreaRenderer/AreaRenderer.tsx:116#AreaRenderer_AreaRendererBase_lambda_188
pub fn p_AreaRenderer_AreaRendererBase_lambda_188(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_required) };
    let mut v_port_2 = crate::rt::Lv::of(adapters::lib_method("immutable.splice", &[v_storeKeys.clone(), n(-1.0_f64), n(1.0_f64)], "storeKeys.splice")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::lib_method("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?);
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_port_2.clone()), ("type", crate::lit!("list-item-delete")), ("index", v_port_3.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SortableListItem_SortableListItemBase_lambda_189 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SortableListItem_SortableListItemBase_lambda_189(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SortableListItem_SortableListItemBase_lambda_189(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_itemType = V::Undef;
    let v_itemType: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_itemType) };
    let mut ao_h_id = V::Undef;
    let v_id: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_id) };
    let mut ao_h_dataKeys = V::Undef;
    let v_dataKeys: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_dataKeys) };
    let mut ao_h_index = V::Undef;
    let v_index: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_index) };
    return Ok(obj_lit(vec![("type", v_itemType.clone()), ("id", v_id.clone()), ("dataKeys", v_dataKeys.clone()), ("index", v_index.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SortableListItem_SortableListItemBase_lambda_189 (packages/material-dnd/src/WidgetsBase/SortableListItem/SortableListItem.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/SortableListItem/SortableListItem.tsx:32#SortableListItem_SortableListItemBase_lambda_189
pub fn p_SortableListItem_SortableListItemBase_lambda_189(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_itemType = V::Undef;
    let v_itemType: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_itemType) };
    let mut ao_h_id = V::Undef;
    let v_id: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_id) };
    let mut ao_h_dataKeys = V::Undef;
    let v_dataKeys: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_dataKeys) };
    let mut ao_h_index = V::Undef;
    let v_index: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_index) };
    return Ok(obj_lit(vec![("type", v_itemType.clone()), ("id", v_id.clone()), ("dataKeys", v_dataKeys.clone()), ("index", v_index.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SortableListItem_SortableListItemBase_lambda_190 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SortableListItem_SortableListItemBase_lambda_190(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SortableListItem_SortableListItemBase_lambda_190(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_setDisableDrag = V::Undef;
    let v_setDisableDrag: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setDisableDrag) };
    let mut v_called_1 = crate::rt::Lv::of(method_call(&v_e, &crate::lit!("stopPropagation"), &[], false, false, "e.stopPropagation")?);
    let mut v_called_2 = crate::rt::Lv::of(call_text(&v_setDisableDrag, &[V::Bool(false)], "setDisableDrag")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SortableListItem_SortableListItemBase_lambda_190 (packages/material-dnd/src/WidgetsBase/SortableListItem/SortableListItem.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/SortableListItem/SortableListItem.tsx:100#SortableListItem_SortableListItemBase_lambda_190
pub fn p_SortableListItem_SortableListItemBase_lambda_190(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_setDisableDrag = V::Undef;
    let v_setDisableDrag: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setDisableDrag) };
    let mut v_called_1 = crate::rt::Lv::of(method_call(&v_e, &crate::lit!("stopPropagation"), &[], false, false, "e.stopPropagation")?);
    let mut v_called_2 = crate::rt::Lv::of(call_text(&v_setDisableDrag, &[V::Bool(false)], "setDisableDrag")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of SortableListItem_SortableListItemBase_lambda_191 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_SortableListItem_SortableListItemBase_lambda_191(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_SortableListItem_SortableListItemBase_lambda_191(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_required) };
    let mut v_port_2 = crate::rt::Lv::of(adapters::lib_method("immutable.splice", &[v_storeKeys.clone(), n(-1.0_f64), n(1.0_f64)], "storeKeys.splice")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::lib_method("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?);
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_port_2.clone()), ("type", crate::lit!("list-item-delete")), ("index", v_port_3.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SortableListItem_SortableListItemBase_lambda_191 (packages/material-dnd/src/WidgetsBase/SortableListItem/SortableListItem.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/WidgetsBase/SortableListItem/SortableListItem.tsx:121#SortableListItem_SortableListItemBase_lambda_191
pub fn p_SortableListItem_SortableListItemBase_lambda_191(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_required) };
    let mut v_port_2 = crate::rt::Lv::of(adapters::lib_method("immutable.splice", &[v_storeKeys.clone(), n(-1.0_f64), n(1.0_f64)], "storeKeys.splice")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::lib_method("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?);
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_port_2.clone()), ("type", crate::lit!("list-item-delete")), ("index", v_port_3.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DndBlocksRenderer_DndBlocksRendererBase_lambda_172_lambda_286 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DndBlocksRenderer_DndBlocksRendererBase_lambda_172_lambda_286(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DndBlocksRenderer_DndBlocksRendererBase_lambda_172_lambda_286(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_val: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_storeKeys) };
    let mut ao_h_blocks = V::Undef;
    let v_blocks: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_blocks) };
    let mut v_t_3 = crate::rt::Lv::of(not(&V::Bool(truthy(&(adapters::port("immutable.OrderedMap.isOrderedMap", &[v_val.clone()], "OrderedMap.isOrderedMap")?)))));
    if truthy(&*v_t_3) {
        crate::rt::put_v(&mut *v_t_3, not(&V::Bool(truthy(&(adapters::is_map_of(&v_val)?)))));
    }
    if (truthy(&*v_t_3)) {
        return Err((adapters::port("js.new.Error", &[add(&crate::lit!("Detected non-object in DndBlocksRenderer, atm. only objects are supported as list elements at storeKeys:"), &string_join(&(adapters::lib_method("immutable.toArray", &[v_storeKeys.clone()], "storeKeys.toArray")?), &crate::lit!("."))?)?], "")?));
    } else {
        return Ok((p_matchBlock_matchBlock(&[], &[v_blocks.clone(), v_val.clone()])?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DndBlocksRenderer_DndBlocksRendererBase_lambda_172_lambda_286 (packages/material-dnd/src/DndBlocksRenderer/DndBlocksRenderer.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DndBlocksRenderer/DndBlocksRenderer.tsx:48#DndBlocksRenderer_DndBlocksRendererBase_lambda_172_lambda_286
pub fn p_DndBlocksRenderer_DndBlocksRendererBase_lambda_172_lambda_286(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_val: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_storeKeys) };
    let mut ao_h_blocks = V::Undef;
    let v_blocks: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_blocks) };
    let mut v_t_3 = crate::rt::Lv::of(not(&V::Bool(truthy(&(adapters::port("immutable.OrderedMap.isOrderedMap", &[v_val.clone()], "OrderedMap.isOrderedMap")?)))));
    if truthy(&*v_t_3) {
        crate::rt::put_v(&mut *v_t_3, not(&V::Bool(truthy(&(adapters::is_map_of(&v_val)?)))));
    }
    if (truthy(&*v_t_3)) {
        return Err((adapters::port("js.new.Error", &[add(&crate::lit!("Detected non-object in DndBlocksRenderer, atm. only objects are supported as list elements at storeKeys:"), &string_join(&(adapters::lib_method("immutable.toArray", &[v_storeKeys.clone()], "storeKeys.toArray")?), &crate::lit!("."))?)?], "")?));
    } else {
        return Ok((p_matchBlock_matchBlock(&[], &[v_blocks.clone(), v_val.clone()])?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DragDropBlockProvider_DragDropBlockProvider_lambda_174_lambda_287 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DragDropBlockProvider_DragDropBlockProvider_lambda_174_lambda_287(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DragDropBlockProvider_DragDropBlockProvider_lambda_174_lambda_287(bound, a_0, a_1)); }
    let v_allBlocks: &V = a_0;
    let v_block: &V = a_1;
    let mut v_key_1 = crate::rt::Lv::of(property_key(&member_lit(v_block, "type")?)?);
    let mut v_map_2 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_map_2, &*v_key_1, (*v_block).clone()).map(|_| V::Null)?;
    return Ok(merge_list(&[(*v_allBlocks).clone(), v_map_2.clone()])?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DragDropBlockProvider_DragDropBlockProvider_lambda_174_lambda_287 (packages/material-dnd/src/DragDropBlockProvider/DragDropBlockProvider.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/DragDropBlockProvider/DragDropBlockProvider.tsx:37#DragDropBlockProvider_DragDropBlockProvider_lambda_174_lambda_287
pub fn p_DragDropBlockProvider_DragDropBlockProvider_lambda_174_lambda_287(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_DragDropBlockProvider_DragDropBlockProvider_lambda_174_lambda_287(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_allBlocks = args.get(0).unwrap_or(&V::Undef);
    let v_block = args.get(1).unwrap_or(&V::Undef);
    let mut v_key_1 = crate::rt::Lv::of(property_key(&member_lit(v_block, "type")?)?);
    let mut v_map_2 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_map_2, &*v_key_1, (*v_block).clone()).map(|_| V::Null)?;
    return Ok(merge_list(&[(*v_allBlocks).clone(), v_map_2.clone()])?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of injectBlock_injectBlock_lambda_177_lambda_288 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_injectBlock_injectBlock_lambda_177_lambda_288(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_injectBlock_injectBlock_lambda_177_lambda_288(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_val = V::Undef;
    let v_val: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_val) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_blocks = V::Undef;
    let v_blocks: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_blocks) };
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    if (!(truthy(&v_val)) || !(truthy(&member_lit(&v_val, "value")?))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_t_3, not(&V::Bool(truthy(&(adapters::port("immutable.OrderedMap.isOrderedMap", &[member_lit(&v_val, "value")?], "OrderedMap.isOrderedMap")?)))));
        if truthy(&*v_t_3) {
            crate::rt::put_v(&mut *v_t_3, not(&V::Bool(truthy(&(adapters::is_map_of(&(member_lit(&v_val, "value")?))?)))));
        }
        if (truthy(&*v_t_3)) {
            crate::rt::put_v(&mut *v_port_5, adapters::port("js.console.log", &[(adapters::lib_method("immutable.toJS", &[v_storeKeys.clone()], "storeKeys.toJS")?), v_val.clone()], "console.log")?);
            return Err((adapters::port("js.new.Error", &[add(&crate::lit!("Detected non-object in injectBlock, atm. only objects are supported as list elements at storeKeys:"), &string_join(&(adapters::lib_method("immutable.toArray", &[v_storeKeys.clone()], "storeKeys.toArray")?), &crate::lit!("."))?)?], "")?));
        } else {
            return Ok((p_matchBlock_matchBlock(&[], &[v_blocks.clone(), member_lit(&v_val, "value")?])?));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// injectBlock_injectBlock_lambda_177_lambda_288 (packages/material-dnd/src/injectBlock/injectBlock.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/injectBlock/injectBlock.tsx:25#injectBlock_injectBlock_lambda_177_lambda_288
pub fn p_injectBlock_injectBlock_lambda_177_lambda_288(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_val = V::Undef;
    let v_val: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_val) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_blocks = V::Undef;
    let v_blocks: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_blocks) };
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    if (!(truthy(&v_val)) || !(truthy(&member_lit(&v_val, "value")?))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_t_3, not(&V::Bool(truthy(&(adapters::port("immutable.OrderedMap.isOrderedMap", &[member_lit(&v_val, "value")?], "OrderedMap.isOrderedMap")?)))));
        if truthy(&*v_t_3) {
            crate::rt::put_v(&mut *v_t_3, not(&V::Bool(truthy(&(adapters::is_map_of(&(member_lit(&v_val, "value")?))?)))));
        }
        if (truthy(&*v_t_3)) {
            crate::rt::put_v(&mut *v_port_5, adapters::port("js.console.log", &[(adapters::lib_method("immutable.toJS", &[v_storeKeys.clone()], "storeKeys.toJS")?), v_val.clone()], "console.log")?);
            return Err((adapters::port("js.new.Error", &[add(&crate::lit!("Detected non-object in injectBlock, atm. only objects are supported as list elements at storeKeys:"), &string_join(&(adapters::lib_method("immutable.toArray", &[v_storeKeys.clone()], "storeKeys.toArray")?), &crate::lit!("."))?)?], "")?));
        } else {
            return Ok((p_matchBlock_matchBlock(&[], &[v_blocks.clone(), member_lit(&v_val, "value")?])?));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289 (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:23#useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289
pub fn p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_arg_0: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_intent: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let v_rawIntentKeys: &V = (if bound.is_empty() { args.get(2) } else { args.get(2) }).unwrap_or(&ao_undef);
    let v_done: &V = (if bound.is_empty() { args.get(3) } else { args.get(3) }).unwrap_or(&ao_undef);
    let mut ao_h_lastMergeTag = V::Undef;
    let v_lastMergeTag: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_lastMergeTag) };
    let mut ao_h_debug = V::Undef;
    let v_debug: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_debug) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_onChange) };
    let mut v_called_6 = crate::rt::Lv::undef();
    let mut v_check_7 = crate::rt::Lv::undef();
    let mut v_fromType = crate::rt::Lv::undef();
    let mut v_fromDataKeys = crate::rt::Lv::undef();
    let mut v_fromIndex = crate::rt::Lv::undef();
    let mut v_fromIsDroppable = crate::rt::Lv::undef();
    let mut v_fromListKey = crate::rt::Lv::undef();
    let mut v_fromId = crate::rt::Lv::undef();
    let mut v_check_14 = crate::rt::Lv::undef();
    let mut v_toType = crate::rt::Lv::undef();
    let mut v_toIndex = crate::rt::Lv::undef();
    let mut v_toDataKeys = crate::rt::Lv::undef();
    let mut v_toId = crate::rt::Lv::undef();
    let mut v_toIsDroppable = crate::rt::Lv::undef();
    let mut v_toListKey = crate::rt::Lv::undef();
    let mut v_t_23 = crate::rt::Lv::undef();
    let mut v_t_21 = crate::rt::Lv::undef();
    let mut v_t_22 = crate::rt::Lv::undef();
    let mut v_t_26 = crate::rt::Lv::undef();
    let mut v_t_27 = crate::rt::Lv::undef();
    let mut v_t_29 = crate::rt::Lv::undef();
    let mut v_t_30 = crate::rt::Lv::undef();
    let mut v_intentKeys = crate::rt::Lv::undef();
    let mut v_port_32 = crate::rt::Lv::undef();
    let mut v_port_33 = crate::rt::Lv::undef();
    let mut v_opt_35 = crate::rt::Lv::undef();
    let mut v_port_36 = crate::rt::Lv::undef();
    let mut v_port_37 = crate::rt::Lv::undef();
    let mut v_t_39 = crate::rt::Lv::undef();
    let mut v_t_38 = crate::rt::Lv::undef();
    let mut v_t_40 = crate::rt::Lv::undef();
    let mut v_port_41 = crate::rt::Lv::undef();
    let mut v_port_43 = crate::rt::Lv::undef();
    let mut v_field_44 = crate::rt::Lv::undef();
    let mut v_called_42 = crate::rt::Lv::undef();
    let mut v_called_45 = crate::rt::Lv::undef();
    let mut v_t_47 = crate::rt::Lv::undef();
    let mut v_t_49 = crate::rt::Lv::undef();
    let mut v_t_48 = crate::rt::Lv::undef();
    let mut v_t_52 = crate::rt::Lv::undef();
    let mut v_t_50 = crate::rt::Lv::undef();
    let mut v_t_51 = crate::rt::Lv::undef();
    let mut v_setter = crate::rt::Lv::undef();
    let mut v_doMerge_46 = crate::rt::Lv::undef();
    let mut v_ts = crate::rt::Lv::undef();
    let mut v_called_57 = crate::rt::Lv::undef();
    let mut v_obj_58 = crate::rt::Lv::undef();
    let mut v_obj_59 = crate::rt::Lv::undef();
    let mut v_obj_60 = crate::rt::Lv::undef();
    let mut v_sinceLastMerge = crate::rt::Lv::undef();
    let mut v_called_62 = crate::rt::Lv::undef();
    let mut v_obj_63 = crate::rt::Lv::undef();
    let mut v_called_64 = crate::rt::Lv::undef();
    let mut v_obj_65 = crate::rt::Lv::undef();
    let mut v_called_67 = crate::rt::Lv::undef();
    let mut v_called_68 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("fromItem"), &V::Null)?);
    let mut v_fromItem = crate::rt::Lv::of((member_lit(&v_arg_0, "fromItem")?));
    let mut v_toItem = crate::rt::Lv::of((member_lit(&v_arg_0, "toItem")?));
    let mut v_scope_4 = crate::rt::Lv::of(obj(vec![]));
    if (!(truthy(&v_intent)) || !(truthy(&v_rawIntentKeys))) {
        return Ok(V::Undef);
    } else {
        if (truthy(&member_lit(&member_lit(&v_lastMergeTag, "current")?, "timer")?)) {
            crate::rt::put_v(&mut *v_called_6, method_call(&(adapters::port("js.global.window", &[], "")?), &crate::lit!("clearTimeout"), &[member_lit(&member_lit(&v_lastMergeTag, "current")?, "timer")?], false, false, "window.clearTimeout")?);
        }
        crate::rt::put_v(&mut *v_check_7, destructure(&*v_fromItem, &crate::lit!("type"), &crate::lit!("fromItem"))?);
        crate::rt::put_v(&mut *v_fromType, (member_lit(&*v_fromItem, "type")?));
        crate::rt::put_v(&mut *v_fromDataKeys, (member_lit(&*v_fromItem, "dataKeys")?));
        crate::rt::put_v(&mut *v_fromIndex, (member_lit(&*v_fromItem, "index")?));
        crate::rt::put_v(&mut *v_fromIsDroppable, (member_lit(&*v_fromItem, "isDroppable")?));
        crate::rt::put_v(&mut *v_fromListKey, (member_lit(&*v_fromItem, "listKey")?));
        crate::rt::put_v(&mut *v_fromId, (member_lit(&*v_fromItem, "id")?));
        crate::rt::put_v(&mut *v_check_14, destructure(&*v_toItem, &crate::lit!("type"), &crate::lit!("toItem"))?);
        crate::rt::put_v(&mut *v_toType, (member_lit(&*v_toItem, "type")?));
        crate::rt::put_v(&mut *v_toIndex, (member_lit(&*v_toItem, "index")?));
        crate::rt::put_v(&mut *v_toDataKeys, (member_lit(&*v_toItem, "dataKeys")?));
        crate::rt::put_v(&mut *v_toId, (member_lit(&*v_toItem, "id")?));
        crate::rt::put_v(&mut *v_toIsDroppable, (member_lit(&*v_toItem, "isDroppable")?));
        crate::rt::put_v(&mut *v_toListKey, (member_lit(&*v_toItem, "listKey")?));
        crate::rt::put_v(&mut *v_t_23, member_lit(&v_rawIntentKeys, "isParent")?);
        if !(truthy(&*v_t_23)) {
            crate::rt::put_v(&mut *v_t_21, member_lit(&v_rawIntentKeys, "willBeParent")?);
            crate::rt::put_v(&mut *v_t_22, (if (truthy(&*v_t_21)) { v_toListKey.clone() } else { v_t_21.clone() }));
            crate::rt::put_v(&mut *v_t_23, (if (truthy(&*v_t_22)) { compare("le", &arith("sub", &member_lit(&*v_fromDataKeys, "size")?, &member_lit(&*v_toDataKeys, "size")?)?, &n(2.0_f64))? } else { v_t_22.clone() }));
        }
        if (truthy(&*v_toListKey)) {
            if (strict_eq(&member_lit(&*v_fromDataKeys, "size")?, &member_lit(&*v_toDataKeys, "size")?)) {
                if !(truthy(&(adapters::lib_method("immutable.equals", &[v_fromDataKeys.clone(), v_toDataKeys.clone()], "fromDataKeys.equals")?))) {
                    crate::rt::put_v(&mut *v_t_26, member_lit(&(p_KitDnd_DndIntents_value(&[], &[])?), "switch")?);
                } else {
                    crate::rt::put_v(&mut *v_t_26, member_lit(&v_rawIntentKeys, "level")?);
                }
                crate::rt::put_v(&mut *v_t_27, v_t_26.clone());
            } else {
                crate::rt::put_v(&mut *v_t_27, member_lit(&v_rawIntentKeys, "level")?);
            }
            crate::rt::put_v(&mut *v_t_29, V::Bool(strict_eq(&member_lit(&*v_fromDataKeys, "size")?, &member_lit(&*v_toDataKeys, "size")?)));
            if truthy(&*v_t_29) {
                crate::rt::put_v(&mut *v_t_29, not(&V::Bool(truthy(&(adapters::lib_method("immutable.equals", &[v_fromDataKeys.clone(), v_toDataKeys.clone()], "fromDataKeys.equals")?)))));
            }
            crate::rt::put_v(&mut *v_t_30, obj_lit(vec![("level", v_t_27.clone()), ("container", (if (truthy(&*v_t_29)) { V::Undef } else { member_lit(&v_rawIntentKeys, "container")? }))]));
        } else {
            crate::rt::put_v(&mut *v_t_30, obj(vec![]));
        }
        crate::rt::put_v(&mut *v_intentKeys, merge_list(&[v_rawIntentKeys.clone(), obj_lit(vec![("isParent", V::Bool(truthy(&*v_t_23)))]), v_t_30.clone()])?);
        if ((truthy(&((if (truthy(&*v_fromIsDroppable)) { member_lit(&*v_intentKeys, "willBeParent")? } else { v_fromIsDroppable.clone() })))) && (strict_eq(&member_lit(&*v_intentKeys, "level")?, &crate::lit!("down")))) {
            if (truthy(&v_debug)) {
                crate::rt::put_v(&mut *v_port_32, adapters::port("js.console.log", &[add(&add(&add(&crate::lit!(" IGNO from  "), &*v_fromType)?, &crate::lit!("  to  "))?, &*v_toType)?, v_intent.clone(), v_intentKeys.clone()], "console.log")?);
            }
            return Ok(V::Undef);
        } else {
            if (truthy(&v_debug)) {
                crate::rt::put_v(&mut *v_port_33, adapters::port("js.console.log", &[add(&add(&add(&crate::lit!("  from  "), &*v_fromType)?, &crate::lit!("  to  "))?, &*v_toType)?, v_fromId.clone(), v_fromIsDroppable.clone(), v_toIsDroppable.clone(), v_intent.clone(), v_intentKeys.clone()], "console.log")?);
                if ((strict_eq(&*v_fromDataKeys, &V::Null)) || matches!(*v_fromDataKeys, V::Undef)) {
                    crate::rt::put_v(&mut *v_opt_35, V::Undef);
                } else {
                    crate::rt::put_v(&mut *v_opt_35, (adapters::lib_method("immutable.toJS", &[v_fromDataKeys.clone()], "fromDataKeys?.toJS")?));
                }
                crate::rt::put_v(&mut *v_port_36, adapters::lib_method("immutable.toJS", &[v_toDataKeys.clone()], "toDataKeys.toJS")?);
                crate::rt::put_v(&mut *v_port_37, adapters::port("js.console.log", &[add(&add(&add(&crate::lit!("  from  "), &*v_fromType)?, &crate::lit!("  to  "))?, &*v_toType)?, v_toId.clone(), v_opt_35.clone(), v_fromIndex.clone(), v_fromListKey.clone(), v_port_36.clone(), v_toIndex.clone(), v_toListKey.clone()], "console.log")?);
            }
            if !(truthy(&*v_toIsDroppable)) {
                crate::rt::put_v(&mut *v_t_39, { let t = { let t = V::Bool(strict_eq(&member_lit(&*v_intentKeys, "level")?, &crate::lit!("up"))); if truthy(&t) { t } else { V::Bool(strict_eq(&member_lit(&*v_intentKeys, "level")?, &crate::lit!("same"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&member_lit(&*v_intentKeys, "level")?, &crate::lit!("switch"))) } });
                if truthy(&*v_t_39) {
                    crate::rt::put_v(&mut *v_t_38, member_lit(&v_intent, "edgeX")?);
                    crate::rt::put_v(&mut *v_t_39, (if (truthy(&*v_t_38)) { v_t_38.clone() } else { member_lit(&v_intent, "edgeY")? }));
                }
                if (truthy(&*v_t_39)) {
                    return Ok(V::Undef);
                } else {
                    let _ = put(&*v_scope_4, &crate::lit!("dk"), v_toDataKeys.clone()).map(|_| V::Null)?;
                    if ((strict_eq(&member_lit(&*v_intentKeys, "level")?, &crate::lit!("down"))) && truthy(&compare("ge", &arith("sub", &member_lit(&*v_toDataKeys, "size")?, &member_lit(&*v_fromDataKeys, "size")?)?, &n(1.0_f64))?)) {
                        crate::rt::put_v(&mut *v_t_40, member_lit(&*v_intentKeys, "isParent")?);
                        if ((truthy(&*v_t_40)) || (truthy(&member_lit(&*v_intentKeys, "willBeParent")?))) {
                            return Ok(V::Undef);
                        } else if (truthy(&member_lit(&*v_intentKeys, "wasBeforeRelative")?)) {
                            crate::rt::put_v(&mut *v_port_41, adapters::lib_method("immutable.update", &[member_lit(&*v_scope_4, "dk")?, member_lit(&*v_fromDataKeys, "size")?, crate::rt::with_typed(proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_355, vec![], ""), 2209869151, t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_355 as usize)], "dk.update")?);
                            let _ = put(&*v_scope_4, &crate::lit!("dk"), v_port_41.clone()).map(|_| V::Null)?;
                        }
                    }
                    crate::rt::put_v(&mut *v_port_43, adapters::port("immutable.List", &[arr(vec![])], "List")?);
                    crate::rt::put_v(&mut *v_field_44, proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_356, vec![v_fromDataKeys.clone(), v_fromIndex.clone(), v_toIndex.clone(), v_scope_4.clone()], "updater"));
                    crate::rt::put_v(&mut *v_called_42, call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_port_43.clone()), ("scopes", arr(vec![crate::lit!("value"), crate::lit!("internal")])), ("type", crate::lit!("update")), ("updater", v_field_44.clone())])], "onChange")?);
                    crate::rt::put_v(&mut *v_called_45, call_text(&v_done, &[member_lit(&*v_scope_4, "dk")?, v_toIndex.clone()], "done")?);
                    return Ok(V::Undef);
                }
            } else if truthy(&{ let t = V::Bool(truthy(&*v_toIsDroppable)); if truthy(&t) { { let t = { let t = { let t = V::Bool(strict_eq(&member_lit(&*v_intentKeys, "level")?, &crate::lit!("down"))); if truthy(&t) { t } else { V::Bool(strict_eq(&member_lit(&*v_intentKeys, "level")?, &crate::lit!("up"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&member_lit(&*v_intentKeys, "level")?, &crate::lit!("same"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&member_lit(&*v_intentKeys, "level")?, &crate::lit!("switch"))) } } } else { t } }) {
                crate::rt::put_v(&mut *v_t_47, member_lit(&*v_intentKeys, "isParent")?);
                crate::rt::put_v(&mut *v_t_49, (if (truthy(&*v_t_47)) { V::Bool(!strict_eq(&member_lit(&*v_intentKeys, "level")?, &crate::lit!("up"))) } else { v_t_47.clone() }));
                if !(truthy(&*v_t_49)) {
                    crate::rt::put_v(&mut *v_t_48, V::Bool(!strict_eq(&member_lit(&*v_intentKeys, "level")?, &crate::lit!("up"))));
                    crate::rt::put_v(&mut *v_t_49, (if truthy(&*v_t_48) { member_lit(&v_intent, "edgeY")? } else { v_t_48.clone() }));
                }
                crate::rt::put_v(&mut *v_t_52, v_t_49.clone());
                if !(truthy(&*v_t_52)) {
                    crate::rt::put_v(&mut *v_t_50, not(&V::Bool(truthy(&*v_fromIsDroppable))));
                    crate::rt::put_v(&mut *v_t_51, (if truthy(&*v_t_50) { member_lit(&v_intent, "edgeX")? } else { v_t_50.clone() }));
                    crate::rt::put_v(&mut *v_t_52, (if (truthy(&*v_t_51)) { V::Bool(!strict_eq(&member_lit(&*v_intentKeys, "level")?, &crate::lit!("up"))) } else { v_t_51.clone() }));
                }
                if (truthy(&*v_t_52)) {
                    return Ok(V::Undef);
                } else {
                    crate::rt::put_v(&mut *v_setter, crate::rt::with_typed(proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357, vec![v_onChange.clone(), v_toDataKeys.clone(), v_toIndex.clone(), v_intent.clone(), v_intentKeys.clone(), v_fromDataKeys.clone(), v_toListKey.clone(), v_debug.clone(), v_fromIndex.clone(), v_done.clone(), v_scope_4.clone()], "setter"), 2209869151, t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357 as usize));
                    crate::rt::put_v(&mut *v_doMerge_46, V::Undef);
                    if (truthy(&(V::Bool(strict_eq(&member_lit(&*v_intentKeys, "level")?, &crate::lit!("up"))))) && (truthy(&member_lit(&*v_intentKeys, "isParent")?))) {
                        if (!(truthy(&member_lit(&v_intent, "edgeY")?)) && !(truthy(&member_lit(&v_intent, "edgeX")?))) {
                            return Ok(V::Undef);
                        } else {
                            if (truthy(&member_lit(&v_intent, "edgeX")?)) {
                                if (strict_eq(&member_lit(&v_intent, "edgeX")?, &crate::lit!("right"))) {
                                    crate::rt::put_v(&mut *v_doMerge_46, crate::lit!("next"));
                                } else if (strict_eq(&member_lit(&v_intent, "edgeX")?, &crate::lit!("left"))) {
                                    crate::rt::put_v(&mut *v_doMerge_46, crate::lit!("prev"));
                                }
                            } else if (truthy(&member_lit(&v_intent, "edgeY")?)) {
                                if (strict_eq(&member_lit(&v_intent, "edgeY")?, &crate::lit!("bottom"))) {
                                    crate::rt::put_v(&mut *v_doMerge_46, crate::lit!("next"));
                                } else if (strict_eq(&member_lit(&v_intent, "edgeY")?, &crate::lit!("top"))) {
                                    crate::rt::put_v(&mut *v_doMerge_46, crate::lit!("prev"));
                                }
                            }
                            if !(truthy(&*v_doMerge_46)) {
                                return Ok(V::Undef);
                            } else if (truthy(&*v_doMerge_46)) {
                                crate::rt::put_v(&mut *v_ts, (method_call(&format_time(&(time_now()?), &crate::lit!("iso"))?, &crate::lit!("getTime"), &[], false, false, "")?));
                                if ((!strict_eq(&member_lit(&member_lit(&v_lastMergeTag, "current")?, "merge")?, &*v_doMerge_46)) || (!strict_eq(&member_lit(&member_lit(&v_lastMergeTag, "current")?, "id")?, &*v_toId))) {
                                    crate::rt::put_v(&mut *v_called_57, method_call(&(adapters::port("js.global.window", &[], "")?), &crate::lit!("clearTimeout"), &[member_lit(&member_lit(&v_lastMergeTag, "current")?, "timer")?], false, false, "window.clearTimeout")?);
                                    crate::rt::put_v(&mut *v_obj_58, member_lit(&v_lastMergeTag, "current")?);
                                    let _ = put(&*v_obj_58, &crate::lit!("time"), v_ts.clone()).map(|_| V::Null)?;
                                    crate::rt::put_v(&mut *v_obj_59, member_lit(&v_lastMergeTag, "current")?);
                                    let _ = put(&*v_obj_59, &crate::lit!("merge"), v_doMerge_46.clone()).map(|_| V::Null)?;
                                    crate::rt::put_v(&mut *v_obj_60, member_lit(&v_lastMergeTag, "current")?);
                                    let _ = put(&*v_obj_60, &crate::lit!("id"), v_toId.clone()).map(|_| V::Null)?;
                                    return Ok(V::Undef);
                                } else {
                                    crate::rt::put_v(&mut *v_sinceLastMerge, arith("sub", &*v_ts, &member_lit(&member_lit(&v_lastMergeTag, "current")?, "time")?)?);
                                    if (match (&*v_sinceLastMerge,) { (V::Num(scalar_0),) => ((*scalar_0) > 450.0_f64), _ => truthy(&compare("gt", &*v_sinceLastMerge, &n(450.0_f64))?) }) {
                                        crate::rt::put_v(&mut *v_called_62, method_call(&(adapters::port("js.global.window", &[], "")?), &crate::lit!("clearTimeout"), &[member_lit(&member_lit(&v_lastMergeTag, "current")?, "timer")?], false, false, "window.clearTimeout")?);
                                        crate::rt::put_v(&mut *v_obj_63, member_lit(&v_lastMergeTag, "current")?);
                                        let _ = put(&*v_obj_63, &crate::lit!("time"), n(0.0_f64)).map(|_| V::Null)?;
                                        crate::rt::put_v(&mut *v_called_64, call_text(&*v_setter, &[v_doMerge_46.clone()], "setter")?);
                                        return Ok(V::Undef);
                                    } else if !(truthy(&member_lit(&member_lit(&v_lastMergeTag, "current")?, "timer")?)) {
                                        crate::rt::put_v(&mut *v_obj_65, member_lit(&v_lastMergeTag, "current")?);
                                        crate::rt::put_v(&mut *v_called_67, method_call(&(adapters::port("js.global.window", &[], "")?), &crate::lit!("setTimeout"), &[proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_358, vec![v_setter.clone(), v_doMerge_46.clone()], ""), n(450.0_f64)], false, false, "window.setTimeout")?);
                                        let _ = put(&*v_obj_65, &crate::lit!("timer"), v_called_67.clone()).map(|_| V::Null)?;
                                        return Ok(V::Undef);
                                    } else {
                                        return Ok(V::Undef);
                                    }
                                }
                            } else {
                                return Ok(V::Undef);
                            }
                        }
                    } else {
                        crate::rt::put_v(&mut *v_called_68, call_text(&*v_setter, &[V::Undef], "setter")?);
                        return Ok(V::Undef);
                    }
                }
            } else {
                return Ok(V::Undef);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DragDropArea_DragDropAreaBase_lambda_181_lambda_290 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DragDropArea_DragDropAreaBase_lambda_181_lambda_290(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DragDropArea_DragDropAreaBase_lambda_181_lambda_290(bound, a_0)); }
    let v_o: &V = a_0;
    return Ok(not(&V::Bool(truthy(v_o))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DragDropArea_DragDropAreaBase_lambda_181_lambda_290 (packages/material-dnd/src/Widgets/DragDropArea/DragDropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DragDropArea/DragDropArea.tsx:76#DragDropArea_DragDropAreaBase_lambda_181_lambda_290
pub fn p_DragDropArea_DragDropAreaBase_lambda_181_lambda_290(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_DragDropArea_DragDropAreaBase_lambda_181_lambda_290(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_o = args.get(0).unwrap_or(&V::Undef);
    return Ok(not(&V::Bool(truthy(v_o))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of DropArea_DropAreaBase_lambda_184_lambda_291 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_DropArea_DropAreaBase_lambda_184_lambda_291(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_DropArea_DropAreaBase_lambda_184_lambda_291(bound, a_0)); }
    let v_o: &V = a_0;
    return Ok(not(&V::Bool(truthy(v_o))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// DropArea_DropAreaBase_lambda_184_lambda_291 (packages/material-dnd/src/Widgets/DropArea/DropArea.tsx)
/// @origin @ui-schema/material-dnd@0.0.0/Widgets/DropArea/DropArea.tsx:71#DropArea_DropAreaBase_lambda_184_lambda_291
pub fn p_DropArea_DropAreaBase_lambda_184_lambda_291(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_DropArea_DropAreaBase_lambda_184_lambda_291(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_o = args.get(0).unwrap_or(&V::Undef);
    return Ok(not(&V::Bool(truthy(v_o))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_355 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_355(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_355(bound, a_0)); }
    let v_toIndexRelativeFirst: &V = a_0;
    return Ok((if (type_is(v_toIndexRelativeFirst, "number")) { arith("sub", v_toIndexRelativeFirst, &n(1.0_f64))? } else { (*v_toIndexRelativeFirst).clone() }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_355 (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:108#useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_355
pub fn p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_355(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_355(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_toIndexRelativeFirst = args.get(0).unwrap_or(&V::Undef);
    return Ok((if (type_is(v_toIndexRelativeFirst, "number")) { arith("sub", v_toIndexRelativeFirst, &n(1.0_f64))? } else { (*v_toIndexRelativeFirst).clone() }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_356 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_356(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_356(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_arg_0: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_fromDataKeys = V::Undef;
    let v_fromDataKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_fromDataKeys) };
    let mut ao_h_fromIndex = V::Undef;
    let v_fromIndex: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_fromIndex) };
    let mut ao_h_toIndex = V::Undef;
    let v_toIndex: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_toIndex) };
    let mut ao_h_scope_4 = V::Undef;
    let v_scope_4: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_scope_4) };
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_value = crate::rt::Lv::of((member_lit(&v_arg_0, "value")?));
    let mut v_part_3 = crate::rt::Lv::of(member_lit(&v_arg_0, "internal")?);
    if matches!(*v_part_3, V::Undef) {
        crate::rt::put_v(&mut *v_part_3, (adapters::port("immutable.Map", &[], "Map")?));
    }
    let mut v_internal = crate::rt::Lv::of(v_part_3.clone());
    *v_value = (p_moveDraggedValue_moveDraggedValue(&[], &[v_value.clone(), v_fromDataKeys.clone(), v_fromIndex.clone(), member_lit(&v_scope_4, "dk")?, v_toIndex.clone()])?);
    let mut v_port_7 = crate::rt::Lv::of(adapters::lib_method("immutable.splice", &[(p_addNestKey_addNestKey(&[], &[crate::lit!("internals"), v_fromDataKeys.clone()])?), n(0.0_f64), n(0.0_f64), crate::lit!("internals")], "")?);
    let mut v_port_9 = crate::rt::Lv::of(adapters::lib_method("immutable.splice", &[(p_addNestKey_addNestKey(&[], &[crate::lit!("internals"), member_lit(&v_scope_4, "dk")?])?), n(0.0_f64), n(0.0_f64), crate::lit!("internals")], "")?);
    *v_internal = (p_moveDraggedValue_moveDraggedValue(&[], &[v_internal.clone(), v_port_7.clone(), v_fromIndex.clone(), v_port_9.clone(), v_toIndex.clone()])?);
    return Ok(obj_lit(vec![("value", v_value.clone()), ("internal", v_internal.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_356 (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:122#useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_356
pub fn p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_356(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_arg_0: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_fromDataKeys = V::Undef;
    let v_fromDataKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_fromDataKeys) };
    let mut ao_h_fromIndex = V::Undef;
    let v_fromIndex: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_fromIndex) };
    let mut ao_h_toIndex = V::Undef;
    let v_toIndex: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_toIndex) };
    let mut ao_h_scope_4 = V::Undef;
    let v_scope_4: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_scope_4) };
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_value = crate::rt::Lv::of((member_lit(&v_arg_0, "value")?));
    let mut v_part_3 = crate::rt::Lv::of(member_lit(&v_arg_0, "internal")?);
    if matches!(*v_part_3, V::Undef) {
        crate::rt::put_v(&mut *v_part_3, (adapters::port("immutable.Map", &[], "Map")?));
    }
    let mut v_internal = crate::rt::Lv::of(v_part_3.clone());
    *v_value = (p_moveDraggedValue_moveDraggedValue(&[], &[v_value.clone(), v_fromDataKeys.clone(), v_fromIndex.clone(), member_lit(&v_scope_4, "dk")?, v_toIndex.clone()])?);
    let mut v_port_7 = crate::rt::Lv::of(adapters::lib_method("immutable.splice", &[(p_addNestKey_addNestKey(&[], &[crate::lit!("internals"), v_fromDataKeys.clone()])?), n(0.0_f64), n(0.0_f64), crate::lit!("internals")], "")?);
    let mut v_port_9 = crate::rt::Lv::of(adapters::lib_method("immutable.splice", &[(p_addNestKey_addNestKey(&[], &[crate::lit!("internals"), member_lit(&v_scope_4, "dk")?])?), n(0.0_f64), n(0.0_f64), crate::lit!("internals")], "")?);
    *v_internal = (p_moveDraggedValue_moveDraggedValue(&[], &[v_internal.clone(), v_port_7.clone(), v_fromIndex.clone(), v_port_9.clone(), v_toIndex.clone()])?);
    return Ok(obj_lit(vec![("value", v_value.clone()), ("internal", v_internal.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357(bound, a_0)); }
    let v_doMerge: &V = a_0;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = bound_lent(bound, 0, &mut ao_h_onChange);
    let mut ao_h_toDataKeys = V::Undef;
    let v_toDataKeys: &V = bound_lent(bound, 1, &mut ao_h_toDataKeys);
    let mut ao_h_toIndex = V::Undef;
    let v_toIndex: &V = bound_lent(bound, 2, &mut ao_h_toIndex);
    let mut ao_h_intent = V::Undef;
    let v_intent: &V = bound_lent(bound, 3, &mut ao_h_intent);
    let mut t_intentKeys: Option<std::rc::Rc<R_useOnDirectedMoveuseOnDirectedMove_LevelContainerIsParent>> = None;
    let mut g_intentKeys = crate::rt::Lv::undef();
    { let x = bound_arg(bound, 4); match R_useOnDirectedMoveuseOnDirectedMove_LevelContainerIsParent::from_v(&x) { Some(r) => { t_intentKeys = Some(r); } None => { t_intentKeys = None; *g_intentKeys = x; } } }
    let mut ao_h_fromDataKeys = V::Undef;
    let v_fromDataKeys: &V = bound_lent(bound, 5, &mut ao_h_fromDataKeys);
    let mut ao_h_toListKey = V::Undef;
    let v_toListKey: &V = bound_lent(bound, 6, &mut ao_h_toListKey);
    let mut ao_h_debug = V::Undef;
    let v_debug: &V = bound_lent(bound, 7, &mut ao_h_debug);
    let mut ao_h_fromIndex = V::Undef;
    let v_fromIndex: &V = bound_lent(bound, 8, &mut ao_h_fromIndex);
    let mut ao_h_done = V::Undef;
    let v_done: &V = bound_lent(bound, 9, &mut ao_h_done);
    let mut ao_h_scope_4 = V::Undef;
    let v_scope_4: &V = bound_lent(bound, 10, &mut ao_h_scope_4);
    let mut v_port_2 = crate::rt::Lv::of(adapters::port("immutable.List", &[arr(vec![])], "List")?);
    let mut v_field_3 = crate::rt::Lv::of(crate::rt::with_typed(proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383, vec![v_toDataKeys.clone(), v_toIndex.clone(), v_intent.clone(), (match &t_intentKeys { Some(r) => r.to_v(), None => g_intentKeys.clone() }), v_fromDataKeys.clone(), v_doMerge.clone(), v_toListKey.clone(), v_debug.clone(), v_fromIndex.clone(), v_done.clone(), v_scope_4.clone()], "updater"), 2209869151, t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383 as usize));
    let mut v_called_1 = crate::rt::Lv::of((match crate::rt::typed_entry(&v_onChange, 94716442) { Some((e, b)) => { let t: fn(&[V], &std::rc::Rc<R_useOnDirectedMoveuseOnDirectedMove_StoreKeysScopesType_2>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &std::rc::Rc<R_useOnDirectedMoveuseOnDirectedMove_StoreKeysScopesType_2>) -> R>(e) }; t(b, &{ let s0 = v_port_2.clone(); let s1 = arr(vec![crate::lit!("value"), crate::lit!("internal")]); let s2 = crate::lit!("update"); let s3 = v_field_3.clone(); let mut r: R_useOnDirectedMoveuseOnDirectedMove_StoreKeysScopesType_2 = R_useOnDirectedMoveuseOnDirectedMove_StoreKeysScopesType_2 { f_storeKeys: Some(s0), f_scopes: Some(s1), f_type: Some(s2), f_updater: Some(s3), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2, 3]), ..Default::default() }; std::rc::Rc::new(r) }) } None => (match crate::rt::typed_entry(&v_onChange, 2876370679) { Some((e, b)) => { let t: fn(&[V]) -> R = unsafe { std::mem::transmute::<usize, fn(&[V]) -> R>(e) }; t(b) } None => call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_port_2.clone()), ("scopes", arr(vec![crate::lit!("value"), crate::lit!("internal")])), ("type", crate::lit!("update")), ("updater", v_field_3.clone())])], "onChange") }) })?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357 (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:163#useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357
pub fn p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_doMerge: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_toDataKeys = V::Undef;
    let v_toDataKeys: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_toDataKeys) };
    let mut ao_h_toIndex = V::Undef;
    let v_toIndex: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_toIndex) };
    let mut ao_h_intent = V::Undef;
    let v_intent: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_intent) };
    let mut ao_h_intentKeys = V::Undef;
    let v_intentKeys: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_intentKeys) };
    let mut ao_h_fromDataKeys = V::Undef;
    let v_fromDataKeys: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_fromDataKeys) };
    let mut ao_h_toListKey = V::Undef;
    let v_toListKey: &V = if bound.is_empty() { args.get(7).unwrap_or(&ao_undef) } else { bound_lent(bound, 6, &mut ao_h_toListKey) };
    let mut ao_h_debug = V::Undef;
    let v_debug: &V = if bound.is_empty() { args.get(8).unwrap_or(&ao_undef) } else { bound_lent(bound, 7, &mut ao_h_debug) };
    let mut ao_h_fromIndex = V::Undef;
    let v_fromIndex: &V = if bound.is_empty() { args.get(9).unwrap_or(&ao_undef) } else { bound_lent(bound, 8, &mut ao_h_fromIndex) };
    let mut ao_h_done = V::Undef;
    let v_done: &V = if bound.is_empty() { args.get(10).unwrap_or(&ao_undef) } else { bound_lent(bound, 9, &mut ao_h_done) };
    let mut ao_h_scope_4 = V::Undef;
    let v_scope_4: &V = if bound.is_empty() { args.get(11).unwrap_or(&ao_undef) } else { bound_lent(bound, 10, &mut ao_h_scope_4) };
    let mut v_port_2 = crate::rt::Lv::of(adapters::port("immutable.List", &[arr(vec![])], "List")?);
    let mut v_field_3 = crate::rt::Lv::of(crate::rt::with_typed(proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383, vec![v_toDataKeys.clone(), v_toIndex.clone(), v_intent.clone(), v_intentKeys.clone(), v_fromDataKeys.clone(), v_doMerge.clone(), v_toListKey.clone(), v_debug.clone(), v_fromIndex.clone(), v_done.clone(), v_scope_4.clone()], "updater"), 2209869151, t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383 as usize));
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_port_2.clone()), ("scopes", arr(vec![crate::lit!("value"), crate::lit!("internal")])), ("type", crate::lit!("update")), ("updater", v_field_3.clone())])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_358 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_358(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_358(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_setter = V::Undef;
    let v_setter: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setter) };
    let mut ao_h_doMerge = V::Undef;
    let v_doMerge: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_doMerge) };
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_setter, &[v_doMerge.clone()], "setter")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_358 (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:274#useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_358
pub fn p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_358(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_setter = V::Undef;
    let v_setter: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setter) };
    let mut ao_h_doMerge = V::Undef;
    let v_doMerge: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_doMerge) };
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_setter, &[v_doMerge.clone()], "setter")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut ao_h_toDataKeys = V::Undef;
    let v_toDataKeys: &V = bound_lent(bound, 0, &mut ao_h_toDataKeys);
    let mut ao_h_toIndex = V::Undef;
    let v_toIndex: &V = bound_lent(bound, 1, &mut ao_h_toIndex);
    let mut ao_h_intent = V::Undef;
    let v_intent: &V = bound_lent(bound, 2, &mut ao_h_intent);
    let mut t_intentKeys: Option<std::rc::Rc<R_useOnDirectedMoveuseOnDirectedMove_LevelContainerIsParent>> = None;
    let mut g_intentKeys = crate::rt::Lv::undef();
    { let x = bound_arg(bound, 3); match R_useOnDirectedMoveuseOnDirectedMove_LevelContainerIsParent::from_v(&x) { Some(r) => { t_intentKeys = Some(r); } None => { t_intentKeys = None; *g_intentKeys = x; } } }
    let mut ao_h_fromDataKeys = V::Undef;
    let v_fromDataKeys: &V = bound_lent(bound, 4, &mut ao_h_fromDataKeys);
    let mut ao_h_doMerge = V::Undef;
    let v_doMerge: &V = bound_lent(bound, 5, &mut ao_h_doMerge);
    let mut ao_h_toListKey = V::Undef;
    let v_toListKey: &V = bound_lent(bound, 6, &mut ao_h_toListKey);
    let mut ao_h_debug = V::Undef;
    let v_debug: &V = bound_lent(bound, 7, &mut ao_h_debug);
    let mut ao_h_fromIndex = V::Undef;
    let v_fromIndex: &V = bound_lent(bound, 8, &mut ao_h_fromIndex);
    let mut ao_h_done = V::Undef;
    let v_done: &V = bound_lent(bound, 9, &mut ao_h_done);
    let mut ao_h_scope_4 = V::Undef;
    let v_scope_4: &V = bound_lent(bound, 10, &mut ao_h_scope_4);
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_port_21 = crate::rt::Lv::undef();
    let mut v_port_22 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_value = crate::rt::Lv::of((member_lit(&v_arg_0, "value")?));
    let mut v_part_3 = crate::rt::Lv::of(member_lit(&v_arg_0, "internal")?);
    if matches!(*v_part_3, V::Undef) {
        crate::rt::put_v(&mut *v_part_3, (adapters::port("immutable.Map", &[], "Map")?));
    }
    let mut v_internal = crate::rt::Lv::of(v_part_3.clone());
    let mut v_dk_5 = crate::rt::Lv::of(v_toDataKeys.clone());
    let mut v_orgTks = crate::rt::Lv::of((p_addNestKey_addNestKey(&[], &[crate::lit!("list"), (adapters::lib_method("immutable.push", &[v_toDataKeys.clone(), v_toIndex.clone()], "toDataKeys.push")?)])?));
    if ((strict_eq(&member_lit(&v_intent, "posQuarter")?, &crate::lit!("top-left"))) || (strict_eq(&member_lit(&v_intent, "posQuarter")?, &crate::lit!("top-right")))) {
        crate::rt::put_v(&mut *v_t_10, n(0.0_f64));
    } else {
        crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.getIn", &[v_value.clone(), v_orgTks.clone()], "value.getIn")?);
        crate::rt::put_v(&mut *v_t_9, (if ((strict_eq(&*v_port_8, &V::Null)) || matches!(*v_port_8, V::Undef)) { V::Undef } else { member_lit(&*v_port_8, "size")? }));
        crate::rt::put_v(&mut *v_t_10, (if (truthy(&*v_t_9)) { v_t_9.clone() } else { n(0.0_f64) }));
    }
    let mut v_ti = crate::rt::Lv::of(v_t_10.clone());
    if (truthy(&({ let t = V::Bool(strict_eq(&(match &t_intentKeys { Some(r) => r.f_level.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_intentKeys, "level")? }), &crate::lit!("same"))); if truthy(&t) { V::Bool(strict_eq(&(match &t_intentKeys { Some(r) => r.f_container.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_intentKeys, "container")? }), &crate::lit!("down"))) } else { t } })) && (truthy(&(match &t_intentKeys { Some(r) => r.get_dyn("wasBeforeRelative"), None => member_lit(&*g_intentKeys, "wasBeforeRelative")? })))) {
        crate::rt::put_v(&mut *v_t_12, (match (&v_toIndex,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &v_toIndex, &n(1.0_f64))? }));
        *v_dk_5 = (adapters::lib_method("immutable.push", &[v_dk_5.clone(), (if (truthy(&*v_t_12)) { v_t_12.clone() } else { n(0.0_f64) })], "dk.push")?);
    } else {
        if (truthy(&({ let t = V::Bool(strict_eq(&(match &t_intentKeys { Some(r) => r.f_level.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_intentKeys, "level")? }), &crate::lit!("down"))); if truthy(&t) { t } else { V::Bool(strict_eq(&(match &t_intentKeys { Some(r) => r.f_level.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_intentKeys, "level")? }), &crate::lit!("switch"))) } })) && (truthy(&(match &t_intentKeys { Some(r) => r.get_dyn("wasBeforeRelative"), None => member_lit(&*g_intentKeys, "wasBeforeRelative")? })))) {
            *v_dk_5 = (adapters::lib_method("immutable.update", &[v_dk_5.clone(), member_lit(&v_fromDataKeys, "size")?, crate::rt::with_typed(proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383_lambda_401, vec![], ""), 2209869151, t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383_lambda_401 as usize)], "dk.update")?);
            *v_dk_5 = (adapters::lib_method("immutable.push", &[v_dk_5.clone(), v_toIndex.clone()], "dk.push")?);
        } else if (truthy(&v_doMerge)) {
            if (strict_eq(&v_doMerge, &crate::lit!("next"))) {
                crate::rt::put_v(&mut *v_ti, add(&v_toIndex, &n(1.0_f64))?);
            } else if (strict_eq(&v_doMerge, &crate::lit!("prev"))) {
                crate::rt::put_v(&mut *v_ti, v_toIndex.clone());
            } else {
                return Err((adapters::port("js.new.Error", &[add(&crate::lit!("merge not implemented: "), &(adapters::port("js.JSON.stringify", &[v_doMerge.clone()], "JSON.stringify")?))?], "")?));
            }
        } else {
            *v_dk_5 = (adapters::lib_method("immutable.push", &[v_dk_5.clone(), v_toIndex.clone()], "dk.push")?);
        }
    }
    if !(truthy(&v_doMerge)) {
        if (truthy(&v_toListKey)) {
            *v_dk_5 = (adapters::lib_method("immutable.push", &[v_dk_5.clone(), v_toListKey.clone()], "dk.push")?);
        }
    }
    if (truthy(&v_debug)) {
        crate::rt::put_v(&mut *v_port_21, adapters::lib_method("immutable.toJS", &[v_dk_5.clone()], "dk.toJS")?);
        crate::rt::put_v(&mut *v_port_22, adapters::port("js.console.log", &[crate::lit!("doMerge,dk,ti,toIndex"), v_doMerge.clone(), v_port_21.clone(), v_ti.clone(), v_toIndex.clone()], "console.log")?);
    }
    *v_value = (p_moveDraggedValue_moveDraggedValue(&[], &[v_value.clone(), v_fromDataKeys.clone(), v_fromIndex.clone(), v_dk_5.clone(), v_ti.clone()])?);
    let mut v_port_25 = crate::rt::Lv::of(adapters::lib_method("immutable.splice", &[(p_addNestKey_addNestKey(&[], &[crate::lit!("internals"), v_fromDataKeys.clone()])?), n(0.0_f64), n(0.0_f64), crate::lit!("internals")], "")?);
    let mut v_port_27 = crate::rt::Lv::of(adapters::lib_method("immutable.splice", &[(p_addNestKey_addNestKey(&[], &[crate::lit!("internals"), v_dk_5.clone()])?), n(0.0_f64), n(0.0_f64), crate::lit!("internals")], "")?);
    *v_internal = (p_moveDraggedValue_moveDraggedValue(&[], &[v_internal.clone(), v_port_25.clone(), v_fromIndex.clone(), v_port_27.clone(), v_ti.clone()])?);
    let mut v_called_29 = crate::rt::Lv::of(call_text(&v_done, &[v_dk_5.clone(), v_ti.clone()], "done")?);
    return Ok(obj_lit(vec![("value", v_value.clone()), ("internal", v_internal.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383 (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:170#useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383
pub fn p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_toDataKeys = V::Undef;
    let v_toDataKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_toDataKeys) };
    let mut ao_h_toIndex = V::Undef;
    let v_toIndex: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_toIndex) };
    let mut ao_h_intent = V::Undef;
    let v_intent: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_intent) };
    let mut ao_h_intentKeys = V::Undef;
    let v_intentKeys: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_intentKeys) };
    let mut ao_h_fromDataKeys = V::Undef;
    let v_fromDataKeys: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_fromDataKeys) };
    let mut ao_h_doMerge = V::Undef;
    let v_doMerge: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_doMerge) };
    let mut ao_h_toListKey = V::Undef;
    let v_toListKey: &V = if bound.is_empty() { args.get(7).unwrap_or(&ao_undef) } else { bound_lent(bound, 6, &mut ao_h_toListKey) };
    let mut ao_h_debug = V::Undef;
    let v_debug: &V = if bound.is_empty() { args.get(8).unwrap_or(&ao_undef) } else { bound_lent(bound, 7, &mut ao_h_debug) };
    let mut ao_h_fromIndex = V::Undef;
    let v_fromIndex: &V = if bound.is_empty() { args.get(9).unwrap_or(&ao_undef) } else { bound_lent(bound, 8, &mut ao_h_fromIndex) };
    let mut ao_h_done = V::Undef;
    let v_done: &V = if bound.is_empty() { args.get(10).unwrap_or(&ao_undef) } else { bound_lent(bound, 9, &mut ao_h_done) };
    let mut ao_h_scope_4 = V::Undef;
    let v_scope_4: &V = if bound.is_empty() { args.get(11).unwrap_or(&ao_undef) } else { bound_lent(bound, 10, &mut ao_h_scope_4) };
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_port_21 = crate::rt::Lv::undef();
    let mut v_port_22 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_value = crate::rt::Lv::of((member_lit(&v_arg_0, "value")?));
    let mut v_part_3 = crate::rt::Lv::of(member_lit(&v_arg_0, "internal")?);
    if matches!(*v_part_3, V::Undef) {
        crate::rt::put_v(&mut *v_part_3, (adapters::port("immutable.Map", &[], "Map")?));
    }
    let mut v_internal = crate::rt::Lv::of(v_part_3.clone());
    let mut v_dk_5 = crate::rt::Lv::of(v_toDataKeys.clone());
    let mut v_orgTks = crate::rt::Lv::of((p_addNestKey_addNestKey(&[], &[crate::lit!("list"), (adapters::lib_method("immutable.push", &[v_toDataKeys.clone(), v_toIndex.clone()], "toDataKeys.push")?)])?));
    if ((strict_eq(&member_lit(&v_intent, "posQuarter")?, &crate::lit!("top-left"))) || (strict_eq(&member_lit(&v_intent, "posQuarter")?, &crate::lit!("top-right")))) {
        crate::rt::put_v(&mut *v_t_10, n(0.0_f64));
    } else {
        crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.getIn", &[v_value.clone(), v_orgTks.clone()], "value.getIn")?);
        crate::rt::put_v(&mut *v_t_9, (if ((strict_eq(&*v_port_8, &V::Null)) || matches!(*v_port_8, V::Undef)) { V::Undef } else { member_lit(&*v_port_8, "size")? }));
        crate::rt::put_v(&mut *v_t_10, (if (truthy(&*v_t_9)) { v_t_9.clone() } else { n(0.0_f64) }));
    }
    let mut v_ti = crate::rt::Lv::of(v_t_10.clone());
    if (truthy(&({ let t = V::Bool(strict_eq(&member_lit(&v_intentKeys, "level")?, &crate::lit!("same"))); if truthy(&t) { V::Bool(strict_eq(&member_lit(&v_intentKeys, "container")?, &crate::lit!("down"))) } else { t } })) && (truthy(&member_lit(&v_intentKeys, "wasBeforeRelative")?))) {
        crate::rt::put_v(&mut *v_t_12, (match (&v_toIndex,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &v_toIndex, &n(1.0_f64))? }));
        *v_dk_5 = (adapters::lib_method("immutable.push", &[v_dk_5.clone(), (if (truthy(&*v_t_12)) { v_t_12.clone() } else { n(0.0_f64) })], "dk.push")?);
    } else {
        if (truthy(&({ let t = V::Bool(strict_eq(&member_lit(&v_intentKeys, "level")?, &crate::lit!("down"))); if truthy(&t) { t } else { V::Bool(strict_eq(&member_lit(&v_intentKeys, "level")?, &crate::lit!("switch"))) } })) && (truthy(&member_lit(&v_intentKeys, "wasBeforeRelative")?))) {
            *v_dk_5 = (adapters::lib_method("immutable.update", &[v_dk_5.clone(), member_lit(&v_fromDataKeys, "size")?, crate::rt::with_typed(proc_value(p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383_lambda_401, vec![], ""), 2209869151, t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383_lambda_401 as usize)], "dk.update")?);
            *v_dk_5 = (adapters::lib_method("immutable.push", &[v_dk_5.clone(), v_toIndex.clone()], "dk.push")?);
        } else if (truthy(&v_doMerge)) {
            if (strict_eq(&v_doMerge, &crate::lit!("next"))) {
                crate::rt::put_v(&mut *v_ti, add(&v_toIndex, &n(1.0_f64))?);
            } else if (strict_eq(&v_doMerge, &crate::lit!("prev"))) {
                crate::rt::put_v(&mut *v_ti, v_toIndex.clone());
            } else {
                return Err((adapters::port("js.new.Error", &[add(&crate::lit!("merge not implemented: "), &(adapters::port("js.JSON.stringify", &[v_doMerge.clone()], "JSON.stringify")?))?], "")?));
            }
        } else {
            *v_dk_5 = (adapters::lib_method("immutable.push", &[v_dk_5.clone(), v_toIndex.clone()], "dk.push")?);
        }
    }
    if !(truthy(&v_doMerge)) {
        if (truthy(&v_toListKey)) {
            *v_dk_5 = (adapters::lib_method("immutable.push", &[v_dk_5.clone(), v_toListKey.clone()], "dk.push")?);
        }
    }
    if (truthy(&v_debug)) {
        crate::rt::put_v(&mut *v_port_21, adapters::lib_method("immutable.toJS", &[v_dk_5.clone()], "dk.toJS")?);
        crate::rt::put_v(&mut *v_port_22, adapters::port("js.console.log", &[crate::lit!("doMerge,dk,ti,toIndex"), v_doMerge.clone(), v_port_21.clone(), v_ti.clone(), v_toIndex.clone()], "console.log")?);
    }
    *v_value = (p_moveDraggedValue_moveDraggedValue(&[], &[v_value.clone(), v_fromDataKeys.clone(), v_fromIndex.clone(), v_dk_5.clone(), v_ti.clone()])?);
    let mut v_port_25 = crate::rt::Lv::of(adapters::lib_method("immutable.splice", &[(p_addNestKey_addNestKey(&[], &[crate::lit!("internals"), v_fromDataKeys.clone()])?), n(0.0_f64), n(0.0_f64), crate::lit!("internals")], "")?);
    let mut v_port_27 = crate::rt::Lv::of(adapters::lib_method("immutable.splice", &[(p_addNestKey_addNestKey(&[], &[crate::lit!("internals"), v_dk_5.clone()])?), n(0.0_f64), n(0.0_f64), crate::lit!("internals")], "")?);
    *v_internal = (p_moveDraggedValue_moveDraggedValue(&[], &[v_internal.clone(), v_port_25.clone(), v_fromIndex.clone(), v_port_27.clone(), v_ti.clone()])?);
    let mut v_called_29 = crate::rt::Lv::of(call_text(&v_done, &[v_dk_5.clone(), v_ti.clone()], "done")?);
    return Ok(obj_lit(vec![("value", v_value.clone()), ("internal", v_internal.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383_lambda_401 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383_lambda_401(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383_lambda_401(bound, a_0)); }
    let v_toIndexRelativeFirst: &V = a_0;
    return Ok(arith("sub", v_toIndexRelativeFirst, &n(1.0_f64))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383_lambda_401 (packages/material-dnd/src/useOnDirectedMove/useOnDirectedMove.ts)
/// @origin @ui-schema/material-dnd@0.0.0/useOnDirectedMove/useOnDirectedMove.ts:183#useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383_lambda_401
pub fn p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383_lambda_401(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383_lambda_401(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_toIndexRelativeFirst = args.get(0).unwrap_or(&V::Undef);
    return Ok(arith("sub", v_toIndexRelativeFirst, &n(1.0_f64))?);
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
        "DndBlocksRenderer_DndBlocksRendererBase" => Some((p_DndBlocksRenderer_DndBlocksRendererBase as ProcFn, &["arg_0"])),
        "DndBlocksRenderer_DndBlocksRenderer_value" => Some((p_DndBlocksRenderer_DndBlocksRenderer_value as ProcFn, &[])),
        "matchBlock_matchBlock" => Some((p_matchBlock_matchBlock as ProcFn, &["blocks", "val"])),
        "DndListRenderer_DndListRendererBase" => Some((p_DndListRenderer_DndListRendererBase as ProcFn, &["arg_0"])),
        "DndListRenderer_DndListRenderer_value" => Some((p_DndListRenderer_DndListRenderer_value as ProcFn, &[])),
        "DragDropBlockProvider_DragDropBlockContext_value" => Some((p_DragDropBlockProvider_DragDropBlockContext_value as ProcFn, &[])),
        "DragDropBlockProvider_useBlocks" => Some((p_DragDropBlockProvider_useBlocks as ProcFn, &[])),
        "DragDropBlockProvider_DragDropBlockProvider" => Some((p_DragDropBlockProvider_DragDropBlockProvider as ProcFn, &["arg_0"])),
        "DragDropBlockSelector_DragDropBlockSelector" => Some((p_DragDropBlockSelector_DragDropBlockSelector as ProcFn, &["arg_0"])),
        "handleMouseMoveInDraggable_handleMouseMoveInDraggable" => Some((p_handleMouseMoveInDraggable_handleMouseMoveInDraggable as ProcFn, &["noDragOnNodes", "canDrag", "setDisableDrag"])),
        "injectBlock_injectBlock" => Some((p_injectBlock_injectBlock as ProcFn, &["Component"])),
        "useOnDirectedMove_useOnDirectedMove" => Some((p_useOnDirectedMove_useOnDirectedMove as ProcFn, &["onIntent", "onChange", "debug"])),
        "DragDropArea_DragDropAreaBase" => Some((p_DragDropArea_DragDropAreaBase as ProcFn, &["arg_0"])),
        "DragDropArea_DragDropArea_value" => Some((p_DragDropArea_DragDropArea_value as ProcFn, &[])),
        "DropArea_DropAreaBase" => Some((p_DropArea_DropAreaBase as ProcFn, &["arg_0"])),
        "DropArea_DropArea_value" => Some((p_DropArea_DropArea_value as ProcFn, &[])),
        "SortableList_SortableListBase" => Some((p_SortableList_SortableListBase as ProcFn, &["arg_0"])),
        "SortableList_SortableList_value" => Some((p_SortableList_SortableList_value as ProcFn, &[])),
        "AreaRenderer_AreaRendererBase" => Some((p_AreaRenderer_AreaRendererBase as ProcFn, &["arg_0"])),
        "AreaRenderer_AreaRenderer_value" => Some((p_AreaRenderer_AreaRenderer_value as ProcFn, &[])),
        "SortableListItem_SortableListItemBase" => Some((p_SortableListItem_SortableListItemBase as ProcFn, &["arg_0"])),
        "SortableListItem_SortableListItem_value" => Some((p_SortableListItem_SortableListItem_value as ProcFn, &[])),
        "DndBlocksRenderer_DndBlocksRendererBase_lambda_172" => Some((p_DndBlocksRenderer_DndBlocksRendererBase_lambda_172 as ProcFn, &["value", "storeKeys", "blocks"])),
        "DndListRenderer_DndListRendererBase_lambda_173" => Some((p_DndListRenderer_DndListRendererBase_lambda_173 as ProcFn, &["val", "j", "storeKeys", "value", "idKey", "Item", "scoped", "itemType", "itemsSchema", "parentSchema", "onChange", "required"])),
        "DragDropBlockProvider_DragDropBlockProvider_lambda_174" => Some((p_DragDropBlockProvider_DragDropBlockProvider_lambda_174 as ProcFn, &["blocks"])),
        "DragDropBlockSelector_DragDropBlockSelector_lambda_175" => Some((p_DragDropBlockSelector_DragDropBlockSelector_lambda_175 as ProcFn, &["onSelect", "blocks", "blockId"])),
        "handleMouseMoveInDraggable_handleMouseMoveInDraggable_lambda_176" => Some((p_handleMouseMoveInDraggable_handleMouseMoveInDraggable_lambda_176 as ProcFn, &["e", "noDragOnNodes", "canDrag", "setDisableDrag"])),
        "injectBlock_injectBlock_lambda_177" => Some((p_injectBlock_injectBlock_lambda_177 as ProcFn, &["p", "Component"])),
        "useOnDirectedMove_useOnDirectedMove_lambda_178" => Some((p_useOnDirectedMove_useOnDirectedMove_lambda_178 as ProcFn, &["onIntent", "lastMergeTag", "debug", "onChange"])),
        "DragDropArea_DragDropAreaBase_lambda_179" => Some((p_DragDropArea_DragDropAreaBase_lambda_179 as ProcFn, &["setShowSelector"])),
        "DragDropArea_DragDropAreaBase_lambda_180" => Some((p_DragDropArea_DragDropAreaBase_lambda_180 as ProcFn, &["block", "onChange", "storeKeysList"])),
        "DragDropArea_DragDropAreaBase_lambda_181" => Some((p_DragDropArea_DragDropAreaBase_lambda_181 as ProcFn, &["setShowSelector"])),
        "DropArea_DropAreaBase_lambda_182" => Some((p_DropArea_DropAreaBase_lambda_182 as ProcFn, &["setShowSelector"])),
        "DropArea_DropAreaBase_lambda_183" => Some((p_DropArea_DropAreaBase_lambda_183 as ProcFn, &["block", "onChange", "storeKeys"])),
        "DropArea_DropAreaBase_lambda_184" => Some((p_DropArea_DropAreaBase_lambda_184 as ProcFn, &["setShowSelector"])),
        "SortableList_SortableListBase_lambda_185" => Some((p_SortableList_SortableListBase_lambda_185 as ProcFn, &["onChange", "storeKeys", "idKey"])),
        "AreaRenderer_AreaRendererBase_lambda_186" => Some((p_AreaRenderer_AreaRendererBase_lambda_186 as ProcFn, &["type", "id", "storeKeys", "listKey", "isDroppable", "index"])),
        "AreaRenderer_AreaRendererBase_lambda_187" => Some((p_AreaRenderer_AreaRendererBase_lambda_187 as ProcFn, &["e", "setDisableDrag"])),
        "AreaRenderer_AreaRendererBase_lambda_188" => Some((p_AreaRenderer_AreaRendererBase_lambda_188 as ProcFn, &["onChange", "storeKeys", "schema", "required"])),
        "SortableListItem_SortableListItemBase_lambda_189" => Some((p_SortableListItem_SortableListItemBase_lambda_189 as ProcFn, &["itemType", "id", "dataKeys", "index"])),
        "SortableListItem_SortableListItemBase_lambda_190" => Some((p_SortableListItem_SortableListItemBase_lambda_190 as ProcFn, &["e", "setDisableDrag"])),
        "SortableListItem_SortableListItemBase_lambda_191" => Some((p_SortableListItem_SortableListItemBase_lambda_191 as ProcFn, &["onChange", "storeKeys", "schema", "required"])),
        "DndBlocksRenderer_DndBlocksRendererBase_lambda_172_lambda_286" => Some((p_DndBlocksRenderer_DndBlocksRendererBase_lambda_172_lambda_286 as ProcFn, &["val", "storeKeys", "blocks"])),
        "DragDropBlockProvider_DragDropBlockProvider_lambda_174_lambda_287" => Some((p_DragDropBlockProvider_DragDropBlockProvider_lambda_174_lambda_287 as ProcFn, &["allBlocks", "block"])),
        "injectBlock_injectBlock_lambda_177_lambda_288" => Some((p_injectBlock_injectBlock_lambda_177_lambda_288 as ProcFn, &["val", "storeKeys", "blocks"])),
        "useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289" => Some((p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289 as ProcFn, &["arg_0", "intent", "rawIntentKeys", "done", "lastMergeTag", "debug", "onChange"])),
        "DragDropArea_DragDropAreaBase_lambda_181_lambda_290" => Some((p_DragDropArea_DragDropAreaBase_lambda_181_lambda_290 as ProcFn, &["o"])),
        "DropArea_DropAreaBase_lambda_184_lambda_291" => Some((p_DropArea_DropAreaBase_lambda_184_lambda_291 as ProcFn, &["o"])),
        "useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_355" => Some((p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_355 as ProcFn, &["toIndexRelativeFirst"])),
        "useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_356" => Some((p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_356 as ProcFn, &["arg_0", "fromDataKeys", "fromIndex", "toIndex", "scope_4"])),
        "useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357" => Some((p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357 as ProcFn, &["doMerge", "onChange", "toDataKeys", "toIndex", "intent", "intentKeys", "fromDataKeys", "toListKey", "debug", "fromIndex", "done", "scope_4"])),
        "useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_358" => Some((p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_358 as ProcFn, &["setter", "doMerge"])),
        "useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383" => Some((p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383 as ProcFn, &["arg_0", "toDataKeys", "toIndex", "intent", "intentKeys", "fromDataKeys", "doMerge", "toListKey", "debug", "fromIndex", "done", "scope_4"])),
        "useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383_lambda_401" => Some((p_useOnDirectedMove_useOnDirectedMove_lambda_178_lambda_289_lambda_357_lambda_383_lambda_401 as ProcFn, &["toIndexRelativeFirst"])),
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
