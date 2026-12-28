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
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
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
    v_check_1 = destructure(v_arg_0, &crate::lit!("children"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("children")])], "")?;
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

/// UIStoreProvider (packages/react/src/UIStore/UIStoreProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStoreProvider.tsx:29#UIStoreProvider
pub fn p_UIStoreProvider_UIStoreProvider(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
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
    v_check_1 = destructure(v_arg_0, &crate::lit!("children"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("store"))?;
    v_store = v_part_5.clone();
    v_port_6 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("children"), crate::lit!("showValidity"), crate::lit!("onChange"), crate::lit!("store")])], "")?;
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

/// WidgetEngine (packages/react/src/WidgetEngine/WidgetEngine.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/WidgetEngine.tsx:83#WidgetEngine
pub fn p_WidgetEngine_WidgetEngine(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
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
    v_check_14 = destructure(v_props, &crate::lit!("binding"), &crate::lit!("props"))?;
    v_part_15 = member(v_props, &crate::lit!("binding"))?;
    v_customBinding = v_part_15.clone();
    v_part_16 = member(v_props, &crate::lit!("StackWrapper"))?;
    v_StackWrapper = v_part_16.clone();
    v_part_17 = member(v_props, &crate::lit!("wrapperProps"))?;
    v_wrapperProps = v_part_17.clone();
    v_part_18 = member(v_props, &crate::lit!("isRoot"))?;
    v_isRoot = v_part_18.clone();
    v_port_19 = adapters::port("js.objectRest", &[(*v_props).clone(), arr(vec![crate::lit!("binding"), crate::lit!("StackWrapper"), crate::lit!("wrapperProps"), crate::lit!("isRoot")])], "")?;
    v_nestedProps = v_port_19.clone();
    v_schema = V::Undef;
    v_parentSchema = V::Undef;
    v_storeKeys = V::Undef;
    v_r_20 = p_WidgetEngine_isRootProps(&[], &[(*v_props).clone()])?;
    if truthy(&V::Bool(truthy(&v_r_20))) {
        v_port_21 = adapters::port("immutable.List", &[arr(vec![])], "List")?;
        v_storeKeys = v_port_21.clone();
        v_schema = member(v_props, &crate::lit!("schema"))?;
        v_parentSchema = V::Undef;
    } else {
        v_t_23 = member(v_props, &crate::lit!("storeKeys"))?;
        if truthy(&not(&V::Bool(truthy(&v_t_23)))) {
            v_port_22 = adapters::port("immutable.List", &[arr(vec![])], "List")?;
            v_t_23 = v_port_22.clone();
        }
        v_storeKeys = v_t_23.clone();
        v_schema = member(v_props, &crate::lit!("schema"))?;
        v_parentSchema = member(v_props, &crate::lit!("parentSchema"))?;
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
    v_t_29 = member(v_props, &crate::lit!("isVirtual"))?;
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
        v_t_31 = member(v_props, &crate::lit!("showValidity"))?;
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

/// applyWidgetEngine (packages/react/src/applyWidgetEngine/applyWidgetEngine.tsx)
/// @origin @ui-schema/react@0.0.0/applyWidgetEngine/applyWidgetEngine.tsx:31#applyWidgetEngine
pub fn p_applyWidgetEngine_applyWidgetEngine(bound: &[V], args: &[V]) -> R {
    let v_CustomWidget = args.get(0).unwrap_or(&V::Undef);
    let mut v_CustomStack: V = V::Undef;
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_CustomStack = proc_value(p_applyWidgetEngine_applyWidgetEngine_lambda_37, vec![(*v_CustomWidget).clone()], "CustomStack");
    v_r_1 = p_getDisplayName_getDisplayName(&[], &[(*v_CustomWidget).clone()])?;
    let _ = put(&v_CustomStack, &crate::lit!("displayName"), add(&add(&crate::lit!("ApplyWidgetEngine("), &string_of(&v_r_1)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    v_r_2 = p_memo_memo(&[], &[v_CustomStack.clone()])?;
    return Ok(v_r_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// injectWidgetEngine (packages/react/src/applyWidgetEngine/applyWidgetEngine.tsx)
/// @origin @ui-schema/react@0.0.0/applyWidgetEngine/applyWidgetEngine.tsx:47#injectWidgetEngine
pub fn p_applyWidgetEngine_injectWidgetEngine(bound: &[V], args: &[V]) -> R {
    let v_Wrapper = args.get(0).unwrap_or(&V::Undef);
    let v_CustomWidget = args.get(1).unwrap_or(&V::Undef);
    let mut v_CustomStack: V = V::Undef;
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    v_CustomStack = proc_value(p_applyWidgetEngine_injectWidgetEngine_lambda_38, vec![(*v_Wrapper).clone(), (*v_CustomWidget).clone()], "CustomStack");
    v_r_1 = p_getDisplayName_getDisplayName(&[], &[(*v_Wrapper).clone()])?;
    if truthy(&V::Bool(truthy(v_CustomWidget))) {
        v_r_2 = p_getDisplayName_getDisplayName(&[], &[(*v_CustomWidget).clone()])?;
        v_t_3 = add(&add(&crate::lit!("("), &string_of(&v_r_2)?)?, &crate::lit!(")"))?;
    } else {
        v_t_3 = crate::lit!("");
    }
    let _ = put(&v_CustomStack, &crate::lit!("displayName"), add(&add(&add(&crate::lit!("InjectWidgetEngine("), &string_of(&v_r_1)?)?, &string_of(&v_t_3)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    v_r_4 = p_memo_memo(&[], &[v_CustomStack.clone()])?;
    return Ok(v_r_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ExtractStorePlugin (made once)
/// @origin @ui-schema/react@0.0.0/ExtractStorePlugin/ExtractStorePlugin.tsx:6#ExtractStorePlugin (made once)
pub fn p_ExtractStorePlugin_ExtractStorePlugin_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ExtractStorePlugin_ExtractStorePlugin_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ExtractStorePlugin_ExtractStorePlugin_value"))?);
    } else {
        v_value_1 = p_NextPlugin_NextPluginMemo_value(&[], &[])?;
        v_r_2 = p_extractValue_extractValue(&[], &[v_value_1.clone()])?;
        let _ = put(&v_app, &crate::lit!("ExtractStorePlugin_ExtractStorePlugin_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ExtractStorePlugin_ExtractStorePlugin_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NoWidget (packages/react/src/NoWidget/NoWidget.tsx)
/// @origin @ui-schema/react@0.0.0/NoWidget/NoWidget.tsx:4#NoWidget
pub fn p_NoWidget_NoWidget(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_scope: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_widgetId: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("scope"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("scope"))?;
    v_scope = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("widgetId"))?;
    v_widgetId = v_part_3.clone();
    v_port_4 = adapters::port("framework.fragment", &[], "")?;
    v_port_5 = adapters::port("framework.element", &[v_port_4.clone(), V::Null, crate::lit!("missing-"), v_scope.clone(), (if truthy(&V::Bool(truthy(&v_widgetId))) { add(&crate::lit!("-"), &v_widgetId)? } else { crate::lit!("") })], "")?;
    return Ok(v_port_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResourceProviderBase (packages/react/src/SchemaResourceProvider/SchemaResourceProvider.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaResourceProvider/SchemaResourceProvider.tsx:28#SchemaResourceProviderBase
pub fn p_SchemaResourceProvider_SchemaResourceProviderBase(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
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
    v_check_1 = destructure(v_props, &crate::lit!("resource"), &crate::lit!("props"))?;
    v_part_2 = member(v_props, &crate::lit!("resource"))?;
    v_resource = v_part_2.clone();
    v_part_3 = member(v_props, &crate::lit!("resources"))?;
    v_resources = v_part_3.clone();
    v_part_4 = member(v_props, &crate::lit!("schema"))?;
    v_schema = v_part_4.clone();
    v_part_5 = member(v_props, &crate::lit!("children"))?;
    v_children = v_part_5.clone();
    v_port_6 = adapters::port("react.useMemo", &[proc_value(p_SchemaResourceProvider_SchemaResourceProviderBase_lambda_39, vec![v_resources.clone(), v_resource.clone(), v_schema.clone()], ""), arr(vec![v_resource.clone(), v_resources.clone(), v_schema.clone()])], "React.useMemo")?;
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

/// buildScopeTree (packages/react/src/storeBuildScopeTree/buildScopeTree.ts)
/// @origin @ui-schema/react@0.0.0/storeBuildScopeTree/buildScopeTree.ts:4#buildScopeTree
pub fn p_buildScopeTree_buildScopeTree(bound: &[V], args: &[V]) -> R {
    let v_storeKeys = args.get(0).unwrap_or(&V::Undef);
    let mut v_root = arg(args, 1);
    let v_onMiss = args.get(2).unwrap_or(&V::Undef);
    let v_onMissWrapper = args.get(3).unwrap_or(&V::Undef);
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
    v_port_1 = adapters::port("js.iterator", &[(*v_storeKeys).clone()], "storeKeys")?;
    while truthy(&V::Bool(true)) {
        v_port_2 = adapters::port("js.next", &[v_port_1.clone()], "")?;
        if truthy(&member(&v_port_2, &crate::lit!("done"))?) {
        } else {
            v_key = member(&v_port_2, &crate::lit!("value"))?;
            if truthy(&not(&V::Bool(truthy(&v_current)))) {
                v_called_3 = call_text(v_onMissWrapper, &[], "onMissWrapper")?;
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
                    if truthy(&not(&V::Bool(truthy(v_onMiss)))) {
                        v_incomplete = V::Bool(true);
                    } else {
                        v_called_10 = call_text(v_onMiss, &[v_key.clone()], "onMiss")?;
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
                    if truthy(&not(&V::Bool(truthy(v_onMiss)))) {
                        v_incomplete = V::Bool(true);
                    } else {
                        v_called_14 = call_text(v_onMiss, &[v_key.clone()], "onMiss")?;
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
    let v_storeKeys = args.get(0).unwrap_or(&V::Undef);
    let mut v_root = arg(args, 1);
    let v_onMiss = args.get(2).unwrap_or(&V::Undef);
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
    v_port_1 = adapters::port("js.iterator", &[(*v_storeKeys).clone()], "storeKeys")?;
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
                    if truthy(&not(&V::Bool(truthy(v_onMiss)))) {
                        v_incomplete = V::Bool(true);
                    } else {
                        v_called_5 = call_text(v_onMiss, &[v_key.clone()], "onMiss")?;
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
                    if truthy(&not(&V::Bool(truthy(v_onMiss)))) {
                        v_incomplete = V::Bool(true);
                    } else {
                        v_called_10 = call_text(v_onMiss, &[v_key.clone()], "onMiss")?;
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

/// storeBuildScopeTree (packages/react/src/storeBuildScopeTree/storeBuildScopeTree.ts)
/// @origin @ui-schema/react@0.0.0/storeBuildScopeTree/storeBuildScopeTree.ts:6#storeBuildScopeTree
pub fn p_storeBuildScopeTree_storeBuildScopeTree(bound: &[V], args: &[V]) -> R {
    let v_storeKeys = args.get(0).unwrap_or(&V::Undef);
    let v_scope = args.get(1).unwrap_or(&V::Undef);
    let mut v_store = arg(args, 2);
    let v_onMiss = args.get(3).unwrap_or(&V::Undef);
    let v_onMissWrapper = args.get(4).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_root: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_nextScopeRoot: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_store.clone(), (*v_scope).clone()], "store.get")?;
    v_root = v_port_1.clone();
    v_t_2 = not(&V::Bool(truthy(&v_root)));
    if truthy(&{ let t = v_t_2.clone(); if truthy(&t) { V::Bool(truthy(v_onMissWrapper)) } else { t } }) {
        v_called_3 = call_text(v_onMissWrapper, &[], "onMissWrapper")?;
        v_root = v_called_3.clone();
    }
    if truthy(&V::Bool(truthy(v_onMissWrapper))) {
        v_r_4 = p_buildScopeTree_buildScopeTree(&[], &[(*v_storeKeys).clone(), v_root.clone(), (*v_onMiss).clone(), (*v_onMissWrapper).clone()])?;
        v_t_6 = v_r_4.clone();
    } else {
        v_r_5 = p_buildTree_buildTree(&[], &[(*v_storeKeys).clone(), v_root.clone(), (*v_onMiss).clone()])?;
        v_t_6 = v_r_5.clone();
    }
    v_nextScopeRoot = v_t_6.clone();
    if truthy(&V::Bool(truthy(&member(&v_nextScopeRoot, &crate::lit!("incomplete"))?))) {
        return Ok(obj(vec![("store", v_store.clone()), ("incomplete", V::Bool(true))]));
    } else {
        v_port_7 = adapters::port("immutable.set", &[v_store.clone(), (*v_scope).clone(), member(&v_nextScopeRoot, &crate::lit!("root"))?], "store.set")?;
        v_store = v_port_7.clone();
        return Ok(obj(vec![("store", v_store.clone()), ("incomplete", V::Bool(false))]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// scopeUpdaterInternals (packages/react/src/storeScopeUpdater/scopeUpdaterInternals.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterInternals.ts:9#scopeUpdaterInternals
pub fn p_scopeUpdaterInternals_scopeUpdaterInternals(bound: &[V], args: &[V]) -> R {
    let v_store = args.get(0).unwrap_or(&V::Undef);
    let v_storeKeys = args.get(1).unwrap_or(&V::Undef);
    let v_newValue = args.get(2).unwrap_or(&V::Undef);
    let v_op = args.get(3).unwrap_or(&V::Undef);
    let mut v_r_1: V = V::Undef;
    let mut v_storeBuild: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    v_r_1 = p_storeBuildScopeTree_storeBuildScopeTree(&[], &[(*v_storeKeys).clone(), crate::lit!("internals"), (*v_store).clone(), (if truthy(&(match v_op { V::Str(value) => V::Bool(value.as_ref() == "set"), _ => V::Bool(strict_eq(v_op, &crate::lit!("set"))) })) { proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_40, vec![], "") } else { V::Undef }), proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_41, vec![], "")])?;
    v_storeBuild = v_r_1.clone();
    if truthy(&V::Bool(truthy(&member(&v_storeBuild, &crate::lit!("incomplete"))?))) {
        return Ok((*v_store).clone());
    } else {
        if truthy(&V::Bool(truthy(&member(v_storeKeys, &crate::lit!("size"))?))) {
            v_r_2 = p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?;
            v_t_5 = v_r_2.clone();
        } else {
            if truthy(&V::Bool(strict_eq(&kind_of(v_storeKeys), &crate::lit!("list")))) {
                v_port_3 = adapters::port("immutable.List", &[(*v_storeKeys).clone()], "List")?;
                v_t_4 = v_port_3.clone();
            } else {
                v_t_4 = (*v_storeKeys).clone();
            }
            v_t_5 = v_t_4.clone();
        }
        v_port_6 = adapters::port("immutable.push", &[v_t_5.clone(), crate::lit!("self")], "")?;
        v_r_7 = p_updateStoreScope_updateStoreScope(&[], &[member(&v_storeBuild, &crate::lit!("store"))?, crate::lit!("internals"), v_port_6.clone(), (*v_newValue).clone()])?;
        return Ok(v_r_7.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// scopeUpdaterInternals2 (packages/react/src/storeScopeUpdater/scopeUpdaterInternals.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterInternals.ts:33#scopeUpdaterInternals2
pub fn p_scopeUpdaterInternals_scopeUpdaterInternals2(bound: &[V], args: &[V]) -> R {
    let v_store = args.get(0).unwrap_or(&V::Undef);
    let v_storeKeys = args.get(1).unwrap_or(&V::Undef);
    let v_op = args.get(2).unwrap_or(&V::Undef);
    let v_updater = args.get(3).unwrap_or(&V::Undef);
    let mut v_r_1: V = V::Undef;
    let mut v_storeBuild: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_r_1 = p_storeBuildScopeTree_storeBuildScopeTree(&[], &[(*v_storeKeys).clone(), crate::lit!("internals"), (*v_store).clone(), (if truthy(&(match v_op { V::Str(value) => V::Bool(value.as_ref() == "set"), _ => V::Bool(strict_eq(v_op, &crate::lit!("set"))) })) { proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_42, vec![], "") } else { V::Undef }), proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43, vec![], "")])?;
    v_storeBuild = v_r_1.clone();
    if truthy(&V::Bool(truthy(&member(&v_storeBuild, &crate::lit!("incomplete"))?))) {
        return Ok((*v_store).clone());
    } else {
        if truthy(&V::Bool(truthy(&member(v_storeKeys, &crate::lit!("size"))?))) {
            if truthy(&V::Bool(truthy(&member(v_storeKeys, &crate::lit!("size"))?))) {
                v_r_2 = p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?;
                v_t_5 = v_r_2.clone();
            } else {
                if truthy(&V::Bool(strict_eq(&kind_of(v_storeKeys), &crate::lit!("list")))) {
                    v_port_3 = adapters::port("immutable.List", &[(*v_storeKeys).clone()], "List")?;
                    v_t_4 = v_port_3.clone();
                } else {
                    v_t_4 = (*v_storeKeys).clone();
                }
                v_t_5 = v_t_4.clone();
            }
            v_r_6 = p_UIStore_prependKey(&[], &[v_t_5.clone(), crate::lit!("internals")])?;
            v_t_7 = v_r_6.clone();
        } else {
            v_t_7 = arr(vec![crate::lit!("internals")]);
        }
        v_port_8 = adapters::port("immutable.updateIn", &[member(&v_storeBuild, &crate::lit!("store"))?, v_t_7.clone(), (*v_updater).clone()], "storeBuild.store.updateIn")?;
        return Ok(v_port_8.clone());
    }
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
    v_r_1 = p_storeBuildScopeTree_storeBuildScopeTree(&[], &[(*v_storeKeys).clone(), crate::lit!("validity"), v_store.clone(), (if truthy(&{ let t = (match v_op { V::Str(value) => V::Bool(value.as_ref() == "set"), _ => V::Bool(strict_eq(v_op, &crate::lit!("set"))) }); if truthy(&t) { t } else { is_undefined(v_newValue) } }) { proc_value(p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_44, vec![], "") } else { V::Undef }), proc_value(p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_45, vec![], "")])?;
    v_store = member(&v_r_1, &crate::lit!("store"))?;
    if truthy(&{ let t = (match v_op { V::Str(value) => V::Bool(value.as_ref() == "delete"), _ => V::Bool(strict_eq(v_op, &crate::lit!("delete"))) }); if truthy(&t) { t } else { is_undefined(v_newValue) } }) {
        if truthy(&V::Bool(truthy(&member(v_storeKeys, &crate::lit!("size"))?))) {
            v_r_2 = p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?;
            v_t_5 = v_r_2.clone();
        } else {
            if truthy(&V::Bool(strict_eq(&kind_of(v_storeKeys), &crate::lit!("list")))) {
                v_port_3 = adapters::port("immutable.List", &[(*v_storeKeys).clone()], "List")?;
                v_t_4 = v_port_3.clone();
            } else {
                v_t_4 = (*v_storeKeys).clone();
            }
            v_t_5 = v_t_4.clone();
        }
        v_r_6 = p_UIStore_prependKey(&[], &[v_t_5.clone(), crate::lit!("validity")])?;
        v_port_7 = adapters::port("immutable.push", &[v_r_6.clone(), crate::lit!("valid")], "")?;
        v_port_8 = adapters::port("immutable.deleteIn", &[v_store.clone(), v_port_7.clone()], "store.deleteIn")?;
        v_store = v_port_8.clone();
        if truthy(&V::Bool(truthy(&member(v_storeKeys, &crate::lit!("size"))?))) {
            v_r_9 = p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?;
            v_t_12 = v_r_9.clone();
        } else {
            if truthy(&V::Bool(strict_eq(&kind_of(v_storeKeys), &crate::lit!("list")))) {
                v_port_10 = adapters::port("immutable.List", &[(*v_storeKeys).clone()], "List")?;
                v_t_11 = v_port_10.clone();
            } else {
                v_t_11 = (*v_storeKeys).clone();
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
        if truthy(&V::Bool(strict_eq(&type_of(v_newValue), &crate::lit!("boolean")))) {
            v_t_24 = (*v_newValue).clone();
        } else {
            v_port_18 = adapters::port("immutable.Map.isMap", &[(*v_newValue).clone()], "Map.isMap")?;
            if truthy(&V::Bool(truthy(&v_port_18))) {
                v_port_19 = adapters::port("immutable.get", &[(*v_newValue).clone(), crate::lit!("valid")], "newValue.get")?;
                v_t_23 = v_port_19.clone();
            } else {
                v_t_20 = V::Bool(strict_eq(&type_of(v_newValue), &crate::lit!("object")));
                v_t_21 = (if truthy(&v_t_20) { (*v_newValue).clone() } else { v_t_20.clone() });
                v_t_22 = (if truthy(&V::Bool(truthy(&v_t_21))) { V::Bool(strict_eq(&type_of(&member(v_newValue, &crate::lit!("valid"))?), &crate::lit!("boolean"))) } else { v_t_21.clone() });
                v_t_23 = (if truthy(&V::Bool(truthy(&v_t_22))) { member(v_newValue, &crate::lit!("valid"))? } else { v_t_22.clone() });
            }
            v_t_24 = v_t_23.clone();
        }
        v_valid = v_t_24.clone();
        v_port_25 = adapters::port("immutable.Map.isMap", &[(*v_newValue).clone()], "Map.isMap")?;
        if truthy(&V::Bool(truthy(&v_port_25))) {
            v_port_26 = adapters::port("immutable.get", &[(*v_newValue).clone(), crate::lit!("errors")], "newValue.get")?;
            v_t_28 = v_port_26.clone();
        } else {
            v_t_27 = V::Bool(strict_eq(&type_of(v_newValue), &crate::lit!("object")));
            v_t_28 = (if truthy(&V::Bool(truthy(&(if truthy(&v_t_27) { (*v_newValue).clone() } else { v_t_27.clone() })))) { member(v_newValue, &crate::lit!("errors"))? } else { V::Undef });
        }
        v_errors = v_t_28.clone();
        if truthy(&V::Bool(truthy(&member(v_storeKeys, &crate::lit!("size"))?))) {
            v_r_29 = p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?;
            v_t_32 = v_r_29.clone();
        } else {
            if truthy(&V::Bool(strict_eq(&kind_of(v_storeKeys), &crate::lit!("list")))) {
                v_port_30 = adapters::port("immutable.List", &[(*v_storeKeys).clone()], "List")?;
                v_t_31 = v_port_30.clone();
            } else {
                v_t_31 = (*v_storeKeys).clone();
            }
            v_t_32 = v_t_31.clone();
        }
        v_port_33 = adapters::port("immutable.push", &[v_t_32.clone(), crate::lit!("valid")], "")?;
        v_r_34 = p_updateStoreScope_updateStoreScope(&[], &[v_store.clone(), crate::lit!("validity"), v_port_33.clone(), V::Bool(truthy(&v_valid))])?;
        v_store = v_r_34.clone();
        if truthy(&V::Bool(truthy(&member(v_storeKeys, &crate::lit!("size"))?))) {
            v_r_35 = p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?;
            v_t_38 = v_r_35.clone();
        } else {
            if truthy(&V::Bool(strict_eq(&kind_of(v_storeKeys), &crate::lit!("list")))) {
                v_port_36 = adapters::port("immutable.List", &[(*v_storeKeys).clone()], "List")?;
                v_t_37 = v_port_36.clone();
            } else {
                v_t_37 = (*v_storeKeys).clone();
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

/// scopeUpdaterValues (packages/react/src/storeScopeUpdater/scopeUpdaterValues.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterValues.ts:8#scopeUpdaterValues
pub fn p_scopeUpdaterValues_scopeUpdaterValues(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let v_storeKeys = args.get(1).unwrap_or(&V::Undef);
    let v_newValue = args.get(2).unwrap_or(&V::Undef);
    let v_op = args.get(3).unwrap_or(&V::Undef);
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
    v_r_1 = p_storeBuildScopeTree_storeBuildScopeTree(&[], &[(*v_storeKeys).clone(), crate::lit!("values"), v_store.clone(), (if truthy(&(match v_op { V::Str(value) => V::Bool(value.as_ref() == "set"), _ => V::Bool(strict_eq(v_op, &crate::lit!("set"))) })) { proc_value(p_scopeUpdaterValues_scopeUpdaterValues_lambda_46, vec![], "") } else { V::Undef }), V::Undef])?;
    v_storeBuild = v_r_1.clone();
    if (match v_op { V::Str(value) => value.as_ref() == "delete", _ => truthy(&V::Bool(strict_eq(v_op, &crate::lit!("delete")))) }) {
        if truthy(&V::Bool(truthy(&member(&v_storeBuild, &crate::lit!("incomplete"))?))) {
            return Ok(v_store.clone());
        } else {
            v_store = member(&v_storeBuild, &crate::lit!("store"))?;
            if truthy(&V::Bool(truthy(&member(v_storeKeys, &crate::lit!("size"))?))) {
                v_port_2 = adapters::port("immutable.slice", &[(*v_storeKeys).clone(), n(0.0_f64), n(-1.0_f64)], "storeKeys.slice")?;
                v_r_3 = p_UIStore_prependKey(&[], &[v_port_2.clone(), crate::lit!("values")])?;
                v_port_4 = adapters::port("immutable.getIn", &[v_store.clone(), v_r_3.clone()], "store.getIn")?;
                v_parentStore = v_port_4.clone();
                v_port_5 = adapters::port("immutable.List.isList", &[v_parentStore.clone()], "List.isList")?;
                if truthy(&V::Bool(truthy(&v_port_5))) {
                    v_r_6 = p_UIStore_prependKey(&[], &[(*v_storeKeys).clone(), crate::lit!("values")])?;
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
                        v_r_11 = p_UIStore_prependKey(&[], &[(*v_storeKeys).clone(), crate::lit!("values")])?;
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
        v_r_14 = p_updateStoreScope_updateStoreScope(&[], &[member(&v_storeBuild, &crate::lit!("store"))?, crate::lit!("values"), (*v_storeKeys).clone(), (*v_newValue).clone()])?;
        return Ok(v_r_14.clone());
    }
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
    let mut v_r_2: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    if truthy(&V::Bool(truthy(&member(v_storeKeys, &crate::lit!("size"))?))) {
        v_r_2 = p_UIStore_prependKey(&[], &[(*v_storeKeys).clone(), (*v_scope).clone()])?;
        v_t_3 = v_r_2.clone();
    } else {
        v_t_3 = arr(vec![(*v_scope).clone()]);
    }
    v_called_1 = method_call(v_store, &crate::lit!("setIn"), &[v_t_3.clone(), (*v_newValue).clone()], false, false, "store.setIn")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createActionsReducer (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:275#createActionsReducer
pub fn p_storeUpdater_createActionsReducer(bound: &[V], args: &[V]) -> R {
    let v_handlersMap = args.get(0).unwrap_or(&V::Undef);
    return Ok(proc_value(p_storeUpdater_createActionsReducer_lambda_47, vec![(*v_handlersMap).clone()], ""));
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

/// Translate (packages/react/src/Translate/Translate.tsx)
/// @origin @ui-schema/react@0.0.0/Translate/Translate.tsx:21#Translate
pub fn p_Translate_Translate(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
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
    v_check_1 = destructure(v_arg_0, &crate::lit!("t"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("t"))?;
    v_customT = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("text"))?;
    v_text = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("context"))?;
    v_context = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("fallback"))?;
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

/// TranslateTitle (packages/react/src/TranslateTitle/TranslateTitle.tsx)
/// @origin @ui-schema/react@0.0.0/TranslateTitle/TranslateTitle.tsx:16#TranslateTitle
pub fn p_TranslateTitle_TranslateTitle(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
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
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("storeKeys"))?;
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

/// useProgress (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:32#useProgress
pub fn p_UIApi_useProgress(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("react.useState", &[V::Bool(false)], "React.useState")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIApiContext (made once)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:57#UIApiContext (made once)
pub fn p_UIApi_UIApiContext_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIApi_UIApiContext_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIApi_UIApiContext_value"))?);
    } else {
        v_port_1 = adapters::port("react.createContext", &[obj(vec![])], "React.createContext")?;
        let _ = put(&v_app, &crate::lit!("UIApi_UIApiContext_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIApi_UIApiContext_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useUIApi (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:62#useUIApi
pub fn p_UIApi_useUIApi(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_value_1 = p_UIApi_UIApiContext_value(&[], &[])?;
    v_port_2 = adapters::port("react.useContext", &[v_value_1.clone()], "React.useContext")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaLocalCachePath (made once)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:67#schemaLocalCachePath (made once)
pub fn p_UIApi_schemaLocalCachePath_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIApi_schemaLocalCachePath_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIApi_schemaLocalCachePath_value"))?);
    } else {
        v_port_1 = adapters::port("js.global.window", &[], "")?;
        v_t_3 = is_undefined(&v_port_1);
        if truthy(&not(&v_t_3)) {
            v_port_2 = adapters::port("js.global.window", &[], "")?;
            v_t_3 = is_undefined(&member(&v_port_2, &crate::lit!("location"))?);
        }
        if truthy(&V::Bool(truthy(&v_t_3))) {
            v_t_5 = n(0.0_f64);
        } else {
            v_port_4 = adapters::port("js.global.window", &[], "")?;
            v_t_5 = member(&member(&v_port_4, &crate::lit!("location"))?, &crate::lit!("port"))?;
        }
        let _ = put(&v_app, &crate::lit!("UIApi_schemaLocalCachePath_value"), add(&crate::lit!("uischema-cache"), &v_t_5)?).map(|_| V::Null)?;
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
    let mut v_t_14: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_opt_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_opt_5: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_opt_8: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_opt_11: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    if truthy(&not(&V::Bool(truthy(v_ref)))) {
        v_t_14 = V::Bool(false);
    } else {
        v_t_3 = (*v_ref).clone();
        if truthy(&V::Bool(truthy(&v_t_3))) {
            if truthy(&{ let t = V::Bool(strict_eq(v_schemas, &V::Null)); if truthy(&t) { t } else { is_undefined(v_schemas) } }) {
                v_opt_2 = V::Undef;
            } else {
                v_port_1 = adapters::port("immutable.get", &[(*v_schemas).clone(), (*v_ref).clone()], "schemas?.get")?;
                v_opt_2 = v_port_1.clone();
            }
            v_t_3 = v_opt_2.clone();
        }
        v_t_13 = v_t_3.clone();
        if truthy(&V::Bool(truthy(&v_t_13))) {
            v_t_6 = (*v_version).clone();
            if truthy(&V::Bool(truthy(&v_t_6))) {
                if truthy(&{ let t = V::Bool(strict_eq(v_schemas, &V::Null)); if truthy(&t) { t } else { is_undefined(v_schemas) } }) {
                    v_opt_5 = V::Undef;
                } else {
                    v_port_4 = adapters::port("immutable.getIn", &[(*v_schemas).clone(), arr(vec![(*v_ref).clone(), crate::lit!("version")])], "schemas?.getIn")?;
                    v_opt_5 = v_port_4.clone();
                }
                v_t_6 = V::Bool(strict_eq(&v_opt_5, v_version));
            }
            v_t_9 = v_t_6.clone();
            if truthy(&not(&V::Bool(truthy(&v_t_9)))) {
                if truthy(&{ let t = V::Bool(strict_eq(v_schemas, &V::Null)); if truthy(&t) { t } else { is_undefined(v_schemas) } }) {
                    v_opt_8 = V::Undef;
                } else {
                    v_port_7 = adapters::port("immutable.getIn", &[(*v_schemas).clone(), arr(vec![(*v_ref).clone(), crate::lit!("version")])], "schemas?.getIn")?;
                    v_opt_8 = v_port_7.clone();
                }
                v_t_9 = V::Bool(strict_eq(&v_opt_8, &crate::lit!("*")));
            }
            v_t_12 = v_t_9.clone();
            if truthy(&not(&V::Bool(truthy(&v_t_12)))) {
                if truthy(&{ let t = V::Bool(strict_eq(v_schemas, &V::Null)); if truthy(&t) { t } else { is_undefined(v_schemas) } }) {
                    v_opt_11 = V::Undef;
                } else {
                    v_port_10 = adapters::port("immutable.getIn", &[(*v_schemas).clone(), arr(vec![(*v_ref).clone(), crate::lit!("version")])], "schemas?.getIn")?;
                    v_opt_11 = v_port_10.clone();
                }
                v_t_12 = not(&V::Bool(truthy(&v_opt_11)));
            }
            v_t_13 = v_t_12.clone();
        }
        v_t_14 = v_t_13.clone();
    }
    return Ok(V::Bool(truthy(&v_t_14)));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIApiProvider (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:142#UIApiProvider
pub fn p_UIApi_UIApiProvider(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_loadSchema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_noCache: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_done_7: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_state: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_dispatch: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_loadSchemaFn: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_contextValue: V = V::Undef;
    let mut v_value_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("loadSchema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("loadSchema"))?;
    v_loadSchema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("noCache"))?;
    v_noCache = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_4.clone();
    v_port_5 = or_not_iterable(adapters::port("react.useReducer", &[declared_value(proc_value(p_UIApi_reducer, vec![], "reducer"), p_UIApi_reducer as ProcFn), obj(vec![("noCache", v_noCache.clone())]), declared_value(proc_value(p_UIApi_initialState, vec![], "initialState"), p_UIApi_initialState as ProcFn)], "React.useReducer"))?;
    v_port_6 = adapters::port("js.iterator", &[v_port_5.clone()], "")?;
    v_done_7 = V::Bool(false);
    v_part_8 = V::Undef;
    if truthy(&not(&v_done_7)) {
        v_port_9 = adapters::port("js.next", &[v_port_6.clone()], "")?;
        if truthy(&member(&v_port_9, &crate::lit!("done"))?) {
            v_done_7 = V::Bool(true);
        } else {
            v_part_8 = member(&v_port_9, &crate::lit!("value"))?;
        }
    }
    v_state = v_part_8.clone();
    v_part_10 = V::Undef;
    if truthy(&not(&v_done_7)) {
        v_port_11 = adapters::port("js.next", &[v_port_6.clone()], "")?;
        if truthy(&member(&v_port_11, &crate::lit!("done"))?) {
            v_done_7 = V::Bool(true);
        } else {
            v_part_10 = member(&v_port_11, &crate::lit!("value"))?;
        }
    }
    v_dispatch = v_part_10.clone();
    if truthy(&not(&v_done_7)) {
        v_port_12 = adapters::port("js.iteratorClose", &[v_port_6.clone()], "")?;
    }
    v_port_13 = adapters::port("react.useCallback", &[proc_value(p_UIApi_UIApiProvider_lambda_48, vec![v_loadSchema.clone(), v_dispatch.clone(), v_noCache.clone()], ""), arr(vec![v_loadSchema.clone(), v_noCache.clone()])], "React.useCallback")?;
    v_loadSchemaFn = v_port_13.clone();
    v_port_14 = adapters::port("react.useMemo", &[proc_value(p_UIApi_UIApiProvider_lambda_49, vec![v_state.clone(), v_loadSchemaFn.clone()], ""), arr(vec![v_state.clone(), v_loadSchemaFn.clone()])], "React.useMemo")?;
    v_contextValue = v_port_14.clone();
    v_value_15 = p_UIApi_UIApiContext_value(&[], &[])?;
    v_port_16 = adapters::port("framework.element", &[member(&v_value_15, &crate::lit!("Provider"))?, obj(vec![("value", v_contextValue.clone())]), v_children.clone()], "")?;
    return Ok(v_port_16.clone());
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

/// extractValidity (packages/react/src/UIStore/extractValidity.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/extractValidity.tsx:12#extractValidity
pub fn p_extractValidity_extractValidity(bound: &[V], args: &[V]) -> R {
    let v_Component = args.get(0).unwrap_or(&V::Undef);
    let mut v_ExtractValidity: V = V::Undef;
    let mut v_r_1: V = V::Undef;
    v_ExtractValidity = proc_value(p_extractValidity_extractValidity_lambda_50, vec![(*v_Component).clone()], "ExtractValidity");
    v_r_1 = p_getDisplayName_getDisplayName(&[], &[(*v_Component).clone()])?;
    let _ = put(&v_ExtractValidity, &crate::lit!("displayName"), add(&add(&crate::lit!("ExtractValidity("), &string_of(&v_r_1)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    return Ok(v_ExtractValidity.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// extractValue (packages/react/src/UIStore/extractValue.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/extractValue.tsx:7#extractValue
pub fn p_extractValue_extractValue(bound: &[V], args: &[V]) -> R {
    let v_Component = args.get(0).unwrap_or(&V::Undef);
    let mut v_ExtractValue: V = V::Undef;
    let mut v_r_1: V = V::Undef;
    v_ExtractValue = proc_value(p_extractValue_extractValue_lambda_51, vec![(*v_Component).clone()], "ExtractValue");
    v_r_1 = p_getDisplayName_getDisplayName(&[], &[(*v_Component).clone()])?;
    let _ = put(&v_ExtractValue, &crate::lit!("displayName"), add(&add(&crate::lit!("ExtractValue("), &string_of(&v_r_1)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    return Ok(v_ExtractValue.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getValues (packages/react/src/UIStore/getValues.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/getValues.ts:7#getValues
pub fn p_getValues_getValues(bound: &[V], args: &[V]) -> R {
    let v_storeKeys = args.get(0).unwrap_or(&V::Undef);
    let v_store = args.get(1).unwrap_or(&V::Undef);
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
    if truthy(&V::Bool(truthy(&member(v_storeKeys, &crate::lit!("size"))?))) {
        v_called_1 = method_call(v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?;
        v_port_2 = adapters::port("immutable.Record.isRecord", &[v_called_1.clone()], "Record.isRecord")?;
        v_t_5 = v_port_2.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_5)))) {
            v_called_3 = method_call(v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?;
            v_port_4 = adapters::port("immutable.Map.isMap", &[v_called_3.clone()], "Map.isMap")?;
            v_t_5 = v_port_4.clone();
        }
        v_t_8 = v_t_5.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_8)))) {
            v_called_6 = method_call(v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?;
            v_port_7 = adapters::port("immutable.List.isList", &[v_called_6.clone()], "List.isList")?;
            v_t_8 = v_port_7.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_8))) {
            v_called_9 = method_call(v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?;
            v_port_10 = adapters::port("immutable.getIn", &[v_called_9.clone(), (*v_storeKeys).clone()], "")?;
            v_t_11 = v_port_10.clone();
        } else {
            v_t_11 = V::Undef;
        }
        v_t_13 = v_t_11.clone();
    } else {
        v_called_12 = method_call(v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?;
        v_t_13 = v_called_12.clone();
    }
    if truthy(&V::Bool(truthy(&member(v_storeKeys, &crate::lit!("size"))?))) {
        v_called_14 = method_call(v_store, &crate::lit!("getInternals"), &[], false, false, "store.getInternals")?;
        if truthy(&{ let t = V::Bool(strict_eq(&v_called_14, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_called_14) } }) {
            v_opt_17 = V::Undef;
        } else {
            v_r_15 = p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?;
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
        v_called_20 = method_call(v_store, &crate::lit!("getInternals"), &[], false, false, "store.getInternals")?;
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

/// doExtractValues (made once)
/// @origin @ui-schema/react@0.0.0/UIStore/getValues.ts:24#doExtractValues (made once)
pub fn p_getValues_doExtractValues_value(bound: &[V], args: &[V]) -> R {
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

/// getValidity (packages/react/src/UIStore/getValidity.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/getValidity.ts:5#getValidity
pub fn p_getValidity_getValidity(bound: &[V], args: &[V]) -> R {
    let v_storeKeys = args.get(0).unwrap_or(&V::Undef);
    let v_validity = args.get(1).unwrap_or(&V::Undef);
    let mut v_opt_3: V = V::Undef;
    let mut v_r_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_validityTmp: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    if truthy(&V::Bool(truthy(&member(v_storeKeys, &crate::lit!("size"))?))) {
        if truthy(&{ let t = V::Bool(strict_eq(v_validity, &V::Null)); if truthy(&t) { t } else { is_undefined(v_validity) } }) {
            v_opt_3 = V::Undef;
        } else {
            v_r_1 = p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?;
            v_port_2 = adapters::port("immutable.getIn", &[(*v_validity).clone(), v_r_1.clone()], "validity?.getIn")?;
            v_opt_3 = v_port_2.clone();
        }
        v_t_4 = v_opt_3.clone();
    } else {
        v_t_4 = (*v_validity).clone();
    }
    v_validityTmp = v_t_4.clone();
    v_port_5 = adapters::port("immutable.Map.isMap", &[v_validityTmp.clone()], "Map.isMap")?;
    return Ok((if truthy(&V::Bool(truthy(&v_port_5))) { v_validityTmp.clone() } else { V::Undef }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// doExtractValidity (made once)
/// @origin @ui-schema/react@0.0.0/UIStore/getValidity.ts:13#doExtractValidity (made once)
pub fn p_getValidity_doExtractValidity_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("getValidity_doExtractValidity_value"))?) {
        return Ok(property(&v_app, &crate::lit!("getValidity_doExtractValidity_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("getValidity_doExtractValidity_value"), declared_value(proc_value(p_getValidity_getValidity, vec![], "getValidity"), p_getValidity_getValidity as ProcFn)).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("getValidity_doExtractValidity_value"))?);
    }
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
        v_port_2 = adapters::port("immutable.Record", &[obj(vec![("values", V::Undef), ("internals", V::Undef), ("validity", V::Undef), ("meta", v_port_1.clone()), ("valuesToJS", method_value(p_UIStore_UIStore_value_lambda_52, vec![], "valuesToJS")), ("getValues", method_value(p_UIStore_UIStore_value_lambda_53, vec![], "getValues")), ("getInternals", method_value(p_UIStore_UIStore_value_lambda_54, vec![], "getInternals")), ("getValidity", method_value(p_UIStore_UIStore_value_lambda_55, vec![], "getValidity")), ("extractValues", method_value(p_UIStore_UIStore_value_lambda_56, vec![], "extractValues")), ("extractValidity", method_value(p_UIStore_UIStore_value_lambda_57, vec![], "extractValidity"))])], "Record")?;
        let _ = put(&v_app, &crate::lit!("UIStore_UIStore_value"), v_port_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIStore_UIStore_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createStore (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:88#createStore
pub fn p_UIStore_createStore(bound: &[V], args: &[V]) -> R {
    let v_values = args.get(0).unwrap_or(&V::Undef);
    let mut v_class_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_class_1 = p_UIStore_UIStore_value(&[], &[])?;
    v_port_2 = adapters::port("immutable.Map", &[], "Map")?;
    v_port_3 = adapters::port("js.construct", &[v_class_1.clone(), obj(vec![("values", (*v_values).clone()), ("internals", V::Undef), ("validity", V::Undef), ("meta", v_port_2.clone())])], "")?;
    return Ok(v_port_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createEmptyStore (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:106#createEmptyStore
pub fn p_UIStore_createEmptyStore(bound: &[V], args: &[V]) -> R {
    let mut v_type = arg(args, 0);
    let mut v_port_1: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    if truthy(&is_undefined(&v_type)) {
        v_type = crate::lit!("object");
    }
    if truthy(&V::Bool(strict_eq(&v_type, &crate::lit!("array")))) {
        v_port_1 = adapters::port("immutable.List", &[arr(vec![])], "List")?;
        v_t_6 = v_port_1.clone();
    } else {
        if truthy(&V::Bool(strict_eq(&v_type, &crate::lit!("string")))) {
            v_t_5 = crate::lit!("");
        } else {
            if truthy(&{ let t = V::Bool(strict_eq(&v_type, &crate::lit!("number"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_type, &crate::lit!("integer"))) } }) {
                v_t_4 = n(0.0_f64);
            } else {
                if truthy(&V::Bool(strict_eq(&v_type, &crate::lit!("boolean")))) {
                    v_t_3 = V::Bool(false);
                } else {
                    v_port_2 = adapters::port("immutable.Map", &[], "Map")?;
                    v_t_3 = v_port_2.clone();
                }
                v_t_4 = v_t_3.clone();
            }
            v_t_5 = v_t_4.clone();
        }
        v_t_6 = v_t_5.clone();
    }
    v_r_7 = p_UIStore_createStore(&[], &[v_t_6.clone()])?;
    return Ok(v_r_7.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// prependKey (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:119#prependKey
pub fn p_UIStore_prependKey(bound: &[V], args: &[V]) -> R {
    let v_storeKeys = args.get(0).unwrap_or(&V::Undef);
    let v_key = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&kind_of(v_storeKeys), &crate::lit!("list")))) {
        v_port_1 = adapters::port("js.items", &[(*v_storeKeys).clone()], "storeKeys")?;
        v_t_3 = concatenate(&[arr(vec![(*v_key).clone()]), v_port_1.clone()]);
    } else {
        v_port_2 = adapters::port("immutable.splice", &[(*v_storeKeys).clone(), n(0.0_f64), n(0.0_f64), (*v_key).clone()], "storeKeys.splice")?;
        v_t_3 = v_port_2.clone();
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
    v_valueTypeOf = type_of(v_value);
    v_t_2 = not(&V::Bool(truthy(v_force)));
    if truthy(&v_t_2) {
        v_r_1 = p_schemaTypeIs_schemaTypeIsNumeric(&[], &[(*v_type).clone()])?;
        v_t_2 = not(&V::Bool(truthy(&v_r_1)));
    }
    if truthy(&V::Bool(truthy(&v_t_2))) {
        return Ok(V::Bool(false));
    } else if truthy(&V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("undefined")))) {
        return Ok(V::Bool(true));
    } else {
        v_r_3 = p_schemaTypeIs_schemaTypeIs(&[], &[(*v_type).clone(), crate::lit!("string")])?;
        v_t_5 = (if truthy(&V::Bool(truthy(&v_r_3))) { V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("string"))) } else { v_r_3.clone() });
        if truthy(&not(&V::Bool(truthy(&v_t_5)))) {
            v_r_4 = p_schemaTypeIs_schemaTypeIs(&[], &[(*v_type).clone(), crate::lit!("number")])?;
            v_t_5 = (if truthy(&V::Bool(truthy(&v_r_4))) { { let t = V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("number"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("string"))) } } } else { v_r_4.clone() });
        }
        v_t_7 = v_t_5.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_7)))) {
            v_r_6 = p_schemaTypeIs_schemaTypeIs(&[], &[(*v_type).clone(), crate::lit!("integer")])?;
            v_t_7 = (if truthy(&V::Bool(truthy(&v_r_6))) { { let t = V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("number"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("string"))) } } } else { v_r_6.clone() });
        }
        if truthy(&V::Bool(truthy(&v_t_7))) {
            return Ok({ let t = V::Bool(strict_eq(v_value, &crate::lit!(""))); if truthy(&t) { t } else { { let t = V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("string"))); if truthy(&t) { V::Bool(strict_eq(&n(0.0_f64), &member(&trim(v_value)?, &crate::lit!("length"))?)) } else { t } } } });
        } else {
            v_r_8 = p_schemaTypeIs_schemaTypeIs(&[], &[(*v_type).clone(), crate::lit!("boolean")])?;
            if truthy(&{ let t = V::Bool(truthy(&v_r_8)); if truthy(&t) { V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("boolean"))) } else { t } }) {
                return Ok(not(&V::Bool(truthy(v_value))));
            } else {
                v_r_9 = p_schemaTypeIs_schemaTypeIs(&[], &[(*v_type).clone(), crate::lit!("array")])?;
                v_t_11 = v_r_9.clone();
                if truthy(&V::Bool(truthy(&v_t_11))) {
                    v_port_10 = adapters::port("immutable.List.isList", &[(*v_value).clone()], "List.isList")?;
                    v_t_11 = (if truthy(&V::Bool(truthy(&v_port_10))) { v_port_10.clone() } else { V::Bool(strict_eq(&kind_of(v_value), &crate::lit!("list"))) });
                }
                if truthy(&V::Bool(truthy(&v_t_11))) {
                    v_port_12 = adapters::port("immutable.List.isList", &[(*v_value).clone()], "List.isList")?;
                    v_t_13 = (if truthy(&V::Bool(truthy(&v_port_12))) { V::Bool(strict_eq(&member(v_value, &crate::lit!("size"))?, &n(0.0_f64))) } else { v_port_12.clone() });
                    return Ok((if truthy(&V::Bool(truthy(&v_t_13))) { v_t_13.clone() } else { { let t = V::Bool(strict_eq(&kind_of(v_value), &crate::lit!("list"))); if truthy(&t) { V::Bool(strict_eq(&member(v_value, &crate::lit!("length"))?, &n(0.0_f64))) } else { t } } }));
                } else {
                    v_r_14 = p_schemaTypeIs_schemaTypeIs(&[], &[(*v_type).clone(), crate::lit!("object")])?;
                    v_t_18 = v_r_14.clone();
                    if truthy(&V::Bool(truthy(&v_t_18))) {
                        v_port_15 = adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "Map.isMap")?;
                        v_t_17 = v_port_15.clone();
                        if truthy(&not(&V::Bool(truthy(&v_t_17)))) {
                            v_port_16 = adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?;
                            v_t_17 = v_port_16.clone();
                        }
                        v_t_18 = (if truthy(&V::Bool(truthy(&v_t_17))) { v_t_17.clone() } else { V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("object"))) });
                    }
                    if truthy(&V::Bool(truthy(&v_t_18))) {
                        v_port_19 = adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "Map.isMap")?;
                        v_t_21 = v_port_19.clone();
                        if truthy(&not(&V::Bool(truthy(&v_t_21)))) {
                            v_port_20 = adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?;
                            v_t_21 = v_port_20.clone();
                        }
                        v_t_25 = v_t_21.clone();
                        if truthy(&V::Bool(truthy(&v_t_25))) {
                            v_port_22 = adapters::port("immutable.toSeq", &[(*v_value).clone()], "value.toSeq")?;
                            v_port_23 = adapters::port("immutable.keySeq", &[v_port_22.clone()], "")?;
                            v_port_24 = adapters::port("immutable.size", &[v_port_23.clone()], "")?;
                            v_t_25 = V::Bool(strict_eq(&v_port_24, &n(0.0_f64)));
                        }
                        return Ok((if truthy(&V::Bool(truthy(&v_t_25))) { v_t_25.clone() } else { { let t = V::Bool(strict_eq(&v_valueTypeOf, &crate::lit!("object"))); if truthy(&t) { V::Bool(strict_eq(&length_of(&keys_of(v_value)?), &n(0.0_f64))) } else { t } } }));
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

/// addNestKey (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:156#addNestKey
pub fn p_UIStore_addNestKey(bound: &[V], args: &[V]) -> R {
    let v_storeKeysNestedKey = args.get(0).unwrap_or(&V::Undef);
    let v_storeKeys = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_maxI: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&kind_of(v_storeKeys), &crate::lit!("list")))) {
        v_t_2 = length_of(v_storeKeys);
    } else {
        v_port_1 = adapters::port("immutable.size", &[(*v_storeKeys).clone()], "")?;
        v_t_2 = v_port_1.clone();
    }
    v_maxI = (match (&v_t_2,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) - 1.0_f64)), _ => arith("sub", &v_t_2, &n(1.0_f64))? });
    v_port_3 = adapters::port("immutable.List", &[arr(vec![(*v_storeKeysNestedKey).clone()])], "List")?;
    v_port_4 = adapters::port("immutable.reduce", &[(*v_storeKeys).clone(), proc_value(p_UIStore_addNestKey_lambda_58, vec![v_maxI.clone(), (*v_storeKeysNestedKey).clone()], ""), v_port_3.clone()], "")?;
    return Ok(v_port_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIConfigProvider (packages/react/src/UIStore/UIStoreProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStoreProvider.tsx:19#UIConfigProvider
pub fn p_UIStoreProvider_UIConfigProvider(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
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
    v_check_1 = destructure(v_arg_0, &crate::lit!("children"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("children")])], "")?;
    v_props = v_port_3.clone();
    v_port_4 = adapters::port("js.items", &[values_of(&v_props)?], "")?;
    v_port_5 = adapters::port("react.useMemo", &[proc_value(p_UIStoreProvider_UIConfigProvider_lambda_59, vec![v_props.clone()], ""), v_port_4.clone()], "React.useMemo")?;
    v_value = v_port_5.clone();
    v_value_6 = p_UIStoreProvider_UIConfigContextObj_value(&[], &[])?;
    v_port_7 = adapters::port("framework.element", &[member(&v_value_6, &crate::lit!("Provider"))?, obj(vec![("value", v_value.clone())]), v_children.clone()], "")?;
    return Ok(v_port_7.clone());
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

/// isAffectingValue (packages/react/src/UIStoreActions/UIStoreActions.ts)
/// @origin @ui-schema/react@0.0.0/UIStoreActions/UIStoreActions.ts:85#isAffectingValue
pub fn p_UIStoreActions_isAffectingValue(bound: &[V], args: &[V]) -> R {
    let v_action = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_t_1 = has_property(v_action, &crate::lit!("scopes"))?;
    if truthy(&{ let t = v_t_1.clone(); if truthy(&t) { V::Bool(truthy(&member(v_action, &crate::lit!("scopes"))?)) } else { t } }) {
        v_port_2 = adapters::port("immutable.includes", &[member(v_action, &crate::lit!("scopes"))?, crate::lit!("value")], "action.scopes.includes")?;
        return Ok(v_port_2.clone());
    } else {
        return Ok(V::Bool(true));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStoreActionsProvider (packages/react/src/UIStoreActions/UIStoreActionsProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStoreActions/UIStoreActionsProvider.tsx:13#UIStoreActionsProvider
pub fn p_UIStoreActionsProvider_UIStoreActionsProvider(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_ctx: V = V::Undef;
    let mut v_value_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("children"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_3.clone();
    v_port_4 = adapters::port("react.useMemo", &[proc_value(p_UIStoreActionsProvider_UIStoreActionsProvider_lambda_60, vec![v_onChange.clone()], ""), arr(vec![v_onChange.clone()])], "React.useMemo")?;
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

/// memo (packages/react/src/Utils/memo/memo.ts)
/// @origin @ui-schema/react@0.0.0/Utils/memo/memo.ts:8#memo
pub fn p_memo_memo(bound: &[V], args: &[V]) -> R {
    let v_Component = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_Memoized: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("react.memo", &[(*v_Component).clone(), declared_value(proc_value(p_isEqualObject_isEqualObject, vec![], "isEqualObject"), p_isEqualObject_isEqualObject as ProcFn)], "React.memo")?;
    v_Memoized = v_port_1.clone();
    v_r_2 = p_getDisplayName_getDisplayName(&[], &[(*v_Component).clone()])?;
    let _ = put(&v_Memoized, &crate::lit!("displayName"), add(&add(&crate::lit!("ImmutableMemo("), &string_of(&v_r_2)?)?, &crate::lit!(")"))?).map(|_| V::Null)?;
    return Ok(v_Memoized.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getDisplayName (packages/react/src/Utils/memo/getDisplayName.ts)
/// @origin @ui-schema/react@0.0.0/Utils/memo/getDisplayName.ts:6#getDisplayName
pub fn p_getDisplayName_getDisplayName(bound: &[V], args: &[V]) -> R {
    let v_WrappedComponent = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    v_t_1 = member(v_WrappedComponent, &crate::lit!("displayName"))?;
    v_t_2 = (if truthy(&V::Bool(truthy(&v_t_1))) { v_t_1.clone() } else { member(v_WrappedComponent, &crate::lit!("name"))? });
    return Ok((if truthy(&V::Bool(truthy(&v_t_2))) { v_t_2.clone() } else { crate::lit!("Anonymous") }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useDebounceValue (packages/react/src/Utils/useDebounceValue/useDebounceValue.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useDebounceValue/useDebounceValue.ts:14#useDebounceValue
pub fn p_useDebounceValue_useDebounceValue(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let v_debounceTime = args.get(1).unwrap_or(&V::Undef);
    let v_setter = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_timer: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_done_4: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_bounceVal: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_setBounceVal: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_fn_10: V = V::Undef;
    let mut v_called_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_bubbleBounce: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_changeBounceVal: V = V::Undef;
    v_port_1 = adapters::port("react.useRef", &[V::Undef], "React.useRef")?;
    v_timer = v_port_1.clone();
    v_port_2 = or_not_iterable(adapters::port("react.useState", &[obj(vec![("changed", V::Bool(false)), ("value", V::Undef)])], "React.useState"))?;
    v_port_3 = adapters::port("js.iterator", &[v_port_2.clone()], "")?;
    v_done_4 = V::Bool(false);
    v_part_5 = V::Undef;
    if truthy(&not(&v_done_4)) {
        v_port_6 = adapters::port("js.next", &[v_port_3.clone()], "")?;
        if truthy(&member(&v_port_6, &crate::lit!("done"))?) {
            v_done_4 = V::Bool(true);
        } else {
            v_part_5 = member(&v_port_6, &crate::lit!("value"))?;
        }
    }
    v_bounceVal = v_part_5.clone();
    v_part_7 = V::Undef;
    if truthy(&not(&v_done_4)) {
        v_port_8 = adapters::port("js.next", &[v_port_3.clone()], "")?;
        if truthy(&member(&v_port_8, &crate::lit!("done"))?) {
            v_done_4 = V::Bool(true);
        } else {
            v_part_7 = member(&v_port_8, &crate::lit!("value"))?;
        }
    }
    v_setBounceVal = v_part_7.clone();
    if truthy(&not(&v_done_4)) {
        v_port_9 = adapters::port("js.iteratorClose", &[v_port_3.clone()], "")?;
    }
    v_fn_10 = p_useDebounceValue_useIsomorphicLayoutEffect_value(&[], &[])?;
    v_called_11 = call_text(&v_fn_10, &[proc_value(p_useDebounceValue_useDebounceValue_lambda_61, vec![v_setBounceVal.clone(), (*v_value).clone(), v_timer.clone()], ""), arr(vec![(*v_value).clone(), v_timer.clone()])], "fn_10")?;
    v_port_12 = adapters::port("react.useEffect", &[proc_value(p_useDebounceValue_useDebounceValue_lambda_62, vec![v_bounceVal.clone(), v_timer.clone(), (*v_setter).clone(), (*v_debounceTime).clone()], ""), arr(vec![v_bounceVal.clone(), v_setBounceVal.clone(), (*v_debounceTime).clone(), v_timer.clone(), (*v_setter).clone()])], "React.useEffect")?;
    v_port_13 = adapters::port("react.useCallback", &[proc_value(p_useDebounceValue_useDebounceValue_lambda_63, vec![v_bounceVal.clone(), v_timer.clone(), (*v_setter).clone()], ""), arr(vec![(*v_setter).clone(), v_bounceVal.clone()])], "React.useCallback")?;
    v_bubbleBounce = v_port_13.clone();
    v_port_14 = adapters::port("react.useCallback", &[proc_value(p_useDebounceValue_useDebounceValue_lambda_64, vec![v_setBounceVal.clone()], ""), arr(vec![v_setBounceVal.clone()])], "React.useCallback")?;
    v_changeBounceVal = v_port_14.clone();
    return Ok(obj(vec![("bubbleBounce", v_bubbleBounce.clone()), ("bounceVal", v_bounceVal.clone()), ("setBounceVal", v_setBounceVal.clone()), ("changeBounceVal", v_changeBounceVal.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useImmutable (packages/react/src/Utils/useImmutable/useImmutable.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useImmutable/useImmutable.ts:9#useImmutable
pub fn p_useImmutable_useImmutable(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_currentState: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("react.useRef", &[(*v_value).clone()], "React.useRef")?;
    v_currentState = v_port_1.clone();
    v_r_2 = p_isEqual_isEqual(&[], &[member(&v_currentState, &crate::lit!("current"))?, (*v_value).clone()])?;
    if truthy(&not(&V::Bool(truthy(&v_r_2)))) {
        let _ = put(&v_currentState, &crate::lit!("current"), (*v_value).clone()).map(|_| V::Null)?;
    }
    return Ok(member(&v_currentState, &crate::lit!("current"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useMemoObject (packages/react/src/Utils/useMemoObject/useMemoObject.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useMemoObject/useMemoObject.ts:10#useMemoObject
pub fn p_useMemoObject_useMemoObject(bound: &[V], args: &[V]) -> R {
    let v_currentObject = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_obj: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("react.useRef", &[(*v_currentObject).clone()], "React.useRef")?;
    v_obj = v_port_1.clone();
    v_r_2 = p_isEqualObjectContents_isEqualObjectContents(&[], &[member(&v_obj, &crate::lit!("current"))?, (*v_currentObject).clone(), declared_value(proc_value(p_isEqual_isEqual, vec![], "isEqual"), p_isEqual_isEqual as ProcFn)])?;
    if truthy(&not(&V::Bool(truthy(&v_r_2)))) {
        let _ = put(&v_obj, &crate::lit!("current"), (*v_currentObject).clone()).map(|_| V::Null)?;
    }
    return Ok(member(&v_obj, &crate::lit!("current"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useMemoWithObject (packages/react/src/Utils/useMemoWithObject/useMemoWithObject.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useMemoWithObject/useMemoWithObject.ts:12#useMemoWithObject
pub fn p_useMemoWithObject_useMemoWithObject(bound: &[V], args: &[V]) -> R {
    let v_factory = args.get(0).unwrap_or(&V::Undef);
    let v_dependencyObject = args.get(1).unwrap_or(&V::Undef);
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
        v_r_2 = p_isEqualObjectContents_isEqualObjectContents(&[], &[member(&member(&v_obj, &crate::lit!("current"))?, &crate::lit!("last"))?, (*v_dependencyObject).clone(), declared_value(proc_value(p_isEqual_isEqual, vec![], "isEqual"), p_isEqual_isEqual as ProcFn)])?;
        v_t_3 = not(&V::Bool(truthy(&v_r_2)));
    }
    if truthy(&V::Bool(truthy(&v_t_3))) {
        v_obj_4 = member(&v_obj, &crate::lit!("current"))?;
        let _ = put(&v_obj_4, &crate::lit!("last"), (*v_dependencyObject).clone()).map(|_| V::Null)?;
        v_obj_5 = member(&v_obj, &crate::lit!("current"))?;
        v_called_6 = call_text(v_factory, &[], "factory")?;
        let _ = put(&v_obj_5, &crate::lit!("memoized"), v_called_6.clone()).map(|_| V::Null)?;
    }
    return Ok(member(&member(&v_obj, &crate::lit!("current"))?, &crate::lit!("memoized"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidityReporter (packages/react/src/ValidityReporter/ValidityReporter.tsx)
/// @origin @ui-schema/react@0.0.0/ValidityReporter/ValidityReporter.tsx:5#ValidityReporter
pub fn p_ValidityReporter_ValidityReporter(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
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
    v_check_9 = destructure(v_props, &crate::lit!("onChange"), &crate::lit!("props"))?;
    v_part_10 = member(v_props, &crate::lit!("onChange"))?;
    v_onChange = v_part_10.clone();
    v_part_11 = member(v_props, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_11.clone();
    v_part_12 = member(v_props, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_12.clone();
    v_part_13 = member(v_props, &crate::lit!("valid"))?;
    v_valid = v_part_13.clone();
    v_part_14 = member(v_props, &crate::lit!("errors"))?;
    v_errors = v_part_14.clone();
    v_part_15 = member(v_props, &crate::lit!("Next"))?;
    v_Next = v_part_15.clone();
    v_r_16 = p_useImmutable_useImmutable(&[], &[v_errors.clone()])?;
    v_errorsRef = v_r_16.clone();
    v_t_17 = not(&V::Bool(truthy(&v_customError)));
    v_realValid = (if truthy(&v_t_17) { v_valid.clone() } else { v_t_17.clone() });
    v_port_18 = adapters::port("react.useEffect", &[proc_value(p_ValidityReporter_ValidityReporter_lambda_65, vec![v_onChange.clone(), v_storeKeys.clone(), v_realValid.clone(), v_errorsRef.clone()], ""), arr(vec![v_realValid.clone(), v_errorsRef.clone(), v_onChange.clone(), v_storeKeys.clone()])], "React.useEffect")?;
    v_port_19 = adapters::port("react.useEffect", &[proc_value(p_ValidityReporter_ValidityReporter_lambda_66, vec![v_onChange.clone(), v_storeKeys.clone()], ""), arr(vec![v_onChange.clone(), v_storeKeys.clone()])], "React.useEffect")?;
    v_port_20 = adapters::port("framework.element", &[member(&v_Next, &crate::lit!("Component"))?, merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("valid", v_valid.clone()), ("showValidity", v_showValidity.clone()), ("setCustomError", v_setCustomError.clone())])]))?], "")?;
    return Ok(v_port_20.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useNext (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:43#useNext
pub fn p_NextPlugin_useNext(bound: &[V], args: &[V]) -> R {
    let v_WidgetRenderer = args.get(0).unwrap_or(&V::Undef);
    let v_widgetPlugins = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("react.useMemo", &[proc_value(p_NextPlugin_useNext_lambda_67, vec![(*v_WidgetRenderer).clone(), (*v_widgetPlugins).clone()], ""), arr(vec![(*v_WidgetRenderer).clone(), (*v_widgetPlugins).clone()])], "React.useMemo")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// makeNext (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:52#makeNext
pub fn p_NextPlugin_makeNext(bound: &[V], args: &[V]) -> R {
    let v_WidgetRenderer = args.get(0).unwrap_or(&V::Undef);
    let v_widgetPlugins = args.get(1).unwrap_or(&V::Undef);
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
    v_field_2 = (if truthy(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(v_widgetPlugins, &V::Null)); if truthy(&t) { t } else { is_undefined(v_widgetPlugins) } }) { V::Undef } else { member(v_widgetPlugins, &crate::lit!("length"))? })))) { arith("sub", &member(v_widgetPlugins, &crate::lit!("length"))?, &n(1.0_f64))? } else { n(0.0_f64) });
    v_WidgetRendererNext = obj(vec![("index", v_field_2.clone()), ("name", crate::lit!("$WidgetRenderer")), ("Component", (*v_WidgetRenderer).clone()), ("plugin", V::Null)]);
    if truthy(&{ let t = V::Bool(truthy(v_widgetPlugins)); if truthy(&t) { compare("gt", &member(v_widgetPlugins, &crate::lit!("length"))?, &n(0.0_f64))? } else { t } }) {
        v_i_3 = arith("sub", &member(v_widgetPlugins, &crate::lit!("length"))?, &n(1.0_f64))?;
        while truthy(&V::Bool(true)) {
            if truthy(&not(&(match (&v_i_3,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) >= 0.0_f64)), _ => compare("ge", &v_i_3, &n(0.0_f64))? }))) {
            } else {
                v_widgetPlugin = member(v_widgetPlugins, &v_i_3)?;
                v_Next = v_widgetPlugin.clone();
                v_t_5 = v_First.clone();
                if truthy(&not(&V::Bool(truthy(&v_t_5)))) {
                    v_t_4 = member(&v_WidgetRendererNext, &crate::lit!("Component"))?;
                    v_t_5 = merge_maps(&arr(vec![v_WidgetRendererNext.clone(), obj(vec![("Component", (if truthy(&V::Bool(truthy(&v_t_4))) { v_t_4.clone() } else { proc_value(p_NextPlugin_makeNext_lambda_68, vec![v_i_3.clone()], "") }))])]))?;
                }
                v_NextNextComponent = v_t_5.clone();
                v_r_6 = p_getDisplayName_getDisplayName(&[], &[v_Next.clone()])?;
                v_name = (if truthy(&V::Bool(truthy(&v_r_6))) { v_r_6.clone() } else { add(&crate::lit!("Plugin"), &string_of(&v_i_3)?)? });
                v_Component = proc_value(p_NextPlugin_makeNext_lambda_69, vec![v_Next.clone(), v_NextNextComponent.clone()], "Component");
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
        v_First = merge_maps(&arr(vec![v_WidgetRendererNext.clone(), obj(vec![("Component", (if truthy(&V::Bool(truthy(&v_t_7))) { v_t_7.clone() } else { proc_value(p_NextPlugin_makeNext_lambda_70, vec![], "") }))])]))?;
    }
    return Ok(v_First.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NextPlugin (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:111#NextPlugin
pub fn p_NextPlugin_NextPlugin(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_Next: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    v_Next = member(v_props, &crate::lit!("Next"))?;
    v_port_1 = adapters::port("framework.element", &[member(&v_Next, &crate::lit!("Component"))?, merge_maps(&arr(vec![(*v_props).clone()]))?], "")?;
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

/// WidgetEngineErrorBoundary.getDerivedStateFromError (packages/react/src/WidgetEngine/WidgetEngineErrorBoundary.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/WidgetEngineErrorBoundary.tsx:16#WidgetEngineErrorBoundary.getDerivedStateFromError
pub fn p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_static_getDerivedStateFromError(bound: &[V], args: &[V]) -> R {
    let v_error_ = args.get(0).unwrap_or(&V::Undef);
    return Ok(obj(vec![("error", (*v_error_).clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetEngineErrorBoundary.componentDidCatch (packages/react/src/WidgetEngine/WidgetEngineErrorBoundary.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/WidgetEngineErrorBoundary.tsx:20#WidgetEngineErrorBoundary.componentDidCatch
pub fn p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_componentDidCatch(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    let v_error_ = args.get(1).unwrap_or(&V::Undef);
    let v_info = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("js.console.error", &[(*v_error_).clone(), (*v_info).clone()], "console.error")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetEngineErrorBoundary.render (packages/react/src/WidgetEngine/WidgetEngineErrorBoundary.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/WidgetEngineErrorBoundary.tsx:24#WidgetEngineErrorBoundary.render
pub fn p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_render(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    let mut v_FallbackComponent: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    if truthy(&V::Bool(truthy(&member(&member(v_this, &crate::lit!("state"))?, &crate::lit!("error"))?))) {
        v_FallbackComponent = member(&member(v_this, &crate::lit!("props"))?, &crate::lit!("FallbackComponent"))?;
        v_port_1 = adapters::port("framework.element", &[v_FallbackComponent.clone(), obj(vec![("error", member(&member(v_this, &crate::lit!("state"))?, &crate::lit!("error"))?), ("type", member(&member(v_this, &crate::lit!("props"))?, &crate::lit!("type"))?), ("widget", member(&member(v_this, &crate::lit!("props"))?, &crate::lit!("widget"))?), ("storeKeys", member(&member(v_this, &crate::lit!("props"))?, &crate::lit!("storeKeys"))?)])], "")?;
        return Ok(v_port_1.clone());
    } else {
        return Ok(member(&member(v_this, &crate::lit!("props"))?, &crate::lit!("children"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetEngineErrorBoundary (a new one)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/WidgetEngineErrorBoundary.tsx:6#WidgetEngineErrorBoundary (a new one)
pub fn p_WidgetEngineErrorBoundary_WidgetEngineErrorBoundary_init(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    let _ = put(v_this, &crate::lit!("state"), obj(vec![("error", V::Null)])).map(|_| V::Null)?;
    return Ok((*v_this).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetRenderer (packages/react/src/WidgetRenderer/WidgetRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetRenderer/WidgetRenderer.tsx:25#WidgetRenderer
pub fn p_WidgetRenderer_WidgetRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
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
    v_check_1 = destructure(v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("internalValue"))?;
    v_internalValue = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("WidgetOverride"))?;
    v_WidgetOverride = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("onErrors"))?;
    v_onErrors = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("Next"))?;
    v_Next = v_part_7.clone();
    v_port_8 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("value"), crate::lit!("internalValue"), crate::lit!("WidgetOverride"), crate::lit!("errors"), crate::lit!("onErrors"), crate::lit!("Next")])], "")?;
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
    v_port_14 = adapters::port("react.useEffect", &[proc_value(p_WidgetRenderer_WidgetRenderer_lambda_71, vec![v_onErrors.clone(), v_currentErrors.clone()], ""), arr(vec![v_onErrors.clone(), v_currentErrors.clone()])], "React.useEffect")?;
    v_port_15 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("type")], "schema.get")?;
    v_schemaType = v_port_15.clone();
    v_port_16 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("widget")], "schema.get")?;
    v_widgetName = v_port_16.clone();
    v_port_17 = adapters::port("react.useMemo", &[proc_value(p_WidgetRenderer_WidgetRenderer_lambda_72, vec![v_isVirtual.clone(), v_binding.clone(), v_WidgetOverride.clone(), v_widgetName.clone(), v_schemaType.clone()], ""), arr(vec![v_WidgetOverride.clone(), (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("VirtualRenderer"))? }), (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("matchWidget"))? }), (if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("widgets"))? }), v_isVirtual.clone(), v_schemaType.clone(), v_widgetName.clone()])], "React.useMemo")?;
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

/// CombiningHandler (packages/react/src/CombiningHandler/CombiningHandler.tsx)
/// @origin @ui-schema/react@0.0.0/CombiningHandler/CombiningHandler.tsx:9#CombiningHandler
pub fn p_CombiningHandler_CombiningHandler(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_Next: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_check_4: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_baseSchema: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("Next"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("Next"))?;
    v_Next = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("Next")])], "")?;
    v_props = v_port_3.clone();
    v_check_4 = destructure(&v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_5 = member(&v_props, &crate::lit!("schema"))?;
    v_baseSchema = v_part_5.clone();
    v_part_6 = member(&v_props, &crate::lit!("value"))?;
    v_value = v_part_6.clone();
    v_r_7 = p_useSchemaCombine_useSchemaCombine(&[], &[member(&v_props, &crate::lit!("validate"))?, v_baseSchema.clone(), v_value.clone()])?;
    v_schema = v_r_7.clone();
    v_port_8 = adapters::port("framework.element", &[member(&v_Next, &crate::lit!("Component"))?, merge_maps(&arr(vec![v_props.clone(), obj(vec![("schema", v_schema.clone())])]))?], "")?;
    return Ok(v_port_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// handleSchemaCombine (packages/react/src/CombiningHandler/useSchemaCombine.ts)
/// @origin @ui-schema/react@0.0.0/CombiningHandler/useSchemaCombine.ts:12#handleSchemaCombine
pub fn p_useSchemaCombine_handleSchemaCombine(bound: &[V], args: &[V]) -> R {
    let v_validate = args.get(0).unwrap_or(&V::Undef);
    let v_schema = args.get(1).unwrap_or(&V::Undef);
    let v_value = args.get(2).unwrap_or(&V::Undef);
    let mut v_scope_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_allOf: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_scope_1 = obj(vec![]);
    let _ = put(&v_scope_1, &crate::lit!("schema"), (*v_schema).clone()).map(|_| V::Null)?;
    v_port_2 = adapters::port("immutable.get", &[member(&v_scope_1, &crate::lit!("schema"))?, crate::lit!("allOf")], "schema.get")?;
    v_allOf = v_port_2.clone();
    if truthy(&V::Bool(truthy(&v_allOf))) {
        v_port_3 = adapters::port("immutable.forEach", &[v_allOf.clone(), proc_value(p_useSchemaCombine_handleSchemaCombine_lambda_73, vec![(*v_value).clone(), (*v_validate).clone(), v_scope_1.clone()], "")], "allOf.forEach")?;
    }
    return Ok(member(&v_scope_1, &crate::lit!("schema"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useSchemaCombine (packages/react/src/CombiningHandler/useSchemaCombine.ts)
/// @origin @ui-schema/react@0.0.0/CombiningHandler/useSchemaCombine.ts:42#useSchemaCombine
pub fn p_useSchemaCombine_useSchemaCombine(bound: &[V], args: &[V]) -> R {
    let v_validate = args.get(0).unwrap_or(&V::Undef);
    let v_schema = args.get(1).unwrap_or(&V::Undef);
    let v_value = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("react.useMemo", &[proc_value(p_useSchemaCombine_useSchemaCombine_lambda_74, vec![(*v_validate).clone(), (*v_value).clone(), (*v_schema).clone()], ""), arr(vec![(*v_validate).clone(), (*v_schema).clone(), (*v_value).clone()])], "React.useMemo")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ConditionalHandler (packages/react/src/ConditionalHandler/ConditionalHandler.tsx)
/// @origin @ui-schema/react@0.0.0/ConditionalHandler/ConditionalHandler.tsx:9#ConditionalHandler
pub fn p_ConditionalHandler_ConditionalHandler(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_validate: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_Next: V = V::Undef;
    let mut v_check_5: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_keyIf: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    v_check_1 = destructure(v_props, &crate::lit!("value"), &crate::lit!("props"))?;
    v_part_2 = member(v_props, &crate::lit!("value"))?;
    v_value = v_part_2.clone();
    v_part_3 = member(v_props, &crate::lit!("validate"))?;
    v_validate = v_part_3.clone();
    v_part_4 = member(v_props, &crate::lit!("Next"))?;
    v_Next = v_part_4.clone();
    v_check_5 = destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_6 = member(v_props, &crate::lit!("schema"))?;
    v_schema = v_part_6.clone();
    v_called_7 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("if")], false, false, "schema.get")?;
    v_keyIf = v_called_7.clone();
    if truthy(&{ let t = V::Bool(truthy(&v_keyIf)); if truthy(&t) { V::Bool(truthy(&v_validate)) } else { t } }) {
        v_r_8 = p_handleIfElseThen_handleIfElseThen(&[], &[v_schema.clone(), v_value.clone(), v_schema.clone(), obj(vec![("validate", v_validate.clone())])])?;
        v_schema = v_r_8.clone();
    }
    v_port_9 = adapters::port("framework.element", &[member(&v_Next, &crate::lit!("Component"))?, merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("schema", v_schema.clone())])]))?], "")?;
    return Ok(v_port_9.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// handleIfElseThen (packages/react/src/ConditionalHandler/handleIfElseThen.ts)
/// @origin @ui-schema/react@0.0.0/ConditionalHandler/handleIfElseThen.ts:9#handleIfElseThen
pub fn p_handleIfElseThen_handleIfElseThen(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let mut v_distSchema = arg(args, 2);
    let v_state = args.get(3).unwrap_or(&V::Undef);
    let mut v_called_1: V = V::Undef;
    let mut v_keyIf: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_keyThen: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_keyElse: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_result: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    v_called_1 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("if")], false, false, "schema.get")?;
    v_keyIf = v_called_1.clone();
    v_called_2 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("then")], false, false, "schema.get")?;
    v_keyThen = v_called_2.clone();
    v_called_3 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("else")], false, false, "schema.get")?;
    v_keyElse = v_called_3.clone();
    if truthy(&V::Bool(truthy(&v_keyIf))) {
        v_called_4 = method_call(v_state, &crate::lit!("validate"), &[v_keyIf.clone(), (*v_value).clone(), obj(vec![("instanceLocation", arr(vec![])), ("keywordLocation", arr(vec![])), ("recursive", V::Bool(true)), ("resource", member(v_state, &crate::lit!("resource"))?)])], false, false, "state.validate")?;
        v_result = v_called_4.clone();
        if truthy(&V::Bool(truthy(&member(&v_result, &crate::lit!("valid"))?))) {
            if truthy(&V::Bool(truthy(&v_keyThen))) {
                v_r_5 = p_mergeSchema_mergeSchema(&[], &[v_distSchema.clone(), v_keyThen.clone()])?;
                v_distSchema = v_r_5.clone();
            }
        } else if truthy(&V::Bool(truthy(&v_keyElse))) {
            v_r_6 = p_mergeSchema_mergeSchema(&[], &[v_distSchema.clone(), v_keyElse.clone()])?;
            v_distSchema = v_r_6.clone();
        }
    }
    return Ok(v_distSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DefaultHandler (packages/react/src/DefaultHandler/DefaultHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DefaultHandler/DefaultHandler.tsx:10#DefaultHandler
pub fn p_DefaultHandler_DefaultHandler(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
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
    v_check_1 = destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_2 = member(v_props, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_props, &crate::lit!("doNotDefault"))?;
    v_doNotDefault = v_part_3.clone();
    v_part_4 = member(v_props, &crate::lit!("readOnly"))?;
    v_readOnly = v_part_4.clone();
    v_Next = member(v_props, &crate::lit!("Next"))?;
    v_port_5 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("default")], "schema.get")?;
    v_defaultVal = v_port_5.clone();
    v_check_6 = destructure(v_props, &crate::lit!("onChange"), &crate::lit!("props"))?;
    v_part_7 = member(v_props, &crate::lit!("onChange"))?;
    v_onChange = v_part_7.clone();
    v_part_8 = member(v_props, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_8.clone();
    v_check_9 = destructure(v_props, &crate::lit!("value"), &crate::lit!("props"))?;
    v_part_10 = member(v_props, &crate::lit!("value"))?;
    v_value = v_part_10.clone();
    v_part_11 = member(v_props, &crate::lit!("internalValue"))?;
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
    v_port_21 = adapters::port("react.useEffect", &[proc_value(p_DefaultHandler_DefaultHandler_lambda_75, vec![v_defaultHandled.clone(), v_defaultVal.clone(), v_valRef.clone(), v_onChange.clone(), v_storeKeys.clone()], ""), arr(vec![v_onChange.clone(), v_storeKeys.clone(), v_defaultHandled.clone(), v_defaultVal.clone(), v_valRef.clone()])], "React.useEffect")?;
    v_nextValue = v_value.clone();
    if truthy(&{ let t = is_undefined(&v_value); if truthy(&t) { not(&V::Bool(truthy(&v_defaultHandled))) } else { t } }) {
        v_nextValue = v_defaultVal.clone();
    }
    if truthy(&not(&V::Bool(truthy(&v_Next)))) {
        return Ok(V::Null);
    } else {
        v_port_22 = adapters::port("framework.element", &[member(&v_Next, &crate::lit!("Component"))?, merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("value", v_nextValue.clone())])]))?], "")?;
        return Ok(v_port_22.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DependentHandler (packages/react/src/DependentHandler/DependentHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DependentHandler/DependentHandler.tsx:62#DependentHandler
pub fn p_DependentHandler_DependentHandler(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_Next: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_dependencies: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_dependentSchemas: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_dependentRequired: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    v_check_1 = destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_2 = member(v_props, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_props, &crate::lit!("Next"))?;
    v_Next = v_part_3.clone();
    v_port_4 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("dependencies")], "schema.get")?;
    v_dependencies = v_port_4.clone();
    v_port_5 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("dependentSchemas")], "schema.get")?;
    v_dependentSchemas = v_port_5.clone();
    v_port_6 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("dependentRequired")], "schema.get")?;
    v_dependentRequired = v_port_6.clone();
    v_t_7 = (if truthy(&V::Bool(truthy(&v_dependencies))) { v_dependencies.clone() } else { v_dependentSchemas.clone() });
    if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_t_7))) { v_t_7.clone() } else { v_dependentRequired.clone() })))) {
        v_port_8 = adapters::port("framework.element", &[declared_value(proc_value(p_DependentHandler_DependentRenderer, vec![], "DependentRenderer"), p_DependentHandler_DependentRenderer as ProcFn), merge_maps(&arr(vec![obj(vec![("dependencies", v_dependencies.clone()), ("dependentSchemas", v_dependentSchemas.clone()), ("dependentRequired", v_dependentRequired.clone())]), (*v_props).clone()]))?], "")?;
        v_t_10 = v_port_8.clone();
    } else {
        v_port_9 = adapters::port("framework.element", &[member(&v_Next, &crate::lit!("Component"))?, merge_maps(&arr(vec![(*v_props).clone()]))?], "")?;
        v_t_10 = v_port_9.clone();
    }
    return Ok(v_t_10.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// InjectSplitSchemaPlugin (packages/react/src/InjectSplitSchemaPlugin/InjectSplitSchemaPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/InjectSplitSchemaPlugin/InjectSplitSchemaPlugin.tsx:15#InjectSplitSchemaPlugin
pub fn p_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_Next: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_check_6: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_schemaStyle: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_pointer: V = V::Undef;
    let mut v_opt_12: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_schemaStyleLevel: V = V::Undef;
    let mut v_schemaStyleClean: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_t_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    v_check_1 = destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_2 = member(v_props, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_props, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_3.clone();
    v_part_4 = member(v_props, &crate::lit!("Next"))?;
    v_Next = v_part_4.clone();
    v_r_5 = p_SchemaRootProvider_useSchemaRoot(&[], &[])?;
    v_check_6 = destructure(&v_r_5, &crate::lit!("schemaStyle"), &V::Null)?;
    v_part_7 = member(&v_r_5, &crate::lit!("schemaStyle"))?;
    v_schemaStyle = v_part_7.clone();
    if truthy(&compare("gt", &member(&v_storeKeys, &crate::lit!("size"))?, &n(0.0_f64))?) {
        v_port_8 = adapters::port("immutable.map", &[v_storeKeys.clone(), proc_value(p_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin_lambda_76, vec![], "")], "storeKeys.map")?;
        v_port_9 = adapters::port("immutable.join", &[v_port_8.clone(), crate::lit!("/")], "")?;
        v_t_10 = add(&crate::lit!("/"), &v_port_9)?;
    } else {
        v_t_10 = crate::lit!("");
    }
    v_pointer = v_t_10.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_schemaStyle, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schemaStyle) } }) {
        v_opt_12 = V::Undef;
    } else {
        v_port_11 = adapters::port("immutable.get", &[v_schemaStyle.clone(), v_pointer.clone()], "schemaStyle?.get")?;
        v_opt_12 = v_port_11.clone();
    }
    v_schemaStyleLevel = v_opt_12.clone();
    v_schemaStyleClean = V::Undef;
    v_t_14 = v_schemaStyleLevel.clone();
    if truthy(&V::Bool(truthy(&v_t_14))) {
        v_port_13 = adapters::port("immutable.Map.isMap", &[v_schemaStyleLevel.clone()], "Map.isMap")?;
        v_t_14 = v_port_13.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_14))) {
        v_port_15 = adapters::port("immutable.delete", &[v_schemaStyleLevel.clone(), crate::lit!("properties")], "")?;
        v_port_16 = adapters::port("immutable.delete", &[v_port_15.clone(), crate::lit!("items")], "")?;
        v_port_17 = adapters::port("immutable.delete", &[v_port_16.clone(), crate::lit!("if")], "")?;
        v_port_18 = adapters::port("immutable.delete", &[v_port_17.clone(), crate::lit!("else")], "")?;
        v_port_19 = adapters::port("immutable.delete", &[v_port_18.clone(), crate::lit!("then")], "")?;
        v_port_20 = adapters::port("immutable.delete", &[v_port_19.clone(), crate::lit!("not")], "")?;
        v_port_21 = adapters::port("immutable.delete", &[v_port_20.clone(), crate::lit!("allOf")], "")?;
        v_port_22 = adapters::port("immutable.delete", &[v_port_21.clone(), crate::lit!("anyOf")], "")?;
        v_port_23 = adapters::port("immutable.delete", &[v_port_22.clone(), crate::lit!("required")], "")?;
        v_schemaStyleClean = v_port_23.clone();
    }
    if truthy(&V::Bool(truthy(&v_schemaStyleClean))) {
        v_port_24 = adapters::port("immutable.mergeDeep", &[v_schema.clone(), v_schemaStyleClean.clone()], "schema.mergeDeep")?;
        v_t_25 = v_port_24.clone();
    } else {
        v_t_25 = v_schema.clone();
    }
    v_port_26 = adapters::port("framework.element", &[member(&v_Next, &crate::lit!("Component"))?, merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("schema", v_t_25.clone())])]))?], "")?;
    return Ok(v_port_26.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ObjectRendererBase (packages/react/src/ObjectRenderer/ObjectRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/ObjectRenderer/ObjectRenderer.tsx:11#ObjectRendererBase
pub fn p_ObjectRenderer_ObjectRendererBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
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
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("internalValue"))?;
    v_internalValue = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_7.clone();
    v_port_8 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema"), crate::lit!("storeKeys"), crate::lit!("errors"), crate::lit!("value"), crate::lit!("internalValue"), crate::lit!("valid")])], "")?;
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
        v_called_13 = method_call(&v_properties, &crate::lit!("map"), &[proc_value(p_ObjectRenderer_ObjectRendererBase_lambda_77, vec![v_props.clone(), v_schema.clone(), v_storeKeys.clone()], "")], true, false, "properties?.map")?;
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

/// ObjectRenderer (made once)
/// @origin @ui-schema/react@0.0.0/ObjectRenderer/ObjectRenderer.tsx:49#ObjectRenderer (made once)
pub fn p_ObjectRenderer_ObjectRenderer_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ObjectRenderer_ObjectRenderer_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ObjectRenderer_ObjectRenderer_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_ObjectRenderer_ObjectRendererBase, vec![], "ObjectRendererBase"), p_ObjectRenderer_ObjectRendererBase as ProcFn)])?;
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
    let mut v_port_1: V = V::Undef;
    let mut v_scope_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_ref: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_schemaVersion: V = V::Undef;
    let mut v_caught_5: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_resolved: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_e: V = V::Undef;
    let mut v_is_13: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    let mut v_id: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_r_16: V = V::Undef;
    let mut v_r_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_t_20: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_res: V = V::Undef;
    let mut v_r_21: V = V::Undef;
    let mut v_r_22: V = V::Undef;
    if truthy(&is_undefined(&v_recursive)) {
        v_recursive = V::Bool(false);
    }
    if truthy(&is_undefined(&v_pending)) {
        v_port_1 = adapters::port("immutable.Map", &[], "Map")?;
        v_pending = v_port_1.clone();
    }
    v_scope_2 = obj(vec![]);
    let _ = put(&v_scope_2, &crate::lit!("schema"), (*v_schema).clone()).map(|_| V::Null)?;
    v_port_3 = adapters::port("immutable.get", &[member(&v_scope_2, &crate::lit!("schema"))?, crate::lit!("$ref")], "schema.get")?;
    v_ref = v_port_3.clone();
    v_port_4 = adapters::port("immutable.get", &[member(&v_scope_2, &crate::lit!("schema"))?, crate::lit!("version")], "schema.get")?;
    v_schemaVersion = v_port_4.clone();
    if truthy(&V::Bool(truthy(&v_ref))) {
        v_caught_5 = V::Null;
        if truthy(&V::Bool(true)) {
            match p_resolveRef_resolveRef(&[], &[v_ref.clone(), v_context.clone(), v_schemaVersion.clone()]) { Ok(x) => { v_r_8 = x; } Err(e) => { v_caught_5 = e; } }
            if truthy(&V::Bool(!strict_eq(&v_caught_5, &V::Null))) {
            } else if truthy(&V::Bool(strict_eq(&kind_of(&v_r_8), &crate::lit!("error")))) {
                v_caught_5 = v_r_8.clone();
            } else {
                v_resolved = v_r_8.clone();
                if truthy(&V::Bool(truthy(&v_resolved))) {
                    match adapters::port("immutable.delete", &[member(&v_scope_2, &crate::lit!("schema"))?, crate::lit!("version")], "schema.delete") { Ok(x) => { v_port_9 = x; } Err(e) => { v_caught_5 = e; } }
                    if truthy(&V::Bool(!strict_eq(&v_caught_5, &V::Null))) {
                    } else {
                        match adapters::port("immutable.delete", &[v_port_9.clone(), crate::lit!("$ref")], "") { Ok(x) => { v_port_10 = x; } Err(e) => { v_caught_5 = e; } }
                        if truthy(&V::Bool(!strict_eq(&v_caught_5, &V::Null))) {
                        } else {
                            match adapters::port("immutable.mergeDeep", &[v_resolved.clone(), v_port_10.clone()], "resolved.mergeDeep") { Ok(x) => { v_port_11 = x; } Err(e) => { v_caught_5 = e; } }
                            if truthy(&V::Bool(!strict_eq(&v_caught_5, &V::Null))) {
                            } else {
                                v_t_12 = v_port_11.clone();
                                match put(&v_scope_2, &crate::lit!("schema"), v_t_12.clone()).map(|_| V::Null) { Ok(x) => { let _ = x; } Err(e) => { v_caught_5 = e; } }
                                if truthy(&V::Bool(!strict_eq(&v_caught_5, &V::Null))) {
                                }
                            }
                        }
                    }
                } else {
                    v_t_12 = member(&v_scope_2, &crate::lit!("schema"))?;
                    match put(&v_scope_2, &crate::lit!("schema"), v_t_12.clone()).map(|_| V::Null) { Ok(x) => { let _ = x; } Err(e) => { v_caught_5 = e; } }
                    if truthy(&V::Bool(!strict_eq(&v_caught_5, &V::Null))) {
                    }
                }
            }
        }
        if truthy(&V::Bool(!strict_eq(&v_caught_5, &V::Null))) {
            v_e = (if truthy(&V::Bool(strict_eq(&kind_of(&v_caught_5), &crate::lit!("error")))) { get(&v_caught_5, "value")? } else { v_caught_5.clone() });
            v_is_13 = Ok::<V, V>(V::Bool(is_instance(&v_e, "resolveRef_SchemaRefPending")))?;
            if truthy(&v_is_13) {
                v_t_14 = member(&v_context, &crate::lit!("id"))?;
                v_id = (if truthy(&V::Bool(truthy(&v_t_14))) { v_t_14.clone() } else { crate::lit!("#") });
                v_port_15 = adapters::port("immutable.updateIn", &[v_pending.clone(), arr(vec![v_id.clone(), v_ref.clone()]), proc_value(p_parseRefs_parseRefs_lambda_78, vec![v_scope_2.clone()], "")], "pending.updateIn")?;
                v_pending = v_port_15.clone();
            } else {
                return Err(v_e.clone());
            }
        }
    }
    v_r_16 = p_SchemaRootProvider_isRootSchema(&[], &[member(&v_scope_2, &crate::lit!("schema"))?])?;
    if truthy(&V::Bool(truthy(&v_r_16))) {
        v_context = merge_maps(&arr(vec![v_context.clone()]))?;
        v_r_17 = p_getSchema_getSchemaId(&[], &[member(&v_scope_2, &crate::lit!("schema"))?])?;
        let _ = put(&v_context, &crate::lit!("id"), v_r_17.clone()).map(|_| V::Null)?;
        let _ = put(&v_context, &crate::lit!("root"), member(&v_scope_2, &crate::lit!("schema"))?).map(|_| V::Null)?;
        v_port_18 = adapters::port("immutable.get", &[member(&v_scope_2, &crate::lit!("schema"))?, crate::lit!("definitions")], "schema.get")?;
        v_t_20 = v_port_18.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_20)))) {
            v_port_19 = adapters::port("immutable.get", &[member(&v_scope_2, &crate::lit!("schema"))?, crate::lit!("$defs")], "schema.get")?;
            v_t_20 = v_port_19.clone();
        }
        let _ = put(&v_context, &crate::lit!("defs"), v_t_20.clone()).map(|_| V::Null)?;
    }
    v_res = obj(vec![("schema", member(&v_scope_2, &crate::lit!("schema"))?), ("pending", v_pending.clone())]);
    v_r_21 = p_parseRefs_parseRefsInConditionalKeywords(&[], &[member(&v_res, &crate::lit!("schema"))?, v_context.clone(), v_recursive.clone(), member(&v_res, &crate::lit!("pending"))?])?;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_21), &crate::lit!("error")))) {
        return Ok(v_r_21.clone());
    } else {
        v_res = v_r_21.clone();
        if truthy(&V::Bool(truthy(&v_recursive))) {
            v_r_22 = p_parseRefs_parseRefsInRenderingKeywords(&[], &[member(&v_res, &crate::lit!("schema"))?, v_context.clone(), v_recursive.clone(), member(&v_res, &crate::lit!("pending"))?])?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_22), &crate::lit!("error")))) {
                return Ok(v_r_22.clone());
            } else {
                v_res = v_r_22.clone();
            }
        }
        return Ok(v_res.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ReferencingHandler (packages/react/src/ReferencingHandler/ReferencingHandler.tsx)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/ReferencingHandler.tsx:15#ReferencingHandler
pub fn p_ReferencingHandler_ReferencingHandler(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_rootContext: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_Next: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_check_5: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_baseSchema: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_isVirtual: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_check_9: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_maybeRootSchema: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_maybeDefinitions: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_nestedRootProps: V = V::Undef;
    let mut v_r_13: V = V::Undef;
    let mut v_t_15: V = V::Undef;
    let mut v_called_14: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_called_16: V = V::Undef;
    let mut v_isRoot: V = V::Undef;
    let mut v_called_18: V = V::Undef;
    let mut v_t_20: V = V::Undef;
    let mut v_called_19: V = V::Undef;
    let mut v_t_21: V = V::Undef;
    let mut v_definitions: V = V::Undef;
    let mut v_r_22: V = V::Undef;
    let mut v_check_23: V = V::Undef;
    let mut v_part_24: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_25: V = V::Undef;
    let mut v_refsPending: V = V::Undef;
    let mut v_t_27: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_t_34: V = V::Undef;
    let mut v_value_28: V = V::Undef;
    let mut v_r_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_t_33: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("rootContext"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("rootContext"))?;
    v_rootContext = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("Next"))?;
    v_Next = v_part_3.clone();
    v_port_4 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("rootContext"), crate::lit!("Next")])], "")?;
    v_props = v_port_4.clone();
    v_check_5 = destructure(&v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_6 = member(&v_props, &crate::lit!("schema"))?;
    v_baseSchema = v_part_6.clone();
    v_part_7 = member(&v_props, &crate::lit!("isVirtual"))?;
    v_isVirtual = v_part_7.clone();
    v_r_8 = p_SchemaRootProvider_useSchemaRoot(&[], &[])?;
    v_check_9 = destructure(&v_r_8, &crate::lit!("schema"), &V::Null)?;
    v_part_10 = member(&v_r_8, &crate::lit!("schema"))?;
    v_maybeRootSchema = v_part_10.clone();
    v_part_11 = member(&v_r_8, &crate::lit!("definitions"))?;
    v_maybeDefinitions = v_part_11.clone();
    v_port_12 = adapters::port("js.objectRest", &[v_r_8.clone(), arr(vec![crate::lit!("schema"), crate::lit!("definitions")])], "")?;
    v_nestedRootProps = v_port_12.clone();
    v_r_13 = p_SchemaRootProvider_isRootSchema(&[], &[v_baseSchema.clone()])?;
    v_t_15 = (if truthy(&V::Bool(truthy(&v_r_13))) { v_r_13.clone() } else { v_rootContext.clone() });
    if truthy(&not(&V::Bool(truthy(&v_t_15)))) {
        v_called_14 = method_call(&v_baseSchema, &crate::lit!("get"), &[crate::lit!("definitions")], false, false, "baseSchema.get")?;
        v_t_15 = v_called_14.clone();
    }
    v_t_17 = v_t_15.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_17)))) {
        v_called_16 = method_call(&v_baseSchema, &crate::lit!("get"), &[crate::lit!("$defs")], false, false, "baseSchema.get")?;
        v_t_17 = v_called_16.clone();
    }
    v_isRoot = V::Bool(truthy(&v_t_17));
    if truthy(&V::Bool(truthy(&v_isRoot))) {
        v_called_18 = method_call(&v_baseSchema, &crate::lit!("get"), &[crate::lit!("definitions")], false, false, "baseSchema.get")?;
        v_t_20 = v_called_18.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_20)))) {
            v_called_19 = method_call(&v_baseSchema, &crate::lit!("get"), &[crate::lit!("$defs")], false, false, "baseSchema.get")?;
            v_t_20 = v_called_19.clone();
        }
        v_t_21 = v_t_20.clone();
    } else {
        v_t_21 = v_maybeDefinitions.clone();
    }
    v_definitions = v_t_21.clone();
    v_r_22 = p_useSchemaRef_useSchemaRef(&[], &[v_maybeRootSchema.clone(), v_definitions.clone(), v_isRoot.clone(), v_baseSchema.clone()])?;
    v_check_23 = destructure(&v_r_22, &crate::lit!("schema"), &V::Null)?;
    v_part_24 = member(&v_r_22, &crate::lit!("schema"))?;
    v_schema = v_part_24.clone();
    v_part_25 = member(&v_r_22, &crate::lit!("refsPending"))?;
    v_refsPending = v_part_25.clone();
    if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_refsPending))) { compare("gt", &member(&v_refsPending, &crate::lit!("size"))?, &n(0.0_f64))? } else { v_refsPending.clone() })))) {
        if truthy(&V::Bool(truthy(&v_isVirtual))) {
            v_t_27 = V::Null;
        } else {
            v_port_26 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", crate::lit!("labels.loading")), ("fallback", crate::lit!("Loading"))])], "")?;
            v_t_27 = v_port_26.clone();
        }
        v_t_34 = v_t_27.clone();
    } else {
        if truthy(&V::Bool(truthy(&v_isRoot))) {
            v_value_28 = p_SchemaRootProvider_SchemaRootProvider_value(&[], &[])?;
            v_r_29 = p_getSchema_getSchemaId(&[], &[v_schema.clone()])?;
            v_port_30 = adapters::port("framework.element", &[member(&v_Next, &crate::lit!("Component"))?, merge_maps(&arr(vec![v_props.clone(), obj(vec![("schema", v_schema.clone())])]))?], "")?;
            v_port_31 = adapters::port("framework.element", &[v_value_28.clone(), merge_maps(&arr(vec![v_nestedRootProps.clone(), (if truthy(&V::Bool(truthy(&v_rootContext))) { v_rootContext.clone() } else { obj(vec![]) }), obj(vec![("id", v_r_29.clone()), ("schema", v_schema.clone()), ("definitions", v_definitions.clone())])]))?, v_port_30.clone()], "")?;
            v_t_33 = v_port_31.clone();
        } else {
            v_port_32 = adapters::port("framework.element", &[member(&v_Next, &crate::lit!("Component"))?, merge_maps(&arr(vec![v_props.clone(), obj(vec![("schema", v_schema.clone())])]))?], "")?;
            v_t_33 = v_port_32.clone();
        }
        v_t_34 = v_t_33.clone();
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
    let mut v_scope_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_id: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_defs: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_rootSchema: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_getLoadedSchema: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_refId: V = V::Undef;
    let mut v_setting_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_called_12: V = V::Undef;
    let mut v_r_13: V = V::Undef;
    let mut v_setting_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_called_16: V = V::Undef;
    let mut v_setting_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_r_19: V = V::Undef;
    let mut v_targeted: V = V::Undef;
    let mut v_setting_20: V = V::Undef;
    let mut v_opt_22: V = V::Undef;
    let mut v_called_21: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_called_24: V = V::Undef;
    let mut v_setting_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_called_28: V = V::Undef;
    let mut v_def_27: V = V::Undef;
    let mut v_setting_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_called_31: V = V::Undef;
    let mut v_loadedSchema: V = V::Undef;
    let mut v_setting_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_made_34: V = V::Undef;
    v_scope_1 = obj(vec![]);
    v_check_2 = destructure(v_context, &crate::lit!("id"), &crate::lit!("context"))?;
    v_part_3 = member(v_context, &crate::lit!("id"))?;
    v_id = v_part_3.clone();
    v_part_4 = member(v_context, &crate::lit!("defs"))?;
    v_defs = v_part_4.clone();
    v_part_5 = member(v_context, &crate::lit!("root"))?;
    v_rootSchema = v_part_5.clone();
    v_part_6 = member(v_context, &crate::lit!("getLoadedSchema"))?;
    v_getLoadedSchema = v_part_6.clone();
    v_schema = V::Undef;
    v_called_7 = method_call(v_ref, &crate::lit!("indexOf"), &[crate::lit!("#/definitions/")], false, false, "ref.indexOf")?;
    v_t_9 = V::Bool(strict_eq(&v_called_7, &n(0.0_f64)));
    if truthy(&not(&v_t_9)) {
        v_called_8 = method_call(v_ref, &crate::lit!("indexOf"), &[crate::lit!("#/$defs/")], false, false, "ref.indexOf")?;
        v_t_9 = V::Bool(strict_eq(&v_called_8, &n(0.0_f64)));
    }
    if truthy(&V::Bool(truthy(&v_t_9))) {
        v_refId = regex_replace(&regex_replace(v_ref, &crate::lit!("^#\\/definitions\\/"), &crate::lit!(""))?, &crate::lit!("^#\\/\\$defs\\/"), &crate::lit!(""))?;
        if truthy(&not(&V::Bool(truthy(&v_defs)))) {
            v_setting_10 = crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?;
            if truthy(&V::Bool(strict_eq(&v_setting_10, &crate::lit!("development")))) {
                v_port_11 = adapters::port("js.console.error", &[crate::lit!("definitions needed for $ref resolution"), (*v_ref).clone()], "console.error")?;
            }
        } else {
            v_called_12 = method_call(&v_defs, &crate::lit!("get"), &[v_refId.clone()], false, false, "defs.get")?;
            if truthy(&V::Bool(truthy(&v_called_12))) {
                v_r_13 = p_resolvePointer_resolvePointer(&[], &[add(&crate::lit!("#/"), &v_refId)?, v_defs.clone()])?;
                v_schema = v_r_13.clone();
            } else {
                v_setting_14 = crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?;
                if truthy(&V::Bool(strict_eq(&v_setting_14, &crate::lit!("development")))) {
                    v_port_15 = adapters::port("js.console.error", &[crate::lit!("definition not found for $ref"), (*v_ref).clone(), v_refId.clone()], "console.error")?;
                }
            }
        }
    } else {
        v_called_16 = method_call(v_ref, &crate::lit!("indexOf"), &[crate::lit!("#/")], false, false, "ref.indexOf")?;
        if truthy(&{ let t = V::Bool(strict_eq(&v_called_16, &n(0.0_f64))); if truthy(&t) { t } else { V::Bool(strict_eq(v_ref, &crate::lit!("#"))) } }) {
            if truthy(&not(&V::Bool(truthy(&v_rootSchema)))) {
                v_setting_17 = crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?;
                if truthy(&V::Bool(strict_eq(&v_setting_17, &crate::lit!("development")))) {
                    v_port_18 = adapters::port("js.console.error", &[crate::lit!("rootSchema needed for $ref resolution"), (*v_ref).clone()], "console.error")?;
                }
            } else {
                v_r_19 = p_resolvePointer_resolvePointer(&[], &[(*v_ref).clone(), v_rootSchema.clone()])?;
                v_targeted = v_r_19.clone();
                if truthy(&V::Bool(truthy(&v_targeted))) {
                    v_schema = v_targeted.clone();
                } else {
                    v_setting_20 = crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?;
                    if truthy(&V::Bool(strict_eq(&v_setting_20, &crate::lit!("development")))) {
                        if truthy(&{ let t = V::Bool(strict_eq(&v_rootSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_rootSchema) } }) {
                            v_opt_22 = V::Undef;
                        } else {
                            v_called_21 = method_call(&v_rootSchema, &crate::lit!("toJS"), &[], true, false, "rootSchema?.toJS")?;
                            v_opt_22 = v_called_21.clone();
                        }
                        v_port_23 = adapters::port("js.console.error", &[crate::lit!("JSON Pointer target schema not found for $ref"), (*v_ref).clone(), v_opt_22.clone()], "console.error")?;
                    }
                }
            }
        } else {
            v_called_24 = method_call(v_ref, &crate::lit!("indexOf"), &[crate::lit!("#")], false, false, "ref.indexOf")?;
            if truthy(&V::Bool(strict_eq(&v_called_24, &n(0.0_f64)))) {
                if truthy(&not(&V::Bool(truthy(&v_defs)))) {
                    v_setting_25 = crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?;
                    if truthy(&V::Bool(strict_eq(&v_setting_25, &crate::lit!("development")))) {
                        v_port_26 = adapters::port("js.console.error", &[crate::lit!("definitions needed for $ref resolution"), (*v_ref).clone()], "console.error")?;
                    }
                } else {
                    v_called_28 = method_call(&v_defs, &crate::lit!("find"), &[proc_value(p_resolveRef_resolveRef_lambda_79, vec![(*v_ref).clone()], "")], false, false, "defs.find")?;
                    v_def_27 = v_called_28.clone();
                    if truthy(&V::Bool(truthy(&v_def_27))) {
                        v_schema = v_def_27.clone();
                    } else {
                        v_setting_29 = crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?;
                        if truthy(&V::Bool(strict_eq(&v_setting_29, &crate::lit!("development")))) {
                            v_port_30 = adapters::port("js.console.error", &[crate::lit!("definition not found for $ref"), (*v_ref).clone()], "console.error")?;
                        }
                    }
                }
            } else {
                if truthy(&V::Bool(truthy(&v_getLoadedSchema))) {
                    v_called_31 = call_text(&v_getLoadedSchema, &[(*v_ref).clone(), v_id.clone(), (*v_schemaVersion).clone()], "getLoadedSchema")?;
                    v_loadedSchema = v_called_31.clone();
                    if truthy(&V::Bool(truthy(&v_loadedSchema))) {
                        return Ok(v_loadedSchema.clone());
                    }
                } else {
                    v_setting_32 = crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?;
                    if truthy(&V::Bool(strict_eq(&v_setting_32, &crate::lit!("development")))) {
                        v_port_33 = adapters::port("js.console.error", &[crate::lit!("getLoadedSchema does not exist in resolveRef, maybe UIApiProvider missing?")], "console.error")?;
                    }
                }
                v_made_34 = class_new(class_resolveRef_SchemaRefPending(), &[(*v_ref).clone()])?;
                return Err(v_made_34.clone());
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
    let mut v_called_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    v_called_1 = method_call(v_schemaRef, &crate::lit!("indexOf"), &[crate::lit!("https://")], false, false, "schemaRef.indexOf")?;
    v_t_3 = V::Bool(!strict_eq(&v_called_1, &n(0.0_f64)));
    if truthy(&v_t_3) {
        v_called_2 = method_call(v_schemaRef, &crate::lit!("indexOf"), &[crate::lit!("http://")], false, false, "schemaRef.indexOf")?;
        v_t_3 = V::Bool(!strict_eq(&v_called_2, &n(0.0_f64)));
    }
    v_t_5 = v_t_3.clone();
    if truthy(&V::Bool(truthy(&v_t_5))) {
        v_called_4 = method_call(v_schemaRef, &crate::lit!("indexOf"), &[crate::lit!("ftp://")], false, false, "schemaRef.indexOf")?;
        v_t_5 = V::Bool(!strict_eq(&v_called_4, &n(0.0_f64)));
    }
    v_t_7 = v_t_5.clone();
    if truthy(&V::Bool(truthy(&v_t_7))) {
        v_called_6 = method_call(v_schemaRef, &crate::lit!("indexOf"), &[crate::lit!("ftps://")], false, false, "schemaRef.indexOf")?;
        v_t_7 = V::Bool(!strict_eq(&v_called_6, &n(0.0_f64)));
    }
    v_t_9 = v_t_7.clone();
    if truthy(&V::Bool(truthy(&v_t_9))) {
        v_called_8 = method_call(v_schemaRef, &crate::lit!("indexOf"), &[crate::lit!("#")], false, false, "schemaRef.indexOf")?;
        v_t_9 = V::Bool(!strict_eq(&v_called_8, &n(0.0_f64)));
    }
    return Ok(v_t_9.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFragmentFromUrl (packages/react/src/ReferencingHandler/schemaRefUtils.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/schemaRefUtils.ts:23#getFragmentFromUrl
pub fn p_schemaRefUtils_getFragmentFromUrl(bound: &[V], args: &[V]) -> R {
    let v_url = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_revUrl: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_revUrlFragment: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_called_11: V = V::Undef;
    v_port_1 = adapters::port("js.items", &[(*v_url).clone()], "url")?;
    v_called_2 = method_call(&v_port_1, &crate::lit!("reverse"), &[], false, false, "")?;
    v_revUrl = string_join(&v_called_2, &crate::lit!(""))?;
    v_called_4 = method_call(&v_revUrl, &crate::lit!("indexOf"), &[crate::lit!("#/")], false, false, "revUrl.indexOf")?;
    if truthy(&V::Bool(!strict_eq(&v_called_4, &n(-1.0_f64)))) {
        v_called_5 = method_call(&v_revUrl, &crate::lit!("indexOf"), &[crate::lit!("#/")], false, false, "revUrl.indexOf")?;
        v_t_9 = v_called_5.clone();
    } else {
        v_called_6 = method_call(&v_revUrl, &crate::lit!("indexOf"), &[crate::lit!("#")], false, false, "revUrl.indexOf")?;
        if truthy(&V::Bool(!strict_eq(&v_called_6, &n(-1.0_f64)))) {
            v_called_7 = method_call(&v_revUrl, &crate::lit!("indexOf"), &[crate::lit!("#")], false, false, "revUrl.indexOf")?;
            v_t_8 = v_called_7.clone();
        } else {
            v_t_8 = n(0.0_f64);
        }
        v_t_9 = v_t_8.clone();
    }
    v_called_3 = method_call(&v_revUrl, &crate::lit!("slice"), &[n(0.0_f64), v_t_9.clone()], false, false, "revUrl.slice")?;
    v_revUrlFragment = v_called_3.clone();
    v_port_10 = adapters::port("js.items", &[v_revUrlFragment.clone()], "revUrlFragment")?;
    v_called_11 = method_call(&v_port_10, &crate::lit!("reverse"), &[], false, false, "")?;
    return Ok(string_join(&v_called_11, &crate::lit!(""))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getCleanRefUrl (packages/react/src/ReferencingHandler/schemaRefUtils.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/schemaRefUtils.ts:35#getCleanRefUrl
pub fn p_schemaRefUtils_getCleanRefUrl(bound: &[V], args: &[V]) -> R {
    let mut v_schemaRef = arg(args, 0);
    let mut v_port_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_revId: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_revIdNoFragment: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&type_of(&v_schemaRef), &crate::lit!("string")))) {
        v_port_1 = adapters::port("js.items", &[v_schemaRef.clone()], "schemaRef")?;
        v_called_2 = method_call(&v_port_1, &crate::lit!("reverse"), &[], false, false, "")?;
        v_revId = string_join(&v_called_2, &crate::lit!(""))?;
        v_r_3 = p_schemaRefUtils_removeFragmentFromRevUrl(&[], &[v_revId.clone()])?;
        v_revIdNoFragment = v_r_3.clone();
        v_port_4 = adapters::port("js.items", &[v_revIdNoFragment.clone()], "revIdNoFragment")?;
        v_called_5 = method_call(&v_port_4, &crate::lit!("reverse"), &[], false, false, "")?;
        v_schemaRef = string_join(&v_called_5, &crate::lit!(""))?;
    }
    return Ok(v_schemaRef.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// makeUrlFromRef (packages/react/src/ReferencingHandler/schemaRefUtils.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/schemaRefUtils.ts:48#makeUrlFromRef
pub fn p_schemaRefUtils_makeUrlFromRef(bound: &[V], args: &[V]) -> R {
    let v_schemaRef = args.get(0).unwrap_or(&V::Undef);
    let v_id = args.get(1).unwrap_or(&V::Undef);
    let mut v_schemaUrl: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_revId: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_revIdNoFragment: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_uriBase: V = V::Undef;
    let mut v_setting_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    v_schemaUrl = (*v_schemaRef).clone();
    if truthy(&V::Bool(truthy(v_id))) {
        v_port_1 = adapters::port("js.items", &[(*v_id).clone()], "id")?;
        v_called_2 = method_call(&v_port_1, &crate::lit!("reverse"), &[], false, false, "")?;
        v_revId = string_join(&v_called_2, &crate::lit!(""))?;
        v_r_3 = p_schemaRefUtils_removeFragmentFromRevUrl(&[], &[v_revId.clone()])?;
        v_revIdNoFragment = v_r_3.clone();
        v_called_5 = method_call(&v_revIdNoFragment, &crate::lit!("indexOf"), &[crate::lit!("/")], false, false, "revIdNoFragment.indexOf")?;
        v_called_4 = or_not_iterable(method_call(&v_revIdNoFragment, &crate::lit!("slice"), &[v_called_5.clone()], false, false, "revIdNoFragment.slice"))?;
        v_port_6 = adapters::port("js.items", &[v_called_4.clone()], "")?;
        v_called_7 = method_call(&v_port_6, &crate::lit!("reverse"), &[], false, false, "")?;
        v_uriBase = string_join(&v_called_7, &crate::lit!(""))?;
        v_schemaUrl = add(&v_uriBase, v_schemaRef)?;
    } else {
        v_setting_8 = crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?;
        if truthy(&V::Bool(strict_eq(&v_setting_8, &crate::lit!("development")))) {
            v_port_9 = adapters::port("js.console.warn", &[crate::lit!("relative uri ref without root id"), (*v_schemaRef).clone()], "console.warn")?;
        }
    }
    return Ok(v_schemaUrl.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useSchemaNetworkRef (packages/react/src/ReferencingHandler/useSchemaNetworkRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/useSchemaNetworkRef.ts:27#useSchemaNetworkRef
pub fn p_useSchemaNetworkRef_useSchemaNetworkRef(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_loader: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_schemas: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_check_6: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_id: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_loadSchema: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    let mut v_currentSchemas: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_getSchema: V = V::Undef;
    v_r_1 = p_UIApi_useUIApi(&[], &[])?;
    v_check_2 = destructure(&v_r_1, &crate::lit!("loadSchema"), &V::Null)?;
    v_part_3 = member(&v_r_1, &crate::lit!("loadSchema"))?;
    v_loader = v_part_3.clone();
    v_part_4 = member(&v_r_1, &crate::lit!("schemas"))?;
    v_schemas = v_part_4.clone();
    v_r_5 = p_SchemaRootProvider_useSchemaRoot(&[], &[])?;
    v_check_6 = destructure(&v_r_5, &crate::lit!("id"), &V::Null)?;
    v_part_7 = member(&v_r_5, &crate::lit!("id"))?;
    v_id = v_part_7.clone();
    v_port_8 = adapters::port("react.useCallback", &[proc_value(p_useSchemaNetworkRef_useSchemaNetworkRef_lambda_80, vec![v_id.clone(), v_loader.clone()], ""), arr(vec![v_id.clone(), v_loader.clone()])], "React.useCallback")?;
    v_loadSchema = v_port_8.clone();
    v_r_9 = p_useImmutable_useImmutable(&[], &[v_schemas.clone()])?;
    v_currentSchemas = v_r_9.clone();
    v_port_10 = adapters::port("react.useCallback", &[proc_value(p_useSchemaNetworkRef_useSchemaNetworkRef_lambda_81, vec![v_id.clone(), v_currentSchemas.clone()], ""), arr(vec![v_id.clone(), v_currentSchemas.clone()])], "React.useCallback")?;
    v_getSchema = v_port_10.clone();
    return Ok(obj(vec![("getSchema", v_getSchema.clone()), ("loadSchema", v_loadSchema.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useSchemaRef (packages/react/src/ReferencingHandler/useSchemaRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/useSchemaRef.ts:7#useSchemaRef
pub fn p_useSchemaRef_useSchemaRef(bound: &[V], args: &[V]) -> R {
    let v_maybeRootSchema = args.get(0).unwrap_or(&V::Undef);
    let v_definitions = args.get(1).unwrap_or(&V::Undef);
    let v_isRoot = args.get(2).unwrap_or(&V::Undef);
    let v_schema = args.get(3).unwrap_or(&V::Undef);
    let mut v_scope_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_check_3: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_getSchema: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_loadSchema: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_parseRes: V = V::Undef;
    let mut v_refsPending: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    v_scope_1 = obj(vec![]);
    let _ = put(&v_scope_1, &crate::lit!("schema"), (*v_schema).clone()).map(|_| V::Null)?;
    v_r_2 = p_useSchemaNetworkRef_useSchemaNetworkRef(&[], &[])?;
    v_check_3 = destructure(&v_r_2, &crate::lit!("getSchema"), &V::Null)?;
    v_part_4 = member(&v_r_2, &crate::lit!("getSchema"))?;
    v_getSchema = v_part_4.clone();
    v_part_5 = member(&v_r_2, &crate::lit!("loadSchema"))?;
    v_loadSchema = v_part_5.clone();
    v_port_6 = adapters::port("react.useMemo", &[proc_value(p_useSchemaRef_useSchemaRef_lambda_82, vec![(*v_definitions).clone(), (*v_isRoot).clone(), (*v_maybeRootSchema).clone(), v_getSchema.clone(), v_scope_1.clone()], ""), arr(vec![member(&v_scope_1, &crate::lit!("schema"))?, (*v_definitions).clone(), (*v_isRoot).clone(), (*v_maybeRootSchema).clone(), v_getSchema.clone()])], "React.useMemo")?;
    v_parseRes = v_port_6.clone();
    v_refsPending = member(&v_parseRes, &crate::lit!("pending"))?;
    if truthy(&compare("le", &member(&v_refsPending, &crate::lit!("size"))?, &n(0.0_f64))?) {
        let _ = put(&v_scope_1, &crate::lit!("schema"), member(&v_parseRes, &crate::lit!("schema"))?).map(|_| V::Null)?;
    }
    v_port_7 = adapters::port("react.useEffect", &[proc_value(p_useSchemaRef_useSchemaRef_lambda_83, vec![v_refsPending.clone(), v_loadSchema.clone()], ""), arr(vec![v_refsPending.clone(), v_loadSchema.clone()])], "React.useEffect")?;
    return Ok(obj(vec![("schema", member(&v_scope_1, &crate::lit!("schema"))?), ("refsPending", v_refsPending.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaLayer (made once)
/// @origin @ui-schema/react@0.0.0/SchemaLayer/SchemaLayer.tsx:24#SchemaLayer (made once)
pub fn p_SchemaLayer_SchemaLayer_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("SchemaLayer_SchemaLayer_value"))?) {
        return Ok(property(&v_app, &crate::lit!("SchemaLayer_SchemaLayer_value"))?);
    } else {
        v_r_1 = p_applyWidgetEngine_applyWidgetEngine(&[], &[declared_value(proc_value(p_SchemaLayer_SchemaLayerGroupBase, vec![], "SchemaLayerGroupBase"), p_SchemaLayer_SchemaLayerGroupBase as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("SchemaLayer_SchemaLayer_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("SchemaLayer_SchemaLayer_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isRootSchema (packages/react/src/SchemaRootProvider/SchemaRootProvider.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaRootProvider/SchemaRootProvider.tsx:21#isRootSchema
pub fn p_SchemaRootProvider_isRootSchema(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let mut v_r_1: V = V::Undef;
    let mut v_id: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_r_1 = p_getSchema_getSchemaId(&[], &[(*v_schema).clone()])?;
    v_id = v_r_1.clone();
    v_t_3 = v_id.clone();
    if truthy(&V::Bool(truthy(&v_t_3))) {
        v_port_2 = adapters::port("immutable.indexOf", &[v_id.clone(), crate::lit!("#")], "id.indexOf")?;
        v_t_3 = V::Bool(!strict_eq(&v_port_2, &n(0.0_f64)));
    }
    return Ok(V::Bool(truthy(&v_t_3)));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaRootProviderBase (packages/react/src/SchemaRootProvider/SchemaRootProvider.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaRootProvider/SchemaRootProvider.tsx:35#SchemaRootProviderBase
pub fn p_SchemaRootProvider_SchemaRootProviderBase(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_id: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_further: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_context: V = V::Undef;
    let mut v_value_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    v_check_1 = destructure(v_props, &crate::lit!("id"), &crate::lit!("props"))?;
    v_part_2 = member(v_props, &crate::lit!("id"))?;
    v_id = v_part_2.clone();
    v_part_3 = member(v_props, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_props, &crate::lit!("children"))?;
    v_children = v_part_4.clone();
    v_port_5 = adapters::port("js.objectRest", &[(*v_props).clone(), arr(vec![crate::lit!("id"), crate::lit!("schema"), crate::lit!("children")])], "")?;
    v_further = v_port_5.clone();
    v_port_6 = adapters::port("js.items", &[values_of(&v_further)?], "")?;
    v_port_7 = adapters::port("react.useMemo", &[proc_value(p_SchemaRootProvider_SchemaRootProviderBase_lambda_84, vec![v_id.clone(), v_schema.clone(), v_further.clone()], ""), concatenate(&[arr(vec![v_id.clone(), v_schema.clone()]), v_port_6.clone()])], "React.useMemo")?;
    v_context = v_port_7.clone();
    v_value_8 = p_SchemaRootProvider_SchemaRootContext_value(&[], &[])?;
    v_port_9 = adapters::port("framework.element", &[member(&v_value_8, &crate::lit!("Provider"))?, obj(vec![("value", v_context.clone())]), v_children.clone()], "")?;
    return Ok(v_port_9.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaRootProvider (made once)
/// @origin @ui-schema/react@0.0.0/SchemaRootProvider/SchemaRootProvider.tsx:50#SchemaRootProvider (made once)
pub fn p_SchemaRootProvider_SchemaRootProvider_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("SchemaRootProvider_SchemaRootProvider_value"))?) {
        return Ok(property(&v_app, &crate::lit!("SchemaRootProvider_SchemaRootProvider_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[declared_value(proc_value(p_SchemaRootProvider_SchemaRootProviderBase, vec![], "SchemaRootProviderBase"), p_SchemaRootProvider_SchemaRootProviderBase as ProcFn)])?;
        let _ = put(&v_app, &crate::lit!("SchemaRootProvider_SchemaRootProvider_value"), v_r_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("SchemaRootProvider_SchemaRootProvider_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useSchemaRoot (packages/react/src/SchemaRootProvider/SchemaRootProvider.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaRootProvider/SchemaRootProvider.tsx:55#useSchemaRoot
pub fn p_SchemaRootProvider_useSchemaRoot(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_value_1 = p_SchemaRootProvider_SchemaRootContext_value(&[], &[])?;
    v_port_2 = adapters::port("react.useContext", &[v_value_1.clone()], "React.useContext")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// VirtualArrayRenderer (packages/react/src/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx:21#VirtualArrayRenderer
pub fn p_VirtualWidgetRenderer_VirtualArrayRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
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
    v_check_1 = destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("virtualWidgets"))?;
    v_virtualWidgets = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("binding"))?;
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
        v_port_10 = adapters::port("immutable.map", &[v_value.clone(), proc_value(p_VirtualWidgetRenderer_VirtualArrayRenderer_lambda_85, vec![v_items.clone(), v_schema.clone(), v_storeKeys.clone(), v_virtualWidgets.clone(), v_binding.clone()], "")], "value.map")?;
        v_port_11 = adapters::port("immutable.valueSeq", &[v_port_10.clone()], "")?;
        v_t_12 = v_port_11.clone();
    } else {
        v_t_12 = V::Null;
    }
    return Ok(v_t_12.clone());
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

/// VirtualWidgetRenderer (packages/react/src/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx:54#VirtualWidgetRenderer
pub fn p_VirtualWidgetRenderer_VirtualWidgetRenderer(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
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
    v_check_1 = destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_2 = member(v_props, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_props, &crate::lit!("value"))?;
    v_value = v_part_3.clone();
    v_part_4 = member(v_props, &crate::lit!("virtualWidgets"))?;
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
        v_port_17 = adapters::port("framework.element", &[v_Widget.clone(), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("value", v_value.clone())])]))?], "")?;
        v_t_18 = v_port_17.clone();
    } else {
        v_t_18 = V::Null;
    }
    return Ok(v_t_18.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaPluginsAdapterBuilder (packages/react/src/SchemaPluginsAdapter/SchemaPluginsAdapter.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaPluginsAdapter/SchemaPluginsAdapter.tsx:8#schemaPluginsAdapterBuilder
pub fn p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder(bound: &[V], args: &[V]) -> R {
    let v_schemaPlugins = args.get(0).unwrap_or(&V::Undef);
    return Ok(proc_value(p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_86, vec![(*v_schemaPlugins).clone()], "SchemaPluginsAdapter"));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isInvalid (packages/react/src/isInvalid/isInvalid.ts)
/// @origin @ui-schema/react@0.0.0/isInvalid/isInvalid.ts:38#isInvalid
pub fn p_isInvalid_isInvalid(bound: &[V], args: &[V]) -> R {
    let v_validity = args.get(0).unwrap_or(&V::Undef);
    let mut v_count_ = arg(args, 1);
    let mut v_r_1: V = V::Undef;
    if truthy(&is_undefined(&v_count_)) {
        v_count_ = V::Bool(false);
    }
    v_r_1 = p_isInvalid_searchRecursive(&[], &[(*v_validity).clone(), v_count_.clone()])?;
    return Ok(v_r_1.clone());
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
        v_field_1 = obj(vec![("name", crate::lit!("WidgetOverrideRenderer")), ("index", n(-1.0_f64)), ("plugin", V::Null), ("Component", proc_value(p_UIMeta_UIMetaContextObj_value_lambda_201, vec![], "Component"))]);
        v_port_2 = adapters::port("react.createContext", &[obj(vec![("t", proc_value(p_UIMeta_UIMetaContextObj_value_lambda_200, vec![], "t")), ("Next", v_field_1.clone())])], "React.createContext")?;
        let _ = put(&v_app, &crate::lit!("UIMeta_UIMetaContextObj_value"), v_port_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIMeta_UIMetaContextObj_value"))?);
    }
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

/// isRootProps (packages/react/src/WidgetEngine/WidgetEngine.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/WidgetEngine.tsx:79#isRootProps
pub fn p_WidgetEngine_isRootProps(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    return Ok(V::Bool(strict_eq(&member(v_props, &crate::lit!("isRoot"))?, &V::Bool(true))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// applyWidgetEngine_applyWidgetEngine_lambda_37 (packages/react/src/applyWidgetEngine/applyWidgetEngine.tsx)
/// @origin @ui-schema/react@0.0.0/applyWidgetEngine/applyWidgetEngine.tsx:34#applyWidgetEngine_applyWidgetEngine_lambda_37
pub fn p_applyWidgetEngine_applyWidgetEngine_lambda_37(bound: &[V], args: &[V]) -> R {
    let mut v_p = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_CustomWidget = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), merge_maps(&arr(vec![v_p.clone(), obj(vec![("WidgetOverride", v_CustomWidget.clone())])]))?], "")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// applyWidgetEngine_injectWidgetEngine_lambda_38 (packages/react/src/applyWidgetEngine/applyWidgetEngine.tsx)
/// @origin @ui-schema/react@0.0.0/applyWidgetEngine/applyWidgetEngine.tsx:51#applyWidgetEngine_injectWidgetEngine_lambda_38
pub fn p_applyWidgetEngine_injectWidgetEngine_lambda_38(bound: &[V], args: &[V]) -> R {
    let mut v_p = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_Wrapper = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_CustomWidget = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), merge_maps(&arr(vec![v_p.clone(), obj(vec![("StackWrapper", v_Wrapper.clone()), ("WidgetOverride", v_CustomWidget.clone())])]))?], "")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResourceProvider_SchemaResourceProviderBase_lambda_39 (packages/react/src/SchemaResourceProvider/SchemaResourceProvider.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaResourceProvider/SchemaResourceProvider.tsx:30#SchemaResourceProvider_SchemaResourceProviderBase_lambda_39
pub fn p_SchemaResourceProvider_SchemaResourceProviderBase_lambda_39(bound: &[V], args: &[V]) -> R {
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

/// scopeUpdaterInternals_scopeUpdaterInternals_lambda_40 (packages/react/src/storeScopeUpdater/scopeUpdaterInternals.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterInternals.ts:15#scopeUpdaterInternals_scopeUpdaterInternals_lambda_40
pub fn p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_40(bound: &[V], args: &[V]) -> R {
    let v_key = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&type_of(v_key), &crate::lit!("number")))) {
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

/// scopeUpdaterInternals_scopeUpdaterInternals_lambda_41 (packages/react/src/storeScopeUpdater/scopeUpdaterInternals.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterInternals.ts:16#scopeUpdaterInternals_scopeUpdaterInternals_lambda_41
pub fn p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_41(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.Map", &[], "Map")?;
    v_port_2 = adapters::port("immutable.Map", &[obj(vec![("self", v_port_1.clone())])], "Map")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// scopeUpdaterInternals_scopeUpdaterInternals2_lambda_42 (packages/react/src/storeScopeUpdater/scopeUpdaterInternals.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterInternals.ts:40#scopeUpdaterInternals_scopeUpdaterInternals2_lambda_42
pub fn p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_42(bound: &[V], args: &[V]) -> R {
    let v_key = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&type_of(v_key), &crate::lit!("number")))) {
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

/// scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43 (packages/react/src/storeScopeUpdater/scopeUpdaterInternals.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterInternals.ts:41#scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43
pub fn p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.Map", &[], "Map")?;
    v_port_2 = adapters::port("immutable.Map", &[obj(vec![("self", v_port_1.clone())])], "Map")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// scopeUpdaterValidity_scopeUpdaterValidity_lambda_44 (packages/react/src/storeScopeUpdater/scopeUpdaterValidity.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterValidity.ts:13#scopeUpdaterValidity_scopeUpdaterValidity_lambda_44
pub fn p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_44(bound: &[V], args: &[V]) -> R {
    let v_key = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&type_of(v_key), &crate::lit!("number")))) {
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

/// scopeUpdaterValidity_scopeUpdaterValidity_lambda_45 (packages/react/src/storeScopeUpdater/scopeUpdaterValidity.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterValidity.ts:14#scopeUpdaterValidity_scopeUpdaterValidity_lambda_45
pub fn p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_45(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.Map", &[obj(vec![])], "Map")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// scopeUpdaterValues_scopeUpdaterValues_lambda_46 (packages/react/src/storeScopeUpdater/scopeUpdaterValues.ts)
/// @origin @ui-schema/react@0.0.0/storeScopeUpdater/scopeUpdaterValues.ts:17#scopeUpdaterValues_scopeUpdaterValues_lambda_46
pub fn p_scopeUpdaterValues_scopeUpdaterValues_lambda_46(bound: &[V], args: &[V]) -> R {
    let v_key = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&type_of(v_key), &crate::lit!("number")))) {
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

/// storeUpdater_createActionsReducer_lambda_47 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:276#storeUpdater_createActionsReducer_lambda_47
pub fn p_storeUpdater_createActionsReducer_lambda_47(bound: &[V], args: &[V]) -> R {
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
    return Ok(proc_value(p_storeUpdater_createActionsReducer_lambda_47_lambda_227, vec![v_handlersMap.clone(), v_scope_1.clone()], ""));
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
        let _ = put(&v_app, &crate::lit!("storeUpdater_storeActionHandlersMap_value"), obj(vec![("list-item-add", proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_228, vec![], "list-item-add")), ("list-item-delete", proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_229, vec![], "list-item-delete")), ("list-item-move", proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_230, vec![], "list-item-move")), ("set", proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_231, vec![], "set")), ("update", proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_232, vec![], "update")), ("delete", proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_233, vec![], "delete"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("storeUpdater_storeActionHandlersMap_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// reducer (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:97#reducer
pub fn p_UIApi_reducer(bound: &[V], args: &[V]) -> R {
    let v_state = args.get(0).unwrap_or(&V::Undef);
    let v_action = args.get(1).unwrap_or(&V::Undef);
    let mut v_called_1: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&member(v_action, &crate::lit!("type"))?, &crate::lit!("SCHEMA_LOADED")))) {
        v_called_1 = call_text(&proc_value(p_UIApi_reducer_lambda_234, vec![(*v_state).clone(), (*v_action).clone()], ""), &[], "")?;
        return Ok(v_called_1.clone());
    } else {
        return Ok((*v_state).clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// initialState (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:69#initialState
pub fn p_UIApi_initialState(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_noCache: V = V::Undef;
    let mut v_cached: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_opt_10: V = V::Undef;
    let mut v_value_9: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_cachedRaw: V = V::Undef;
    let mut v_caught_11: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_e: V = V::Undef;
    let mut v_setting_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_r_17: V = V::Undef;
    let mut v_t_19: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("noCache"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("noCache"))?;
    if truthy(&is_undefined(&v_part_2)) {
        v_part_2 = V::Bool(false);
    }
    v_noCache = v_part_2.clone();
    v_cached = V::Undef;
    v_t_4 = not(&V::Bool(truthy(&v_noCache)));
    if truthy(&v_t_4) {
        v_port_3 = adapters::port("js.global.window", &[], "")?;
        v_t_4 = not(&is_undefined(&v_port_3));
    }
    v_t_6 = v_t_4.clone();
    if truthy(&V::Bool(truthy(&v_t_6))) {
        v_port_5 = adapters::port("js.global.window", &[], "")?;
        v_t_6 = not(&is_undefined(&member(&v_port_5, &crate::lit!("localStorage"))?));
    }
    if truthy(&V::Bool(truthy(&v_t_6))) {
        v_port_7 = adapters::port("js.global.window", &[], "")?;
        if truthy(&{ let t = V::Bool(strict_eq(&v_port_7, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_7) } }) {
            v_opt_10 = V::Undef;
        } else if truthy(&{ let t = V::Bool(strict_eq(&member(&v_port_7, &crate::lit!("localStorage"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_port_7, &crate::lit!("localStorage"))?) } }) {
            v_opt_10 = V::Undef;
        } else {
            v_value_9 = p_UIApi_schemaLocalCachePath_value(&[], &[])?;
            v_called_8 = method_call(&member(&v_port_7, &crate::lit!("localStorage"))?, &crate::lit!("getItem"), &[v_value_9.clone()], true, false, "window?.localStorage?.getItem")?;
            v_opt_10 = v_called_8.clone();
        }
        v_cachedRaw = v_opt_10.clone();
        if truthy(&V::Bool(truthy(&v_cachedRaw))) {
            v_caught_11 = V::Null;
            if truthy(&V::Bool(true)) {
                match adapters::port("js.JSON.parse", &[v_cachedRaw.clone()], "JSON.parse") { Ok(x) => { v_port_14 = x; } Err(e) => { v_caught_11 = e; } }
                if truthy(&V::Bool(!strict_eq(&v_caught_11, &V::Null))) {
                } else {
                    v_cached = v_port_14.clone();
                }
            }
            if truthy(&V::Bool(!strict_eq(&v_caught_11, &V::Null))) {
                v_e = (if truthy(&V::Bool(strict_eq(&kind_of(&v_caught_11), &crate::lit!("error")))) { get(&v_caught_11, "value")? } else { v_caught_11.clone() });
                v_setting_15 = crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?;
                if truthy(&V::Bool(strict_eq(&v_setting_15, &crate::lit!("development")))) {
                    v_port_16 = adapters::port("js.console.error", &[crate::lit!("invalid localStorage schema cache"), v_e.clone()], "console.error")?;
                }
            }
        }
    }
    if truthy(&V::Bool(truthy(&v_cached))) {
        v_r_17 = p_createMap_createOrderedMap(&[], &[v_cached.clone()])?;
        v_t_19 = v_r_17.clone();
    } else {
        v_port_18 = adapters::port("immutable.Map", &[], "Map")?;
        v_t_19 = v_port_18.clone();
    }
    v_port_20 = adapters::port("immutable.Map", &[obj(vec![("schemas", v_t_19.clone())])], "Map")?;
    return Ok(v_port_20.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIApi_UIApiProvider_lambda_48 (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:145#UIApi_UIApiProvider_lambda_48
pub fn p_UIApi_UIApiProvider_lambda_48(bound: &[V], args: &[V]) -> R {
    let mut v_url = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_loadSchema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_dispatch = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_noCache = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_value_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_value_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_value_6: V = V::Undef;
    let mut v_obj_7: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    v_value_1 = p_UIApi_schemasLoaded_value(&[], &[])?;
    v_t_3 = V::Bool(strict_eq(&member(&member(&v_value_1, &crate::lit!("schemas"))?, &v_url)?, &crate::lit!("start")));
    if truthy(&not(&v_t_3)) {
        v_value_2 = p_UIApi_schemasLoaded_value(&[], &[])?;
        v_t_3 = V::Bool(strict_eq(&member(&member(&v_value_2, &crate::lit!("schemas"))?, &v_url)?, &V::Bool(true)));
    }
    if truthy(&V::Bool(truthy(&v_t_3))) {
        v_value_4 = p_UIApi_schemasLoaded_value(&[], &[])?;
        v_port_5 = adapters::port("js.Promise.resolve", &[member(&member(&v_value_4, &crate::lit!("schemas"))?, &v_url)?], "Promise.resolve")?;
        return Ok(v_port_5.clone());
    } else {
        v_value_6 = p_UIApi_schemasLoaded_value(&[], &[])?;
        v_obj_7 = member(&v_value_6, &crate::lit!("schemas"))?;
        let _ = put(&v_obj_7, &v_url, crate::lit!("start")).map(|_| V::Null)?;
        v_called_8 = call_text(&v_loadSchema, &[v_url.clone()], "loadSchema")?;
        v_called_9 = method_call(&v_called_8, &crate::lit!("then"), &[proc_value(p_UIApi_UIApiProvider_lambda_48_lambda_235, vec![v_url.clone(), v_dispatch.clone(), v_noCache.clone()], "")], false, false, "")?;
        v_called_10 = method_call(&v_called_9, &crate::lit!("catch"), &[proc_value(p_UIApi_UIApiProvider_lambda_48_lambda_236, vec![v_url.clone()], "")], false, false, "")?;
        return Ok(v_called_10.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIApi_UIApiProvider_lambda_49 (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:166#UIApi_UIApiProvider_lambda_49
pub fn p_UIApi_UIApiProvider_lambda_49(bound: &[V], args: &[V]) -> R {
    let mut v_state = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_loadSchemaFn = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_state.clone(), crate::lit!("schemas")], "state.get")?;
    return Ok(obj(vec![("schemas", v_port_1.clone()), ("loadSchema", v_loadSchemaFn.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// extractValidity_extractValidity_lambda_50 (packages/react/src/UIStore/extractValidity.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/extractValidity.tsx:13#extractValidity_extractValidity_lambda_50
pub fn p_extractValidity_extractValidity_lambda_50(bound: &[V], args: &[V]) -> R {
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
        v_called_8 = method_call(&v_store, &crate::lit!("extractValidity"), &[member(&v_p, &crate::lit!("storeKeys"))?], true, false, "store?.extractValidity")?;
        v_opt_9 = v_called_8.clone();
    }
    v_t_10 = member(&v_p, &crate::lit!("showValidity"))?;
    v_port_11 = adapters::port("framework.element", &[v_Component.clone(), merge_maps(&arr(vec![v_p.clone(), obj(vec![("validity", v_opt_9.clone()), ("onChange", v_onChange.clone()), ("showValidity", (if truthy(&V::Bool(truthy(&v_t_10))) { v_t_10.clone() } else { v_showValidity.clone() }))])]))?], "")?;
    return Ok(v_port_11.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// extractValue_extractValue_lambda_51 (packages/react/src/UIStore/extractValue.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/extractValue.tsx:10#extractValue_extractValue_lambda_51
pub fn p_extractValue_extractValue_lambda_51(bound: &[V], args: &[V]) -> R {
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

/// UIStore_UIStore_value_lambda_52 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:65#UIStore_UIStore_value_lambda_52
pub fn p_UIStore_UIStore_value_lambda_52(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    let mut v_values: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    v_values = member(v_this, &crate::lit!("values"))?;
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

/// UIStore_UIStore_value_lambda_53 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:71#UIStore_UIStore_value_lambda_53
pub fn p_UIStore_UIStore_value_lambda_53(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    return Ok(member(v_this, &crate::lit!("values"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStore_UIStore_value_lambda_54 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:74#UIStore_UIStore_value_lambda_54
pub fn p_UIStore_UIStore_value_lambda_54(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    return Ok(member(v_this, &crate::lit!("internals"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStore_UIStore_value_lambda_55 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:77#UIStore_UIStore_value_lambda_55
pub fn p_UIStore_UIStore_value_lambda_55(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    return Ok(member(v_this, &crate::lit!("validity"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStore_UIStore_value_lambda_56 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:80#UIStore_UIStore_value_lambda_56
pub fn p_UIStore_UIStore_value_lambda_56(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    let v_storeKeys = args.get(1).unwrap_or(&V::Undef);
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_getValues_getValues(&[], &[(*v_storeKeys).clone(), (*v_this).clone()])?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStore_UIStore_value_lambda_57 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:83#UIStore_UIStore_value_lambda_57
pub fn p_UIStore_UIStore_value_lambda_57(bound: &[V], args: &[V]) -> R {
    let v_this = args.get(0).unwrap_or(&V::Undef);
    let v_storeKeys = args.get(1).unwrap_or(&V::Undef);
    let mut v_called_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_called_1 = method_call(v_this, &crate::lit!("getValidity"), &[], false, false, "this.getValidity")?;
    v_r_2 = p_getValidity_getValidity(&[], &[(*v_storeKeys).clone(), v_called_1.clone()])?;
    return Ok(v_r_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIStore_addNestKey_lambda_58 (packages/react/src/UIStore/UIStore.ts)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStore.ts:161#UIStore_addNestKey_lambda_58
pub fn p_UIStore_addNestKey_lambda_58(bound: &[V], args: &[V]) -> R {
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

/// UIStoreProvider_UIConfigProvider_lambda_59 (packages/react/src/UIStore/UIStoreProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStore/UIStoreProvider.tsx:23#UIStoreProvider_UIConfigProvider_lambda_59
pub fn p_UIStoreProvider_UIConfigProvider_lambda_59(bound: &[V], args: &[V]) -> R {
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

/// UIStoreActionsProvider_UIStoreActionsProvider_lambda_60 (packages/react/src/UIStoreActions/UIStoreActionsProvider.tsx)
/// @origin @ui-schema/react@0.0.0/UIStoreActions/UIStoreActionsProvider.tsx:19#UIStoreActionsProvider_UIStoreActionsProvider_lambda_60
pub fn p_UIStoreActionsProvider_UIStoreActionsProvider_lambda_60(bound: &[V], args: &[V]) -> R {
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

/// useIsomorphicLayoutEffect (made once)
/// @origin @ui-schema/react@0.0.0/Utils/useDebounceValue/useDebounceValue.ts:3#useIsomorphicLayoutEffect (made once)
pub fn p_useDebounceValue_useIsomorphicLayoutEffect_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("useDebounceValue_useIsomorphicLayoutEffect_value"))?) {
        return Ok(property(&v_app, &crate::lit!("useDebounceValue_useIsomorphicLayoutEffect_value"))?);
    } else {
        v_port_1 = adapters::port("js.global.window", &[], "")?;
        v_t_3 = not(&is_undefined(&v_port_1));
        if truthy(&v_t_3) {
            v_port_2 = adapters::port("js.global.window", &[], "")?;
            v_t_3 = not(&is_undefined(&member(&v_port_2, &crate::lit!("document"))?));
        }
        if truthy(&V::Bool(truthy(&v_t_3))) {
            v_port_4 = adapters::port("react.value.useLayoutEffect", &[], "")?;
            v_t_6 = v_port_4.clone();
        } else {
            v_port_5 = adapters::port("react.value.useEffect", &[], "")?;
            v_t_6 = v_port_5.clone();
        }
        let _ = put(&v_app, &crate::lit!("useDebounceValue_useIsomorphicLayoutEffect_value"), v_t_6.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("useDebounceValue_useIsomorphicLayoutEffect_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useDebounceValue_useDebounceValue_lambda_61 (packages/react/src/Utils/useDebounceValue/useDebounceValue.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useDebounceValue/useDebounceValue.ts:27#useDebounceValue_useDebounceValue_lambda_61
pub fn p_useDebounceValue_useDebounceValue_lambda_61(bound: &[V], args: &[V]) -> R {
    let mut v_setBounceVal = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_timer = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setBounceVal, &[obj(vec![("changed", V::Bool(false)), ("value", v_value.clone())])], "setBounceVal")?;
    return Ok(proc_value(p_useDebounceValue_useDebounceValue_lambda_61_lambda_237, vec![v_timer.clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useDebounceValue_useDebounceValue_lambda_62 (packages/react/src/Utils/useDebounceValue/useDebounceValue.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useDebounceValue/useDebounceValue.ts:32#useDebounceValue_useDebounceValue_lambda_62
pub fn p_useDebounceValue_useDebounceValue_lambda_62(bound: &[V], args: &[V]) -> R {
    let mut v_bounceVal = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_timer = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_setter = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_debounceTime = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_port_1: V = V::Undef;
    if truthy(&{ let t = is_undefined(&member(&v_bounceVal, &crate::lit!("value"))?); if truthy(&t) { t } else { not(&V::Bool(truthy(&member(&v_bounceVal, &crate::lit!("changed"))?))) } }) {
        return Ok(V::Undef);
    } else {
        v_port_1 = adapters::port("js.setTimeout", &[proc_value(p_useDebounceValue_useDebounceValue_lambda_62_lambda_238, vec![v_setter.clone(), v_bounceVal.clone()], ""), v_debounceTime.clone()], "setTimeout")?;
        let _ = put(&v_timer, &crate::lit!("current"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(proc_value(p_useDebounceValue_useDebounceValue_lambda_62_lambda_239, vec![v_timer.clone()], ""));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useDebounceValue_useDebounceValue_lambda_63 (packages/react/src/Utils/useDebounceValue/useDebounceValue.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useDebounceValue/useDebounceValue.ts:43#useDebounceValue_useDebounceValue_lambda_63
pub fn p_useDebounceValue_useDebounceValue_lambda_63(bound: &[V], args: &[V]) -> R {
    let mut v_currentVal = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_bounceVal = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_timer = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_setter = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_port_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&member(&v_bounceVal, &crate::lit!("value"))?, &v_currentVal))) {
        return Ok(V::Undef);
    } else {
        v_port_1 = adapters::port("js.clearTimeout", &[member(&v_timer, &crate::lit!("current"))?], "clearTimeout")?;
        v_called_2 = call_text(&v_setter, &[member(&v_bounceVal, &crate::lit!("value"))?], "setter")?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useDebounceValue_useDebounceValue_lambda_64 (packages/react/src/Utils/useDebounceValue/useDebounceValue.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useDebounceValue/useDebounceValue.ts:49#useDebounceValue_useDebounceValue_lambda_64
pub fn p_useDebounceValue_useDebounceValue_lambda_64(bound: &[V], args: &[V]) -> R {
    let mut v_nextVal = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_setBounceVal = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setBounceVal, &[obj(vec![("changed", V::Bool(true)), ("value", v_nextVal.clone())])], "setBounceVal")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidityReporter_ValidityReporter_lambda_65 (packages/react/src/ValidityReporter/ValidityReporter.tsx)
/// @origin @ui-schema/react@0.0.0/ValidityReporter/ValidityReporter.tsx:13#ValidityReporter_ValidityReporter_lambda_65
pub fn p_ValidityReporter_ValidityReporter_lambda_65(bound: &[V], args: &[V]) -> R {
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

/// ValidityReporter_ValidityReporter_lambda_66 (packages/react/src/ValidityReporter/ValidityReporter.tsx)
/// @origin @ui-schema/react@0.0.0/ValidityReporter/ValidityReporter.tsx:30#ValidityReporter_ValidityReporter_lambda_66
pub fn p_ValidityReporter_ValidityReporter_lambda_66(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    return Ok(proc_value(p_ValidityReporter_ValidityReporter_lambda_66_lambda_241, vec![v_onChange.clone(), v_storeKeys.clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NextPlugin_useNext_lambda_67 (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:47#NextPlugin_useNext_lambda_67
pub fn p_NextPlugin_useNext_lambda_67(bound: &[V], args: &[V]) -> R {
    let mut v_WidgetRenderer = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_widgetPlugins = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_NextPlugin_makeNext(&[], &[v_WidgetRenderer.clone(), v_widgetPlugins.clone()])?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NextPlugin_makeNext_lambda_68 (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:71#NextPlugin_makeNext_lambda_68
pub fn p_NextPlugin_makeNext_lambda_68(bound: &[V], args: &[V]) -> R {
    let mut v_i = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("js.new.Error", &[add(&add(&crate::lit!("WidgetPlugin overflow, no plugin at "), &string_of(&add(&v_i, &n(1.0_f64))?)?)?, &crate::lit!("."))?], "")?;
    return Err(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NextPlugin_makeNext_lambda_69 (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:76#NextPlugin_makeNext_lambda_69
pub fn p_NextPlugin_makeNext_lambda_69(bound: &[V], args: &[V]) -> R {
    let mut v_props = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_Next = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_NextNextComponent = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("framework.element", &[v_Next.clone(), merge_maps(&arr(vec![v_props.clone(), obj(vec![("Next", v_NextNextComponent.clone())])]))?], "")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NextPlugin_makeNext_lambda_70 (packages/react/src/WidgetEngine/NextPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetEngine/NextPlugin.tsx:95#NextPlugin_makeNext_lambda_70
pub fn p_NextPlugin_makeNext_lambda_70(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("js.new.Error", &[crate::lit!("WidgetPlugin overflow, no plugins and no WidgetRenderer.")], "")?;
    return Err(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetRenderer_WidgetRenderer_lambda_71 (packages/react/src/WidgetRenderer/WidgetRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetRenderer/WidgetRenderer.tsx:54#WidgetRenderer_WidgetRenderer_lambda_71
pub fn p_WidgetRenderer_WidgetRenderer_lambda_71(bound: &[V], args: &[V]) -> R {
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

/// WidgetRenderer_WidgetRenderer_lambda_72 (packages/react/src/WidgetRenderer/WidgetRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/WidgetRenderer/WidgetRenderer.tsx:59#WidgetRenderer_WidgetRenderer_lambda_72
pub fn p_WidgetRenderer_WidgetRenderer_lambda_72(bound: &[V], args: &[V]) -> R {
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

/// useSchemaCombine_handleSchemaCombine_lambda_73 (packages/react/src/CombiningHandler/useSchemaCombine.ts)
/// @origin @ui-schema/react@0.0.0/CombiningHandler/useSchemaCombine.ts:19#useSchemaCombine_handleSchemaCombine_lambda_73
pub fn p_useSchemaCombine_handleSchemaCombine_lambda_73(bound: &[V], args: &[V]) -> R {
    let mut v_subSchema = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_validate = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_left_5: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_allOf1: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    v_left_5 = member(&v_scope_1, &crate::lit!("schema"))?;
    v_port_1 = adapters::port("immutable.delete", &[v_subSchema.clone(), crate::lit!("if")], "subSchema.delete")?;
    v_port_2 = adapters::port("immutable.delete", &[v_port_1.clone(), crate::lit!("else")], "")?;
    v_port_3 = adapters::port("immutable.delete", &[v_port_2.clone(), crate::lit!("then")], "")?;
    v_port_4 = adapters::port("immutable.delete", &[v_port_3.clone(), crate::lit!("allOf")], "")?;
    v_r_6 = p_mergeSchema_mergeSchema(&[], &[v_left_5.clone(), v_port_4.clone()])?;
    let _ = put(&v_scope_1, &crate::lit!("schema"), v_r_6.clone()).map(|_| V::Null)?;
    v_r_7 = p_handleIfElseThen_handleIfElseThen(&[], &[v_subSchema.clone(), v_value.clone(), member(&v_scope_1, &crate::lit!("schema"))?, obj(vec![("validate", v_validate.clone())])])?;
    let _ = put(&v_scope_1, &crate::lit!("schema"), v_r_7.clone()).map(|_| V::Null)?;
    v_port_8 = adapters::port("immutable.get", &[v_subSchema.clone(), crate::lit!("allOf")], "subSchema.get")?;
    v_allOf1 = v_port_8.clone();
    if truthy(&V::Bool(truthy(&v_allOf1))) {
        v_port_9 = adapters::port("immutable.forEach", &[v_allOf1.clone(), proc_value(p_useSchemaCombine_handleSchemaCombine_lambda_73_lambda_242, vec![v_value.clone(), v_validate.clone(), v_scope_1.clone()], "")], "allOf1.forEach")?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useSchemaCombine_useSchemaCombine_lambda_74 (packages/react/src/CombiningHandler/useSchemaCombine.ts)
/// @origin @ui-schema/react@0.0.0/CombiningHandler/useSchemaCombine.ts:48#useSchemaCombine_useSchemaCombine_lambda_74
pub fn p_useSchemaCombine_useSchemaCombine_lambda_74(bound: &[V], args: &[V]) -> R {
    let mut v_validate = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_t_4: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    v_t_4 = v_validate.clone();
    if truthy(&V::Bool(truthy(&v_t_4))) {
        v_port_1 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
        v_t_3 = v_port_1.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_3)))) {
            v_port_2 = adapters::port("immutable.OrderedMap.isOrderedMap", &[v_value.clone()], "OrderedMap.isOrderedMap")?;
            v_t_3 = v_port_2.clone();
        }
        v_t_4 = v_t_3.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_4))) {
        v_r_5 = p_useSchemaCombine_handleSchemaCombine(&[], &[v_validate.clone(), v_schema.clone(), v_value.clone()])?;
        v_t_6 = v_r_5.clone();
    } else {
        v_t_6 = v_schema.clone();
    }
    return Ok(v_t_6.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DefaultHandler_DefaultHandler_lambda_75 (packages/react/src/DefaultHandler/DefaultHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DefaultHandler/DefaultHandler.tsx:22#DefaultHandler_DefaultHandler_lambda_75
pub fn p_DefaultHandler_DefaultHandler_lambda_75(bound: &[V], args: &[V]) -> R {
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
            v_called_1 = call_text(&v_onChange, &[obj(vec![("type", crate::lit!("update")), ("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value"), crate::lit!("internal")])), ("updater", proc_value(p_DefaultHandler_DefaultHandler_lambda_75_lambda_244, vec![v_defaultVal.clone()], "updater"))])], "onChange")?;
        } else {
            v_called_2 = call_text(&v_onChange, &[obj(vec![("type", crate::lit!("update")), ("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("internal")])), ("updater", proc_value(p_DefaultHandler_DefaultHandler_lambda_75_lambda_245, vec![], "updater"))])], "onChange")?;
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DependentRenderer (packages/react/src/DependentHandler/DependentHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DependentHandler/DependentHandler.tsx:12#DependentRenderer
pub fn p_DependentHandler_DependentRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_dependencies: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_dependentSchemas: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_dependentRequired: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_Next: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_scope_7: V = V::Undef;
    let mut v_check_8: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_r_11: V = V::Undef;
    let mut v_check_12: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_store: V = V::Undef;
    let mut v_opt_15: V = V::Undef;
    let mut v_called_14: V = V::Undef;
    let mut v_opt_17: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_t_20: V = V::Undef;
    let mut v_opt_19: V = V::Undef;
    let mut v_called_18: V = V::Undef;
    let mut v_currentValues: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("dependencies"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("dependencies"))?;
    v_dependencies = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("dependentSchemas"))?;
    v_dependentSchemas = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("dependentRequired"))?;
    v_dependentRequired = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("Next"))?;
    v_Next = v_part_5.clone();
    v_port_6 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("dependencies"), crate::lit!("dependentSchemas"), crate::lit!("dependentRequired"), crate::lit!("Next")])], "")?;
    v_props = v_port_6.clone();
    v_scope_7 = obj(vec![]);
    v_check_8 = destructure(&v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_9 = member(&v_props, &crate::lit!("schema"))?;
    v_schema = v_part_9.clone();
    v_part_10 = member(&v_props, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_10.clone();
    v_r_11 = p_UIStoreProvider_useUIStore(&[], &[])?;
    v_check_12 = destructure(&v_r_11, &crate::lit!("store"), &V::Null)?;
    v_part_13 = member(&v_r_11, &crate::lit!("store"))?;
    v_store = v_part_13.clone();
    if truthy(&V::Bool(truthy(&member(&v_storeKeys, &crate::lit!("size"))?))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_store, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_store) } }) {
            v_opt_15 = V::Undef;
        } else {
            v_called_14 = method_call(&v_store, &crate::lit!("getValues"), &[], true, false, "store?.getValues")?;
            v_opt_15 = v_called_14.clone();
        }
        if truthy(&{ let t = V::Bool(strict_eq(&v_store, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_store) } }) {
            v_opt_17 = V::Undef;
        } else if truthy(&{ let t = V::Bool(strict_eq(&v_opt_15, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_15) } }) {
            v_opt_17 = V::Undef;
        } else {
            v_port_16 = adapters::port("immutable.getIn", &[v_opt_15.clone(), v_storeKeys.clone()], "")?;
            v_opt_17 = v_port_16.clone();
        }
        v_t_20 = v_opt_17.clone();
    } else {
        if truthy(&{ let t = V::Bool(strict_eq(&v_store, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_store) } }) {
            v_opt_19 = V::Undef;
        } else {
            v_called_18 = method_call(&v_store, &crate::lit!("getValues"), &[], true, false, "store?.getValues")?;
            v_opt_19 = v_called_18.clone();
        }
        v_t_20 = v_opt_19.clone();
    }
    v_currentValues = v_t_20.clone();
    v_port_21 = adapters::port("react.useMemo", &[proc_value(p_DependentHandler_DependentRenderer_lambda_246, vec![v_schema.clone(), v_currentValues.clone(), v_dependencies.clone(), v_dependentSchemas.clone(), v_dependentRequired.clone(), v_scope_7.clone()], ""), arr(vec![v_currentValues.clone(), v_schema.clone(), v_dependencies.clone(), v_dependentSchemas.clone(), v_dependentRequired.clone()])], "React.useMemo")?;
    let _ = put(&v_scope_7, &crate::lit!("parsedSchema"), v_port_21.clone()).map(|_| V::Null)?;
    v_port_22 = adapters::port("framework.element", &[member(&v_Next, &crate::lit!("Component"))?, merge_maps(&arr(vec![v_props.clone(), obj(vec![("schema", member(&v_scope_7, &crate::lit!("parsedSchema"))?)])]))?], "")?;
    return Ok(v_port_22.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// InjectSplitSchemaPlugin_InjectSplitSchemaPlugin_lambda_76 (packages/react/src/InjectSplitSchemaPlugin/InjectSplitSchemaPlugin.tsx)
/// @origin @ui-schema/react@0.0.0/InjectSplitSchemaPlugin/InjectSplitSchemaPlugin.tsx:22#InjectSplitSchemaPlugin_InjectSplitSchemaPlugin_lambda_76
pub fn p_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin_lambda_76(bound: &[V], args: &[V]) -> R {
    let v_k = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("js.String", &[(*v_k).clone()], "String")?;
    v_r_2 = p_escapePointer_escapePointer(&[], &[v_port_1.clone()])?;
    return Ok(v_r_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ObjectRenderer_ObjectRendererBase_lambda_77 (packages/react/src/ObjectRenderer/ObjectRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/ObjectRenderer/ObjectRenderer.tsx:25#ObjectRenderer_ObjectRendererBase_lambda_77
pub fn p_ObjectRenderer_ObjectRendererBase_lambda_77(bound: &[V], args: &[V]) -> R {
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

/// parseRefs_parseRefs_lambda_78 (packages/react/src/ReferencingHandler/parseRefs.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:181#parseRefs_parseRefs_lambda_78
pub fn p_parseRefs_parseRefs_lambda_78(bound: &[V], args: &[V]) -> R {
    let mut v_refPref = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_scope_2 = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_v: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    if truthy(&is_undefined(&v_refPref)) {
        v_port_1 = adapters::port("immutable.List", &[], "List")?;
        v_refPref = v_port_1.clone();
    }
    v_port_2 = adapters::port("immutable.get", &[member(&v_scope_2, &crate::lit!("schema"))?, crate::lit!("version")], "schema.get")?;
    v_v = (if truthy(&V::Bool(truthy(&v_port_2))) { v_port_2.clone() } else { crate::lit!("*") });
    v_port_3 = adapters::port("immutable.contains", &[v_refPref.clone(), v_v.clone()], "")?;
    if truthy(&not(&V::Bool(truthy(&v_port_3)))) {
        v_port_4 = adapters::port("immutable.push", &[v_refPref.clone(), v_v.clone()], "")?;
        v_refPref = v_port_4.clone();
    }
    return Ok(v_refPref.clone());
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
    let mut v_port_1: V = V::Undef;
    let mut v_scope_2: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_list_4: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_acc_6: V = V::Undef;
    let mut v_i_5: V = V::Undef;
    let mut v_keyword: V = V::Undef;
    let mut v_ret_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_schemaCond: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_value_12: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_r_14: V = V::Undef;
    let mut v_resCheckSchema: V = V::Undef;
    let mut v_obj_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_obj_17: V = V::Undef;
    let mut v_value_18: V = V::Undef;
    let mut v_r_19: V = V::Undef;
    let mut v_value_20: V = V::Undef;
    let mut v_r_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_items: V = V::Undef;
    let mut v_t_24: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_r_25: V = V::Undef;
    let mut v_itemsSchema: V = V::Undef;
    let mut v_obj_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_obj_28: V = V::Undef;
    if truthy(&is_undefined(&v_recursive)) {
        v_recursive = V::Bool(false);
    }
    if truthy(&is_undefined(&v_pending)) {
        v_port_1 = adapters::port("immutable.Map", &[], "Map")?;
        v_pending = v_port_1.clone();
    }
    v_scope_2 = obj(vec![]);
    let _ = put(&v_scope_2, &crate::lit!("res"), obj(vec![("schema", (*v_schema).clone()), ("pending", v_pending.clone())])).map(|_| V::Null)?;
    v_value_3 = p_parseRefs_checkSchema_value(&[], &[])?;
    v_list_4 = keys_of(&v_value_3)?;
    if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_list_4), &crate::lit!("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_list_4, &crate::lit!("forEach"))?), &crate::lit!("function")))) } else { t } }) {
        v_port_7 = adapters::port("js.new.TypeError", &[crate::lit!("Object.keys(checkSchema).forEach is not a function")], "")?;
        return Err(v_port_7.clone());
    } else {
        v_acc_6 = V::Null;
        v_i_5 = n(1.0_f64);
        while truthy(&compare("le", &v_i_5, &count(&coalesce(&v_list_4, &arr(vec![])))?)?) {
            v_keyword = at(&v_list_4, &v_i_5)?;
            v_ret_8 = V::Null;
            if truthy(&V::Bool(true)) {
            } else {
                v_i_5 = add(&v_i_5, &n(1.0_f64))?;
                continue;
            }
            v_port_9 = adapters::port("immutable.get", &[member(&member(&v_scope_2, &crate::lit!("res"))?, &crate::lit!("schema"))?, v_keyword.clone()], "res.schema.get")?;
            v_schemaCond = v_port_9.clone();
            v_t_11 = v_schemaCond.clone();
            if truthy(&V::Bool(truthy(&v_t_11))) {
                v_port_10 = adapters::port("immutable.Map.isMap", &[v_schemaCond.clone()], "Map.isMap")?;
                v_t_11 = v_port_10.clone();
            }
            if truthy(&V::Bool(truthy(&v_t_11))) {
            } else {
                v_i_5 = add(&v_i_5, &n(1.0_f64))?;
                continue;
            }
            v_value_12 = p_parseRefs_checkSchema_value(&[], &[])?;
            v_t_13 = member(&v_value_12, &v_keyword)?;
            v_r_14 = p_parseRefs_parseRefs(&[], &[v_schemaCond.clone(), (*v_context).clone(), (if truthy(&V::Bool(truthy(&v_t_13))) { v_t_13.clone() } else { v_recursive.clone() }), member(&member(&v_scope_2, &crate::lit!("res"))?, &crate::lit!("pending"))?])?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_14), &crate::lit!("error")))) {
            } else {
                v_resCheckSchema = v_r_14.clone();
                v_obj_15 = member(&v_scope_2, &crate::lit!("res"))?;
                v_port_16 = adapters::port("immutable.set", &[member(&member(&v_scope_2, &crate::lit!("res"))?, &crate::lit!("schema"))?, v_keyword.clone(), member(&v_resCheckSchema, &crate::lit!("schema"))?], "res.schema.set")?;
                let _ = put(&v_obj_15, &crate::lit!("schema"), v_port_16.clone()).map(|_| V::Null)?;
                v_obj_17 = member(&v_scope_2, &crate::lit!("res"))?;
                let _ = put(&v_obj_17, &crate::lit!("pending"), member(&v_resCheckSchema, &crate::lit!("pending"))?).map(|_| V::Null)?;
                v_i_5 = add(&v_i_5, &n(1.0_f64))?;
                continue;
            }
            return Ok(v_r_14.clone());
        }
        v_value_18 = p_parseRefs_checkConditionalNestedMapSchema_value(&[], &[])?;
        v_r_19 = p_parseRefs_handleResolve(&[], &[v_value_18.clone(), proc_value(p_parseRefs_parseRefsInConditionalKeywords_lambda_247, vec![], ""), member(&member(&v_scope_2, &crate::lit!("res"))?, &crate::lit!("schema"))?, (*v_context).clone(), V::Bool(true), member(&member(&v_scope_2, &crate::lit!("res"))?, &crate::lit!("pending"))?])?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_19), &crate::lit!("error")))) {
            return Ok(v_r_19.clone());
        } else {
            let _ = put(&v_scope_2, &crate::lit!("res"), v_r_19.clone()).map(|_| V::Null)?;
            v_value_20 = p_parseRefs_checkConditionalNestedArraySchema_value(&[], &[])?;
            v_r_21 = p_parseRefs_handleResolve(&[], &[v_value_20.clone(), proc_value(p_parseRefs_parseRefsInConditionalKeywords_lambda_248, vec![], ""), member(&member(&v_scope_2, &crate::lit!("res"))?, &crate::lit!("schema"))?, (*v_context).clone(), v_recursive.clone(), member(&member(&v_scope_2, &crate::lit!("res"))?, &crate::lit!("pending"))?])?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_21), &crate::lit!("error")))) {
                return Ok(v_r_21.clone());
            } else {
                let _ = put(&v_scope_2, &crate::lit!("res"), v_r_21.clone()).map(|_| V::Null)?;
                v_port_22 = adapters::port("immutable.get", &[member(&member(&v_scope_2, &crate::lit!("res"))?, &crate::lit!("schema"))?, crate::lit!("items")], "res.schema.get")?;
                v_items = v_port_22.clone();
                v_t_24 = v_items.clone();
                if truthy(&V::Bool(truthy(&v_t_24))) {
                    v_port_23 = adapters::port("immutable.Map.isMap", &[v_items.clone()], "Map.isMap")?;
                    v_t_24 = v_port_23.clone();
                }
                if truthy(&V::Bool(truthy(&v_t_24))) {
                    v_r_25 = p_parseRefs_parseRefs(&[], &[v_items.clone(), (*v_context).clone(), v_recursive.clone(), member(&member(&v_scope_2, &crate::lit!("res"))?, &crate::lit!("pending"))?])?;
                    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_25), &crate::lit!("error")))) {
                        return Ok(v_r_25.clone());
                    } else {
                        v_itemsSchema = v_r_25.clone();
                        v_obj_26 = member(&v_scope_2, &crate::lit!("res"))?;
                        v_port_27 = adapters::port("immutable.set", &[member(&member(&v_scope_2, &crate::lit!("res"))?, &crate::lit!("schema"))?, crate::lit!("items"), member(&v_itemsSchema, &crate::lit!("schema"))?], "res.schema.set")?;
                        let _ = put(&v_obj_26, &crate::lit!("schema"), v_port_27.clone()).map(|_| V::Null)?;
                        v_obj_28 = member(&v_scope_2, &crate::lit!("res"))?;
                        let _ = put(&v_obj_28, &crate::lit!("pending"), member(&v_itemsSchema, &crate::lit!("pending"))?).map(|_| V::Null)?;
                    }
                }
                return Ok(member(&v_scope_2, &crate::lit!("res"))?);
            }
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
    let mut v_port_1: V = V::Undef;
    let mut v_res: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_value_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    if truthy(&is_undefined(&v_recursive)) {
        v_recursive = V::Bool(false);
    }
    if truthy(&is_undefined(&v_pending)) {
        v_port_1 = adapters::port("immutable.Map", &[], "Map")?;
        v_pending = v_port_1.clone();
    }
    v_res = obj(vec![("schema", (*v_schema).clone()), ("pending", v_pending.clone())]);
    v_value_2 = p_parseRefs_checkNestedMapSchema_value(&[], &[])?;
    v_r_3 = p_parseRefs_handleResolve(&[], &[v_value_2.clone(), proc_value(p_parseRefs_parseRefsInRenderingKeywords_lambda_249, vec![], ""), member(&v_res, &crate::lit!("schema"))?, (*v_context).clone(), v_recursive.clone(), member(&v_res, &crate::lit!("pending"))?])?;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_3), &crate::lit!("error")))) {
        return Ok(v_r_3.clone());
    } else {
        v_res = v_r_3.clone();
        v_value_4 = p_parseRefs_checkNestedArraySchema_value(&[], &[])?;
        v_r_5 = p_parseRefs_handleResolve(&[], &[v_value_4.clone(), proc_value(p_parseRefs_parseRefsInRenderingKeywords_lambda_250, vec![], ""), member(&v_res, &crate::lit!("schema"))?, (*v_context).clone(), v_recursive.clone(), member(&v_res, &crate::lit!("pending"))?])?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_5), &crate::lit!("error")))) {
            return Ok(v_r_5.clone());
        } else {
            v_res = v_r_5.clone();
            return Ok(v_res.clone());
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// resolveRef_resolveRef_lambda_79 (packages/react/src/ReferencingHandler/resolveRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/resolveRef.ts:69#resolveRef_resolveRef_lambda_79
pub fn p_resolveRef_resolveRef_lambda_79(bound: &[V], args: &[V]) -> R {
    let mut v_def = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_ref = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    v_called_1 = method_call(&v_def, &crate::lit!("get"), &[crate::lit!("id")], false, false, "def.get")?;
    v_t_3 = V::Bool(strict_eq(&v_called_1, &v_ref));
    if truthy(&not(&v_t_3)) {
        v_called_2 = method_call(&v_def, &crate::lit!("get"), &[crate::lit!("$id")], false, false, "def.get")?;
        v_t_3 = V::Bool(strict_eq(&v_called_2, &v_ref));
    }
    v_t_5 = v_t_3.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_5)))) {
        v_called_4 = method_call(&v_def, &crate::lit!("get"), &[crate::lit!("$anchor")], false, false, "def.get")?;
        v_t_5 = V::Bool(strict_eq(&v_called_4, &substring(&v_ref, &n(2.0_f64), &V::Undef)?));
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// removeFragmentFromRevUrl (packages/react/src/ReferencingHandler/schemaRefUtils.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/schemaRefUtils.ts:15#removeFragmentFromRevUrl
pub fn p_schemaRefUtils_removeFragmentFromRevUrl(bound: &[V], args: &[V]) -> R {
    let v_url = args.get(0).unwrap_or(&V::Undef);
    let mut v_called_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_called_2 = method_call(v_url, &crate::lit!("indexOf"), &[crate::lit!("#/")], false, false, "url.indexOf")?;
    if truthy(&V::Bool(!strict_eq(&v_called_2, &n(-1.0_f64)))) {
        v_called_3 = method_call(v_url, &crate::lit!("indexOf"), &[crate::lit!("#/")], false, false, "url.indexOf")?;
        v_t_7 = add(&v_called_3, &n(2.0_f64))?;
    } else {
        v_called_4 = method_call(v_url, &crate::lit!("indexOf"), &[crate::lit!("#")], false, false, "url.indexOf")?;
        if truthy(&V::Bool(!strict_eq(&v_called_4, &n(-1.0_f64)))) {
            v_called_5 = method_call(v_url, &crate::lit!("indexOf"), &[crate::lit!("#")], false, false, "url.indexOf")?;
            v_t_6 = add(&v_called_5, &n(1.0_f64))?;
        } else {
            v_t_6 = n(0.0_f64);
        }
        v_t_7 = v_t_6.clone();
    }
    v_called_1 = method_call(v_url, &crate::lit!("slice"), &[v_t_7.clone()], false, false, "url.slice")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useSchemaNetworkRef_useSchemaNetworkRef_lambda_80 (packages/react/src/ReferencingHandler/useSchemaNetworkRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/useSchemaNetworkRef.ts:34#useSchemaNetworkRef_useSchemaNetworkRef_lambda_80
pub fn p_useSchemaNetworkRef_useSchemaNetworkRef_lambda_80(bound: &[V], args: &[V]) -> R {
    let mut v_ref = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_rootId = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_versions = if bound.is_empty() { arg(args, 2) } else { arg(args, 2) };
    let mut v_id = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 0) };
    let mut v_loader = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 1) };
    let mut v_r_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_cleanUrl: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_setting_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    if truthy(&is_undefined(&v_rootId)) {
        v_rootId = crate::lit!("#");
    }
    if truthy(&is_undefined(&v_versions)) {
        v_versions = V::Undef;
    }
    v_r_1 = p_useSchemaNetworkRef_getUrls(&[], &[v_ref.clone(), (if truthy(&V::Bool(strict_eq(&v_rootId, &crate::lit!("#")))) { v_id.clone() } else { v_rootId.clone() })])?;
    v_check_2 = destructure(&v_r_1, &crate::lit!("cleanUrl"), &V::Null)?;
    v_part_3 = member(&v_r_1, &crate::lit!("cleanUrl"))?;
    v_cleanUrl = v_part_3.clone();
    if truthy(&{ let t = V::Bool(truthy(&v_loader)); if truthy(&t) { V::Bool(truthy(&v_cleanUrl)) } else { t } }) {
        v_called_4 = call_text(&v_loader, &[v_cleanUrl.clone(), v_versions.clone()], "loader")?;
        v_called_5 = method_call(&v_called_4, &crate::lit!("then"), &[], false, false, "")?;
    }
    if truthy(&not(&V::Bool(truthy(&v_loader)))) {
        v_setting_6 = crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?;
        if truthy(&V::Bool(strict_eq(&v_setting_6, &crate::lit!("development")))) {
            v_port_7 = adapters::port("js.console.error", &[crate::lit!("ReferencingNetworkLoader `loadSchema` not defined, maybe missing `UIApiProvider`")], "console.error")?;
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useSchemaNetworkRef_useSchemaNetworkRef_lambda_81 (packages/react/src/ReferencingHandler/useSchemaNetworkRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/useSchemaNetworkRef.ts:48#useSchemaNetworkRef_useSchemaNetworkRef_lambda_81
pub fn p_useSchemaNetworkRef_useSchemaNetworkRef_lambda_81(bound: &[V], args: &[V]) -> R {
    let mut v_ref = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_rootId = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_version = if bound.is_empty() { arg(args, 2) } else { arg(args, 2) };
    let mut v_id = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 0) };
    let mut v_currentSchemas = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 1) };
    let mut v_r_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_cleanUrl: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_schemaUrl: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_opt_7: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_opt_10: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_tmpSchema: V = V::Undef;
    let mut v_r_11: V = V::Undef;
    let mut v_fragment: V = V::Undef;
    let mut v_r_12: V = V::Undef;
    let mut v_t_15: V = V::Undef;
    let mut v_left_14: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    let mut v_setting_16: V = V::Undef;
    let mut v_called_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    if truthy(&is_undefined(&v_rootId)) {
        v_rootId = crate::lit!("#");
    }
    if truthy(&is_undefined(&v_version)) {
        v_version = V::Undef;
    }
    v_r_1 = p_useSchemaNetworkRef_getUrls(&[], &[v_ref.clone(), (if truthy(&V::Bool(strict_eq(&v_rootId, &crate::lit!("#")))) { v_id.clone() } else { v_rootId.clone() })])?;
    v_check_2 = destructure(&v_r_1, &crate::lit!("cleanUrl"), &V::Null)?;
    v_part_3 = member(&v_r_1, &crate::lit!("cleanUrl"))?;
    v_cleanUrl = v_part_3.clone();
    v_part_4 = member(&v_r_1, &crate::lit!("schemaUrl"))?;
    v_schemaUrl = v_part_4.clone();
    v_schema = V::Null;
    v_t_5 = V::Bool(strict_eq(&type_of(&v_cleanUrl), &crate::lit!("string")));
    v_t_8 = (if truthy(&v_t_5) { v_schemaUrl.clone() } else { v_t_5.clone() });
    if truthy(&V::Bool(truthy(&v_t_8))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_currentSchemas, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_currentSchemas) } }) {
            v_opt_7 = V::Undef;
        } else {
            v_called_6 = method_call(&v_currentSchemas, &crate::lit!("has"), &[v_cleanUrl.clone()], true, false, "currentSchemas?.has")?;
            v_opt_7 = v_called_6.clone();
        }
        v_t_8 = v_opt_7.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_8))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_currentSchemas, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_currentSchemas) } }) {
            v_opt_10 = V::Undef;
        } else {
            v_called_9 = method_call(&v_currentSchemas, &crate::lit!("get"), &[v_cleanUrl.clone()], true, false, "currentSchemas?.get")?;
            v_opt_10 = v_called_9.clone();
        }
        v_tmpSchema = v_opt_10.clone();
        v_r_11 = p_schemaRefUtils_getFragmentFromUrl(&[], &[v_schemaUrl.clone()])?;
        v_fragment = v_r_11.clone();
        if truthy(&{ let t = V::Bool(truthy(&v_tmpSchema)); if truthy(&t) { V::Bool(truthy(&v_fragment)) } else { t } }) {
            v_r_12 = p_resolvePointer_resolvePointer(&[], &[add(&crate::lit!("#/"), &v_fragment)?, v_tmpSchema.clone()])?;
            v_tmpSchema = v_r_12.clone();
        }
        if truthy(&not(&V::Bool(truthy(&v_tmpSchema)))) {
            return Ok(V::Null);
        } else {
            v_t_15 = is_undefined(&v_version);
            if truthy(&not(&v_t_15)) {
                v_left_14 = v_version.clone();
                v_called_13 = method_call(&v_tmpSchema, &crate::lit!("get"), &[crate::lit!("version")], false, false, "tmpSchema.get")?;
                v_t_15 = V::Bool(strict_eq(&v_left_14, &v_called_13));
            }
            if truthy(&{ let t = V::Bool(truthy(&v_t_15)); if truthy(&t) { t } else { V::Bool(strict_eq(&v_version, &crate::lit!("*"))) } }) {
                v_schema = v_tmpSchema.clone();
            } else {
                v_setting_16 = crate::bridge::host_global("process.env", &[crate::lit!("NODE_ENV")])?;
                if truthy(&V::Bool(strict_eq(&v_setting_16, &crate::lit!("development")))) {
                    v_called_17 = method_call(&v_tmpSchema, &crate::lit!("get"), &[crate::lit!("version")], false, false, "tmpSchema.get")?;
                    v_port_18 = adapters::port("js.console.log", &[crate::lit!("getSchema.not-found-version"), v_ref.clone(), v_rootId.clone(), v_version.clone(), v_called_17.clone()], "console.log")?;
                }
            }
        }
    }
    return Ok(v_schema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useSchemaRef_useSchemaRef_lambda_82 (packages/react/src/ReferencingHandler/useSchemaRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/useSchemaRef.ts:21#useSchemaRef_useSchemaRef_lambda_82
pub fn p_useSchemaRef_useSchemaRef_lambda_82(bound: &[V], args: &[V]) -> R {
    let mut v_definitions = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_isRoot = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_maybeRootSchema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_getSchema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_parseRefs_parseRefs(&[], &[member(&v_scope_1, &crate::lit!("schema"))?, obj(vec![("defs", v_definitions.clone()), ("root", (if truthy(&V::Bool(truthy(&v_isRoot))) { member(&v_scope_1, &crate::lit!("schema"))? } else { v_maybeRootSchema.clone() })), ("getLoadedSchema", v_getSchema.clone())]), V::Undef, V::Undef])?;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_1), &crate::lit!("error")))) {
        return Ok(v_r_1.clone());
    } else {
        return Ok(v_r_1.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useSchemaRef_useSchemaRef_lambda_83 (packages/react/src/ReferencingHandler/useSchemaRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/useSchemaRef.ts:35#useSchemaRef_useSchemaRef_lambda_83
pub fn p_useSchemaRef_useSchemaRef_lambda_83(bound: &[V], args: &[V]) -> R {
    let mut v_refsPending = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_loadSchema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_called_1: V = V::Undef;
    if truthy(&compare("gt", &member(&v_refsPending, &crate::lit!("size"))?, &n(0.0_f64))?) {
        v_called_1 = method_call(&v_refsPending, &crate::lit!("forEach"), &[proc_value(p_useSchemaRef_useSchemaRef_lambda_83_lambda_252, vec![v_loadSchema.clone()], "")], false, false, "refsPending.forEach")?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaLayerGroupBase (packages/react/src/SchemaLayer/SchemaLayer.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaLayer/SchemaLayer.tsx:12#SchemaLayerGroupBase
pub fn p_SchemaLayer_SchemaLayerGroupBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_onSchema: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_currentSchema: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("onSchema"))?;
    v_onSchema = v_part_4.clone();
    v_r_5 = p_useImmutable_useImmutable(&[], &[v_schema.clone()])?;
    v_currentSchema = v_r_5.clone();
    v_port_6 = adapters::port("react.useEffect", &[proc_value(p_SchemaLayer_SchemaLayerGroupBase_lambda_253, vec![v_onSchema.clone(), v_currentSchema.clone()], ""), arr(vec![v_onSchema.clone(), v_currentSchema.clone()])], "React.useEffect")?;
    return Ok(v_children.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaRootProvider_SchemaRootProviderBase_lambda_84 (packages/react/src/SchemaRootProvider/SchemaRootProvider.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaRootProvider/SchemaRootProvider.tsx:37#SchemaRootProvider_SchemaRootProviderBase_lambda_84
pub fn p_SchemaRootProvider_SchemaRootProviderBase_lambda_84(bound: &[V], args: &[V]) -> R {
    let mut v_id = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_further = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    return Ok(merge_maps(&arr(vec![obj(vec![("id", v_id.clone()), ("schema", v_schema.clone())]), v_further.clone()]))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaRootContext (made once)
/// @origin @ui-schema/react@0.0.0/SchemaRootProvider/SchemaRootProvider.tsx:27#SchemaRootContext (made once)
pub fn p_SchemaRootProvider_SchemaRootContext_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("SchemaRootProvider_SchemaRootContext_value"))?) {
        return Ok(property(&v_app, &crate::lit!("SchemaRootProvider_SchemaRootContext_value"))?);
    } else {
        v_port_1 = adapters::port("react.createContext", &[obj(vec![("id", V::Undef), ("schema", V::Undef)])], "React.createContext")?;
        let _ = put(&v_app, &crate::lit!("SchemaRootProvider_SchemaRootContext_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("SchemaRootProvider_SchemaRootContext_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// VirtualWidgetRenderer_VirtualArrayRenderer_lambda_85 (packages/react/src/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx)
/// @origin @ui-schema/react@0.0.0/VirtualWidgetRenderer/VirtualWidgetRenderer.tsx:25#VirtualWidgetRenderer_VirtualArrayRenderer_lambda_85
pub fn p_VirtualWidgetRenderer_VirtualArrayRenderer_lambda_85(bound: &[V], args: &[V]) -> R {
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

/// SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_86 (packages/react/src/SchemaPluginsAdapter/SchemaPluginsAdapter.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaPluginsAdapter/SchemaPluginsAdapter.tsx:9#SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_86
pub fn p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_86(bound: &[V], args: &[V]) -> R {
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
    v_r_7 = p_useMemoWithObject_useMemoWithObject(&[], &[proc_value(p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_86_lambda_254, vec![v_schemaPlugins.clone(), v_resource.clone(), v_props.clone()], ""), merge_maps(&arr(vec![obj(vec![("resource", v_resource.clone())]), v_props.clone()]))?])?;
    v_changedProps = v_r_7.clone();
    v_port_8 = adapters::port("framework.element", &[member(&v_Next, &crate::lit!("Component"))?, merge_maps(&arr(vec![v_changedProps.clone()]))?], "")?;
    return Ok(v_port_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// searchRecursive (packages/react/src/isInvalid/isInvalid.ts)
/// @origin @ui-schema/react@0.0.0/isInvalid/isInvalid.ts:4#searchRecursive
pub fn p_isInvalid_searchRecursive(bound: &[V], args: &[V]) -> R {
    let v_immutable = args.get(0).unwrap_or(&V::Undef);
    let v_count_ = args.get(1).unwrap_or(&V::Undef);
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
    if truthy(&not(&V::Bool(truthy(v_immutable)))) {
        return Ok(n(0.0_f64));
    } else {
        v_found = n(0.0_f64);
        v_further = arr(vec![(*v_immutable).clone()]);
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
                        if truthy(&not(&V::Bool(truthy(v_count_)))) {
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

/// UIMeta_UIMetaContextObj_value_lambda_200 (packages/react/src/UIMeta/UIMeta.tsx)
/// @origin @ui-schema/react@0.0.0/UIMeta/UIMeta.tsx:41#UIMeta_UIMetaContextObj_value_lambda_200
pub fn p_UIMeta_UIMetaContextObj_value_lambda_200(bound: &[V], args: &[V]) -> R {
    let v_text = args.get(0).unwrap_or(&V::Undef);
    return Ok((*v_text).clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIMeta_UIMetaContextObj_value_lambda_201 (packages/react/src/UIMeta/UIMeta.tsx)
/// @origin @ui-schema/react@0.0.0/UIMeta/UIMeta.tsx:48#UIMeta_UIMetaContextObj_value_lambda_201
pub fn p_UIMeta_UIMetaContextObj_value_lambda_201(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_WidgetOverride: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("WidgetOverride"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("WidgetOverride"))?;
    v_WidgetOverride = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("WidgetOverride")])], "")?;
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

/// storeUpdater_createActionsReducer_lambda_47_lambda_227 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:285#storeUpdater_createActionsReducer_lambda_47_lambda_227
pub fn p_storeUpdater_createActionsReducer_lambda_47_lambda_227(bound: &[V], args: &[V]) -> R {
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

/// storeUpdater_storeActionHandlersMap_value_lambda_228 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:80#storeUpdater_storeActionHandlersMap_value_lambda_228
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_228(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let v_action = args.get(1).unwrap_or(&V::Undef);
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
    v_r_1 = p_storeUpdater_getScopedData(&[], &[v_store.clone(), arr(vec![crate::lit!("value")]), member(v_action, &crate::lit!("storeKeys"))?])?;
    v_data = v_r_1.clone();
    if truthy(&has_property(v_action, &crate::lit!("itemValue"))?) {
        v_was_2 = member(&v_data, &crate::lit!("value"))?;
        if truthy(&not(&V::Bool(truthy(&v_was_2)))) {
            v_port_3 = adapters::port("immutable.List", &[], "List")?;
            v_was_2 = v_port_3.clone();
            let _ = put(&v_data, &crate::lit!("value"), v_was_2.clone()).map(|_| V::Null)?;
        }
        v_port_4 = adapters::port("immutable.push", &[member(&v_data, &crate::lit!("value"))?, member(v_action, &crate::lit!("itemValue"))?], "data.value.push")?;
        let _ = put(&v_data, &crate::lit!("value"), v_port_4.clone()).map(|_| V::Null)?;
    } else {
        v_schema = member(v_action, &crate::lit!("schema"))?;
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
    v_r_28 = p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member(v_action, &crate::lit!("storeKeys"))?, member(&v_data, &crate::lit!("value"))?, crate::lit!("set")])?;
    v_store = v_r_28.clone();
    v_r_29 = p_scopeUpdaterInternals_scopeUpdaterInternals2(&[], &[v_store.clone(), member(v_action, &crate::lit!("storeKeys"))?, crate::lit!("set"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_228_lambda_324, vec![v_data.clone()], "")])?;
    v_store = v_r_29.clone();
    return Ok(v_store.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_229 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:132#storeUpdater_storeActionHandlersMap_value_lambda_229
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_229(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let v_action = args.get(1).unwrap_or(&V::Undef);
    let mut v_r_1: V = V::Undef;
    let mut v_data: V = V::Undef;
    let mut v_was_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    v_r_1 = p_storeUpdater_getScopedData(&[], &[v_store.clone(), arr(vec![crate::lit!("value")]), member(v_action, &crate::lit!("storeKeys"))?])?;
    v_data = v_r_1.clone();
    v_was_2 = member(&v_data, &crate::lit!("value"))?;
    if truthy(&not(&V::Bool(truthy(&v_was_2)))) {
        v_port_3 = adapters::port("immutable.List", &[], "List")?;
        v_was_2 = v_port_3.clone();
        let _ = put(&v_data, &crate::lit!("value"), v_was_2.clone()).map(|_| V::Null)?;
    }
    v_port_4 = adapters::port("immutable.splice", &[member(&v_data, &crate::lit!("value"))?, member(v_action, &crate::lit!("index"))?, n(1.0_f64)], "data.value.splice")?;
    let _ = put(&v_data, &crate::lit!("value"), v_port_4.clone()).map(|_| V::Null)?;
    v_r_5 = p_scopeUpdaterInternals_scopeUpdaterInternals2(&[], &[v_store.clone(), member(v_action, &crate::lit!("storeKeys"))?, crate::lit!("delete"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325, vec![(*v_action).clone()], "")])?;
    v_store = v_r_5.clone();
    v_r_6 = p_storeUpdater_shouldDelete(&[], &[member(&v_data, &crate::lit!("value"))?, (*v_action).clone()])?;
    if truthy(&V::Bool(truthy(&v_r_6))) {
        v_r_7 = p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member(v_action, &crate::lit!("storeKeys"))?, member(&v_data, &crate::lit!("value"))?, crate::lit!("delete")])?;
        v_store = v_r_7.clone();
        return Ok(v_store.clone());
    } else {
        v_r_8 = p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member(v_action, &crate::lit!("storeKeys"))?, member(&v_data, &crate::lit!("value"))?, crate::lit!("set")])?;
        v_store = v_r_8.clone();
        return Ok(v_store.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_230 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:154#storeUpdater_storeActionHandlersMap_value_lambda_230
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_230(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let v_action = args.get(1).unwrap_or(&V::Undef);
    let mut v_r_1: V = V::Undef;
    let mut v_data: V = V::Undef;
    let mut v_was_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    v_r_1 = p_storeUpdater_getScopedData(&[], &[v_store.clone(), arr(vec![crate::lit!("value")]), member(v_action, &crate::lit!("storeKeys"))?])?;
    v_data = v_r_1.clone();
    v_was_2 = member(&v_data, &crate::lit!("value"))?;
    if truthy(&not(&V::Bool(truthy(&v_was_2)))) {
        v_port_3 = adapters::port("immutable.List", &[], "List")?;
        v_was_2 = v_port_3.clone();
        let _ = put(&v_data, &crate::lit!("value"), v_was_2.clone()).map(|_| V::Null)?;
    }
    v_r_4 = p_moveItem_moveItem(&[], &[member(&v_data, &crate::lit!("value"))?, member(v_action, &crate::lit!("fromIndex"))?, member(v_action, &crate::lit!("toIndex"))?])?;
    let _ = put(&v_data, &crate::lit!("value"), v_r_4.clone()).map(|_| V::Null)?;
    v_r_5 = p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member(v_action, &crate::lit!("storeKeys"))?, member(&v_data, &crate::lit!("value"))?, crate::lit!("set")])?;
    v_store = v_r_5.clone();
    v_r_6 = p_scopeUpdaterInternals_scopeUpdaterInternals2(&[], &[v_store.clone(), member(v_action, &crate::lit!("storeKeys"))?, crate::lit!("set"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326, vec![(*v_action).clone()], "")])?;
    v_store = v_r_6.clone();
    return Ok(v_store.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_231 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:186#storeUpdater_storeActionHandlersMap_value_lambda_231
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_231(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let v_action = args.get(1).unwrap_or(&V::Undef);
    let mut v_opt_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_opt_7: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&member(v_action, &crate::lit!("scopes"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(v_action, &crate::lit!("scopes"))?) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_port_1 = adapters::port("immutable.includes", &[member(v_action, &crate::lit!("scopes"))?, crate::lit!("value")], "action.scopes?.includes")?;
        v_opt_2 = v_port_1.clone();
    }
    v_t_4 = v_opt_2.clone();
    if truthy(&V::Bool(truthy(&v_t_4))) {
        v_r_3 = p_storeUpdater_shouldDelete(&[], &[member(&member(v_action, &crate::lit!("data"))?, &crate::lit!("value"))?, (*v_action).clone()])?;
        v_t_4 = v_r_3.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_4))) {
        v_r_5 = p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member(v_action, &crate::lit!("storeKeys"))?, V::Undef, crate::lit!("delete")])?;
        v_store = v_r_5.clone();
        if truthy(&{ let t = V::Bool(strict_eq(&member(v_action, &crate::lit!("scopes"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(v_action, &crate::lit!("scopes"))?) } }) {
            v_opt_7 = V::Undef;
        } else {
            v_port_6 = adapters::port("immutable.filter", &[member(v_action, &crate::lit!("scopes"))?, proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327, vec![], "")], "action.scopes?.filter")?;
            v_opt_7 = v_port_6.clone();
        }
        v_r_8 = p_storeUpdater_updateScopedData(&[], &[v_store.clone(), v_opt_7.clone(), member(v_action, &crate::lit!("storeKeys"))?, member(v_action, &crate::lit!("data"))?, crate::lit!("set")])?;
        return Ok(v_r_8.clone());
    } else {
        v_r_9 = p_storeUpdater_updateScopedData(&[], &[v_store.clone(), member(v_action, &crate::lit!("scopes"))?, member(v_action, &crate::lit!("storeKeys"))?, member(v_action, &crate::lit!("data"))?, crate::lit!("set")])?;
        return Ok(v_r_9.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_232 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:210#storeUpdater_storeActionHandlersMap_value_lambda_232
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_232(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let v_action = args.get(1).unwrap_or(&V::Undef);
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
    v_r_2 = p_storeUpdater_getScopedData(&[], &[v_store.clone(), member(v_action, &crate::lit!("scopes"))?, member(v_action, &crate::lit!("storeKeys"))?])?;
    v_called_1 = method_call(v_action, &crate::lit!("updater"), &[v_r_2.clone()], false, false, "action.updater")?;
    v_data = v_called_1.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&member(v_action, &crate::lit!("scopes"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(v_action, &crate::lit!("scopes"))?) } }) {
        v_opt_4 = V::Undef;
    } else {
        v_port_3 = adapters::port("immutable.includes", &[member(v_action, &crate::lit!("scopes"))?, crate::lit!("value")], "action.scopes?.includes")?;
        v_opt_4 = v_port_3.clone();
    }
    v_t_6 = v_opt_4.clone();
    if truthy(&V::Bool(truthy(&v_t_6))) {
        v_r_5 = p_storeUpdater_shouldDelete(&[], &[member(&v_data, &crate::lit!("value"))?, (*v_action).clone()])?;
        v_t_6 = v_r_5.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_6))) {
        v_r_7 = p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member(v_action, &crate::lit!("storeKeys"))?, V::Undef, crate::lit!("delete")])?;
        v_store = v_r_7.clone();
        if truthy(&{ let t = V::Bool(strict_eq(&member(v_action, &crate::lit!("scopes"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(v_action, &crate::lit!("scopes"))?) } }) {
            v_opt_9 = V::Undef;
        } else {
            v_port_8 = adapters::port("immutable.filter", &[member(v_action, &crate::lit!("scopes"))?, proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_232_lambda_328, vec![], "")], "action.scopes?.filter")?;
            v_opt_9 = v_port_8.clone();
        }
        v_r_10 = p_storeUpdater_updateScopedData(&[], &[v_store.clone(), v_opt_9.clone(), member(v_action, &crate::lit!("storeKeys"))?, v_data.clone(), crate::lit!("set")])?;
        return Ok(v_r_10.clone());
    } else {
        v_r_11 = p_storeUpdater_updateScopedData(&[], &[v_store.clone(), member(v_action, &crate::lit!("scopes"))?, member(v_action, &crate::lit!("storeKeys"))?, v_data.clone(), crate::lit!("set")])?;
        return Ok(v_r_11.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_233 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:239#storeUpdater_storeActionHandlersMap_value_lambda_233
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_233(bound: &[V], args: &[V]) -> R {
    let mut v_store = arg(args, 0);
    let v_action = args.get(1).unwrap_or(&V::Undef);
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
    if truthy(&not(&V::Bool(truthy(&member(&member(v_action, &crate::lit!("storeKeys"))?, &crate::lit!("size"))?)))) {
        v_port_1 = adapters::port("js.new.Error", &[crate::lit!("Can not delete root value.")], "")?;
        return Err(v_port_1.clone());
    } else {
        v_port_2 = adapters::port("immutable.slice", &[member(v_action, &crate::lit!("storeKeys"))?, n(0.0_f64), n(-1.0_f64)], "action.storeKeys.slice")?;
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
                v_t_8 = not(&V::Bool(truthy(&member(v_action, &crate::lit!("scopes"))?)));
                if truthy(&not(&v_t_8)) {
                    if truthy(&{ let t = V::Bool(strict_eq(&member(v_action, &crate::lit!("scopes"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(v_action, &crate::lit!("scopes"))?) } }) {
                        v_opt_7 = V::Undef;
                    } else {
                        v_port_6 = adapters::port("immutable.includes", &[member(v_action, &crate::lit!("scopes"))?, crate::lit!("value")], "action.scopes?.includes")?;
                        v_opt_7 = v_port_6.clone();
                    }
                    v_t_8 = v_opt_7.clone();
                }
                if truthy(&V::Bool(truthy(&v_t_8))) {
                    v_r_9 = p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), member(v_action, &crate::lit!("storeKeys"))?, V::Undef, crate::lit!("delete")])?;
                    v_store = v_r_9.clone();
                }
                v_t_12 = not(&V::Bool(truthy(&member(v_action, &crate::lit!("scopes"))?)));
                if truthy(&not(&v_t_12)) {
                    if truthy(&{ let t = V::Bool(strict_eq(&member(v_action, &crate::lit!("scopes"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(v_action, &crate::lit!("scopes"))?) } }) {
                        v_opt_11 = V::Undef;
                    } else {
                        v_port_10 = adapters::port("immutable.includes", &[member(v_action, &crate::lit!("scopes"))?, crate::lit!("internal")], "action.scopes?.includes")?;
                        v_opt_11 = v_port_10.clone();
                    }
                    v_t_12 = v_opt_11.clone();
                }
                if truthy(&V::Bool(truthy(&v_t_12))) {
                    v_port_13 = adapters::port("immutable.Map", &[], "Map")?;
                    v_r_14 = p_scopeUpdaterInternals_scopeUpdaterInternals(&[], &[v_store.clone(), member(v_action, &crate::lit!("storeKeys"))?, v_port_13.clone(), crate::lit!("delete")])?;
                    v_store = v_r_14.clone();
                }
                v_t_17 = not(&V::Bool(truthy(&member(v_action, &crate::lit!("scopes"))?)));
                if truthy(&not(&v_t_17)) {
                    if truthy(&{ let t = V::Bool(strict_eq(&member(v_action, &crate::lit!("scopes"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(v_action, &crate::lit!("scopes"))?) } }) {
                        v_opt_16 = V::Undef;
                    } else {
                        v_port_15 = adapters::port("immutable.includes", &[member(v_action, &crate::lit!("scopes"))?, crate::lit!("valid")], "action.scopes?.includes")?;
                        v_opt_16 = v_port_15.clone();
                    }
                    v_t_17 = v_opt_16.clone();
                }
                if truthy(&V::Bool(truthy(&v_t_17))) {
                    v_r_18 = p_scopeUpdaterValidity_scopeUpdaterValidity(&[], &[v_store.clone(), member(v_action, &crate::lit!("storeKeys"))?, V::Undef, crate::lit!("delete")])?;
                    v_store = v_r_18.clone();
                }
                return Ok(v_store.clone());
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIApi_reducer_lambda_234 (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:99#UIApi_reducer_lambda_234
pub fn p_UIApi_reducer_lambda_234(bound: &[V], args: &[V]) -> R {
    let mut v_state = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_action = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_r_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_tmpState: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_schemas: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_opt_13: V = V::Undef;
    let mut v_value_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    v_r_1 = p_createMap_createOrderedMap(&[], &[member(&v_action, &crate::lit!("value"))?])?;
    v_port_2 = adapters::port("immutable.setIn", &[v_state.clone(), arr(vec![crate::lit!("schemas"), member(&v_action, &crate::lit!("id"))?]), v_r_1.clone()], "state.setIn")?;
    v_tmpState = v_port_2.clone();
    if truthy(&not(&V::Bool(truthy(&member(&v_action, &crate::lit!("noCache"))?)))) {
        v_port_3 = adapters::port("immutable.get", &[v_tmpState.clone(), crate::lit!("schemas")], "tmpState.get")?;
        v_schemas = v_port_3.clone();
        v_t_5 = v_schemas.clone();
        if truthy(&V::Bool(truthy(&v_t_5))) {
            v_port_4 = adapters::port("js.global.window", &[], "")?;
            v_t_5 = not(&is_undefined(&v_port_4));
        }
        v_t_7 = v_t_5.clone();
        if truthy(&V::Bool(truthy(&v_t_7))) {
            v_port_6 = adapters::port("js.global.window", &[], "")?;
            v_t_7 = not(&is_undefined(&member(&v_port_6, &crate::lit!("localStorage"))?));
        }
        if truthy(&V::Bool(truthy(&v_t_7))) {
            v_port_8 = adapters::port("js.global.window", &[], "")?;
            if truthy(&{ let t = V::Bool(strict_eq(&v_port_8, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_8) } }) {
                v_opt_13 = V::Undef;
            } else if truthy(&{ let t = V::Bool(strict_eq(&member(&v_port_8, &crate::lit!("localStorage"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_port_8, &crate::lit!("localStorage"))?) } }) {
                v_opt_13 = V::Undef;
            } else {
                v_value_10 = p_UIApi_schemaLocalCachePath_value(&[], &[])?;
                v_port_11 = adapters::port("immutable.toJS", &[v_schemas.clone()], "schemas.toJS")?;
                v_port_12 = adapters::port("js.JSON.stringify", &[v_port_11.clone()], "JSON.stringify")?;
                v_called_9 = method_call(&member(&v_port_8, &crate::lit!("localStorage"))?, &crate::lit!("setItem"), &[v_value_10.clone(), v_port_12.clone()], true, false, "window?.localStorage?.setItem")?;
                v_opt_13 = v_called_9.clone();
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
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("UIApi_schemasLoaded_value"))?) {
        return Ok(property(&v_app, &crate::lit!("UIApi_schemasLoaded_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("UIApi_schemasLoaded_value"), obj(vec![("schemas", obj(vec![]))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("UIApi_schemasLoaded_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIApi_UIApiProvider_lambda_48_lambda_235 (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:150#UIApi_UIApiProvider_lambda_48_lambda_235
pub fn p_UIApi_UIApiProvider_lambda_48_lambda_235(bound: &[V], args: &[V]) -> R {
    let mut v_loadedSchema = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_url = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_dispatch = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_noCache = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_value_1: V = V::Undef;
    let mut v_obj_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    v_value_1 = p_UIApi_schemasLoaded_value(&[], &[])?;
    v_obj_2 = member(&v_value_1, &crate::lit!("schemas"))?;
    let _ = put(&v_obj_2, &v_url, V::Bool(true)).map(|_| V::Null)?;
    v_called_3 = call_text(&v_dispatch, &[obj(vec![("type", crate::lit!("SCHEMA_LOADED")), ("id", v_url.clone()), ("value", v_loadedSchema.clone()), ("noCache", v_noCache.clone())])], "dispatch")?;
    return Ok(V::Bool(true));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// UIApi_UIApiProvider_lambda_48_lambda_236 (packages/react/src/UIApi/UIApi.tsx)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:160#UIApi_UIApiProvider_lambda_48_lambda_236
pub fn p_UIApi_UIApiProvider_lambda_48_lambda_236(bound: &[V], args: &[V]) -> R {
    let mut v_url = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_value_1: V = V::Undef;
    let mut v_obj_2: V = V::Undef;
    v_value_1 = p_UIApi_schemasLoaded_value(&[], &[])?;
    v_obj_2 = member(&v_value_1, &crate::lit!("schemas"))?;
    let _ = put(&v_obj_2, &v_url, crate::lit!("error")).map(|_| V::Null)?;
    return Ok(crate::lit!("error"));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useDebounceValue_useDebounceValue_lambda_61_lambda_237 (packages/react/src/Utils/useDebounceValue/useDebounceValue.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useDebounceValue/useDebounceValue.ts:29#useDebounceValue_useDebounceValue_lambda_61_lambda_237
pub fn p_useDebounceValue_useDebounceValue_lambda_61_lambda_237(bound: &[V], args: &[V]) -> R {
    let mut v_timer = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("js.clearTimeout", &[member(&v_timer, &crate::lit!("current"))?], "clearTimeout")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useDebounceValue_useDebounceValue_lambda_62_lambda_238 (packages/react/src/Utils/useDebounceValue/useDebounceValue.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useDebounceValue/useDebounceValue.ts:34#useDebounceValue_useDebounceValue_lambda_62_lambda_238
pub fn p_useDebounceValue_useDebounceValue_lambda_62_lambda_238(bound: &[V], args: &[V]) -> R {
    let mut v_setter = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_bounceVal = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setter, &[member(&v_bounceVal, &crate::lit!("value"))?], "setter")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useDebounceValue_useDebounceValue_lambda_62_lambda_239 (packages/react/src/Utils/useDebounceValue/useDebounceValue.ts)
/// @origin @ui-schema/react@0.0.0/Utils/useDebounceValue/useDebounceValue.ts:37#useDebounceValue_useDebounceValue_lambda_62_lambda_239
pub fn p_useDebounceValue_useDebounceValue_lambda_62_lambda_239(bound: &[V], args: &[V]) -> R {
    let mut v_timer = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("js.clearTimeout", &[member(&v_timer, &crate::lit!("current"))?], "clearTimeout")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidityReporter_ValidityReporter_lambda_66_lambda_241 (packages/react/src/ValidityReporter/ValidityReporter.tsx)
/// @origin @ui-schema/react@0.0.0/ValidityReporter/ValidityReporter.tsx:33#ValidityReporter_ValidityReporter_lambda_66_lambda_241
pub fn p_ValidityReporter_ValidityReporter_lambda_66_lambda_241(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("type", crate::lit!("set")), ("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("valid")])), ("data", obj(vec![("valid", V::Undef)]))])], "onChange")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useSchemaCombine_handleSchemaCombine_lambda_73_lambda_242 (packages/react/src/CombiningHandler/useSchemaCombine.ts)
/// @origin @ui-schema/react@0.0.0/CombiningHandler/useSchemaCombine.ts:27#useSchemaCombine_handleSchemaCombine_lambda_73_lambda_242
pub fn p_useSchemaCombine_handleSchemaCombine_lambda_73_lambda_242(bound: &[V], args: &[V]) -> R {
    let mut v_subSchema1 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_validate = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_left_4: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    v_left_4 = member(&v_scope_1, &crate::lit!("schema"))?;
    v_port_1 = adapters::port("immutable.delete", &[v_subSchema1.clone(), crate::lit!("if")], "subSchema1.delete")?;
    v_port_2 = adapters::port("immutable.delete", &[v_port_1.clone(), crate::lit!("else")], "")?;
    v_port_3 = adapters::port("immutable.delete", &[v_port_2.clone(), crate::lit!("then")], "")?;
    v_r_5 = p_mergeSchema_mergeSchema(&[], &[v_left_4.clone(), v_port_3.clone()])?;
    let _ = put(&v_scope_1, &crate::lit!("schema"), v_r_5.clone()).map(|_| V::Null)?;
    v_r_6 = p_handleIfElseThen_handleIfElseThen(&[], &[v_subSchema1.clone(), v_value.clone(), member(&v_scope_1, &crate::lit!("schema"))?, obj(vec![("validate", v_validate.clone())])])?;
    let _ = put(&v_scope_1, &crate::lit!("schema"), v_r_6.clone()).map(|_| V::Null)?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DefaultHandler_DefaultHandler_lambda_75_lambda_244 (packages/react/src/DefaultHandler/DefaultHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DefaultHandler/DefaultHandler.tsx:31#DefaultHandler_DefaultHandler_lambda_75_lambda_244
pub fn p_DefaultHandler_DefaultHandler_lambda_75_lambda_244(bound: &[V], args: &[V]) -> R {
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

/// DefaultHandler_DefaultHandler_lambda_75_lambda_245 (packages/react/src/DefaultHandler/DefaultHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DefaultHandler/DefaultHandler.tsx:41#DefaultHandler_DefaultHandler_lambda_75_lambda_245
pub fn p_DefaultHandler_DefaultHandler_lambda_75_lambda_245(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_internal: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("internal"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("internal"))?;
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

/// DependentHandler_DependentRenderer_lambda_246 (packages/react/src/DependentHandler/DependentHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DependentHandler/DependentHandler.tsx:18#DependentHandler_DependentRenderer_lambda_246
pub fn p_DependentHandler_DependentRenderer_lambda_246(bound: &[V], args: &[V]) -> R {
    let mut v_schema = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_currentValues = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_dependencies = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_dependentSchemas = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_dependentRequired = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_scope_7 = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 5) };
    let mut v_scope_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_scope_2 = obj(vec![]);
    let _ = put(&v_scope_2, &crate::lit!("parsedSchema"), v_schema.clone()).map(|_| V::Null)?;
    if truthy(&not(&V::Bool(truthy(&v_currentValues)))) {
        return Ok(member(&v_scope_2, &crate::lit!("parsedSchema"))?);
    } else {
        v_port_3 = adapters::port("immutable.keySeq", &[v_currentValues.clone()], "currentValues.keySeq")?;
        v_port_4 = adapters::port("immutable.forEach", &[v_port_3.clone(), proc_value(p_DependentHandler_DependentRenderer_lambda_246_lambda_331, vec![v_dependencies.clone(), v_dependentSchemas.clone(), v_dependentRequired.clone(), v_currentValues.clone(), v_scope_2.clone()], "")], "")?;
        return Ok(member(&v_scope_2, &crate::lit!("parsedSchema"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// checkSchema (made once)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:95#checkSchema (made once)
pub fn p_parseRefs_checkSchema_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("parseRefs_checkSchema_value"))?) {
        return Ok(property(&v_app, &crate::lit!("parseRefs_checkSchema_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("parseRefs_checkSchema_value"), obj(vec![("if", V::Bool(true)), ("else", V::Bool(false)), ("then", V::Bool(false)), ("not", V::Bool(false)), ("propertyNames", V::Bool(true)), ("contains", V::Bool(true))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("parseRefs_checkSchema_value"))?);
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
    let mut v_scope_1: V = V::Undef;
    let mut v_list_2: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_acc_4: V = V::Undef;
    let mut v_i_3: V = V::Undef;
    let mut v_keyword: V = V::Undef;
    let mut v_ret_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_schemaMap: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    v_scope_1 = obj(vec![]);
    let _ = put(&v_scope_1, &crate::lit!("schema"), (*v_schema).clone()).map(|_| V::Null)?;
    let _ = put(&v_scope_1, &crate::lit!("pending"), (*v_pending).clone()).map(|_| V::Null)?;
    v_list_2 = keys_of(v_keywords)?;
    if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_list_2), &crate::lit!("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_list_2, &crate::lit!("forEach"))?), &crate::lit!("function")))) } else { t } }) {
        v_port_5 = adapters::port("js.new.TypeError", &[crate::lit!("Object.keys(keywords).forEach is not a function")], "")?;
        return Err(v_port_5.clone());
    } else {
        v_acc_4 = V::Null;
        v_i_3 = n(1.0_f64);
        while truthy(&compare("le", &v_i_3, &count(&coalesce(&v_list_2, &arr(vec![])))?)?) {
            v_keyword = at(&v_list_2, &v_i_3)?;
            v_ret_6 = V::Null;
            if truthy(&V::Bool(true)) {
                v_port_7 = adapters::port("immutable.get", &[member(&v_scope_1, &crate::lit!("schema"))?, v_keyword.clone()], "schema.get")?;
                v_schemaMap = v_port_7.clone();
                v_t_9 = v_schemaMap.clone();
                if truthy(&V::Bool(truthy(&v_t_9))) {
                    v_called_8 = call_text(v_condition, &[v_schemaMap.clone()], "condition")?;
                    v_t_9 = v_called_8.clone();
                }
                if truthy(&V::Bool(truthy(&v_t_9))) {
                    v_port_10 = adapters::port("immutable.map", &[v_schemaMap.clone(), proc_value(p_parseRefs_handleResolve_lambda_332, vec![(*v_context).clone(), (*v_keywords).clone(), v_keyword.clone(), (*v_recursive).clone(), v_scope_1.clone()], "")], "schemaMap.map")?;
                    v_port_11 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("schema"))?, v_keyword.clone(), v_port_10.clone()], "schema.set")?;
                    let _ = put(&v_scope_1, &crate::lit!("schema"), v_port_11.clone()).map(|_| V::Null)?;
                }
            }
            v_i_3 = add(&v_i_3, &n(1.0_f64))?;
        }
        return Ok(obj(vec![("schema", member(&v_scope_1, &crate::lit!("schema"))?), ("pending", member(&v_scope_1, &crate::lit!("pending"))?)]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// checkConditionalNestedMapSchema (made once)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:80#checkConditionalNestedMapSchema (made once)
pub fn p_parseRefs_checkConditionalNestedMapSchema_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("parseRefs_checkConditionalNestedMapSchema_value"))?) {
        return Ok(property(&v_app, &crate::lit!("parseRefs_checkConditionalNestedMapSchema_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("parseRefs_checkConditionalNestedMapSchema_value"), obj(vec![("patternProperties", V::Bool(true)), ("dependencies", V::Bool(false)), ("dependentSchemas", V::Bool(false))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("parseRefs_checkConditionalNestedMapSchema_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// parseRefs_parseRefsInConditionalKeywords_lambda_247 (packages/react/src/ReferencingHandler/parseRefs.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:134#parseRefs_parseRefsInConditionalKeywords_lambda_247
pub fn p_parseRefs_parseRefsInConditionalKeywords_lambda_247(bound: &[V], args: &[V]) -> R {
    let v_schemaMap = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.Map.isMap", &[(*v_schemaMap).clone()], "Map.isMap")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// checkConditionalNestedArraySchema (made once)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:87#checkConditionalNestedArraySchema (made once)
pub fn p_parseRefs_checkConditionalNestedArraySchema_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("parseRefs_checkConditionalNestedArraySchema_value"))?) {
        return Ok(property(&v_app, &crate::lit!("parseRefs_checkConditionalNestedArraySchema_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("parseRefs_checkConditionalNestedArraySchema_value"), obj(vec![("allOf", V::Bool(false)), ("oneOf", V::Bool(false)), ("anyOf", V::Bool(false)), ("items", V::Bool(false))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("parseRefs_checkConditionalNestedArraySchema_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// parseRefs_parseRefsInConditionalKeywords_lambda_248 (packages/react/src/ReferencingHandler/parseRefs.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:139#parseRefs_parseRefsInConditionalKeywords_lambda_248
pub fn p_parseRefs_parseRefsInConditionalKeywords_lambda_248(bound: &[V], args: &[V]) -> R {
    let v_schemaList = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.List.isList", &[(*v_schemaList).clone()], "List.isList")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// checkNestedMapSchema (made once)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:50#checkNestedMapSchema (made once)
pub fn p_parseRefs_checkNestedMapSchema_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("parseRefs_checkNestedMapSchema_value"))?) {
        return Ok(property(&v_app, &crate::lit!("parseRefs_checkNestedMapSchema_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("parseRefs_checkNestedMapSchema_value"), obj(vec![("properties", V::Bool(false))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("parseRefs_checkNestedMapSchema_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// parseRefs_parseRefsInRenderingKeywords_lambda_249 (packages/react/src/ReferencingHandler/parseRefs.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:67#parseRefs_parseRefsInRenderingKeywords_lambda_249
pub fn p_parseRefs_parseRefsInRenderingKeywords_lambda_249(bound: &[V], args: &[V]) -> R {
    let v_schemaMap = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.Map.isMap", &[(*v_schemaMap).clone()], "Map.isMap")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// checkNestedArraySchema (made once)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:55#checkNestedArraySchema (made once)
pub fn p_parseRefs_checkNestedArraySchema_value(bound: &[V], args: &[V]) -> R {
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

/// parseRefs_parseRefsInRenderingKeywords_lambda_250 (packages/react/src/ReferencingHandler/parseRefs.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:72#parseRefs_parseRefsInRenderingKeywords_lambda_250
pub fn p_parseRefs_parseRefsInRenderingKeywords_lambda_250(bound: &[V], args: &[V]) -> R {
    let v_schemaList = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.List.isList", &[(*v_schemaList).clone()], "List.isList")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getUrls (packages/react/src/ReferencingHandler/useSchemaNetworkRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/useSchemaNetworkRef.ts:10#getUrls
pub fn p_useSchemaNetworkRef_getUrls(bound: &[V], args: &[V]) -> R {
    let v_schemaRef = args.get(0).unwrap_or(&V::Undef);
    let v_id = args.get(1).unwrap_or(&V::Undef);
    let mut v_schemaUrl: V = V::Undef;
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_cleanUrl: V = V::Undef;
    v_schemaUrl = (*v_schemaRef).clone();
    v_r_1 = p_schemaRefUtils_isRelUrl(&[], &[(*v_schemaRef).clone()])?;
    if truthy(&V::Bool(truthy(&v_r_1))) {
        v_r_2 = p_schemaRefUtils_makeUrlFromRef(&[], &[(*v_schemaRef).clone(), (*v_id).clone()])?;
        v_schemaUrl = v_r_2.clone();
    }
    v_r_3 = p_schemaRefUtils_getCleanRefUrl(&[], &[v_schemaUrl.clone()])?;
    v_cleanUrl = v_r_3.clone();
    return Ok(obj(vec![("cleanUrl", v_cleanUrl.clone()), ("schemaUrl", v_schemaUrl.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useSchemaRef_useSchemaRef_lambda_83_lambda_252 (packages/react/src/ReferencingHandler/useSchemaRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/useSchemaRef.ts:37#useSchemaRef_useSchemaRef_lambda_83_lambda_252
pub fn p_useSchemaRef_useSchemaRef_lambda_83_lambda_252(bound: &[V], args: &[V]) -> R {
    let mut v_refs = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_rootId = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_loadSchema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_refs, &crate::lit!("forEach"), &[proc_value(p_useSchemaRef_useSchemaRef_lambda_83_lambda_252_lambda_333, vec![v_loadSchema.clone(), v_rootId.clone()], "")], false, false, "refs.forEach")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaLayer_SchemaLayerGroupBase_lambda_253 (packages/react/src/SchemaLayer/SchemaLayer.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaLayer/SchemaLayer.tsx:15#SchemaLayer_SchemaLayerGroupBase_lambda_253
pub fn p_SchemaLayer_SchemaLayerGroupBase_lambda_253(bound: &[V], args: &[V]) -> R {
    let mut v_onSchema = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_currentSchema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_called_1: V = V::Undef;
    if truthy(&V::Bool(truthy(&v_onSchema))) {
        v_called_1 = call_text(&v_onSchema, &[v_currentSchema.clone()], "onSchema")?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_86_lambda_254 (packages/react/src/SchemaPluginsAdapter/SchemaPluginsAdapter.tsx)
/// @origin @ui-schema/react@0.0.0/SchemaPluginsAdapter/SchemaPluginsAdapter.tsx:14#SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_86_lambda_254
pub fn p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_86_lambda_254(bound: &[V], args: &[V]) -> R {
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

/// getScopedData (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:10#getScopedData
pub fn p_storeUpdater_getScopedData(bound: &[V], args: &[V]) -> R {
    let v_store = args.get(0).unwrap_or(&V::Undef);
    let v_scopes = args.get(1).unwrap_or(&V::Undef);
    let v_storeKeys = args.get(2).unwrap_or(&V::Undef);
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
    v_called_1 = method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("value")], false, false, "scopes.includes")?;
    if truthy(&V::Bool(truthy(&v_called_1))) {
        if truthy(&V::Bool(truthy(&member(v_storeKeys, &crate::lit!("size"))?))) {
            if truthy(&{ let t = V::Bool(strict_eq(&member(v_store, &crate::lit!("values"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(v_store, &crate::lit!("values"))?) } }) {
                v_opt_3 = V::Undef;
            } else {
                v_port_2 = adapters::port("immutable.getIn", &[member(v_store, &crate::lit!("values"))?, (*v_storeKeys).clone()], "store.values?.getIn")?;
                v_opt_3 = v_port_2.clone();
            }
            v_t_4 = v_opt_3.clone();
        } else {
            v_t_4 = member(v_store, &crate::lit!("values"))?;
        }
        let _ = put(&v_data, &crate::lit!("value"), v_t_4.clone()).map(|_| V::Null)?;
    }
    v_called_5 = method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("internal")], false, false, "scopes.includes")?;
    if truthy(&V::Bool(truthy(&v_called_5))) {
        if truthy(&V::Bool(truthy(&member(v_storeKeys, &crate::lit!("size"))?))) {
            if truthy(&{ let t = V::Bool(strict_eq(&member(v_store, &crate::lit!("internals"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(v_store, &crate::lit!("internals"))?) } }) {
                v_opt_8 = V::Undef;
            } else {
                v_r_6 = p_UIStore_addNestKey(&[], &[crate::lit!("children"), (*v_storeKeys).clone()])?;
                v_port_7 = adapters::port("immutable.getIn", &[member(v_store, &crate::lit!("internals"))?, v_r_6.clone()], "store.internals?.getIn")?;
                v_opt_8 = v_port_7.clone();
            }
            v_r_9 = p_storeUpdater_getSelf(&[], &[v_opt_8.clone(), crate::lit!("self")])?;
            v_t_12 = v_r_9.clone();
        } else {
            if truthy(&{ let t = V::Bool(strict_eq(&member(v_store, &crate::lit!("internals"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(v_store, &crate::lit!("internals"))?) } }) {
                v_opt_11 = V::Undef;
            } else {
                v_port_10 = adapters::port("immutable.get", &[member(v_store, &crate::lit!("internals"))?, crate::lit!("self")], "store.internals?.get")?;
                v_opt_11 = v_port_10.clone();
            }
            v_t_12 = v_opt_11.clone();
        }
        let _ = put(&v_data, &crate::lit!("internal"), v_t_12.clone()).map(|_| V::Null)?;
    }
    v_called_13 = method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("valid")], false, false, "scopes.includes")?;
    if truthy(&V::Bool(truthy(&v_called_13))) {
        v_called_14 = method_call(v_store, &crate::lit!("getValidity"), &[], false, false, "store.getValidity")?;
        v_r_15 = p_getValidity_getValidity(&[], &[(*v_storeKeys).clone(), v_called_14.clone()])?;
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
    v_called_19 = method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("meta")], false, false, "scopes.includes")?;
    if truthy(&V::Bool(truthy(&v_called_19))) {
        let _ = put(&v_data, &crate::lit!("meta"), member(v_store, &crate::lit!("meta"))?).map(|_| V::Null)?;
    }
    return Ok(v_data.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_228_lambda_324 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:120#storeUpdater_storeActionHandlersMap_value_lambda_228_lambda_324
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_228_lambda_324(bound: &[V], args: &[V]) -> R {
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
    v_port_3 = adapters::port("immutable.update", &[v_t_2.clone(), crate::lit!("children"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_228_lambda_324_lambda_372, vec![v_data.clone()], "")], "")?;
    return Ok(v_port_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:140#storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325(bound: &[V], args: &[V]) -> R {
    let mut v_internal = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_action = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_opt_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&v_internal, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_internal) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_port_1 = adapters::port("immutable.update", &[v_internal.clone(), crate::lit!("children"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325_lambda_373, vec![v_action.clone()], "")], "internal?.update")?;
        v_opt_2 = v_port_1.clone();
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
    let mut v_opt_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_opt_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(v_action, &V::Null)); if truthy(&t) { t } else { is_undefined(v_action) } }) {
        v_opt_2 = V::Undef;
    } else if truthy(&{ let t = V::Bool(strict_eq(&member(v_action, &crate::lit!("schema"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(v_action, &crate::lit!("schema"))?) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_port_1 = adapters::port("immutable.get", &[member(v_action, &crate::lit!("schema"))?, crate::lit!("deleteOnEmpty")], "action?.schema?.get")?;
        v_opt_2 = v_port_1.clone();
    }
    if truthy(&{ let t = V::Bool(strict_eq(v_action, &V::Null)); if truthy(&t) { t } else { is_undefined(v_action) } }) {
        v_opt_4 = V::Undef;
    } else if truthy(&{ let t = V::Bool(strict_eq(&member(v_action, &crate::lit!("schema"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(v_action, &crate::lit!("schema"))?) } }) {
        v_opt_4 = V::Undef;
    } else {
        v_port_3 = adapters::port("immutable.get", &[member(v_action, &crate::lit!("schema"))?, crate::lit!("type")], "action?.schema?.get")?;
        v_opt_4 = v_port_3.clone();
    }
    v_r_5 = p_UIStore_shouldDeleteOnEmpty(&[], &[(*v_value).clone(), (if truthy(&V::Bool(truthy(&v_opt_2))) { v_opt_2.clone() } else { (if truthy(&{ let t = V::Bool(strict_eq(v_action, &V::Null)); if truthy(&t) { t } else { is_undefined(v_action) } }) { V::Undef } else { member(v_action, &crate::lit!("required"))? }) }), v_opt_4.clone()])?;
    return Ok(v_r_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:163#storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326(bound: &[V], args: &[V]) -> R {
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
    v_port_4 = adapters::port("immutable.update", &[v_t_3.clone(), crate::lit!("children"), proc_value(p_storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326_lambda_374, vec![v_action.clone()], "")], "")?;
    return Ok(v_port_4.clone());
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
    let mut v_called_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_called_1 = method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("value")], false, false, "scopes.includes")?;
    if truthy(&V::Bool(truthy(&v_called_1))) {
        v_r_2 = p_scopeUpdaterValues_scopeUpdaterValues(&[], &[v_store.clone(), (*v_storeKeys).clone(), member(v_data, &crate::lit!("value"))?, (*v_op).clone()])?;
        v_store = v_r_2.clone();
    }
    v_called_3 = method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("internal")], false, false, "scopes.includes")?;
    if truthy(&V::Bool(truthy(&v_called_3))) {
        v_r_4 = p_scopeUpdaterInternals_scopeUpdaterInternals(&[], &[v_store.clone(), (*v_storeKeys).clone(), member(v_data, &crate::lit!("internal"))?, (*v_op).clone()])?;
        v_store = v_r_4.clone();
    }
    v_called_5 = method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("valid")], false, false, "scopes.includes")?;
    if truthy(&V::Bool(truthy(&v_called_5))) {
        v_r_6 = p_scopeUpdaterValidity_scopeUpdaterValidity(&[], &[v_store.clone(), (*v_storeKeys).clone(), member(v_data, &crate::lit!("valid"))?, (*v_op).clone()])?;
        v_store = v_r_6.clone();
    }
    v_called_7 = method_call(v_scopes, &crate::lit!("includes"), &[crate::lit!("meta")], false, false, "scopes.includes")?;
    if truthy(&V::Bool(truthy(&v_called_7))) {
        v_port_8 = adapters::port("immutable.set", &[v_store.clone(), crate::lit!("meta"), member(v_data, &crate::lit!("meta"))?], "store.set")?;
        v_store = v_port_8.clone();
    }
    return Ok(v_store.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:191#storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327(bound: &[V], args: &[V]) -> R {
    let v_s = args.get(0).unwrap_or(&V::Undef);
    return Ok(V::Bool(!strict_eq(v_s, &crate::lit!("value"))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_232_lambda_328 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:218#storeUpdater_storeActionHandlersMap_value_lambda_232_lambda_328
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_232_lambda_328(bound: &[V], args: &[V]) -> R {
    let v_s = args.get(0).unwrap_or(&V::Undef);
    return Ok(V::Bool(!strict_eq(v_s, &crate::lit!("value"))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DependentHandler_DependentRenderer_lambda_246_lambda_331 (packages/react/src/DependentHandler/DependentHandler.tsx)
/// @origin @ui-schema/react@0.0.0/DependentHandler/DependentHandler.tsx:21#DependentHandler_DependentRenderer_lambda_246_lambda_331
pub fn p_DependentHandler_DependentRenderer_lambda_246_lambda_331(bound: &[V], args: &[V]) -> R {
    let mut v_key = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_dependencies = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_dependentSchemas = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_dependentRequired = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_currentValues = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_scope_2 = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 4) };
    let mut v_port_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_key_dependencies: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_key_dependentSchemas: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_key_dependentRequired: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_r_12: V = V::Undef;
    let mut v_r_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_t_16: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_t_19: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_currentRequired: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    if truthy(&V::Bool(truthy(&v_dependencies))) {
        v_port_1 = adapters::port("immutable.get", &[v_dependencies.clone(), v_key.clone()], "dependencies.get")?;
        v_t_2 = v_port_1.clone();
    } else {
        v_t_2 = V::Undef;
    }
    v_key_dependencies = v_t_2.clone();
    if truthy(&V::Bool(truthy(&v_dependentSchemas))) {
        v_port_3 = adapters::port("immutable.get", &[v_dependentSchemas.clone(), v_key.clone()], "dependentSchemas.get")?;
        v_t_4 = v_port_3.clone();
    } else {
        v_t_4 = V::Undef;
    }
    v_key_dependentSchemas = v_t_4.clone();
    if truthy(&V::Bool(truthy(&v_dependentRequired))) {
        v_port_5 = adapters::port("immutable.get", &[v_dependentRequired.clone(), v_key.clone()], "dependentRequired.get")?;
        v_t_6 = v_port_5.clone();
    } else {
        v_t_6 = V::Undef;
    }
    v_key_dependentRequired = v_t_6.clone();
    v_port_7 = adapters::port("immutable.get", &[v_currentValues.clone(), v_key.clone()], "currentValues.get")?;
    if truthy(&not(&is_undefined(&v_port_7))) {
        v_port_8 = adapters::port("immutable.Map.isMap", &[v_key_dependencies.clone()], "Map.isMap")?;
        v_t_10 = v_port_8.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_10)))) {
            v_port_9 = adapters::port("immutable.Map.isMap", &[v_key_dependentSchemas.clone()], "Map.isMap")?;
            v_t_10 = v_port_9.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_10))) {
            v_port_11 = adapters::port("immutable.Map.isMap", &[v_key_dependencies.clone()], "Map.isMap")?;
            if truthy(&V::Bool(truthy(&v_port_11))) {
                v_r_12 = p_mergeSchema_mergeSchema(&[], &[member(&v_scope_2, &crate::lit!("parsedSchema"))?, v_key_dependencies.clone()])?;
                let _ = put(&v_scope_2, &crate::lit!("parsedSchema"), v_r_12.clone()).map(|_| V::Null)?;
            } else {
                v_r_13 = p_mergeSchema_mergeSchema(&[], &[member(&v_scope_2, &crate::lit!("parsedSchema"))?, v_key_dependentSchemas.clone()])?;
                let _ = put(&v_scope_2, &crate::lit!("parsedSchema"), v_r_13.clone()).map(|_| V::Null)?;
            }
        }
        v_port_14 = adapters::port("immutable.List.isList", &[v_key_dependencies.clone()], "List.isList")?;
        v_t_16 = v_port_14.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_16)))) {
            v_port_15 = adapters::port("immutable.List.isList", &[v_key_dependentRequired.clone()], "List.isList")?;
            v_t_16 = v_port_15.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_16))) {
            v_port_17 = adapters::port("immutable.get", &[member(&v_scope_2, &crate::lit!("parsedSchema"))?, crate::lit!("required")], "parsedSchema.get")?;
            v_t_19 = v_port_17.clone();
            if truthy(&not(&V::Bool(truthy(&v_t_19)))) {
                v_port_18 = adapters::port("immutable.List", &[], "List")?;
                v_t_19 = v_port_18.clone();
            }
            v_currentRequired = v_t_19.clone();
            v_port_20 = adapters::port("immutable.List.isList", &[v_key_dependencies.clone()], "List.isList")?;
            if truthy(&V::Bool(truthy(&v_port_20))) {
                v_port_21 = adapters::port("immutable.concat", &[v_currentRequired.clone(), v_key_dependencies.clone()], "currentRequired.concat")?;
                v_port_22 = adapters::port("immutable.set", &[member(&v_scope_2, &crate::lit!("parsedSchema"))?, crate::lit!("required"), v_port_21.clone()], "parsedSchema.set")?;
                let _ = put(&v_scope_2, &crate::lit!("parsedSchema"), v_port_22.clone()).map(|_| V::Null)?;
            } else {
                v_port_23 = adapters::port("immutable.concat", &[v_currentRequired.clone(), v_key_dependentRequired.clone()], "currentRequired.concat")?;
                v_port_24 = adapters::port("immutable.set", &[member(&v_scope_2, &crate::lit!("parsedSchema"))?, crate::lit!("required"), v_port_23.clone()], "parsedSchema.set")?;
                let _ = put(&v_scope_2, &crate::lit!("parsedSchema"), v_port_24.clone()).map(|_| V::Null)?;
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// parseRefs_handleResolve_lambda_332 (packages/react/src/ReferencingHandler/parseRefs.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/parseRefs.ts:38#parseRefs_handleResolve_lambda_332
pub fn p_parseRefs_handleResolve_lambda_332(bound: &[V], args: &[V]) -> R {
    let mut v_subSchema = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_context = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_keywords = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_keyword = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_recursive = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 4) };
    let mut v_t_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_res: V = V::Undef;
    v_t_1 = member(&v_keywords, &v_keyword)?;
    v_r_2 = p_parseRefs_parseRefs(&[], &[v_subSchema.clone(), v_context.clone(), (if truthy(&V::Bool(truthy(&v_t_1))) { v_t_1.clone() } else { v_recursive.clone() }), member(&v_scope_1, &crate::lit!("pending"))?])?;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_2), &crate::lit!("error")))) {
        return Ok(v_r_2.clone());
    } else {
        v_res = v_r_2.clone();
        let _ = put(&v_scope_1, &crate::lit!("pending"), member(&v_res, &crate::lit!("pending"))?).map(|_| V::Null)?;
        return Ok(member(&v_res, &crate::lit!("schema"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// useSchemaRef_useSchemaRef_lambda_83_lambda_252_lambda_333 (packages/react/src/ReferencingHandler/useSchemaRef.ts)
/// @origin @ui-schema/react@0.0.0/ReferencingHandler/useSchemaRef.ts:38#useSchemaRef_useSchemaRef_lambda_83_lambda_252_lambda_333
pub fn p_useSchemaRef_useSchemaRef_lambda_83_lambda_252_lambda_333(bound: &[V], args: &[V]) -> R {
    let mut v_versions = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_refId = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_loadSchema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_rootId = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_opt_3: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&v_versions, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_versions) } }) {
        v_opt_3 = V::Undef;
    } else {
        v_called_2 = method_call(&v_versions, &crate::lit!("toArray"), &[], true, false, "versions?.toArray")?;
        v_opt_3 = v_called_2.clone();
    }
    v_called_1 = call_text(&v_loadSchema, &[v_refId.clone(), v_rootId.clone(), v_opt_3.clone()], "loadSchema")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getSelf (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:41#getSelf
pub fn p_storeUpdater_getSelf(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let mut v_selfKey = arg(args, 1);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&is_undefined(&v_selfKey)) {
        v_selfKey = crate::lit!("self");
    }
    v_port_1 = adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "Map.isMap")?;
    if truthy(&V::Bool(truthy(&v_port_1))) {
        v_port_2 = adapters::port("immutable.get", &[(*v_value).clone(), v_selfKey.clone()], "value.get")?;
        return Ok(v_port_2.clone());
    } else {
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// storeUpdater_storeActionHandlersMap_value_lambda_228_lambda_324_lambda_372 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:121#storeUpdater_storeActionHandlersMap_value_lambda_228_lambda_324_lambda_372
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_228_lambda_324_lambda_372(bound: &[V], args: &[V]) -> R {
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

/// storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325_lambda_373 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:140#storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325_lambda_373
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325_lambda_373(bound: &[V], args: &[V]) -> R {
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

/// storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326_lambda_374 (packages/react/src/storeUpdater/storeUpdater.ts)
/// @origin @ui-schema/react@0.0.0/storeUpdater/storeUpdater.ts:164#storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326_lambda_374
pub fn p_storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326_lambda_374(bound: &[V], args: &[V]) -> R {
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

/// PROGRESS_NONE (made once)
/// @origin @ui-schema/react@0.0.0/UIApi/UIApi.tsx:10#PROGRESS_NONE (made once)
pub fn p_UIApi_PROGRESS_NONE_value(bound: &[V], args: &[V]) -> R {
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
        "UIMeta_UIMetaProvider_lambda_5" => Some((p_UIMeta_UIMetaProvider_lambda_5 as ProcFn, &["props"])),
        "UIMeta_UIMetaContextObj_value" => Some((p_UIMeta_UIMetaContextObj_value as ProcFn, &[])),
        "UIStoreProvider_UIStoreProvider_lambda_6" => Some((p_UIStoreProvider_UIStoreProvider_lambda_6 as ProcFn, &["showValidity", "store"])),
        "UIStoreProvider_UIStoreContextObj_value" => Some((p_UIStoreProvider_UIStoreContextObj_value as ProcFn, &[])),
        "WidgetEngine_isRootProps" => Some((p_WidgetEngine_isRootProps as ProcFn, &["props"])),
        "applyWidgetEngine_applyWidgetEngine_lambda_37" => Some((p_applyWidgetEngine_applyWidgetEngine_lambda_37 as ProcFn, &["p", "CustomWidget"])),
        "applyWidgetEngine_injectWidgetEngine_lambda_38" => Some((p_applyWidgetEngine_injectWidgetEngine_lambda_38 as ProcFn, &["p", "Wrapper", "CustomWidget"])),
        "SchemaResourceProvider_SchemaResourceProviderBase_lambda_39" => Some((p_SchemaResourceProvider_SchemaResourceProviderBase_lambda_39 as ProcFn, &["resources", "resource", "schema"])),
        "SchemaResourceProvider_SchemaResourceContext_value" => Some((p_SchemaResourceProvider_SchemaResourceContext_value as ProcFn, &[])),
        "scopeUpdaterInternals_scopeUpdaterInternals_lambda_40" => Some((p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_40 as ProcFn, &["key"])),
        "scopeUpdaterInternals_scopeUpdaterInternals_lambda_41" => Some((p_scopeUpdaterInternals_scopeUpdaterInternals_lambda_41 as ProcFn, &[])),
        "scopeUpdaterInternals_scopeUpdaterInternals2_lambda_42" => Some((p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_42 as ProcFn, &["key"])),
        "scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43" => Some((p_scopeUpdaterInternals_scopeUpdaterInternals2_lambda_43 as ProcFn, &[])),
        "scopeUpdaterValidity_scopeUpdaterValidity_lambda_44" => Some((p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_44 as ProcFn, &["key"])),
        "scopeUpdaterValidity_scopeUpdaterValidity_lambda_45" => Some((p_scopeUpdaterValidity_scopeUpdaterValidity_lambda_45 as ProcFn, &[])),
        "scopeUpdaterValues_scopeUpdaterValues_lambda_46" => Some((p_scopeUpdaterValues_scopeUpdaterValues_lambda_46 as ProcFn, &["key"])),
        "storeUpdater_createActionsReducer_lambda_47" => Some((p_storeUpdater_createActionsReducer_lambda_47 as ProcFn, &["actions", "handlersMap"])),
        "storeUpdater_storeActionHandlersMap_value" => Some((p_storeUpdater_storeActionHandlersMap_value as ProcFn, &[])),
        "UIApi_reducer" => Some((p_UIApi_reducer as ProcFn, &["state", "action"])),
        "UIApi_initialState" => Some((p_UIApi_initialState as ProcFn, &["arg_0"])),
        "UIApi_UIApiProvider_lambda_48" => Some((p_UIApi_UIApiProvider_lambda_48 as ProcFn, &["url", "loadSchema", "dispatch", "noCache"])),
        "UIApi_UIApiProvider_lambda_49" => Some((p_UIApi_UIApiProvider_lambda_49 as ProcFn, &["state", "loadSchemaFn"])),
        "extractValidity_extractValidity_lambda_50" => Some((p_extractValidity_extractValidity_lambda_50 as ProcFn, &["p", "Component"])),
        "extractValue_extractValue_lambda_51" => Some((p_extractValue_extractValue_lambda_51 as ProcFn, &["p", "Component"])),
        "UIStore_UIStore_value_lambda_52" => Some((p_UIStore_UIStore_value_lambda_52 as ProcFn, &["this"])),
        "UIStore_UIStore_value_lambda_53" => Some((p_UIStore_UIStore_value_lambda_53 as ProcFn, &["this"])),
        "UIStore_UIStore_value_lambda_54" => Some((p_UIStore_UIStore_value_lambda_54 as ProcFn, &["this"])),
        "UIStore_UIStore_value_lambda_55" => Some((p_UIStore_UIStore_value_lambda_55 as ProcFn, &["this"])),
        "UIStore_UIStore_value_lambda_56" => Some((p_UIStore_UIStore_value_lambda_56 as ProcFn, &["this", "storeKeys"])),
        "UIStore_UIStore_value_lambda_57" => Some((p_UIStore_UIStore_value_lambda_57 as ProcFn, &["this", "storeKeys"])),
        "UIStore_addNestKey_lambda_58" => Some((p_UIStore_addNestKey_lambda_58 as ProcFn, &["nk", "sk", "i", "maxI", "storeKeysNestedKey"])),
        "UIStoreProvider_UIConfigProvider_lambda_59" => Some((p_UIStoreProvider_UIConfigProvider_lambda_59 as ProcFn, &["props"])),
        "UIStoreProvider_UIConfigContextObj_value" => Some((p_UIStoreProvider_UIConfigContextObj_value as ProcFn, &[])),
        "UIStoreActionsProvider_UIStoreActionsProvider_lambda_60" => Some((p_UIStoreActionsProvider_UIStoreActionsProvider_lambda_60 as ProcFn, &["onChange"])),
        "UIStoreActionsProvider_UIStoreActionsContextObj_value" => Some((p_UIStoreActionsProvider_UIStoreActionsContextObj_value as ProcFn, &[])),
        "useDebounceValue_useIsomorphicLayoutEffect_value" => Some((p_useDebounceValue_useIsomorphicLayoutEffect_value as ProcFn, &[])),
        "useDebounceValue_useDebounceValue_lambda_61" => Some((p_useDebounceValue_useDebounceValue_lambda_61 as ProcFn, &["setBounceVal", "value", "timer"])),
        "useDebounceValue_useDebounceValue_lambda_62" => Some((p_useDebounceValue_useDebounceValue_lambda_62 as ProcFn, &["bounceVal", "timer", "setter", "debounceTime"])),
        "useDebounceValue_useDebounceValue_lambda_63" => Some((p_useDebounceValue_useDebounceValue_lambda_63 as ProcFn, &["currentVal", "bounceVal", "timer", "setter"])),
        "useDebounceValue_useDebounceValue_lambda_64" => Some((p_useDebounceValue_useDebounceValue_lambda_64 as ProcFn, &["nextVal", "setBounceVal"])),
        "ValidityReporter_ValidityReporter_lambda_65" => Some((p_ValidityReporter_ValidityReporter_lambda_65 as ProcFn, &["onChange", "storeKeys", "realValid", "errorsRef"])),
        "ValidityReporter_ValidityReporter_lambda_66" => Some((p_ValidityReporter_ValidityReporter_lambda_66 as ProcFn, &["onChange", "storeKeys"])),
        "NextPlugin_useNext_lambda_67" => Some((p_NextPlugin_useNext_lambda_67 as ProcFn, &["WidgetRenderer", "widgetPlugins"])),
        "NextPlugin_makeNext_lambda_68" => Some((p_NextPlugin_makeNext_lambda_68 as ProcFn, &["i"])),
        "NextPlugin_makeNext_lambda_69" => Some((p_NextPlugin_makeNext_lambda_69 as ProcFn, &["props", "Next", "NextNextComponent"])),
        "NextPlugin_makeNext_lambda_70" => Some((p_NextPlugin_makeNext_lambda_70 as ProcFn, &[])),
        "WidgetRenderer_WidgetRenderer_lambda_71" => Some((p_WidgetRenderer_WidgetRenderer_lambda_71 as ProcFn, &["onErrors", "currentErrors"])),
        "WidgetRenderer_WidgetRenderer_lambda_72" => Some((p_WidgetRenderer_WidgetRenderer_lambda_72 as ProcFn, &["isVirtual", "binding", "WidgetOverride", "widgetName", "schemaType"])),
        "useSchemaCombine_handleSchemaCombine_lambda_73" => Some((p_useSchemaCombine_handleSchemaCombine_lambda_73 as ProcFn, &["subSchema", "value", "validate", "scope_1"])),
        "useSchemaCombine_useSchemaCombine_lambda_74" => Some((p_useSchemaCombine_useSchemaCombine_lambda_74 as ProcFn, &["validate", "value", "schema"])),
        "DefaultHandler_DefaultHandler_lambda_75" => Some((p_DefaultHandler_DefaultHandler_lambda_75 as ProcFn, &["defaultHandled", "defaultVal", "valRef", "onChange", "storeKeys"])),
        "DependentHandler_DependentRenderer" => Some((p_DependentHandler_DependentRenderer as ProcFn, &["arg_0"])),
        "InjectSplitSchemaPlugin_InjectSplitSchemaPlugin_lambda_76" => Some((p_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin_lambda_76 as ProcFn, &["k"])),
        "ObjectRenderer_ObjectRendererBase_lambda_77" => Some((p_ObjectRenderer_ObjectRendererBase_lambda_77 as ProcFn, &["childSchema", "childKey", "props", "schema", "storeKeys"])),
        "parseRefs_parseRefs_lambda_78" => Some((p_parseRefs_parseRefs_lambda_78 as ProcFn, &["refPref", "scope_2"])),
        "parseRefs_parseRefsInConditionalKeywords" => Some((p_parseRefs_parseRefsInConditionalKeywords as ProcFn, &["schema", "context", "recursive", "pending"])),
        "parseRefs_parseRefsInRenderingKeywords" => Some((p_parseRefs_parseRefsInRenderingKeywords as ProcFn, &["schema", "context", "recursive", "pending"])),
        "resolveRef_resolveRef_lambda_79" => Some((p_resolveRef_resolveRef_lambda_79 as ProcFn, &["def", "ref"])),
        "schemaRefUtils_removeFragmentFromRevUrl" => Some((p_schemaRefUtils_removeFragmentFromRevUrl as ProcFn, &["url"])),
        "useSchemaNetworkRef_useSchemaNetworkRef_lambda_80" => Some((p_useSchemaNetworkRef_useSchemaNetworkRef_lambda_80 as ProcFn, &["ref", "rootId", "versions", "id", "loader"])),
        "useSchemaNetworkRef_useSchemaNetworkRef_lambda_81" => Some((p_useSchemaNetworkRef_useSchemaNetworkRef_lambda_81 as ProcFn, &["ref", "rootId", "version", "id", "currentSchemas"])),
        "useSchemaRef_useSchemaRef_lambda_82" => Some((p_useSchemaRef_useSchemaRef_lambda_82 as ProcFn, &["definitions", "isRoot", "maybeRootSchema", "getSchema", "scope_1"])),
        "useSchemaRef_useSchemaRef_lambda_83" => Some((p_useSchemaRef_useSchemaRef_lambda_83 as ProcFn, &["refsPending", "loadSchema"])),
        "SchemaLayer_SchemaLayerGroupBase" => Some((p_SchemaLayer_SchemaLayerGroupBase as ProcFn, &["arg_0"])),
        "SchemaRootProvider_SchemaRootProviderBase_lambda_84" => Some((p_SchemaRootProvider_SchemaRootProviderBase_lambda_84 as ProcFn, &["id", "schema", "further"])),
        "SchemaRootProvider_SchemaRootContext_value" => Some((p_SchemaRootProvider_SchemaRootContext_value as ProcFn, &[])),
        "VirtualWidgetRenderer_VirtualArrayRenderer_lambda_85" => Some((p_VirtualWidgetRenderer_VirtualArrayRenderer_lambda_85 as ProcFn, &["_val", "i", "items", "schema", "storeKeys", "virtualWidgets", "binding"])),
        "SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_86" => Some((p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_86 as ProcFn, &["arg_0", "schemaPlugins"])),
        "isInvalid_searchRecursive" => Some((p_isInvalid_searchRecursive as ProcFn, &["immutable", "count_"])),
        "UIMeta_UIMetaContextObj_value_lambda_200" => Some((p_UIMeta_UIMetaContextObj_value_lambda_200 as ProcFn, &["text"])),
        "UIMeta_UIMetaContextObj_value_lambda_201" => Some((p_UIMeta_UIMetaContextObj_value_lambda_201 as ProcFn, &["arg_0"])),
        "storeUpdater_createActionsReducer_lambda_47_lambda_227" => Some((p_storeUpdater_createActionsReducer_lambda_47_lambda_227 as ProcFn, &["oldStore", "handlersMap", "scope_1"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_228" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_228 as ProcFn, &["store", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_229" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_229 as ProcFn, &["store", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_230" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_230 as ProcFn, &["store", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_231" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_231 as ProcFn, &["store", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_232" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_232 as ProcFn, &["store", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_233" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_233 as ProcFn, &["store", "action"])),
        "UIApi_reducer_lambda_234" => Some((p_UIApi_reducer_lambda_234 as ProcFn, &["state", "action"])),
        "UIApi_schemasLoaded_value" => Some((p_UIApi_schemasLoaded_value as ProcFn, &[])),
        "UIApi_UIApiProvider_lambda_48_lambda_235" => Some((p_UIApi_UIApiProvider_lambda_48_lambda_235 as ProcFn, &["loadedSchema", "url", "dispatch", "noCache"])),
        "UIApi_UIApiProvider_lambda_48_lambda_236" => Some((p_UIApi_UIApiProvider_lambda_48_lambda_236 as ProcFn, &["url"])),
        "useDebounceValue_useDebounceValue_lambda_61_lambda_237" => Some((p_useDebounceValue_useDebounceValue_lambda_61_lambda_237 as ProcFn, &["timer"])),
        "useDebounceValue_useDebounceValue_lambda_62_lambda_238" => Some((p_useDebounceValue_useDebounceValue_lambda_62_lambda_238 as ProcFn, &["setter", "bounceVal"])),
        "useDebounceValue_useDebounceValue_lambda_62_lambda_239" => Some((p_useDebounceValue_useDebounceValue_lambda_62_lambda_239 as ProcFn, &["timer"])),
        "ValidityReporter_ValidityReporter_lambda_66_lambda_241" => Some((p_ValidityReporter_ValidityReporter_lambda_66_lambda_241 as ProcFn, &["onChange", "storeKeys"])),
        "useSchemaCombine_handleSchemaCombine_lambda_73_lambda_242" => Some((p_useSchemaCombine_handleSchemaCombine_lambda_73_lambda_242 as ProcFn, &["subSchema1", "value", "validate", "scope_1"])),
        "DefaultHandler_DefaultHandler_lambda_75_lambda_244" => Some((p_DefaultHandler_DefaultHandler_lambda_75_lambda_244 as ProcFn, &["arg_0", "defaultVal"])),
        "DefaultHandler_DefaultHandler_lambda_75_lambda_245" => Some((p_DefaultHandler_DefaultHandler_lambda_75_lambda_245 as ProcFn, &["arg_0"])),
        "DependentHandler_DependentRenderer_lambda_246" => Some((p_DependentHandler_DependentRenderer_lambda_246 as ProcFn, &["schema", "currentValues", "dependencies", "dependentSchemas", "dependentRequired", "scope_7"])),
        "parseRefs_checkSchema_value" => Some((p_parseRefs_checkSchema_value as ProcFn, &[])),
        "parseRefs_handleResolve" => Some((p_parseRefs_handleResolve as ProcFn, &["keywords", "condition", "schema", "context", "recursive", "pending"])),
        "parseRefs_checkConditionalNestedMapSchema_value" => Some((p_parseRefs_checkConditionalNestedMapSchema_value as ProcFn, &[])),
        "parseRefs_parseRefsInConditionalKeywords_lambda_247" => Some((p_parseRefs_parseRefsInConditionalKeywords_lambda_247 as ProcFn, &["schemaMap"])),
        "parseRefs_checkConditionalNestedArraySchema_value" => Some((p_parseRefs_checkConditionalNestedArraySchema_value as ProcFn, &[])),
        "parseRefs_parseRefsInConditionalKeywords_lambda_248" => Some((p_parseRefs_parseRefsInConditionalKeywords_lambda_248 as ProcFn, &["schemaList"])),
        "parseRefs_checkNestedMapSchema_value" => Some((p_parseRefs_checkNestedMapSchema_value as ProcFn, &[])),
        "parseRefs_parseRefsInRenderingKeywords_lambda_249" => Some((p_parseRefs_parseRefsInRenderingKeywords_lambda_249 as ProcFn, &["schemaMap"])),
        "parseRefs_checkNestedArraySchema_value" => Some((p_parseRefs_checkNestedArraySchema_value as ProcFn, &[])),
        "parseRefs_parseRefsInRenderingKeywords_lambda_250" => Some((p_parseRefs_parseRefsInRenderingKeywords_lambda_250 as ProcFn, &["schemaList"])),
        "useSchemaNetworkRef_getUrls" => Some((p_useSchemaNetworkRef_getUrls as ProcFn, &["schemaRef", "id"])),
        "useSchemaRef_useSchemaRef_lambda_83_lambda_252" => Some((p_useSchemaRef_useSchemaRef_lambda_83_lambda_252 as ProcFn, &["refs", "rootId", "loadSchema"])),
        "SchemaLayer_SchemaLayerGroupBase_lambda_253" => Some((p_SchemaLayer_SchemaLayerGroupBase_lambda_253 as ProcFn, &["onSchema", "currentSchema"])),
        "SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_86_lambda_254" => Some((p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder_lambda_86_lambda_254 as ProcFn, &["schemaPlugins", "resource", "props"])),
        "storeUpdater_getScopedData" => Some((p_storeUpdater_getScopedData as ProcFn, &["store", "scopes", "storeKeys"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_228_lambda_324" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_228_lambda_324 as ProcFn, &["internal", "data"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325 as ProcFn, &["internal", "action"])),
        "storeUpdater_shouldDelete" => Some((p_storeUpdater_shouldDelete as ProcFn, &["value", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326 as ProcFn, &["value", "action"])),
        "storeUpdater_updateScopedData" => Some((p_storeUpdater_updateScopedData as ProcFn, &["store", "scopes", "storeKeys", "data", "op"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_231_lambda_327 as ProcFn, &["s"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_232_lambda_328" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_232_lambda_328 as ProcFn, &["s"])),
        "DependentHandler_DependentRenderer_lambda_246_lambda_331" => Some((p_DependentHandler_DependentRenderer_lambda_246_lambda_331 as ProcFn, &["key", "dependencies", "dependentSchemas", "dependentRequired", "currentValues", "scope_2"])),
        "parseRefs_handleResolve_lambda_332" => Some((p_parseRefs_handleResolve_lambda_332 as ProcFn, &["subSchema", "context", "keywords", "keyword", "recursive", "scope_1"])),
        "useSchemaRef_useSchemaRef_lambda_83_lambda_252_lambda_333" => Some((p_useSchemaRef_useSchemaRef_lambda_83_lambda_252_lambda_333 as ProcFn, &["versions", "refId", "loadSchema", "rootId"])),
        "storeUpdater_getSelf" => Some((p_storeUpdater_getSelf as ProcFn, &["value", "selfKey"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_228_lambda_324_lambda_372" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_228_lambda_324_lambda_372 as ProcFn, &["internalInternals", "data"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325_lambda_373" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_229_lambda_325_lambda_373 as ProcFn, &["internalInternals", "action"])),
        "storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326_lambda_374" => Some((p_storeUpdater_storeActionHandlersMap_value_lambda_230_lambda_326_lambda_374 as ProcFn, &["internalInternals", "action"])),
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
