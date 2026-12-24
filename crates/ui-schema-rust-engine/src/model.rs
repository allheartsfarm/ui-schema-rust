// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust::model::*;

/// UIMetaProvider (packages/react/src/UIMeta/UIMeta.tsx)
/// @origin @ui-schema/react@0.0.0/UIMeta/UIMeta.tsx:52#UIMetaProvider
pub fn p_UIMeta_UIMetaProvider(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_opt_4: V = V::Undef;
    let mut v_opt_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_Next: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_ctx: V = V::Undef;
    let mut v_value_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("children"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[v_arg_0.clone(), arr(vec![crate::lit!("children")])], "")?;
    v_props = v_port_3.clone();
    v_opt_4 = member(&v_props, &crate::lit!("binding"))?;
    v_opt_5 = member(&v_props, &crate::lit!("binding"))?;
    v_r_6 = p_NextPlugin_useNext(&[], &[(if truthy(&{ let t = V::Bool(strict_eq(&v_opt_4, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_4) } }) { V::Undef } else { member(&v_opt_4, &crate::lit!("WidgetRenderer"))? }), (if truthy(&{ let t = V::Bool(strict_eq(&v_opt_5, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_5) } }) { V::Undef } else { member(&v_opt_5, &crate::lit!("widgetPlugins"))? })])?;
    v_Next = v_r_6.clone();
    v_port_7 = adapters::port("react.useMemo", &[proc_value(p_UIMeta_UIMetaProvider_lambda_5, vec![v_props.clone()], ""), arr(vec![member(&v_props, &crate::lit!("binding"))?])], "React.useMemo")?;
    v_r_8 = p_useMemoObject_useMemoObject(&[], &[merge_maps(&arr(vec![v_props.clone(), obj(vec![("Next", v_Next.clone()), ("binding", v_port_7.clone())])]))?])?;
    v_ctx = v_r_8.clone();
    v_value_9 = p_UIMeta_UIMetaContextObj_value(&[], &[])?;
    v_port_10 = adapters::port("framework.element", &[member(&v_value_9, &crate::lit!("Provider"))?, obj(vec![("value", v_ctx.clone())]), v_children.clone()], "")?;
    return Ok(v_port_10.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIMeta_UIMetaProvider_lambda_5 (packages/react/src/UIMeta/UIMeta.tsx)
/// @origin @ui-schema/react@0.0.0/UIMeta/UIMeta.tsx:65#UIMeta_UIMetaProvider_lambda_5
pub fn p_UIMeta_UIMetaProvider_lambda_5(bound: &[V], args: &[V]) -> R {
    let mut v_props = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_opt_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    v_opt_1 = member(&v_props, &crate::lit!("binding"))?;
    v_t_2 = (if truthy(&{ let t = V::Bool(strict_eq(&v_opt_1, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_1) } }) { V::Undef } else { member(&v_opt_1, &crate::lit!("matchWidget"))? });
    return Ok(merge_maps(&arr(vec![member(&v_props, &crate::lit!("binding"))?, obj(vec![("matchWidget", (if truthy(&V::Bool(truthy(&v_t_2))) { v_t_2.clone() } else { declared_value(proc_value(p_matchWidget_matchWidget, vec![], "matchWidget"), p_matchWidget_matchWidget as ProcFn) }))])]))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIMetaContextObj (made once)
/// @origin @ui-schema/react@0.0.0/UIMeta/UIMeta.tsx:40#UIMetaContextObj (made once)
pub fn p_UIMeta_UIMetaContextObj_value(bound: &[V], args: &[V]) -> R {
    let mut v_field_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIMeta_UIMetaContextObj_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIMeta_UIMetaContextObj_value"))?);
    } else {
        v_field_1 = obj(vec![("name", crate::lit!("WidgetOverrideRenderer")), ("index", n(-1.0_f64)), ("plugin", V::Null), ("Component", proc_value(p_UIMeta_UIMetaContextObj_value_lambda_9, vec![], "Component"))]);
        v_port_2 = adapters::port("react.createContext", &[obj(vec![("t", proc_value(p_UIMeta_UIMetaContextObj_value_lambda_8, vec![], "t")), ("Next", v_field_1.clone())])], "React.createContext")?;
        let _ = put(&v_app, &crate::lit!("UIMeta_UIMetaContextObj_value"), v_port_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIMeta_UIMetaContextObj_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useUIMeta (packages/react/src/UIMeta/UIMeta.tsx)
/// @origin @ui-schema/react@0.0.0/UIMeta/UIMeta.tsx:81#useUIMeta
pub fn p_UIMeta_useUIMeta(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_value_1 = p_UIMeta_UIMetaContextObj_value(&[], &[])?;
    v_port_2 = adapters::port("react.useContext", &[v_value_1.clone()], "React.useContext")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIMeta_UIMetaContextObj_value_lambda_8 (packages/react/src/UIMeta/UIMeta.tsx)
/// @origin @ui-schema/react@0.0.0/UIMeta/UIMeta.tsx:41#UIMeta_UIMetaContextObj_value_lambda_8
pub fn p_UIMeta_UIMetaContextObj_value_lambda_8(bound: &[V], args: &[V]) -> R {
    let mut v_text = arg(args, 0);
    return Ok(v_text.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIMeta_UIMetaContextObj_value_lambda_9 (packages/react/src/UIMeta/UIMeta.tsx)
/// @origin @ui-schema/react@0.0.0/UIMeta/UIMeta.tsx:48#UIMeta_UIMetaContextObj_value_lambda_9
pub fn p_UIMeta_UIMetaContextObj_value_lambda_9(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_WidgetOverride: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("WidgetOverride"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("WidgetOverride"))?;
    v_WidgetOverride = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[v_arg_0.clone(), arr(vec![crate::lit!("WidgetOverride")])], "")?;
    v_props = v_port_3.clone();
    if truthy(&V::Bool(truthy(&v_WidgetOverride))) {
        v_port_4 = adapters::port("framework.element", &[v_WidgetOverride.clone(), merge_maps(&arr(vec![v_props.clone()]))?], "")?;
        v_t_5 = v_port_4.clone();
    } else {
        v_t_5 = V::Null;
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStoreProvider (packages/react/src/UIStore/UIStoreProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStoreProvider.tsx:29#UIStoreProvider
pub fn p_UIStoreProvider_UIStoreProvider(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_store: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_ctx: V = V::Undef;
    let mut v_value_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("children"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_2.clone();
    v_part_3 = member(&v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_3.clone();
    v_part_4 = member(&v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_4.clone();
    v_part_5 = member(&v_arg_0, &crate::lit!("store"))?;
    v_store = v_part_5.clone();
    v_port_6 = adapters::port("js.objectRest", &[v_arg_0.clone(), arr(vec![crate::lit!("children"), crate::lit!("showValidity"), crate::lit!("onChange"), crate::lit!("store")])], "")?;
    v_props = v_port_6.clone();
    v_port_7 = adapters::port("react.useMemo", &[proc_value(p_UIStoreProvider_UIStoreProvider_lambda_6, vec![v_showValidity.clone(), v_store.clone()], ""), arr(vec![v_showValidity.clone(), v_store.clone()])], "React.useMemo")?;
    v_ctx = v_port_7.clone();
    v_value_8 = p_UIStoreProvider_UIStoreContextObj_value(&[], &[])?;
    v_port_9 = adapters::port("framework.element", &[declared_value(proc_value(p_UIStoreActionsProvider_UIStoreActionsProvider, vec![], "UIStoreActionsProvider"), p_UIStoreActionsProvider_UIStoreActionsProvider as ProcFn), obj(vec![("onChange", v_onChange.clone())]), v_children.clone()], "")?;
    v_port_10 = adapters::port("framework.element", &[declared_value(proc_value(p_UIStoreProvider_UIConfigProvider, vec![], "UIConfigProvider"), p_UIStoreProvider_UIConfigProvider as ProcFn), merge_maps(&arr(vec![v_props.clone()]))?, v_port_9.clone()], "")?;
    v_port_11 = adapters::port("framework.element", &[member(&v_value_8, &crate::lit!("Provider"))?, obj(vec![("value", v_ctx.clone())]), v_port_10.clone()], "")?;
    return Ok(v_port_11.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStoreProvider_UIStoreProvider_lambda_6 (packages/react/src/UIStore/UIStoreProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStoreProvider.tsx:36#UIStoreProvider_UIStoreProvider_lambda_6
pub fn p_UIStoreProvider_UIStoreProvider_lambda_6(bound: &[V], args: &[V]) -> R {
    let mut v_showValidity = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_store = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    return Ok(obj(vec![("showValidity", v_showValidity.clone()), ("store", v_store.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStoreContextObj (made once)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStoreProvider.tsx:12#UIStoreContextObj (made once)
pub fn p_UIStoreProvider_UIStoreContextObj_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIStoreProvider_UIStoreContextObj_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIStoreProvider_UIStoreContextObj_value"))?);
    } else {
        v_port_1 = adapters::port("react.createContext", &[obj(vec![])], "React.createContext")?;
        let _ = put(&v_app, &crate::lit!("UIStoreProvider_UIStoreContextObj_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIStoreProvider_UIStoreContextObj_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIConfigProvider (packages/react/src/UIStore/UIStoreProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStoreProvider.tsx:19#UIConfigProvider
pub fn p_UIStoreProvider_UIConfigProvider(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_value_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("children"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[v_arg_0.clone(), arr(vec![crate::lit!("children")])], "")?;
    v_props = v_port_3.clone();
    v_port_4 = adapters::port("js.items", &[values_of(&v_props)?], "")?;
    v_port_5 = adapters::port("react.useMemo", &[proc_value(p_UIStoreProvider_UIConfigProvider_lambda_46, vec![v_props.clone()], ""), v_port_4.clone()], "React.useMemo")?;
    v_value = v_port_5.clone();
    v_value_6 = p_UIStoreProvider_UIConfigContextObj_value(&[], &[])?;
    v_port_7 = adapters::port("framework.element", &[member(&v_value_6, &crate::lit!("Provider"))?, obj(vec![("value", v_value.clone())]), v_children.clone()], "")?;
    return Ok(v_port_7.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useUIConfig (packages/react/src/UIStore/UIStoreProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStoreProvider.tsx:55#useUIConfig
pub fn p_UIStoreProvider_useUIConfig(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_value_1 = p_UIStoreProvider_UIConfigContextObj_value(&[], &[])?;
    v_port_2 = adapters::port("react.useContext", &[v_value_1.clone()], "React.useContext")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useUIStore (packages/react/src/UIStore/UIStoreProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStoreProvider.tsx:48#useUIStore
pub fn p_UIStoreProvider_useUIStore(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_value_1 = p_UIStoreProvider_UIStoreContextObj_value(&[], &[])?;
    v_port_2 = adapters::port("react.useContext", &[v_value_1.clone()], "React.useContext")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStoreProvider_UIConfigProvider_lambda_46 (packages/react/src/UIStore/UIStoreProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStoreProvider.tsx:23#UIStoreProvider_UIConfigProvider_lambda_46
pub fn p_UIStoreProvider_UIConfigProvider_lambda_46(bound: &[V], args: &[V]) -> R {
    let mut v_props = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok(merge_maps(&arr(vec![v_props.clone()]))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIConfigContextObj (made once)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStoreProvider.tsx:14#UIConfigContextObj (made once)
pub fn p_UIStoreProvider_UIConfigContextObj_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIStoreProvider_UIConfigContextObj_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIStoreProvider_UIConfigContextObj_value"))?);
    } else {
        v_port_1 = adapters::port("react.createContext", &[obj(vec![])], "React.createContext")?;
        let _ = put(&v_app, &crate::lit!("UIStoreProvider_UIConfigContextObj_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIStoreProvider_UIConfigContextObj_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetEngine (packages/react/src/WidgetEngine/WidgetEngine.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/WidgetEngine.tsx:83#WidgetEngine
pub fn p_WidgetEngine_WidgetEngine(bound: &[V], args: &[V]) -> R {
    let mut v_props = arg(args, 0);
    let mut v_r_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_Next: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_meta: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_config: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_check_8: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_store: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_r_11: V = V::Undef;
    let mut v_check_12: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_check_14: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_customBinding: V = V::Undef;
    let mut v_part_16: V = V::Undef;
    let mut v_StackWrapper: V = V::Undef;
    let mut v_part_17: V = V::Undef;
    let mut v_wrapperProps: V = V::Undef;
    let mut v_part_18: V = V::Undef;
    let mut v_isRoot: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_nestedProps: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_parentSchema: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_r_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_t_23: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_opt_25: V = V::Undef;
    let mut v_called_24: V = V::Undef;
    let mut v_values: V = V::Undef;
    let mut v_r_26: V = V::Undef;
    let mut v_currentStoreKeys: V = V::Undef;
    let mut v_activeWidgets: V = V::Undef;
    let mut v_t_29: V = V::Undef;
    let mut v_opt_28: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_isVirtual: V = V::Undef;
    let mut v_value_30: V = V::Undef;
    let mut v_t_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_stack: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_t_34: V = V::Undef;
    let mut v_wrappedStack: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_t_38: V = V::Undef;
    let mut v_t_39: V = V::Undef;
    v_r_1 = p_UIMeta_useUIMeta(&[], &[])?;
    v_check_2 = destructure(&v_r_1, &crate::lit!("binding"), &V::Null)?;
    v_part_3 = member(&v_r_1, &crate::lit!("binding"))?;
    v_binding = v_part_3.clone();
    v_part_4 = member(&v_r_1, &crate::lit!("Next"))?;
    v_Next = v_part_4.clone();
    v_port_5 = adapters::port("js.objectRest", &[v_r_1.clone(), arr(vec![crate::lit!("binding"), crate::lit!("Next")])], "")?;
    v_meta = v_port_5.clone();
    v_r_6 = p_UIStoreProvider_useUIConfig(&[], &[])?;
    v_config = v_r_6.clone();
    v_r_7 = p_UIStoreProvider_useUIStore(&[], &[])?;
    v_check_8 = destructure(&v_r_7, &crate::lit!("store"), &V::Null)?;
    v_part_9 = member(&v_r_7, &crate::lit!("store"))?;
    v_store = v_part_9.clone();
    v_part_10 = member(&v_r_7, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_10.clone();
    v_r_11 = p_UIStoreActionsProvider_useUIStoreActions(&[], &[])?;
    v_check_12 = destructure(&v_r_11, &crate::lit!("onChange"), &V::Null)?;
    v_part_13 = member(&v_r_11, &crate::lit!("onChange"))?;
    v_onChange = v_part_13.clone();
    v_check_14 = destructure(&v_props, &crate::lit!("binding"), &crate::lit!("props"))?;
    v_part_15 = member(&v_props, &crate::lit!("binding"))?;
    v_customBinding = v_part_15.clone();
    v_part_16 = member(&v_props, &crate::lit!("StackWrapper"))?;
    v_StackWrapper = v_part_16.clone();
    v_part_17 = member(&v_props, &crate::lit!("wrapperProps"))?;
    v_wrapperProps = v_part_17.clone();
    v_part_18 = member(&v_props, &crate::lit!("isRoot"))?;
    v_isRoot = v_part_18.clone();
    v_port_19 = adapters::port("js.objectRest", &[v_props.clone(), arr(vec![crate::lit!("binding"), crate::lit!("StackWrapper"), crate::lit!("wrapperProps"), crate::lit!("isRoot")])], "")?;
    v_nestedProps = v_port_19.clone();
    v_schema = V::Undef;
    v_parentSchema = V::Undef;
    v_storeKeys = V::Undef;
    v_r_20 = p_WidgetEngine_isRootProps(&[], &[v_props.clone()])?;
    if truthy(&V::Bool(truthy(&v_r_20))) {
        v_port_21 = adapters::port("immutable.List", &[arr(vec![])], "List")?;
        v_storeKeys = v_port_21.clone();
        v_schema = member(&v_props, &crate::lit!("schema"))?;
        v_parentSchema = V::Undef;
    } else {
        v_t_23 = member(&v_props, &crate::lit!("storeKeys"))?;
        if truthy(&not(&V::Bool(truthy(&v_t_23)))) {
            v_port_22 = adapters::port("immutable.List", &[arr(vec![])], "List")?;
            v_t_23 = v_port_22.clone();
        }
        v_storeKeys = v_t_23.clone();
        v_schema = member(&v_props, &crate::lit!("schema"))?;
        v_parentSchema = member(&v_props, &crate::lit!("parentSchema"))?;
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_store, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_store) } }) {
        v_opt_25 = V::Undef;
    } else {
        v_called_24 = method_call(&v_store, &crate::lit!("extractValues"), &[v_storeKeys.clone()], true, false, "store?.extractValues")?;
        v_opt_25 = v_called_24.clone();
    }
    v_values = v_opt_25.clone();
    v_r_26 = p_useImmutable_useImmutable(&[], &[v_storeKeys.clone()])?;
    v_currentStoreKeys = v_r_26.clone();
    v_activeWidgets = (if truthy(&V::Bool(truthy(&v_customBinding))) { v_customBinding.clone() } else { v_binding.clone() });
    v_t_29 = member(&v_props, &crate::lit!("isVirtual"))?;
    if truthy(&not(&V::Bool(truthy(&v_t_29)))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_28 = V::Undef;
        } else {
            v_port_27 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("hidden")], "schema?.get")?;
            v_opt_28 = v_port_27.clone();
        }
        v_t_29 = v_opt_28.clone();
    }
    v_isVirtual = V::Bool(truthy(&v_t_29));
    if truthy(&not(&V::Bool(truthy(&v_Next)))) {
        return Ok(V::Null);
    } else {
        v_value_30 = p_NextPlugin_NextPluginMemo_value(&[], &[])?;
        v_t_31 = member(&v_props, &crate::lit!("showValidity"))?;
        v_port_32 = adapters::port("framework.element", &[v_value_30.clone(), merge_maps(&arr(vec![v_meta.clone(), v_config.clone(), v_nestedProps.clone(), obj(vec![("Next", v_Next.clone()), ("showValidity", (if truthy(&V::Bool(truthy(&v_t_31))) { v_t_31.clone() } else { v_showValidity.clone() })), ("onChange", v_onChange.clone())]), (if truthy(&V::Bool(truthy(&v_values))) { v_values.clone() } else { obj(vec![]) }), obj(vec![("value", (if truthy(&{ let t = V::Bool(strict_eq(&v_values, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_values) } }) { V::Undef } else { member(&v_values, &crate::lit!("value"))? })), ("internalValue", (if truthy(&{ let t = V::Bool(strict_eq(&v_values, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_values) } }) { V::Undef } else { member(&v_values, &crate::lit!("internalValue"))? })), ("valid", V::Bool(true)), ("isVirtual", v_isVirtual.clone()), ("binding", v_activeWidgets.clone()), ("storeKeys", v_currentStoreKeys.clone()), ("parentSchema", v_parentSchema.clone()), ("schema", v_schema.clone())])]))?], "")?;
        v_stack = v_port_32.clone();
        if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_StackWrapper))) { not(&V::Bool(truthy(&v_isVirtual))) } else { v_StackWrapper.clone() })))) {
            v_port_33 = adapters::port("framework.element", &[v_StackWrapper.clone(), merge_maps(&arr(vec![obj(vec![("schema", v_schema.clone()), ("storeKeys", v_currentStoreKeys.clone())]), (if truthy(&V::Bool(truthy(&v_wrapperProps))) { v_wrapperProps.clone() } else { obj(vec![]) })]))?, v_stack.clone()], "")?;
            v_t_34 = v_port_33.clone();
        } else {
            v_t_34 = v_stack.clone();
        }
        v_wrappedStack = v_t_34.clone();
        if truthy(&V::Bool(truthy(&v_schema))) {
            if truthy(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_activeWidgets, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_activeWidgets) } }) { V::Undef } else { member(&v_activeWidgets, &crate::lit!("ErrorFallback"))? })))) {
                v_port_35 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("type")], "schema.get")?;
                v_port_36 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("widget")], "schema.get")?;
                v_port_37 = adapters::port("framework.element", &[class_value_of(&crate::lit!("WidgetEngineErrorBoundary_WidgetEngineErrorBoundary")), obj(vec![("FallbackComponent", member(&v_activeWidgets, &crate::lit!("ErrorFallback"))?), ("type", v_port_35.clone()), ("widget", v_port_36.clone()), ("storeKeys", v_currentStoreKeys.clone())]), v_wrappedStack.clone()], "")?;
                v_t_38 = v_port_37.clone();
            } else {
                v_t_38 = v_wrappedStack.clone();
            }
            v_t_39 = v_t_38.clone();
        } else {
            v_t_39 = V::Null;
        }
        return Ok(v_t_39.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isRootProps (packages/react/src/WidgetEngine/WidgetEngine.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/WidgetEngine.tsx:79#isRootProps
pub fn p_WidgetEngine_isRootProps(bound: &[V], args: &[V]) -> R {
    let mut v_props = arg(args, 0);
    return Ok(V::Bool(strict_eq(&member(&v_props, &crate::lit!("isRoot"))?, &V::Bool(true))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createStore (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:88#createStore
pub fn p_UIStore_createStore(bound: &[V], args: &[V]) -> R {
    let mut v_values = arg(args, 0);
    let mut v_class_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_class_1 = p_UIStore_UIStore_value(&[], &[])?;
    v_port_2 = adapters::port("immutable.Map", &[], "Map")?;
    v_port_3 = adapters::port("js.construct", &[v_class_1.clone(), obj(vec![("values", v_values.clone()), ("internals", V::Undef), ("validity", V::Undef), ("meta", v_port_2.clone())])], "")?;
    return Ok(v_port_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStore (made once)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:59#UIStore (made once)
pub fn p_UIStore_UIStore_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIStore_UIStore_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIStore_UIStore_value"))?);
    } else {
        v_port_1 = adapters::port("immutable.Map", &[], "Map")?;
        v_port_2 = adapters::port("immutable.Record", &[obj(vec![("values", V::Undef), ("internals", V::Undef), ("validity", V::Undef), ("meta", v_port_1.clone()), ("valuesToJS", method_value(p_UIStore_UIStore_value_lambda_48, vec![], "valuesToJS")), ("getValues", method_value(p_UIStore_UIStore_value_lambda_49, vec![], "getValues")), ("getInternals", method_value(p_UIStore_UIStore_value_lambda_50, vec![], "getInternals")), ("getValidity", method_value(p_UIStore_UIStore_value_lambda_51, vec![], "getValidity")), ("extractValues", method_value(p_UIStore_UIStore_value_lambda_52, vec![], "extractValues")), ("extractValidity", method_value(p_UIStore_UIStore_value_lambda_53, vec![], "extractValidity"))])], "Record")?;
        let _ = put(&v_app, &crate::lit!("UIStore_UIStore_value"), v_port_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIStore_UIStore_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStore_UIStore_value_lambda_48 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:65#UIStore_UIStore_value_lambda_48
pub fn p_UIStore_UIStore_value_lambda_48(bound: &[V], args: &[V]) -> R {
    let mut v_this = arg(args, 0);
    let mut v_values: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    v_values = member(&v_this, &crate::lit!("values"))?;
    v_port_1 = adapters::port("immutable.Map.isMap", &[v_values.clone()], "Map.isMap")?;
    v_t_3 = v_port_1.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_3)))) {
        v_port_2 = adapters::port("immutable.List.isList", &[v_values.clone()], "List.isList")?;
        v_t_3 = v_port_2.clone();
    }
    v_t_5 = v_t_3.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_5)))) {
        v_port_4 = adapters::port("immutable.Record.isRecord", &[v_values.clone()], "Record.isRecord")?;
        v_t_5 = v_port_4.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_5))) {
        v_port_6 = adapters::port("immutable.toJS", &[v_values.clone()], "values.toJS")?;
        return Ok(v_port_6.clone());
    } else {
        return Ok(v_values.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStore_UIStore_value_lambda_49 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:71#UIStore_UIStore_value_lambda_49
pub fn p_UIStore_UIStore_value_lambda_49(bound: &[V], args: &[V]) -> R {
    let mut v_this = arg(args, 0);
    return Ok(member(&v_this, &crate::lit!("values"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStore_UIStore_value_lambda_50 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:74#UIStore_UIStore_value_lambda_50
pub fn p_UIStore_UIStore_value_lambda_50(bound: &[V], args: &[V]) -> R {
    let mut v_this = arg(args, 0);
    return Ok(member(&v_this, &crate::lit!("internals"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStore_UIStore_value_lambda_51 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:77#UIStore_UIStore_value_lambda_51
pub fn p_UIStore_UIStore_value_lambda_51(bound: &[V], args: &[V]) -> R {
    let mut v_this = arg(args, 0);
    return Ok(member(&v_this, &crate::lit!("validity"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStore_UIStore_value_lambda_52 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:80#UIStore_UIStore_value_lambda_52
pub fn p_UIStore_UIStore_value_lambda_52(bound: &[V], args: &[V]) -> R {
    let mut v_this = arg(args, 0);
    let mut v_storeKeys = arg(args, 1);
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_getValues_getValues(&[], &[v_storeKeys.clone(), v_this.clone()])?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStore_UIStore_value_lambda_53 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:83#UIStore_UIStore_value_lambda_53
pub fn p_UIStore_UIStore_value_lambda_53(bound: &[V], args: &[V]) -> R {
    let mut v_this = arg(args, 0);
    let mut v_storeKeys = arg(args, 1);
    let mut v_called_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_called_1 = method_call(&v_this, &crate::lit!("getValidity"), &[], false, false, "this.getValidity")?;
    v_r_2 = p_getValidity_getValidity(&[], &[v_storeKeys.clone(), v_called_1.clone()])?;
    return Ok(v_r_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// addNestKey (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:156#addNestKey
pub fn p_UIStore_addNestKey(bound: &[V], args: &[V]) -> R {
    let mut v_storeKeysNestedKey = arg(args, 0);
    let mut v_storeKeys = arg(args, 1);
    let mut v_t_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_maxI: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_storeKeys), &crate::lit!("list")))) {
        v_t_2 = length_of(&v_storeKeys);
    } else {
        v_port_1 = adapters::port("immutable.size", &[v_storeKeys.clone()], "")?;
        v_t_2 = v_port_1.clone();
    }
    v_maxI = arith("sub", &v_t_2, &n(1.0_f64))?;
    v_port_3 = adapters::port("immutable.List", &[arr(vec![v_storeKeysNestedKey.clone()])], "List")?;
    v_port_4 = adapters::port("immutable.reduce", &[v_storeKeys.clone(), proc_value(p_UIStore_addNestKey_lambda_188, vec![v_maxI.clone(), v_storeKeysNestedKey.clone()], ""), v_port_3.clone()], "")?;
    return Ok(v_port_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStore_addNestKey_lambda_188 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:161#UIStore_addNestKey_lambda_188
pub fn p_UIStore_addNestKey_lambda_188(bound: &[V], args: &[V]) -> R {
    let mut v_nk = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_sk = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_i = if bound.is_empty() { arg(args, 2) } else { arg(args, 2) };
    let mut v_maxI = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 0) };
    let mut v_storeKeysNestedKey = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&v_i, &v_maxI))) {
        v_port_1 = adapters::port("immutable.push", &[v_nk.clone(), v_sk.clone()], "nk.push")?;
        return Ok(v_port_1.clone());
    } else {
        v_port_2 = adapters::port("immutable.push", &[v_nk.clone(), v_sk.clone(), v_storeKeysNestedKey.clone()], "nk.push")?;
        return Ok(v_port_2.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// prependKey (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:119#prependKey
pub fn p_UIStore_prependKey(bound: &[V], args: &[V]) -> R {
    let mut v_storeKeys = arg(args, 0);
    let mut v_key = arg(args, 1);
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_storeKeys), &crate::lit!("list")))) {
        v_port_1 = adapters::port("js.items", &[v_storeKeys.clone()], "storeKeys")?;
        v_t_3 = concatenate(&[arr(vec![v_key.clone()]), v_port_1.clone()]);
    } else {
        v_port_2 = adapters::port("immutable.splice", &[v_storeKeys.clone(), n(0.0_f64), n(0.0_f64), v_key.clone()], "storeKeys.splice")?;
        v_t_3 = v_port_2.clone();
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// shouldDeleteOnEmpty (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:128#shouldDeleteOnEmpty
pub fn p_UIStore_shouldDeleteOnEmpty(bound: &[V], args: &[V]) -> R {
    let mut v_value = arg(args, 0);
    let mut v_force = arg(args, 1);
    let mut v_type = arg(args, 2);
    let mut v_valueTypeOf: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_r_1: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_r_14: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_t_21: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_t_25: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    v_valueTypeOf = type_of(&v_value);
    v_t_2 = not(&V::Bool(truthy(&v_force)));
    if truthy(&v_t_2) {
        v_r_1 = p_schemaTypeIs_schemaTypeIsNumeric(&[], &[v_type.clone()])?;
        v_t_2 = not(&V::Bool(truthy(&v_r_1)));
    }
    if truthy(&V::Bool(truthy(&v_t_2))) {
        return Ok(V::Bool(false));
    } else if truthy(&V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("undefined")))) {
        return Ok(V::Bool(true));
    } else {
        v_r_3 = p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("string")])?;
        v_t_5 = (if truthy(&V::Bool(truthy(&v_r_3))) { V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("string"))) } else { v_r_3.clone() });
        if truthy(&not(&V::Bool(truthy(&v_t_5)))) {
            v_r_4 = p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("number")])?;
            v_t_5 = (if truthy(&V::Bool(truthy(&v_r_4))) { { let t = V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("number"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("string"))) } } } else { v_r_4.clone() });
        }
        v_t_7 = v_t_5.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_7)))) {
            v_r_6 = p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("integer")])?;
            v_t_7 = (if truthy(&V::Bool(truthy(&v_r_6))) { { let t = V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("number"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("string"))) } } } else { v_r_6.clone() });
        }
        if truthy(&V::Bool(truthy(&v_t_7))) {
            return Ok({ let t = V::Bool(strict_eq(&v_value, &crate::lit!(""))); if truthy(&t) { t } else { { let t = V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("string"))); if truthy(&t) { V::Bool(strict_eq(&n(0.0_f64), &member(&trim(&v_value)?, &crate::lit!("length"))?)) } else { t } } } });
        } else {
            v_r_8 = p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("boolean")])?;
            if truthy(&{ let t = V::Bool(truthy(&v_r_8)); if truthy(&t) { V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("boolean"))) } else { t } }) {
                return Ok(not(&V::Bool(truthy(&v_value))));
            } else {
                v_r_9 = p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("array")])?;
                v_t_11 = v_r_9.clone();
                if truthy(&V::Bool(truthy(&v_t_11))) {
                    v_port_10 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
                    v_t_11 = (if truthy(&V::Bool(truthy(&v_port_10))) { v_port_10.clone() } else { V::Bool(strict_eq(&kind_of(&v_value), &crate::lit!("list"))) });
                }
                if truthy(&V::Bool(truthy(&v_t_11))) {
                    v_port_12 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
                    v_t_13 = (if truthy(&V::Bool(truthy(&v_port_12))) { V::Bool(strict_eq(&member(&v_value, &crate::lit!("size"))?, &n(0.0_f64))) } else { v_port_12.clone() });
                    return Ok((if truthy(&V::Bool(truthy(&v_t_13))) { v_t_13.clone() } else { { let t = V::Bool(strict_eq(&kind_of(&v_value), &crate::lit!("list"))); if truthy(&t) { V::Bool(strict_eq(&member(&v_value, &crate::lit!("length"))?, &n(0.0_f64))) } else { t } } }));
                } else {
                    v_r_14 = p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("object")])?;
                    v_t_18 = v_r_14.clone();
                    if truthy(&V::Bool(truthy(&v_t_18))) {
                        v_port_15 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
                        v_t_17 = v_port_15.clone();
                        if truthy(&not(&V::Bool(truthy(&v_t_17)))) {
                            v_port_16 = adapters::port("immutable.Record.isRecord", &[v_value.clone()], "Record.isRecord")?;
                            v_t_17 = v_port_16.clone();
                        }
                        v_t_18 = (if truthy(&V::Bool(truthy(&v_t_17))) { v_t_17.clone() } else { V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("object"))) });
                    }
                    if truthy(&V::Bool(truthy(&v_t_18))) {
                        v_port_19 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
                        v_t_21 = v_port_19.clone();
                        if truthy(&not(&V::Bool(truthy(&v_t_21)))) {
                            v_port_20 = adapters::port("immutable.Record.isRecord", &[v_value.clone()], "Record.isRecord")?;
                            v_t_21 = v_port_20.clone();
                        }
                        v_t_25 = v_t_21.clone();
                        if truthy(&V::Bool(truthy(&v_t_25))) {
                            v_port_22 = adapters::port("immutable.toSeq", &[v_value.clone()], "value.toSeq")?;
                            v_port_23 = adapters::port("immutable.keySeq", &[v_port_22.clone()], "")?;
                            v_port_24 = adapters::port("immutable.size", &[v_port_23.clone()], "")?;
                            v_t_25 = V::Bool(strict_eq(&v_port_24, &n(0.0_f64)));
                        }
                        return Ok((if truthy(&V::Bool(truthy(&v_t_25))) { v_t_25.clone() } else { { let t = V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("object"))); if truthy(&t) { V::Bool(strict_eq(&length_of(&keys_of(&v_value)?), &n(0.0_f64))) } else { t } } }));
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

/// useNext (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:43#useNext
pub fn p_NextPlugin_useNext(bound: &[V], args: &[V]) -> R {
    let mut v_WidgetRenderer = arg(args, 0);
    let mut v_widgetPlugins = arg(args, 1);
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("react.useMemo", &[proc_value(p_NextPlugin_useNext_lambda_7, vec![v_WidgetRenderer.clone(), v_widgetPlugins.clone()], ""), arr(vec![v_WidgetRenderer.clone(), v_widgetPlugins.clone()])], "React.useMemo")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NextPluginMemo (made once)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:116#NextPluginMemo (made once)
pub fn p_NextPlugin_NextPluginMemo_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("NextPlugin_NextPluginMemo_value"))?) {
        return Ok(property(&v_app, &crate::lit!("NextPlugin_NextPluginMemo_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_NextPlugin_NextPlugin, vec![], "NextPlugin"), p_NextPlugin_NextPlugin as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("NextPlugin_NextPluginMemo_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("NextPlugin_NextPluginMemo_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NextPlugin_useNext_lambda_7 (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:47#NextPlugin_useNext_lambda_7
pub fn p_NextPlugin_useNext_lambda_7(bound: &[V], args: &[V]) -> R {
    let mut v_WidgetRenderer = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_widgetPlugins = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_NextPlugin_makeNext(&[], &[v_WidgetRenderer.clone(), v_widgetPlugins.clone()])?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NextPlugin (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:111#NextPlugin
pub fn p_NextPlugin_NextPlugin(bound: &[V], args: &[V]) -> R {
    let mut v_props = arg(args, 0);
    let mut v_Next: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    v_Next = member(&v_props, &crate::lit!("Next"))?;
    v_port_1 = adapters::port("framework.element", &[member(&v_Next, &crate::lit!("Component"))?, merge_maps(&arr(vec![v_props.clone()]))?], "")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// makeNext (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:52#makeNext
pub fn p_NextPlugin_makeNext(bound: &[V], args: &[V]) -> R {
    let mut v_WidgetRenderer = arg(args, 0);
    let mut v_widgetPlugins = arg(args, 1);
    let mut v_scope_1: V = V::Undef;
    let mut v_First: V = V::Undef;
    let mut v_field_2: V = V::Undef;
    let mut v_WidgetRendererNext: V = V::Undef;
    let mut v_i_3: V = V::Undef;
    let mut v_widgetPlugin: V = V::Undef;
    let mut v_Next: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_NextNextComponent: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_name: V = V::Undef;
    let mut v_Component: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    v_scope_1 = obj(vec![]);
    v_First = V::Undef;
    v_field_2 = (if truthy(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_widgetPlugins, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_widgetPlugins) } }) { V::Undef } else { member(&v_widgetPlugins, &crate::lit!("length"))? })))) { arith("sub", &member(&v_widgetPlugins, &crate::lit!("length"))?, &n(1.0_f64))? } else { n(0.0_f64) });
    v_WidgetRendererNext = obj(vec![("index", v_field_2.clone()), ("name", crate::lit!("$WidgetRenderer")), ("Component", v_WidgetRenderer.clone()), ("plugin", V::Null)]);
    if truthy(&{ let t = V::Bool(truthy(&v_widgetPlugins)); if truthy(&t) { compare("gt", &member(&v_widgetPlugins, &crate::lit!("length"))?, &n(0.0_f64))? } else { t } }) {
        v_i_3 = arith("sub", &member(&v_widgetPlugins, &crate::lit!("length"))?, &n(1.0_f64))?;
        while truthy(&V::Bool(true)) {
            if truthy(&not(&compare("ge", &v_i_3, &n(0.0_f64))?)) {
            } else {
                v_widgetPlugin = member(&v_widgetPlugins, &v_i_3)?;
                v_Next = v_widgetPlugin.clone();
                v_t_5 = v_First.clone();
                if truthy(&not(&V::Bool(truthy(&v_t_5)))) {
                    v_t_4 = member(&v_WidgetRendererNext, &crate::lit!("Component"))?;
                    v_t_5 = merge_maps(&arr(vec![v_WidgetRendererNext.clone(), obj(vec![("Component", (if truthy(&V::Bool(truthy(&v_t_4))) { v_t_4.clone() } else { proc_value(p_NextPlugin_makeNext_lambda_118, vec![v_i_3.clone()], "") }))])]))?;
                }
                v_NextNextComponent = v_t_5.clone();
                v_r_6 = p_getDisplayName_getDisplayName(&[], &[v_Next.clone()])?;
                v_name = (if truthy(&V::Bool(truthy(&v_r_6))) { v_r_6.clone() } else { add(&crate::lit!("Plugin"), &string_of(&v_i_3)?)? });
                v_Component = proc_value(p_NextPlugin_makeNext_lambda_119, vec![v_Next.clone(), v_NextNextComponent.clone()], "Component");
                let _ = put(&v_Component, &crate::lit!("displayName"), add(&add(&crate::lit!("WidgetPlugin("), &string_of(&v_name)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
                v_First = obj(vec![("Component", v_Component.clone()), ("plugin", v_widgetPlugin.clone()), ("name", v_name.clone()), ("index", v_i_3.clone())]);
                v_i_3 = decrement(&to_numeric(&v_i_3)?)?;
                continue;
            }
            break;
        }
    }
    if truthy(&not(&V::Bool(truthy(&v_First)))) {
        v_t_7 = member(&v_WidgetRendererNext, &crate::lit!("Component"))?;
        v_First = merge_maps(&arr(vec![v_WidgetRendererNext.clone(), obj(vec![("Component", (if truthy(&V::Bool(truthy(&v_t_7))) { v_t_7.clone() } else { proc_value(p_NextPlugin_makeNext_lambda_120, vec![], "") }))])]))?;
    }
    return Ok(v_First.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NextPlugin_makeNext_lambda_118 (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:71#NextPlugin_makeNext_lambda_118
pub fn p_NextPlugin_makeNext_lambda_118(bound: &[V], args: &[V]) -> R {
    let mut v_i = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("js.new.Error", &[add(&add(&crate::lit!("WidgetPlugin overflow, no plugin at "), &string_of(&add(&v_i, &n(1.0_f64))?)?)?, &crate::lit!("."))?], "")?;
    return Err(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NextPlugin_makeNext_lambda_119 (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:76#NextPlugin_makeNext_lambda_119
pub fn p_NextPlugin_makeNext_lambda_119(bound: &[V], args: &[V]) -> R {
    let mut v_props = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_Next = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_NextNextComponent = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("framework.element", &[v_Next.clone(), merge_maps(&arr(vec![v_props.clone(), obj(vec![("Next", v_NextNextComponent.clone())])]))?], "")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NextPlugin_makeNext_lambda_120 (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:95#NextPlugin_makeNext_lambda_120
pub fn p_NextPlugin_makeNext_lambda_120(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("js.new.Error", &[crate::lit!("WidgetPlugin overflow, no plugins and no WidgetRenderer.")], "")?;
    return Err(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useMemoObject (packages/react/src/Utils/useMemoObject/useMemoObject.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useMemoObject/useMemoObject.ts:10#useMemoObject
pub fn p_useMemoObject_useMemoObject(bound: &[V], args: &[V]) -> R {
    let mut v_currentObject = arg(args, 0);
    let mut v_port_1: V = V::Undef;
    let mut v_obj: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("react.useRef", &[v_currentObject.clone()], "React.useRef")?;
    v_obj = v_port_1.clone();
    v_r_2 = p_isEqualObjectContents_isEqualObjectContents(&[], &[member(&v_obj, &crate::lit!("current"))?, v_currentObject.clone(), declared_value(proc_value(p_isEqual_isEqual, vec![], "isEqual"), p_isEqual_isEqual as ProcFn)])?;
    if truthy(&not(&V::Bool(truthy(&v_r_2)))) {
        let _ = put(&v_obj, &crate::lit!("current"), v_currentObject.clone()).map(|_| V::Null)?;
    }
    return Ok(member(&v_obj, &crate::lit!("current"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DefaultHandler (packages/react/src/DefaultHandler/DefaultHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DefaultHandler/DefaultHandler.tsx:10#DefaultHandler
pub fn p_DefaultHandler_DefaultHandler(bound: &[V], args: &[V]) -> R {
    let mut v_props = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_doNotDefault: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_readOnly: V = V::Undef;
    let mut v_Next: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_defaultVal: V = V::Undef;
    let mut v_check_6: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_check_9: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_internalValue: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_valRef: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_t_16: V = V::Undef;
    let mut v_opt_15: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_t_20: V = V::Undef;
    let mut v_opt_19: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_defaultHandled: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_nextValue: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    v_check_1 = destructure(&v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_2 = member(&v_props, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(&v_props, &crate::lit!("doNotDefault"))?;
    v_doNotDefault = v_part_3.clone();
    v_part_4 = member(&v_props, &crate::lit!("readOnly"))?;
    v_readOnly = v_part_4.clone();
    v_Next = member(&v_props, &crate::lit!("Next"))?;
    v_port_5 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("default")], "schema.get")?;
    v_defaultVal = v_port_5.clone();
    v_check_6 = destructure(&v_props, &crate::lit!("onChange"), &crate::lit!("props"))?;
    v_part_7 = member(&v_props, &crate::lit!("onChange"))?;
    v_onChange = v_part_7.clone();
    v_part_8 = member(&v_props, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_8.clone();
    v_check_9 = destructure(&v_props, &crate::lit!("value"), &crate::lit!("props"))?;
    v_part_10 = member(&v_props, &crate::lit!("value"))?;
    v_value = v_part_10.clone();
    v_part_11 = member(&v_props, &crate::lit!("internalValue"))?;
    v_internalValue = v_part_11.clone();
    v_port_12 = adapters::port("react.useRef", &[v_value.clone()], "React.useRef")?;
    v_valRef = v_port_12.clone();
    let _ = put(&v_valRef, &crate::lit!("current"), v_value.clone()).map(|_| V::Null)?;
    v_port_13 = adapters::port("immutable.Map.isMap", &[v_internalValue.clone()], "Map.isMap")?;
    v_t_16 = v_port_13.clone();
    if truthy(&V::Bool(truthy(&v_t_16))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_internalValue, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_internalValue) } }) {
            v_opt_15 = V::Undef;
        } else {
            v_port_14 = adapters::port("immutable.get", &[v_internalValue.clone(), crate::lit!("defaultHandled")], "internalValue?.get")?;
            v_opt_15 = v_port_14.clone();
        }
        v_t_16 = v_opt_15.clone();
    }
    v_t_17 = (if truthy(&V::Bool(truthy(&v_t_16))) { v_t_16.clone() } else { v_doNotDefault.clone() });
    v_t_20 = (if truthy(&V::Bool(truthy(&v_t_17))) { v_t_17.clone() } else { v_readOnly.clone() });
    if truthy(&not(&V::Bool(truthy(&v_t_20)))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_19 = V::Undef;
        } else {
            v_port_18 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema?.get")?;
            v_opt_19 = v_port_18.clone();
        }
        v_t_20 = v_opt_19.clone();
    }
    v_defaultHandled = V::Bool(truthy(&v_t_20));
    v_port_21 = adapters::port("react.useEffect", &[proc_value(p_DefaultHandler_DefaultHandler_lambda_15, vec![v_defaultHandled.clone(), v_defaultVal.clone(), v_valRef.clone(), v_onChange.clone(), v_storeKeys.clone()], ""), arr(vec![v_onChange.clone(), v_storeKeys.clone(), v_defaultHandled.clone(), v_defaultVal.clone(), v_valRef.clone()])], "React.useEffect")?;
    v_nextValue = v_value.clone();
    if truthy(&{ let t = is_undefined(&v_value); if truthy(&t) { not(&V::Bool(truthy(&v_defaultHandled))) } else { t } }) {
        v_nextValue = v_defaultVal.clone();
    }
    if truthy(&not(&V::Bool(truthy(&v_Next)))) {
        return Ok(V::Null);
    } else {
        v_port_22 = adapters::port("framework.element", &[member(&v_Next, &crate::lit!("Component"))?, merge_maps(&arr(vec![v_props.clone(), obj(vec![("value", v_nextValue.clone())])]))?], "")?;
        return Ok(v_port_22.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DefaultHandler_DefaultHandler_lambda_15 (packages/react/src/DefaultHandler/DefaultHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DefaultHandler/DefaultHandler.tsx:22#DefaultHandler_DefaultHandler_lambda_15
pub fn p_DefaultHandler_DefaultHandler_lambda_15(bound: &[V], args: &[V]) -> R {
    let mut v_defaultHandled = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_defaultVal = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_valRef = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_onChange = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_called_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    if truthy(&V::Bool(truthy(&v_defaultHandled))) {
        return Ok(V::Undef);
    } else if truthy(&is_undefined(&v_defaultVal)) {
        return Ok(V::Undef);
    } else {
        if truthy(&is_undefined(&member(&v_valRef, &crate::lit!("current"))?)) {
            v_called_1 = call_text(&v_onChange, &[obj(vec![("type", crate::lit!("update")), ("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value"), crate::lit!("internal")])), ("updater", proc_value(p_DefaultHandler_DefaultHandler_lambda_15_lambda_58, vec![v_defaultVal.clone()], "updater"))])], "onChange")?;
        } else {
            v_called_2 = call_text(&v_onChange, &[obj(vec![("type", crate::lit!("update")), ("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("internal")])), ("updater", proc_value(p_DefaultHandler_DefaultHandler_lambda_15_lambda_59, vec![], "updater"))])], "onChange")?;
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DefaultHandler_DefaultHandler_lambda_15_lambda_58 (packages/react/src/DefaultHandler/DefaultHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DefaultHandler/DefaultHandler.tsx:31#DefaultHandler_DefaultHandler_lambda_15_lambda_58
pub fn p_DefaultHandler_DefaultHandler_lambda_15_lambda_58(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_defaultVal = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_internal: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("internal"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("internal"))?;
    if truthy(&is_undefined(&v_part_2)) {
        v_port_3 = adapters::port("immutable.Map", &[], "Map")?;
        v_part_2 = v_port_3.clone();
    }
    v_internal = v_part_2.clone();
    v_port_4 = adapters::port("immutable.set", &[v_internal.clone(), crate::lit!("defaultHandled"), V::Bool(true)], "internal.set")?;
    return Ok(obj(vec![("value", v_defaultVal.clone()), ("internal", v_port_4.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DefaultHandler_DefaultHandler_lambda_15_lambda_59 (packages/react/src/DefaultHandler/DefaultHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DefaultHandler/DefaultHandler.tsx:41#DefaultHandler_DefaultHandler_lambda_15_lambda_59
pub fn p_DefaultHandler_DefaultHandler_lambda_15_lambda_59(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_internal: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("internal"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("internal"))?;
    if truthy(&is_undefined(&v_part_2)) {
        v_port_3 = adapters::port("immutable.Map", &[], "Map")?;
        v_part_2 = v_port_3.clone();
    }
    v_internal = v_part_2.clone();
    v_port_4 = adapters::port("immutable.set", &[v_internal.clone(), crate::lit!("defaultHandled"), V::Bool(true)], "internal.set")?;
    return Ok(obj(vec![("internal", v_port_4.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaPluginsAdapterBuilder (packages/react/src/SchemaPluginsAdapter/SchemaPluginsAdapter.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaPluginsAdapter/SchemaPluginsAdapter.tsx:8#schemaPluginsAdapterBuilder
pub fn p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder(bound: &[V], args: &[V]) -> R {
    let mut v_schemaPlugins = arg(args, 0);
    return Ok(proc_value(p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_16, vec![v_schemaPlugins.clone()], "SchemaPluginsAdapter"));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_16 (packages/react/src/SchemaPluginsAdapter/SchemaPluginsAdapter.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaPluginsAdapter/SchemaPluginsAdapter.tsx:9#SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_16
pub fn p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_16(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schemaPlugins = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_Next: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_check_5: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_resource: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_changedProps: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("Next"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("Next"))?;
    v_Next = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[v_arg_0.clone(), arr(vec![crate::lit!("Next")])], "")?;
    v_props = v_port_3.clone();
    v_r_4 = p_SchemaResourceProvider_useSchemaResource(&[], &[])?;
    v_check_5 = destructure(&v_r_4, &crate::lit!("resource"), &V::Null)?;
    v_part_6 = member(&v_r_4, &crate::lit!("resource"))?;
    v_resource = v_part_6.clone();
    v_r_7 = p_useMemoWithObject_useMemoWithObject(&[], &[proc_value(p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_16_lambda_60, vec![v_schemaPlugins.clone(), v_resource.clone(), v_props.clone()], ""), merge_maps(&arr(vec![obj(vec![("resource", v_resource.clone())]), v_props.clone()]))?])?;
    v_changedProps = v_r_7.clone();
    v_port_8 = adapters::port("framework.element", &[member(&v_Next, &crate::lit!("Component"))?, merge_maps(&arr(vec![v_changedProps.clone()]))?], "")?;
    return Ok(v_port_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_16_lambda_60 (packages/react/src/SchemaPluginsAdapter/SchemaPluginsAdapter.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaPluginsAdapter/SchemaPluginsAdapter.tsx:14#SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_16_lambda_60
pub fn p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_16_lambda_60(bound: &[V], args: &[V]) -> R {
    let mut v_schemaPlugins = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_resource = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_props = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_r_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    if truthy(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_schemaPlugins, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schemaPlugins) } }) { V::Undef } else { member(&v_schemaPlugins, &crate::lit!("length"))? })))) {
        v_r_1 = p_SchemaPluginStack_SchemaPluginStack(&[], &[merge_maps(&arr(vec![obj(vec![("resource", v_resource.clone())]), v_props.clone()]))?, v_schemaPlugins.clone()])?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_1), &crate::lit!("error")))) {
            return Ok(v_r_1.clone());
        } else {
            v_t_2 = v_r_1.clone();
        }
    } else {
        v_t_2 = v_props.clone();
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidityReporter (packages/react/src/ValidityReporter/ValidityReporter.tsx)
/// @origin @ui-schema/react@0.0.0/ValidityReporter/ValidityReporter.tsx:5#ValidityReporter
pub fn p_ValidityReporter_ValidityReporter(bound: &[V], args: &[V]) -> R {
    let mut v_props = arg(args, 0);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_done_3: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_customError: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_setCustomError: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_check_9: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_Next: V = V::Undef;
    let mut v_r_16: V = V::Undef;
    let mut v_errorsRef: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_realValid: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    v_port_1 = or_not_iterable(adapters::port("react.useState", &[V::Bool(false)], "React.useState"))?;
    v_port_2 = adapters::port("js.iterator", &[v_port_1.clone()], "")?;
    v_done_3 = V::Bool(false);
    v_part_4 = V::Undef;
    if truthy(&not(&v_done_3)) {
        v_port_5 = adapters::port("js.next", &[v_port_2.clone()], "")?;
        if truthy(&member(&v_port_5, &crate::lit!("done"))?) {
            v_done_3 = V::Bool(true);
        } else {
            v_part_4 = member(&v_port_5, &crate::lit!("value"))?;
        }
    }
    v_customError = v_part_4.clone();
    v_part_6 = V::Undef;
    if truthy(&not(&v_done_3)) {
        v_port_7 = adapters::port("js.next", &[v_port_2.clone()], "")?;
        if truthy(&member(&v_port_7, &crate::lit!("done"))?) {
            v_done_3 = V::Bool(true);
        } else {
            v_part_6 = member(&v_port_7, &crate::lit!("value"))?;
        }
    }
    v_setCustomError = v_part_6.clone();
    if truthy(&not(&v_done_3)) {
        v_port_8 = adapters::port("js.iteratorClose", &[v_port_2.clone()], "")?;
    }
    v_check_9 = destructure(&v_props, &crate::lit!("onChange"), &crate::lit!("props"))?;
    v_part_10 = member(&v_props, &crate::lit!("onChange"))?;
    v_onChange = v_part_10.clone();
    v_part_11 = member(&v_props, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_11.clone();
    v_part_12 = member(&v_props, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_12.clone();
    v_part_13 = member(&v_props, &crate::lit!("valid"))?;
    v_valid = v_part_13.clone();
    v_part_14 = member(&v_props, &crate::lit!("errors"))?;
    v_errors = v_part_14.clone();
    v_part_15 = member(&v_props, &crate::lit!("Next"))?;
    v_Next = v_part_15.clone();
    v_r_16 = p_useImmutable_useImmutable(&[], &[v_errors.clone()])?;
    v_errorsRef = v_r_16.clone();
    v_t_17 = not(&V::Bool(truthy(&v_customError)));
    v_realValid = (if truthy(&v_t_17) { v_valid.clone() } else { v_t_17.clone() });
    v_port_18 = adapters::port("react.useEffect", &[proc_value(p_ValidityReporter_ValidityReporter_lambda_20, vec![v_onChange.clone(), v_storeKeys.clone(), v_realValid.clone(), v_errorsRef.clone()], ""), arr(vec![v_realValid.clone(), v_errorsRef.clone(), v_onChange.clone(), v_storeKeys.clone()])], "React.useEffect")?;
    v_port_19 = adapters::port("react.useEffect", &[proc_value(p_ValidityReporter_ValidityReporter_lambda_21, vec![v_onChange.clone(), v_storeKeys.clone()], ""), arr(vec![v_onChange.clone(), v_storeKeys.clone()])], "React.useEffect")?;
    v_port_20 = adapters::port("framework.element", &[member(&v_Next, &crate::lit!("Component"))?, merge_maps(&arr(vec![v_props.clone(), obj(vec![("valid", v_valid.clone()), ("showValidity", v_showValidity.clone()), ("setCustomError", v_setCustomError.clone())])]))?], "")?;
    return Ok(v_port_20.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidityReporter_ValidityReporter_lambda_20 (packages/react/src/ValidityReporter/ValidityReporter.tsx)
/// @origin @ui-schema/react@0.0.0/ValidityReporter/ValidityReporter.tsx:13#ValidityReporter_ValidityReporter_lambda_20
pub fn p_ValidityReporter_ValidityReporter_lambda_20(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_realValid = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_errorsRef = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("type", crate::lit!("set")), ("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("valid")])), ("data", obj(vec![("valid", obj(vec![("valid", v_realValid.clone()), ("errors", v_errorsRef.clone())]))]))])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidityReporter_ValidityReporter_lambda_21 (packages/react/src/ValidityReporter/ValidityReporter.tsx)
/// @origin @ui-schema/react@0.0.0/ValidityReporter/ValidityReporter.tsx:30#ValidityReporter_ValidityReporter_lambda_21
pub fn p_ValidityReporter_ValidityReporter_lambda_21(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    return Ok(proc_value(p_ValidityReporter_ValidityReporter_lambda_21_lambda_61, vec![v_onChange.clone(), v_storeKeys.clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidityReporter_ValidityReporter_lambda_21_lambda_61 (packages/react/src/ValidityReporter/ValidityReporter.tsx)
/// @origin @ui-schema/react@0.0.0/ValidityReporter/ValidityReporter.tsx:33#ValidityReporter_ValidityReporter_lambda_21_lambda_61
pub fn p_ValidityReporter_ValidityReporter_lambda_21_lambda_61(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("type", crate::lit!("set")), ("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("valid")])), ("data", obj(vec![("valid", V::Undef)]))])], "onChange")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStoreActionsProvider (packages/react/src/UIStoreActions/UIStoreActionsProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStoreActions/UIStoreActionsProvider.tsx:13#UIStoreActionsProvider
pub fn p_UIStoreActionsProvider_UIStoreActionsProvider(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_ctx: V = V::Undef;
    let mut v_value_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("children"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_2.clone();
    v_part_3 = member(&v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_3.clone();
    v_port_4 = adapters::port("react.useMemo", &[proc_value(p_UIStoreActionsProvider_UIStoreActionsProvider_lambda_47, vec![v_onChange.clone()], ""), arr(vec![v_onChange.clone()])], "React.useMemo")?;
    v_ctx = v_port_4.clone();
    v_value_5 = p_UIStoreActionsProvider_UIStoreActionsContextObj_value(&[], &[])?;
    v_port_6 = adapters::port("framework.element", &[member(&v_value_5, &crate::lit!("Provider"))?, obj(vec![("value", v_ctx.clone())]), v_children.clone()], "")?;
    return Ok(v_port_6.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useUIStoreActions (packages/react/src/UIStoreActions/UIStoreActionsProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStoreActions/UIStoreActionsProvider.tsx:26#useUIStoreActions
pub fn p_UIStoreActionsProvider_useUIStoreActions(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_value_1 = p_UIStoreActionsProvider_UIStoreActionsContextObj_value(&[], &[])?;
    v_port_2 = adapters::port("react.useContext", &[v_value_1.clone()], "React.useContext")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStoreActionsProvider_UIStoreActionsProvider_lambda_47 (packages/react/src/UIStoreActions/UIStoreActionsProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStoreActions/UIStoreActionsProvider.tsx:19#UIStoreActionsProvider_UIStoreActionsProvider_lambda_47
pub fn p_UIStoreActionsProvider_UIStoreActionsProvider_lambda_47(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok(obj(vec![("onChange", v_onChange.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStoreActionsContextObj (made once)
/// @origin @ui-schema/react@0.0.0/UIStoreActions/UIStoreActionsProvider.tsx:11#UIStoreActionsContextObj (made once)
pub fn p_UIStoreActionsProvider_UIStoreActionsContextObj_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIStoreActionsProvider_UIStoreActionsContextObj_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIStoreActionsProvider_UIStoreActionsContextObj_value"))?);
    } else {
        v_port_1 = adapters::port("react.createContext", &[obj(vec![])], "React.createContext")?;
        let _ = put(&v_app, &crate::lit!("UIStoreActionsProvider_UIStoreActionsContextObj_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIStoreActionsProvider_UIStoreActionsContextObj_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useImmutable (packages/react/src/Utils/useImmutable/useImmutable.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useImmutable/useImmutable.ts:9#useImmutable
pub fn p_useImmutable_useImmutable(bound: &[V], args: &[V]) -> R {
    let mut v_value = arg(args, 0);
    let mut v_port_1: V = V::Undef;
    let mut v_currentState: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("react.useRef", &[v_value.clone()], "React.useRef")?;
    v_currentState = v_port_1.clone();
    v_r_2 = p_isEqual_isEqual(&[], &[member(&v_currentState, &crate::lit!("current"))?, v_value.clone()])?;
    if truthy(&not(&V::Bool(truthy(&v_r_2)))) {
        let _ = put(&v_currentState, &crate::lit!("current"), v_value.clone()).map(|_| V::Null)?;
    }
    return Ok(member(&v_currentState, &crate::lit!("current"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetEngineErrorBoundary.getDerivedStateFromError (packages/react/src/WidgetEngine/WidgetEngineErrorBoundary.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/WidgetEngineErrorBoundary.tsx:16#WidgetEngineErrorBoundary.getDerivedStateFromError
pub fn p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_static_getDerivedStateFromError(bound: &[V], args: &[V]) -> R {
    let mut v_error_ = arg(args, 0);
    return Ok(obj(vec![("error", v_error_.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetEngineErrorBoundary.componentDidCatch (packages/react/src/WidgetEngine/WidgetEngineErrorBoundary.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/WidgetEngineErrorBoundary.tsx:20#WidgetEngineErrorBoundary.componentDidCatch
pub fn p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_componentDidCatch(bound: &[V], args: &[V]) -> R {
    let mut v_this = arg(args, 0);
    let mut v_error_ = arg(args, 1);
    let mut v_info = arg(args, 2);
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("js.console.error", &[v_error_.clone(), v_info.clone()], "console.error")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetEngineErrorBoundary.render (packages/react/src/WidgetEngine/WidgetEngineErrorBoundary.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/WidgetEngineErrorBoundary.tsx:24#WidgetEngineErrorBoundary.render
pub fn p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_render(bound: &[V], args: &[V]) -> R {
    let mut v_this = arg(args, 0);
    let mut v_FallbackComponent: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    if truthy(&V::Bool(truthy(&member(&member(&v_this, &crate::lit!("state"))?, &crate::lit!("error"))?))) {
        v_FallbackComponent = member(&member(&v_this, &crate::lit!("props"))?, &crate::lit!("FallbackComponent"))?;
        v_port_1 = adapters::port("framework.element", &[v_FallbackComponent.clone(), obj(vec![("error", member(&member(&v_this, &crate::lit!("state"))?, &crate::lit!("error"))?), ("type", member(&member(&v_this, &crate::lit!("props"))?, &crate::lit!("type"))?), ("widget", member(&member(&v_this, &crate::lit!("props"))?, &crate::lit!("widget"))?), ("storeKeys", member(&member(&v_this, &crate::lit!("props"))?, &crate::lit!("storeKeys"))?)])], "")?;
        return Ok(v_port_1.clone());
    } else {
        return Ok(member(&member(&v_this, &crate::lit!("props"))?, &crate::lit!("children"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetEngineErrorBoundary (a new one)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/WidgetEngineErrorBoundary.tsx:6#WidgetEngineErrorBoundary (a new one)
pub fn p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_init(bound: &[V], args: &[V]) -> R {
    let mut v_this = arg(args, 0);
    let _ = put(&v_this, &crate::lit!("state"), obj(vec![("error", V::Null)])).map(|_| V::Null)?;
    return Ok(v_this.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater (made once)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:313#storeUpdater (made once)
pub fn p_storeUpdater_storeUpdater_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("storeUpdater_storeUpdater_value"))?) {
        return Ok(property(&v_app, &crate::lit!("storeUpdater_storeUpdater_value"))?);
    } else {
        v_value_1 = p_storeUpdater_storeActionHandlersMap_value(&[], &[])?;
        v_r_2 = p_storeUpdater_createActionsReducer(&[], &[v_value_1.clone()])?;
        let _ = put(&v_app, &crate::lit!("storeUpdater_storeUpdater_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("storeUpdater_storeUpdater_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createActionsReducer (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:275#createActionsReducer
pub fn p_storeUpdater_createActionsReducer(bound: &[V], args: &[V]) -> R {
    let mut v_handlersMap = arg(args, 0);
    return Ok(proc_value(p_storeUpdater_createActionsReducer_lambda_111, vec![v_handlersMap.clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeActionHandlersMap (made once)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:78#storeActionHandlersMap (made once)
pub fn p_storeUpdater_storeActionHandlersMap_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("storeUpdater_storeActionHandlersMap_value"))?) {
        return Ok(property(&v_app, &crate::lit!("storeUpdater_storeActionHandlersMap_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("storeUpdater_storeActionHandlersMap_value"), obj(vec![("list-item-add", proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_112, vec![], "list-item-add")), ("list-item-delete", proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_113, vec![], "list-item-delete")), ("list-item-move", proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_114, vec![], "list-item-move")), ("set", proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_115, vec![], "set")), ("update", proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_116, vec![], "update")), ("delete", proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_117, vec![], "delete"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("storeUpdater_storeActionHandlersMap_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_createActionsReducer_lambda_111 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:276#storeUpdater_createActionsReducer_lambda_111
pub fn p_storeUpdater_createActionsReducer_lambda_111(bound: &[V], args: &[V]) -> R {
    let mut v_actions = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_handlersMap = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_scope_1: V = V::Undef;
    v_scope_1 = obj(vec![]);
    let _ = put(&v_scope_1, &crate::lit!("actionsList"), V::Undef).map(|_| V::Null)?;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_actions), &crate::lit!("list")))) {
        let _ = put(&v_scope_1, &crate::lit!("actionsList"), v_actions.clone()).map(|_| V::Null)?;
    } else {
        let _ = put(&v_scope_1, &crate::lit!("actionsList"), arr(vec![v_actions.clone()])).map(|_| V::Null)?;
    }
    return Ok(proc_value(p_storeUpdater_createActionsReducer_lambda_111_lambda_147, vec![v_handlersMap.clone(), v_scope_1.clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_112 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:80#storeUpdater_storeActionHandlersMap_value_lambda_112
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_112(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let mut v_action = arg(args, 1);
    let mut v_r_1: V = V::Undef;
    let mut v_data: V = V::Undef;
    let mut v_was_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_opt_6: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_items: V = V::Undef;
    let mut v_opt_8: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_opt_10: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_itemDefault: V = V::Undef;
    let mut v_was_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_t_26: V = V::Undef;
    let mut v_r_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_t_25: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_r_16: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_t_24: V = V::Undef;
    let mut v_r_19: V = V::Undef;
    let mut v_t_23: V = V::Undef;
    let mut v_r_20: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_r_21: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_r_28: V = V::Undef;
    let mut v_r_29: V = V::Undef;
    v_r_1 = p_storeUpdater_getScopedData(&[], &[v_store.clone(), arr(vec![crate::lit!("value")]), member(&v_action, &crate::lit!("storeKeys"))?])?;
    v_data = v_r_1.clone();
    if truthy(&has_property(&v_action, &crate::lit!("itemValue"))?) {
        v_was_2 = member(&v_data, &crate::lit!("value"))?;
        if truthy(&not(&V::Bool(truthy(&v_was_2)))) {
            v_port_3 = adapters::port("immutable.List", &[], "List")?;
            v_was_2 = v_port_3.clone();
            let _ = put(&v_data, &crate::lit!("value"), v_was_2.clone()).map(|_| V::Null)?;
        }
        v_port_4 = adapters::port("immutable.push", &[member(&v_data, &crate::lit!("value"))?, member(&v_action, &crate::lit!("itemValue"))?], "data.value.push")?;
        let _ = put(&v_data, &crate::lit!("value"), v_port_4.clone()).map(|_| V::Null)?;
    } else {
        v_schema = member(&v_action, &crate::lit!("schema"))?;
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_6 = V::Undef;
        } else {
            v_port_5 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema?.get")?;
            v_opt_6 = v_port_5.clone();
        }
        v_items = v_opt_6.clone();
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_8 = V::Undef;
        } else {
            v_port_7 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("type")])], "schema?.getIn")?;
            v_opt_8 = v_port_7.clone();
        }
        v_type = v_opt_8.clone();
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
            v_opt_10 = V::Undef;
        } else {
            v_port_9 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("default")])], "schema?.getIn")?;
            v_opt_10 = v_port_9.clone();
        }
        v_itemDefault = v_opt_10.clone();
        v_was_11 = member(&v_data, &crate::lit!("value"))?;
        if truthy(&not(&V::Bool(truthy(&v_was_11)))) {
            v_port_12 = adapters::port("immutable.List", &[], "List")?;
            v_was_11 = v_port_12.clone();
            let _ = put(&v_data, &crate::lit!("value"), v_was_11.clone()).map(|_| V::Null)?;
        }
        if truthy(&not(&is_undefined(&v_itemDefault))) {
            v_t_26 = v_itemDefault.clone();
        } else {
            v_r_13 = p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("object")])?;
            if truthy(&V::Bool(truthy(&v_r_13))) {
                v_port_14 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
                v_t_25 = v_port_14.clone();
            } else {
                v_port_15 = adapters::port("immutable.List.isList", &[v_items.clone()], "List.isList")?;
                v_t_17 = v_port_15.clone();
                if truthy(&not(&V::Bool(truthy(&v_t_17)))) {
                    v_r_16 = p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("array")])?;
                    v_t_17 = v_r_16.clone();
                }
                if truthy(&V::Bool(truthy(&v_t_17))) {
                    v_port_18 = adapters::port("immutable.List", &[], "List")?;
                    v_t_24 = v_port_18.clone();
                } else {
                    v_r_19 = p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("string")])?;
                    if truthy(&V::Bool(truthy(&v_r_19))) {
                        v_t_23 = crate::lit!("");
                    } else {
                        v_r_20 = p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("number")])?;
                        if truthy(&V::Bool(truthy(&v_r_20))) {
                            v_t_22 = crate::lit!("");
                        } else {
                            v_r_21 = p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("boolean")])?;
                            v_t_22 = (if truthy(&V::Bool(truthy(&v_r_21))) { V::Bool(false) } else { V::Null });
                        }
                        v_t_23 = v_t_22.clone();
                    }
                    v_t_24 = v_t_23.clone();
                }
                v_t_25 = v_t_24.clone();
            }
            v_t_26 = v_t_25.clone();
        }
        v_port_27 = adapters::port("immutable.push", &[member(&v_data, &crate::lit!("value"))?, v_t_26.clone()], "data.value.push")?;
        let _ = put(&v_data, &crate::lit!("value"), v_port_27.clone()).map(|_| V::Null)?;
    }
    v_r_28 = p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member(&v_action, &crate::lit!("storeKeys"))?, member(&v_data, &crate::lit!("value"))?, crate::lit!("set")])?;
    v_store = v_r_28.clone();
    v_r_29 = p_scopeUpdaterInternals_scopeUpdaterInternals2(&[], &[v_store.clone(), member(&v_action, &crate::lit!("storeKeys"))?, crate::lit!("set"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_112_lambda_148, vec![v_data.clone()], "")])?;
    v_store = v_r_29.clone();
    return Ok(v_store.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_113 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:132#storeUpdater_storeActionHandlersMap_value_lambda_113
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_113(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let mut v_action = arg(args, 1);
    let mut v_r_1: V = V::Undef;
    let mut v_data: V = V::Undef;
    let mut v_was_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    v_r_1 = p_storeUpdater_getScopedData(&[], &[v_store.clone(), arr(vec![crate::lit!("value")]), member(&v_action, &crate::lit!("storeKeys"))?])?;
    v_data = v_r_1.clone();
    v_was_2 = member(&v_data, &crate::lit!("value"))?;
    if truthy(&not(&V::Bool(truthy(&v_was_2)))) {
        v_port_3 = adapters::port("immutable.List", &[], "List")?;
        v_was_2 = v_port_3.clone();
        let _ = put(&v_data, &crate::lit!("value"), v_was_2.clone()).map(|_| V::Null)?;
    }
    v_port_4 = adapters::port("immutable.splice", &[member(&v_data, &crate::lit!("value"))?, member(&v_action, &crate::lit!("index"))?, n(1.0_f64)], "data.value.splice")?;
    let _ = put(&v_data, &crate::lit!("value"), v_port_4.clone()).map(|_| V::Null)?;
    v_r_5 = p_scopeUpdaterInternals_scopeUpdaterInternals2(&[], &[v_store.clone(), member(&v_action, &crate::lit!("storeKeys"))?, crate::lit!("delete"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_113_lambda_149, vec![v_action.clone()], "")])?;
    v_store = v_r_5.clone();
    v_r_6 = p_storeUpdater_shouldDelete(&[], &[member(&v_data, &crate::lit!("value"))?, v_action.clone()])?;
    if truthy(&V::Bool(truthy(&v_r_6))) {
        v_r_7 = p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member(&v_action, &crate::lit!("storeKeys"))?, member(&v_data, &crate::lit!("value"))?, crate::lit!("delete")])?;
        v_store = v_r_7.clone();
        return Ok(v_store.clone());
    } else {
        v_r_8 = p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member(&v_action, &crate::lit!("storeKeys"))?, member(&v_data, &crate::lit!("value"))?, crate::lit!("set")])?;
        v_store = v_r_8.clone();
        return Ok(v_store.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_114 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:154#storeUpdater_storeActionHandlersMap_value_lambda_114
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_114(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let mut v_action = arg(args, 1);
    let mut v_r_1: V = V::Undef;
    let mut v_data: V = V::Undef;
    let mut v_was_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    v_r_1 = p_storeUpdater_getScopedData(&[], &[v_store.clone(), arr(vec![crate::lit!("value")]), member(&v_action, &crate::lit!("storeKeys"))?])?;
    v_data = v_r_1.clone();
    v_was_2 = member(&v_data, &crate::lit!("value"))?;
    if truthy(&not(&V::Bool(truthy(&v_was_2)))) {
        v_port_3 = adapters::port("immutable.List", &[], "List")?;
        v_was_2 = v_port_3.clone();
        let _ = put(&v_data, &crate::lit!("value"), v_was_2.clone()).map(|_| V::Null)?;
    }
    v_r_4 = p_moveItem_moveItem(&[], &[member(&v_data, &crate::lit!("value"))?, member(&v_action, &crate::lit!("fromIndex"))?, member(&v_action, &crate::lit!("toIndex"))?])?;
    let _ = put(&v_data, &crate::lit!("value"), v_r_4.clone()).map(|_| V::Null)?;
    v_r_5 = p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member(&v_action, &crate::lit!("storeKeys"))?, member(&v_data, &crate::lit!("value"))?, crate::lit!("set")])?;
    v_store = v_r_5.clone();
    v_r_6 = p_scopeUpdaterInternals_scopeUpdaterInternals2(&[], &[v_store.clone(), member(&v_action, &crate::lit!("storeKeys"))?, crate::lit!("set"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_114_lambda_150, vec![v_action.clone()], "")])?;
    v_store = v_r_6.clone();
    return Ok(v_store.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_115 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:186#storeUpdater_storeActionHandlersMap_value_lambda_115
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_115(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let mut v_action = arg(args, 1);
    let mut v_opt_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_opt_7: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&member(&v_action, &crate::lit!("scopes"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_action, &crate::lit!("scopes"))?) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_port_1 = adapters::port("immutable.includes", &[member(&v_action, &crate::lit!("scopes"))?, crate::lit!("value")], "action.scopes?.includes")?;
        v_opt_2 = v_port_1.clone();
    }
    v_t_4 = v_opt_2.clone();
    if truthy(&V::Bool(truthy(&v_t_4))) {
        v_r_3 = p_storeUpdater_shouldDelete(&[], &[member(&member(&v_action, &crate::lit!("data"))?, &crate::lit!("value"))?, v_action.clone()])?;
        v_t_4 = v_r_3.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_4))) {
        v_r_5 = p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member(&v_action, &crate::lit!("storeKeys"))?, V::Undef, crate::lit!("delete")])?;
        v_store = v_r_5.clone();
        if truthy(&{ let t = V::Bool(strict_eq(&member(&v_action, &crate::lit!("scopes"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_action, &crate::lit!("scopes"))?) } }) {
            v_opt_7 = V::Undef;
        } else {
            v_port_6 = adapters::port("immutable.filter", &[member(&v_action, &crate::lit!("scopes"))?, proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_115_lambda_151, vec![], "")], "action.scopes?.filter")?;
            v_opt_7 = v_port_6.clone();
        }
        v_r_8 = p_storeUpdater_updateScopedData(&[], &[v_store.clone(), v_opt_7.clone(), member(&v_action, &crate::lit!("storeKeys"))?, member(&v_action, &crate::lit!("data"))?, crate::lit!("set")])?;
        return Ok(v_r_8.clone());
    } else {
        v_r_9 = p_storeUpdater_updateScopedData(&[], &[v_store.clone(), member(&v_action, &crate::lit!("scopes"))?, member(&v_action, &crate::lit!("storeKeys"))?, member(&v_action, &crate::lit!("data"))?, crate::lit!("set")])?;
        return Ok(v_r_9.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_116 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:210#storeUpdater_storeActionHandlersMap_value_lambda_116
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_116(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let mut v_action = arg(args, 1);
    let mut v_r_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_data: V = V::Undef;
    let mut v_opt_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_opt_9: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_r_10: V = V::Undef;
    let mut v_r_11: V = V::Undef;
    v_r_2 = p_storeUpdater_getScopedData(&[], &[v_store.clone(), member(&v_action, &crate::lit!("scopes"))?, member(&v_action, &crate::lit!("storeKeys"))?])?;
    v_called_1 = method_call(&v_action, &crate::lit!("updater"), &[v_r_2.clone()], false, false, "action.updater")?;
    v_data = v_called_1.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&member(&v_action, &crate::lit!("scopes"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_action, &crate::lit!("scopes"))?) } }) {
        v_opt_4 = V::Undef;
    } else {
        v_port_3 = adapters::port("immutable.includes", &[member(&v_action, &crate::lit!("scopes"))?, crate::lit!("value")], "action.scopes?.includes")?;
        v_opt_4 = v_port_3.clone();
    }
    v_t_6 = v_opt_4.clone();
    if truthy(&V::Bool(truthy(&v_t_6))) {
        v_r_5 = p_storeUpdater_shouldDelete(&[], &[member(&v_data, &crate::lit!("value"))?, v_action.clone()])?;
        v_t_6 = v_r_5.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_6))) {
        v_r_7 = p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member(&v_action, &crate::lit!("storeKeys"))?, V::Undef, crate::lit!("delete")])?;
        v_store = v_r_7.clone();
        if truthy(&{ let t = V::Bool(strict_eq(&member(&v_action, &crate::lit!("scopes"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_action, &crate::lit!("scopes"))?) } }) {
            v_opt_9 = V::Undef;
        } else {
            v_port_8 = adapters::port("immutable.filter", &[member(&v_action, &crate::lit!("scopes"))?, proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_116_lambda_152, vec![], "")], "action.scopes?.filter")?;
            v_opt_9 = v_port_8.clone();
        }
        v_r_10 = p_storeUpdater_updateScopedData(&[], &[v_store.clone(), v_opt_9.clone(), member(&v_action, &crate::lit!("storeKeys"))?, v_data.clone(), crate::lit!("set")])?;
        return Ok(v_r_10.clone());
    } else {
        v_r_11 = p_storeUpdater_updateScopedData(&[], &[v_store.clone(), member(&v_action, &crate::lit!("scopes"))?, member(&v_action, &crate::lit!("storeKeys"))?, v_data.clone(), crate::lit!("set")])?;
        return Ok(v_r_11.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_117 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:239#storeUpdater_storeActionHandlersMap_value_lambda_117
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_117(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let mut v_action = arg(args, 1);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_data: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_opt_7: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_opt_11: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_r_14: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_opt_16: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_r_18: V = V::Undef;
    if truthy(&not(&V::Bool(truthy(&member(&member(&v_action, &crate::lit!("storeKeys"))?, &crate::lit!("size"))?)))) {
        v_port_1 = adapters::port("js.new.Error", &[crate::lit!("Can not delete root value.")], "")?;
        return Err(v_port_1.clone());
    } else {
        v_port_2 = adapters::port("immutable.slice", &[member(&v_action, &crate::lit!("storeKeys"))?, n(0.0_f64), n(-1.0_f64)], "action.storeKeys.slice")?;
        v_r_3 = p_storeUpdater_getScopedData(&[], &[v_store.clone(), arr(vec![crate::lit!("value")]), v_port_2.clone()])?;
        v_data = v_r_3.clone();
        if truthy(&is_undefined(&member(&v_data, &crate::lit!("value"))?)) {
            return Ok(v_store.clone());
        } else {
            v_port_4 = adapters::port("immutable.Map.isMap", &[member(&v_data, &crate::lit!("value"))?], "Map.isMap")?;
            if truthy(&not(&V::Bool(truthy(&v_port_4)))) {
                v_port_5 = adapters::port("js.new.Error", &[crate::lit!("Can only delete in object values.")], "")?;
                return Err(v_port_5.clone());
            } else {
                v_t_8 = not(&V::Bool(truthy(&member(&v_action, &crate::lit!("scopes"))?)));
                if truthy(&not(&v_t_8)) {
                    if truthy(&{ let t = V::Bool(strict_eq(&member(&v_action, &crate::lit!("scopes"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_action, &crate::lit!("scopes"))?) } }) {
                        v_opt_7 = V::Undef;
                    } else {
                        v_port_6 = adapters::port("immutable.includes", &[member(&v_action, &crate::lit!("scopes"))?, crate::lit!("value")], "action.scopes?.includes")?;
                        v_opt_7 = v_port_6.clone();
                    }
                    v_t_8 = v_opt_7.clone();
                }
                if truthy(&V::Bool(truthy(&v_t_8))) {
                    v_r_9 = p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member(&v_action, &crate::lit!("storeKeys"))?, V::Undef, crate::lit!("delete")])?;
                    v_store = v_r_9.clone();
                }
                v_t_12 = not(&V::Bool(truthy(&member(&v_action, &crate::lit!("scopes"))?)));
                if truthy(&not(&v_t_12)) {
                    if truthy(&{ let t = V::Bool(strict_eq(&member(&v_action, &crate::lit!("scopes"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_action, &crate::lit!("scopes"))?) } }) {
                        v_opt_11 = V::Undef;
                    } else {
                        v_port_10 = adapters::port("immutable.includes", &[member(&v_action, &crate::lit!("scopes"))?, crate::lit!("internal")], "action.scopes?.includes")?;
                        v_opt_11 = v_port_10.clone();
                    }
                    v_t_12 = v_opt_11.clone();
                }
                if truthy(&V::Bool(truthy(&v_t_12))) {
                    v_port_13 = adapters::port("immutable.Map", &[], "Map")?;
                    v_r_14 = p_scopeUpdaterInternals_scopeUpdaterInternals(&[], &[v_store.clone(), member(&v_action, &crate::lit!("storeKeys"))?, v_port_13.clone(), crate::lit!("delete")])?;
                    v_store = v_r_14.clone();
                }
                v_t_17 = not(&V::Bool(truthy(&member(&v_action, &crate::lit!("scopes"))?)));
                if truthy(&not(&v_t_17)) {
                    if truthy(&{ let t = V::Bool(strict_eq(&member(&v_action, &crate::lit!("scopes"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_action, &crate::lit!("scopes"))?) } }) {
                        v_opt_16 = V::Undef;
                    } else {
                        v_port_15 = adapters::port("immutable.includes", &[member(&v_action, &crate::lit!("scopes"))?, crate::lit!("valid")], "action.scopes?.includes")?;
                        v_opt_16 = v_port_15.clone();
                    }
                    v_t_17 = v_opt_16.clone();
                }
                if truthy(&V::Bool(truthy(&v_t_17))) {
                    v_r_18 = p_scopeUpdaterValidity_scopeUpdaterValidity(&[], &[v_store.clone(), member(&v_action, &crate::lit!("storeKeys"))?, V::Undef, crate::lit!("delete")])?;
                    v_store = v_r_18.clone();
                }
                return Ok(v_store.clone());
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_createActionsReducer_lambda_111_lambda_147 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:285#storeUpdater_createActionsReducer_lambda_111_lambda_147
pub fn p_storeUpdater_createActionsReducer_lambda_111_lambda_147(bound: &[V], args: &[V]) -> R {
    let mut v_oldStore = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_handlersMap = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_list_1: V = V::Undef;
    let mut v_nextStore: V = V::Undef;
    let mut v_i_2: V = V::Undef;
    let mut v_action: V = V::Undef;
    let mut v_ret_3: V = V::Undef;
    let mut v_actionHandler: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    v_list_1 = member(&v_scope_1, &crate::lit!("actionsList"))?;
    v_nextStore = v_oldStore.clone();
    v_i_2 = n(1.0_f64);
    while truthy(&compare("le", &v_i_2, &count(&coalesce(&v_list_1, &arr(vec![])))?)?) {
        v_action = at(&v_list_1, &v_i_2)?;
        v_ret_3 = V::Null;
        if truthy(&V::Bool(true)) {
            v_actionHandler = member(&v_handlersMap, &member(&v_action, &crate::lit!("type"))?)?;
            if truthy(&V::Bool(truthy(&v_actionHandler))) {
                v_called_4 = call_text(&v_actionHandler, &[v_nextStore.clone(), v_action.clone()], "actionHandler")?;
                v_nextStore = v_called_4.clone();
                if truthy(&V::Bool(truthy(&member(&v_action, &crate::lit!("effect"))?))) {
                    v_r_6 = p_storeUpdater_getScopedData(&[], &[v_nextStore.clone(), arr(vec![crate::lit!("value"), crate::lit!("internal"), crate::lit!("valid"), crate::lit!("meta")]), member(&v_action, &crate::lit!("storeKeys"))?])?;
                    v_called_5 = method_call(&v_action, &crate::lit!("effect"), &[v_r_6.clone(), v_nextStore.clone()], false, false, "action.effect")?;
                }
            } else {
                v_port_7 = adapters::port("js.console.log", &[add(&crate::lit!("store updater for type not found: "), &(if truthy(&has_property(&v_action, &crate::lit!("type"))?) { member(&v_action, &crate::lit!("type"))? } else { crate::lit!("missing type") }))?, v_action.clone()], "console.log")?;
            }
            v_ret_3 = v_nextStore.clone();
        }
        v_nextStore = v_ret_3.clone();
        v_i_2 = add(&v_i_2, &n(1.0_f64))?;
    }
    return Ok(v_nextStore.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getScopedData (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:10#getScopedData
pub fn p_storeUpdater_getScopedData(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let mut v_scopes = arg(args, 1);
    let mut v_storeKeys = arg(args, 2);
    let mut v_data: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_opt_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_opt_8: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_opt_11: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    let mut v_called_14: V = V::Undef;
    let mut v_r_15: V = V::Undef;
    let mut v_validity: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_r_16: V = V::Undef;
    let mut v_r_17: V = V::Undef;
    let mut v_called_19: V = V::Undef;
    v_data = obj(vec![]);
    v_called_1 = method_call(&v_scopes, &crate::lit!("includes"), &[crate::lit!("value")], false, false, "scopes.includes")?;
    if truthy(&V::Bool(truthy(&v_called_1))) {
        if truthy(&V::Bool(truthy(&member(&v_storeKeys, &crate::lit!("size"))?))) {
            if truthy(&{ let t = V::Bool(strict_eq(&member(&v_store, &crate::lit!("values"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_store, &crate::lit!("values"))?) } }) {
                v_opt_3 = V::Undef;
            } else {
                v_port_2 = adapters::port("immutable.getIn", &[member(&v_store, &crate::lit!("values"))?, v_storeKeys.clone()], "store.values?.getIn")?;
                v_opt_3 = v_port_2.clone();
            }
            v_t_4 = v_opt_3.clone();
        } else {
            v_t_4 = member(&v_store, &crate::lit!("values"))?;
        }
        let _ = put(&v_data, &crate::lit!("value"), v_t_4.clone()).map(|_| V::Null)?;
    }
    v_called_5 = method_call(&v_scopes, &crate::lit!("includes"), &[crate::lit!("internal")], false, false, "scopes.includes")?;
    if truthy(&V::Bool(truthy(&v_called_5))) {
        if truthy(&V::Bool(truthy(&member(&v_storeKeys, &crate::lit!("size"))?))) {
            if truthy(&{ let t = V::Bool(strict_eq(&member(&v_store, &crate::lit!("internals"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_store, &crate::lit!("internals"))?) } }) {
                v_opt_8 = V::Undef;
            } else {
                v_r_6 = p_UIStore_addNestKey(&[], &[crate::lit!("children"), v_storeKeys.clone()])?;
                v_port_7 = adapters::port("immutable.getIn", &[member(&v_store, &crate::lit!("internals"))?, v_r_6.clone()], "store.internals?.getIn")?;
                v_opt_8 = v_port_7.clone();
            }
            v_r_9 = p_storeUpdater_getSelf(&[], &[v_opt_8.clone(), crate::lit!("self")])?;
            v_t_12 = v_r_9.clone();
        } else {
            if truthy(&{ let t = V::Bool(strict_eq(&member(&v_store, &crate::lit!("internals"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_store, &crate::lit!("internals"))?) } }) {
                v_opt_11 = V::Undef;
            } else {
                v_port_10 = adapters::port("immutable.get", &[member(&v_store, &crate::lit!("internals"))?, crate::lit!("self")], "store.internals?.get")?;
                v_opt_11 = v_port_10.clone();
            }
            v_t_12 = v_opt_11.clone();
        }
        let _ = put(&v_data, &crate::lit!("internal"), v_t_12.clone()).map(|_| V::Null)?;
    }
    v_called_13 = method_call(&v_scopes, &crate::lit!("includes"), &[crate::lit!("valid")], false, false, "scopes.includes")?;
    if truthy(&V::Bool(truthy(&v_called_13))) {
        v_called_14 = method_call(&v_store, &crate::lit!("getValidity"), &[], false, false, "store.getValidity")?;
        v_r_15 = p_getValidity_getValidity(&[], &[v_storeKeys.clone(), v_called_14.clone()])?;
        v_validity = v_r_15.clone();
        if truthy(&{ let t = is_undefined(&v_validity); if truthy(&t) { t } else { V::Bool(strict_eq(&v_validity, &V::Null)) } }) {
            v_t_18 = V::Undef;
        } else {
            v_r_16 = p_storeUpdater_getSelf(&[], &[v_validity.clone(), crate::lit!("valid")])?;
            v_r_17 = p_storeUpdater_getSelf(&[], &[v_validity.clone(), crate::lit!("errors")])?;
            v_t_18 = obj(vec![("valid", V::Bool(truthy(&v_r_16))), ("errors", v_r_17.clone())]);
        }
        let _ = put(&v_data, &crate::lit!("valid"), v_t_18.clone()).map(|_| V::Null)?;
    }
    v_called_19 = method_call(&v_scopes, &crate::lit!("includes"), &[crate::lit!("meta")], false, false, "scopes.includes")?;
    if truthy(&V::Bool(truthy(&v_called_19))) {
        let _ = put(&v_data, &crate::lit!("meta"), member(&v_store, &crate::lit!("meta"))?).map(|_| V::Null)?;
    }
    return Ok(v_data.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_112_lambda_148 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:120#storeUpdater_storeActionHandlersMap_value_lambda_112_lambda_148
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_112_lambda_148(bound: &[V], args: &[V]) -> R {
    let mut v_internal = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_data = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_t_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_t_2 = v_internal.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_2)))) {
        v_port_1 = adapters::port("immutable.Map", &[], "Map")?;
        v_t_2 = v_port_1.clone();
    }
    v_port_3 = adapters::port("immutable.update", &[v_t_2.clone(), crate::lit!("children"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_112_lambda_148_lambda_192, vec![v_data.clone()], "")], "")?;
    return Ok(v_port_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_113_lambda_149 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:140#storeUpdater_storeActionHandlersMap_value_lambda_113_lambda_149
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_113_lambda_149(bound: &[V], args: &[V]) -> R {
    let mut v_internal = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_action = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_opt_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&v_internal, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_internal) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_port_1 = adapters::port("immutable.update", &[v_internal.clone(), crate::lit!("children"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_113_lambda_149_lambda_193, vec![v_action.clone()], "")], "internal?.update")?;
        v_opt_2 = v_port_1.clone();
    }
    return Ok(v_opt_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// shouldDelete (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:74#shouldDelete
pub fn p_storeUpdater_shouldDelete(bound: &[V], args: &[V]) -> R {
    let mut v_value = arg(args, 0);
    let mut v_action = arg(args, 1);
    let mut v_opt_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_opt_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&v_action, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_action) } }) {
        v_opt_2 = V::Undef;
    } else if truthy(&{ let t = V::Bool(strict_eq(&member(&v_action, &crate::lit!("schema"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_action, &crate::lit!("schema"))?) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_port_1 = adapters::port("immutable.get", &[member(&v_action, &crate::lit!("schema"))?, crate::lit!("deleteOnEmpty")], "action?.schema?.get")?;
        v_opt_2 = v_port_1.clone();
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_action, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_action) } }) {
        v_opt_4 = V::Undef;
    } else if truthy(&{ let t = V::Bool(strict_eq(&member(&v_action, &crate::lit!("schema"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_action, &crate::lit!("schema"))?) } }) {
        v_opt_4 = V::Undef;
    } else {
        v_port_3 = adapters::port("immutable.get", &[member(&v_action, &crate::lit!("schema"))?, crate::lit!("type")], "action?.schema?.get")?;
        v_opt_4 = v_port_3.clone();
    }
    v_r_5 = p_UIStore_shouldDeleteOnEmpty(&[], &[v_value.clone(), (if truthy(&V::Bool(truthy(&v_opt_2))) { v_opt_2.clone() } else { (if truthy(&{ let t = V::Bool(strict_eq(&v_action, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_action) } }) { V::Undef } else { member(&v_action, &crate::lit!("required"))? }) }), v_opt_4.clone()])?;
    return Ok(v_r_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_114_lambda_150 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:163#storeUpdater_storeActionHandlersMap_value_lambda_114_lambda_150
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_114_lambda_150(bound: &[V], args: &[V]) -> R {
    let mut v_value = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_action = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    if truthy(&is_undefined(&v_value)) {
        v_port_1 = adapters::port("immutable.Map", &[], "Map")?;
        v_value = v_port_1.clone();
    }
    v_t_3 = v_value.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_3)))) {
        v_port_2 = adapters::port("immutable.Map", &[], "Map")?;
        v_t_3 = v_port_2.clone();
    }
    v_port_4 = adapters::port("immutable.update", &[v_t_3.clone(), crate::lit!("children"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_114_lambda_150_lambda_194, vec![v_action.clone()], "")], "")?;
    return Ok(v_port_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// updateScopedData (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:48#updateScopedData
pub fn p_storeUpdater_updateScopedData(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let mut v_scopes = arg(args, 1);
    let mut v_storeKeys = arg(args, 2);
    let mut v_data = arg(args, 3);
    let mut v_op = arg(args, 4);
    let mut v_called_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_called_1 = method_call(&v_scopes, &crate::lit!("includes"), &[crate::lit!("value")], false, false, "scopes.includes")?;
    if truthy(&V::Bool(truthy(&v_called_1))) {
        v_r_2 = p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), v_storeKeys.clone(), member(&v_data, &crate::lit!("value"))?, v_op.clone()])?;
        v_store = v_r_2.clone();
    }
    v_called_3 = method_call(&v_scopes, &crate::lit!("includes"), &[crate::lit!("internal")], false, false, "scopes.includes")?;
    if truthy(&V::Bool(truthy(&v_called_3))) {
        v_r_4 = p_scopeUpdaterInternals_scopeUpdaterInternals(&[], &[v_store.clone(), v_storeKeys.clone(), member(&v_data, &crate::lit!("internal"))?, v_op.clone()])?;
        v_store = v_r_4.clone();
    }
    v_called_5 = method_call(&v_scopes, &crate::lit!("includes"), &[crate::lit!("valid")], false, false, "scopes.includes")?;
    if truthy(&V::Bool(truthy(&v_called_5))) {
        v_r_6 = p_scopeUpdaterValidity_scopeUpdaterValidity(&[], &[v_store.clone(), v_storeKeys.clone(), member(&v_data, &crate::lit!("valid"))?, v_op.clone()])?;
        v_store = v_r_6.clone();
    }
    v_called_7 = method_call(&v_scopes, &crate::lit!("includes"), &[crate::lit!("meta")], false, false, "scopes.includes")?;
    if truthy(&V::Bool(truthy(&v_called_7))) {
        v_port_8 = adapters::port("immutable.set", &[v_store.clone(), crate::lit!("meta"), member(&v_data, &crate::lit!("meta"))?], "store.set")?;
        v_store = v_port_8.clone();
    }
    return Ok(v_store.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_115_lambda_151 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:191#storeUpdater_storeActionHandlersMap_value_lambda_115_lambda_151
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_115_lambda_151(bound: &[V], args: &[V]) -> R {
    let mut v_s = arg(args, 0);
    return Ok(V::Bool(!strict_eq(&v_s, &crate::lit!("value"))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_116_lambda_152 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:218#storeUpdater_storeActionHandlersMap_value_lambda_116_lambda_152
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_116_lambda_152(bound: &[V], args: &[V]) -> R {
    let mut v_s = arg(args, 0);
    return Ok(V::Bool(!strict_eq(&v_s, &crate::lit!("value"))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getSelf (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:41#getSelf
pub fn p_storeUpdater_getSelf(bound: &[V], args: &[V]) -> R {
    let mut v_value = arg(args, 0);
    let mut v_selfKey = arg(args, 1);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&is_undefined(&v_selfKey)) {
        v_selfKey = crate::lit!("self");
    }
    v_port_1 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
    if truthy(&V::Bool(truthy(&v_port_1))) {
        v_port_2 = adapters::port("immutable.get", &[v_value.clone(), v_selfKey.clone()], "value.get")?;
        return Ok(v_port_2.clone());
    } else {
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_112_lambda_148_lambda_192 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:121#storeUpdater_storeActionHandlersMap_value_lambda_112_lambda_148_lambda_192
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_112_lambda_148_lambda_192(bound: &[V], args: &[V]) -> R {
    let mut v_internalInternals = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_data = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    if truthy(&is_undefined(&v_internalInternals)) {
        v_port_1 = adapters::port("immutable.List", &[], "List")?;
        v_internalInternals = v_port_1.clone();
    }
    v_port_2 = adapters::port("immutable.Map", &[obj(vec![("defaultHandled", V::Bool(true))])], "Map")?;
    v_port_3 = adapters::port("immutable.Map", &[obj(vec![("self", v_port_2.clone())])], "Map")?;
    v_port_4 = adapters::port("immutable.set", &[v_internalInternals.clone(), arith("sub", &member(&member(&v_data, &crate::lit!("value"))?, &crate::lit!("size"))?, &n(1.0_f64))?, v_port_3.clone()], "internalInternals.set")?;
    return Ok(v_port_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_113_lambda_149_lambda_193 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:140#storeUpdater_storeActionHandlersMap_value_lambda_113_lambda_149_lambda_193
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_113_lambda_149_lambda_193(bound: &[V], args: &[V]) -> R {
    let mut v_internalInternals = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_action = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&is_undefined(&v_internalInternals)) {
        v_port_1 = adapters::port("immutable.List", &[], "List")?;
        v_internalInternals = v_port_1.clone();
    }
    v_port_2 = adapters::port("immutable.splice", &[v_internalInternals.clone(), member(&v_action, &crate::lit!("index"))?, n(1.0_f64)], "internalInternals.splice")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_114_lambda_150_lambda_194 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:164#storeUpdater_storeActionHandlersMap_value_lambda_114_lambda_150_lambda_194
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_114_lambda_150_lambda_194(bound: &[V], args: &[V]) -> R {
    let mut v_internalInternals = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_action = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    if truthy(&is_undefined(&v_internalInternals)) {
        v_port_1 = adapters::port("immutable.List", &[], "List")?;
        v_internalInternals = v_port_1.clone();
    }
    if truthy(&compare("lt", &arith("sub", &member(&v_internalInternals, &crate::lit!("size"))?, &n(1.0_f64))?, &member(&v_action, &crate::lit!("toIndex"))?)?) {
        v_port_2 = adapters::port("immutable.set", &[v_internalInternals.clone(), member(&v_action, &crate::lit!("toIndex"))?, V::Undef], "internalInternals.set")?;
        v_t_5 = v_port_2.clone();
    } else {
        if truthy(&compare("lt", &arith("sub", &member(&v_internalInternals, &crate::lit!("size"))?, &n(1.0_f64))?, &member(&v_action, &crate::lit!("fromIndex"))?)?) {
            v_port_3 = adapters::port("immutable.set", &[v_internalInternals.clone(), member(&v_action, &crate::lit!("fromIndex"))?, V::Undef], "internalInternals.set")?;
            v_t_4 = v_port_3.clone();
        } else {
            v_t_4 = v_internalInternals.clone();
        }
        v_t_5 = v_t_4.clone();
    }
    v_r_6 = p_moveItem_moveItem(&[], &[v_t_5.clone(), member(&v_action, &crate::lit!("fromIndex"))?, member(&v_action, &crate::lit!("toIndex"))?])?;
    return Ok(v_r_6.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetRenderer (packages/react/src/WidgetRenderer/WidgetRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetRenderer/WidgetRenderer.tsx:25#WidgetRenderer
pub fn p_WidgetRenderer_WidgetRenderer(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_internalValue: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_WidgetOverride: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_onErrors: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_Next: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_check_9: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_isVirtual: V = V::Undef;
    let mut v_r_13: V = V::Undef;
    let mut v_currentErrors: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_schemaType: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_widgetName: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_check_18: V = V::Undef;
    let mut v_part_19: V = V::Undef;
    let mut v_Widget: V = V::Undef;
    let mut v_part_20: V = V::Undef;
    let mut v_error_: V = V::Undef;
    let mut v_t_27: V = V::Undef;
    let mut v_t_26: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_t_25: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_t_24: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_noExtractValue: V = V::Undef;
    let mut v_NoWidget: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_t_30: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_2.clone();
    v_part_3 = member(&v_arg_0, &crate::lit!("internalValue"))?;
    v_internalValue = v_part_3.clone();
    v_part_4 = member(&v_arg_0, &crate::lit!("WidgetOverride"))?;
    v_WidgetOverride = v_part_4.clone();
    v_part_5 = member(&v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_5.clone();
    v_part_6 = member(&v_arg_0, &crate::lit!("onErrors"))?;
    v_onErrors = v_part_6.clone();
    v_part_7 = member(&v_arg_0, &crate::lit!("Next"))?;
    v_Next = v_part_7.clone();
    v_port_8 = adapters::port("js.objectRest", &[v_arg_0.clone(), arr(vec![crate::lit!("value"), crate::lit!("internalValue"), crate::lit!("WidgetOverride"), crate::lit!("errors"), crate::lit!("onErrors"), crate::lit!("Next")])], "")?;
    v_props = v_port_8.clone();
    v_check_9 = destructure(&v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_10 = member(&v_props, &crate::lit!("schema"))?;
    v_schema = v_part_10.clone();
    v_part_11 = member(&v_props, &crate::lit!("binding"))?;
    v_binding = v_part_11.clone();
    v_part_12 = member(&v_props, &crate::lit!("isVirtual"))?;
    v_isVirtual = v_part_12.clone();
    v_r_13 = p_useImmutable_useImmutable(&[], &[v_errors.clone()])?;
    v_currentErrors = v_r_13.clone();
    v_port_14 = adapters::port("react.useEffect", &[proc_value(p_WidgetRenderer_WidgetRenderer_lambda_55, vec![v_onErrors.clone(), v_currentErrors.clone()], ""), arr(vec![v_onErrors.clone(), v_currentErrors.clone()])], "React.useEffect")?;
    v_port_15 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("type")], "schema.get")?;
    v_schemaType = v_port_15.clone();
    v_port_16 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("widget")], "schema.get")?;
    v_widgetName = v_port_16.clone();
    v_port_17 = adapters::port("react.useMemo", &[proc_value(p_WidgetRenderer_WidgetRenderer_lambda_56, vec![v_isVirtual.clone(), v_binding.clone(), v_WidgetOverride.clone(), v_widgetName.clone(), v_schemaType.clone()], ""), arr(vec![v_WidgetOverride.clone(), (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("VirtualRenderer"))? }), (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("matchWidget"))? }), (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("widgets"))? }), v_isVirtual.clone(), v_schemaType.clone(), v_widgetName.clone()])], "React.useMemo")?;
    v_check_18 = destructure(&v_port_17, &crate::lit!("Widget"), &V::Null)?;
    v_part_19 = member(&v_port_17, &crate::lit!("Widget"))?;
    v_Widget = v_part_19.clone();
    v_part_20 = member(&v_port_17, &crate::lit!("error"))?;
    v_error_ = v_part_20.clone();
    v_t_27 = { let t = V::Bool(false); if truthy(&t) { not(&V::Bool(truthy(&v_isVirtual))) } else { t } };
    if truthy(&v_t_27) {
        v_t_26 = { let t = V::Bool(strict_eq(&v_schemaType, &crate::lit!("array"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_schemaType, &crate::lit!("object"))) } };
        if truthy(&not(&v_t_26)) {
            v_port_21 = adapters::port("immutable.List.isList", &[v_schemaType.clone()], "List.isList")?;
            v_t_25 = v_port_21.clone();
            if truthy(&V::Bool(truthy(&v_t_25))) {
                v_port_22 = adapters::port("immutable.indexOf", &[v_schemaType.clone(), crate::lit!("array")], "schemaType.indexOf")?;
                v_t_24 = V::Bool(!strict_eq(&v_port_22, &n(-1.0_f64)));
                if truthy(&not(&v_t_24)) {
                    v_port_23 = adapters::port("immutable.indexOf", &[v_schemaType.clone(), crate::lit!("object")], "schemaType.indexOf")?;
                    v_t_24 = V::Bool(!strict_eq(&v_port_23, &n(-1.0_f64)));
                }
                v_t_25 = v_t_24.clone();
            }
            v_t_26 = v_t_25.clone();
        }
        v_t_27 = v_t_26.clone();
    }
    v_noExtractValue = v_t_27.clone();
    if truthy(&V::Bool(truthy(&v_error_))) {
        v_NoWidget = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("NoWidget"))? });
        if truthy(&V::Bool(truthy(&v_NoWidget))) {
            v_port_28 = adapters::port("framework.element", &[v_NoWidget.clone(), obj(vec![("storeKeys", member(&v_props, &crate::lit!("storeKeys"))?), ("scope", member(&v_error_, &crate::lit!("scope"))?), ("widgetId", member(&v_error_, &crate::lit!("widgetId"))?)])], "")?;
            return Ok(v_port_28.clone());
        } else {
            return Ok(V::Null);
        }
    } else {
        if truthy(&V::Bool(truthy(&v_Widget))) {
            v_port_29 = adapters::port("framework.element", &[v_Widget.clone(), merge_maps(&arr(vec![v_props.clone(), obj(vec![("value", (if truthy(&V::Bool(truthy(&v_noExtractValue))) { V::Undef } else { v_value.clone() })), ("internalValue", (if truthy(&V::Bool(truthy(&v_noExtractValue))) { V::Undef } else { v_internalValue.clone() })), ("errors", v_currentErrors.clone())])]))?], "")?;
            v_t_30 = v_port_29.clone();
        } else {
            v_t_30 = V::Null;
        }
        return Ok(v_t_30.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetRenderer_WidgetRenderer_lambda_55 (packages/react/src/WidgetRenderer/WidgetRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetRenderer/WidgetRenderer.tsx:54#WidgetRenderer_WidgetRenderer_lambda_55
pub fn p_WidgetRenderer_WidgetRenderer_lambda_55(bound: &[V], args: &[V]) -> R {
    let mut v_onErrors = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_currentErrors = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_t_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_t_2 = v_onErrors.clone();
    if truthy(&V::Bool(truthy(&v_t_2))) {
        v_called_1 = call_text(&v_onErrors, &[v_currentErrors.clone()], "onErrors")?;
        v_t_2 = v_called_1.clone();
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetRenderer_WidgetRenderer_lambda_56 (packages/react/src/WidgetRenderer/WidgetRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetRenderer/WidgetRenderer.tsx:59#WidgetRenderer_WidgetRenderer_lambda_56
pub fn p_WidgetRenderer_WidgetRenderer_lambda_56(bound: &[V], args: &[V]) -> R {
    let mut v_isVirtual = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_binding = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_WidgetOverride = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_widgetName = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_schemaType = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_Widget: V = V::Undef;
    let mut v_t_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_matchWidgetFn: V = V::Undef;
    let mut v_widgets: V = V::Undef;
    let mut v_caught_3: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_e: V = V::Undef;
    let mut v_is_8: V = V::Undef;
    v_Widget = V::Null;
    if truthy(&V::Bool(truthy(&v_isVirtual))) {
        v_t_1 = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("VirtualRenderer"))? });
        v_Widget = (if truthy(&V::Bool(truthy(&v_t_1))) { v_t_1.clone() } else { V::Null });
    } else if truthy(&V::Bool(truthy(&v_WidgetOverride))) {
        v_Widget = v_WidgetOverride.clone();
    } else {
        v_t_2 = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("matchWidget"))? });
        v_matchWidgetFn = (if truthy(&V::Bool(truthy(&v_t_2))) { v_t_2.clone() } else { declared_value(proc_value(p_matchWidget_matchWidget, vec![], "matchWidget"), p_matchWidget_matchWidget as ProcFn) });
        v_widgets = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("widgets"))? });
        v_caught_3 = V::Null;
        if truthy(&V::Bool(true)) {
            match call_text(&v_matchWidgetFn, &[obj(vec![("widgetName", v_widgetName.clone()), ("schemaType", v_schemaType.clone()), ("widgets", v_widgets.clone())])], "matchWidgetFn") { Ok(x) => { v_called_6 = x; } Err(e) => { v_caught_3 = e; } }
            if truthy(&V::Bool(!strict_eq(&v_caught_3, &V::Null))) {
            } else {
                v_t_7 = (if truthy(&{ let t = V::Bool(strict_eq(&v_called_6, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_called_6) } }) { V::Undef } else { member(&v_called_6, &crate::lit!("Widget"))? });
                v_Widget = (if truthy(&V::Bool(truthy(&v_t_7))) { v_t_7.clone() } else { V::Null });
            }
        }
        if truthy(&V::Bool(!strict_eq(&v_caught_3, &V::Null))) {
            v_e = (if truthy(&V::Bool(strict_eq(&kind_of(&v_caught_3), &crate::lit!("error")))) { get(&v_caught_3, "value")? } else { v_caught_3.clone() });
            v_is_8 = Ok::<V, V>(V::Bool(is_instance(&v_e, "ErrorNoWidgetMatches_ErrorNoWidgetMatches")))?;
            if truthy(&v_is_8) {
                return Ok(obj(vec![("Widget", V::Null), ("error", v_e.clone())]));
            } else {
                return Err(v_e.clone());
            }
        }
    }
    return Ok(obj(vec![("Widget", v_Widget.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// VirtualWidgetRenderer (packages/react/src/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx:54#VirtualWidgetRenderer
pub fn p_VirtualWidgetRenderer_VirtualWidgetRenderer(bound: &[V], args: &[V]) -> R {
    let mut v_props = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_virtualWidgetsProps: V = V::Undef;
    let mut v_opt_6: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_value_7: V = V::Undef;
    let mut v_virtualWidgets: V = V::Undef;
    let mut v_Widget: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_r_10: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_r_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    v_check_1 = destructure(&v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_2 = member(&v_props, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(&v_props, &crate::lit!("value"))?;
    v_value = v_part_3.clone();
    v_part_4 = member(&v_props, &crate::lit!("virtualWidgets"))?;
    v_virtualWidgetsProps = v_part_4.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_6 = V::Undef;
    } else {
        v_port_5 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("type")], "schema?.get")?;
        v_opt_6 = v_port_5.clone();
    }
    v_type = v_opt_6.clone();
    v_t_8 = v_virtualWidgetsProps.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_8)))) {
        v_value_7 = p_VirtualWidgetRenderer_defaultVirtualWidgets_value(&[], &[])?;
        v_t_8 = v_value_7.clone();
    }
    v_virtualWidgets = v_t_8.clone();
    v_Widget = member(&v_virtualWidgets, &crate::lit!("default"))?;
    if truthy(&V::Bool(truthy(&v_type))) {
        v_r_9 = p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("array")])?;
        v_t_13 = v_r_9.clone();
        if truthy(&V::Bool(truthy(&v_t_13))) {
            v_r_10 = p_schemaTypeIsDistinct_schemaTypeIsDistinct(&[], &[v_type.clone(), crate::lit!("array"), V::Undef])?;
            v_t_12 = v_r_10.clone();
            if truthy(&not(&V::Bool(truthy(&v_t_12)))) {
                v_port_11 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
                v_t_12 = v_port_11.clone();
            }
            v_t_13 = v_t_12.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_13))) {
            v_Widget = member(&v_virtualWidgets, &crate::lit!("array"))?;
        } else {
            v_r_14 = p_schemaTypeIs_schemaTypeIs(&[], &[v_type.clone(), crate::lit!("object")])?;
            if truthy(&V::Bool(truthy(&v_r_14))) {
                v_Widget = member(&v_virtualWidgets, &crate::lit!("object"))?;
            }
        }
    } else {
        v_port_15 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_15))) {
            v_Widget = member(&v_virtualWidgets, &crate::lit!("array"))?;
        } else {
            v_port_16 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
            if truthy(&V::Bool(truthy(&v_port_16))) {
                v_Widget = member(&v_virtualWidgets, &crate::lit!("object"))?;
            }
        }
    }
    if truthy(&V::Bool(truthy(&v_Widget))) {
        v_port_17 = adapters::port("framework.element", &[v_Widget.clone(), merge_maps(&arr(vec![v_props.clone(), obj(vec![("value", v_value.clone())])]))?], "")?;
        v_t_18 = v_port_17.clone();
    } else {
        v_t_18 = V::Null;
    }
    return Ok(v_t_18.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// defaultVirtualWidgets (made once)
/// @origin @ui-schema/react@0.0.0/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx:48#defaultVirtualWidgets (made once)
pub fn p_VirtualWidgetRenderer_defaultVirtualWidgets_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("VirtualWidgetRenderer_defaultVirtualWidgets_value"))?) {
        return Ok(property(&v_app, &crate::lit!("VirtualWidgetRenderer_defaultVirtualWidgets_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("VirtualWidgetRenderer_defaultVirtualWidgets_value"), obj(vec![("default", V::Null), ("object", declared_value(proc_value(p_ObjectRenderer_ObjectRendererBase, vec![], "ObjectRendererBase"), p_ObjectRenderer_ObjectRendererBase as ProcFn)), ("array", declared_value(proc_value(p_VirtualWidgetRenderer_VirtualArrayRenderer, vec![], "VirtualArrayRenderer"), p_VirtualWidgetRenderer_VirtualArrayRenderer as ProcFn))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("VirtualWidgetRenderer_defaultVirtualWidgets_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// VirtualArrayRenderer (packages/react/src/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx:21#VirtualArrayRenderer
pub fn p_VirtualWidgetRenderer_VirtualArrayRenderer(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_virtualWidgets: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_opt_8: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_items: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("storeKeys"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_2.clone();
    v_part_3 = member(&v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_3.clone();
    v_part_4 = member(&v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_4.clone();
    v_part_5 = member(&v_arg_0, &crate::lit!("virtualWidgets"))?;
    v_virtualWidgets = v_part_5.clone();
    v_part_6 = member(&v_arg_0, &crate::lit!("binding"))?;
    v_binding = v_part_6.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_8 = V::Undef;
    } else {
        v_port_7 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema?.get")?;
        v_opt_8 = v_port_7.clone();
    }
    v_items = v_opt_8.clone();
    v_port_9 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
    if truthy(&V::Bool(truthy(&v_port_9))) {
        v_port_10 = adapters::port("immutable.map", &[v_value.clone(), proc_value(p_VirtualWidgetRenderer_VirtualArrayRenderer_lambda_153, vec![v_items.clone(), v_schema.clone(), v_storeKeys.clone(), v_virtualWidgets.clone(), v_binding.clone()], "")], "value.map")?;
        v_port_11 = adapters::port("immutable.valueSeq", &[v_port_10.clone()], "")?;
        v_t_12 = v_port_11.clone();
    } else {
        v_t_12 = V::Null;
    }
    return Ok(v_t_12.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// VirtualWidgetRenderer_VirtualArrayRenderer_lambda_153 (packages/react/src/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx:25#VirtualWidgetRenderer_VirtualArrayRenderer_lambda_153
pub fn p_VirtualWidgetRenderer_VirtualArrayRenderer_lambda_153(bound: &[V], args: &[V]) -> R {
    let mut v__val = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_i = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_items = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_virtualWidgets = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_binding = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 4) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_port_1 = adapters::port("immutable.List.isList", &[v_items.clone()], "List.isList")?;
    if truthy(&V::Bool(truthy(&v_port_1))) {
        v_port_2 = adapters::port("immutable.get", &[v_items.clone(), v_i.clone()], "items.get")?;
        v_t_3 = v_port_2.clone();
    } else {
        v_t_3 = v_items.clone();
    }
    v_port_4 = adapters::port("immutable.push", &[v_storeKeys.clone(), v_i.clone()], "storeKeys.push")?;
    v_port_5 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), obj(vec![("key", v_i.clone()), ("schema", v_t_3.clone()), ("parentSchema", v_schema.clone()), ("storeKeys", v_port_4.clone()), ("virtualWidgets", v_virtualWidgets.clone()), ("binding", v_binding.clone()), ("isVirtual", V::Bool(true))])], "")?;
    return Ok(v_port_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NoWidget (packages/react/src/NoWidget/NoWidget.tsx)
/// @origin @ui-schema/react@0.0.0/NoWidget/NoWidget.tsx:4#NoWidget
pub fn p_NoWidget_NoWidget(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_scope: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_widgetId: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("scope"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("scope"))?;
    v_scope = v_part_2.clone();
    v_part_3 = member(&v_arg_0, &crate::lit!("widgetId"))?;
    v_widgetId = v_part_3.clone();
    v_port_4 = adapters::port("framework.fragment", &[], "")?;
    v_port_5 = adapters::port("framework.element", &[v_port_4.clone(), V::Null, crate::lit!("missing-"), v_scope.clone(), (if truthy(&V::Bool(truthy(&v_widgetId))) { add(&crate::lit!("-"), &v_widgetId)? } else { crate::lit!("") })], "")?;
    return Ok(v_port_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ObjectRendererBase (packages/react/src/ObjectRenderer/ObjectRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/ObjectRenderer/ObjectRenderer.tsx:11#ObjectRendererBase
pub fn p_ObjectRenderer_ObjectRendererBase(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_internalValue: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_check_9: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_isVirtual: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_called_12: V = V::Undef;
    let mut v_properties: V = V::Undef;
    let mut v_GroupRenderer: V = V::Undef;
    let mut v_opt_14: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    let mut v_opt_16: V = V::Undef;
    let mut v_called_15: V = V::Undef;
    let mut v_propertyTree: V = V::Undef;
    let mut v_t_19: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(&v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_3.clone();
    v_part_4 = member(&v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_4.clone();
    v_part_5 = member(&v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_5.clone();
    v_part_6 = member(&v_arg_0, &crate::lit!("internalValue"))?;
    v_internalValue = v_part_6.clone();
    v_part_7 = member(&v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_7.clone();
    v_port_8 = adapters::port("js.objectRest", &[v_arg_0.clone(), arr(vec![crate::lit!("schema"), crate::lit!("storeKeys"), crate::lit!("errors"), crate::lit!("value"), crate::lit!("internalValue"), crate::lit!("valid")])], "")?;
    v_props = v_port_8.clone();
    v_check_9 = destructure(&v_props, &crate::lit!("isVirtual"), &crate::lit!("props"))?;
    v_part_10 = member(&v_props, &crate::lit!("isVirtual"))?;
    v_isVirtual = v_part_10.clone();
    v_part_11 = member(&v_props, &crate::lit!("binding"))?;
    v_binding = v_part_11.clone();
    v_called_12 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("properties")], false, false, "schema.get")?;
    v_properties = v_called_12.clone();
    v_GroupRenderer = (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("GroupRenderer"))? });
    if truthy(&{ let t = V::Bool(strict_eq(&v_properties, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_properties) } }) {
        v_opt_14 = V::Undef;
    } else {
        v_called_13 = method_call(&v_properties, &crate::lit!("map"), &[proc_value(p_ObjectRenderer_ObjectRendererBase_lambda_66, vec![v_props.clone(), v_schema.clone(), v_storeKeys.clone()], "")], true, false, "properties?.map")?;
        v_opt_14 = v_called_13.clone();
    }
    if truthy(&{ let t = V::Bool(strict_eq(&v_properties, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_properties) } }) {
        v_opt_16 = V::Undef;
    } else {
        v_called_15 = method_call(&v_opt_14, &crate::lit!("valueSeq"), &[], false, false, "")?;
        v_opt_16 = v_called_15.clone();
    }
    v_propertyTree = (if truthy(&V::Bool(truthy(&v_opt_16))) { v_opt_16.clone() } else { V::Null });
    if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_isVirtual))) { v_isVirtual.clone() } else { not(&V::Bool(truthy(&v_GroupRenderer))) })))) {
        v_t_19 = v_propertyTree.clone();
    } else {
        if truthy(&V::Bool(truthy(&v_properties))) {
            v_port_17 = adapters::port("framework.element", &[v_GroupRenderer.clone(), obj(vec![("storeKeys", v_storeKeys.clone()), ("noGrid", member(&v_props, &crate::lit!("noGrid"))?), ("schema", v_schema.clone())]), v_propertyTree.clone()], "")?;
            v_t_18 = v_port_17.clone();
        } else {
            v_t_18 = V::Null;
        }
        v_t_19 = v_t_18.clone();
    }
    return Ok(v_t_19.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ObjectRenderer_ObjectRendererBase_lambda_66 (packages/react/src/ObjectRenderer/ObjectRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/ObjectRenderer/ObjectRenderer.tsx:25#ObjectRenderer_ObjectRendererBase_lambda_66
pub fn p_ObjectRenderer_ObjectRendererBase_lambda_66(bound: &[V], args: &[V]) -> R {
    let mut v_childSchema = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_childKey = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_props = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_called_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_called_1 = method_call(&v_storeKeys, &crate::lit!("push"), &[v_childKey.clone()], false, false, "storeKeys.push")?;
    v_port_2 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), merge_maps(&arr(vec![obj(vec![("key", v_childKey.clone())]), v_props.clone(), obj(vec![("schema", v_childSchema.clone()), ("parentSchema", v_schema.clone()), ("storeKeys", v_called_1.clone())])]))?], "")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TranslateTitle (packages/react/src/TranslateTitle/TranslateTitle.tsx)
/// @origin @ui-schema/react@0.0.0/TranslateTitle/TranslateTitle.tsx:16#TranslateTitle
pub fn p_TranslateTitle_TranslateTitle(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_ownKey: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_t_16: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_r_15: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(&v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_3.clone();
    v_port_4 = adapters::port("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?;
    v_ownKey = v_port_4.clone();
    v_port_5 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("t")], "schema.get")?;
    v_port_6 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("title")], "schema.get")?;
    v_t_10 = v_port_6.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_10)))) {
        v_port_7 = adapters::port("immutable.insert", &[v_storeKeys.clone(), n(0.0_f64), crate::lit!("widget")], "storeKeys.insert")?;
        v_port_8 = adapters::port("immutable.push", &[v_port_7.clone(), crate::lit!("title")], "")?;
        v_port_9 = adapters::port("immutable.join", &[v_port_8.clone(), crate::lit!(".")], "")?;
        v_t_10 = v_port_9.clone();
    }
    v_port_11 = adapters::port("immutable.List", &[arr(vec![crate::lit!("title")])], "List")?;
    v_port_12 = adapters::port("immutable.Map", &[obj(vec![("relative", v_port_11.clone())])], "Map")?;
    v_port_13 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("title")], "schema.get")?;
    v_t_17 = v_port_13.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_17)))) {
        if truthy(&is_undefined(&v_ownKey)) {
            v_t_16 = V::Undef;
        } else {
            v_port_14 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("tt")], "schema.get")?;
            v_r_15 = p_beautify_beautifyKey(&[], &[v_ownKey.clone(), v_port_14.clone()])?;
            v_t_16 = v_r_15.clone();
        }
        v_t_17 = v_t_16.clone();
    }
    v_port_18 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("schema", v_port_5.clone()), ("text", v_t_10.clone()), ("context", v_port_12.clone()), ("fallback", v_t_17.clone())])], "")?;
    return Ok(v_port_18.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// extractValue (packages/react/src/UIStore/extractValue.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/extractValue.tsx:7#extractValue
pub fn p_extractValue_extractValue(bound: &[V], args: &[V]) -> R {
    let mut v_Component = arg(args, 0);
    let mut v_ExtractValue: V = V::Undef;
    let mut v_r_1: V = V::Undef;
    v_ExtractValue = proc_value(p_extractValue_extractValue_lambda_77, vec![v_Component.clone()], "ExtractValue");
    v_r_1 = p_getDisplayName_getDisplayName(&[], &[v_Component.clone()])?;
    let _ = put(&v_ExtractValue, &crate::lit!("displayName"), add(&add(&crate::lit!("ExtractValue("), &string_of(&v_r_1)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    return Ok(v_ExtractValue.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// extractValue_extractValue_lambda_77 (packages/react/src/UIStore/extractValue.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/extractValue.tsx:10#extractValue_extractValue_lambda_77
pub fn p_extractValue_extractValue_lambda_77(bound: &[V], args: &[V]) -> R {
    let mut v_p = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_Component = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_store: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_check_6: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_opt_9: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_values: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    v_r_1 = p_UIStoreProvider_useUIStore(&[], &[])?;
    v_check_2 = destructure(&v_r_1, &crate::lit!("store"), &V::Null)?;
    v_part_3 = member(&v_r_1, &crate::lit!("store"))?;
    v_store = v_part_3.clone();
    v_part_4 = member(&v_r_1, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_4.clone();
    v_r_5 = p_UIStoreActionsProvider_useUIStoreActions(&[], &[])?;
    v_check_6 = destructure(&v_r_5, &crate::lit!("onChange"), &V::Null)?;
    v_part_7 = member(&v_r_5, &crate::lit!("onChange"))?;
    v_onChange = v_part_7.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_store, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_store) } }) {
        v_opt_9 = V::Undef;
    } else {
        v_called_8 = method_call(&v_store, &crate::lit!("extractValues"), &[member(&v_p, &crate::lit!("storeKeys"))?], true, false, "store?.extractValues")?;
        v_opt_9 = v_called_8.clone();
    }
    v_values = v_opt_9.clone();
    v_t_10 = member(&v_p, &crate::lit!("showValidity"))?;
    v_port_11 = adapters::port("framework.element", &[v_Component.clone(), merge_maps(&arr(vec![v_p.clone(), obj(vec![("showValidity", (if truthy(&V::Bool(truthy(&v_t_10))) { v_t_10.clone() } else { v_showValidity.clone() })), ("onChange", v_onChange.clone())]), (if truthy(&V::Bool(truthy(&v_values))) { v_values.clone() } else { obj(vec![]) })]))?], "")?;
    return Ok(v_port_11.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// memo (packages/react/src/Utils/memo/memo.ts)
/// @origin @ui-schema/react@0.0.0/Utils/memo/memo.ts:8#memo
pub fn p_memo_memo(bound: &[V], args: &[V]) -> R {
    let mut v_Component = arg(args, 0);
    let mut v_port_1: V = V::Undef;
    let mut v_Memoized: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("react.memo", &[v_Component.clone(), declared_value(proc_value(p_isEqualObject_isEqualObject, vec![], "isEqualObject"), p_isEqualObject_isEqualObject as ProcFn)], "React.memo")?;
    v_Memoized = v_port_1.clone();
    v_r_2 = p_getDisplayName_getDisplayName(&[], &[v_Component.clone()])?;
    let _ = put(&v_Memoized, &crate::lit!("displayName"), add(&add(&crate::lit!("ImmutableMemo("), &string_of(&v_r_2)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    return Ok(v_Memoized.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useSchemaResource (packages/react/src/SchemaResourceProvider/SchemaResourceProvider.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaResourceProvider/SchemaResourceProvider.tsx:49#useSchemaResource
pub fn p_SchemaResourceProvider_useSchemaResource(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_value_1 = p_SchemaResourceProvider_SchemaResourceContext_value(&[], &[])?;
    v_port_2 = adapters::port("react.useContext", &[v_value_1.clone()], "React.useContext")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResourceContext (made once)
/// @origin @ui-schema/react@0.0.0/SchemaResourceProvider/SchemaResourceProvider.tsx:10#SchemaResourceContext (made once)
pub fn p_SchemaResourceProvider_SchemaResourceContext_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("SchemaResourceProvider_SchemaResourceContext_value"))?) {
        return Ok(property(&v_app, &crate::lit!("SchemaResourceProvider_SchemaResourceContext_value"))?);
    } else {
        v_port_1 = adapters::port("react.createContext", &[obj(vec![("resource", V::Undef)])], "React.createContext")?;
        let _ = put(&v_app, &crate::lit!("SchemaResourceProvider_SchemaResourceContext_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("SchemaResourceProvider_SchemaResourceContext_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResourceProviderBase (packages/react/src/SchemaResourceProvider/SchemaResourceProvider.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaResourceProvider/SchemaResourceProvider.tsx:28#SchemaResourceProviderBase
pub fn p_SchemaResourceProvider_SchemaResourceProviderBase(bound: &[V], args: &[V]) -> R {
    let mut v_props = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_resource: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_resources: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_context: V = V::Undef;
    let mut v_value_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_check_1 = destructure(&v_props, &crate::lit!("resource"), &crate::lit!("props"))?;
    v_part_2 = member(&v_props, &crate::lit!("resource"))?;
    v_resource = v_part_2.clone();
    v_part_3 = member(&v_props, &crate::lit!("resources"))?;
    v_resources = v_part_3.clone();
    v_part_4 = member(&v_props, &crate::lit!("schema"))?;
    v_schema = v_part_4.clone();
    v_part_5 = member(&v_props, &crate::lit!("children"))?;
    v_children = v_part_5.clone();
    v_port_6 = adapters::port("react.useMemo", &[proc_value(p_SchemaResourceProvider_SchemaResourceProviderBase_lambda_239, vec![v_resources.clone(), v_resource.clone(), v_schema.clone()], ""), arr(vec![v_resource.clone(), v_resources.clone(), v_schema.clone()])], "React.useMemo")?;
    v_context = v_port_6.clone();
    v_value_7 = p_SchemaResourceProvider_SchemaResourceContext_value(&[], &[])?;
    v_port_8 = adapters::port("framework.element", &[member(&v_value_7, &crate::lit!("Provider"))?, obj(vec![("value", v_context.clone())]), v_children.clone()], "")?;
    return Ok(v_port_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResourceProvider (made once)
/// @origin @ui-schema/react@0.0.0/SchemaResourceProvider/SchemaResourceProvider.tsx:47#SchemaResourceProvider (made once)
pub fn p_SchemaResourceProvider_SchemaResourceProvider_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("SchemaResourceProvider_SchemaResourceProvider_value"))?) {
        return Ok(property(&v_app, &crate::lit!("SchemaResourceProvider_SchemaResourceProvider_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_SchemaResourceProvider_SchemaResourceProviderBase, vec![], "SchemaResourceProviderBase"), p_SchemaResourceProvider_SchemaResourceProviderBase as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("SchemaResourceProvider_SchemaResourceProvider_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("SchemaResourceProvider_SchemaResourceProvider_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResourceProvider_SchemaResourceProviderBase_lambda_239 (packages/react/src/SchemaResourceProvider/SchemaResourceProvider.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaResourceProvider/SchemaResourceProvider.tsx:30#SchemaResourceProvider_SchemaResourceProviderBase_lambda_239
pub fn p_SchemaResourceProvider_SchemaResourceProviderBase_lambda_239(bound: &[V], args: &[V]) -> R {
    let mut v_resources = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_resource = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_port_1: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    if truthy(&{ let t = V::Bool(truthy(&v_resources)); if truthy(&t) { V::Bool(truthy(&v_resource)) } else { t } }) {
        v_port_1 = adapters::port("js.new.Error", &[crate::lit!("Props resources and resource are mutually exclusive, provide schema + resources or use resources while building the resource.")], "")?;
        return Err(v_port_1.clone());
    } else {
        v_t_4 = v_resource.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_4)))) {
            if truthy(&V::Bool(truthy(&v_schema))) {
                v_r_2 = p_SchemaResource_resourceFromSchema(&[], &[v_schema.clone(), obj(vec![("resources", v_resources.clone())])])?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_2), &crate::lit!("error")))) {
                    return Ok(v_r_2.clone());
                } else {
                    v_t_3 = v_r_2.clone();
                }
            } else {
                v_t_3 = V::Undef;
            }
            v_t_4 = v_t_3.clone();
        }
        return Ok(obj(vec![("resource", v_t_4.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useMemoWithObject (packages/react/src/Utils/useMemoWithObject/useMemoWithObject.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useMemoWithObject/useMemoWithObject.ts:12#useMemoWithObject
pub fn p_useMemoWithObject_useMemoWithObject(bound: &[V], args: &[V]) -> R {
    let mut v_factory = arg(args, 0);
    let mut v_dependencyObject = arg(args, 1);
    let mut v_port_1: V = V::Undef;
    let mut v_obj: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_obj_4: V = V::Undef;
    let mut v_obj_5: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    v_port_1 = adapters::port("react.useRef", &[obj(vec![("last", V::Undef), ("memoized", V::Undef)])], "React.useRef")?;
    v_obj = v_port_1.clone();
    v_t_3 = not(&V::Bool(truthy(&member(&member(&v_obj, &crate::lit!("current"))?, &crate::lit!("last"))?)));
    if truthy(&not(&v_t_3)) {
        v_r_2 = p_isEqualObjectContents_isEqualObjectContents(&[], &[member(&member(&v_obj, &crate::lit!("current"))?, &crate::lit!("last"))?, v_dependencyObject.clone(), declared_value(proc_value(p_isEqual_isEqual, vec![], "isEqual"), p_isEqual_isEqual as ProcFn)])?;
        v_t_3 = not(&V::Bool(truthy(&v_r_2)));
    }
    if truthy(&V::Bool(truthy(&v_t_3))) {
        v_obj_4 = member(&v_obj, &crate::lit!("current"))?;
        let _ = put(&v_obj_4, &crate::lit!("last"), v_dependencyObject.clone()).map(|_| V::Null)?;
        v_obj_5 = member(&v_obj, &crate::lit!("current"))?;
        v_called_6 = call_text(&v_factory, &[], "factory")?;
        let _ = put(&v_obj_5, &crate::lit!("memoized"), v_called_6.clone()).map(|_| V::Null)?;
    }
    return Ok(member(&member(&v_obj, &crate::lit!("current"))?, &crate::lit!("memoized"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Translate (packages/react/src/Translate/Translate.tsx)
/// @origin @ui-schema/react@0.0.0/Translate/Translate.tsx:21#Translate
pub fn p_Translate_Translate(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_customT: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_text: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_context: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_Fallback: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_check_8: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_t: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_called_11: V = V::Undef;
    let mut v_Translated: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    let mut v_t_15: V = V::Undef;
    let mut v_t_19: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("t"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("t"))?;
    v_customT = v_part_2.clone();
    v_part_3 = member(&v_arg_0, &crate::lit!("text"))?;
    v_text = v_part_3.clone();
    v_part_4 = member(&v_arg_0, &crate::lit!("context"))?;
    v_context = v_part_4.clone();
    v_part_5 = member(&v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_5.clone();
    v_part_6 = member(&v_arg_0, &crate::lit!("fallback"))?;
    v_Fallback = v_part_6.clone();
    v_r_7 = p_UIMeta_useUIMeta(&[], &[])?;
    v_check_8 = destructure(&v_r_7, &crate::lit!("t"), &V::Null)?;
    v_part_9 = member(&v_r_7, &crate::lit!("t"))?;
    v_t = v_part_9.clone();
    if truthy(&V::Bool(truthy(&v_customT))) {
        v_called_10 = call_text(&v_customT, &[v_text.clone(), v_context.clone(), v_schema.clone()], "customT")?;
        v_t_12 = v_called_10.clone();
    } else {
        v_called_11 = call_text(&v_t, &[v_text.clone(), v_context.clone(), v_schema.clone()], "t")?;
        v_t_12 = v_called_11.clone();
    }
    v_Translated = v_t_12.clone();
    if truthy(&{ let t = { let t = not(&V::Bool(truthy(&v_Translated))); if truthy(&t) { V::Bool(!strict_eq(&v_Translated, &n(0.0_f64))) } else { t } }; if truthy(&t) { V::Bool(!strict_eq(&v_Translated, &crate::lit!("0"))) } else { t } }) {
        if truthy(&{ let t = not(&is_undefined(&v_Fallback)); if truthy(&t) { V::Bool(!strict_eq(&v_Fallback, &crate::lit!(""))) } else { t } }) {
            if truthy(&V::Bool(strict_eq(&type_of(&v_Fallback), &crate::lit!("function")))) {
                v_port_13 = adapters::port("framework.element", &[v_Fallback.clone(), V::Null], "")?;
                v_t_14 = v_port_13.clone();
            } else {
                v_t_14 = v_Fallback.clone();
            }
            v_t_15 = v_t_14.clone();
        } else {
            v_t_15 = v_text.clone();
        }
        v_t_19 = v_t_15.clone();
    } else {
        if truthy(&{ let t = { let t = V::Bool(strict_eq(&type_of(&v_Translated), &crate::lit!("string"))); if truthy(&t) { t } else { V::Bool(strict_eq(&type_of(&v_Translated), &crate::lit!("number"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&type_of(&v_Translated), &crate::lit!("object"))) } }) {
            v_t_18 = v_Translated.clone();
        } else {
            if truthy(&V::Bool(strict_eq(&type_of(&v_Translated), &crate::lit!("function")))) {
                v_port_16 = adapters::port("framework.element", &[v_Translated.clone(), V::Null], "")?;
                v_t_17 = v_port_16.clone();
            } else {
                v_t_17 = v_text.clone();
            }
            v_t_18 = v_t_17.clone();
        }
        v_t_19 = v_t_18.clone();
    }
    return Ok(v_t_19.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getDisplayName (packages/react/src/Utils/memo/getDisplayName.ts)
/// @origin @ui-schema/react@0.0.0/Utils/memo/getDisplayName.ts:6#getDisplayName
pub fn p_getDisplayName_getDisplayName(bound: &[V], args: &[V]) -> R {
    let mut v_WrappedComponent = arg(args, 0);
    let mut v_t_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    v_t_1 = member(&v_WrappedComponent, &crate::lit!("displayName"))?;
    v_t_2 = (if truthy(&V::Bool(truthy(&v_t_1))) { v_t_1.clone() } else { member(&v_WrappedComponent, &crate::lit!("name"))? });
    return Ok((if truthy(&V::Bool(truthy(&v_t_2))) { v_t_2.clone() } else { crate::lit!("Anonymous") }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getValues (packages/react/src/UIStore/getValues.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/getValues.ts:7#getValues
pub fn p_getValues_getValues(bound: &[V], args: &[V]) -> R {
    let mut v_storeKeys = arg(args, 0);
    let mut v_store = arg(args, 1);
    let mut v_called_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_called_12: V = V::Undef;
    let mut v_called_14: V = V::Undef;
    let mut v_opt_17: V = V::Undef;
    let mut v_r_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_opt_19: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_t_23: V = V::Undef;
    let mut v_called_20: V = V::Undef;
    let mut v_opt_22: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    if truthy(&V::Bool(truthy(&member(&v_storeKeys, &crate::lit!("size"))?))) {
        v_called_1 = method_call(&v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?;
        v_port_2 = adapters::port("immutable.Record.isRecord", &[v_called_1.clone()], "Record.isRecord")?;
        v_t_5 = v_port_2.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_5)))) {
            v_called_3 = method_call(&v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?;
            v_port_4 = adapters::port("immutable.Map.isMap", &[v_called_3.clone()], "Map.isMap")?;
            v_t_5 = v_port_4.clone();
        }
        v_t_8 = v_t_5.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_8)))) {
            v_called_6 = method_call(&v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?;
            v_port_7 = adapters::port("immutable.List.isList", &[v_called_6.clone()], "List.isList")?;
            v_t_8 = v_port_7.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_8))) {
            v_called_9 = method_call(&v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?;
            v_port_10 = adapters::port("immutable.getIn", &[v_called_9.clone(), v_storeKeys.clone()], "")?;
            v_t_11 = v_port_10.clone();
        } else {
            v_t_11 = V::Undef;
        }
        v_t_13 = v_t_11.clone();
    } else {
        v_called_12 = method_call(&v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?;
        v_t_13 = v_called_12.clone();
    }
    if truthy(&V::Bool(truthy(&member(&v_storeKeys, &crate::lit!("size"))?))) {
        v_called_14 = method_call(&v_store, &crate::lit!("getInternals"), &[], false, false, "store.getInternals")?;
        if truthy(&{ let t = V::Bool(strict_eq(&v_called_14, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_called_14) } }) {
            v_opt_17 = V::Undef;
        } else {
            v_r_15 = p_UIStore_addNestKey(&[], &[crate::lit!("children"), v_storeKeys.clone()])?;
            v_port_16 = adapters::port("immutable.getIn", &[v_called_14.clone(), v_r_15.clone()], "")?;
            v_opt_17 = v_port_16.clone();
        }
        if truthy(&{ let t = V::Bool(strict_eq(&v_called_14, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_called_14) } }) {
            v_opt_19 = V::Undef;
        } else if truthy(&{ let t = V::Bool(strict_eq(&v_opt_17, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_17) } }) {
            v_opt_19 = V::Undef;
        } else {
            v_port_18 = adapters::port("immutable.get", &[v_opt_17.clone(), crate::lit!("self")], "")?;
            v_opt_19 = v_port_18.clone();
        }
        v_t_23 = v_opt_19.clone();
    } else {
        v_called_20 = method_call(&v_store, &crate::lit!("getInternals"), &[], false, false, "store.getInternals")?;
        if truthy(&{ let t = V::Bool(strict_eq(&v_called_20, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_called_20) } }) {
            v_opt_22 = V::Undef;
        } else {
            v_port_21 = adapters::port("immutable.get", &[v_called_20.clone(), crate::lit!("self")], "")?;
            v_opt_22 = v_port_21.clone();
        }
        v_t_23 = v_opt_22.clone();
    }
    return Ok(obj(vec![("value", v_t_13.clone()), ("internalValue", v_t_23.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getValidity (packages/react/src/UIStore/getValidity.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/getValidity.ts:5#getValidity
pub fn p_getValidity_getValidity(bound: &[V], args: &[V]) -> R {
    let mut v_storeKeys = arg(args, 0);
    let mut v_validity = arg(args, 1);
    let mut v_opt_3: V = V::Undef;
    let mut v_r_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_validityTmp: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    if truthy(&V::Bool(truthy(&member(&v_storeKeys, &crate::lit!("size"))?))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_validity, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_validity) } }) {
            v_opt_3 = V::Undef;
        } else {
            v_r_1 = p_UIStore_addNestKey(&[], &[crate::lit!("children"), v_storeKeys.clone()])?;
            v_port_2 = adapters::port("immutable.getIn", &[v_validity.clone(), v_r_1.clone()], "validity?.getIn")?;
            v_opt_3 = v_port_2.clone();
        }
        v_t_4 = v_opt_3.clone();
    } else {
        v_t_4 = v_validity.clone();
    }
    v_validityTmp = v_t_4.clone();
    v_port_5 = adapters::port("immutable.Map.isMap", &[v_validityTmp.clone()], "Map.isMap")?;
    return Ok((if truthy(&V::Bool(truthy(&v_port_5))) { v_validityTmp.clone() } else { V::Undef }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// scopeUpdaterValues (packages/react/src/storeScopeUpdater/scopeUpdaterValues.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterValues.ts:8#scopeUpdaterValues
pub fn p_scopeUpdaterValues_scopeUpdaterValues(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let mut v_storeKeys = arg(args, 1);
    let mut v_newValue = arg(args, 2);
    let mut v_op = arg(args, 3);
    let mut v_r_1: V = V::Undef;
    let mut v_storeBuild: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_parentStore: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_r_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_r_14: V = V::Undef;
    v_r_1 = p_storeBuildScopeTree_storeBuildScopeTree(&[], &[v_storeKeys.clone(), crate::lit!("values"), v_store.clone(), (if truthy(&V::Bool(strict_eq(&v_op, &crate::lit!("set")))) { proc_value(p_scopeUpdaterValues_scopeUpdaterValues_lambda_189, vec![], "") } else { V::Undef }), V::Undef])?;
    v_storeBuild = v_r_1.clone();
    if truthy(&V::Bool(strict_eq(&v_op, &crate::lit!("delete")))) {
        if truthy(&V::Bool(truthy(&member(&v_storeBuild, &crate::lit!("incomplete"))?))) {
            return Ok(v_store.clone());
        } else {
            v_store = member(&v_storeBuild, &crate::lit!("store"))?;
            if truthy(&V::Bool(truthy(&member(&v_storeKeys, &crate::lit!("size"))?))) {
                v_port_2 = adapters::port("immutable.slice", &[v_storeKeys.clone(), n(0.0_f64), n(-1.0_f64)], "storeKeys.slice")?;
                v_r_3 = p_UIStore_prependKey(&[], &[v_port_2.clone(), crate::lit!("values")])?;
                v_port_4 = adapters::port("immutable.getIn", &[v_store.clone(), v_r_3.clone()], "store.getIn")?;
                v_parentStore = v_port_4.clone();
                v_port_5 = adapters::port("immutable.List.isList", &[v_parentStore.clone()], "List.isList")?;
                if truthy(&V::Bool(truthy(&v_port_5))) {
                    v_r_6 = p_UIStore_prependKey(&[], &[v_storeKeys.clone(), crate::lit!("values")])?;
                    v_port_7 = adapters::port("immutable.setIn", &[v_store.clone(), v_r_6.clone(), V::Null], "store.setIn")?;
                    v_store = v_port_7.clone();
                } else {
                    v_port_8 = adapters::port("immutable.Map.isMap", &[v_parentStore.clone()], "Map.isMap")?;
                    v_t_10 = v_port_8.clone();
                    if truthy(&not(&V::Bool(truthy(&v_t_10)))) {
                        v_port_9 = adapters::port("immutable.Record.isRecord", &[v_parentStore.clone()], "Record.isRecord")?;
                        v_t_10 = v_port_9.clone();
                    }
                    if truthy(&V::Bool(truthy(&v_t_10))) {
                        v_r_11 = p_UIStore_prependKey(&[], &[v_storeKeys.clone(), crate::lit!("values")])?;
                        v_port_12 = adapters::port("immutable.deleteIn", &[v_store.clone(), v_r_11.clone()], "store.deleteIn")?;
                        v_store = v_port_12.clone();
                    }
                }
            } else {
                v_port_13 = adapters::port("immutable.deleteIn", &[v_store.clone(), arr(vec![crate::lit!("values")])], "store.deleteIn")?;
                v_store = v_port_13.clone();
            }
            return Ok(v_store.clone());
        }
    } else {
        v_r_14 = p_updateStoreScope_updateStoreScope(&[], &[member(&v_storeBuild, &crate::lit!("store"))?, crate::lit!("values"), v_storeKeys.clone(), v_newValue.clone()])?;
        return Ok(v_r_14.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// scopeUpdaterValues_scopeUpdaterValues_lambda_189 (packages/react/src/storeScopeUpdater/scopeUpdaterValues.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterValues.ts:17#scopeUpdaterValues_scopeUpdaterValues_lambda_189
pub fn p_scopeUpdaterValues_scopeUpdaterValues_lambda_189(bound: &[V], args: &[V]) -> R {
    let mut v_key = arg(args, 0);
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&type_of(&v_key), &crate::lit!("number")))) {
        v_port_1 = adapters::port("immutable.List", &[], "List")?;
        v_t_3 = v_port_1.clone();
    } else {
        v_port_2 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
        v_t_3 = v_port_2.clone();
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// scopeUpdaterInternals2 (packages/react/src/storeScopeUpdater/scopeUpdaterInternals.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterInternals.ts:33#scopeUpdaterInternals2
pub fn p_scopeUpdaterInternals_scopeUpdaterInternals2(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let mut v_storeKeys = arg(args, 1);
    let mut v_op = arg(args, 2);
    let mut v_updater = arg(args, 3);
    let mut v_r_1: V = V::Undef;
    let mut v_storeBuild: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_r_1 = p_storeBuildScopeTree_storeBuildScopeTree(&[], &[v_storeKeys.clone(), crate::lit!("internals"), v_store.clone(), (if truthy(&V::Bool(strict_eq(&v_op, &crate::lit!("set")))) { proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_190, vec![], "") } else { V::Undef }), proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_191, vec![], "")])?;
    v_storeBuild = v_r_1.clone();
    if truthy(&V::Bool(truthy(&member(&v_storeBuild, &crate::lit!("incomplete"))?))) {
        return Ok(v_store.clone());
    } else {
        if truthy(&V::Bool(truthy(&member(&v_storeKeys, &crate::lit!("size"))?))) {
            if truthy(&V::Bool(truthy(&member(&v_storeKeys, &crate::lit!("size"))?))) {
                v_r_2 = p_UIStore_addNestKey(&[], &[crate::lit!("children"), v_storeKeys.clone()])?;
                v_t_5 = v_r_2.clone();
            } else {
                if truthy(&V::Bool(strict_eq(&kind_of(&v_storeKeys), &crate::lit!("list")))) {
                    v_port_3 = adapters::port("immutable.List", &[v_storeKeys.clone()], "List")?;
                    v_t_4 = v_port_3.clone();
                } else {
                    v_t_4 = v_storeKeys.clone();
                }
                v_t_5 = v_t_4.clone();
            }
            v_r_6 = p_UIStore_prependKey(&[], &[v_t_5.clone(), crate::lit!("internals")])?;
            v_t_7 = v_r_6.clone();
        } else {
            v_t_7 = arr(vec![crate::lit!("internals")]);
        }
        v_port_8 = adapters::port("immutable.updateIn", &[member(&v_storeBuild, &crate::lit!("store"))?, v_t_7.clone(), v_updater.clone()], "storeBuild.store.updateIn")?;
        return Ok(v_port_8.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// scopeUpdaterInternals (packages/react/src/storeScopeUpdater/scopeUpdaterInternals.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterInternals.ts:9#scopeUpdaterInternals
pub fn p_scopeUpdaterInternals_scopeUpdaterInternals(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let mut v_storeKeys = arg(args, 1);
    let mut v_newValue = arg(args, 2);
    let mut v_op = arg(args, 3);
    let mut v_r_1: V = V::Undef;
    let mut v_storeBuild: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    v_r_1 = p_storeBuildScopeTree_storeBuildScopeTree(&[], &[v_storeKeys.clone(), crate::lit!("internals"), v_store.clone(), (if truthy(&V::Bool(strict_eq(&v_op, &crate::lit!("set")))) { proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_195, vec![], "") } else { V::Undef }), proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_196, vec![], "")])?;
    v_storeBuild = v_r_1.clone();
    if truthy(&V::Bool(truthy(&member(&v_storeBuild, &crate::lit!("incomplete"))?))) {
        return Ok(v_store.clone());
    } else {
        if truthy(&V::Bool(truthy(&member(&v_storeKeys, &crate::lit!("size"))?))) {
            v_r_2 = p_UIStore_addNestKey(&[], &[crate::lit!("children"), v_storeKeys.clone()])?;
            v_t_5 = v_r_2.clone();
        } else {
            if truthy(&V::Bool(strict_eq(&kind_of(&v_storeKeys), &crate::lit!("list")))) {
                v_port_3 = adapters::port("immutable.List", &[v_storeKeys.clone()], "List")?;
                v_t_4 = v_port_3.clone();
            } else {
                v_t_4 = v_storeKeys.clone();
            }
            v_t_5 = v_t_4.clone();
        }
        v_port_6 = adapters::port("immutable.push", &[v_t_5.clone(), crate::lit!("self")], "")?;
        v_r_7 = p_updateStoreScope_updateStoreScope(&[], &[member(&v_storeBuild, &crate::lit!("store"))?, crate::lit!("internals"), v_port_6.clone(), v_newValue.clone()])?;
        return Ok(v_r_7.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// scopeUpdaterInternals_scopeUpdaterInternals2_lambda_190 (packages/react/src/storeScopeUpdater/scopeUpdaterInternals.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterInternals.ts:40#scopeUpdaterInternals_scopeUpdaterInternals2_lambda_190
pub fn p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_190(bound: &[V], args: &[V]) -> R {
    let mut v_key = arg(args, 0);
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&type_of(&v_key), &crate::lit!("number")))) {
        v_port_1 = adapters::port("immutable.List", &[], "List")?;
        v_t_3 = v_port_1.clone();
    } else {
        v_port_2 = adapters::port("immutable.Map", &[], "Map")?;
        v_t_3 = v_port_2.clone();
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// scopeUpdaterInternals_scopeUpdaterInternals2_lambda_191 (packages/react/src/storeScopeUpdater/scopeUpdaterInternals.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterInternals.ts:41#scopeUpdaterInternals_scopeUpdaterInternals2_lambda_191
pub fn p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_191(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.Map", &[], "Map")?;
    v_port_2 = adapters::port("immutable.Map", &[obj(vec![("self", v_port_1.clone())])], "Map")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// scopeUpdaterInternals_scopeUpdaterInternals_lambda_195 (packages/react/src/storeScopeUpdater/scopeUpdaterInternals.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterInternals.ts:15#scopeUpdaterInternals_scopeUpdaterInternals_lambda_195
pub fn p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_195(bound: &[V], args: &[V]) -> R {
    let mut v_key = arg(args, 0);
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&type_of(&v_key), &crate::lit!("number")))) {
        v_port_1 = adapters::port("immutable.List", &[], "List")?;
        v_t_3 = v_port_1.clone();
    } else {
        v_port_2 = adapters::port("immutable.Map", &[], "Map")?;
        v_t_3 = v_port_2.clone();
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// scopeUpdaterInternals_scopeUpdaterInternals_lambda_196 (packages/react/src/storeScopeUpdater/scopeUpdaterInternals.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterInternals.ts:16#scopeUpdaterInternals_scopeUpdaterInternals_lambda_196
pub fn p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_196(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.Map", &[], "Map")?;
    v_port_2 = adapters::port("immutable.Map", &[obj(vec![("self", v_port_1.clone())])], "Map")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// scopeUpdaterValidity (packages/react/src/storeScopeUpdater/scopeUpdaterValidity.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterValidity.ts:6#scopeUpdaterValidity
pub fn p_scopeUpdaterValidity_scopeUpdaterValidity(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let mut v_storeKeys = arg(args, 1);
    let mut v_newValue = arg(args, 2);
    let mut v_op = arg(args, 3);
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_r_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_t_24: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_t_23: V = V::Undef;
    let mut v_t_20: V = V::Undef;
    let mut v_t_21: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_t_28: V = V::Undef;
    let mut v_t_27: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_r_29: V = V::Undef;
    let mut v_t_32: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_t_31: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_r_34: V = V::Undef;
    let mut v_r_35: V = V::Undef;
    let mut v_t_38: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_t_37: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_r_40: V = V::Undef;
    v_r_1 = p_storeBuildScopeTree_storeBuildScopeTree(&[], &[v_storeKeys.clone(), crate::lit!("validity"), v_store.clone(), (if truthy(&{ let t = V::Bool(strict_eq(&v_op, &crate::lit!("set"))); if truthy(&t) { t } else { is_undefined(&v_newValue) } }) { proc_value(p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_197, vec![], "") } else { V::Undef }), proc_value(p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_198, vec![], "")])?;
    v_store = member(&v_r_1, &crate::lit!("store"))?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_op, &crate::lit!("delete"))); if truthy(&t) { t } else { is_undefined(&v_newValue) } }) {
        if truthy(&V::Bool(truthy(&member(&v_storeKeys, &crate::lit!("size"))?))) {
            v_r_2 = p_UIStore_addNestKey(&[], &[crate::lit!("children"), v_storeKeys.clone()])?;
            v_t_5 = v_r_2.clone();
        } else {
            if truthy(&V::Bool(strict_eq(&kind_of(&v_storeKeys), &crate::lit!("list")))) {
                v_port_3 = adapters::port("immutable.List", &[v_storeKeys.clone()], "List")?;
                v_t_4 = v_port_3.clone();
            } else {
                v_t_4 = v_storeKeys.clone();
            }
            v_t_5 = v_t_4.clone();
        }
        v_r_6 = p_UIStore_prependKey(&[], &[v_t_5.clone(), crate::lit!("validity")])?;
        v_port_7 = adapters::port("immutable.push", &[v_r_6.clone(), crate::lit!("valid")], "")?;
        v_port_8 = adapters::port("immutable.deleteIn", &[v_store.clone(), v_port_7.clone()], "store.deleteIn")?;
        v_store = v_port_8.clone();
        if truthy(&V::Bool(truthy(&member(&v_storeKeys, &crate::lit!("size"))?))) {
            v_r_9 = p_UIStore_addNestKey(&[], &[crate::lit!("children"), v_storeKeys.clone()])?;
            v_t_12 = v_r_9.clone();
        } else {
            if truthy(&V::Bool(strict_eq(&kind_of(&v_storeKeys), &crate::lit!("list")))) {
                v_port_10 = adapters::port("immutable.List", &[v_storeKeys.clone()], "List")?;
                v_t_11 = v_port_10.clone();
            } else {
                v_t_11 = v_storeKeys.clone();
            }
            v_t_12 = v_t_11.clone();
        }
        v_r_13 = p_UIStore_prependKey(&[], &[v_t_12.clone(), crate::lit!("validity")])?;
        v_port_14 = adapters::port("immutable.push", &[v_r_13.clone(), crate::lit!("errors")], "")?;
        v_port_15 = adapters::port("immutable.deleteIn", &[v_store.clone(), v_port_14.clone()], "store.deleteIn")?;
        v_store = v_port_15.clone();
    } else {
        if truthy(&not(&V::Bool(truthy(&member(&v_store, &crate::lit!("validity"))?)))) {
            v_port_16 = adapters::port("immutable.Map", &[], "Map")?;
            v_port_17 = adapters::port("immutable.set", &[v_store.clone(), crate::lit!("validity"), v_port_16.clone()], "store.set")?;
            v_store = v_port_17.clone();
        }
        if truthy(&V::Bool(strict_eq(&type_of(&v_newValue), &crate::lit!("boolean")))) {
            v_t_24 = v_newValue.clone();
        } else {
            v_port_18 = adapters::port("immutable.Map.isMap", &[v_newValue.clone()], "Map.isMap")?;
            if truthy(&V::Bool(truthy(&v_port_18))) {
                v_port_19 = adapters::port("immutable.get", &[v_newValue.clone(), crate::lit!("valid")], "newValue.get")?;
                v_t_23 = v_port_19.clone();
            } else {
                v_t_20 = V::Bool(strict_eq(&type_of(&v_newValue), &crate::lit!("object")));
                v_t_21 = (if truthy(&v_t_20) { v_newValue.clone() } else { v_t_20.clone() });
                v_t_22 = (if truthy(&V::Bool(truthy(&v_t_21))) { V::Bool(strict_eq(&type_of(&member(&v_newValue, &crate::lit!("valid"))?), &crate::lit!("boolean"))) } else { v_t_21.clone() });
                v_t_23 = (if truthy(&V::Bool(truthy(&v_t_22))) { member(&v_newValue, &crate::lit!("valid"))? } else { v_t_22.clone() });
            }
            v_t_24 = v_t_23.clone();
        }
        v_valid = v_t_24.clone();
        v_port_25 = adapters::port("immutable.Map.isMap", &[v_newValue.clone()], "Map.isMap")?;
        if truthy(&V::Bool(truthy(&v_port_25))) {
            v_port_26 = adapters::port("immutable.get", &[v_newValue.clone(), crate::lit!("errors")], "newValue.get")?;
            v_t_28 = v_port_26.clone();
        } else {
            v_t_27 = V::Bool(strict_eq(&type_of(&v_newValue), &crate::lit!("object")));
            v_t_28 = (if truthy(&V::Bool(truthy(&(if truthy(&v_t_27) { v_newValue.clone() } else { v_t_27.clone() })))) { member(&v_newValue, &crate::lit!("errors"))? } else { V::Undef });
        }
        v_errors = v_t_28.clone();
        if truthy(&V::Bool(truthy(&member(&v_storeKeys, &crate::lit!("size"))?))) {
            v_r_29 = p_UIStore_addNestKey(&[], &[crate::lit!("children"), v_storeKeys.clone()])?;
            v_t_32 = v_r_29.clone();
        } else {
            if truthy(&V::Bool(strict_eq(&kind_of(&v_storeKeys), &crate::lit!("list")))) {
                v_port_30 = adapters::port("immutable.List", &[v_storeKeys.clone()], "List")?;
                v_t_31 = v_port_30.clone();
            } else {
                v_t_31 = v_storeKeys.clone();
            }
            v_t_32 = v_t_31.clone();
        }
        v_port_33 = adapters::port("immutable.push", &[v_t_32.clone(), crate::lit!("valid")], "")?;
        v_r_34 = p_updateStoreScope_updateStoreScope(&[], &[v_store.clone(), crate::lit!("validity"), v_port_33.clone(), V::Bool(truthy(&v_valid))])?;
        v_store = v_r_34.clone();
        if truthy(&V::Bool(truthy(&member(&v_storeKeys, &crate::lit!("size"))?))) {
            v_r_35 = p_UIStore_addNestKey(&[], &[crate::lit!("children"), v_storeKeys.clone()])?;
            v_t_38 = v_r_35.clone();
        } else {
            if truthy(&V::Bool(strict_eq(&kind_of(&v_storeKeys), &crate::lit!("list")))) {
                v_port_36 = adapters::port("immutable.List", &[v_storeKeys.clone()], "List")?;
                v_t_37 = v_port_36.clone();
            } else {
                v_t_37 = v_storeKeys.clone();
            }
            v_t_38 = v_t_37.clone();
        }
        v_port_39 = adapters::port("immutable.push", &[v_t_38.clone(), crate::lit!("errors")], "")?;
        v_r_40 = p_updateStoreScope_updateStoreScope(&[], &[v_store.clone(), crate::lit!("validity"), v_port_39.clone(), (if truthy(&V::Bool(truthy(&v_errors))) { v_errors.clone() } else { V::Null })])?;
        v_store = v_r_40.clone();
    }
    return Ok(v_store.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// scopeUpdaterValidity_scopeUpdaterValidity_lambda_197 (packages/react/src/storeScopeUpdater/scopeUpdaterValidity.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterValidity.ts:13#scopeUpdaterValidity_scopeUpdaterValidity_lambda_197
pub fn p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_197(bound: &[V], args: &[V]) -> R {
    let mut v_key = arg(args, 0);
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&type_of(&v_key), &crate::lit!("number")))) {
        v_port_1 = adapters::port("immutable.List", &[], "List")?;
        v_t_3 = v_port_1.clone();
    } else {
        v_port_2 = adapters::port("immutable.Map", &[], "Map")?;
        v_t_3 = v_port_2.clone();
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// scopeUpdaterValidity_scopeUpdaterValidity_lambda_198 (packages/react/src/storeScopeUpdater/scopeUpdaterValidity.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterValidity.ts:14#scopeUpdaterValidity_scopeUpdaterValidity_lambda_198
pub fn p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_198(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.Map", &[obj(vec![])], "Map")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeBuildScopeTree (packages/react/src/storeBuildScopeTree/storeBuildScopeTree.ts)
/// @origin @ui-schema/react@0.0.0/storeBuildScopeTree/storeBuildScopeTree.ts:6#storeBuildScopeTree
pub fn p_storeBuildScopeTree_storeBuildScopeTree(bound: &[V], args: &[V]) -> R {
    let mut v_storeKeys = arg(args, 0);
    let mut v_scope = arg(args, 1);
    let mut v_store = arg(args, 2);
    let mut v_onMiss = arg(args, 3);
    let mut v_onMissWrapper = arg(args, 4);
    let mut v_port_1: V = V::Undef;
    let mut v_root: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_nextScopeRoot: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_store.clone(), v_scope.clone()], "store.get")?;
    v_root = v_port_1.clone();
    v_t_2 = not(&V::Bool(truthy(&v_root)));
    if truthy(&{ let t = v_t_2.clone(); if truthy(&t) { V::Bool(truthy(&v_onMissWrapper)) } else { t } }) {
        v_called_3 = call_text(&v_onMissWrapper, &[], "onMissWrapper")?;
        v_root = v_called_3.clone();
    }
    if truthy(&V::Bool(truthy(&v_onMissWrapper))) {
        v_r_4 = p_buildScopeTree_buildScopeTree(&[], &[v_storeKeys.clone(), v_root.clone(), v_onMiss.clone(), v_onMissWrapper.clone()])?;
        v_t_6 = v_r_4.clone();
    } else {
        v_r_5 = p_buildTree_buildTree(&[], &[v_storeKeys.clone(), v_root.clone(), v_onMiss.clone()])?;
        v_t_6 = v_r_5.clone();
    }
    v_nextScopeRoot = v_t_6.clone();
    if truthy(&V::Bool(truthy(&member(&v_nextScopeRoot, &crate::lit!("incomplete"))?))) {
        return Ok(obj(vec![("store", v_store.clone()), ("incomplete", V::Bool(true))]));
    } else {
        v_port_7 = adapters::port("immutable.set", &[v_store.clone(), v_scope.clone(), member(&v_nextScopeRoot, &crate::lit!("root"))?], "store.set")?;
        v_store = v_port_7.clone();
        return Ok(obj(vec![("store", v_store.clone()), ("incomplete", V::Bool(false))]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// updateStoreScope (packages/react/src/storeScopeUpdater/updateStoreScope.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/updateStoreScope.ts:3#updateStoreScope
pub fn p_updateStoreScope_updateStoreScope(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let mut v_scope = arg(args, 1);
    let mut v_storeKeys = arg(args, 2);
    let mut v_newValue = arg(args, 3);
    let mut v_r_2: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    if truthy(&V::Bool(truthy(&member(&v_storeKeys, &crate::lit!("size"))?))) {
        v_r_2 = p_UIStore_prependKey(&[], &[v_storeKeys.clone(), v_scope.clone()])?;
        v_t_3 = v_r_2.clone();
    } else {
        v_t_3 = arr(vec![v_scope.clone()]);
    }
    v_called_1 = method_call(&v_store, &crate::lit!("setIn"), &[v_t_3.clone(), v_newValue.clone()], false, false, "store.setIn")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// buildScopeTree (packages/react/src/storeBuildScopeTree/buildScopeTree.ts)
/// @origin @ui-schema/react@0.0.0/storeBuildScopeTree/buildScopeTree.ts:4#buildScopeTree
pub fn p_buildScopeTree_buildScopeTree(bound: &[V], args: &[V]) -> R {
    let mut v_storeKeys = arg(args, 0);
    let mut v_root = arg(args, 1);
    let mut v_onMiss = arg(args, 2);
    let mut v_onMissWrapper = arg(args, 3);
    let mut v_current: V = V::Undef;
    let mut v_path: V = V::Undef;
    let mut v_incomplete: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_key: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_called_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_called_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    v_current = v_root.clone();
    v_path = arr(vec![]);
    v_incomplete = V::Bool(false);
    v_port_1 = adapters::port("js.iterator", &[v_storeKeys.clone()], "storeKeys")?;
    while truthy(&V::Bool(true)) {
        v_port_2 = adapters::port("js.next", &[v_port_1.clone()], "")?;
        if truthy(&member(&v_port_2, &crate::lit!("done"))?) {
        } else {
            v_key = member(&v_port_2, &crate::lit!("value"))?;
            if truthy(&not(&V::Bool(truthy(&v_current)))) {
                v_called_3 = call_text(&v_onMissWrapper, &[], "onMissWrapper")?;
                v_current = v_called_3.clone();
                if truthy(&V::Bool(truthy(&v_root))) {
                    v_port_4 = adapters::port("immutable.setIn", &[v_root.clone(), v_path.clone(), v_current.clone()], "root.setIn")?;
                    v_t_5 = v_port_4.clone();
                } else {
                    v_t_5 = v_current.clone();
                }
                v_root = v_t_5.clone();
            }
            v_called_6 = method_call(&v_path, &crate::lit!("push"), &[crate::lit!("children")], false, false, "path.push")?;
            v_port_7 = adapters::port("immutable.get", &[v_current.clone(), crate::lit!("children")], "current.get")?;
            v_current = v_port_7.clone();
            if truthy(&V::Bool(strict_eq(&type_of(&v_key), &crate::lit!("number")))) {
                v_t_9 = not(&V::Bool(truthy(&v_current)));
                if truthy(&not(&v_t_9)) {
                    v_port_8 = adapters::port("immutable.List.isList", &[v_current.clone()], "List.isList")?;
                    v_t_9 = not(&V::Bool(truthy(&v_port_8)));
                }
                if truthy(&V::Bool(truthy(&v_t_9))) {
                    if truthy(&not(&V::Bool(truthy(&v_onMiss)))) {
                        v_incomplete = V::Bool(true);
                    } else {
                        v_called_10 = call_text(&v_onMiss, &[v_key.clone()], "onMiss")?;
                        v_current = v_called_10.clone();
                        v_port_11 = adapters::port("immutable.setIn", &[v_root.clone(), v_path.clone(), v_current.clone()], "")?;
                        v_root = v_port_11.clone();
                        v_called_16 = method_call(&v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?;
                        v_port_17 = adapters::port("immutable.get", &[v_current.clone(), v_key.clone()], "current.get")?;
                        v_current = v_port_17.clone();
                        continue;
                    }
                } else {
                    v_called_16 = method_call(&v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?;
                    v_port_17 = adapters::port("immutable.get", &[v_current.clone(), v_key.clone()], "current.get")?;
                    v_current = v_port_17.clone();
                    continue;
                }
            } else {
                v_t_13 = not(&V::Bool(truthy(&v_current)));
                if truthy(&not(&v_t_13)) {
                    v_port_12 = adapters::port("immutable.Map.isMap", &[v_current.clone()], "Map.isMap")?;
                    v_t_13 = not(&V::Bool(truthy(&v_port_12)));
                }
                if truthy(&V::Bool(truthy(&v_t_13))) {
                    if truthy(&not(&V::Bool(truthy(&v_onMiss)))) {
                        v_incomplete = V::Bool(true);
                    } else {
                        v_called_14 = call_text(&v_onMiss, &[v_key.clone()], "onMiss")?;
                        v_current = v_called_14.clone();
                        v_port_15 = adapters::port("immutable.setIn", &[v_root.clone(), v_path.clone(), v_current.clone()], "")?;
                        v_root = v_port_15.clone();
                        v_called_16 = method_call(&v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?;
                        v_port_17 = adapters::port("immutable.get", &[v_current.clone(), v_key.clone()], "current.get")?;
                        v_current = v_port_17.clone();
                        continue;
                    }
                } else {
                    v_called_16 = method_call(&v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?;
                    v_port_17 = adapters::port("immutable.get", &[v_current.clone(), v_key.clone()], "current.get")?;
                    v_current = v_port_17.clone();
                    continue;
                }
            }
        }
        break;
    }
    return Ok(obj(vec![("root", v_root.clone()), ("incomplete", v_incomplete.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// buildTree (packages/react/src/storeBuildScopeTree/buildTree.ts)
/// @origin @ui-schema/react@0.0.0/storeBuildScopeTree/buildTree.ts:4#buildTree
pub fn p_buildTree_buildTree(bound: &[V], args: &[V]) -> R {
    let mut v_storeKeys = arg(args, 0);
    let mut v_root = arg(args, 1);
    let mut v_onMiss = arg(args, 2);
    let mut v_current: V = V::Undef;
    let mut v_path: V = V::Undef;
    let mut v_incomplete: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_key: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    v_current = v_root.clone();
    v_path = arr(vec![]);
    v_incomplete = V::Bool(false);
    v_port_1 = adapters::port("js.iterator", &[v_storeKeys.clone()], "storeKeys")?;
    while truthy(&V::Bool(true)) {
        v_port_2 = adapters::port("js.next", &[v_port_1.clone()], "")?;
        if truthy(&member(&v_port_2, &crate::lit!("done"))?) {
        } else {
            v_key = member(&v_port_2, &crate::lit!("value"))?;
            if truthy(&V::Bool(strict_eq(&type_of(&v_key), &crate::lit!("number")))) {
                v_t_4 = not(&V::Bool(truthy(&v_current)));
                if truthy(&not(&v_t_4)) {
                    v_port_3 = adapters::port("immutable.List.isList", &[v_current.clone()], "List.isList")?;
                    v_t_4 = not(&V::Bool(truthy(&v_port_3)));
                }
                if truthy(&V::Bool(truthy(&v_t_4))) {
                    if truthy(&not(&V::Bool(truthy(&v_onMiss)))) {
                        v_incomplete = V::Bool(true);
                    } else {
                        v_called_5 = call_text(&v_onMiss, &[v_key.clone()], "onMiss")?;
                        v_current = v_called_5.clone();
                        if truthy(&V::Bool(truthy(&v_root))) {
                            v_port_6 = adapters::port("immutable.setIn", &[v_root.clone(), v_path.clone(), v_current.clone()], "root.setIn")?;
                            v_t_7 = v_port_6.clone();
                        } else {
                            v_t_7 = v_current.clone();
                        }
                        v_root = v_t_7.clone();
                        v_called_13 = method_call(&v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?;
                        v_port_14 = adapters::port("immutable.get", &[v_current.clone(), v_key.clone()], "current.get")?;
                        v_current = v_port_14.clone();
                        continue;
                    }
                } else {
                    v_called_13 = method_call(&v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?;
                    v_port_14 = adapters::port("immutable.get", &[v_current.clone(), v_key.clone()], "current.get")?;
                    v_current = v_port_14.clone();
                    continue;
                }
            } else {
                v_t_9 = not(&V::Bool(truthy(&v_current)));
                if truthy(&not(&v_t_9)) {
                    v_port_8 = adapters::port("immutable.Map.isMap", &[v_current.clone()], "Map.isMap")?;
                    v_t_9 = not(&V::Bool(truthy(&v_port_8)));
                }
                if truthy(&V::Bool(truthy(&v_t_9))) {
                    if truthy(&not(&V::Bool(truthy(&v_onMiss)))) {
                        v_incomplete = V::Bool(true);
                    } else {
                        v_called_10 = call_text(&v_onMiss, &[v_key.clone()], "onMiss")?;
                        v_current = v_called_10.clone();
                        if truthy(&V::Bool(truthy(&v_root))) {
                            v_port_11 = adapters::port("immutable.setIn", &[v_root.clone(), v_path.clone(), v_current.clone()], "root.setIn")?;
                            v_t_12 = v_port_11.clone();
                        } else {
                            v_t_12 = v_current.clone();
                        }
                        v_root = v_t_12.clone();
                        v_called_13 = method_call(&v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?;
                        v_port_14 = adapters::port("immutable.get", &[v_current.clone(), v_key.clone()], "current.get")?;
                        v_current = v_port_14.clone();
                        continue;
                    }
                } else {
                    v_called_13 = method_call(&v_path, &crate::lit!("push"), &[v_key.clone()], false, false, "path.push")?;
                    v_port_14 = adapters::port("immutable.get", &[v_current.clone(), v_key.clone()], "current.get")?;
                    v_current = v_port_14.clone();
                    continue;
                }
            }
        }
        break;
    }
    return Ok(obj(vec![("root", v_root.clone()), ("incomplete", v_incomplete.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isInvalid (packages/react/src/isInvalid/isInvalid.ts)
/// @origin @ui-schema/react@0.0.0/isInvalid/isInvalid.ts:38#isInvalid
pub fn p_isInvalid_isInvalid(bound: &[V], args: &[V]) -> R {
    let mut v_validity = arg(args, 0);
    let mut v_count_ = arg(args, 1);
    let mut v_r_1: V = V::Undef;
    if truthy(&is_undefined(&v_count_)) {
        v_count_ = V::Bool(false);
    }
    v_r_1 = p_isInvalid_searchRecursive(&[], &[v_validity.clone(), v_count_.clone()])?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// searchRecursive (packages/react/src/isInvalid/isInvalid.ts)
/// @origin @ui-schema/react@0.0.0/isInvalid/isInvalid.ts:4#searchRecursive
pub fn p_isInvalid_searchRecursive(bound: &[V], args: &[V]) -> R {
    let mut v_immutable = arg(args, 0);
    let mut v_count_ = arg(args, 1);
    let mut v_found: V = V::Undef;
    let mut v_further: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    if truthy(&not(&V::Bool(truthy(&v_immutable)))) {
        return Ok(n(0.0_f64));
    } else {
        v_found = n(0.0_f64);
        v_further = arr(vec![v_immutable.clone()]);
        while truthy(&V::Bool(true)) {
            if truthy(&not(&V::Bool(truthy(&length_of(&v_further))))) {
            } else {
                v_called_1 = method_call(&v_further, &crate::lit!("pop"), &[], false, false, "further.pop")?;
                v_value = v_called_1.clone();
                if truthy(&not(&V::Bool(truthy(&v_value)))) {
                    continue;
                } else {
                    v_port_2 = adapters::port("immutable.get", &[v_value.clone(), crate::lit!("valid")], "value.get")?;
                    if truthy(&V::Bool(strict_eq(&v_port_2, &V::Bool(false)))) {
                        v_found = increment(&to_numeric(&v_found)?)?;
                        if truthy(&not(&V::Bool(truthy(&v_count_)))) {
                        } else {
                            v_port_3 = adapters::port("immutable.get", &[v_value.clone(), crate::lit!("children")], "value.get")?;
                            v_children = v_port_3.clone();
                            v_port_4 = adapters::port("immutable.Map.isMap", &[v_children.clone()], "Map.isMap")?;
                            v_t_6 = v_port_4.clone();
                            if truthy(&not(&V::Bool(truthy(&v_t_6)))) {
                                v_port_5 = adapters::port("immutable.List.isList", &[v_children.clone()], "List.isList")?;
                                v_t_6 = v_port_5.clone();
                            }
                            if truthy(&V::Bool(truthy(&v_t_6))) {
                                v_port_8 = adapters::port("immutable.values", &[v_children.clone()], "children.values")?;
                                v_port_9 = adapters::port("js.Array.from", &[v_port_8.clone()], "Array.from")?;
                                v_called_7 = method_call(&v_further, &crate::lit!("concat"), &[v_port_9.clone()], false, false, "further.concat")?;
                                v_further = v_called_7.clone();
                            }
                            continue;
                        }
                    } else {
                        v_port_3 = adapters::port("immutable.get", &[v_value.clone(), crate::lit!("children")], "value.get")?;
                        v_children = v_port_3.clone();
                        v_port_4 = adapters::port("immutable.Map.isMap", &[v_children.clone()], "Map.isMap")?;
                        v_t_6 = v_port_4.clone();
                        if truthy(&not(&V::Bool(truthy(&v_t_6)))) {
                            v_port_5 = adapters::port("immutable.List.isList", &[v_children.clone()], "List.isList")?;
                            v_t_6 = v_port_5.clone();
                        }
                        if truthy(&V::Bool(truthy(&v_t_6))) {
                            v_port_8 = adapters::port("immutable.values", &[v_children.clone()], "children.values")?;
                            v_port_9 = adapters::port("js.Array.from", &[v_port_8.clone()], "Array.from")?;
                            v_called_7 = method_call(&v_further, &crate::lit!("concat"), &[v_port_9.clone()], false, false, "further.concat")?;
                            v_further = v_called_7.clone();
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

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "UIMeta_UIMetaProvider" => Some((p_UIMeta_UIMetaProvider as ProcFn, &["arg_0"])),
        "UIMeta_UIMetaProvider_lambda_5" => Some((p_UIMeta_UIMetaProvider_lambda_5 as ProcFn, &["props"])),
        "UIMeta_UIMetaContextObj_value" => Some((p_UIMeta_UIMetaContextObj_value as ProcFn, &[])),
        "UIMeta_useUIMeta" => Some((p_UIMeta_useUIMeta as ProcFn, &[])),
        "UIMeta_UIMetaContextObj_value_lambda_8" => Some((p_UIMeta_UIMetaContextObj_value_lambda_8 as ProcFn, &["text"])),
        "UIMeta_UIMetaContextObj_value_lambda_9" => Some((p_UIMeta_UIMetaContextObj_value_lambda_9 as ProcFn, &["arg_0"])),
        "UIStoreProvider_UIStoreProvider" => Some((p_UIStoreProvider_UIStoreProvider as ProcFn, &["arg_0"])),
        "UIStoreProvider_UIStoreProvider_lambda_6" => Some((p_UIStoreProvider_UIStoreProvider_lambda_6 as ProcFn, &["showValidity", "store"])),
        "UIStoreProvider_UIStoreContextObj_value" => Some((p_UIStoreProvider_UIStoreContextObj_value as ProcFn, &[])),
        "UIStoreProvider_UIConfigProvider" => Some((p_UIStoreProvider_UIConfigProvider as ProcFn, &["arg_0"])),
        "UIStoreProvider_useUIConfig" => Some((p_UIStoreProvider_useUIConfig as ProcFn, &[])),
        "UIStoreProvider_useUIStore" => Some((p_UIStoreProvider_useUIStore as ProcFn, &[])),
        "UIStoreProvider_UIConfigProvider_lambda_46" => Some((p_UIStoreProvider_UIConfigProvider_lambda_46 as ProcFn, &["props"])),
        "UIStoreProvider_UIConfigContextObj_value" => Some((p_UIStoreProvider_UIConfigContextObj_value as ProcFn, &[])),
        "WidgetEngine_WidgetEngine" => Some((p_WidgetEngine_WidgetEngine as ProcFn, &["props"])),
        "WidgetEngine_isRootProps" => Some((p_WidgetEngine_isRootProps as ProcFn, &["props"])),
        "UIStore_createStore" => Some((p_UIStore_createStore as ProcFn, &["values"])),
        "UIStore_UIStore_value" => Some((p_UIStore_UIStore_value as ProcFn, &[])),
        "UIStore_UIStore_value_lambda_48" => Some((p_UIStore_UIStore_value_lambda_48 as ProcFn, &["this"])),
        "UIStore_UIStore_value_lambda_49" => Some((p_UIStore_UIStore_value_lambda_49 as ProcFn, &["this"])),
        "UIStore_UIStore_value_lambda_50" => Some((p_UIStore_UIStore_value_lambda_50 as ProcFn, &["this"])),
        "UIStore_UIStore_value_lambda_51" => Some((p_UIStore_UIStore_value_lambda_51 as ProcFn, &["this"])),
        "UIStore_UIStore_value_lambda_52" => Some((p_UIStore_UIStore_value_lambda_52 as ProcFn, &["this", "storeKeys"])),
        "UIStore_UIStore_value_lambda_53" => Some((p_UIStore_UIStore_value_lambda_53 as ProcFn, &["this", "storeKeys"])),
        "UIStore_addNestKey" => Some((p_UIStore_addNestKey as ProcFn, &["storeKeysNestedKey", "storeKeys"])),
        "UIStore_addNestKey_lambda_188" => Some((p_UIStore_addNestKey_lambda_188 as ProcFn, &["nk", "sk", "i", "maxI", "storeKeysNestedKey"])),
        "UIStore_prependKey" => Some((p_UIStore_prependKey as ProcFn, &["storeKeys", "key"])),
        "UIStore_shouldDeleteOnEmpty" => Some((p_UIStore_shouldDeleteOnEmpty as ProcFn, &["value", "force", "type"])),
        "NextPlugin_useNext" => Some((p_NextPlugin_useNext as ProcFn, &["WidgetRenderer", "widgetPlugins"])),
        "NextPlugin_NextPluginMemo_value" => Some((p_NextPlugin_NextPluginMemo_value as ProcFn, &[])),
        "NextPlugin_useNext_lambda_7" => Some((p_NextPlugin_useNext_lambda_7 as ProcFn, &["WidgetRenderer", "widgetPlugins"])),
        "NextPlugin_NextPlugin" => Some((p_NextPlugin_NextPlugin as ProcFn, &["props"])),
        "NextPlugin_makeNext" => Some((p_NextPlugin_makeNext as ProcFn, &["WidgetRenderer", "widgetPlugins"])),
        "NextPlugin_makeNext_lambda_118" => Some((p_NextPlugin_makeNext_lambda_118 as ProcFn, &["i"])),
        "NextPlugin_makeNext_lambda_119" => Some((p_NextPlugin_makeNext_lambda_119 as ProcFn, &["props", "Next", "NextNextComponent"])),
        "NextPlugin_makeNext_lambda_120" => Some((p_NextPlugin_makeNext_lambda_120 as ProcFn, &[])),
        "useMemoObject_useMemoObject" => Some((p_useMemoObject_useMemoObject as ProcFn, &["currentObject"])),
        "DefaultHandler_DefaultHandler" => Some((p_DefaultHandler_DefaultHandler as ProcFn, &["props"])),
        "DefaultHandler_DefaultHandler_lambda_15" => Some((p_DefaultHandler_DefaultHandler_lambda_15 as ProcFn, &["defaultHandled", "defaultVal", "valRef", "onChange", "storeKeys"])),
        "DefaultHandler_DefaultHandler_lambda_15_lambda_58" => Some((p_DefaultHandler_DefaultHandler_lambda_15_lambda_58 as ProcFn, &["arg_0", "defaultVal"])),
        "DefaultHandler_DefaultHandler_lambda_15_lambda_59" => Some((p_DefaultHandler_DefaultHandler_lambda_15_lambda_59 as ProcFn, &["arg_0"])),
        "SchemaPluginsAdapter_schemaPluginsAdapterBuilder" => Some((p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder as ProcFn, &["schemaPlugins"])),
        "SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_16" => Some((p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_16 as ProcFn, &["arg_0", "schemaPlugins"])),
        "SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_16_lambda_60" => Some((p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_16_lambda_60 as ProcFn, &["schemaPlugins", "resource", "props"])),
        "ValidityReporter_ValidityReporter" => Some((p_ValidityReporter_ValidityReporter as ProcFn, &["props"])),
        "ValidityReporter_ValidityReporter_lambda_20" => Some((p_ValidityReporter_ValidityReporter_lambda_20 as ProcFn, &["onChange", "storeKeys", "realValid", "errorsRef"])),
        "ValidityReporter_ValidityReporter_lambda_21" => Some((p_ValidityReporter_ValidityReporter_lambda_21 as ProcFn, &["onChange", "storeKeys"])),
        "ValidityReporter_ValidityReporter_lambda_21_lambda_61" => Some((p_ValidityReporter_ValidityReporter_lambda_21_lambda_61 as ProcFn, &["onChange", "storeKeys"])),
        "UIStoreActionsProvider_UIStoreActionsProvider" => Some((p_UIStoreActionsProvider_UIStoreActionsProvider as ProcFn, &["arg_0"])),
        "UIStoreActionsProvider_useUIStoreActions" => Some((p_UIStoreActionsProvider_useUIStoreActions as ProcFn, &[])),
        "UIStoreActionsProvider_UIStoreActionsProvider_lambda_47" => Some((p_UIStoreActionsProvider_UIStoreActionsProvider_lambda_47 as ProcFn, &["onChange"])),
        "UIStoreActionsProvider_UIStoreActionsContextObj_value" => Some((p_UIStoreActionsProvider_UIStoreActionsContextObj_value as ProcFn, &[])),
        "useImmutable_useImmutable" => Some((p_useImmutable_useImmutable as ProcFn, &["value"])),
        "WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_static_getDerivedStateFromError" => Some((p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_static_getDerivedStateFromError as ProcFn, &["error_"])),
        "WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_componentDidCatch" => Some((p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_componentDidCatch as ProcFn, &["this", "error_", "info"])),
        "WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_render" => Some((p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_render as ProcFn, &["this"])),
        "WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_init" => Some((p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_init as ProcFn, &["this"])),
        "storeUpdater_storeUpdater_value" => Some((p_storeUpdater_storeUpdater_value as ProcFn, &[])),
        "storeUpdater_createActionsReducer" => Some((p_storeUpdater_createActionsReducer as ProcFn, &["handlersMap"])),
        "storeUpdater_storeActionHandlersMap_value" => Some((p_storeUpdater_storeActionHandlersMap_value as ProcFn, &[])),
        "storeUpdater_createActionsReducer_lambda_111" => Some((p_storeUpdater_createActionsReducer_lambda_111 as ProcFn, &["actions", "handlersMap"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_112" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_112 as ProcFn, &["store", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_113" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_113 as ProcFn, &["store", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_114" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_114 as ProcFn, &["store", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_115" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_115 as ProcFn, &["store", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_116" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_116 as ProcFn, &["store", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_117" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_117 as ProcFn, &["store", "action"])),
        "storeUpdater_createActionsReducer_lambda_111_lambda_147" => Some((p_storeUpdater_createActionsReducer_lambda_111_lambda_147 as ProcFn, &["oldStore", "handlersMap", "scope_1"])),
        "storeUpdater_getScopedData" => Some((p_storeUpdater_getScopedData as ProcFn, &["store", "scopes", "storeKeys"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_112_lambda_148" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_112_lambda_148 as ProcFn, &["internal", "data"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_113_lambda_149" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_113_lambda_149 as ProcFn, &["internal", "action"])),
        "storeUpdater_shouldDelete" => Some((p_storeUpdater_shouldDelete as ProcFn, &["value", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_114_lambda_150" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_114_lambda_150 as ProcFn, &["value", "action"])),
        "storeUpdater_updateScopedData" => Some((p_storeUpdater_updateScopedData as ProcFn, &["store", "scopes", "storeKeys", "data", "op"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_115_lambda_151" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_115_lambda_151 as ProcFn, &["s"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_116_lambda_152" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_116_lambda_152 as ProcFn, &["s"])),
        "storeUpdater_getSelf" => Some((p_storeUpdater_getSelf as ProcFn, &["value", "selfKey"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_112_lambda_148_lambda_192" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_112_lambda_148_lambda_192 as ProcFn, &["internalInternals", "data"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_113_lambda_149_lambda_193" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_113_lambda_149_lambda_193 as ProcFn, &["internalInternals", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_114_lambda_150_lambda_194" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_114_lambda_150_lambda_194 as ProcFn, &["internalInternals", "action"])),
        "WidgetRenderer_WidgetRenderer" => Some((p_WidgetRenderer_WidgetRenderer as ProcFn, &["arg_0"])),
        "WidgetRenderer_WidgetRenderer_lambda_55" => Some((p_WidgetRenderer_WidgetRenderer_lambda_55 as ProcFn, &["onErrors", "currentErrors"])),
        "WidgetRenderer_WidgetRenderer_lambda_56" => Some((p_WidgetRenderer_WidgetRenderer_lambda_56 as ProcFn, &["isVirtual", "binding", "WidgetOverride", "widgetName", "schemaType"])),
        "VirtualWidgetRenderer_VirtualWidgetRenderer" => Some((p_VirtualWidgetRenderer_VirtualWidgetRenderer as ProcFn, &["props"])),
        "VirtualWidgetRenderer_defaultVirtualWidgets_value" => Some((p_VirtualWidgetRenderer_defaultVirtualWidgets_value as ProcFn, &[])),
        "VirtualWidgetRenderer_VirtualArrayRenderer" => Some((p_VirtualWidgetRenderer_VirtualArrayRenderer as ProcFn, &["arg_0"])),
        "VirtualWidgetRenderer_VirtualArrayRenderer_lambda_153" => Some((p_VirtualWidgetRenderer_VirtualArrayRenderer_lambda_153 as ProcFn, &["_val", "i", "items", "schema", "storeKeys", "virtualWidgets", "binding"])),
        "NoWidget_NoWidget" => Some((p_NoWidget_NoWidget as ProcFn, &["arg_0"])),
        "ObjectRenderer_ObjectRendererBase" => Some((p_ObjectRenderer_ObjectRendererBase as ProcFn, &["arg_0"])),
        "ObjectRenderer_ObjectRendererBase_lambda_66" => Some((p_ObjectRenderer_ObjectRendererBase_lambda_66 as ProcFn, &["childSchema", "childKey", "props", "schema", "storeKeys"])),
        "TranslateTitle_TranslateTitle" => Some((p_TranslateTitle_TranslateTitle as ProcFn, &["arg_0"])),
        "extractValue_extractValue" => Some((p_extractValue_extractValue as ProcFn, &["Component"])),
        "extractValue_extractValue_lambda_77" => Some((p_extractValue_extractValue_lambda_77 as ProcFn, &["p", "Component"])),
        "memo_memo" => Some((p_memo_memo as ProcFn, &["Component"])),
        "SchemaResourceProvider_useSchemaResource" => Some((p_SchemaResourceProvider_useSchemaResource as ProcFn, &[])),
        "SchemaResourceProvider_SchemaResourceContext_value" => Some((p_SchemaResourceProvider_SchemaResourceContext_value as ProcFn, &[])),
        "SchemaResourceProvider_SchemaResourceProviderBase" => Some((p_SchemaResourceProvider_SchemaResourceProviderBase as ProcFn, &["props"])),
        "SchemaResourceProvider_SchemaResourceProvider_value" => Some((p_SchemaResourceProvider_SchemaResourceProvider_value as ProcFn, &[])),
        "SchemaResourceProvider_SchemaResourceProviderBase_lambda_239" => Some((p_SchemaResourceProvider_SchemaResourceProviderBase_lambda_239 as ProcFn, &["resources", "resource", "schema"])),
        "useMemoWithObject_useMemoWithObject" => Some((p_useMemoWithObject_useMemoWithObject as ProcFn, &["factory", "dependencyObject"])),
        "Translate_Translate" => Some((p_Translate_Translate as ProcFn, &["arg_0"])),
        "getDisplayName_getDisplayName" => Some((p_getDisplayName_getDisplayName as ProcFn, &["WrappedComponent"])),
        "getValues_getValues" => Some((p_getValues_getValues as ProcFn, &["storeKeys", "store"])),
        "getValidity_getValidity" => Some((p_getValidity_getValidity as ProcFn, &["storeKeys", "validity"])),
        "scopeUpdaterValues_scopeUpdaterValues" => Some((p_scopeUpdaterValues_scopeUpdaterValues as ProcFn, &["store", "storeKeys", "newValue", "op"])),
        "scopeUpdaterValues_scopeUpdaterValues_lambda_189" => Some((p_scopeUpdaterValues_scopeUpdaterValues_lambda_189 as ProcFn, &["key"])),
        "scopeUpdaterInternals_scopeUpdaterInternals2" => Some((p_scopeUpdaterInternals_scopeUpdaterInternals2 as ProcFn, &["store", "storeKeys", "op", "updater"])),
        "scopeUpdaterInternals_scopeUpdaterInternals" => Some((p_scopeUpdaterInternals_scopeUpdaterInternals as ProcFn, &["store", "storeKeys", "newValue", "op"])),
        "scopeUpdaterInternals_scopeUpdaterInternals2_lambda_190" => Some((p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_190 as ProcFn, &["key"])),
        "scopeUpdaterInternals_scopeUpdaterInternals2_lambda_191" => Some((p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_191 as ProcFn, &[])),
        "scopeUpdaterInternals_scopeUpdaterInternals_lambda_195" => Some((p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_195 as ProcFn, &["key"])),
        "scopeUpdaterInternals_scopeUpdaterInternals_lambda_196" => Some((p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_196 as ProcFn, &[])),
        "scopeUpdaterValidity_scopeUpdaterValidity" => Some((p_scopeUpdaterValidity_scopeUpdaterValidity as ProcFn, &["store", "storeKeys", "newValue", "op"])),
        "scopeUpdaterValidity_scopeUpdaterValidity_lambda_197" => Some((p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_197 as ProcFn, &["key"])),
        "scopeUpdaterValidity_scopeUpdaterValidity_lambda_198" => Some((p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_198 as ProcFn, &[])),
        "storeBuildScopeTree_storeBuildScopeTree" => Some((p_storeBuildScopeTree_storeBuildScopeTree as ProcFn, &["storeKeys", "scope", "store", "onMiss", "onMissWrapper"])),
        "updateStoreScope_updateStoreScope" => Some((p_updateStoreScope_updateStoreScope as ProcFn, &["store", "scope", "storeKeys", "newValue"])),
        "buildScopeTree_buildScopeTree" => Some((p_buildScopeTree_buildScopeTree as ProcFn, &["storeKeys", "root", "onMiss", "onMissWrapper"])),
        "buildTree_buildTree" => Some((p_buildTree_buildTree as ProcFn, &["storeKeys", "root", "onMiss"])),
        "isInvalid_isInvalid" => Some((p_isInvalid_isInvalid as ProcFn, &["validity", "count_"])),
        "isInvalid_searchRecursive" => Some((p_isInvalid_searchRecursive as ProcFn, &["immutable", "count_"])),
        _ => None,
    }
}

/// class WidgetEngineErrorBoundary
pub fn class_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary() -> std::rc::Rc<Class> {
    thread_local! { static C: std::rc::Rc<Class> = std::rc::Rc::new(Class { id: "WidgetEngineErrorBoundary_WidgetEngineErrorBoundary", name: "WidgetEngineErrorBoundary", extends: Some("react.Component"), parent: None, super_args: None, init: Some(p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_init as ProcFn), methods: &[("componentDidCatch", p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_componentDidCatch as ProcFn), ("render", p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_render as ProcFn)], callable: false, no_super: false, statics: &[("getDerivedStateFromError", p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_static_getDerivedStateFromError as ProcFn, false)] }); }
    C.with(|c| c.clone())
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
        _ => None,
    }
}
