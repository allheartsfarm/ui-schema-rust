// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_dictionary::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_ds_material::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_engine::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_json_pointer::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_json_schema::model::*;

/// Screen (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:68#Screen
pub fn p_ao_screen_host_src_index_Screen(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_screen: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_onStore: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_done_6: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_store: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_setStore: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_called_14: V = V::Undef;
    let mut v_v: V = V::Undef;
    let mut v_called_16: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_called_15: V = V::Undef;
    let mut v_value_18: V = V::Undef;
    let mut v_value_19: V = V::Undef;
    let mut v_value_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    v_check_1 = destructure(&v_arg_0.clone(), &s("screen"), &V::Null)?;
    v_part_2 = member(&v_arg_0.clone(), &s("screen"))?;
    v_screen = v_part_2.clone();
    v_part_3 = member(&v_arg_0.clone(), &s("onStore"))?;
    v_onStore = v_part_3.clone();
    v_port_4 = or_not_iterable(adapters::port("react.useState", &[proc_value(p_ao_screen_host_src_index_Screen_lambda_1, vec![v_screen.clone()], "")], "React.useState"))?;
    v_port_5 = adapters::port("js.iterator", &[v_port_4.clone()], "")?;
    v_done_6 = V::Bool(false);
    v_part_7 = V::Undef;
    if truthy(&not(&v_done_6.clone())) {
        v_port_8 = adapters::port("js.next", &[v_port_5.clone()], "")?;
        if truthy(&member(&v_port_8.clone(), &s("done"))?) {
            v_done_6 = V::Bool(true);
        } else {
            v_part_7 = member(&v_port_8.clone(), &s("value"))?;
        }
    }
    v_store = v_part_7.clone();
    v_part_9 = V::Undef;
    if truthy(&not(&v_done_6.clone())) {
        v_port_10 = adapters::port("js.next", &[v_port_5.clone()], "")?;
        if truthy(&member(&v_port_10.clone(), &s("done"))?) {
            v_done_6 = V::Bool(true);
        } else {
            v_part_9 = member(&v_port_10.clone(), &s("value"))?;
        }
    }
    v_setStore = v_part_9.clone();
    if truthy(&not(&v_done_6.clone())) {
        v_port_11 = adapters::port("js.iteratorClose", &[v_port_5.clone()], "")?;
    }
    v_port_12 = adapters::port("react.useMemo", &[proc_value(p_ao_screen_host_src_index_Screen_lambda_2, vec![v_screen.clone()], ""), arr(vec![v_screen.clone()])], "React.useMemo")?;
    v_schema = v_port_12.clone();
    v_port_13 = adapters::port("react.useCallback", &[proc_value(p_ao_screen_host_src_index_Screen_lambda_3, vec![v_setStore.clone()], ""), arr(vec![])], "React.useCallback")?;
    v_onChange = v_port_13.clone();
    if truthy(&V::Bool(truthy(&v_onStore.clone()))) {
        v_called_14 = method_call(&v_store.clone(), &s("getValues"), &[], false, false, "store.getValues")?;
        v_v = v_called_14.clone();
        if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_v.clone()))) { member(&v_v.clone(), &s("toJS"))? } else { v_v.clone() })))) {
            v_called_16 = method_call(&v_v.clone(), &s("toJS"), &[], false, false, "v.toJS")?;
            v_t_17 = v_called_16.clone();
        } else {
            v_t_17 = (if truthy(&{ let t = V::Bool(strict_eq(&v_v.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_v.clone()) } }) { V::Null } else { v_v.clone() });
        }
        v_called_15 = call_text(&v_onStore.clone(), &[v_t_17.clone()], "onStore")?;
    }
    v_value_18 = p_ao_screen_host_src_index_binding_value(&[], &[])?;
    v_value_19 = p_ao_screen_host_src_index_t_value(&[], &[])?;
    v_value_20 = p_ao_screen_host_src_index_validate_value(&[], &[])?;
    v_port_21 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), obj(vec![("isRoot", V::Bool(true)), ("schema", v_schema.clone())])], "")?;
    v_port_22 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_GridContainer_GridContainer_GridContainer, vec![], "GridContainer"), p_ds_material_src_GridContainer_GridContainer_GridContainer as ProcFn), V::Null, v_port_21.clone()], "")?;
    v_port_23 = adapters::port("framework.element", &[declared_value(proc_value(p_UIStoreProvider_UIStoreProvider, vec![], "UIStoreProvider"), p_UIStoreProvider_UIStoreProvider as ProcFn), obj(vec![("store", v_store.clone()), ("onChange", v_onChange.clone()), ("showValidity", not(&not(&V::Bool(truthy(&member(&v_screen.clone(), &s("showValidity"))?)))))]), v_port_22.clone()], "")?;
    v_port_24 = adapters::port("framework.element", &[declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn), obj(vec![("binding", v_value_18.clone()), ("t", v_value_19.clone()), ("validate", v_value_20.clone())]), v_port_23.clone()], "")?;
    return Ok(v_port_24.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_src_index_Screen_lambda_1 (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:69#ao_screen_host_src_index_Screen_lambda_1
pub fn p_ao_screen_host_src_index_Screen_lambda_1(bound: &[V], args: &[V]) -> R {
    let mut v_screen = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_t_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    v_t_1 = member(&v_screen.clone(), &s("data"))?;
    v_r_2 = p_createMap_createOrdered(&[], &[(if truthy(&{ let t = V::Bool(strict_eq(&v_t_1.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_t_1.clone()) } }) { obj(vec![]) } else { v_t_1.clone() })])?;
    v_r_3 = p_UIStore_createStore(&[], &[v_r_2.clone()])?;
    return Ok(v_r_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_src_index_Screen_lambda_2 (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:70#ao_screen_host_src_index_Screen_lambda_2
pub fn p_ao_screen_host_src_index_Screen_lambda_2(bound: &[V], args: &[V]) -> R {
    let mut v_screen = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_createMap_createOrderedMap(&[], &[member(&v_screen.clone(), &s("schema"))?])?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_src_index_Screen_lambda_3 (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:71#ao_screen_host_src_index_Screen_lambda_3
pub fn p_ao_screen_host_src_index_Screen_lambda_3(bound: &[V], args: &[V]) -> R {
    let mut v_actions = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_setStore = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setStore.clone(), &[proc_value(p_ao_screen_host_src_index_Screen_lambda_3_lambda_4, vec![v_actions.clone()], "")], "setStore")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// binding (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:48#binding (made once)
pub fn p_ao_screen_host_src_index_binding_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_field_5: V = V::Undef;
    let mut v_value_6: V = V::Undef;
    let mut v_value_7: V = V::Undef;
    let mut v_value_8: V = V::Undef;
    let mut v_value_9: V = V::Undef;
    let mut v_field_10: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("ao_screen_host_src_index_binding_value"))?) {
        return Ok(property(&v_app.clone(), &s("ao_screen_host_src_index_binding_value"))?);
    } else {
        v_value_1 = p_ds_material_src_Binding_Components_Components_bindingComponents_value(&[], &[])?;
        v_value_2 = p_ValidatorPlugin_validatorPlugin_value(&[], &[])?;
        v_value_3 = p_RequiredPlugin_requiredPlugin_value(&[], &[])?;
        v_r_4 = p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder(&[], &[arr(vec![v_value_2.clone(), v_value_3.clone()])])?;
        v_field_5 = arr(vec![declared_value(proc_value(p_DefaultHandler_DefaultHandler, vec![], "DefaultHandler"), p_DefaultHandler_DefaultHandler as ProcFn), v_r_4.clone(), declared_value(proc_value(p_GridItemPlugin_GridItemPlugin, vec![], "GridItemPlugin"), p_GridItemPlugin_GridItemPlugin as ProcFn), declared_value(proc_value(p_ValidityReporter_ValidityReporter, vec![], "ValidityReporter"), p_ValidityReporter_ValidityReporter as ProcFn)]);
        v_value_6 = p_ds_material_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value(&[], &[])?;
        v_value_7 = p_ds_material_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value(&[], &[])?;
        v_value_8 = p_ds_material_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value(&[], &[])?;
        v_value_9 = p_TableAdvanced_TableAdvanced_value(&[], &[])?;
        v_field_10 = merge_maps(&arr(vec![v_value_6.clone(), v_value_7.clone(), obj(vec![("array", member(&v_value_8.clone(), &s("GenericList"))?), ("SelectChips", declared_value(proc_value(p_SelectChips_SelectChipsBase, vec![], "SelectChipsBase"), p_SelectChips_SelectChipsBase as ProcFn)), ("Table", declared_value(proc_value(p_ao_screen_host_src_index_CustomTable, vec![], "CustomTable"), p_ao_screen_host_src_index_CustomTable as ProcFn)), ("TableAdvanced", v_value_9.clone())])]))?;
        let _ = put(&v_app.clone(), &s("ao_screen_host_src_index_binding_value"), merge_maps(&arr(vec![v_value_1.clone(), obj(vec![("InfoRenderer", declared_value(proc_value(p_InfoRenderer_InfoRenderer, vec![], "InfoRenderer"), p_InfoRenderer_InfoRenderer as ProcFn)), ("widgetPlugins", v_field_5.clone()), ("widgets", v_field_10.clone()), ("matchWidget", declared_value(proc_value(p_matchWidget_matchWidget, vec![], "matchWidget"), p_matchWidget_matchWidget as ProcFn)), ("GroupRenderer", declared_value(proc_value(p_GroupRenderer_GroupRenderer, vec![], "GroupRenderer"), p_GroupRenderer_GroupRenderer as ProcFn))])]))?).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("ao_screen_host_src_index_binding_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// t (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:66#t (made once)
pub fn p_ao_screen_host_src_index_t_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("ao_screen_host_src_index_t_value"))?) {
        return Ok(property(&v_app.clone(), &s("ao_screen_host_src_index_t_value"))?);
    } else {
        v_value_1 = p_ao_screen_host_src_index_dicEN_value(&[], &[])?;
        v_r_2 = p_makeTranslator_makeTranslator(&[], &[v_value_1.clone(), s("en")])?;
        let _ = put(&v_app.clone(), &s("ao_screen_host_src_index_t_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("ao_screen_host_src_index_t_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validate (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:54#validate (made once)
pub fn p_ao_screen_host_src_index_validate_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("ao_screen_host_src_index_validate_value"))?) {
        return Ok(property(&v_app.clone(), &s("ao_screen_host_src_index_validate_value"))?);
    } else {
        v_value_1 = p_StandardValidators_standardValidators_value(&[], &[])?;
        v_port_2 = adapters::port("js.items", &[v_value_1.clone()], "standardValidators")?;
        v_value_3 = p_RequiredValidatorLegacy_requiredValidatorLegacy_value(&[], &[])?;
        v_r_4 = p_Validator_Validator(&[], &[concatenate(&[v_port_2.clone(), arr(vec![v_value_3.clone()])])])?;
        let _ = put(&v_app.clone(), &s("ao_screen_host_src_index_validate_value"), member(&v_r_4.clone(), &s("validate"))?).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("ao_screen_host_src_index_validate_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_src_index_Screen_lambda_3_lambda_4 (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:71#ao_screen_host_src_index_Screen_lambda_3_lambda_4
pub fn p_ao_screen_host_src_index_Screen_lambda_3_lambda_4(bound: &[V], args: &[V]) -> R {
    let mut v_prev = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_actions = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_fn_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    v_fn_1 = p_storeUpdater_storeUpdater_value(&[], &[])?;
    v_called_2 = call_text(&v_fn_1.clone(), &[v_actions.clone()], "fn_1")?;
    v_called_3 = call_text(&v_called_2.clone(), &[v_prev.clone()], "called_2")?;
    return Ok(v_called_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// CustomTable (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:43#CustomTable
pub fn p_ao_screen_host_src_index_CustomTable(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_cells: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_check_1 = destructure(&v_arg_0.clone(), &s("binding"), &V::Null)?;
    v_part_2 = member(&v_arg_0.clone(), &s("binding"))?;
    v_binding = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[v_arg_0.clone(), arr(vec![s("binding")])], "")?;
    v_props = v_port_3.clone();
    v_port_4 = adapters::port("react.useMemo", &[proc_value(p_ao_screen_host_src_index_CustomTable_lambda_23, vec![v_binding.clone()], ""), arr(vec![v_binding.clone()])], "React.useMemo")?;
    v_cells = v_port_4.clone();
    v_port_5 = adapters::port("framework.element", &[declared_value(proc_value(p_Table_Table, vec![], "Table"), p_Table_Table as ProcFn), merge_maps(&arr(vec![v_props.clone(), obj(vec![("binding", v_cells.clone())])]))?], "")?;
    return Ok(v_port_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// dicEN (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:57#dicEN (made once)
pub fn p_ao_screen_host_src_index_dicEN_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_value_4: V = V::Undef;
    let mut v_value_5: V = V::Undef;
    let mut v_value_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("ao_screen_host_src_index_dicEN_value"))?) {
        return Ok(property(&v_app.clone(), &s("ao_screen_host_src_index_dicEN_value"))?);
    } else {
        v_value_1 = p_en_errors_errors_value(&[], &[])?;
        v_value_2 = p_en_labels_labels_value(&[], &[])?;
        v_value_3 = p_en_richText_richText_value(&[], &[])?;
        v_value_4 = p_en_dnd_dnd_value(&[], &[])?;
        v_value_5 = p_en_formats_formats_value(&[], &[])?;
        v_value_6 = p_en_pagination_pagination_value(&[], &[])?;
        v_r_7 = p_createMap_createMap(&[], &[obj(vec![("error", v_value_1.clone()), ("labels", merge_maps(&arr(vec![v_value_2.clone(), v_value_3.clone(), v_value_4.clone()]))?), ("formats", merge_maps(&arr(vec![v_value_5.clone()]))?), ("pagination", merge_maps(&arr(vec![v_value_6.clone()]))?), ("icons", obj(vec![("AccountBox", proc_value(p_ao_screen_host_src_index_dicEN_value_lambda_25, vec![], "AccountBox"))])), ("widget", obj(vec![("stepper", obj(vec![("step-1", obj(vec![("email", obj(vec![("title", s("Email"))])), ("date", obj(vec![("title", s("Date"))]))]))]))])), ("titles", obj(vec![("simple-number", s("Simple Number"))]))])])?;
        let _ = put(&v_app.clone(), &s("ao_screen_host_src_index_dicEN_value"), v_r_7.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("ao_screen_host_src_index_dicEN_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_src_index_CustomTable_lambda_23 (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:44#ao_screen_host_src_index_CustomTable_lambda_23
pub fn p_ao_screen_host_src_index_CustomTable_lambda_23(bound: &[V], args: &[V]) -> R {
    let mut v_binding = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_field_1: V = V::Undef;
    v_field_1 = merge_maps(&arr(vec![(if truthy(&{ let t = V::Bool(strict_eq(&v_binding.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding.clone()) } }) { V::Undef } else { member(&v_binding.clone(), &s("widgets"))? }), obj(vec![("string", declared_value(proc_value(p_TextFieldCell_StringRendererCell, vec![], "StringRendererCell"), p_TextFieldCell_StringRendererCell as ProcFn)), ("number", declared_value(proc_value(p_TextFieldCell_NumberRendererCell, vec![], "NumberRendererCell"), p_TextFieldCell_NumberRendererCell as ProcFn)), ("integer", declared_value(proc_value(p_TextFieldCell_NumberRendererCell, vec![], "NumberRendererCell"), p_TextFieldCell_NumberRendererCell as ProcFn)), ("Text", declared_value(proc_value(p_TextFieldCell_TextRendererCell, vec![], "TextRendererCell"), p_TextFieldCell_TextRendererCell as ProcFn))])]))?;
    return Ok(merge_maps(&arr(vec![v_binding.clone(), obj(vec![("widgets", v_field_1.clone())])]))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_src_index_dicEN_value_lambda_25 (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:62#ao_screen_host_src_index_dicEN_value_lambda_25
pub fn p_ao_screen_host_src_index_dicEN_value_lambda_25(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("@mui/icons-material/AccountBox.value.AccountBox", &[], "")?;
    v_port_2 = adapters::port("framework.element", &[v_port_1.clone(), V::Null], "")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "ao_screen_host_src_index_Screen" => Some((p_ao_screen_host_src_index_Screen as ProcFn, &["arg_0"])),
        "ao_screen_host_src_index_Screen_lambda_1" => Some((p_ao_screen_host_src_index_Screen_lambda_1 as ProcFn, &["screen"])),
        "ao_screen_host_src_index_Screen_lambda_2" => Some((p_ao_screen_host_src_index_Screen_lambda_2 as ProcFn, &["screen"])),
        "ao_screen_host_src_index_Screen_lambda_3" => Some((p_ao_screen_host_src_index_Screen_lambda_3 as ProcFn, &["actions", "setStore"])),
        "ao_screen_host_src_index_binding_value" => Some((p_ao_screen_host_src_index_binding_value as ProcFn, &[])),
        "ao_screen_host_src_index_t_value" => Some((p_ao_screen_host_src_index_t_value as ProcFn, &[])),
        "ao_screen_host_src_index_validate_value" => Some((p_ao_screen_host_src_index_validate_value as ProcFn, &[])),
        "ao_screen_host_src_index_Screen_lambda_3_lambda_4" => Some((p_ao_screen_host_src_index_Screen_lambda_3_lambda_4 as ProcFn, &["prev", "actions"])),
        "ao_screen_host_src_index_CustomTable" => Some((p_ao_screen_host_src_index_CustomTable as ProcFn, &["arg_0"])),
        "ao_screen_host_src_index_dicEN_value" => Some((p_ao_screen_host_src_index_dicEN_value as ProcFn, &[])),
        "ao_screen_host_src_index_CustomTable_lambda_23" => Some((p_ao_screen_host_src_index_CustomTable_lambda_23 as ProcFn, &["binding"])),
        "ao_screen_host_src_index_dicEN_value_lambda_25" => Some((p_ao_screen_host_src_index_dicEN_value_lambda_25 as ProcFn, &[])),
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
