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
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIStorePro_UIStoreProRecord_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIStorePro_UIStoreProRecord_value"))?);
    } else {
        v_r_1 = p_UIStore_createEmptyStore(&[], &[crate::lit!("object")])?;
        v_r_2 = p_UIStore_createEmptyStore(&[], &[crate::lit!("object")])?;
        v_port_3 = adapters::port("immutable.List", &[arr(vec![v_r_2.clone()])], "List")?;
        v_port_4 = adapters::port("immutable.Map", &[], "Map")?;
        v_port_5 = adapters::port("immutable.Record", &[obj(vec![("activeIndex", n(0.0_f64)), ("current", v_r_1.clone()), ("list", v_port_3.clone()), ("opts", v_port_4.clone())])], "Record")?;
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

/// makeStorePro (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:47#makeStorePro
pub fn p_UIStorePro_makeStorePro(bound: &[V], args: &[V]) -> R {
    let v_type = args.get(0).unwrap_or(&V::Undef);
    let mut v_initialStore = arg(args, 1);
    let mut v_t_3: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_made_1: V = V::Undef;
    if truthy(&is_undefined(&v_initialStore)) {
        v_initialStore = V::Undef;
    }
    v_t_3 = v_initialStore.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_3)))) {
        v_r_2 = p_UIStore_createEmptyStore(&[], &[(*v_type).clone()])?;
        v_t_3 = v_r_2.clone();
    }
    v_t_5 = v_initialStore.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_5)))) {
        v_r_4 = p_UIStore_createEmptyStore(&[], &[(*v_type).clone()])?;
        v_t_5 = v_r_4.clone();
    }
    v_port_6 = adapters::port("immutable.List", &[arr(vec![v_t_5.clone()])], "List")?;
    v_port_7 = adapters::port("immutable.Map", &[], "Map")?;
    v_made_1 = class_new(class_UIStorePro_UIStorePro(), &[obj(vec![("activeIndex", n(0.0_f64)), ("current", v_t_3.clone()), ("list", v_port_6.clone()), ("opts", v_port_7.clone())])])?;
    return Ok(v_made_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// toHistory (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:74#toHistory
pub fn p_UIStorePro_toHistory(bound: &[V], args: &[V]) -> R {
    let v_prevStore = args.get(0).unwrap_or(&V::Undef);
    let v_index = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    if truthy(&{ let t = (match (v_index,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) >= 0.0_f64)), _ => compare("ge", v_index, &n(0.0_f64))? }); if truthy(&t) { compare("lt", v_index, &member(&member(v_prevStore, &crate::lit!("list"))?, &crate::lit!("size"))?)? } else { t } }) {
        v_port_1 = adapters::port("immutable.get", &[member(v_prevStore, &crate::lit!("list"))?, (*v_index).clone()], "prevStore.list.get")?;
        v_port_2 = adapters::port("immutable.set", &[(*v_prevStore).clone(), crate::lit!("current"), v_port_1.clone()], "")?;
        v_port_3 = adapters::port("immutable.set", &[v_port_2.clone(), crate::lit!("activeIndex"), (*v_index).clone()], "")?;
        return Ok(v_port_3.clone());
    } else {
        return Ok((*v_prevStore).clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useStorePro (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:87#useStorePro
pub fn p_UIStorePro_useStorePro(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_debounceTime: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_updateRate: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_value_5: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_initialStore: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_storeUpdater: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_timer: V = V::Undef;
    let mut v_value_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_historyChangeRater: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_historyDebounce: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_done_14: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_store: V = V::Undef;
    let mut v_part_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_setStore: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_redoHistory: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_undoHistory: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_reset: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("debounceTime"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("debounceTime"))?;
    if truthy(&is_undefined(&v_part_2)) {
        v_part_2 = n(380.0_f64);
    }
    v_debounceTime = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("updateRate"))?;
    if truthy(&is_undefined(&v_part_3)) {
        v_part_3 = n(6.0_f64);
    }
    v_updateRate = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("type"))?;
    if truthy(&is_undefined(&v_part_4)) {
        v_value_5 = p_UIStorePro_defaultStoreOptions_value(&[], &[])?;
        v_part_4 = member(&v_value_5, &crate::lit!("type"))?;
    }
    v_type = v_part_4.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("initialStore"))?;
    if truthy(&is_undefined(&v_part_6)) {
        v_part_6 = V::Undef;
    }
    v_initialStore = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("storeUpdater"))?;
    v_storeUpdater = v_part_7.clone();
    v_port_8 = adapters::port("react.useRef", &[V::Undef], "React.useRef")?;
    v_timer = v_port_8.clone();
    v_value_9 = p_UIStorePro_initialChangeRater_value(&[], &[])?;
    v_port_10 = adapters::port("react.useRef", &[v_value_9.clone()], "React.useRef")?;
    v_historyChangeRater = v_port_10.clone();
    v_port_11 = adapters::port("react.useRef", &[arr(vec![])], "React.useRef")?;
    v_historyDebounce = v_port_11.clone();
    v_port_12 = or_not_iterable(adapters::port("react.useState", &[proc_value(p_UIStorePro_useStorePro_lambda_150, vec![v_type.clone(), v_initialStore.clone()], "")], "React.useState"))?;
    v_port_13 = adapters::port("js.iterator", &[v_port_12.clone()], "")?;
    v_done_14 = V::Bool(false);
    v_part_15 = V::Undef;
    if truthy(&not(&v_done_14)) {
        v_port_16 = adapters::port("js.next", &[v_port_13.clone()], "")?;
        if truthy(&member(&v_port_16, &crate::lit!("done"))?) {
            v_done_14 = V::Bool(true);
        } else {
            v_part_15 = member(&v_port_16, &crate::lit!("value"))?;
        }
    }
    v_store = v_part_15.clone();
    v_part_17 = V::Undef;
    if truthy(&not(&v_done_14)) {
        v_port_18 = adapters::port("js.next", &[v_port_13.clone()], "")?;
        if truthy(&member(&v_port_18, &crate::lit!("done"))?) {
            v_done_14 = V::Bool(true);
        } else {
            v_part_17 = member(&v_port_18, &crate::lit!("value"))?;
        }
    }
    v_setStore = v_part_17.clone();
    if truthy(&not(&v_done_14)) {
        v_port_19 = adapters::port("js.iteratorClose", &[v_port_13.clone()], "")?;
    }
    v_port_20 = adapters::port("react.useCallback", &[proc_value(p_UIStorePro_useStorePro_lambda_151, vec![v_setStore.clone(), v_storeUpdater.clone(), v_historyChangeRater.clone(), v_updateRate.clone(), v_historyDebounce.clone(), v_timer.clone(), v_debounceTime.clone()], ""), arr(vec![v_storeUpdater.clone(), v_updateRate.clone(), v_debounceTime.clone()])], "React.useCallback")?;
    v_onChange = v_port_20.clone();
    v_port_21 = adapters::port("react.useCallback", &[proc_value(p_UIStorePro_useStorePro_lambda_152, vec![v_setStore.clone()], ""), arr(vec![v_setStore.clone()])], "React.useCallback")?;
    v_redoHistory = v_port_21.clone();
    v_port_22 = adapters::port("react.useCallback", &[proc_value(p_UIStorePro_useStorePro_lambda_153, vec![v_setStore.clone()], ""), arr(vec![v_setStore.clone()])], "React.useCallback")?;
    v_undoHistory = v_port_22.clone();
    v_port_23 = adapters::port("react.useCallback", &[proc_value(p_UIStorePro_useStorePro_lambda_154, vec![v_timer.clone(), v_historyDebounce.clone(), v_historyChangeRater.clone(), v_setStore.clone()], ""), arr(vec![v_timer.clone(), v_historyDebounce.clone(), v_historyChangeRater.clone(), v_setStore.clone()])], "React.useCallback")?;
    v_reset = v_port_23.clone();
    return Ok(obj(vec![("reset", v_reset.clone()), ("onChange", v_onChange.clone()), ("redoHistory", v_redoHistory.clone()), ("undoHistory", v_undoHistory.clone()), ("store", v_store.clone()), ("setStore", v_setStore.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// defaultStoreOptions (made once)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:67#defaultStoreOptions (made once)
pub fn p_UIStorePro_defaultStoreOptions_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIStorePro_defaultStoreOptions_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIStorePro_defaultStoreOptions_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("UIStorePro_defaultStoreOptions_value"), obj(vec![("debounceTime", n(380.0_f64)), ("updateRate", n(6.0_f64)), ("initialStore", V::Undef), ("type", crate::lit!(""))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIStorePro_defaultStoreOptions_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// initialChangeRater (made once)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:57#initialChangeRater (made once)
pub fn p_UIStorePro_initialChangeRater_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIStorePro_initialChangeRater_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIStorePro_initialChangeRater_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("UIStorePro_initialChangeRater_value"), obj(vec![("current", n(0.0_f64)), ("last", V::Undef)])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIStorePro_initialChangeRater_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStorePro_useStorePro_lambda_150 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:106#UIStorePro_useStorePro_lambda_150
pub fn p_UIStorePro_useStorePro_lambda_150(bound: &[V], args: &[V]) -> R {
    let mut v_type = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_initialStore = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_UIStorePro_makeStorePro(&[], &[v_type.clone(), v_initialStore.clone()])?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStorePro_useStorePro_lambda_151 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:108#UIStorePro_useStorePro_lambda_151
pub fn p_UIStorePro_useStorePro_lambda_151(bound: &[V], args: &[V]) -> R {
    let mut v_actions = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_setStore = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_storeUpdater = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_historyChangeRater = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_updateRate = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_historyDebounce = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 4) };
    let mut v_timer = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 5) };
    let mut v_debounceTime = if bound.is_empty() { arg(args, 7) } else { bound_arg(bound, 6) };
    let mut v_scope_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_doValue: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    v_scope_1 = obj(vec![]);
    let _ = put(&v_scope_1, &crate::lit!("actions"), v_actions.clone()).map(|_| V::Null)?;
    if truthy(&not(&V::Bool(strict_eq(&kind_of(&member(&v_scope_1, &crate::lit!("actions"))?), &crate::lit!("list"))))) {
        let _ = put(&v_scope_1, &crate::lit!("actions"), arr(vec![member(&v_scope_1, &crate::lit!("actions"))?])).map(|_| V::Null)?;
    }
    v_port_2 = adapters::port("immutable.some", &[member(&v_scope_1, &crate::lit!("actions"))?, proc_value(p_UIStorePro_useStorePro_lambda_151_lambda_273, vec![], "")], "actions.some")?;
    v_doValue = v_port_2.clone();
    v_called_3 = call_text(&v_setStore, &[proc_value(p_UIStorePro_useStorePro_lambda_151_lambda_274, vec![v_storeUpdater.clone(), v_doValue.clone(), v_historyChangeRater.clone(), v_updateRate.clone(), v_historyDebounce.clone(), v_timer.clone(), v_setStore.clone(), v_debounceTime.clone(), v_scope_1.clone()], "")], "setStore")?;
    return Ok(proc_value(p_UIStorePro_useStorePro_lambda_151_lambda_275, vec![v_timer.clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStorePro_useStorePro_lambda_152 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:169#UIStorePro_useStorePro_lambda_152
pub fn p_UIStorePro_useStorePro_lambda_152(bound: &[V], args: &[V]) -> R {
    let mut v_steps = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_setStore = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    if truthy(&is_undefined(&v_steps)) {
        v_steps = n(1.0_f64);
    }
    v_called_1 = call_text(&v_setStore, &[proc_value(p_UIStorePro_useStorePro_lambda_152_lambda_276, vec![v_steps.clone()], "")], "setStore")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStorePro_useStorePro_lambda_153 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:176#UIStorePro_useStorePro_lambda_153
pub fn p_UIStorePro_useStorePro_lambda_153(bound: &[V], args: &[V]) -> R {
    let mut v_steps = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_setStore = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    if truthy(&is_undefined(&v_steps)) {
        v_steps = n(1.0_f64);
    }
    v_called_1 = call_text(&v_setStore, &[proc_value(p_UIStorePro_useStorePro_lambda_153_lambda_277, vec![v_steps.clone()], "")], "setStore")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStorePro_useStorePro_lambda_154 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:183#UIStorePro_useStorePro_lambda_154
pub fn p_UIStorePro_useStorePro_lambda_154(bound: &[V], args: &[V]) -> R {
    let mut v_type = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_initialStore = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_timer = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_historyDebounce = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_historyChangeRater = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_setStore = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_port_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    v_port_1 = adapters::port("js.clearTimeout", &[member(&v_timer, &crate::lit!("current"))?], "clearTimeout")?;
    let _ = put(&v_historyDebounce, &crate::lit!("current"), arr(vec![])).map(|_| V::Null)?;
    v_value_2 = p_UIStorePro_initialChangeRater_value(&[], &[])?;
    let _ = put(&v_historyChangeRater, &crate::lit!("current"), v_value_2.clone()).map(|_| V::Null)?;
    v_r_4 = p_UIStorePro_makeStorePro(&[], &[v_type.clone(), v_initialStore.clone()])?;
    v_called_3 = call_text(&v_setStore, &[v_r_4.clone()], "setStore")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStorePro_useStorePro_lambda_151_lambda_273 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:112#UIStorePro_useStorePro_lambda_151_lambda_273
pub fn p_UIStorePro_useStorePro_lambda_151_lambda_273(bound: &[V], args: &[V]) -> R {
    let v_action = args.get(0).unwrap_or(&V::Undef);
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_UIStoreActions_isAffectingValue(&[], &[(*v_action).clone()])?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStorePro_useStorePro_lambda_151_lambda_274 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:114#UIStorePro_useStorePro_lambda_151_lambda_274
pub fn p_UIStorePro_useStorePro_lambda_151_lambda_274(bound: &[V], args: &[V]) -> R {
    let mut v_prevStore = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_storeUpdater = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_doValue = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_historyChangeRater = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_updateRate = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_historyDebounce = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 4) };
    let mut v_timer = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 5) };
    let mut v_setStore = if bound.is_empty() { arg(args, 7) } else { bound_arg(bound, 6) };
    let mut v_debounceTime = if bound.is_empty() { arg(args, 8) } else { bound_arg(bound, 7) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 9) } else { bound_arg(bound, 8) };
    let mut v_scope_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_newStore: V = V::Undef;
    let mut v_value_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_value_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_obj_11: V = V::Undef;
    let mut v_obj_12: V = V::Undef;
    let mut v_value_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_value_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    v_scope_2 = obj(vec![]);
    v_called_3 = call_text(&v_storeUpdater, &[member(&v_scope_1, &crate::lit!("actions"))?], "storeUpdater")?;
    v_called_4 = call_text(&v_called_3, &[member(&v_prevStore, &crate::lit!("current"))?], "called_3")?;
    v_port_5 = adapters::port("immutable.set", &[v_prevStore.clone(), crate::lit!("current"), v_called_4.clone()], "prevStore.set")?;
    v_newStore = v_port_5.clone();
    if truthy(&not(&V::Bool(truthy(&v_doValue)))) {
        v_value_6 = p_UIStorePro_doingValueSelector_value(&[], &[])?;
        v_port_7 = adapters::port("immutable.getIn", &[v_newStore.clone(), v_value_6.clone()], "newStore.getIn")?;
        if truthy(&not(&V::Bool(truthy(&v_port_7)))) {
            v_port_8 = adapters::port("immutable.setIn", &[v_newStore.clone(), arr(vec![crate::lit!("list"), member(&v_newStore, &crate::lit!("activeIndex"))?]), member(&v_newStore, &crate::lit!("current"))?], "newStore.setIn")?;
            return Ok(v_port_8.clone());
        } else {
            return Ok(v_newStore.clone());
        }
    } else {
        v_value_9 = p_UIStorePro_doingValueSelector_value(&[], &[])?;
        v_port_10 = adapters::port("immutable.setIn", &[v_newStore.clone(), v_value_9.clone(), V::Bool(true)], "newStore.setIn")?;
        v_newStore = v_port_10.clone();
        v_obj_11 = member(&v_historyChangeRater, &crate::lit!("current"))?;
        let _ = put(&v_obj_11, &crate::lit!("current"), (if truthy(&compare("gt", &member(&member(&v_historyChangeRater, &crate::lit!("current"))?, &crate::lit!("current"))?, &n(1000.0_f64))?) { n(0.0_f64) } else { add(&member(&member(&v_historyChangeRater, &crate::lit!("current"))?, &crate::lit!("current"))?, &n(1.0_f64))? })).map(|_| V::Null)?;
        v_obj_12 = member(&v_historyChangeRater, &crate::lit!("current"))?;
        v_value_13 = p_UIStorePro_doingValueSelector_value(&[], &[])?;
        v_port_14 = adapters::port("immutable.setIn", &[member(&v_newStore, &crate::lit!("current"))?, v_value_13.clone(), V::Bool(false)], "newStore.current.setIn")?;
        let _ = put(&v_obj_12, &crate::lit!("last"), v_port_14.clone()).map(|_| V::Null)?;
        let _ = put(&v_scope_2, &crate::lit!("historyAdded"), V::Bool(false)).map(|_| V::Null)?;
        if truthy(&V::Bool(strict_eq(&remainder(&member(&member(&v_historyChangeRater, &crate::lit!("current"))?, &crate::lit!("current"))?, &v_updateRate)?, &n(0.0_f64)))) {
            let _ = put(&v_scope_2, &crate::lit!("historyAdded"), V::Bool(true)).map(|_| V::Null)?;
            v_value_15 = p_UIStorePro_doingValueSelector_value(&[], &[])?;
            v_port_16 = adapters::port("immutable.setIn", &[member(&v_newStore, &crate::lit!("current"))?, v_value_15.clone(), V::Bool(false)], "newStore.current.setIn")?;
            v_port_17 = adapters::port("immutable.push", &[member(&v_historyDebounce, &crate::lit!("current"))?, v_port_16.clone()], "historyDebounce.current.push")?;
        }
        v_port_18 = adapters::port("js.clearTimeout", &[member(&v_timer, &crate::lit!("current"))?], "clearTimeout")?;
        v_port_19 = adapters::port("js.setTimeout", &[proc_value(p_UIStorePro_useStorePro_lambda_151_lambda_274_lambda_352, vec![v_updateRate.clone(), v_historyChangeRater.clone(), v_historyDebounce.clone(), v_setStore.clone(), v_prevStore.clone(), v_scope_2.clone()], ""), v_debounceTime.clone()], "setTimeout")?;
        let _ = put(&v_timer, &crate::lit!("current"), v_port_19.clone()).map(|_| V::Null)?;
        return Ok(v_newStore.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStorePro_useStorePro_lambda_151_lambda_275 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:166#UIStorePro_useStorePro_lambda_151_lambda_275
pub fn p_UIStorePro_useStorePro_lambda_151_lambda_275(bound: &[V], args: &[V]) -> R {
    let mut v_timer = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("js.clearTimeout", &[member(&v_timer, &crate::lit!("current"))?], "clearTimeout")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStorePro_useStorePro_lambda_152_lambda_276 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:170#UIStorePro_useStorePro_lambda_152_lambda_276
pub fn p_UIStorePro_useStorePro_lambda_152_lambda_276(bound: &[V], args: &[V]) -> R {
    let mut v_prevStore = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_steps = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_nextIndex: V = V::Undef;
    let mut v_r_1: V = V::Undef;
    v_nextIndex = add(&member(&v_prevStore, &crate::lit!("activeIndex"))?, &v_steps)?;
    v_r_1 = p_UIStorePro_toHistory(&[], &[v_prevStore.clone(), v_nextIndex.clone()])?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStorePro_useStorePro_lambda_153_lambda_277 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:177#UIStorePro_useStorePro_lambda_153_lambda_277
pub fn p_UIStorePro_useStorePro_lambda_153_lambda_277(bound: &[V], args: &[V]) -> R {
    let mut v_prevStore = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_steps = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_nextIndex: V = V::Undef;
    let mut v_r_1: V = V::Undef;
    v_nextIndex = arith("sub", &member(&v_prevStore, &crate::lit!("activeIndex"))?, &v_steps)?;
    v_r_1 = p_UIStorePro_toHistory(&[], &[v_prevStore.clone(), v_nextIndex.clone()])?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// doingValueSelector (made once)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:85#doingValueSelector (made once)
pub fn p_UIStorePro_doingValueSelector_value(bound: &[V], args: &[V]) -> R {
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

/// UIStorePro_useStorePro_lambda_151_lambda_274_lambda_352 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:140#UIStorePro_useStorePro_lambda_151_lambda_274_lambda_352
pub fn p_UIStorePro_useStorePro_lambda_151_lambda_274_lambda_352(bound: &[V], args: &[V]) -> R {
    let mut v_updateRate = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_historyChangeRater = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_historyDebounce = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_setStore = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_prevStore = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_scope_2 = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 5) };
    let mut v_t_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    v_t_1 = { let t = not(&V::Bool(truthy(&member(&v_scope_2, &crate::lit!("historyAdded"))?))); if truthy(&t) { V::Bool(!strict_eq(&v_updateRate, &n(1.0_f64))) } else { t } };
    if truthy(&{ let t = v_t_1.clone(); if truthy(&t) { V::Bool(truthy(&member(&member(&v_historyChangeRater, &crate::lit!("current"))?, &crate::lit!("last"))?)) } else { t } }) {
        v_port_2 = adapters::port("immutable.push", &[member(&v_historyDebounce, &crate::lit!("current"))?, member(&member(&v_historyChangeRater, &crate::lit!("current"))?, &crate::lit!("last"))?], "historyDebounce.current.push")?;
    }
    if truthy(&V::Bool(strict_eq(&member(&member(&v_historyDebounce, &crate::lit!("current"))?, &crate::lit!("length"))?, &n(0.0_f64)))) {
        return Ok(V::Undef);
    } else {
        v_called_3 = call_text(&v_setStore, &[proc_value(p_UIStorePro_useStorePro_lambda_151_lambda_274_lambda_352_lambda_381, vec![v_historyDebounce.clone(), v_historyChangeRater.clone()], "")], "setStore")?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStorePro_useStorePro_lambda_151_lambda_274_lambda_352_lambda_381 (packages/pro/src/UIStorePro/UIStorePro.ts)
/// @origin @ui-schema/pro@0.0.0/UIStorePro/UIStorePro.ts:146#UIStorePro_useStorePro_lambda_151_lambda_274_lambda_352_lambda_381
pub fn p_UIStorePro_useStorePro_lambda_151_lambda_274_lambda_352_lambda_381(bound: &[V], args: &[V]) -> R {
    let mut v_prevStore = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_historyDebounce = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_historyChangeRater = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_activeIndex: V = V::Undef;
    let mut v_list: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_value_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_value_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_activeIndex = member(&v_prevStore, &crate::lit!("activeIndex"))?;
    v_list = member(&v_prevStore, &crate::lit!("list"))?;
    if truthy(&compare("lt", &v_activeIndex, &arith("sub", &member(&v_list, &crate::lit!("size"))?, &n(1.0_f64))?)?) {
        v_port_1 = adapters::port("immutable.splice", &[v_list.clone(), add(&v_activeIndex, &n(1.0_f64))?, arith("sub", &member(&v_list, &crate::lit!("size"))?, &v_activeIndex)?], "list.splice")?;
        v_list = v_port_1.clone();
    }
    v_port_2 = adapters::port("js.items", &[member(&v_historyDebounce, &crate::lit!("current"))?], "historyDebounce.current")?;
    v_port_3 = adapters::port("immutable.push", &spread(&concatenate(&[arr(vec![v_list.clone()]), v_port_2.clone()])), "list.push")?;
    v_list = v_port_3.clone();
    let _ = put(&v_historyDebounce, &crate::lit!("current"), arr(vec![])).map(|_| V::Null)?;
    v_value_4 = p_UIStorePro_initialChangeRater_value(&[], &[])?;
    let _ = put(&v_historyChangeRater, &crate::lit!("current"), v_value_4.clone()).map(|_| V::Null)?;
    v_port_5 = adapters::port("immutable.set", &[v_prevStore.clone(), crate::lit!("list"), v_list.clone()], "")?;
    v_port_6 = adapters::port("immutable.set", &[v_port_5.clone(), crate::lit!("activeIndex"), arith("sub", &member(&v_list, &crate::lit!("size"))?, &n(1.0_f64))?], "")?;
    v_value_7 = p_UIStorePro_doingValueSelector_value(&[], &[])?;
    v_port_8 = adapters::port("immutable.setIn", &[v_port_6.clone(), v_value_7.clone(), V::Bool(false)], "")?;
    return Ok(v_port_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "UIStorePro_UIStoreProRecord_value" => Some((p_UIStorePro_UIStoreProRecord_value as ProcFn, &[])),
        "UIStorePro_UIStorePro_init" => Some((p_UIStorePro_UIStorePro_init as ProcFn, &["this"])),
        "UIStorePro_makeStorePro" => Some((p_UIStorePro_makeStorePro as ProcFn, &["type", "initialStore"])),
        "UIStorePro_toHistory" => Some((p_UIStorePro_toHistory as ProcFn, &["prevStore", "index"])),
        "UIStorePro_useStorePro" => Some((p_UIStorePro_useStorePro as ProcFn, &["arg_0"])),
        "UIStorePro_defaultStoreOptions_value" => Some((p_UIStorePro_defaultStoreOptions_value as ProcFn, &[])),
        "UIStorePro_initialChangeRater_value" => Some((p_UIStorePro_initialChangeRater_value as ProcFn, &[])),
        "UIStorePro_useStorePro_lambda_150" => Some((p_UIStorePro_useStorePro_lambda_150 as ProcFn, &["type", "initialStore"])),
        "UIStorePro_useStorePro_lambda_151" => Some((p_UIStorePro_useStorePro_lambda_151 as ProcFn, &["actions", "setStore", "storeUpdater", "historyChangeRater", "updateRate", "historyDebounce", "timer", "debounceTime"])),
        "UIStorePro_useStorePro_lambda_152" => Some((p_UIStorePro_useStorePro_lambda_152 as ProcFn, &["steps", "setStore"])),
        "UIStorePro_useStorePro_lambda_153" => Some((p_UIStorePro_useStorePro_lambda_153 as ProcFn, &["steps", "setStore"])),
        "UIStorePro_useStorePro_lambda_154" => Some((p_UIStorePro_useStorePro_lambda_154 as ProcFn, &["type", "initialStore", "timer", "historyDebounce", "historyChangeRater", "setStore"])),
        "UIStorePro_useStorePro_lambda_151_lambda_273" => Some((p_UIStorePro_useStorePro_lambda_151_lambda_273 as ProcFn, &["action"])),
        "UIStorePro_useStorePro_lambda_151_lambda_274" => Some((p_UIStorePro_useStorePro_lambda_151_lambda_274 as ProcFn, &["prevStore", "storeUpdater", "doValue", "historyChangeRater", "updateRate", "historyDebounce", "timer", "setStore", "debounceTime", "scope_1"])),
        "UIStorePro_useStorePro_lambda_151_lambda_275" => Some((p_UIStorePro_useStorePro_lambda_151_lambda_275 as ProcFn, &["timer"])),
        "UIStorePro_useStorePro_lambda_152_lambda_276" => Some((p_UIStorePro_useStorePro_lambda_152_lambda_276 as ProcFn, &["prevStore", "steps"])),
        "UIStorePro_useStorePro_lambda_153_lambda_277" => Some((p_UIStorePro_useStorePro_lambda_153_lambda_277 as ProcFn, &["prevStore", "steps"])),
        "UIStorePro_doingValueSelector_value" => Some((p_UIStorePro_doingValueSelector_value as ProcFn, &[])),
        "UIStorePro_useStorePro_lambda_151_lambda_274_lambda_352" => Some((p_UIStorePro_useStorePro_lambda_151_lambda_274_lambda_352 as ProcFn, &["updateRate", "historyChangeRater", "historyDebounce", "setStore", "prevStore", "scope_2"])),
        "UIStorePro_useStorePro_lambda_151_lambda_274_lambda_352_lambda_381" => Some((p_UIStorePro_useStorePro_lambda_151_lambda_274_lambda_352_lambda_381 as ProcFn, &["prevStore", "historyDebounce", "historyChangeRater"])),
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
