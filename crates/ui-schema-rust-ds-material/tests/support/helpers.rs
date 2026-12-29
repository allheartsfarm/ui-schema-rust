//! The original's test helpers (`packages/ds-material/tests/MockSchemaProvider.mock.tsx#MockSchemaMetaProvider`), translated by the pipeline
//! from their own read, for this crate's translated tests. Generated: do not edit by hand.
// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-test-helpers@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces, unused_imports)]
use ui_schema_rust_ds_material::rt::*;
use ui_schema_rust_ds_material::adapters;
use ui_schema_rust_ds_material::model::*;
use ui_schema_rust::model::*;
use ui_schema_rust_engine::model::*;
use ui_schema_rust_json_schema::model::*;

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
    fn default() -> Self { R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets { f_widgetName: None, f_schemaType: None, f_widgets: None, extra: Vec::new(), order: ui_schema_rust_ds_material::rt::order_empty(), view: Default::default() } }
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
        self.extra.push((ui_schema_rust_ds_material::rt::key_text(k), v));
        self.order = ui_schema_rust_ds_material::rt::order_add(&self.order, &[(3 + self.extra.len() - 1) as u16]);
    }
    /// the record as a plain object, its keys in the order they were set (a new object each time: the model proved
    /// its identity is never seen)
    pub fn to_v(self: &std::rc::Rc<Self>) -> V {
        if let Some(v) = self.view.get() { return v.clone(); }
        let v = self.view.get_or_init(|| self.make_view()).clone();
        ui_schema_rust_ds_material::rt::view_back_put(&v, self.clone());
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
                let ks: std::rc::Rc<Vec<std::rc::Rc<str>>> = std::rc::Rc::new(have.iter().map(|&c| ui_schema_rust_ds_material::rt::lit_key(Self::KEYS[c as usize])).collect());
                *k = Some((self.order.clone(), have.clone(), ks.clone()));
                ks
            });
            return ui_schema_rust_ds_material::rt::obj_shared(&keys, vals);
        }
        let mut kv: Vec<(std::rc::Rc<str>, V)> = Vec::with_capacity(self.order.len());
        for &c in self.order.iter() {
            let c = c as usize;
            if c < 3 { if let Some(v) = self.field_v(c) { kv.push((ui_schema_rust_ds_material::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 3) { kv.push((k.clone(), v.clone())); }
        }
        ui_schema_rust_ds_material::rt::obj_of(kv)
    }
    /// a plain object read as this record: None for anything else (a class instance, an object with accessors or a
    /// prototype, a declared key holding a value of another kind), which takes the general path
    pub fn from_v(v: &V) -> Option<std::rc::Rc<Self>> {
        // a view this record (or one like it) made, read back: the record itself
        if let Some(r) = ui_schema_rust_ds_material::rt::view_back_get::<Self>(v) { return Some(r); }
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
            let r = std::rc::Rc::new(r); ui_schema_rust_ds_material::rt::view_back_put(v, r.clone());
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
        r.order = ui_schema_rust_ds_material::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); ui_schema_rust_ds_material::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
// typed record R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets }

/// MockWidgets (made once)
/// @origin @ui-schema/ds-material@0.0.0/tests/MockSchemaProvider.mock.tsx:19#MockWidgets (made once)
pub fn p_ds_material_tests_MockSchemaProvider_MockWidgets_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_ds_material_tests_MockSchemaProvider_MockWidgets_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_ds_material_tests_MockSchemaProvider_MockWidgets_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &ui_schema_rust_ds_material::lit!("ds_material_tests_MockSchemaProvider_MockWidgets_value"))?) {
        return Ok(property(&v_app, &ui_schema_rust_ds_material::lit!("ds_material_tests_MockSchemaProvider_MockWidgets_value"))?);
    } else {
        let _ = put(&v_app, &ui_schema_rust_ds_material::lit!("ds_material_tests_MockSchemaProvider_MockWidgets_value"), obj_lit(vec![("ErrorFallback", ui_schema_rust_ds_material::rt::with_typed(export_value(p_ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_1, "ErrorFallback", "ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_1"), 2876370679, t_ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_1 as usize)), ("GroupRenderer", ui_schema_rust_ds_material::rt::with_typed(export_value(p_ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_2, "GroupRenderer", "ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_2"), 2876370679, t_ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_2 as usize)), ("widgetPlugins", arr(vec![])), ("WidgetRenderer", declared_value(export_value(p_WidgetRenderer_WidgetRenderer, "WidgetRenderer", "WidgetRenderer_WidgetRenderer"), p_WidgetRenderer_WidgetRenderer as ProcFn)), ("widgets", obj(vec![]))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &ui_schema_rust_ds_material::lit!("ds_material_tests_MockSchemaProvider_MockWidgets_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// MockSchema (made once)
/// @origin @ui-schema/ds-material@0.0.0/tests/MockSchemaProvider.mock.tsx:29#MockSchema (made once)
pub fn p_ds_material_tests_MockSchemaProvider_MockSchema_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1 = ui_schema_rust_ds_material::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &ui_schema_rust_ds_material::lit!("ds_material_tests_MockSchemaProvider_MockSchema_value"))?) {
        return Ok(property(&v_app, &ui_schema_rust_ds_material::lit!("ds_material_tests_MockSchemaProvider_MockSchema_value"))?);
    } else {
        ui_schema_rust_ds_material::rt::put_v(&mut *v_r_1, p_createMap_createOrderedMap(&[], &[obj_lit(vec![("type", ui_schema_rust_ds_material::lit!("object"))])])?);
        let _ = put(&v_app, &ui_schema_rust_ds_material::lit!("ds_material_tests_MockSchemaProvider_MockSchema_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &ui_schema_rust_ds_material::lit!("ds_material_tests_MockSchemaProvider_MockSchema_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// MockSchemaProvider (packages/ao-test-helpers/src/ds-material/tests/MockSchemaProvider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/tests/MockSchemaProvider.mock.tsx:35#MockSchemaProvider
pub fn p_ds_material_tests_MockSchemaProvider_MockSchemaProvider(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_9 = ui_schema_rust_ds_material::rt::Lv::undef();
    let mut v_port_11 = ui_schema_rust_ds_material::rt::Lv::undef();
    let mut v_port_12 = ui_schema_rust_ds_material::rt::Lv::undef();
    let mut v_check_1 = ui_schema_rust_ds_material::rt::Lv::of(destructure(v_arg_0, &ui_schema_rust_ds_material::lit!("t"), &V::Null)?);
    let mut v_t = ui_schema_rust_ds_material::rt::Lv::of((member_lit(v_arg_0, "t")?));
    let mut v_widgets = ui_schema_rust_ds_material::rt::Lv::of((member_lit(v_arg_0, "widgets")?));
    let mut v_schema = ui_schema_rust_ds_material::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_port_6 = ui_schema_rust_ds_material::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[proc_value(p_ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_3, vec![v_schema.clone()], "")]) /* state.cell */)?)], "")?);
    let mut v_done_7 = ui_schema_rust_ds_material::rt::Lv::of(V::Bool(false));
    let mut v_part_8 = ui_schema_rust_ds_material::rt::Lv::undef();
    if truthy(&not(&*v_done_7)) {
        ui_schema_rust_ds_material::rt::put_v(&mut *v_port_9, adapters::loop_port("next", &[v_port_6.clone()], "")?);
        if truthy(&member_lit(&*v_port_9, "done")?) {
            ui_schema_rust_ds_material::rt::put_v(&mut *v_done_7, V::Bool(true));
        } else {
            ui_schema_rust_ds_material::rt::put_v(&mut *v_part_8, member_lit(&*v_port_9, "value")?);
        }
    }
    let mut v_store = ui_schema_rust_ds_material::rt::Lv::of(v_part_8.clone());
    let mut v_part_10 = ui_schema_rust_ds_material::rt::Lv::undef();
    if truthy(&not(&*v_done_7)) {
        ui_schema_rust_ds_material::rt::put_v(&mut *v_port_11, adapters::loop_port("next", &[v_port_6.clone()], "")?);
        if truthy(&member_lit(&*v_port_11, "done")?) {
            ui_schema_rust_ds_material::rt::put_v(&mut *v_done_7, V::Bool(true));
        } else {
            ui_schema_rust_ds_material::rt::put_v(&mut *v_part_10, member_lit(&*v_port_11, "value")?);
        }
    }
    let mut v_setStore = ui_schema_rust_ds_material::rt::Lv::of(v_part_10.clone());
    if truthy(&not(&*v_done_7)) {
        ui_schema_rust_ds_material::rt::put_v(&mut *v_port_12, adapters::port("js.iteratorClose", &[v_port_6.clone()], "")?);
    }
    let mut v_onChange = ui_schema_rust_ds_material::rt::Lv::of((adapters::derived_fn(&[ui_schema_rust_ds_material::rt::with_typed(proc_value(p_ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_4, vec![v_setStore.clone()], ""), 2036924390, t_ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_4 as usize), arr(vec![v_setStore.clone()])]) /* state.derived-function */?));
    let mut v_value_14 = ui_schema_rust_ds_material::rt::Lv::of(p_ds_material_tests_MockSchemaProvider_validate_value(&[], &[])?);
    let mut v_port_15 = ui_schema_rust_ds_material::rt::Lv::of(adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("isRoot", V::Bool(true)), ("schema", v_schema.clone())], &[], "")?);
    let mut v_port_16 = ui_schema_rust_ds_material::rt::Lv::of(adapters::element(declared_value(proc_value(p_UIStoreProvider_UIStoreProvider, vec![], "UIStoreProvider"), p_UIStoreProvider_UIStoreProvider as ProcFn), &[("store", v_store.clone()), ("onChange", v_onChange.clone())], &[v_port_15.clone()], "")?);
    return Ok((adapters::element(declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn), &[("binding", v_widgets.clone()), ("t", (if (truthy(&*v_t)) { v_t.clone() } else { declared_value(proc_value(p_TranslatorRelative_translatorRelative, vec![], "translatorRelative"), p_TranslatorRelative_translatorRelative as ProcFn) })), ("validate", v_value_14.clone())], &[v_port_16.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider(bound: &[V], a_0: &V) -> R {
    if !ui_schema_rust_ds_material::rt::typed_stack_check() { return ui_schema_rust_ds_material::rt::typed_on_more_stack(|| t_ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = ui_schema_rust_ds_material::rt::Lv::of(destructure(v_arg_0, &ui_schema_rust_ds_material::lit!("t"), &V::Null)?);
    let mut v_t = ui_schema_rust_ds_material::rt::Lv::of((member_lit(v_arg_0, "t")?));
    let mut v_widgets = ui_schema_rust_ds_material::rt::Lv::of((member_lit(v_arg_0, "widgets")?));
    let mut v_children = ui_schema_rust_ds_material::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_value_5 = ui_schema_rust_ds_material::rt::Lv::of(p_ds_material_tests_MockSchemaProvider_validate_value(&[], &[])?);
    return Ok((adapters::element(declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn), &[("binding", v_widgets.clone()), ("t", (if (truthy(&*v_t)) { v_t.clone() } else { declared_value(proc_value(p_TranslatorRelative_translatorRelative, vec![], "translatorRelative"), p_TranslatorRelative_translatorRelative as ProcFn) })), ("validate", v_value_5.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// MockSchemaMetaProvider (packages/ao-test-helpers/src/ds-material/tests/MockSchemaProvider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/tests/MockSchemaProvider.mock.tsx:63#MockSchemaMetaProvider
pub fn p_ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !ui_schema_rust_ds_material::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = ui_schema_rust_ds_material::rt::Lv::of(destructure(v_arg_0, &ui_schema_rust_ds_material::lit!("t"), &V::Null)?);
    let mut v_t = ui_schema_rust_ds_material::rt::Lv::of((member_lit(v_arg_0, "t")?));
    let mut v_widgets = ui_schema_rust_ds_material::rt::Lv::of((member_lit(v_arg_0, "widgets")?));
    let mut v_children = ui_schema_rust_ds_material::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_value_5 = ui_schema_rust_ds_material::rt::Lv::of(p_ds_material_tests_MockSchemaProvider_validate_value(&[], &[])?);
    return Ok((adapters::element(declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn), &[("binding", v_widgets.clone()), ("t", (if (truthy(&*v_t)) { v_t.clone() } else { declared_value(proc_value(p_TranslatorRelative_translatorRelative, vec![], "translatorRelative"), p_TranslatorRelative_translatorRelative as ProcFn) })), ("validate", v_value_5.clone())], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_1 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_1(bound: &[V]) -> R {
    if !ui_schema_rust_ds_material::rt::typed_stack_check() { return ui_schema_rust_ds_material::rt::typed_on_more_stack(|| t_ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_1(bound)); }
    return Ok(V::Null);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_1 (packages/ao-test-helpers/src/ds-material/tests/MockSchemaProvider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/tests/MockSchemaProvider.mock.tsx:20#ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_1
pub fn p_ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_1(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !ui_schema_rust_ds_material::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_1(bound);
        }
    }
    return Ok(V::Null);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_2 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_2(bound: &[V]) -> R {
    if !ui_schema_rust_ds_material::rt::typed_stack_check() { return ui_schema_rust_ds_material::rt::typed_on_more_stack(|| t_ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_2(bound)); }
    return Ok(V::Null);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_2 (packages/ao-test-helpers/src/ds-material/tests/MockSchemaProvider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/tests/MockSchemaProvider.mock.tsx:21#ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_2
pub fn p_ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_2(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !ui_schema_rust_ds_material::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_2(bound);
        }
    }
    return Ok(V::Null);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_3 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_3(bound: &[V]) -> R {
    if !ui_schema_rust_ds_material::rt::typed_stack_check() { return ui_schema_rust_ds_material::rt::typed_on_more_stack(|| t_ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_3(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    let mut v_t_2 = ui_schema_rust_ds_material::rt::Lv::of(v_schema.clone());
    if (truthy(&*v_t_2)) {
        ui_schema_rust_ds_material::rt::put_v(&mut *v_t_2, (method_call(&v_schema, &ui_schema_rust_ds_material::lit!("get"), &[ui_schema_rust_ds_material::lit!("type")], false, false, "schema.get")?));
    }
    return Ok((p_UIStore_createEmptyStore(&[], &[v_t_2.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_3 (packages/ao-test-helpers/src/ds-material/tests/MockSchemaProvider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/tests/MockSchemaProvider.mock.tsx:39#ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_3
pub fn p_ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_3(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    let mut v_t_2 = ui_schema_rust_ds_material::rt::Lv::of(v_schema.clone());
    if (truthy(&*v_t_2)) {
        ui_schema_rust_ds_material::rt::put_v(&mut *v_t_2, (method_call(&v_schema, &ui_schema_rust_ds_material::lit!("get"), &[ui_schema_rust_ds_material::lit!("type")], false, false, "schema.get")?));
    }
    return Ok((p_UIStore_createEmptyStore(&[], &[v_t_2.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_4 (&std::rc::Rc<R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_4(bound: &[V], a_0: &std::rc::Rc<R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets>) -> R {
    if !ui_schema_rust_ds_material::rt::typed_stack_check() { return ui_schema_rust_ds_material::rt::typed_on_more_stack(|| t_ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_4(bound, a_0)); }
    let mut t_actions: Option<std::rc::Rc<R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets>> = Some(a_0.clone());
    let mut g_actions = ui_schema_rust_ds_material::rt::Lv::undef();
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = bound_lent(bound, 0, &mut ao_h_setStore);
    let mut v_called_1 = ui_schema_rust_ds_material::rt::Lv::of(call_text(&v_setStore, &[(call_text(&(p_storeUpdater_storeUpdater_value(&[], &[])?), &[(match &t_actions { Some(r) => r.to_v(), None => g_actions.clone() })], "fn_2")?)], "setStore")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_4 (packages/ao-test-helpers/src/ds-material/tests/MockSchemaProvider.tsx)
/// @origin @ui-schema/ds-material@0.0.0/tests/MockSchemaProvider.mock.tsx:41#ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_4
pub fn p_ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_4(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !ui_schema_rust_ds_material::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            let Some(a_0) = R_WidgetRendererWidgetRenderer_WidgetNameSchemaTypeWidgets::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_4(bound, &a_0);
        }
    }
    let v_actions: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setStore) };
    let mut v_called_1 = ui_schema_rust_ds_material::rt::Lv::of(call_text(&v_setStore, &[(call_text(&(p_storeUpdater_storeUpdater_value(&[], &[])?), &[v_actions.clone()], "fn_2")?)], "setStore")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validate (made once)
/// @origin @ui-schema/ds-material@0.0.0/tests/MockSchemaProvider.mock.tsx:27#validate (made once)
pub fn p_ds_material_tests_MockSchemaProvider_validate_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2 = ui_schema_rust_ds_material::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &ui_schema_rust_ds_material::lit!("ds_material_tests_MockSchemaProvider_validate_value"))?) {
        return Ok(property(&v_app, &ui_schema_rust_ds_material::lit!("ds_material_tests_MockSchemaProvider_validate_value"))?);
    } else {
        ui_schema_rust_ds_material::rt::put_v(&mut *v_r_2, p_Validator_Validator(&[], &[(p_StandardValidators_standardValidators_value(&[], &[])?)])?);
        let _ = put(&v_app, &ui_schema_rust_ds_material::lit!("ds_material_tests_MockSchemaProvider_validate_value"), member_lit(&*v_r_2, "validate")?).map(|_| V::Null)?;
        return Ok(property(&v_app, &ui_schema_rust_ds_material::lit!("ds_material_tests_MockSchemaProvider_validate_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {

        _ => ui_schema_rust_ds_material::by_name!(process_by_name(id), None),
    }
}
/// every other process by its model id (the runtime's "by-name" feature)
fn process_by_name(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "ds_material_tests_MockSchemaProvider_MockWidgets_value" => Some((p_ds_material_tests_MockSchemaProvider_MockWidgets_value as ProcFn, &[])),
        "ds_material_tests_MockSchemaProvider_MockSchema_value" => Some((p_ds_material_tests_MockSchemaProvider_MockSchema_value as ProcFn, &[])),
        "ds_material_tests_MockSchemaProvider_MockSchemaProvider" => Some((p_ds_material_tests_MockSchemaProvider_MockSchemaProvider as ProcFn, &["arg_0"])),
        "ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider" => Some((p_ds_material_tests_MockSchemaProvider_MockSchemaMetaProvider as ProcFn, &["arg_0"])),
        "ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_1" => Some((p_ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_1 as ProcFn, &[])),
        "ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_2" => Some((p_ds_material_tests_MockSchemaProvider_MockWidgets_value_lambda_2 as ProcFn, &[])),
        "ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_3" => Some((p_ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_3 as ProcFn, &["schema"])),
        "ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_4" => Some((p_ds_material_tests_MockSchemaProvider_MockSchemaProvider_lambda_4 as ProcFn, &["actions", "setStore"])),
        "ds_material_tests_MockSchemaProvider_validate_value" => Some((p_ds_material_tests_MockSchemaProvider_validate_value as ProcFn, &[])),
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

/// Joins the helpers to the runtime's registry, after the crate's own model.
pub fn register() {
    thread_local! { static DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    if DONE.with(|d| d.replace(true)) { return; }
    ui_schema_rust_ds_material::register();
    ui_schema_rust::register();
    ui_schema_rust_engine::register();
    ui_schema_rust_json_schema::register();
    ui_schema_rust_runtime::model::register(ui_schema_rust_runtime::model::Model { name: "test helpers", process, class, react_error_handler, live_objects: LIVE_OBJECTS, init_library, init_module });
}
