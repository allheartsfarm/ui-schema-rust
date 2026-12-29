// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust_engine::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust::model::*;


/// UIStoreProRecord (made once)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:35#UIStoreProRecord (made once)
pub fn p_UIStorePro_UIStoreProRecord_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1 = crate::rt::Lv::undef();
    let mut v_port_3 = crate::rt::Lv::undef();
    let mut v_port_4 = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIStorePro_UIStoreProRecord_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIStorePro_UIStoreProRecord_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_1, p_UIStore_createEmptyStore(&[], &[crate::lit!("object")])?);
        crate::rt::put_v(&mut *v_port_3, adapters::port("immutable.List", &[arr(vec![(p_UIStore_createEmptyStore(&[], &[crate::lit!("object")])?)])], "List")?);
        crate::rt::put_v(&mut *v_port_4, adapters::port("immutable.Map", &[], "Map")?);
        crate::rt::put_v(&mut *v_port_5, adapters::port("immutable.Record", &[obj_lit(vec![("activeIndex", n(0.0_f64)), ("current", v_r_1.clone()), ("list", v_port_3.clone()), ("opts", v_port_4.clone())])], "Record")?);
        let _ = put(&v_app, &crate::lit!("UIStorePro_UIStoreProRecord_value"), v_port_5.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIStorePro_UIStoreProRecord_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStorePro (a new one)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:42#UIStorePro (a new one)
pub fn p_UIStorePro_UIStorePro_init(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    return Ok((*v_this).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStorePro_makeStorePro (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStorePro_makeStorePro(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStorePro_makeStorePro(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.clone(), a_1.clone()];
    let args: &[V] = &ao_typed_args;
    let v_type = args.get(0).unwrap_or(&V::Undef);
    let mut v_initialStore = arg(args, 1);
    if matches!(v_initialStore, V::Undef) {
        crate::rt::put_v(&mut v_initialStore, V::Undef);
    }
    let mut v_t_3 = crate::rt::Lv::of(v_initialStore.clone());
    if !(truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, (p_UIStore_createEmptyStore(&[], &[(*v_type).clone()])?));
    }
    let mut v_t_5 = crate::rt::Lv::of(v_initialStore.clone());
    if !(truthy(&*v_t_5)) {
        crate::rt::put_v(&mut *v_t_5, (p_UIStore_createEmptyStore(&[], &[(*v_type).clone()])?));
    }
    let mut v_port_6 = crate::rt::Lv::of(adapters::port("immutable.List", &[arr(vec![v_t_5.clone()])], "List")?);
    let mut v_port_7 = crate::rt::Lv::of(adapters::port("immutable.Map", &[], "Map")?);
    return Ok((class_new(class_UIStorePro_UIStorePro(), &[obj_lit(vec![("activeIndex", n(0.0_f64)), ("current", v_t_3.clone()), ("list", v_port_6.clone()), ("opts", v_port_7.clone())])])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// makeStorePro (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:47#makeStorePro
pub fn p_UIStorePro_makeStorePro(bound: &[V], args: &[V]) -> R {
    let v_type = args.get(0).unwrap_or(&V::Undef);
    let mut v_initialStore = arg(args, 1);
    if matches!(v_initialStore, V::Undef) {
        crate::rt::put_v(&mut v_initialStore, V::Undef);
    }
    let mut v_t_3 = crate::rt::Lv::of(v_initialStore.clone());
    if !(truthy(&*v_t_3)) {
        crate::rt::put_v(&mut *v_t_3, (p_UIStore_createEmptyStore(&[], &[(*v_type).clone()])?));
    }
    let mut v_t_5 = crate::rt::Lv::of(v_initialStore.clone());
    if !(truthy(&*v_t_5)) {
        crate::rt::put_v(&mut *v_t_5, (p_UIStore_createEmptyStore(&[], &[(*v_type).clone()])?));
    }
    let mut v_port_6 = crate::rt::Lv::of(adapters::port("immutable.List", &[arr(vec![v_t_5.clone()])], "List")?);
    let mut v_port_7 = crate::rt::Lv::of(adapters::port("immutable.Map", &[], "Map")?);
    return Ok((class_new(class_UIStorePro_UIStorePro(), &[obj_lit(vec![("activeIndex", n(0.0_f64)), ("current", v_t_3.clone()), ("list", v_port_6.clone()), ("opts", v_port_7.clone())])])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStorePro_toHistory (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStorePro_toHistory(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStorePro_toHistory(bound, a_0, a_1)); }
    let v_prevStore: &V = a_0;
    let v_index: &V = a_1;
    let mut v_port_1 = crate::rt::Lv::undef();
    if (truthy(&(match (v_index,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) >= 0.0_f64)), _ => compare("ge", v_index, &n(0.0_f64))? })) && truthy(&compare("lt", v_index, &member_lit(&member_lit(v_prevStore, "list")?, "size")?)?)) {
        crate::rt::put_v(&mut *v_port_1, adapters::im_get(&(member_lit(v_prevStore, "list")?), &(*v_index), "prevStore.list.get")?);
        return Ok((adapters::lib_method("immutable.set", &[(adapters::lib_method("immutable.set", &[(*v_prevStore).clone(), crate::lit!("current"), v_port_1.clone()], "")?), crate::lit!("activeIndex"), (*v_index).clone()], "")?));
    } else {
        return Ok((*v_prevStore).clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// toHistory (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:74#toHistory
pub fn p_UIStorePro_toHistory(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIStorePro_toHistory(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_prevStore = args.get(0).unwrap_or(&V::Undef);
    let v_index = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::undef();
    if (truthy(&(match (v_index,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) >= 0.0_f64)), _ => compare("ge", v_index, &n(0.0_f64))? })) && truthy(&compare("lt", v_index, &member_lit(&member_lit(v_prevStore, "list")?, "size")?)?)) {
        crate::rt::put_v(&mut *v_port_1, adapters::im_get(&(member_lit(v_prevStore, "list")?), &(*v_index), "prevStore.list.get")?);
        return Ok((adapters::lib_method("immutable.set", &[(adapters::lib_method("immutable.set", &[(*v_prevStore).clone(), crate::lit!("current"), v_port_1.clone()], "")?), crate::lit!("activeIndex"), (*v_index).clone()], "")?));
    } else {
        return Ok((*v_prevStore).clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStorePro_useStorePro (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStorePro_useStorePro(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStorePro_useStorePro(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    let mut v_port_19 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("debounceTime"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(v_arg_0, "debounceTime")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, n(380.0_f64));
    }
    let mut v_debounceTime = crate::rt::Lv::of(v_part_2.clone());
    let mut v_part_3 = crate::rt::Lv::of(member_lit(v_arg_0, "updateRate")?);
    if matches!(*v_part_3, V::Undef) {
        crate::rt::put_v(&mut *v_part_3, n(6.0_f64));
    }
    let mut v_updateRate = crate::rt::Lv::of(v_part_3.clone());
    let mut v_part_4 = crate::rt::Lv::of(member_lit(v_arg_0, "type")?);
    if matches!(*v_part_4, V::Undef) {
        crate::rt::put_v(&mut *v_part_4, member_lit(&(p_UIStorePro_defaultStoreOptions_value(&[], &[])?), "type")?);
    }
    let mut v_type = crate::rt::Lv::of(v_part_4.clone());
    let mut v_part_6 = crate::rt::Lv::of(member_lit(v_arg_0, "initialStore")?);
    if matches!(*v_part_6, V::Undef) {
        crate::rt::put_v(&mut *v_part_6, V::Undef);
    }
    let mut v_initialStore = crate::rt::Lv::of(v_part_6.clone());
    let mut v_storeUpdater = crate::rt::Lv::of((member_lit(v_arg_0, "storeUpdater")?));
    let mut v_timer = crate::rt::Lv::of((adapters::ref_cell(&[V::Undef]) /* state.ref */?));
    let mut v_historyChangeRater = crate::rt::Lv::of((adapters::ref_cell(&[(p_UIStorePro_initialChangeRater_value(&[], &[])?)]) /* state.ref */?));
    let mut v_historyDebounce = crate::rt::Lv::of((adapters::ref_cell(&[arr(vec![])]) /* state.ref */?));
    let mut v_port_13 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[proc_value(p_UIStorePro_useStorePro_lambda_151, vec![v_type.clone(), v_initialStore.clone()], "")]) /* state.cell */)?)], "")?);
    let mut v_done_14 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_15 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_14)) {
        crate::rt::put_v(&mut *v_port_16, adapters::loop_port("next", &[v_port_13.clone()], "")?);
        if truthy(&member_lit(&*v_port_16, "done")?) {
            crate::rt::put_v(&mut *v_done_14, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_15, member_lit(&*v_port_16, "value")?);
        }
    }
    let mut v_store = crate::rt::Lv::of(v_part_15.clone());
    let mut v_part_17 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_14)) {
        crate::rt::put_v(&mut *v_port_18, adapters::loop_port("next", &[v_port_13.clone()], "")?);
        if truthy(&member_lit(&*v_port_18, "done")?) {
            crate::rt::put_v(&mut *v_done_14, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_17, member_lit(&*v_port_18, "value")?);
        }
    }
    let mut v_setStore = crate::rt::Lv::of(v_part_17.clone());
    if truthy(&not(&*v_done_14)) {
        crate::rt::put_v(&mut *v_port_19, adapters::port("js.iteratorClose", &[v_port_13.clone()], "")?);
    }
    let mut v_onChange = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_UIStorePro_useStorePro_lambda_152, vec![v_setStore.clone(), v_storeUpdater.clone(), v_historyChangeRater.clone(), v_updateRate.clone(), v_historyDebounce.clone(), v_timer.clone(), v_debounceTime.clone()], ""), arr(vec![v_storeUpdater.clone(), v_updateRate.clone(), v_debounceTime.clone()])]) /* state.derived-function */?));
    let mut v_redoHistory = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_UIStorePro_useStorePro_lambda_153, vec![v_setStore.clone()], ""), arr(vec![v_setStore.clone()])]) /* state.derived-function */?));
    let mut v_undoHistory = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_UIStorePro_useStorePro_lambda_154, vec![v_setStore.clone()], ""), arr(vec![v_setStore.clone()])]) /* state.derived-function */?));
    return Ok(obj_lit(vec![("reset", ((adapters::derived_fn(&[proc_value(p_UIStorePro_useStorePro_lambda_155, vec![v_timer.clone(), v_historyDebounce.clone(), v_historyChangeRater.clone(), v_setStore.clone()], ""), arr(vec![v_timer.clone(), v_historyDebounce.clone(), v_historyChangeRater.clone(), v_setStore.clone()])]) /* state.derived-function */?))), ("onChange", v_onChange.clone()), ("redoHistory", v_redoHistory.clone()), ("undoHistory", v_undoHistory.clone()), ("store", v_store.clone()), ("setStore", v_setStore.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// useStorePro (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:87#useStorePro
pub fn p_UIStorePro_useStorePro(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIStorePro_useStorePro(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    let mut v_port_19 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("debounceTime"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(v_arg_0, "debounceTime")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, n(380.0_f64));
    }
    let mut v_debounceTime = crate::rt::Lv::of(v_part_2.clone());
    let mut v_part_3 = crate::rt::Lv::of(member_lit(v_arg_0, "updateRate")?);
    if matches!(*v_part_3, V::Undef) {
        crate::rt::put_v(&mut *v_part_3, n(6.0_f64));
    }
    let mut v_updateRate = crate::rt::Lv::of(v_part_3.clone());
    let mut v_part_4 = crate::rt::Lv::of(member_lit(v_arg_0, "type")?);
    if matches!(*v_part_4, V::Undef) {
        crate::rt::put_v(&mut *v_part_4, member_lit(&(p_UIStorePro_defaultStoreOptions_value(&[], &[])?), "type")?);
    }
    let mut v_type = crate::rt::Lv::of(v_part_4.clone());
    let mut v_part_6 = crate::rt::Lv::of(member_lit(v_arg_0, "initialStore")?);
    if matches!(*v_part_6, V::Undef) {
        crate::rt::put_v(&mut *v_part_6, V::Undef);
    }
    let mut v_initialStore = crate::rt::Lv::of(v_part_6.clone());
    let mut v_storeUpdater = crate::rt::Lv::of((member_lit(v_arg_0, "storeUpdater")?));
    let mut v_timer = crate::rt::Lv::of((adapters::ref_cell(&[V::Undef]) /* state.ref */?));
    let mut v_historyChangeRater = crate::rt::Lv::of((adapters::ref_cell(&[(p_UIStorePro_initialChangeRater_value(&[], &[])?)]) /* state.ref */?));
    let mut v_historyDebounce = crate::rt::Lv::of((adapters::ref_cell(&[arr(vec![])]) /* state.ref */?));
    let mut v_port_13 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[proc_value(p_UIStorePro_useStorePro_lambda_151, vec![v_type.clone(), v_initialStore.clone()], "")]) /* state.cell */)?)], "")?);
    let mut v_done_14 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_15 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_14)) {
        crate::rt::put_v(&mut *v_port_16, adapters::loop_port("next", &[v_port_13.clone()], "")?);
        if truthy(&member_lit(&*v_port_16, "done")?) {
            crate::rt::put_v(&mut *v_done_14, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_15, member_lit(&*v_port_16, "value")?);
        }
    }
    let mut v_store = crate::rt::Lv::of(v_part_15.clone());
    let mut v_part_17 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_14)) {
        crate::rt::put_v(&mut *v_port_18, adapters::loop_port("next", &[v_port_13.clone()], "")?);
        if truthy(&member_lit(&*v_port_18, "done")?) {
            crate::rt::put_v(&mut *v_done_14, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_17, member_lit(&*v_port_18, "value")?);
        }
    }
    let mut v_setStore = crate::rt::Lv::of(v_part_17.clone());
    if truthy(&not(&*v_done_14)) {
        crate::rt::put_v(&mut *v_port_19, adapters::port("js.iteratorClose", &[v_port_13.clone()], "")?);
    }
    let mut v_onChange = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_UIStorePro_useStorePro_lambda_152, vec![v_setStore.clone(), v_storeUpdater.clone(), v_historyChangeRater.clone(), v_updateRate.clone(), v_historyDebounce.clone(), v_timer.clone(), v_debounceTime.clone()], ""), arr(vec![v_storeUpdater.clone(), v_updateRate.clone(), v_debounceTime.clone()])]) /* state.derived-function */?));
    let mut v_redoHistory = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_UIStorePro_useStorePro_lambda_153, vec![v_setStore.clone()], ""), arr(vec![v_setStore.clone()])]) /* state.derived-function */?));
    let mut v_undoHistory = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_UIStorePro_useStorePro_lambda_154, vec![v_setStore.clone()], ""), arr(vec![v_setStore.clone()])]) /* state.derived-function */?));
    return Ok(obj_lit(vec![("reset", ((adapters::derived_fn(&[proc_value(p_UIStorePro_useStorePro_lambda_155, vec![v_timer.clone(), v_historyDebounce.clone(), v_historyChangeRater.clone(), v_setStore.clone()], ""), arr(vec![v_timer.clone(), v_historyDebounce.clone(), v_historyChangeRater.clone(), v_setStore.clone()])]) /* state.derived-function */?))), ("onChange", v_onChange.clone()), ("redoHistory", v_redoHistory.clone()), ("undoHistory", v_undoHistory.clone()), ("store", v_store.clone()), ("setStore", v_setStore.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// defaultStoreOptions (made once)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:67#defaultStoreOptions (made once)
pub fn p_UIStorePro_defaultStoreOptions_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_UIStorePro_defaultStoreOptions_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_UIStorePro_defaultStoreOptions_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIStorePro_defaultStoreOptions_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIStorePro_defaultStoreOptions_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("UIStorePro_defaultStoreOptions_value"), obj_lit(vec![("debounceTime", n(380.0_f64)), ("updateRate", n(6.0_f64)), ("initialStore", V::Undef), ("type", crate::lit!(""))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIStorePro_defaultStoreOptions_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// initialChangeRater (made once)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:57#initialChangeRater (made once)
pub fn p_UIStorePro_initialChangeRater_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_UIStorePro_initialChangeRater_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_UIStorePro_initialChangeRater_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIStorePro_initialChangeRater_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIStorePro_initialChangeRater_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("UIStorePro_initialChangeRater_value"), obj_lit(vec![("current", n(0.0_f64)), ("last", V::Undef)])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIStorePro_initialChangeRater_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStorePro_useStorePro_lambda_151 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStorePro_useStorePro_lambda_151(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStorePro_useStorePro_lambda_151(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_type = V::Undef;
    let v_type: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_type) };
    let mut ao_h_initialStore = V::Undef;
    let v_initialStore: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_initialStore) };
    return Ok((p_UIStorePro_makeStorePro(&[], &[v_type.clone(), v_initialStore.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStorePro_useStorePro_lambda_151 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:106#UIStorePro_useStorePro_lambda_151
pub fn p_UIStorePro_useStorePro_lambda_151(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_type = V::Undef;
    let v_type: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_type) };
    let mut ao_h_initialStore = V::Undef;
    let v_initialStore: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_initialStore) };
    return Ok((p_UIStorePro_makeStorePro(&[], &[v_type.clone(), v_initialStore.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStorePro_useStorePro_lambda_152 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStorePro_useStorePro_lambda_152(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStorePro_useStorePro_lambda_152(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_actions: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setStore) };
    let mut ao_h_storeUpdater = V::Undef;
    let v_storeUpdater: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeUpdater) };
    let mut ao_h_historyChangeRater = V::Undef;
    let v_historyChangeRater: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_historyChangeRater) };
    let mut ao_h_updateRate = V::Undef;
    let v_updateRate: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_updateRate) };
    let mut ao_h_historyDebounce = V::Undef;
    let v_historyDebounce: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_historyDebounce) };
    let mut ao_h_timer = V::Undef;
    let v_timer: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_timer) };
    let mut ao_h_debounceTime = V::Undef;
    let v_debounceTime: &V = if bound.is_empty() { args.get(7).unwrap_or(&ao_undef) } else { bound_lent(bound, 6, &mut ao_h_debounceTime) };
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_1, &crate::lit!("actions"), v_actions.clone()).map(|_| V::Null)?;
    if !(kind_is(&member_lit(&*v_scope_1, "actions")?, "list")) {
        let _ = put(&*v_scope_1, &crate::lit!("actions"), arr(vec![member_lit(&*v_scope_1, "actions")?])).map(|_| V::Null)?;
    }
    let mut v_doValue = crate::rt::Lv::of((adapters::lib_method("immutable.some", &[member_lit(&*v_scope_1, "actions")?, crate::rt::with_typed(proc_value(p_UIStorePro_useStorePro_lambda_152_lambda_274, vec![], ""), 2209869151, t_UIStorePro_useStorePro_lambda_152_lambda_274 as usize)], "actions.some")?));
    let mut v_called_3 = crate::rt::Lv::of(call_text(&v_setStore, &[proc_value(p_UIStorePro_useStorePro_lambda_152_lambda_275, vec![v_storeUpdater.clone(), v_doValue.clone(), v_historyChangeRater.clone(), v_updateRate.clone(), v_historyDebounce.clone(), v_timer.clone(), v_setStore.clone(), v_debounceTime.clone(), v_scope_1.clone()], "")], "setStore")?);
    return Ok(proc_value(p_UIStorePro_useStorePro_lambda_152_lambda_276, vec![v_timer.clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStorePro_useStorePro_lambda_152 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:108#UIStorePro_useStorePro_lambda_152
pub fn p_UIStorePro_useStorePro_lambda_152(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_actions: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setStore) };
    let mut ao_h_storeUpdater = V::Undef;
    let v_storeUpdater: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeUpdater) };
    let mut ao_h_historyChangeRater = V::Undef;
    let v_historyChangeRater: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_historyChangeRater) };
    let mut ao_h_updateRate = V::Undef;
    let v_updateRate: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_updateRate) };
    let mut ao_h_historyDebounce = V::Undef;
    let v_historyDebounce: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_historyDebounce) };
    let mut ao_h_timer = V::Undef;
    let v_timer: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_timer) };
    let mut ao_h_debounceTime = V::Undef;
    let v_debounceTime: &V = if bound.is_empty() { args.get(7).unwrap_or(&ao_undef) } else { bound_lent(bound, 6, &mut ao_h_debounceTime) };
    let mut v_scope_1 = crate::rt::Lv::of(obj(vec![]));
    let _ = put(&*v_scope_1, &crate::lit!("actions"), v_actions.clone()).map(|_| V::Null)?;
    if !(kind_is(&member_lit(&*v_scope_1, "actions")?, "list")) {
        let _ = put(&*v_scope_1, &crate::lit!("actions"), arr(vec![member_lit(&*v_scope_1, "actions")?])).map(|_| V::Null)?;
    }
    let mut v_doValue = crate::rt::Lv::of((adapters::lib_method("immutable.some", &[member_lit(&*v_scope_1, "actions")?, crate::rt::with_typed(proc_value(p_UIStorePro_useStorePro_lambda_152_lambda_274, vec![], ""), 2209869151, t_UIStorePro_useStorePro_lambda_152_lambda_274 as usize)], "actions.some")?));
    let mut v_called_3 = crate::rt::Lv::of(call_text(&v_setStore, &[proc_value(p_UIStorePro_useStorePro_lambda_152_lambda_275, vec![v_storeUpdater.clone(), v_doValue.clone(), v_historyChangeRater.clone(), v_updateRate.clone(), v_historyDebounce.clone(), v_timer.clone(), v_setStore.clone(), v_debounceTime.clone(), v_scope_1.clone()], "")], "setStore")?);
    return Ok(proc_value(p_UIStorePro_useStorePro_lambda_152_lambda_276, vec![v_timer.clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStorePro_useStorePro_lambda_153 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStorePro_useStorePro_lambda_153(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStorePro_useStorePro_lambda_153(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_steps = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setStore) };
    if matches!(v_steps, V::Undef) {
        crate::rt::put_v(&mut v_steps, n(1.0_f64));
    }
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_setStore, &[proc_value(p_UIStorePro_useStorePro_lambda_153_lambda_277, vec![v_steps.clone()], "")], "setStore")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStorePro_useStorePro_lambda_153 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:169#UIStorePro_useStorePro_lambda_153
pub fn p_UIStorePro_useStorePro_lambda_153(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut v_steps = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setStore) };
    if matches!(v_steps, V::Undef) {
        crate::rt::put_v(&mut v_steps, n(1.0_f64));
    }
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_setStore, &[proc_value(p_UIStorePro_useStorePro_lambda_153_lambda_277, vec![v_steps.clone()], "")], "setStore")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStorePro_useStorePro_lambda_154 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStorePro_useStorePro_lambda_154(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStorePro_useStorePro_lambda_154(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut v_steps = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setStore) };
    if matches!(v_steps, V::Undef) {
        crate::rt::put_v(&mut v_steps, n(1.0_f64));
    }
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_setStore, &[proc_value(p_UIStorePro_useStorePro_lambda_154_lambda_278, vec![v_steps.clone()], "")], "setStore")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStorePro_useStorePro_lambda_154 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:176#UIStorePro_useStorePro_lambda_154
pub fn p_UIStorePro_useStorePro_lambda_154(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut v_steps = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setStore) };
    if matches!(v_steps, V::Undef) {
        crate::rt::put_v(&mut v_steps, n(1.0_f64));
    }
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_setStore, &[proc_value(p_UIStorePro_useStorePro_lambda_154_lambda_278, vec![v_steps.clone()], "")], "setStore")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStorePro_useStorePro_lambda_155 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStorePro_useStorePro_lambda_155(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStorePro_useStorePro_lambda_155(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_type: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_initialStore: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_timer = V::Undef;
    let v_timer: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_timer) };
    let mut ao_h_historyDebounce = V::Undef;
    let v_historyDebounce: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_historyDebounce) };
    let mut ao_h_historyChangeRater = V::Undef;
    let v_historyChangeRater: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_historyChangeRater) };
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_setStore) };
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("js.clearTimeout", &[member_lit(&v_timer, "current")?], "clearTimeout")?);
    let _ = put(&v_historyDebounce, &crate::lit!("current"), arr(vec![])).map(|_| V::Null)?;
    let mut v_value_2 = crate::rt::Lv::of(p_UIStorePro_initialChangeRater_value(&[], &[])?);
    let _ = put(&v_historyChangeRater, &crate::lit!("current"), v_value_2.clone()).map(|_| V::Null)?;
    let mut v_called_3 = crate::rt::Lv::of(call_text(&v_setStore, &[(p_UIStorePro_makeStorePro(&[], &[v_type.clone(), v_initialStore.clone()])?)], "setStore")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStorePro_useStorePro_lambda_155 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:183#UIStorePro_useStorePro_lambda_155
pub fn p_UIStorePro_useStorePro_lambda_155(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_type: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_initialStore: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_timer = V::Undef;
    let v_timer: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_timer) };
    let mut ao_h_historyDebounce = V::Undef;
    let v_historyDebounce: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_historyDebounce) };
    let mut ao_h_historyChangeRater = V::Undef;
    let v_historyChangeRater: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_historyChangeRater) };
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_setStore) };
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("js.clearTimeout", &[member_lit(&v_timer, "current")?], "clearTimeout")?);
    let _ = put(&v_historyDebounce, &crate::lit!("current"), arr(vec![])).map(|_| V::Null)?;
    let mut v_value_2 = crate::rt::Lv::of(p_UIStorePro_initialChangeRater_value(&[], &[])?);
    let _ = put(&v_historyChangeRater, &crate::lit!("current"), v_value_2.clone()).map(|_| V::Null)?;
    let mut v_called_3 = crate::rt::Lv::of(call_text(&v_setStore, &[(p_UIStorePro_makeStorePro(&[], &[v_type.clone(), v_initialStore.clone()])?)], "setStore")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStorePro_useStorePro_lambda_152_lambda_274 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStorePro_useStorePro_lambda_152_lambda_274(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStorePro_useStorePro_lambda_152_lambda_274(bound, a_0)); }
    let v_action: &V = a_0;
    return Ok((p_UIStoreActions_isAffectingValue(&[], &[(*v_action).clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStorePro_useStorePro_lambda_152_lambda_274 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:112#UIStorePro_useStorePro_lambda_152_lambda_274
pub fn p_UIStorePro_useStorePro_lambda_152_lambda_274(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_UIStorePro_useStorePro_lambda_152_lambda_274(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_action = args.get(0).unwrap_or(&V::Undef);
    return Ok((p_UIStoreActions_isAffectingValue(&[], &[(*v_action).clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStorePro_useStorePro_lambda_152_lambda_275 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStorePro_useStorePro_lambda_152_lambda_275(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStorePro_useStorePro_lambda_152_lambda_275(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_prevStore: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_storeUpdater = V::Undef;
    let v_storeUpdater: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_storeUpdater) };
    let mut ao_h_doValue = V::Undef;
    let v_doValue: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_doValue) };
    let mut ao_h_historyChangeRater = V::Undef;
    let v_historyChangeRater: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_historyChangeRater) };
    let mut ao_h_updateRate = V::Undef;
    let v_updateRate: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_updateRate) };
    let mut ao_h_historyDebounce = V::Undef;
    let v_historyDebounce: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_historyDebounce) };
    let mut ao_h_timer = V::Undef;
    let v_timer: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_timer) };
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(7).unwrap_or(&ao_undef) } else { bound_lent(bound, 6, &mut ao_h_setStore) };
    let mut ao_h_debounceTime = V::Undef;
    let v_debounceTime: &V = if bound.is_empty() { args.get(8).unwrap_or(&ao_undef) } else { bound_lent(bound, 7, &mut ao_h_debounceTime) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(9).unwrap_or(&ao_undef) } else { bound_lent(bound, 8, &mut ao_h_scope_1) };
    let mut v_value_6 = crate::rt::Lv::undef();
    let mut v_value_9 = crate::rt::Lv::undef();
    let mut v_obj_11 = crate::rt::Lv::undef();
    let mut v_obj_12 = crate::rt::Lv::undef();
    let mut v_value_13 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_value_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_port_17 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    let mut v_port_19 = crate::rt::Lv::undef();
    let mut v_scope_2 = crate::rt::Lv::of(obj(vec![]));
    let mut v_called_4 = crate::rt::Lv::of(call_text(&(call_text(&v_storeUpdater, &[member_lit(&v_scope_1, "actions")?], "storeUpdater")?), &[member_lit(&v_prevStore, "current")?], "called_3")?);
    let mut v_newStore = crate::rt::Lv::of((adapters::lib_method("immutable.set", &[v_prevStore.clone(), crate::lit!("current"), v_called_4.clone()], "prevStore.set")?));
    if !(truthy(&v_doValue)) {
        crate::rt::put_v(&mut *v_value_6, p_UIStorePro_doingValueSelector_value(&[], &[])?);
        if !(truthy(&(adapters::lib_method("immutable.getIn", &[v_newStore.clone(), v_value_6.clone()], "newStore.getIn")?))) {
            return Ok((adapters::lib_method("immutable.setIn", &[v_newStore.clone(), arr(vec![crate::lit!("list"), member_lit(&*v_newStore, "activeIndex")?]), member_lit(&*v_newStore, "current")?], "newStore.setIn")?));
        } else {
            return Ok(v_newStore.clone());
        }
    } else {
        crate::rt::put_v(&mut *v_value_9, p_UIStorePro_doingValueSelector_value(&[], &[])?);
        *v_newStore = (adapters::lib_method("immutable.setIn", &[v_newStore.clone(), v_value_9.clone(), V::Bool(true)], "newStore.setIn")?);
        crate::rt::put_v(&mut *v_obj_11, member_lit(&v_historyChangeRater, "current")?);
        let _ = put(&*v_obj_11, &crate::lit!("current"), (if truthy(&compare("gt", &member_lit(&member_lit(&v_historyChangeRater, "current")?, "current")?, &n(1000.0_f64))?) { n(0.0_f64) } else { add(&member_lit(&member_lit(&v_historyChangeRater, "current")?, "current")?, &n(1.0_f64))? })).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_obj_12, member_lit(&v_historyChangeRater, "current")?);
        crate::rt::put_v(&mut *v_value_13, p_UIStorePro_doingValueSelector_value(&[], &[])?);
        crate::rt::put_v(&mut *v_port_14, adapters::lib_method("immutable.setIn", &[member_lit(&*v_newStore, "current")?, v_value_13.clone(), V::Bool(false)], "newStore.current.setIn")?);
        let _ = put(&*v_obj_12, &crate::lit!("last"), v_port_14.clone()).map(|_| V::Null)?;
        let _ = put(&*v_scope_2, &crate::lit!("historyAdded"), V::Bool(false)).map(|_| V::Null)?;
        if (strict_eq(&remainder(&member_lit(&member_lit(&v_historyChangeRater, "current")?, "current")?, &v_updateRate)?, &n(0.0_f64))) {
            let _ = put(&*v_scope_2, &crate::lit!("historyAdded"), V::Bool(true)).map(|_| V::Null)?;
            crate::rt::put_v(&mut *v_value_15, p_UIStorePro_doingValueSelector_value(&[], &[])?);
            crate::rt::put_v(&mut *v_port_16, adapters::lib_method("immutable.setIn", &[member_lit(&*v_newStore, "current")?, v_value_15.clone(), V::Bool(false)], "newStore.current.setIn")?);
            crate::rt::put_v(&mut *v_port_17, adapters::lib_method("immutable.push", &[member_lit(&v_historyDebounce, "current")?, v_port_16.clone()], "historyDebounce.current.push")?);
        }
        crate::rt::put_v(&mut *v_port_18, adapters::port("js.clearTimeout", &[member_lit(&v_timer, "current")?], "clearTimeout")?);
        crate::rt::put_v(&mut *v_port_19, adapters::port("js.setTimeout", &[proc_value(p_UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353, vec![v_updateRate.clone(), v_historyChangeRater.clone(), v_historyDebounce.clone(), v_setStore.clone(), v_prevStore.clone(), v_scope_2.clone()], ""), v_debounceTime.clone()], "setTimeout")?);
        let _ = put(&v_timer, &crate::lit!("current"), v_port_19.clone()).map(|_| V::Null)?;
        return Ok(v_newStore.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStorePro_useStorePro_lambda_152_lambda_275 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:114#UIStorePro_useStorePro_lambda_152_lambda_275
pub fn p_UIStorePro_useStorePro_lambda_152_lambda_275(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_prevStore: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_storeUpdater = V::Undef;
    let v_storeUpdater: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_storeUpdater) };
    let mut ao_h_doValue = V::Undef;
    let v_doValue: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_doValue) };
    let mut ao_h_historyChangeRater = V::Undef;
    let v_historyChangeRater: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_historyChangeRater) };
    let mut ao_h_updateRate = V::Undef;
    let v_updateRate: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_updateRate) };
    let mut ao_h_historyDebounce = V::Undef;
    let v_historyDebounce: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_historyDebounce) };
    let mut ao_h_timer = V::Undef;
    let v_timer: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_timer) };
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(7).unwrap_or(&ao_undef) } else { bound_lent(bound, 6, &mut ao_h_setStore) };
    let mut ao_h_debounceTime = V::Undef;
    let v_debounceTime: &V = if bound.is_empty() { args.get(8).unwrap_or(&ao_undef) } else { bound_lent(bound, 7, &mut ao_h_debounceTime) };
    let mut ao_h_scope_1 = V::Undef;
    let v_scope_1: &V = if bound.is_empty() { args.get(9).unwrap_or(&ao_undef) } else { bound_lent(bound, 8, &mut ao_h_scope_1) };
    let mut v_value_6 = crate::rt::Lv::undef();
    let mut v_value_9 = crate::rt::Lv::undef();
    let mut v_obj_11 = crate::rt::Lv::undef();
    let mut v_obj_12 = crate::rt::Lv::undef();
    let mut v_value_13 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_value_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_port_17 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    let mut v_port_19 = crate::rt::Lv::undef();
    let mut v_scope_2 = crate::rt::Lv::of(obj(vec![]));
    let mut v_called_4 = crate::rt::Lv::of(call_text(&(call_text(&v_storeUpdater, &[member_lit(&v_scope_1, "actions")?], "storeUpdater")?), &[member_lit(&v_prevStore, "current")?], "called_3")?);
    let mut v_newStore = crate::rt::Lv::of((adapters::lib_method("immutable.set", &[v_prevStore.clone(), crate::lit!("current"), v_called_4.clone()], "prevStore.set")?));
    if !(truthy(&v_doValue)) {
        crate::rt::put_v(&mut *v_value_6, p_UIStorePro_doingValueSelector_value(&[], &[])?);
        if !(truthy(&(adapters::lib_method("immutable.getIn", &[v_newStore.clone(), v_value_6.clone()], "newStore.getIn")?))) {
            return Ok((adapters::lib_method("immutable.setIn", &[v_newStore.clone(), arr(vec![crate::lit!("list"), member_lit(&*v_newStore, "activeIndex")?]), member_lit(&*v_newStore, "current")?], "newStore.setIn")?));
        } else {
            return Ok(v_newStore.clone());
        }
    } else {
        crate::rt::put_v(&mut *v_value_9, p_UIStorePro_doingValueSelector_value(&[], &[])?);
        *v_newStore = (adapters::lib_method("immutable.setIn", &[v_newStore.clone(), v_value_9.clone(), V::Bool(true)], "newStore.setIn")?);
        crate::rt::put_v(&mut *v_obj_11, member_lit(&v_historyChangeRater, "current")?);
        let _ = put(&*v_obj_11, &crate::lit!("current"), (if truthy(&compare("gt", &member_lit(&member_lit(&v_historyChangeRater, "current")?, "current")?, &n(1000.0_f64))?) { n(0.0_f64) } else { add(&member_lit(&member_lit(&v_historyChangeRater, "current")?, "current")?, &n(1.0_f64))? })).map(|_| V::Null)?;
        crate::rt::put_v(&mut *v_obj_12, member_lit(&v_historyChangeRater, "current")?);
        crate::rt::put_v(&mut *v_value_13, p_UIStorePro_doingValueSelector_value(&[], &[])?);
        crate::rt::put_v(&mut *v_port_14, adapters::lib_method("immutable.setIn", &[member_lit(&*v_newStore, "current")?, v_value_13.clone(), V::Bool(false)], "newStore.current.setIn")?);
        let _ = put(&*v_obj_12, &crate::lit!("last"), v_port_14.clone()).map(|_| V::Null)?;
        let _ = put(&*v_scope_2, &crate::lit!("historyAdded"), V::Bool(false)).map(|_| V::Null)?;
        if (strict_eq(&remainder(&member_lit(&member_lit(&v_historyChangeRater, "current")?, "current")?, &v_updateRate)?, &n(0.0_f64))) {
            let _ = put(&*v_scope_2, &crate::lit!("historyAdded"), V::Bool(true)).map(|_| V::Null)?;
            crate::rt::put_v(&mut *v_value_15, p_UIStorePro_doingValueSelector_value(&[], &[])?);
            crate::rt::put_v(&mut *v_port_16, adapters::lib_method("immutable.setIn", &[member_lit(&*v_newStore, "current")?, v_value_15.clone(), V::Bool(false)], "newStore.current.setIn")?);
            crate::rt::put_v(&mut *v_port_17, adapters::lib_method("immutable.push", &[member_lit(&v_historyDebounce, "current")?, v_port_16.clone()], "historyDebounce.current.push")?);
        }
        crate::rt::put_v(&mut *v_port_18, adapters::port("js.clearTimeout", &[member_lit(&v_timer, "current")?], "clearTimeout")?);
        crate::rt::put_v(&mut *v_port_19, adapters::port("js.setTimeout", &[proc_value(p_UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353, vec![v_updateRate.clone(), v_historyChangeRater.clone(), v_historyDebounce.clone(), v_setStore.clone(), v_prevStore.clone(), v_scope_2.clone()], ""), v_debounceTime.clone()], "setTimeout")?);
        let _ = put(&v_timer, &crate::lit!("current"), v_port_19.clone()).map(|_| V::Null)?;
        return Ok(v_newStore.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStorePro_useStorePro_lambda_152_lambda_276 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStorePro_useStorePro_lambda_152_lambda_276(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStorePro_useStorePro_lambda_152_lambda_276(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_timer = V::Undef;
    let v_timer: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_timer) };
    return Ok((adapters::port("js.clearTimeout", &[member_lit(&v_timer, "current")?], "clearTimeout")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStorePro_useStorePro_lambda_152_lambda_276 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:166#UIStorePro_useStorePro_lambda_152_lambda_276
pub fn p_UIStorePro_useStorePro_lambda_152_lambda_276(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_timer = V::Undef;
    let v_timer: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_timer) };
    return Ok((adapters::port("js.clearTimeout", &[member_lit(&v_timer, "current")?], "clearTimeout")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStorePro_useStorePro_lambda_153_lambda_277 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStorePro_useStorePro_lambda_153_lambda_277(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStorePro_useStorePro_lambda_153_lambda_277(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_prevStore: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_steps = V::Undef;
    let v_steps: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_steps) };
    let mut v_nextIndex = crate::rt::Lv::of(add(&member_lit(&v_prevStore, "activeIndex")?, &v_steps)?);
    return Ok((p_UIStorePro_toHistory(&[], &[v_prevStore.clone(), v_nextIndex.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStorePro_useStorePro_lambda_153_lambda_277 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:170#UIStorePro_useStorePro_lambda_153_lambda_277
pub fn p_UIStorePro_useStorePro_lambda_153_lambda_277(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_prevStore: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_steps = V::Undef;
    let v_steps: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_steps) };
    let mut v_nextIndex = crate::rt::Lv::of(add(&member_lit(&v_prevStore, "activeIndex")?, &v_steps)?);
    return Ok((p_UIStorePro_toHistory(&[], &[v_prevStore.clone(), v_nextIndex.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStorePro_useStorePro_lambda_154_lambda_278 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStorePro_useStorePro_lambda_154_lambda_278(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStorePro_useStorePro_lambda_154_lambda_278(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_prevStore: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_steps = V::Undef;
    let v_steps: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_steps) };
    let mut v_nextIndex = crate::rt::Lv::of(arith("sub", &member_lit(&v_prevStore, "activeIndex")?, &v_steps)?);
    return Ok((p_UIStorePro_toHistory(&[], &[v_prevStore.clone(), v_nextIndex.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStorePro_useStorePro_lambda_154_lambda_278 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:177#UIStorePro_useStorePro_lambda_154_lambda_278
pub fn p_UIStorePro_useStorePro_lambda_154_lambda_278(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_prevStore: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_steps = V::Undef;
    let v_steps: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_steps) };
    let mut v_nextIndex = crate::rt::Lv::of(arith("sub", &member_lit(&v_prevStore, "activeIndex")?, &v_steps)?);
    return Ok((p_UIStorePro_toHistory(&[], &[v_prevStore.clone(), v_nextIndex.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// doingValueSelector (made once)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:85#doingValueSelector (made once)
pub fn p_UIStorePro_doingValueSelector_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_UIStorePro_doingValueSelector_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_UIStorePro_doingValueSelector_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIStorePro_doingValueSelector_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIStorePro_doingValueSelector_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("UIStorePro_doingValueSelector_value"), arr(vec![crate::lit!("opts"), crate::lit!("doingValue")])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIStorePro_doingValueSelector_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_updateRate = V::Undef;
    let v_updateRate: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_updateRate) };
    let mut ao_h_historyChangeRater = V::Undef;
    let v_historyChangeRater: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_historyChangeRater) };
    let mut ao_h_historyDebounce = V::Undef;
    let v_historyDebounce: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_historyDebounce) };
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_setStore) };
    let mut ao_h_prevStore = V::Undef;
    let v_prevStore: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_prevStore) };
    let mut ao_h_scope_2 = V::Undef;
    let v_scope_2: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_scope_2) };
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_called_3 = crate::rt::Lv::undef();
    if (truthy(&({ let t = not(&V::Bool(truthy(&member_lit(&v_scope_2, "historyAdded")?))); if truthy(&t) { V::Bool(!strict_eq(&v_updateRate, &n(1.0_f64))) } else { t } })) && (truthy(&member_lit(&member_lit(&v_historyChangeRater, "current")?, "last")?))) {
        crate::rt::put_v(&mut *v_port_2, adapters::lib_method("immutable.push", &[member_lit(&v_historyDebounce, "current")?, member_lit(&member_lit(&v_historyChangeRater, "current")?, "last")?], "historyDebounce.current.push")?);
    }
    if (strict_eq(&member_lit(&member_lit(&v_historyDebounce, "current")?, "length")?, &n(0.0_f64))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_3, call_text(&v_setStore, &[proc_value(p_UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353_lambda_382, vec![v_historyDebounce.clone(), v_historyChangeRater.clone()], "")], "setStore")?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:140#UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353
pub fn p_UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_updateRate = V::Undef;
    let v_updateRate: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_updateRate) };
    let mut ao_h_historyChangeRater = V::Undef;
    let v_historyChangeRater: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_historyChangeRater) };
    let mut ao_h_historyDebounce = V::Undef;
    let v_historyDebounce: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_historyDebounce) };
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_setStore) };
    let mut ao_h_prevStore = V::Undef;
    let v_prevStore: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_prevStore) };
    let mut ao_h_scope_2 = V::Undef;
    let v_scope_2: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_scope_2) };
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_called_3 = crate::rt::Lv::undef();
    if (truthy(&({ let t = not(&V::Bool(truthy(&member_lit(&v_scope_2, "historyAdded")?))); if truthy(&t) { V::Bool(!strict_eq(&v_updateRate, &n(1.0_f64))) } else { t } })) && (truthy(&member_lit(&member_lit(&v_historyChangeRater, "current")?, "last")?))) {
        crate::rt::put_v(&mut *v_port_2, adapters::lib_method("immutable.push", &[member_lit(&v_historyDebounce, "current")?, member_lit(&member_lit(&v_historyChangeRater, "current")?, "last")?], "historyDebounce.current.push")?);
    }
    if (strict_eq(&member_lit(&member_lit(&v_historyDebounce, "current")?, "length")?, &n(0.0_f64))) {
        return Ok(V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_3, call_text(&v_setStore, &[proc_value(p_UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353_lambda_382, vec![v_historyDebounce.clone(), v_historyChangeRater.clone()], "")], "setStore")?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353_lambda_382 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353_lambda_382(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353_lambda_382(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_prevStore: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_historyDebounce = V::Undef;
    let v_historyDebounce: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_historyDebounce) };
    let mut ao_h_historyChangeRater = V::Undef;
    let v_historyChangeRater: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_historyChangeRater) };
    let mut v_activeIndex = crate::rt::Lv::of(member_lit(&v_prevStore, "activeIndex")?);
    let mut v_list = crate::rt::Lv::of(member_lit(&v_prevStore, "list")?);
    if truthy(&compare("lt", &*v_activeIndex, &arith("sub", &member_lit(&*v_list, "size")?, &n(1.0_f64))?)?) {
        *v_list = (adapters::lib_method("immutable.splice", &[v_list.clone(), (match (&*v_activeIndex,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) + 1.0_f64)), _ => add(&*v_activeIndex, &n(1.0_f64))? }), arith("sub", &member_lit(&*v_list, "size")?, &*v_activeIndex)?], "list.splice")?);
    }
    let mut v_port_2 = crate::rt::Lv::of(adapters::loop_port("items", &[member_lit(&v_historyDebounce, "current")?], "historyDebounce.current")?);
    *v_list = (adapters::lib_method("immutable.push", &spread(&concatenate(&[arr(vec![v_list.clone()]), v_port_2.clone()])), "list.push")?);
    let _ = put(&v_historyDebounce, &crate::lit!("current"), arr(vec![])).map(|_| V::Null)?;
    let mut v_value_4 = crate::rt::Lv::of(p_UIStorePro_initialChangeRater_value(&[], &[])?);
    let _ = put(&v_historyChangeRater, &crate::lit!("current"), v_value_4.clone()).map(|_| V::Null)?;
    let mut v_port_6 = crate::rt::Lv::of(adapters::lib_method("immutable.set", &[(adapters::lib_method("immutable.set", &[v_prevStore.clone(), crate::lit!("list"), v_list.clone()], "")?), crate::lit!("activeIndex"), arith("sub", &member_lit(&*v_list, "size")?, &n(1.0_f64))?], "")?);
    let mut v_value_7 = crate::rt::Lv::of(p_UIStorePro_doingValueSelector_value(&[], &[])?);
    return Ok((adapters::lib_method("immutable.setIn", &[v_port_6.clone(), v_value_7.clone(), V::Bool(false)], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353_lambda_382 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:146#UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353_lambda_382
pub fn p_UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353_lambda_382(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_prevStore: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_historyDebounce = V::Undef;
    let v_historyDebounce: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_historyDebounce) };
    let mut ao_h_historyChangeRater = V::Undef;
    let v_historyChangeRater: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_historyChangeRater) };
    let mut v_activeIndex = crate::rt::Lv::of(member_lit(&v_prevStore, "activeIndex")?);
    let mut v_list = crate::rt::Lv::of(member_lit(&v_prevStore, "list")?);
    if truthy(&compare("lt", &*v_activeIndex, &arith("sub", &member_lit(&*v_list, "size")?, &n(1.0_f64))?)?) {
        *v_list = (adapters::lib_method("immutable.splice", &[v_list.clone(), (match (&*v_activeIndex,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) + 1.0_f64)), _ => add(&*v_activeIndex, &n(1.0_f64))? }), arith("sub", &member_lit(&*v_list, "size")?, &*v_activeIndex)?], "list.splice")?);
    }
    let mut v_port_2 = crate::rt::Lv::of(adapters::loop_port("items", &[member_lit(&v_historyDebounce, "current")?], "historyDebounce.current")?);
    *v_list = (adapters::lib_method("immutable.push", &spread(&concatenate(&[arr(vec![v_list.clone()]), v_port_2.clone()])), "list.push")?);
    let _ = put(&v_historyDebounce, &crate::lit!("current"), arr(vec![])).map(|_| V::Null)?;
    let mut v_value_4 = crate::rt::Lv::of(p_UIStorePro_initialChangeRater_value(&[], &[])?);
    let _ = put(&v_historyChangeRater, &crate::lit!("current"), v_value_4.clone()).map(|_| V::Null)?;
    let mut v_port_6 = crate::rt::Lv::of(adapters::lib_method("immutable.set", &[(adapters::lib_method("immutable.set", &[v_prevStore.clone(), crate::lit!("list"), v_list.clone()], "")?), crate::lit!("activeIndex"), arith("sub", &member_lit(&*v_list, "size")?, &n(1.0_f64))?], "")?);
    let mut v_value_7 = crate::rt::Lv::of(p_UIStorePro_doingValueSelector_value(&[], &[])?);
    return Ok((adapters::lib_method("immutable.setIn", &[v_port_6.clone(), v_value_7.clone(), V::Bool(false)], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "UIStorePro_UIStoreProRecord_value" => Some((p_UIStorePro_UIStoreProRecord_value as ProcFn, &[])),
        _ => crate::by_name!(process_by_name(id), None),
    }
}
/// every other process by its model id (the runtime's "by-name" feature)
fn process_by_name(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "UIStorePro_UIStorePro_init" => Some((p_UIStorePro_UIStorePro_init as ProcFn, &["this"])),
        "UIStorePro_makeStorePro" => Some((p_UIStorePro_makeStorePro as ProcFn, &["type", "initialStore"])),
        "UIStorePro_toHistory" => Some((p_UIStorePro_toHistory as ProcFn, &["prevStore", "index"])),
        "UIStorePro_useStorePro" => Some((p_UIStorePro_useStorePro as ProcFn, &["arg_0"])),
        "UIStorePro_defaultStoreOptions_value" => Some((p_UIStorePro_defaultStoreOptions_value as ProcFn, &[])),
        "UIStorePro_initialChangeRater_value" => Some((p_UIStorePro_initialChangeRater_value as ProcFn, &[])),
        "UIStorePro_useStorePro_lambda_151" => Some((p_UIStorePro_useStorePro_lambda_151 as ProcFn, &["type", "initialStore"])),
        "UIStorePro_useStorePro_lambda_152" => Some((p_UIStorePro_useStorePro_lambda_152 as ProcFn, &["actions", "setStore", "storeUpdater", "historyChangeRater", "updateRate", "historyDebounce", "timer", "debounceTime"])),
        "UIStorePro_useStorePro_lambda_153" => Some((p_UIStorePro_useStorePro_lambda_153 as ProcFn, &["steps", "setStore"])),
        "UIStorePro_useStorePro_lambda_154" => Some((p_UIStorePro_useStorePro_lambda_154 as ProcFn, &["steps", "setStore"])),
        "UIStorePro_useStorePro_lambda_155" => Some((p_UIStorePro_useStorePro_lambda_155 as ProcFn, &["type", "initialStore", "timer", "historyDebounce", "historyChangeRater", "setStore"])),
        "UIStorePro_useStorePro_lambda_152_lambda_274" => Some((p_UIStorePro_useStorePro_lambda_152_lambda_274 as ProcFn, &["action"])),
        "UIStorePro_useStorePro_lambda_152_lambda_275" => Some((p_UIStorePro_useStorePro_lambda_152_lambda_275 as ProcFn, &["prevStore", "storeUpdater", "doValue", "historyChangeRater", "updateRate", "historyDebounce", "timer", "setStore", "debounceTime", "scope_1"])),
        "UIStorePro_useStorePro_lambda_152_lambda_276" => Some((p_UIStorePro_useStorePro_lambda_152_lambda_276 as ProcFn, &["timer"])),
        "UIStorePro_useStorePro_lambda_153_lambda_277" => Some((p_UIStorePro_useStorePro_lambda_153_lambda_277 as ProcFn, &["prevStore", "steps"])),
        "UIStorePro_useStorePro_lambda_154_lambda_278" => Some((p_UIStorePro_useStorePro_lambda_154_lambda_278 as ProcFn, &["prevStore", "steps"])),
        "UIStorePro_doingValueSelector_value" => Some((p_UIStorePro_doingValueSelector_value as ProcFn, &[])),
        "UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353" => Some((p_UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353 as ProcFn, &["updateRate", "historyChangeRater", "historyDebounce", "setStore", "prevStore", "scope_2"])),
        "UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353_lambda_382" => Some((p_UIStorePro_useStorePro_lambda_152_lambda_275_lambda_353_lambda_382 as ProcFn, &["prevStore", "historyDebounce", "historyChangeRater"])),
        _ => None,
    }
}

/// class UIStorePro
pub fn class_UIStorePro_UIStorePro() -> std::rc::Rc<Class> {
    thread_local! { static C: std::rc::Rc<Class> = std::rc::Rc::new(Class { id: "UIStorePro_UIStorePro", name: "UIStorePro", extends: Some("value:UIStorePro_UIStoreProRecord_value"), parent: None, super_args: None, init: Some(p_UIStorePro_UIStorePro_init as ProcFn), methods: &[], callable: false, no_super: false, statics: &[] }); }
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
        "UIStorePro_UIStorePro" => Some(class_UIStorePro_UIStorePro()),
        _ => None,
    }
}
