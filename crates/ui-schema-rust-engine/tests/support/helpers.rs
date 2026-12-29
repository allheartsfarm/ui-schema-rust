//! The original's test helpers (`packages/json-schema/tests/mocks/ValidatorState.mock.ts#newMockStateNested`, `packages/react/tests/UIEngineIntegration.locals.tsx#TestUIRenderer`), translated by the pipeline
//! from their own read, for this crate's translated tests. Generated: do not edit by hand.
// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-test-helpers@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces, unused_imports)]
use ui_schema_rust_engine::rt::*;
use ui_schema_rust_engine::adapters;
use ui_schema_rust_engine::model::*;
use ui_schema_rust::model::*;
use ui_schema_rust_json_schema::model::*;

// typed record R_UIEngineIntegrationlocals_TypePropertiesIf {
/// the library's own record UIEngineIntegrationlocals_TypePropertiesIf (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_UIEngineIntegrationlocals_TypePropertiesIf {
    pub f_type: Option<V>,
    pub f_properties: Option<V>,
    pub f_if: Option<V>,
    pub f_then: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 4), an extra key by 4 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_UIEngineIntegrationlocals_TypePropertiesIf {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_UIEngineIntegrationlocals_TypePropertiesIf { f_type: None, f_properties: None, f_if: None, f_then: None, extra: Vec::new(), order: ui_schema_rust_engine::rt::order_empty(), view: Default::default() } }
}
impl R_UIEngineIntegrationlocals_TypePropertiesIf {
    pub const KEYS: [&'static str; 4] = ["type", "properties", "if", "then"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_type.as_ref().map(|x| (*x).clone()),
            1 => self.f_properties.as_ref().map(|x| (*x).clone()),
            2 => self.f_if.as_ref().map(|x| (*x).clone()),
            3 => self.f_then.as_ref().map(|x| (*x).clone()),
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
        self.extra.push((ui_schema_rust_engine::rt::key_text(k), v));
        self.order = ui_schema_rust_engine::rt::order_add(&self.order, &[(4 + self.extra.len() - 1) as u16]);
    }
    /// the record as a plain object, its keys in the order they were set (a new object each time: the model proved
    /// its identity is never seen)
    pub fn to_v(self: &std::rc::Rc<Self>) -> V {
        if let Some(v) = self.view.get() { return v.clone(); }
        let v = self.view.get_or_init(|| self.make_view()).clone();
        ui_schema_rust_engine::rt::view_back_put(&v, self.clone());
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
                let ks: std::rc::Rc<Vec<std::rc::Rc<str>>> = std::rc::Rc::new(have.iter().map(|&c| ui_schema_rust_engine::rt::lit_key(Self::KEYS[c as usize])).collect());
                *k = Some((self.order.clone(), have.clone(), ks.clone()));
                ks
            });
            return ui_schema_rust_engine::rt::obj_shared(&keys, vals);
        }
        let mut kv: Vec<(std::rc::Rc<str>, V)> = Vec::with_capacity(self.order.len());
        for &c in self.order.iter() {
            let c = c as usize;
            if c < 4 { if let Some(v) = self.field_v(c) { kv.push((ui_schema_rust_engine::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 4) { kv.push((k.clone(), v.clone())); }
        }
        ui_schema_rust_engine::rt::obj_of(kv)
    }
    /// a plain object read as this record: None for anything else (a class instance, an object with accessors or a
    /// prototype, a declared key holding a value of another kind), which takes the general path
    pub fn from_v(v: &V) -> Option<std::rc::Rc<Self>> {
        // a view this record (or one like it) made, read back: the record itself
        if let Some(r) = ui_schema_rust_engine::rt::view_back_get::<Self>(v) { return Some(r); }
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
                    0 => { r.f_type = Some(x.clone()); }
                    1 => { r.f_properties = Some(x.clone()); }
                    2 => { r.f_if = Some(x.clone()); }
                    3 => { r.f_then = Some(x.clone()); }
                    _ => {}
                }
            }
            r.order = ord;
            let _ = r.view.set(v.clone());
            let r = std::rc::Rc::new(r); ui_schema_rust_engine::rt::view_back_put(v, r.clone());
            return Some(r);
        }
        let mut order: Vec<u16> = Vec::with_capacity(o.keys.len());
        for (k, x) in o.keys.iter().zip(&o.vals) {
            match Self::KEYS.iter().position(|y| *y == &**k) {
                Some(0) => { r.f_type = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_properties = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_if = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_then = Some(x.clone()); order.push(3); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((4 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = ui_schema_rust_engine::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); ui_schema_rust_engine::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_UIEngineIntegrationlocals_TypePropertiesIf }
// typed record R_UIEngineIntegrationlocals_DemostringDemonumberDemoarray {
/// the library's own record UIEngineIntegrationlocals_DemostringDemonumberDemoarray (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_UIEngineIntegrationlocals_DemostringDemonumberDemoarray {
    pub f_demo_string: Option<V>,
    pub f_demo_number: Option<V>,
    pub f_demo_array: Option<V>,
    pub f_demo_array2: Option<V>,
    pub f_person: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 5), an extra key by 5 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_UIEngineIntegrationlocals_DemostringDemonumberDemoarray {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_UIEngineIntegrationlocals_DemostringDemonumberDemoarray { f_demo_string: None, f_demo_number: None, f_demo_array: None, f_demo_array2: None, f_person: None, extra: Vec::new(), order: ui_schema_rust_engine::rt::order_empty(), view: Default::default() } }
}
impl R_UIEngineIntegrationlocals_DemostringDemonumberDemoarray {
    pub const KEYS: [&'static str; 5] = ["demo_string", "demo_number", "demo_array", "demo_array2", "person"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_demo_string.as_ref().map(|x| (*x).clone()),
            1 => self.f_demo_number.as_ref().map(|x| (*x).clone()),
            2 => self.f_demo_array.as_ref().map(|x| (*x).clone()),
            3 => self.f_demo_array2.as_ref().map(|x| (*x).clone()),
            4 => self.f_person.as_ref().map(|x| (*x).clone()),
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
        self.extra.push((ui_schema_rust_engine::rt::key_text(k), v));
        self.order = ui_schema_rust_engine::rt::order_add(&self.order, &[(5 + self.extra.len() - 1) as u16]);
    }
    /// the record as a plain object, its keys in the order they were set (a new object each time: the model proved
    /// its identity is never seen)
    pub fn to_v(self: &std::rc::Rc<Self>) -> V {
        if let Some(v) = self.view.get() { return v.clone(); }
        let v = self.view.get_or_init(|| self.make_view()).clone();
        ui_schema_rust_engine::rt::view_back_put(&v, self.clone());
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
                let ks: std::rc::Rc<Vec<std::rc::Rc<str>>> = std::rc::Rc::new(have.iter().map(|&c| ui_schema_rust_engine::rt::lit_key(Self::KEYS[c as usize])).collect());
                *k = Some((self.order.clone(), have.clone(), ks.clone()));
                ks
            });
            return ui_schema_rust_engine::rt::obj_shared(&keys, vals);
        }
        let mut kv: Vec<(std::rc::Rc<str>, V)> = Vec::with_capacity(self.order.len());
        for &c in self.order.iter() {
            let c = c as usize;
            if c < 5 { if let Some(v) = self.field_v(c) { kv.push((ui_schema_rust_engine::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 5) { kv.push((k.clone(), v.clone())); }
        }
        ui_schema_rust_engine::rt::obj_of(kv)
    }
    /// a plain object read as this record: None for anything else (a class instance, an object with accessors or a
    /// prototype, a declared key holding a value of another kind), which takes the general path
    pub fn from_v(v: &V) -> Option<std::rc::Rc<Self>> {
        // a view this record (or one like it) made, read back: the record itself
        if let Some(r) = ui_schema_rust_engine::rt::view_back_get::<Self>(v) { return Some(r); }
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
                    0 => { r.f_demo_string = Some(x.clone()); }
                    1 => { r.f_demo_number = Some(x.clone()); }
                    2 => { r.f_demo_array = Some(x.clone()); }
                    3 => { r.f_demo_array2 = Some(x.clone()); }
                    4 => { r.f_person = Some(x.clone()); }
                    _ => {}
                }
            }
            r.order = ord;
            let _ = r.view.set(v.clone());
            let r = std::rc::Rc::new(r); ui_schema_rust_engine::rt::view_back_put(v, r.clone());
            return Some(r);
        }
        let mut order: Vec<u16> = Vec::with_capacity(o.keys.len());
        for (k, x) in o.keys.iter().zip(&o.vals) {
            match Self::KEYS.iter().position(|y| *y == &**k) {
                Some(0) => { r.f_demo_string = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_demo_number = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_demo_array = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_demo_array2 = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_person = Some(x.clone()); order.push(4); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((5 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = ui_schema_rust_engine::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); ui_schema_rust_engine::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_UIEngineIntegrationlocals_DemostringDemonumberDemoarray }
// typed record R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets {
/// the library's own record WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
// C layout: a crate that declares the same record gets the same layout, so a typed call across crates (one fn pointer
// read as another of the same shape) reads the fields where the callee wrote them
#[repr(C)]
pub struct R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets {
    pub f_widgetName: Option<V>,
    pub f_schemaType: Option<V>,
    pub f_widgets: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 3), an extra key by 3 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets { f_widgetName: None, f_schemaType: None, f_widgets: None, extra: Vec::new(), order: ui_schema_rust_engine::rt::order_empty(), view: Default::default() } }
}
impl R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets {
    pub const KEYS: [&'static str; 3] = ["widgetName", "schemaType", "widgets"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_widgetName.as_ref().map(|x| (*x).clone()),
            1 => self.f_schemaType.as_ref().map(|x| (*x).clone()),
            2 => self.f_widgets.as_ref().map(|x| (*x).clone()),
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
        self.extra.push((ui_schema_rust_engine::rt::key_text(k), v));
        self.order = ui_schema_rust_engine::rt::order_add(&self.order, &[(3 + self.extra.len() - 1) as u16]);
    }
    /// the record as a plain object, its keys in the order they were set (a new object each time: the model proved
    /// its identity is never seen)
    pub fn to_v(self: &std::rc::Rc<Self>) -> V {
        if let Some(v) = self.view.get() { return v.clone(); }
        let v = self.view.get_or_init(|| self.make_view()).clone();
        ui_schema_rust_engine::rt::view_back_put(&v, self.clone());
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
                let ks: std::rc::Rc<Vec<std::rc::Rc<str>>> = std::rc::Rc::new(have.iter().map(|&c| ui_schema_rust_engine::rt::lit_key(Self::KEYS[c as usize])).collect());
                *k = Some((self.order.clone(), have.clone(), ks.clone()));
                ks
            });
            return ui_schema_rust_engine::rt::obj_shared(&keys, vals);
        }
        let mut kv: Vec<(std::rc::Rc<str>, V)> = Vec::with_capacity(self.order.len());
        for &c in self.order.iter() {
            let c = c as usize;
            if c < 3 { if let Some(v) = self.field_v(c) { kv.push((ui_schema_rust_engine::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 3) { kv.push((k.clone(), v.clone())); }
        }
        ui_schema_rust_engine::rt::obj_of(kv)
    }
    /// a plain object read as this record: None for anything else (a class instance, an object with accessors or a
    /// prototype, a declared key holding a value of another kind), which takes the general path
    pub fn from_v(v: &V) -> Option<std::rc::Rc<Self>> {
        // a view this record (or one like it) made, read back: the record itself
        if let Some(r) = ui_schema_rust_engine::rt::view_back_get::<Self>(v) { return Some(r); }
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
                    0 => { r.f_widgetName = Some(x.clone()); }
                    1 => { r.f_schemaType = Some(x.clone()); }
                    2 => { r.f_widgets = Some(x.clone()); }
                    _ => {}
                }
            }
            r.order = ord;
            let _ = r.view.set(v.clone());
            let r = std::rc::Rc::new(r); ui_schema_rust_engine::rt::view_back_put(v, r.clone());
            return Some(r);
        }
        let mut order: Vec<u16> = Vec::with_capacity(o.keys.len());
        for (k, x) in o.keys.iter().zip(&o.vals) {
            match Self::KEYS.iter().position(|y| *y == &**k) {
                Some(0) => { r.f_widgetName = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_schemaType = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_widgets = Some(x.clone()); order.push(2); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((3 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = ui_schema_rust_engine::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); ui_schema_rust_engine::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets }

/// typed entry of ValidatorState_newMockStateNested () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ValidatorState_newMockStateNested(bound: &[V]) -> R {
    if !ui_schema_rust_engine::rt::typed_stack_check() { return ui_schema_rust_engine::rt::typed_on_more_stack(|| t_ValidatorState_newMockStateNested(bound)); }
    return Ok(obj_lit(vec![("validate", (p_ValidatorState_validate_value(&[], &[])?))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// newMockStateNested (packages/ao-test-helpers/src/json-schema/tests/mocks/ValidatorState.ts)
/// @origin @ui-schema/json-schema@0.0.0/tests/mocks/ValidatorState.mock.ts:8#newMockStateNested
pub fn p_ValidatorState_newMockStateNested(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !ui_schema_rust_engine::rt::TRACE.with(|t| t.get()) {
            
            return t_ValidatorState_newMockStateNested(bound);
        }
    }
    return Ok(obj_lit(vec![("validate", (p_ValidatorState_validate_value(&[], &[])?))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// newMockState (packages/ao-test-helpers/src/json-schema/tests/mocks/ValidatorState.ts)
/// @origin @ui-schema/json-schema@0.0.0/tests/mocks/ValidatorState.mock.ts:12#newMockState
pub fn p_ValidatorState_newMockState(bound: &[V], args: &[V]) -> R {
    let mut v_made_1 = ui_schema_rust_engine::rt::Lv::of(class_new(class_ValidatorOutput_ValidatorOutput(), &[])?);
    let mut v_value_2 = ui_schema_rust_engine::rt::Lv::of(p_ValidatorState_validate_value(&[], &[])?);
    return Ok(obj_lit(vec![("output", v_made_1.clone()), ("validate", v_value_2.clone()), ("context", obj(vec![]))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// MockWidgets (made once)
/// @origin @ui-schema/react@0.0.0/tests/MockSchemaProvider.mock.tsx:22#MockWidgets (made once)
pub fn p_react_tests_MockSchemaProvider_MockWidgets_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &ui_schema_rust_engine::lit!("react_tests_MockSchemaProvider_MockWidgets_value"))?) {
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("react_tests_MockSchemaProvider_MockWidgets_value"))?);
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_value_1, p_ObjectRenderer_ObjectRenderer_value(&[], &[])?);
        let _ = put(&v_app, &ui_schema_rust_engine::lit!("react_tests_MockSchemaProvider_MockWidgets_value"), obj_lit(vec![("ErrorFallback", ui_schema_rust_engine::rt::with_typed(export_value(p_react_tests_MockSchemaProvider_MockWidgets_value_lambda_5, "ErrorFallback", "react_tests_MockSchemaProvider_MockWidgets_value_lambda_5"), 2876370679, t_react_tests_MockSchemaProvider_MockWidgets_value_lambda_5 as usize)), ("GroupRenderer", ui_schema_rust_engine::rt::with_typed(export_value(p_react_tests_MockSchemaProvider_MockWidgets_value_lambda_6, "GroupRenderer", "react_tests_MockSchemaProvider_MockWidgets_value_lambda_6"), 2876370679, t_react_tests_MockSchemaProvider_MockWidgets_value_lambda_6 as usize)), ("NoWidget", declared_value(export_value(p_NoWidget_NoWidget, "NoWidget", "NoWidget_NoWidget"), p_NoWidget_NoWidget as ProcFn)), ("WidgetRenderer", declared_value(export_value(p_WidgetRenderer_WidgetRenderer, "WidgetRenderer", "WidgetRenderer_WidgetRenderer"), p_WidgetRenderer_WidgetRenderer as ProcFn)), ("widgets", obj_lit(vec![("object", v_value_1.clone())]))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("react_tests_MockSchemaProvider_MockWidgets_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// MockSchema (made once)
/// @origin @ui-schema/react@0.0.0/tests/MockSchemaProvider.mock.tsx:41#MockSchema (made once)
pub fn p_react_tests_MockSchemaProvider_MockSchema_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &ui_schema_rust_engine::lit!("react_tests_MockSchemaProvider_MockSchema_value"))?) {
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("react_tests_MockSchemaProvider_MockSchema_value"))?);
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_r_1, p_createMap_createOrderedMap(&[], &[obj_lit(vec![("type", ui_schema_rust_engine::lit!("object"))])])?);
        let _ = put(&v_app, &ui_schema_rust_engine::lit!("react_tests_MockSchemaProvider_MockSchema_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("react_tests_MockSchemaProvider_MockSchema_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// MockSchemaProvider (packages/ao-test-helpers/src/react/tests/MockSchemaProvider.tsx)
/// @origin @ui-schema/react@0.0.0/tests/MockSchemaProvider.mock.tsx:47#MockSchemaProvider
pub fn p_react_tests_MockSchemaProvider_MockSchemaProvider(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_9 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_port_11 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_port_12 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_check_1 = ui_schema_rust_engine::rt::Lv::of(destructure(v_arg_0, &ui_schema_rust_engine::lit!("t"), &V::Null)?);
    let mut v_t = ui_schema_rust_engine::rt::Lv::of((member_lit(v_arg_0, "t")?));
    let mut v_widgets = ui_schema_rust_engine::rt::Lv::of((member_lit(v_arg_0, "widgets")?));
    let mut v_schema = ui_schema_rust_engine::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_port_6 = ui_schema_rust_engine::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[proc_value(p_react_tests_MockSchemaProvider_MockSchemaProvider_lambda_7, vec![v_schema.clone()], "")]) /* state.cell */)?)], "")?);
    let mut v_done_7 = ui_schema_rust_engine::rt::Lv::of(V::Bool(false));
    let mut v_part_8 = ui_schema_rust_engine::rt::Lv::undef();
    if truthy(&not(&*v_done_7)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_port_9, adapters::loop_port("next", &[v_port_6.clone()], "")?);
        if truthy(&member_lit(&*v_port_9, "done")?) {
            ui_schema_rust_engine::rt::put_v(&mut *v_done_7, V::Bool(true));
        } else {
            ui_schema_rust_engine::rt::put_v(&mut *v_part_8, member_lit(&*v_port_9, "value")?);
        }
    }
    let mut v_store = ui_schema_rust_engine::rt::Lv::of(v_part_8.clone());
    let mut v_part_10 = ui_schema_rust_engine::rt::Lv::undef();
    if truthy(&not(&*v_done_7)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_port_11, adapters::loop_port("next", &[v_port_6.clone()], "")?);
        if truthy(&member_lit(&*v_port_11, "done")?) {
            ui_schema_rust_engine::rt::put_v(&mut *v_done_7, V::Bool(true));
        } else {
            ui_schema_rust_engine::rt::put_v(&mut *v_part_10, member_lit(&*v_port_11, "value")?);
        }
    }
    let mut v_setStore = ui_schema_rust_engine::rt::Lv::of(v_part_10.clone());
    if truthy(&not(&*v_done_7)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_port_12, adapters::port("js.iteratorClose", &[v_port_6.clone()], "")?);
    }
    let mut v_onChange = ui_schema_rust_engine::rt::Lv::of((adapters::derived_fn(&[ui_schema_rust_engine::rt::with_typed(proc_value(p_react_tests_MockSchemaProvider_MockSchemaProvider_lambda_8, vec![v_setStore.clone()], ""), 2036924390, t_react_tests_MockSchemaProvider_MockSchemaProvider_lambda_8 as usize), arr(vec![v_setStore.clone()])]) /* state.derived-function */?));
    let mut v_value_14 = ui_schema_rust_engine::rt::Lv::of(p_react_tests_MockSchemaProvider_validate_value(&[], &[])?);
    let mut v_port_15 = ui_schema_rust_engine::rt::Lv::of(adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("isRoot", V::Bool(true)), ("schema", v_schema.clone())], &[], "")?);
    let mut v_port_16 = ui_schema_rust_engine::rt::Lv::of(adapters::element(declared_value(proc_value(p_UIStoreProvider_UIStoreProvider, vec![], "UIStoreProvider"), p_UIStoreProvider_UIStoreProvider as ProcFn), &[("store", v_store.clone()), ("onChange", v_onChange.clone())], &[v_port_15.clone()], "")?);
    return Ok((adapters::element(declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn), &[("binding", v_widgets.clone()), ("t", (if (truthy(&*v_t)) { v_t.clone() } else { declared_value(proc_value(p_TranslatorRelative_translatorRelative, vec![], "translatorRelative"), p_TranslatorRelative_translatorRelative as ProcFn) })), ("validate", v_value_14.clone())], &[v_port_16.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// MockSchemaMetaProvider (packages/ao-test-helpers/src/react/tests/MockSchemaProvider.tsx)
/// @origin @ui-schema/react@0.0.0/tests/MockSchemaProvider.mock.tsx:75#MockSchemaMetaProvider
pub fn p_react_tests_MockSchemaProvider_MockSchemaMetaProvider(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = ui_schema_rust_engine::rt::Lv::of(destructure(v_arg_0, &ui_schema_rust_engine::lit!("t"), &V::Null)?);
    let mut v_t = ui_schema_rust_engine::rt::Lv::of((member_lit(v_arg_0, "t")?));
    let mut v_widgets = ui_schema_rust_engine::rt::Lv::of((member_lit(v_arg_0, "widgets")?));
    let mut v_children = ui_schema_rust_engine::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_value_5 = ui_schema_rust_engine::rt::Lv::of(p_react_tests_MockSchemaProvider_validate_value(&[], &[])?);
    return Ok((adapters::element(declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn), &[("binding", v_widgets.clone()), ("t", (if (truthy(&*v_t)) { v_t.clone() } else { declared_value(proc_value(p_TranslatorRelative_translatorRelative, vec![], "translatorRelative"), p_TranslatorRelative_translatorRelative as ProcFn) })), ("validate", v_value_5.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// widgets (made once)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:48#widgets (made once)
pub fn p_UIEngineIntegration_locals_widgets_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_value_2 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_widgets_value"))?) {
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_widgets_value"))?);
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_value_1, p_react_tests_MockSchemaProvider_MockWidgets_value(&[], &[])?);
        ui_schema_rust_engine::rt::put_v(&mut *v_value_2, p_react_tests_MockSchemaProvider_MockWidgets_value(&[], &[])?);
        let _ = put(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_widgets_value"), merge_then(&[v_value_1.clone()], vec![("widgets", merge_list(&[member_lit(&*v_value_2, "widgets")?])?)])?).map(|_| V::Null)?;
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_widgets_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// widgetPluginsLegacy (made once)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:65#widgetPluginsLegacy (made once)
pub fn p_UIEngineIntegration_locals_widgetPluginsLegacy_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_widgetPluginsLegacy_value"))?) {
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_widgetPluginsLegacy_value"))?);
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_r_2, p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder(&[], &[arr(vec![(p_ValidatorPlugin_validatorPlugin_value(&[], &[])?)])])?);
        let _ = put(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_widgetPluginsLegacy_value"), arr(vec![ui_schema_rust_engine::rt::with_typed(proc_value(p_UIEngineIntegration_locals_widgetPluginsLegacy_value_lambda_9, vec![], ""), 2209869151, t_UIEngineIntegration_locals_widgetPluginsLegacy_value_lambda_9 as usize), declared_value(proc_value(p_ReferencingHandler_ReferencingHandler, vec![], "ReferencingHandler"), p_ReferencingHandler_ReferencingHandler as ProcFn), declared_value(proc_value(p_CombiningHandler_CombiningHandler, vec![], "CombiningHandler"), p_CombiningHandler_CombiningHandler as ProcFn), declared_value(proc_value(p_DefaultHandler_DefaultHandler, vec![], "DefaultHandler"), p_DefaultHandler_DefaultHandler as ProcFn), declared_value(proc_value(p_DependentHandler_DependentHandler, vec![], "DependentHandler"), p_DependentHandler_DependentHandler as ProcFn), declared_value(proc_value(p_ConditionalHandler_ConditionalHandler, vec![], "ConditionalHandler"), p_ConditionalHandler_ConditionalHandler as ProcFn), v_r_2.clone(), declared_value(proc_value(p_ValidityReporter_ValidityReporter, vec![], "ValidityReporter"), p_ValidityReporter_ValidityReporter as ProcFn)])).map(|_| V::Null)?;
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_widgetPluginsLegacy_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// widgetPlugins (made once)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:84#widgetPlugins (made once)
pub fn p_UIEngineIntegration_locals_widgetPlugins_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_value_2 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_r_3 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_widgetPlugins_value"))?) {
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_widgetPlugins_value"))?);
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_value_1, p_ValidatorPlugin_validatorPlugin_value(&[], &[])?);
        ui_schema_rust_engine::rt::put_v(&mut *v_value_2, p_RequiredPlugin_requiredPlugin_value(&[], &[])?);
        ui_schema_rust_engine::rt::put_v(&mut *v_r_3, p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder(&[], &[arr(vec![v_value_1.clone(), v_value_2.clone()])])?);
        let _ = put(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_widgetPlugins_value"), arr(vec![ui_schema_rust_engine::rt::with_typed(proc_value(p_UIEngineIntegration_locals_widgetPlugins_value_lambda_10, vec![], ""), 2209869151, t_UIEngineIntegration_locals_widgetPlugins_value_lambda_10 as usize), declared_value(proc_value(p_DefaultHandler_DefaultHandler, vec![], "DefaultHandler"), p_DefaultHandler_DefaultHandler as ProcFn), v_r_3.clone(), declared_value(proc_value(p_ValidityReporter_ValidityReporter, vec![], "ValidityReporter"), p_ValidityReporter_ValidityReporter as ProcFn)])).map(|_| V::Null)?;
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_widgetPlugins_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIEngineIntegration_locals_RootContainer (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIEngineIntegration_locals_RootContainer(bound: &[V], a_0: &V) -> R {
    if !ui_schema_rust_engine::rt::typed_stack_check() { return ui_schema_rust_engine::rt::typed_on_more_stack(|| t_UIEngineIntegration_locals_RootContainer(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = ui_schema_rust_engine::rt::Lv::of(destructure(v_arg_0, &ui_schema_rust_engine::lit!("children"), &V::Null)?);
    let mut v_children = ui_schema_rust_engine::rt::Lv::of((member_lit(v_arg_0, "children")?));
    return Ok((adapters::element(ui_schema_rust_engine::lit!("div"), &[("className", ui_schema_rust_engine::lit!("root-container"))], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// RootContainer (packages/ao-test-helpers/src/react/tests/UIEngineIntegration.locals.tsx)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:128#RootContainer
pub fn p_UIEngineIntegration_locals_RootContainer(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !ui_schema_rust_engine::rt::TRACE.with(|t| t.get()) {
            
            return t_UIEngineIntegration_locals_RootContainer(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = ui_schema_rust_engine::rt::Lv::of(destructure(v_arg_0, &ui_schema_rust_engine::lit!("children"), &V::Null)?);
    let mut v_children = ui_schema_rust_engine::rt::Lv::of((member_lit(v_arg_0, "children")?));
    return Ok((adapters::element(ui_schema_rust_engine::lit!("div"), &[("className", ui_schema_rust_engine::lit!("root-container"))], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIEngineIntegration_locals_TestUIRenderer (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIEngineIntegration_locals_TestUIRenderer(bound: &[V], a_0: &V) -> R {
    if !ui_schema_rust_engine::rt::typed_stack_check() { return ui_schema_rust_engine::rt::typed_on_more_stack(|| t_UIEngineIntegration_locals_TestUIRenderer(bound, a_0)); }
    let v_props: &V = a_0;
    let mut v_port_5 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_port_7 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_port_8 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_port_13 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_port_14 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_t_21 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_t_24 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_opt_23 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_port_2 = ui_schema_rust_engine::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[proc_value(p_UIEngineIntegration_locals_TestUIRenderer_lambda_11, vec![(*v_props).clone()], "")]) /* state.cell */)?)], "")?);
    let mut v_done_3 = ui_schema_rust_engine::rt::Lv::of(V::Bool(false));
    let mut v_part_4 = ui_schema_rust_engine::rt::Lv::undef();
    if truthy(&not(&*v_done_3)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_port_5, adapters::loop_port("next", &[v_port_2.clone()], "")?);
        if truthy(&member_lit(&*v_port_5, "done")?) {
            ui_schema_rust_engine::rt::put_v(&mut *v_done_3, V::Bool(true));
        } else {
            ui_schema_rust_engine::rt::put_v(&mut *v_part_4, member_lit(&*v_port_5, "value")?);
        }
    }
    let mut v_store = ui_schema_rust_engine::rt::Lv::of(v_part_4.clone());
    let mut v_part_6 = ui_schema_rust_engine::rt::Lv::undef();
    if truthy(&not(&*v_done_3)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_port_7, adapters::loop_port("next", &[v_port_2.clone()], "")?);
        if truthy(&member_lit(&*v_port_7, "done")?) {
            ui_schema_rust_engine::rt::put_v(&mut *v_done_3, V::Bool(true));
        } else {
            ui_schema_rust_engine::rt::put_v(&mut *v_part_6, member_lit(&*v_port_7, "value")?);
        }
    }
    let mut v_setStore = ui_schema_rust_engine::rt::Lv::of(v_part_6.clone());
    if truthy(&not(&*v_done_3)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_port_8, adapters::port("js.iteratorClose", &[v_port_2.clone()], "")?);
    }
    let mut v_port_10 = ui_schema_rust_engine::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[ui_schema_rust_engine::rt::with_typed(proc_value(p_UIEngineIntegration_locals_TestUIRenderer_lambda_12, vec![], ""), 2876370679, t_UIEngineIntegration_locals_TestUIRenderer_lambda_12 as usize)]) /* state.cell */)?)], "")?);
    let mut v_done_11 = ui_schema_rust_engine::rt::Lv::of(V::Bool(false));
    let mut v_part_12 = ui_schema_rust_engine::rt::Lv::undef();
    if truthy(&not(&*v_done_11)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_port_13, adapters::loop_port("next", &[v_port_10.clone()], "")?);
        if truthy(&member_lit(&*v_port_13, "done")?) {
            ui_schema_rust_engine::rt::put_v(&mut *v_done_11, V::Bool(true));
        } else {
            ui_schema_rust_engine::rt::put_v(&mut *v_part_12, member_lit(&*v_port_13, "value")?);
        }
    }
    let mut v_schema = ui_schema_rust_engine::rt::Lv::of(v_part_12.clone());
    if truthy(&not(&*v_done_11)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_port_14, adapters::port("js.iteratorClose", &[v_port_10.clone()], "")?);
    }
    let mut v_onChange = ui_schema_rust_engine::rt::Lv::of((adapters::derived_fn(&[ui_schema_rust_engine::rt::with_typed(proc_value(p_UIEngineIntegration_locals_TestUIRenderer_lambda_13, vec![v_setStore.clone()], ""), 2036924390, t_UIEngineIntegration_locals_TestUIRenderer_lambda_13 as usize), arr(vec![v_setStore.clone()])]) /* state.derived-function */?));
    let mut v_appliedWidgets = ui_schema_rust_engine::rt::Lv::of((adapters::derived(&[proc_value(p_UIEngineIntegration_locals_TestUIRenderer_lambda_14, vec![(*v_props).clone()], ""), arr(vec![member_lit(v_props, "legacy")?])]) /* state.derived */?));
    let mut v_resource = ui_schema_rust_engine::rt::Lv::of((adapters::derived(&[proc_value(p_UIEngineIntegration_locals_TestUIRenderer_lambda_15, vec![v_schema.clone(), (*v_props).clone()], ""), arr(vec![member_lit(v_props, "legacy")?, v_schema.clone()])]) /* state.derived */?));
    let mut v_prop_18 = ui_schema_rust_engine::rt::Lv::of((if (truthy(&member_lit(v_props, "notT")?)) { declared_value(proc_value(p_TranslatorRelative_translatorRelative, vec![], "translatorRelative"), p_TranslatorRelative_translatorRelative as ProcFn) } else { ui_schema_rust_engine::rt::with_typed(proc_value(p_UIEngineIntegration_locals_TestUIRenderer_lambda_16, vec![], ""), 2036924390, t_UIEngineIntegration_locals_TestUIRenderer_lambda_16 as usize) }));
    if (truthy(&member_lit(v_props, "legacy")?)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_21, (p_UIEngineIntegration_locals_validatePlain_value(&[], &[])?));
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_21, (p_UIEngineIntegration_locals_validate_value(&[], &[])?));
    }
    if (truthy(&member_lit(v_props, "legacy")?)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_24, v_schema.clone());
    } else {
        if ((strict_eq(&*v_resource, &V::Null)) || matches!(*v_resource, V::Undef)) {
            ui_schema_rust_engine::rt::put_v(&mut *v_opt_23, V::Undef);
        } else {
            ui_schema_rust_engine::rt::put_v(&mut *v_opt_23, (method_call(&member_lit(&*v_resource, "branch")?, &ui_schema_rust_engine::lit!("value"), &[], false, false, "resource?.branch.value")?));
        }
        ui_schema_rust_engine::rt::put_v(&mut *v_t_24, v_opt_23.clone());
    }
    let mut v_port_25 = ui_schema_rust_engine::rt::Lv::of(adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("isRoot", V::Bool(true)), ("schema", v_t_24.clone())], &[], "")?);
    let mut v_port_26 = ui_schema_rust_engine::rt::Lv::of(adapters::port("framework.element", &[declared_value(ui_schema_rust_engine::rt::with_typed(export_value(p_UIEngineIntegration_locals_RootContainer, "RootContainer", "UIEngineIntegration_locals_RootContainer"), 2209869151, t_UIEngineIntegration_locals_RootContainer as usize), p_UIEngineIntegration_locals_RootContainer as ProcFn), V::Null, v_port_25.clone()], "")?);
    let mut v_port_27 = ui_schema_rust_engine::rt::Lv::of(adapters::element(declared_value(proc_value(p_UIStoreProvider_UIStoreProvider, vec![], "UIStoreProvider"), p_UIStoreProvider_UIStoreProvider as ProcFn), &[("store", (if (truthy(&member_lit(v_props, "noStore")?)) { V::Undef } else { v_store.clone() })), ("onChange", v_onChange.clone()), ("showValidity", V::Bool(true))], &[v_port_26.clone()], "")?);
    let mut v_port_30 = ui_schema_rust_engine::rt::Lv::of(adapters::port("framework.element", &[ui_schema_rust_engine::lit!("div"), V::Null, ui_schema_rust_engine::lit!("store-is-"), (if (truthy(&(p_isInvalid_isInvalid(&[], &[(method_call(&*v_store, &ui_schema_rust_engine::lit!("getValidity"), &[], false, false, "store.getValidity")?), V::Undef])?))) { ui_schema_rust_engine::lit!("invalid") } else { ui_schema_rust_engine::lit!("correct") })], "")?);
    let mut v_standard = ui_schema_rust_engine::rt::Lv::of((adapters::element(declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn), &[("binding", v_appliedWidgets.clone()), ("t", v_prop_18.clone()), ("validate", v_t_21.clone())], &[v_port_27.clone(), v_port_30.clone()], "")?));
    if (truthy(&member_lit(v_props, "legacy")?)) {
        return Ok(v_standard.clone());
    } else {
        return Ok((adapters::element((p_SchemaResourceProvider_SchemaResourceProvider_value(&[], &[])?), &[("resource", v_resource.clone())], &[v_standard.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// TestUIRenderer (packages/ao-test-helpers/src/react/tests/UIEngineIntegration.locals.tsx)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:130#TestUIRenderer
pub fn p_UIEngineIntegration_locals_TestUIRenderer(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !ui_schema_rust_engine::rt::TRACE.with(|t| t.get()) {
            
            return t_UIEngineIntegration_locals_TestUIRenderer(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_5 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_port_7 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_port_8 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_port_13 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_port_14 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_t_21 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_t_24 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_opt_23 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_port_2 = ui_schema_rust_engine::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[proc_value(p_UIEngineIntegration_locals_TestUIRenderer_lambda_11, vec![(*v_props).clone()], "")]) /* state.cell */)?)], "")?);
    let mut v_done_3 = ui_schema_rust_engine::rt::Lv::of(V::Bool(false));
    let mut v_part_4 = ui_schema_rust_engine::rt::Lv::undef();
    if truthy(&not(&*v_done_3)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_port_5, adapters::loop_port("next", &[v_port_2.clone()], "")?);
        if truthy(&member_lit(&*v_port_5, "done")?) {
            ui_schema_rust_engine::rt::put_v(&mut *v_done_3, V::Bool(true));
        } else {
            ui_schema_rust_engine::rt::put_v(&mut *v_part_4, member_lit(&*v_port_5, "value")?);
        }
    }
    let mut v_store = ui_schema_rust_engine::rt::Lv::of(v_part_4.clone());
    let mut v_part_6 = ui_schema_rust_engine::rt::Lv::undef();
    if truthy(&not(&*v_done_3)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_port_7, adapters::loop_port("next", &[v_port_2.clone()], "")?);
        if truthy(&member_lit(&*v_port_7, "done")?) {
            ui_schema_rust_engine::rt::put_v(&mut *v_done_3, V::Bool(true));
        } else {
            ui_schema_rust_engine::rt::put_v(&mut *v_part_6, member_lit(&*v_port_7, "value")?);
        }
    }
    let mut v_setStore = ui_schema_rust_engine::rt::Lv::of(v_part_6.clone());
    if truthy(&not(&*v_done_3)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_port_8, adapters::port("js.iteratorClose", &[v_port_2.clone()], "")?);
    }
    let mut v_port_10 = ui_schema_rust_engine::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[ui_schema_rust_engine::rt::with_typed(proc_value(p_UIEngineIntegration_locals_TestUIRenderer_lambda_12, vec![], ""), 2876370679, t_UIEngineIntegration_locals_TestUIRenderer_lambda_12 as usize)]) /* state.cell */)?)], "")?);
    let mut v_done_11 = ui_schema_rust_engine::rt::Lv::of(V::Bool(false));
    let mut v_part_12 = ui_schema_rust_engine::rt::Lv::undef();
    if truthy(&not(&*v_done_11)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_port_13, adapters::loop_port("next", &[v_port_10.clone()], "")?);
        if truthy(&member_lit(&*v_port_13, "done")?) {
            ui_schema_rust_engine::rt::put_v(&mut *v_done_11, V::Bool(true));
        } else {
            ui_schema_rust_engine::rt::put_v(&mut *v_part_12, member_lit(&*v_port_13, "value")?);
        }
    }
    let mut v_schema = ui_schema_rust_engine::rt::Lv::of(v_part_12.clone());
    if truthy(&not(&*v_done_11)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_port_14, adapters::port("js.iteratorClose", &[v_port_10.clone()], "")?);
    }
    let mut v_onChange = ui_schema_rust_engine::rt::Lv::of((adapters::derived_fn(&[ui_schema_rust_engine::rt::with_typed(proc_value(p_UIEngineIntegration_locals_TestUIRenderer_lambda_13, vec![v_setStore.clone()], ""), 2036924390, t_UIEngineIntegration_locals_TestUIRenderer_lambda_13 as usize), arr(vec![v_setStore.clone()])]) /* state.derived-function */?));
    let mut v_appliedWidgets = ui_schema_rust_engine::rt::Lv::of((adapters::derived(&[proc_value(p_UIEngineIntegration_locals_TestUIRenderer_lambda_14, vec![(*v_props).clone()], ""), arr(vec![member_lit(v_props, "legacy")?])]) /* state.derived */?));
    let mut v_resource = ui_schema_rust_engine::rt::Lv::of((adapters::derived(&[proc_value(p_UIEngineIntegration_locals_TestUIRenderer_lambda_15, vec![v_schema.clone(), (*v_props).clone()], ""), arr(vec![member_lit(v_props, "legacy")?, v_schema.clone()])]) /* state.derived */?));
    let mut v_prop_18 = ui_schema_rust_engine::rt::Lv::of((if (truthy(&member_lit(v_props, "notT")?)) { declared_value(proc_value(p_TranslatorRelative_translatorRelative, vec![], "translatorRelative"), p_TranslatorRelative_translatorRelative as ProcFn) } else { ui_schema_rust_engine::rt::with_typed(proc_value(p_UIEngineIntegration_locals_TestUIRenderer_lambda_16, vec![], ""), 2036924390, t_UIEngineIntegration_locals_TestUIRenderer_lambda_16 as usize) }));
    if (truthy(&member_lit(v_props, "legacy")?)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_21, (p_UIEngineIntegration_locals_validatePlain_value(&[], &[])?));
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_21, (p_UIEngineIntegration_locals_validate_value(&[], &[])?));
    }
    if (truthy(&member_lit(v_props, "legacy")?)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_24, v_schema.clone());
    } else {
        if ((strict_eq(&*v_resource, &V::Null)) || matches!(*v_resource, V::Undef)) {
            ui_schema_rust_engine::rt::put_v(&mut *v_opt_23, V::Undef);
        } else {
            ui_schema_rust_engine::rt::put_v(&mut *v_opt_23, (method_call(&member_lit(&*v_resource, "branch")?, &ui_schema_rust_engine::lit!("value"), &[], false, false, "resource?.branch.value")?));
        }
        ui_schema_rust_engine::rt::put_v(&mut *v_t_24, v_opt_23.clone());
    }
    let mut v_port_25 = ui_schema_rust_engine::rt::Lv::of(adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("isRoot", V::Bool(true)), ("schema", v_t_24.clone())], &[], "")?);
    let mut v_port_26 = ui_schema_rust_engine::rt::Lv::of(adapters::port("framework.element", &[declared_value(ui_schema_rust_engine::rt::with_typed(export_value(p_UIEngineIntegration_locals_RootContainer, "RootContainer", "UIEngineIntegration_locals_RootContainer"), 2209869151, t_UIEngineIntegration_locals_RootContainer as usize), p_UIEngineIntegration_locals_RootContainer as ProcFn), V::Null, v_port_25.clone()], "")?);
    let mut v_port_27 = ui_schema_rust_engine::rt::Lv::of(adapters::element(declared_value(proc_value(p_UIStoreProvider_UIStoreProvider, vec![], "UIStoreProvider"), p_UIStoreProvider_UIStoreProvider as ProcFn), &[("store", (if (truthy(&member_lit(v_props, "noStore")?)) { V::Undef } else { v_store.clone() })), ("onChange", v_onChange.clone()), ("showValidity", V::Bool(true))], &[v_port_26.clone()], "")?);
    let mut v_port_30 = ui_schema_rust_engine::rt::Lv::of(adapters::port("framework.element", &[ui_schema_rust_engine::lit!("div"), V::Null, ui_schema_rust_engine::lit!("store-is-"), (if (truthy(&(p_isInvalid_isInvalid(&[], &[(method_call(&*v_store, &ui_schema_rust_engine::lit!("getValidity"), &[], false, false, "store.getValidity")?), V::Undef])?))) { ui_schema_rust_engine::lit!("invalid") } else { ui_schema_rust_engine::lit!("correct") })], "")?);
    let mut v_standard = ui_schema_rust_engine::rt::Lv::of((adapters::element(declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn), &[("binding", v_appliedWidgets.clone()), ("t", v_prop_18.clone()), ("validate", v_t_21.clone())], &[v_port_27.clone(), v_port_30.clone()], "")?));
    if (truthy(&member_lit(v_props, "legacy")?)) {
        return Ok(v_standard.clone());
    } else {
        return Ok((adapters::element((p_SchemaResourceProvider_SchemaResourceProvider_value(&[], &[])?), &[("resource", v_resource.clone())], &[v_standard.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validatePlain (made once)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:294#validatePlain (made once)
pub fn p_UIEngineIntegration_locals_validatePlain_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_3 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_validatePlain_value"))?) {
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_validatePlain_value"))?);
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_r_3, p_Validator_Validator(&[], &[(adapters::loop_port("items", &[(p_StandardValidators_standardValidators_value(&[], &[])?)], "standardValidators")?)])?);
        let _ = put(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_validatePlain_value"), member_lit(&*v_r_3, "validate")?).map(|_| V::Null)?;
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_validatePlain_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validate (made once)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:298#validate (made once)
pub fn p_UIEngineIntegration_locals_validate_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_2 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_value_3 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_r_4 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_validate_value"))?) {
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_validate_value"))?);
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_port_2, adapters::spread_src(&[(p_StandardValidators_standardValidators_value(&[], &[])?)], "standardValidators")?);
        ui_schema_rust_engine::rt::put_v(&mut *v_value_3, p_RequiredValidatorLegacy_requiredValidatorLegacy_value(&[], &[])?);
        ui_schema_rust_engine::rt::put_v(&mut *v_r_4, p_Validator_Validator(&[], &[concat_then(&[v_port_2.clone()], [v_value_3.clone()])])?);
        let _ = put(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_validate_value"), member_lit(&*v_r_4, "validate")?).map(|_| V::Null)?;
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("UIEngineIntegration_locals_validate_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// packages/ao-test-helpers/src/react/tests/UIEngineIntegration.locals.tsx (its top level)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:56#packages/ao-test-helpers/src/react/tests/UIEngineIntegration.locals.tsx (its top level)
pub fn p_UIEngineIntegration_locals_top_level(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = ui_schema_rust_engine::rt::Lv::of(p_UIEngineIntegration_locals_widgets_value(&[], &[])?);
    let _ = put(&*v_value_1, &ui_schema_rust_engine::lit!("GroupRenderer"), ui_schema_rust_engine::rt::with_typed(proc_value(p_UIEngineIntegration_locals_top_level_lambda_17, vec![], "GroupRenderer"), 2209869151, t_UIEngineIntegration_locals_top_level_lambda_17 as usize)).map(|_| V::Null)?;
    let mut v_obj_3 = ui_schema_rust_engine::rt::Lv::of(member_lit(&(p_UIEngineIntegration_locals_widgets_value(&[], &[])?), "widgets")?);
    let _ = put(&*v_obj_3, &ui_schema_rust_engine::lit!("string"), ui_schema_rust_engine::rt::with_typed(proc_value(p_UIEngineIntegration_locals_top_level_lambda_18, vec![], "WidgetString"), 2209869151, t_UIEngineIntegration_locals_top_level_lambda_18 as usize)).map(|_| V::Null)?;
    let mut v_obj_5 = ui_schema_rust_engine::rt::Lv::of(member_lit(&(p_UIEngineIntegration_locals_widgets_value(&[], &[])?), "widgets")?);
    let mut v_r_6 = ui_schema_rust_engine::rt::Lv::of(p_extractValue_extractValue(&[], &[ui_schema_rust_engine::rt::with_typed(proc_value(p_UIEngineIntegration_locals_top_level_lambda_19, vec![], "WidgetArray"), 2209869151, t_UIEngineIntegration_locals_top_level_lambda_19 as usize)])?);
    let _ = put(&*v_obj_5, &ui_schema_rust_engine::lit!("array"), v_r_6.clone()).map(|_| V::Null)?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validate (made once)
/// @origin @ui-schema/json-schema@0.0.0/tests/mocks/ValidatorState.mock.ts:6#validate (made once)
pub fn p_ValidatorState_validate_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &ui_schema_rust_engine::lit!("ValidatorState_validate_value"))?) {
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("ValidatorState_validate_value"))?);
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_value_1, p_ValidatorState_validator_value(&[], &[])?);
        let _ = put(&v_app, &ui_schema_rust_engine::lit!("ValidatorState_validate_value"), member_lit(&*v_value_1, "validate")?).map(|_| V::Null)?;
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("ValidatorState_validate_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of react_tests_MockSchemaProvider_MockWidgets_value_lambda_5 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_react_tests_MockSchemaProvider_MockWidgets_value_lambda_5(bound: &[V]) -> R {
    if !ui_schema_rust_engine::rt::typed_stack_check() { return ui_schema_rust_engine::rt::typed_on_more_stack(|| t_react_tests_MockSchemaProvider_MockWidgets_value_lambda_5(bound)); }
    return Ok(V::Null);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// react_tests_MockSchemaProvider_MockWidgets_value_lambda_5 (packages/ao-test-helpers/src/react/tests/MockSchemaProvider.tsx)
/// @origin @ui-schema/react@0.0.0/tests/MockSchemaProvider.mock.tsx:30#react_tests_MockSchemaProvider_MockWidgets_value_lambda_5
pub fn p_react_tests_MockSchemaProvider_MockWidgets_value_lambda_5(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !ui_schema_rust_engine::rt::TRACE.with(|t| t.get()) {
            
            return t_react_tests_MockSchemaProvider_MockWidgets_value_lambda_5(bound);
        }
    }
    return Ok(V::Null);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of react_tests_MockSchemaProvider_MockWidgets_value_lambda_6 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_react_tests_MockSchemaProvider_MockWidgets_value_lambda_6(bound: &[V]) -> R {
    if !ui_schema_rust_engine::rt::typed_stack_check() { return ui_schema_rust_engine::rt::typed_on_more_stack(|| t_react_tests_MockSchemaProvider_MockWidgets_value_lambda_6(bound)); }
    return Ok(V::Null);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// react_tests_MockSchemaProvider_MockWidgets_value_lambda_6 (packages/ao-test-helpers/src/react/tests/MockSchemaProvider.tsx)
/// @origin @ui-schema/react@0.0.0/tests/MockSchemaProvider.mock.tsx:31#react_tests_MockSchemaProvider_MockWidgets_value_lambda_6
pub fn p_react_tests_MockSchemaProvider_MockWidgets_value_lambda_6(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !ui_schema_rust_engine::rt::TRACE.with(|t| t.get()) {
            
            return t_react_tests_MockSchemaProvider_MockWidgets_value_lambda_6(bound);
        }
    }
    return Ok(V::Null);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of react_tests_MockSchemaProvider_MockSchemaProvider_lambda_7 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_react_tests_MockSchemaProvider_MockSchemaProvider_lambda_7(bound: &[V]) -> R {
    if !ui_schema_rust_engine::rt::typed_stack_check() { return ui_schema_rust_engine::rt::typed_on_more_stack(|| t_react_tests_MockSchemaProvider_MockSchemaProvider_lambda_7(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    let mut v_t_2 = ui_schema_rust_engine::rt::Lv::of(v_schema.clone());
    if (truthy(&*v_t_2)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_2, (adapters::im_get_slot(&v_schema, ui_schema_rust_engine::slot!("type"), &ui_schema_rust_engine::lit!("type"), "schema.get")?));
    }
    return Ok((p_UIStore_createEmptyStore(&[], &[v_t_2.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// react_tests_MockSchemaProvider_MockSchemaProvider_lambda_7 (packages/ao-test-helpers/src/react/tests/MockSchemaProvider.tsx)
/// @origin @ui-schema/react@0.0.0/tests/MockSchemaProvider.mock.tsx:51#react_tests_MockSchemaProvider_MockSchemaProvider_lambda_7
pub fn p_react_tests_MockSchemaProvider_MockSchemaProvider_lambda_7(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    let mut v_t_2 = ui_schema_rust_engine::rt::Lv::of(v_schema.clone());
    if (truthy(&*v_t_2)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_2, (adapters::im_get_slot(&v_schema, ui_schema_rust_engine::slot!("type"), &ui_schema_rust_engine::lit!("type"), "schema.get")?));
    }
    return Ok((p_UIStore_createEmptyStore(&[], &[v_t_2.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of react_tests_MockSchemaProvider_MockSchemaProvider_lambda_8 (&std::rc::Rc<R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_react_tests_MockSchemaProvider_MockSchemaProvider_lambda_8(bound: &[V], a_0: &std::rc::Rc<R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets>) -> R {
    if !ui_schema_rust_engine::rt::typed_stack_check() { return ui_schema_rust_engine::rt::typed_on_more_stack(|| t_react_tests_MockSchemaProvider_MockSchemaProvider_lambda_8(bound, a_0)); }
    let mut t_actions: Option<std::rc::Rc<R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets>> = Some(a_0.clone());
    let mut g_actions = ui_schema_rust_engine::rt::Lv::undef();
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = bound_lent(bound, 0, &mut ao_h_setStore);
    let mut v_called_1 = ui_schema_rust_engine::rt::Lv::of(call_text(&v_setStore, &[(call_text(&(p_storeUpdater_storeUpdater_value(&[], &[])?), &[(match &t_actions { Some(r) => r.to_v(), None => g_actions.clone() })], "fn_2")?)], "setStore")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// react_tests_MockSchemaProvider_MockSchemaProvider_lambda_8 (packages/ao-test-helpers/src/react/tests/MockSchemaProvider.tsx)
/// @origin @ui-schema/react@0.0.0/tests/MockSchemaProvider.mock.tsx:53#react_tests_MockSchemaProvider_MockSchemaProvider_lambda_8
pub fn p_react_tests_MockSchemaProvider_MockSchemaProvider_lambda_8(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !ui_schema_rust_engine::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            let Some(a_0) = R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_react_tests_MockSchemaProvider_MockSchemaProvider_lambda_8(bound, &a_0);
        }
    }
    let v_actions: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setStore) };
    let mut v_called_1 = ui_schema_rust_engine::rt::Lv::of(call_text(&v_setStore, &[(call_text(&(p_storeUpdater_storeUpdater_value(&[], &[])?), &[v_actions.clone()], "fn_2")?)], "setStore")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validate (made once)
/// @origin @ui-schema/react@0.0.0/tests/MockSchemaProvider.mock.tsx:39#validate (made once)
pub fn p_react_tests_MockSchemaProvider_validate_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &ui_schema_rust_engine::lit!("react_tests_MockSchemaProvider_validate_value"))?) {
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("react_tests_MockSchemaProvider_validate_value"))?);
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_r_2, p_Validator_Validator(&[], &[(p_StandardValidators_standardValidators_value(&[], &[])?)])?);
        let _ = put(&v_app, &ui_schema_rust_engine::lit!("react_tests_MockSchemaProvider_validate_value"), member_lit(&*v_r_2, "validate")?).map(|_| V::Null)?;
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("react_tests_MockSchemaProvider_validate_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIEngineIntegration_locals_widgetPluginsLegacy_value_lambda_9 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIEngineIntegration_locals_widgetPluginsLegacy_value_lambda_9(bound: &[V], a_0: &V) -> R {
    if !ui_schema_rust_engine::rt::typed_stack_check() { return ui_schema_rust_engine::rt::typed_on_more_stack(|| t_UIEngineIntegration_locals_widgetPluginsLegacy_value_lambda_9(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = ui_schema_rust_engine::rt::Lv::of(destructure(v_arg_0, &ui_schema_rust_engine::lit!("Next"), &V::Null)?);
    let mut v_Next = ui_schema_rust_engine::rt::Lv::of((member_lit(v_arg_0, "Next")?));
    let mut v_props = ui_schema_rust_engine::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![ui_schema_rust_engine::lit!("Next")])], "")?));
    return Ok((adapters::port("framework.element", &[ui_schema_rust_engine::lit!("div"), V::Null, (adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_list(&[v_props.clone()])?], "")?)], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIEngineIntegration_locals_widgetPluginsLegacy_value_lambda_9 (packages/ao-test-helpers/src/react/tests/UIEngineIntegration.locals.tsx)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:67#UIEngineIntegration_locals_widgetPluginsLegacy_value_lambda_9
pub fn p_UIEngineIntegration_locals_widgetPluginsLegacy_value_lambda_9(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !ui_schema_rust_engine::rt::TRACE.with(|t| t.get()) {
            
            return t_UIEngineIntegration_locals_widgetPluginsLegacy_value_lambda_9(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = ui_schema_rust_engine::rt::Lv::of(destructure(v_arg_0, &ui_schema_rust_engine::lit!("Next"), &V::Null)?);
    let mut v_Next = ui_schema_rust_engine::rt::Lv::of((member_lit(v_arg_0, "Next")?));
    let mut v_props = ui_schema_rust_engine::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![ui_schema_rust_engine::lit!("Next")])], "")?));
    return Ok((adapters::port("framework.element", &[ui_schema_rust_engine::lit!("div"), V::Null, (adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_list(&[v_props.clone()])?], "")?)], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIEngineIntegration_locals_widgetPlugins_value_lambda_10 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIEngineIntegration_locals_widgetPlugins_value_lambda_10(bound: &[V], a_0: &V) -> R {
    if !ui_schema_rust_engine::rt::typed_stack_check() { return ui_schema_rust_engine::rt::typed_on_more_stack(|| t_UIEngineIntegration_locals_widgetPlugins_value_lambda_10(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = ui_schema_rust_engine::rt::Lv::of(destructure(v_arg_0, &ui_schema_rust_engine::lit!("Next"), &V::Null)?);
    let mut v_Next = ui_schema_rust_engine::rt::Lv::of((member_lit(v_arg_0, "Next")?));
    let mut v_props = ui_schema_rust_engine::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![ui_schema_rust_engine::lit!("Next")])], "")?));
    return Ok((adapters::port("framework.element", &[ui_schema_rust_engine::lit!("div"), V::Null, (adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_list(&[v_props.clone()])?], "")?)], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIEngineIntegration_locals_widgetPlugins_value_lambda_10 (packages/ao-test-helpers/src/react/tests/UIEngineIntegration.locals.tsx)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:86#UIEngineIntegration_locals_widgetPlugins_value_lambda_10
pub fn p_UIEngineIntegration_locals_widgetPlugins_value_lambda_10(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !ui_schema_rust_engine::rt::TRACE.with(|t| t.get()) {
            
            return t_UIEngineIntegration_locals_widgetPlugins_value_lambda_10(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = ui_schema_rust_engine::rt::Lv::of(destructure(v_arg_0, &ui_schema_rust_engine::lit!("Next"), &V::Null)?);
    let mut v_Next = ui_schema_rust_engine::rt::Lv::of((member_lit(v_arg_0, "Next")?));
    let mut v_props = ui_schema_rust_engine::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![ui_schema_rust_engine::lit!("Next")])], "")?));
    return Ok((adapters::port("framework.element", &[ui_schema_rust_engine::lit!("div"), V::Null, (adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_list(&[v_props.clone()])?], "")?)], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIEngineIntegration_locals_TestUIRenderer_lambda_11 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIEngineIntegration_locals_TestUIRenderer_lambda_11(bound: &[V]) -> R {
    if !ui_schema_rust_engine::rt::typed_stack_check() { return ui_schema_rust_engine::rt::typed_on_more_stack(|| t_UIEngineIntegration_locals_TestUIRenderer_lambda_11(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_props = V::Undef;
    let v_props: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_props) };
    let mut v_t_1 = ui_schema_rust_engine::rt::Lv::of(member_lit(&v_props, "data")?);
    return Ok((p_UIStore_createStore(&[], &[(p_createMap_createOrderedMap(&[], &[(if (truthy(&*v_t_1)) { v_t_1.clone() } else { obj_lit(vec![("demo_string", ui_schema_rust_engine::lit!(""))]) })])?)])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIEngineIntegration_locals_TestUIRenderer_lambda_11 (packages/ao-test-helpers/src/react/tests/UIEngineIntegration.locals.tsx)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:142#UIEngineIntegration_locals_TestUIRenderer_lambda_11
pub fn p_UIEngineIntegration_locals_TestUIRenderer_lambda_11(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_props = V::Undef;
    let v_props: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_props) };
    let mut v_t_1 = ui_schema_rust_engine::rt::Lv::of(member_lit(&v_props, "data")?);
    return Ok((p_UIStore_createStore(&[], &[(p_createMap_createOrderedMap(&[], &[(if (truthy(&*v_t_1)) { v_t_1.clone() } else { obj_lit(vec![("demo_string", ui_schema_rust_engine::lit!(""))]) })])?)])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIEngineIntegration_locals_TestUIRenderer_lambda_12 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIEngineIntegration_locals_TestUIRenderer_lambda_12(bound: &[V]) -> R {
    if !ui_schema_rust_engine::rt::typed_stack_check() { return ui_schema_rust_engine::rt::typed_on_more_stack(|| t_UIEngineIntegration_locals_TestUIRenderer_lambda_12(bound)); }
    let mut t_field_1: Option<std::rc::Rc<R_UIEngineIntegrationlocals_TypePropertiesIf>> = None;
    let mut g_field_1 = ui_schema_rust_engine::rt::Lv::undef();
    let mut t_field_2: Option<std::rc::Rc<R_UIEngineIntegrationlocals_DemostringDemonumberDemoarray>> = None;
    let mut g_field_2 = ui_schema_rust_engine::rt::Lv::undef();
    t_field_1 = Some({ let s0 = ui_schema_rust_engine::lit!("object"); let s1 = obj_lit(vec![("name", obj_lit(vec![("type", ui_schema_rust_engine::lit!("string"))])), ("children", obj_lit(vec![("type", ui_schema_rust_engine::lit!("array")), ("items", obj_lit(vec![("$ref", ui_schema_rust_engine::lit!("#/$defs/person"))])), ("default", arr(vec![]))]))]); let s2 = obj_lit(vec![("properties", obj_lit(vec![("name", obj_lit(vec![("type", ui_schema_rust_engine::lit!("string")), ("const", ui_schema_rust_engine::lit!("Musterman"))]))]))]); let s3 = obj_lit(vec![("properties", obj_lit(vec![("name", obj_lit(vec![("minLength", n(30.0_f64))]))]))]); let mut r: R_UIEngineIntegrationlocals_TypePropertiesIf = R_UIEngineIntegrationlocals_TypePropertiesIf { f_type: Some(s0), f_properties: Some(s1), f_if: Some(s2), f_then: Some(s3), order: ui_schema_rust_engine::rt::order_add(&ui_schema_rust_engine::rt::order_empty(), &[0, 1, 2, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_field_2 = Some({ let s0 = obj_lit(vec![("type", ui_schema_rust_engine::lit!("string")), ("minLength", n(0.0_f64)), ("maxLength", n(6.0_f64))]); let s1 = obj_lit(vec![("$ref", ui_schema_rust_engine::lit!("#demo_number"))]); let s2 = obj_lit(vec![("type", ui_schema_rust_engine::lit!("array")), ("default", arr(vec![ui_schema_rust_engine::lit!("def-value")])), ("items", obj_lit(vec![("type", ui_schema_rust_engine::lit!("string"))]))]); let s3 = obj_lit(vec![("type", ui_schema_rust_engine::lit!("array")), ("items", obj_lit(vec![("type", ui_schema_rust_engine::lit!("string"))]))]); let s4 = obj_lit(vec![("$ref", ui_schema_rust_engine::lit!("#/$defs/person"))]); let mut r: R_UIEngineIntegrationlocals_DemostringDemonumberDemoarray = R_UIEngineIntegrationlocals_DemostringDemonumberDemoarray { f_demo_string: Some(s0), f_demo_number: Some(s1), f_demo_array: Some(s2), f_demo_array2: Some(s3), f_person: Some(s4), order: ui_schema_rust_engine::rt::order_add(&ui_schema_rust_engine::rt::order_empty(), &[0, 1, 2, 3, 4]), ..Default::default() }; std::rc::Rc::new(r) });
    let mut v_field_3 = ui_schema_rust_engine::rt::Lv::of(arr(vec![obj_lit(vec![("if", obj_lit(vec![("type", ui_schema_rust_engine::lit!("object")), ("properties", obj_lit(vec![("demo_string", obj_lit(vec![("type", ui_schema_rust_engine::lit!("string")), ("const", ui_schema_rust_engine::lit!("test"))]))])), ("required", arr(vec![ui_schema_rust_engine::lit!("demo_string")]))])), ("then", obj_lit(vec![("properties", obj_lit(vec![("demo_string", obj_lit(vec![("widget", ui_schema_rust_engine::lit!("Text"))]))]))]))])]));
    return Ok((p_createMap_createOrderedMap(&[], &[obj_lit(vec![("type", ui_schema_rust_engine::lit!("object")), ("$defs", obj_lit(vec![("demo_number_def", obj_lit(vec![("$anchor", ui_schema_rust_engine::lit!("demo_number")), ("type", ui_schema_rust_engine::lit!("number")), ("multipleOf", n(5.0_f64)), ("maximum", n(50.0_f64))])), ("type_string", obj_lit(vec![("$id", ui_schema_rust_engine::lit!("#type_string"))])), ("person", (match &t_field_1 { Some(r) => r.to_v(), None => g_field_1.clone() }))])), ("properties", (match &t_field_2 { Some(r) => r.to_v(), None => g_field_2.clone() })), ("allOf", v_field_3.clone()), ("dependentSchemas", obj_lit(vec![("demo_number", obj_lit(vec![("properties", obj_lit(vec![("demo_string", obj_lit(vec![("type", ui_schema_rust_engine::lit!("string")), ("minLength", n(2.0_f64))]))]))]))])), ("dependentRequired", obj_lit(vec![("demo_array2", arr(vec![ui_schema_rust_engine::lit!("demo_number")]))])), ("required", arr(vec![ui_schema_rust_engine::lit!("demo_number")]))])])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIEngineIntegration_locals_TestUIRenderer_lambda_12 (packages/ao-test-helpers/src/react/tests/UIEngineIntegration.locals.tsx)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:144#UIEngineIntegration_locals_TestUIRenderer_lambda_12
pub fn p_UIEngineIntegration_locals_TestUIRenderer_lambda_12(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !ui_schema_rust_engine::rt::TRACE.with(|t| t.get()) {
            
            return t_UIEngineIntegration_locals_TestUIRenderer_lambda_12(bound);
        }
    }
    let mut v_field_1 = ui_schema_rust_engine::rt::Lv::of(obj_lit(vec![("type", ui_schema_rust_engine::lit!("object")), ("properties", obj_lit(vec![("name", obj_lit(vec![("type", ui_schema_rust_engine::lit!("string"))])), ("children", obj_lit(vec![("type", ui_schema_rust_engine::lit!("array")), ("items", obj_lit(vec![("$ref", ui_schema_rust_engine::lit!("#/$defs/person"))])), ("default", arr(vec![]))]))])), ("if", obj_lit(vec![("properties", obj_lit(vec![("name", obj_lit(vec![("type", ui_schema_rust_engine::lit!("string")), ("const", ui_schema_rust_engine::lit!("Musterman"))]))]))])), ("then", obj_lit(vec![("properties", obj_lit(vec![("name", obj_lit(vec![("minLength", n(30.0_f64))]))]))]))]));
    let mut v_field_2 = ui_schema_rust_engine::rt::Lv::of(obj_lit(vec![("demo_string", obj_lit(vec![("type", ui_schema_rust_engine::lit!("string")), ("minLength", n(0.0_f64)), ("maxLength", n(6.0_f64))])), ("demo_number", obj_lit(vec![("$ref", ui_schema_rust_engine::lit!("#demo_number"))])), ("demo_array", obj_lit(vec![("type", ui_schema_rust_engine::lit!("array")), ("default", arr(vec![ui_schema_rust_engine::lit!("def-value")])), ("items", obj_lit(vec![("type", ui_schema_rust_engine::lit!("string"))]))])), ("demo_array2", obj_lit(vec![("type", ui_schema_rust_engine::lit!("array")), ("items", obj_lit(vec![("type", ui_schema_rust_engine::lit!("string"))]))])), ("person", obj_lit(vec![("$ref", ui_schema_rust_engine::lit!("#/$defs/person"))]))]));
    let mut v_field_3 = ui_schema_rust_engine::rt::Lv::of(arr(vec![obj_lit(vec![("if", obj_lit(vec![("type", ui_schema_rust_engine::lit!("object")), ("properties", obj_lit(vec![("demo_string", obj_lit(vec![("type", ui_schema_rust_engine::lit!("string")), ("const", ui_schema_rust_engine::lit!("test"))]))])), ("required", arr(vec![ui_schema_rust_engine::lit!("demo_string")]))])), ("then", obj_lit(vec![("properties", obj_lit(vec![("demo_string", obj_lit(vec![("widget", ui_schema_rust_engine::lit!("Text"))]))]))]))])]));
    return Ok((p_createMap_createOrderedMap(&[], &[obj_lit(vec![("type", ui_schema_rust_engine::lit!("object")), ("$defs", obj_lit(vec![("demo_number_def", obj_lit(vec![("$anchor", ui_schema_rust_engine::lit!("demo_number")), ("type", ui_schema_rust_engine::lit!("number")), ("multipleOf", n(5.0_f64)), ("maximum", n(50.0_f64))])), ("type_string", obj_lit(vec![("$id", ui_schema_rust_engine::lit!("#type_string"))])), ("person", v_field_1.clone())])), ("properties", v_field_2.clone()), ("allOf", v_field_3.clone()), ("dependentSchemas", obj_lit(vec![("demo_number", obj_lit(vec![("properties", obj_lit(vec![("demo_string", obj_lit(vec![("type", ui_schema_rust_engine::lit!("string")), ("minLength", n(2.0_f64))]))]))]))])), ("dependentRequired", obj_lit(vec![("demo_array2", arr(vec![ui_schema_rust_engine::lit!("demo_number")]))])), ("required", arr(vec![ui_schema_rust_engine::lit!("demo_number")]))])])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIEngineIntegration_locals_TestUIRenderer_lambda_13 (&std::rc::Rc<R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIEngineIntegration_locals_TestUIRenderer_lambda_13(bound: &[V], a_0: &std::rc::Rc<R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets>) -> R {
    if !ui_schema_rust_engine::rt::typed_stack_check() { return ui_schema_rust_engine::rt::typed_on_more_stack(|| t_UIEngineIntegration_locals_TestUIRenderer_lambda_13(bound, a_0)); }
    let mut t_actions: Option<std::rc::Rc<R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets>> = Some(a_0.clone());
    let mut g_actions = ui_schema_rust_engine::rt::Lv::undef();
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = bound_lent(bound, 0, &mut ao_h_setStore);
    let mut v_called_1 = ui_schema_rust_engine::rt::Lv::of(call_text(&v_setStore, &[(call_text(&(p_storeUpdater_storeUpdater_value(&[], &[])?), &[(match &t_actions { Some(r) => r.to_v(), None => g_actions.clone() })], "fn_2")?)], "setStore")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIEngineIntegration_locals_TestUIRenderer_lambda_13 (packages/ao-test-helpers/src/react/tests/UIEngineIntegration.locals.tsx)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:251#UIEngineIntegration_locals_TestUIRenderer_lambda_13
pub fn p_UIEngineIntegration_locals_TestUIRenderer_lambda_13(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !ui_schema_rust_engine::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            let Some(a_0) = R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_UIEngineIntegration_locals_TestUIRenderer_lambda_13(bound, &a_0);
        }
    }
    let v_actions: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setStore) };
    let mut v_called_1 = ui_schema_rust_engine::rt::Lv::of(call_text(&v_setStore, &[(call_text(&(p_storeUpdater_storeUpdater_value(&[], &[])?), &[v_actions.clone()], "fn_2")?)], "setStore")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIEngineIntegration_locals_TestUIRenderer_lambda_14 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIEngineIntegration_locals_TestUIRenderer_lambda_14(bound: &[V]) -> R {
    if !ui_schema_rust_engine::rt::typed_stack_check() { return ui_schema_rust_engine::rt::typed_on_more_stack(|| t_UIEngineIntegration_locals_TestUIRenderer_lambda_14(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_props = V::Undef;
    let v_props: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_props) };
    let mut v_t_4 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_value_1 = ui_schema_rust_engine::rt::Lv::of(p_UIEngineIntegration_locals_widgets_value(&[], &[])?);
    if (truthy(&member_lit(&v_props, "legacy")?)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_4, (p_UIEngineIntegration_locals_widgetPluginsLegacy_value(&[], &[])?));
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_4, (p_UIEngineIntegration_locals_widgetPlugins_value(&[], &[])?));
    }
    return Ok(merge_then(&[v_value_1.clone()], vec![("WidgetRenderer", declared_value(export_value(p_WidgetRenderer_WidgetRenderer, "WidgetRenderer", "WidgetRenderer_WidgetRenderer"), p_WidgetRenderer_WidgetRenderer as ProcFn)), ("widgetPlugins", v_t_4.clone())])?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIEngineIntegration_locals_TestUIRenderer_lambda_14 (packages/ao-test-helpers/src/react/tests/UIEngineIntegration.locals.tsx)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:255#UIEngineIntegration_locals_TestUIRenderer_lambda_14
pub fn p_UIEngineIntegration_locals_TestUIRenderer_lambda_14(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_props = V::Undef;
    let v_props: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_props) };
    let mut v_t_4 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_value_1 = ui_schema_rust_engine::rt::Lv::of(p_UIEngineIntegration_locals_widgets_value(&[], &[])?);
    if (truthy(&member_lit(&v_props, "legacy")?)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_4, (p_UIEngineIntegration_locals_widgetPluginsLegacy_value(&[], &[])?));
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_4, (p_UIEngineIntegration_locals_widgetPlugins_value(&[], &[])?));
    }
    return Ok(merge_then(&[v_value_1.clone()], vec![("WidgetRenderer", declared_value(export_value(p_WidgetRenderer_WidgetRenderer, "WidgetRenderer", "WidgetRenderer_WidgetRenderer"), p_WidgetRenderer_WidgetRenderer as ProcFn)), ("widgetPlugins", v_t_4.clone())])?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIEngineIntegration_locals_TestUIRenderer_lambda_15 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIEngineIntegration_locals_TestUIRenderer_lambda_15(bound: &[V]) -> R {
    if !ui_schema_rust_engine::rt::typed_stack_check() { return ui_schema_rust_engine::rt::typed_on_more_stack(|| t_UIEngineIntegration_locals_TestUIRenderer_lambda_15(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    let mut ao_h_props = V::Undef;
    let v_props: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_props) };
    let mut v_r_1 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_t_2 = ui_schema_rust_engine::rt::Lv::undef();
    if (truthy(&(if (truthy(&v_schema)) { not(&V::Bool(truthy(&member_lit(&v_props, "legacy")?))) } else { v_schema.clone() }))) {
        ui_schema_rust_engine::rt::put_v(&mut *v_r_1, p_SchemaResource_resourceFromSchema(&[], &[v_schema.clone(), obj(vec![])])?);
        if (kind_is(&*v_r_1, "error")) {
            return Ok(v_r_1.clone());
        } else {
            ui_schema_rust_engine::rt::put_v(&mut *v_t_2, v_r_1.clone());
        }
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_2, V::Undef);
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIEngineIntegration_locals_TestUIRenderer_lambda_15 (packages/ao-test-helpers/src/react/tests/UIEngineIntegration.locals.tsx)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:263#UIEngineIntegration_locals_TestUIRenderer_lambda_15
pub fn p_UIEngineIntegration_locals_TestUIRenderer_lambda_15(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    let mut ao_h_props = V::Undef;
    let v_props: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_props) };
    let mut v_r_1 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_t_2 = ui_schema_rust_engine::rt::Lv::undef();
    if (truthy(&(if (truthy(&v_schema)) { not(&V::Bool(truthy(&member_lit(&v_props, "legacy")?))) } else { v_schema.clone() }))) {
        ui_schema_rust_engine::rt::put_v(&mut *v_r_1, p_SchemaResource_resourceFromSchema(&[], &[v_schema.clone(), obj(vec![])])?);
        if (kind_is(&*v_r_1, "error")) {
            return Ok(v_r_1.clone());
        } else {
            ui_schema_rust_engine::rt::put_v(&mut *v_t_2, v_r_1.clone());
        }
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_2, V::Undef);
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIEngineIntegration_locals_TestUIRenderer_lambda_16 (&std::rc::Rc<R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIEngineIntegration_locals_TestUIRenderer_lambda_16(bound: &[V], a_0: &std::rc::Rc<R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets>) -> R {
    if !ui_schema_rust_engine::rt::typed_stack_check() { return ui_schema_rust_engine::rt::typed_on_more_stack(|| t_UIEngineIntegration_locals_TestUIRenderer_lambda_16(bound, a_0)); }
    let mut t_text: Option<std::rc::Rc<R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets>> = Some(a_0.clone());
    let mut g_text = ui_schema_rust_engine::rt::Lv::undef();
    return Ok((match &t_text { Some(r) => r.to_v(), None => g_text.clone() }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIEngineIntegration_locals_TestUIRenderer_lambda_16 (packages/ao-test-helpers/src/react/tests/UIEngineIntegration.locals.tsx)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:267#UIEngineIntegration_locals_TestUIRenderer_lambda_16
pub fn p_UIEngineIntegration_locals_TestUIRenderer_lambda_16(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !ui_schema_rust_engine::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_UIEngineIntegration_locals_TestUIRenderer_lambda_16(bound, &a_0);
        }
    }
    let v_text = args.get(0).unwrap_or(&V::Undef);
    return Ok((*v_text).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIEngineIntegration_locals_top_level_lambda_17 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIEngineIntegration_locals_top_level_lambda_17(bound: &[V], a_0: &V) -> R {
    if !ui_schema_rust_engine::rt::typed_stack_check() { return ui_schema_rust_engine::rt::typed_on_more_stack(|| t_UIEngineIntegration_locals_top_level_lambda_17(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = ui_schema_rust_engine::rt::Lv::of(destructure(v_arg_0, &ui_schema_rust_engine::lit!("children"), &V::Null)?);
    let mut v_children = ui_schema_rust_engine::rt::Lv::of((member_lit(v_arg_0, "children")?));
    return Ok((adapters::element(ui_schema_rust_engine::lit!("div"), &[("data-path", string_join(&((member_lit(v_arg_0, "storeKeys")?)), &ui_schema_rust_engine::lit!("."))?), ("className", ui_schema_rust_engine::lit!("group-renderer"))], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIEngineIntegration_locals_top_level_lambda_17 (packages/ao-test-helpers/src/react/tests/UIEngineIntegration.locals.tsx)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:57#UIEngineIntegration_locals_top_level_lambda_17
pub fn p_UIEngineIntegration_locals_top_level_lambda_17(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !ui_schema_rust_engine::rt::TRACE.with(|t| t.get()) {
            
            return t_UIEngineIntegration_locals_top_level_lambda_17(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = ui_schema_rust_engine::rt::Lv::of(destructure(v_arg_0, &ui_schema_rust_engine::lit!("children"), &V::Null)?);
    let mut v_children = ui_schema_rust_engine::rt::Lv::of((member_lit(v_arg_0, "children")?));
    return Ok((adapters::element(ui_schema_rust_engine::lit!("div"), &[("data-path", string_join(&((member_lit(v_arg_0, "storeKeys")?)), &ui_schema_rust_engine::lit!("."))?), ("className", ui_schema_rust_engine::lit!("group-renderer"))], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIEngineIntegration_locals_top_level_lambda_18 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIEngineIntegration_locals_top_level_lambda_18(bound: &[V], a_0: &V) -> R {
    if !ui_schema_rust_engine::rt::typed_stack_check() { return ui_schema_rust_engine::rt::typed_on_more_stack(|| t_UIEngineIntegration_locals_top_level_lambda_18(bound, a_0)); }
    let v_props: &V = a_0;
    let mut v_t_6 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_t_10 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_port_1 = ui_schema_rust_engine::rt::Lv::of(adapters::port("framework.fragment", &[], "")?);
    let mut v_port_2 = ui_schema_rust_engine::rt::Lv::of(adapters::element(ui_schema_rust_engine::lit!("span"), &[("data-path", string_join(&member_lit(v_props, "storeKeys")?, &ui_schema_rust_engine::lit!("."))?)], &[ui_schema_rust_engine::lit!("string-renderer")], "")?);
    let mut v_port_4 = ui_schema_rust_engine::rt::Lv::of(adapters::port("framework.element", &[ui_schema_rust_engine::lit!("span"), V::Null, (adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", member_lit(v_props, "schema")?), ("storeKeys", member_lit(v_props, "storeKeys")?)], &[], "")?)], "")?);
    if (truthy(&member_lit(v_props, "valid")?)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_6, V::Null);
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_6, (adapters::port("framework.element", &[ui_schema_rust_engine::lit!("span"), V::Null, ui_schema_rust_engine::lit!("string-with-error")], "")?));
    }
    let mut v_opt_7 = ui_schema_rust_engine::rt::Lv::of(member_lit(v_props, "errors")?);
    if (truthy(&(if ((strict_eq(&*v_opt_7, &V::Null)) || matches!(*v_opt_7, V::Undef)) { V::Undef } else { member_lit(&*v_opt_7, "size")? }))) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_10, (adapters::port("framework.element", &[ui_schema_rust_engine::lit!("span"), V::Null, (adapters::port("js.JSON.stringify", &[member_lit(v_props, "errors")?], "JSON.stringify")?)], "")?));
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_10, V::Null);
    }
    return Ok((adapters::port("framework.element", &[v_port_1.clone(), V::Null, v_port_2.clone(), v_port_4.clone(), v_t_6.clone(), v_t_10.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIEngineIntegration_locals_top_level_lambda_18 (packages/ao-test-helpers/src/react/tests/UIEngineIntegration.locals.tsx)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:95#UIEngineIntegration_locals_top_level_lambda_18
pub fn p_UIEngineIntegration_locals_top_level_lambda_18(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !ui_schema_rust_engine::rt::TRACE.with(|t| t.get()) {
            
            return t_UIEngineIntegration_locals_top_level_lambda_18(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_6 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_t_10 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_port_1 = ui_schema_rust_engine::rt::Lv::of(adapters::port("framework.fragment", &[], "")?);
    let mut v_port_2 = ui_schema_rust_engine::rt::Lv::of(adapters::element(ui_schema_rust_engine::lit!("span"), &[("data-path", string_join(&member_lit(v_props, "storeKeys")?, &ui_schema_rust_engine::lit!("."))?)], &[ui_schema_rust_engine::lit!("string-renderer")], "")?);
    let mut v_port_4 = ui_schema_rust_engine::rt::Lv::of(adapters::port("framework.element", &[ui_schema_rust_engine::lit!("span"), V::Null, (adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", member_lit(v_props, "schema")?), ("storeKeys", member_lit(v_props, "storeKeys")?)], &[], "")?)], "")?);
    if (truthy(&member_lit(v_props, "valid")?)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_6, V::Null);
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_6, (adapters::port("framework.element", &[ui_schema_rust_engine::lit!("span"), V::Null, ui_schema_rust_engine::lit!("string-with-error")], "")?));
    }
    let mut v_opt_7 = ui_schema_rust_engine::rt::Lv::of(member_lit(v_props, "errors")?);
    if (truthy(&(if ((strict_eq(&*v_opt_7, &V::Null)) || matches!(*v_opt_7, V::Undef)) { V::Undef } else { member_lit(&*v_opt_7, "size")? }))) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_10, (adapters::port("framework.element", &[ui_schema_rust_engine::lit!("span"), V::Null, (adapters::port("js.JSON.stringify", &[member_lit(v_props, "errors")?], "JSON.stringify")?)], "")?));
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_10, V::Null);
    }
    return Ok((adapters::port("framework.element", &[v_port_1.clone(), V::Null, v_port_2.clone(), v_port_4.clone(), v_t_6.clone(), v_t_10.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIEngineIntegration_locals_top_level_lambda_19 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIEngineIntegration_locals_top_level_lambda_19(bound: &[V], a_0: &V) -> R {
    if !ui_schema_rust_engine::rt::typed_stack_check() { return ui_schema_rust_engine::rt::typed_on_more_stack(|| t_UIEngineIntegration_locals_top_level_lambda_19(bound, a_0)); }
    let v_props: &V = a_0;
    let mut v_t_12 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_t_14 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_itemsSchema = ui_schema_rust_engine::rt::Lv::of((adapters::im_get(&(member_lit(v_props, "schema")?), &(ui_schema_rust_engine::lit!("items")), "props.schema.get")?));
    let mut v_port_2 = ui_schema_rust_engine::rt::Lv::of(adapters::port("framework.fragment", &[], "")?);
    let mut v_port_3 = ui_schema_rust_engine::rt::Lv::of(adapters::element(ui_schema_rust_engine::lit!("span"), &[("data-path", string_join(&member_lit(v_props, "storeKeys")?, &ui_schema_rust_engine::lit!("."))?)], &[ui_schema_rust_engine::lit!("array-renderer")], "")?);
    let mut v_port_5 = ui_schema_rust_engine::rt::Lv::of(adapters::port("framework.element", &[ui_schema_rust_engine::lit!("span"), V::Null, (adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", member_lit(v_props, "schema")?), ("storeKeys", member_lit(v_props, "storeKeys")?)], &[], "")?)], "")?);
    let mut v_t_7 = ui_schema_rust_engine::rt::Lv::of(v_itemsSchema.clone());
    if (truthy(&*v_t_7)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_7, not(&V::Bool(truthy(&(adapters::is_list_of(&*v_itemsSchema)?)))));
    }
    let mut v_t_9 = ui_schema_rust_engine::rt::Lv::of(v_t_7.clone());
    if (truthy(&*v_t_9)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_9, (adapters::is_list_of(&(member_lit(v_props, "value")?))?));
    }
    if (truthy(&*v_t_9)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_12, (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[member_lit(v_props, "value")?, proc_value(p_UIEngineIntegration_locals_top_level_lambda_19_lambda_51, vec![(*v_props).clone(), v_itemsSchema.clone()], "")], "props.value.map")?)], "")?));
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_12, V::Null);
    }
    if (truthy(&member_lit(v_props, "valid")?)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_14, V::Null);
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_14, (adapters::port("framework.element", &[ui_schema_rust_engine::lit!("span"), V::Null, ui_schema_rust_engine::lit!("array-with-error")], "")?));
    }
    return Ok((adapters::port("framework.element", &[v_port_2.clone(), V::Null, v_port_3.clone(), v_port_5.clone(), v_t_12.clone(), v_t_14.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIEngineIntegration_locals_top_level_lambda_19 (packages/ao-test-helpers/src/react/tests/UIEngineIntegration.locals.tsx)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:104#UIEngineIntegration_locals_top_level_lambda_19
pub fn p_UIEngineIntegration_locals_top_level_lambda_19(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !ui_schema_rust_engine::rt::TRACE.with(|t| t.get()) {
            
            return t_UIEngineIntegration_locals_top_level_lambda_19(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_12 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_t_14 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_itemsSchema = ui_schema_rust_engine::rt::Lv::of((adapters::im_get(&(member_lit(v_props, "schema")?), &(ui_schema_rust_engine::lit!("items")), "props.schema.get")?));
    let mut v_port_2 = ui_schema_rust_engine::rt::Lv::of(adapters::port("framework.fragment", &[], "")?);
    let mut v_port_3 = ui_schema_rust_engine::rt::Lv::of(adapters::element(ui_schema_rust_engine::lit!("span"), &[("data-path", string_join(&member_lit(v_props, "storeKeys")?, &ui_schema_rust_engine::lit!("."))?)], &[ui_schema_rust_engine::lit!("array-renderer")], "")?);
    let mut v_port_5 = ui_schema_rust_engine::rt::Lv::of(adapters::port("framework.element", &[ui_schema_rust_engine::lit!("span"), V::Null, (adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", member_lit(v_props, "schema")?), ("storeKeys", member_lit(v_props, "storeKeys")?)], &[], "")?)], "")?);
    let mut v_t_7 = ui_schema_rust_engine::rt::Lv::of(v_itemsSchema.clone());
    if (truthy(&*v_t_7)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_7, not(&V::Bool(truthy(&(adapters::is_list_of(&*v_itemsSchema)?)))));
    }
    let mut v_t_9 = ui_schema_rust_engine::rt::Lv::of(v_t_7.clone());
    if (truthy(&*v_t_9)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_9, (adapters::is_list_of(&(member_lit(v_props, "value")?))?));
    }
    if (truthy(&*v_t_9)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_12, (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[member_lit(v_props, "value")?, proc_value(p_UIEngineIntegration_locals_top_level_lambda_19_lambda_51, vec![(*v_props).clone(), v_itemsSchema.clone()], "")], "props.value.map")?)], "")?));
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_12, V::Null);
    }
    if (truthy(&member_lit(v_props, "valid")?)) {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_14, V::Null);
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_t_14, (adapters::port("framework.element", &[ui_schema_rust_engine::lit!("span"), V::Null, ui_schema_rust_engine::lit!("array-with-error")], "")?));
    }
    return Ok((adapters::port("framework.element", &[v_port_2.clone(), V::Null, v_port_3.clone(), v_port_5.clone(), v_t_12.clone(), v_t_14.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validator (made once)
/// @origin @ui-schema/json-schema@0.0.0/tests/mocks/ValidatorState.mock.ts:5#validator (made once)
pub fn p_ValidatorState_validator_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2 = ui_schema_rust_engine::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &ui_schema_rust_engine::lit!("ValidatorState_validator_value"))?) {
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("ValidatorState_validator_value"))?);
    } else {
        ui_schema_rust_engine::rt::put_v(&mut *v_r_2, p_Validator_Validator(&[], &[(p_StandardValidators_standardValidators_value(&[], &[])?)])?);
        let _ = put(&v_app, &ui_schema_rust_engine::lit!("ValidatorState_validator_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &ui_schema_rust_engine::lit!("ValidatorState_validator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIEngineIntegration_locals_top_level_lambda_19_lambda_51 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIEngineIntegration_locals_top_level_lambda_19_lambda_51(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !ui_schema_rust_engine::rt::typed_stack_check() { return ui_schema_rust_engine::rt::typed_on_more_stack(|| t_UIEngineIntegration_locals_top_level_lambda_19_lambda_51(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v__val: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_i: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_props = V::Undef;
    let v_props: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_props) };
    let mut ao_h_itemsSchema = V::Undef;
    let v_itemsSchema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_itemsSchema) };
    let mut v_port_1 = ui_schema_rust_engine::rt::Lv::of(adapters::lib_method("immutable.push", &[member_lit(&v_props, "storeKeys")?, v_i.clone()], "props.storeKeys.push")?);
    let mut v_port_2 = ui_schema_rust_engine::rt::Lv::of(adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("showValidity", member_lit(&v_props, "showValidity")?), ("storeKeys", v_port_1.clone()), ("schema", v_itemsSchema.clone()), ("parentSchema", member_lit(&v_props, "schema")?), ("noGrid", V::Bool(true))], &[], "")?);
    let mut v_port_3 = ui_schema_rust_engine::rt::Lv::of(adapters::element(ui_schema_rust_engine::lit!("div"), &[("style", obj_lit(vec![("display", ui_schema_rust_engine::lit!("flex")), ("flexDirection", ui_schema_rust_engine::lit!("column")), ("flexGrow", n(2.0_f64))]))], &[V::Null, v_port_2.clone()], "")?);
    return Ok((adapters::element(ui_schema_rust_engine::lit!("div"), &[("key", v_i.clone())], &[v_port_3.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIEngineIntegration_locals_top_level_lambda_19_lambda_51 (packages/ao-test-helpers/src/react/tests/UIEngineIntegration.locals.tsx)
/// @origin @ui-schema/react@0.0.0/tests/UIEngineIntegration.locals.tsx:109#UIEngineIntegration_locals_top_level_lambda_19_lambda_51
pub fn p_UIEngineIntegration_locals_top_level_lambda_19_lambda_51(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v__val: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_i: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_props = V::Undef;
    let v_props: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_props) };
    let mut ao_h_itemsSchema = V::Undef;
    let v_itemsSchema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_itemsSchema) };
    let mut v_port_1 = ui_schema_rust_engine::rt::Lv::of(adapters::lib_method("immutable.push", &[member_lit(&v_props, "storeKeys")?, v_i.clone()], "props.storeKeys.push")?);
    let mut v_port_2 = ui_schema_rust_engine::rt::Lv::of(adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("showValidity", member_lit(&v_props, "showValidity")?), ("storeKeys", v_port_1.clone()), ("schema", v_itemsSchema.clone()), ("parentSchema", member_lit(&v_props, "schema")?), ("noGrid", V::Bool(true))], &[], "")?);
    let mut v_port_3 = ui_schema_rust_engine::rt::Lv::of(adapters::element(ui_schema_rust_engine::lit!("div"), &[("style", obj_lit(vec![("display", ui_schema_rust_engine::lit!("flex")), ("flexDirection", ui_schema_rust_engine::lit!("column")), ("flexGrow", n(2.0_f64))]))], &[V::Null, v_port_2.clone()], "")?);
    return Ok((adapters::element(ui_schema_rust_engine::lit!("div"), &[("key", v_i.clone())], &[v_port_3.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {

        _ => ui_schema_rust_engine::by_name!(process_by_name(id), None),
    }
}
/// every other process by its model id (the runtime's "by-name" feature)
fn process_by_name(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "ValidatorState_newMockStateNested" => Some((p_ValidatorState_newMockStateNested as ProcFn, &[])),
        "ValidatorState_newMockState" => Some((p_ValidatorState_newMockState as ProcFn, &[])),
        "react_tests_MockSchemaProvider_MockWidgets_value" => Some((p_react_tests_MockSchemaProvider_MockWidgets_value as ProcFn, &[])),
        "react_tests_MockSchemaProvider_MockSchema_value" => Some((p_react_tests_MockSchemaProvider_MockSchema_value as ProcFn, &[])),
        "react_tests_MockSchemaProvider_MockSchemaProvider" => Some((p_react_tests_MockSchemaProvider_MockSchemaProvider as ProcFn, &["arg_0"])),
        "react_tests_MockSchemaProvider_MockSchemaMetaProvider" => Some((p_react_tests_MockSchemaProvider_MockSchemaMetaProvider as ProcFn, &["arg_0"])),
        "UIEngineIntegration_locals_widgets_value" => Some((p_UIEngineIntegration_locals_widgets_value as ProcFn, &[])),
        "UIEngineIntegration_locals_widgetPluginsLegacy_value" => Some((p_UIEngineIntegration_locals_widgetPluginsLegacy_value as ProcFn, &[])),
        "UIEngineIntegration_locals_widgetPlugins_value" => Some((p_UIEngineIntegration_locals_widgetPlugins_value as ProcFn, &[])),
        "UIEngineIntegration_locals_RootContainer" => Some((p_UIEngineIntegration_locals_RootContainer as ProcFn, &["arg_0"])),
        "UIEngineIntegration_locals_TestUIRenderer" => Some((p_UIEngineIntegration_locals_TestUIRenderer as ProcFn, &["props"])),
        "UIEngineIntegration_locals_validatePlain_value" => Some((p_UIEngineIntegration_locals_validatePlain_value as ProcFn, &[])),
        "UIEngineIntegration_locals_validate_value" => Some((p_UIEngineIntegration_locals_validate_value as ProcFn, &[])),
        "UIEngineIntegration_locals_top_level" => Some((p_UIEngineIntegration_locals_top_level as ProcFn, &[])),
        "ValidatorState_validate_value" => Some((p_ValidatorState_validate_value as ProcFn, &[])),
        "react_tests_MockSchemaProvider_MockWidgets_value_lambda_5" => Some((p_react_tests_MockSchemaProvider_MockWidgets_value_lambda_5 as ProcFn, &[])),
        "react_tests_MockSchemaProvider_MockWidgets_value_lambda_6" => Some((p_react_tests_MockSchemaProvider_MockWidgets_value_lambda_6 as ProcFn, &[])),
        "react_tests_MockSchemaProvider_MockSchemaProvider_lambda_7" => Some((p_react_tests_MockSchemaProvider_MockSchemaProvider_lambda_7 as ProcFn, &["schema"])),
        "react_tests_MockSchemaProvider_MockSchemaProvider_lambda_8" => Some((p_react_tests_MockSchemaProvider_MockSchemaProvider_lambda_8 as ProcFn, &["actions", "setStore"])),
        "react_tests_MockSchemaProvider_validate_value" => Some((p_react_tests_MockSchemaProvider_validate_value as ProcFn, &[])),
        "UIEngineIntegration_locals_widgetPluginsLegacy_value_lambda_9" => Some((p_UIEngineIntegration_locals_widgetPluginsLegacy_value_lambda_9 as ProcFn, &["arg_0"])),
        "UIEngineIntegration_locals_widgetPlugins_value_lambda_10" => Some((p_UIEngineIntegration_locals_widgetPlugins_value_lambda_10 as ProcFn, &["arg_0"])),
        "UIEngineIntegration_locals_TestUIRenderer_lambda_11" => Some((p_UIEngineIntegration_locals_TestUIRenderer_lambda_11 as ProcFn, &["props"])),
        "UIEngineIntegration_locals_TestUIRenderer_lambda_12" => Some((p_UIEngineIntegration_locals_TestUIRenderer_lambda_12 as ProcFn, &[])),
        "UIEngineIntegration_locals_TestUIRenderer_lambda_13" => Some((p_UIEngineIntegration_locals_TestUIRenderer_lambda_13 as ProcFn, &["actions", "setStore"])),
        "UIEngineIntegration_locals_TestUIRenderer_lambda_14" => Some((p_UIEngineIntegration_locals_TestUIRenderer_lambda_14 as ProcFn, &["props"])),
        "UIEngineIntegration_locals_TestUIRenderer_lambda_15" => Some((p_UIEngineIntegration_locals_TestUIRenderer_lambda_15 as ProcFn, &["schema", "props"])),
        "UIEngineIntegration_locals_TestUIRenderer_lambda_16" => Some((p_UIEngineIntegration_locals_TestUIRenderer_lambda_16 as ProcFn, &["text"])),
        "UIEngineIntegration_locals_top_level_lambda_17" => Some((p_UIEngineIntegration_locals_top_level_lambda_17 as ProcFn, &["arg_0"])),
        "UIEngineIntegration_locals_top_level_lambda_18" => Some((p_UIEngineIntegration_locals_top_level_lambda_18 as ProcFn, &["props"])),
        "UIEngineIntegration_locals_top_level_lambda_19" => Some((p_UIEngineIntegration_locals_top_level_lambda_19 as ProcFn, &["props"])),
        "ValidatorState_validator_value" => Some((p_ValidatorState_validator_value as ProcFn, &[])),
        "UIEngineIntegration_locals_top_level_lambda_19_lambda_51" => Some((p_UIEngineIntegration_locals_top_level_lambda_19_lambda_51 as ProcFn, &["_val", "i", "props", "itemsSchema"])),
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
pub const LIVE_OBJECTS: bool = true;

/// before anything else is called
pub fn init_library() -> Result<(), V> {
    library_init(&[p_UIEngineIntegration_locals_top_level as ProcFn])
}

/// one module's top level, run when the face loads that module
pub fn init_module(module: &str) -> Result<(), V> {
    match module {
        "packages/ao-test-helpers/src/react/tests/UIEngineIntegration.locals.tsx" => module_init(module, &[p_UIEngineIntegration_locals_top_level as ProcFn]),
        _ => Ok(()),
    }
}

/// every class by its model id
pub fn class(id: &str) -> Option<std::rc::Rc<Class>> {
    match id {

        _ => None,
    }
}

/// Joins the helpers to the runtime's registry, after the crate's own model.
pub fn register() {
    thread_local! { static DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    if DONE.with(|d| d.replace(true)) { return; }
    ui_schema_rust_engine::register();
    ui_schema_rust::register();
    ui_schema_rust_json_schema::register();
    ui_schema_rust_runtime::model::register(ui_schema_rust_runtime::model::Model { name: "test helpers", process, class, react_error_handler, live_objects: LIVE_OBJECTS, init_library, init_module });
}
