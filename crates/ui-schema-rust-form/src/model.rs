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
pub use ui_schema_rust_ds_bootstrap::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_ds_material::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_engine::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_json_pointer::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_json_schema::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_kit_dnd::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_material_dnd::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_material_pickers::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_pro::model::*;

/// Screen (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:109#Screen
pub fn p_ao_screen_host_src_index_Screen(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_screen: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_onStore: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_onValidity: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_done_7: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_store: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_setStore: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_called_15: V = V::Undef;
    let mut v_v: V = V::Undef;
    let mut v_called_17: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_called_16: V = V::Undef;
    let mut v_called_19: V = V::Undef;
    let mut v_called_21: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_called_20: V = V::Undef;
    let mut v_value_23: V = V::Undef;
    let mut v_value_24: V = V::Undef;
    let mut v_value_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_value_30: V = V::Undef;
    let mut v_value_31: V = V::Undef;
    let mut v_value_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_t_38: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_form: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_t_44: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("screen"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("screen"))?;
    v_screen = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("onStore"))?;
    v_onStore = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("onValidity"))?;
    v_onValidity = v_part_4.clone();
    v_port_5 = or_not_iterable(adapters::port("react.useState", &[proc_value(p_ao_screen_host_src_index_Screen_lambda_1, vec![v_screen.clone()], "")], "React.useState"))?;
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
    v_store = v_part_8.clone();
    v_part_10 = V::Undef;
    if truthy(&not(&v_done_7)) {
        v_port_11 = adapters::port("js.next", &[v_port_6.clone()], "")?;
        if truthy(&member(&v_port_11, &crate::lit!("done"))?) {
            v_done_7 = V::Bool(true);
        } else {
            v_part_10 = member(&v_port_11, &crate::lit!("value"))?;
        }
    }
    v_setStore = v_part_10.clone();
    if truthy(&not(&v_done_7)) {
        v_port_12 = adapters::port("js.iteratorClose", &[v_port_6.clone()], "")?;
    }
    v_port_13 = adapters::port("react.useMemo", &[proc_value(p_ao_screen_host_src_index_Screen_lambda_2, vec![v_screen.clone()], ""), arr(vec![v_screen.clone()])], "React.useMemo")?;
    v_schema = v_port_13.clone();
    v_port_14 = adapters::port("react.useCallback", &[proc_value(p_ao_screen_host_src_index_Screen_lambda_3, vec![v_setStore.clone()], ""), arr(vec![])], "React.useCallback")?;
    v_onChange = v_port_14.clone();
    if truthy(&V::Bool(truthy(&v_onStore))) {
        v_called_15 = method_call(&v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?;
        v_v = v_called_15.clone();
        if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_v))) { member(&v_v, &crate::lit!("toJS"))? } else { v_v.clone() })))) {
            v_called_17 = method_call(&v_v, &crate::lit!("toJS"), &[], false, false, "v.toJS")?;
            v_t_18 = v_called_17.clone();
        } else {
            v_t_18 = (if truthy(&{ let t = V::Bool(strict_eq(&v_v, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_v) } }) { V::Null } else { v_v.clone() });
        }
        v_called_16 = call_text(&v_onStore, &[v_t_18.clone()], "onStore")?;
    }
    if truthy(&V::Bool(truthy(&v_onValidity))) {
        v_called_19 = method_call(&v_store, &crate::lit!("getValidity"), &[], false, false, "store.getValidity")?;
        v_v = v_called_19.clone();
        if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_v))) { member(&v_v, &crate::lit!("toJS"))? } else { v_v.clone() })))) {
            v_called_21 = method_call(&v_v, &crate::lit!("toJS"), &[], false, false, "v.toJS")?;
            v_t_22 = v_called_21.clone();
        } else {
            v_t_22 = (if truthy(&{ let t = V::Bool(strict_eq(&v_v, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_v) } }) { V::Null } else { v_v.clone() });
        }
        v_called_20 = call_text(&v_onValidity, &[v_t_22.clone()], "onValidity")?;
    }
    if truthy(&V::Bool(strict_eq(&member(&v_screen, &crate::lit!("look"))?, &crate::lit!("bootstrap")))) {
        v_value_23 = p_ao_screen_host_src_index_bootstrapBinding_value(&[], &[])?;
        v_value_24 = p_ao_screen_host_src_index_t_value(&[], &[])?;
        v_value_25 = p_ao_screen_host_src_index_validate_value(&[], &[])?;
        v_port_26 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), obj(vec![("isRoot", V::Bool(true)), ("schema", v_schema.clone())])], "")?;
        v_port_27 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_bootstrap_src_GridContainer_GridContainer_GridContainer, vec![], "GridContainer"), p_ds_bootstrap_src_GridContainer_GridContainer_GridContainer as ProcFn), V::Null, v_port_26.clone()], "")?;
        v_port_28 = adapters::port("framework.element", &[declared_value(proc_value(p_UIStoreProvider_UIStoreProvider, vec![], "UIStoreProvider"), p_UIStoreProvider_UIStoreProvider as ProcFn), obj(vec![("store", v_store.clone()), ("onChange", v_onChange.clone()), ("showValidity", not(&not(&V::Bool(truthy(&member(&v_screen, &crate::lit!("showValidity"))?)))))]), v_port_27.clone()], "")?;
        v_port_29 = adapters::port("framework.element", &[declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn), obj(vec![("binding", v_value_23.clone()), ("t", v_value_24.clone()), ("validate", v_value_25.clone())]), v_port_28.clone()], "")?;
        return Ok(v_port_29.clone());
    } else {
        v_value_30 = p_ao_screen_host_src_index_binding_value(&[], &[])?;
        v_value_31 = p_ao_screen_host_src_index_t_value(&[], &[])?;
        v_value_32 = p_ao_screen_host_src_index_validate_value(&[], &[])?;
        if truthy(&V::Bool(truthy(&member(&v_screen, &crate::lit!("dnd"))?))) {
            v_port_33 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), obj(vec![("isRoot", V::Bool(true)), ("schema", v_schema.clone())])], "")?;
            v_port_34 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_GridContainer_GridContainer_GridContainer, vec![], "GridContainer"), p_ds_material_src_GridContainer_GridContainer_GridContainer as ProcFn), V::Null, v_port_33.clone()], "")?;
            v_port_35 = adapters::port("framework.element", &[declared_value(proc_value(p_ao_screen_host_src_index_DndScreen, vec![], "DndScreen"), p_ao_screen_host_src_index_DndScreen as ProcFn), obj(vec![("onChange", v_onChange.clone())]), v_port_34.clone()], "")?;
            v_t_38 = v_port_35.clone();
        } else {
            v_port_36 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), obj(vec![("isRoot", V::Bool(true)), ("schema", v_schema.clone())])], "")?;
            v_port_37 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_GridContainer_GridContainer_GridContainer, vec![], "GridContainer"), p_ds_material_src_GridContainer_GridContainer_GridContainer as ProcFn), V::Null, v_port_36.clone()], "")?;
            v_t_38 = v_port_37.clone();
        }
        v_port_39 = adapters::port("framework.element", &[declared_value(proc_value(p_UIStoreProvider_UIStoreProvider, vec![], "UIStoreProvider"), p_UIStoreProvider_UIStoreProvider as ProcFn), obj(vec![("store", v_store.clone()), ("onChange", v_onChange.clone()), ("showValidity", not(&not(&V::Bool(truthy(&member(&v_screen, &crate::lit!("showValidity"))?)))))]), v_t_38.clone()], "")?;
        v_port_40 = adapters::port("framework.element", &[declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn), obj(vec![("binding", v_value_30.clone()), ("t", v_value_31.clone()), ("validate", v_value_32.clone())]), v_port_39.clone()], "")?;
        v_form = v_port_40.clone();
        if truthy(&V::Bool(truthy(&member(&v_screen, &crate::lit!("pickers"))?))) {
            v_port_41 = adapters::port("@mui/x-date-pickers/LocalizationProvider.value.LocalizationProvider", &[], "")?;
            v_port_42 = adapters::port("@mui/x-date-pickers/AdapterLuxon.value.AdapterLuxon", &[], "")?;
            v_port_43 = adapters::port("framework.element", &[v_port_41.clone(), obj(vec![("dateAdapter", v_port_42.clone())]), v_form.clone()], "")?;
            v_t_44 = v_port_43.clone();
        } else {
            v_t_44 = v_form.clone();
        }
        return Ok(v_t_44.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_dictionary (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:150#__package_dictionary (made once)
pub fn p_ao_screen_host_src_index___package_dictionary_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_value_4: V = V::Undef;
    let mut v_value_5: V = V::Undef;
    let mut v_value_6: V = V::Undef;
    let mut v_value_7: V = V::Undef;
    let mut v_value_8: V = V::Undef;
    let mut v_value_9: V = V::Undef;
    let mut v_value_10: V = V::Undef;
    let mut v_value_11: V = V::Undef;
    let mut v_value_12: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index___package_dictionary_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_dictionary_value"))?);
    } else {
        v_value_1 = p_de_dnd_dnd_value(&[], &[])?;
        v_value_2 = p_de_errors_errors_value(&[], &[])?;
        v_value_3 = p_de_formats_formats_value(&[], &[])?;
        v_value_4 = p_de_labels_labels_value(&[], &[])?;
        v_value_5 = p_de_pagination_pagination_value(&[], &[])?;
        v_value_6 = p_de_richText_richText_value(&[], &[])?;
        v_value_7 = p_en_dnd_dnd_value(&[], &[])?;
        v_value_8 = p_en_errors_errors_value(&[], &[])?;
        v_value_9 = p_en_formats_formats_value(&[], &[])?;
        v_value_10 = p_en_labels_labels_value(&[], &[])?;
        v_value_11 = p_en_pagination_pagination_value(&[], &[])?;
        v_value_12 = p_en_richText_richText_value(&[], &[])?;
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index___package_dictionary_value"), arr(vec![declared_value(proc_value(p_typeToString_typeToString, vec![], "typeToString"), p_typeToString_typeToString as ProcFn), v_value_1.clone(), v_value_2.clone(), v_value_3.clone(), v_value_4.clone(), v_value_5.clone(), v_value_6.clone(), v_value_7.clone(), v_value_8.clone(), v_value_9.clone(), v_value_10.clone(), v_value_11.clone(), v_value_12.clone()])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_dictionary_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_engine (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:206#__package_engine (made once)
pub fn p_ao_screen_host_src_index___package_engine_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_value_4: V = V::Undef;
    let mut v_value_5: V = V::Undef;
    let mut v_value_6: V = V::Undef;
    let mut v_value_7: V = V::Undef;
    let mut v_value_8: V = V::Undef;
    let mut v_value_9: V = V::Undef;
    let mut v_value_10: V = V::Undef;
    let mut v_value_11: V = V::Undef;
    let mut v_value_12: V = V::Undef;
    let mut v_value_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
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
    let mut v_port_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_item_35: V = V::Undef;
    let mut v_item_36: V = V::Undef;
    let mut v_item_37: V = V::Undef;
    let mut v_item_38: V = V::Undef;
    let mut v_item_39: V = V::Undef;
    let mut v_item_40: V = V::Undef;
    let mut v_item_41: V = V::Undef;
    let mut v_item_42: V = V::Undef;
    let mut v_item_43: V = V::Undef;
    let mut v_item_44: V = V::Undef;
    let mut v_item_45: V = V::Undef;
    let mut v_item_46: V = V::Undef;
    let mut v_item_47: V = V::Undef;
    let mut v_item_48: V = V::Undef;
    let mut v_item_49: V = V::Undef;
    let mut v_item_50: V = V::Undef;
    let mut v_item_51: V = V::Undef;
    let mut v_item_52: V = V::Undef;
    let mut v_item_53: V = V::Undef;
    let mut v_item_54: V = V::Undef;
    let mut v_item_55: V = V::Undef;
    let mut v_item_56: V = V::Undef;
    let mut v_item_57: V = V::Undef;
    let mut v_item_58: V = V::Undef;
    let mut v_item_59: V = V::Undef;
    let mut v_item_60: V = V::Undef;
    let mut v_item_61: V = V::Undef;
    let mut v_item_62: V = V::Undef;
    let mut v_item_63: V = V::Undef;
    let mut v_item_64: V = V::Undef;
    let mut v_item_65: V = V::Undef;
    let mut v_item_66: V = V::Undef;
    let mut v_item_67: V = V::Undef;
    let mut v_item_68: V = V::Undef;
    let mut v_item_69: V = V::Undef;
    let mut v_item_70: V = V::Undef;
    let mut v_item_71: V = V::Undef;
    let mut v_item_72: V = V::Undef;
    let mut v_item_73: V = V::Undef;
    let mut v_item_74: V = V::Undef;
    let mut v_item_75: V = V::Undef;
    let mut v_item_76: V = V::Undef;
    let mut v_item_77: V = V::Undef;
    let mut v_item_78: V = V::Undef;
    let mut v_item_79: V = V::Undef;
    let mut v_item_80: V = V::Undef;
    let mut v_item_81: V = V::Undef;
    let mut v_item_82: V = V::Undef;
    let mut v_item_83: V = V::Undef;
    let mut v_item_84: V = V::Undef;
    let mut v_item_85: V = V::Undef;
    let mut v_item_86: V = V::Undef;
    let mut v_item_87: V = V::Undef;
    let mut v_item_88: V = V::Undef;
    let mut v_item_89: V = V::Undef;
    let mut v_item_90: V = V::Undef;
    let mut v_item_91: V = V::Undef;
    let mut v_item_92: V = V::Undef;
    let mut v_item_93: V = V::Undef;
    let mut v_item_94: V = V::Undef;
    let mut v_item_95: V = V::Undef;
    let mut v_item_96: V = V::Undef;
    let mut v_item_97: V = V::Undef;
    let mut v_item_98: V = V::Undef;
    let mut v_item_99: V = V::Undef;
    let mut v_item_100: V = V::Undef;
    let mut v_item_101: V = V::Undef;
    let mut v_item_102: V = V::Undef;
    let mut v_item_103: V = V::Undef;
    let mut v_item_104: V = V::Undef;
    let mut v_item_105: V = V::Undef;
    let mut v_item_106: V = V::Undef;
    let mut v_item_107: V = V::Undef;
    let mut v_item_108: V = V::Undef;
    let mut v_item_109: V = V::Undef;
    let mut v_item_110: V = V::Undef;
    let mut v_item_111: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index___package_engine_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_engine_value"))?);
    } else {
        v_value_1 = p_ExtractStorePlugin_ExtractStorePlugin_value(&[], &[])?;
        v_value_2 = p_SchemaResourceProvider_SchemaResourceProvider_value(&[], &[])?;
        v_value_3 = p_storeUpdater_storeUpdater_value(&[], &[])?;
        v_value_4 = p_UIApi_UIApiContext_value(&[], &[])?;
        v_value_5 = p_UIApi_schemaLocalCachePath_value(&[], &[])?;
        v_value_6 = p_getValues_doExtractValues_value(&[], &[])?;
        v_value_7 = p_getValidity_doExtractValidity_value(&[], &[])?;
        v_value_8 = p_UIStore_UIStore_value(&[], &[])?;
        v_value_9 = p_NextPlugin_NextPluginMemo_value(&[], &[])?;
        v_value_10 = p_ObjectRenderer_ObjectRenderer_value(&[], &[])?;
        v_value_11 = p_SchemaLayer_SchemaLayer_value(&[], &[])?;
        v_value_12 = p_SchemaRootProvider_SchemaRootProvider_value(&[], &[])?;
        v_value_13 = p_VirtualWidgetRenderer_defaultVirtualWidgets_value(&[], &[])?;
        v_port_14 = adapters::port("js.globalNamed", &[crate::lit!("__engine_94")], "")?;
        v_port_15 = adapters::port("js.globalNamed", &[crate::lit!("__engine_95")], "")?;
        v_port_16 = adapters::port("js.globalNamed", &[crate::lit!("__engine_96")], "")?;
        v_port_17 = adapters::port("js.globalNamed", &[crate::lit!("__engine_97")], "")?;
        v_port_18 = adapters::port("js.globalNamed", &[crate::lit!("__engine_98")], "")?;
        v_port_19 = adapters::port("js.globalNamed", &[crate::lit!("__engine_99")], "")?;
        v_port_20 = adapters::port("js.globalNamed", &[crate::lit!("__engine_100")], "")?;
        v_port_21 = adapters::port("js.globalNamed", &[crate::lit!("__engine_101")], "")?;
        v_port_22 = adapters::port("js.globalNamed", &[crate::lit!("__engine_102")], "")?;
        v_port_23 = adapters::port("js.globalNamed", &[crate::lit!("__engine_103")], "")?;
        v_port_24 = adapters::port("js.globalNamed", &[crate::lit!("__engine_104")], "")?;
        v_port_25 = adapters::port("js.globalNamed", &[crate::lit!("__engine_105")], "")?;
        v_port_26 = adapters::port("js.globalNamed", &[crate::lit!("__engine_106")], "")?;
        v_port_27 = adapters::port("js.globalNamed", &[crate::lit!("__engine_107")], "")?;
        v_port_28 = adapters::port("js.globalNamed", &[crate::lit!("__engine_108")], "")?;
        v_port_29 = adapters::port("js.globalNamed", &[crate::lit!("__engine_109")], "")?;
        v_port_30 = adapters::port("js.globalNamed", &[crate::lit!("__engine_110")], "")?;
        v_port_31 = adapters::port("js.globalNamed", &[crate::lit!("__engine_111")], "")?;
        v_port_32 = adapters::port("js.globalNamed", &[crate::lit!("__engine_112")], "")?;
        v_port_33 = adapters::port("js.globalNamed", &[crate::lit!("__engine_113")], "")?;
        v_port_34 = adapters::port("js.globalNamed", &[crate::lit!("__engine_114")], "")?;
        v_item_35 = declared_value(proc_value(p_applyWidgetEngine_applyWidgetEngine, vec![], "applyWidgetEngine"), p_applyWidgetEngine_applyWidgetEngine as ProcFn);
        v_item_36 = declared_value(proc_value(p_applyWidgetEngine_injectWidgetEngine, vec![], "injectWidgetEngine"), p_applyWidgetEngine_injectWidgetEngine as ProcFn);
        v_item_37 = declared_value(proc_value(p_NoWidget_NoWidget, vec![], "NoWidget"), p_NoWidget_NoWidget as ProcFn);
        v_item_38 = declared_value(proc_value(p_SchemaResourceProvider_SchemaResourceProviderBase, vec![], "SchemaResourceProviderBase"), p_SchemaResourceProvider_SchemaResourceProviderBase as ProcFn);
        v_item_39 = declared_value(proc_value(p_SchemaResourceProvider_useSchemaResource, vec![], "useSchemaResource"), p_SchemaResourceProvider_useSchemaResource as ProcFn);
        v_item_40 = declared_value(proc_value(p_buildScopeTree_buildScopeTree, vec![], "buildScopeTree"), p_buildScopeTree_buildScopeTree as ProcFn);
        v_item_41 = declared_value(proc_value(p_buildTree_buildTree, vec![], "buildTree"), p_buildTree_buildTree as ProcFn);
        v_item_42 = declared_value(proc_value(p_storeBuildScopeTree_storeBuildScopeTree, vec![], "storeBuildScopeTree"), p_storeBuildScopeTree_storeBuildScopeTree as ProcFn);
        v_item_43 = declared_value(proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals, vec![], "scopeUpdaterInternals"), p_scopeUpdaterInternals_scopeUpdaterInternals as ProcFn);
        v_item_44 = declared_value(proc_value(p_scopeUpdaterInternals_scopeUpdaterInternals2, vec![], "scopeUpdaterInternals2"), p_scopeUpdaterInternals_scopeUpdaterInternals2 as ProcFn);
        v_item_45 = declared_value(proc_value(p_scopeUpdaterValidity_scopeUpdaterValidity, vec![], "scopeUpdaterValidity"), p_scopeUpdaterValidity_scopeUpdaterValidity as ProcFn);
        v_item_46 = declared_value(proc_value(p_scopeUpdaterValues_scopeUpdaterValues, vec![], "scopeUpdaterValues"), p_scopeUpdaterValues_scopeUpdaterValues as ProcFn);
        v_item_47 = declared_value(proc_value(p_updateStoreScope_updateStoreScope, vec![], "updateStoreScope"), p_updateStoreScope_updateStoreScope as ProcFn);
        v_item_48 = declared_value(proc_value(p_storeUpdater_createActionsReducer, vec![], "createActionsReducer"), p_storeUpdater_createActionsReducer as ProcFn);
        v_item_49 = declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn);
        v_item_50 = declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn);
        v_item_51 = declared_value(proc_value(p_UIApi_useProgress, vec![], "useProgress"), p_UIApi_useProgress as ProcFn);
        v_item_52 = declared_value(proc_value(p_UIApi_useUIApi, vec![], "useUIApi"), p_UIApi_useUIApi as ProcFn);
        v_item_53 = declared_value(proc_value(p_UIApi_isLoaded, vec![], "isLoaded"), p_UIApi_isLoaded as ProcFn);
        v_item_54 = declared_value(proc_value(p_UIApi_UIApiProvider, vec![], "UIApiProvider"), p_UIApi_UIApiProvider as ProcFn);
        v_item_55 = declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn);
        v_item_56 = declared_value(proc_value(p_UIMeta_useUIMeta, vec![], "useUIMeta"), p_UIMeta_useUIMeta as ProcFn);
        v_item_57 = declared_value(proc_value(p_extractValidity_extractValidity, vec![], "extractValidity"), p_extractValidity_extractValidity as ProcFn);
        v_item_58 = declared_value(proc_value(p_extractValue_extractValue, vec![], "extractValue"), p_extractValue_extractValue as ProcFn);
        v_item_59 = declared_value(proc_value(p_getValues_getValues, vec![], "getValues"), p_getValues_getValues as ProcFn);
        v_item_60 = declared_value(proc_value(p_getValidity_getValidity, vec![], "getValidity"), p_getValidity_getValidity as ProcFn);
        v_item_61 = declared_value(proc_value(p_UIStore_createStore, vec![], "createStore"), p_UIStore_createStore as ProcFn);
        v_item_62 = declared_value(proc_value(p_UIStore_createEmptyStore, vec![], "createEmptyStore"), p_UIStore_createEmptyStore as ProcFn);
        v_item_63 = declared_value(proc_value(p_UIStore_prependKey, vec![], "prependKey"), p_UIStore_prependKey as ProcFn);
        v_item_64 = declared_value(proc_value(p_UIStore_shouldDeleteOnEmpty, vec![], "shouldDeleteOnEmpty"), p_UIStore_shouldDeleteOnEmpty as ProcFn);
        v_item_65 = declared_value(proc_value(p_UIStore_addNestKey, vec![], "addNestKey"), p_UIStore_addNestKey as ProcFn);
        v_item_66 = declared_value(proc_value(p_UIStoreProvider_UIConfigProvider, vec![], "UIConfigProvider"), p_UIStoreProvider_UIConfigProvider as ProcFn);
        v_item_67 = declared_value(proc_value(p_UIStoreProvider_UIStoreProvider, vec![], "UIStoreProvider"), p_UIStoreProvider_UIStoreProvider as ProcFn);
        v_item_68 = declared_value(proc_value(p_UIStoreProvider_useUIStore, vec![], "useUIStore"), p_UIStoreProvider_useUIStore as ProcFn);
        v_item_69 = declared_value(proc_value(p_UIStoreProvider_useUIConfig, vec![], "useUIConfig"), p_UIStoreProvider_useUIConfig as ProcFn);
        v_item_70 = declared_value(proc_value(p_UIStoreActions_isAffectingValue, vec![], "isAffectingValue"), p_UIStoreActions_isAffectingValue as ProcFn);
        v_item_71 = declared_value(proc_value(p_UIStoreActionsProvider_UIStoreActionsProvider, vec![], "UIStoreActionsProvider"), p_UIStoreActionsProvider_UIStoreActionsProvider as ProcFn);
        v_item_72 = declared_value(proc_value(p_UIStoreActionsProvider_useUIStoreActions, vec![], "useUIStoreActions"), p_UIStoreActionsProvider_useUIStoreActions as ProcFn);
        v_item_73 = declared_value(proc_value(p_memo_memo, vec![], "memo"), p_memo_memo as ProcFn);
        v_item_74 = declared_value(proc_value(p_getDisplayName_getDisplayName, vec![], "getDisplayName"), p_getDisplayName_getDisplayName as ProcFn);
        v_item_75 = declared_value(proc_value(p_useDebounceValue_useDebounceValue, vec![], "useDebounceValue"), p_useDebounceValue_useDebounceValue as ProcFn);
        v_item_76 = declared_value(proc_value(p_useImmutable_useImmutable, vec![], "useImmutable"), p_useImmutable_useImmutable as ProcFn);
        v_item_77 = declared_value(proc_value(p_useMemoObject_useMemoObject, vec![], "useMemoObject"), p_useMemoObject_useMemoObject as ProcFn);
        v_item_78 = declared_value(proc_value(p_useMemoWithObject_useMemoWithObject, vec![], "useMemoWithObject"), p_useMemoWithObject_useMemoWithObject as ProcFn);
        v_item_79 = declared_value(proc_value(p_ValidityReporter_ValidityReporter, vec![], "ValidityReporter"), p_ValidityReporter_ValidityReporter as ProcFn);
        v_item_80 = declared_value(proc_value(p_NextPlugin_useNext, vec![], "useNext"), p_NextPlugin_useNext as ProcFn);
        v_item_81 = declared_value(proc_value(p_NextPlugin_makeNext, vec![], "makeNext"), p_NextPlugin_makeNext as ProcFn);
        v_item_82 = declared_value(proc_value(p_NextPlugin_NextPlugin, vec![], "NextPlugin"), p_NextPlugin_NextPlugin as ProcFn);
        v_item_83 = declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn);
        v_item_84 = class_value_of(&crate::lit!("WidgetEngineErrorBoundary_WidgetEngineErrorBoundary"));
        v_item_85 = declared_value(proc_value(p_WidgetRenderer_WidgetRenderer, vec![], "WidgetRenderer"), p_WidgetRenderer_WidgetRenderer as ProcFn);
        v_item_86 = declared_value(proc_value(p_CombiningHandler_CombiningHandler, vec![], "CombiningHandler"), p_CombiningHandler_CombiningHandler as ProcFn);
        v_item_87 = declared_value(proc_value(p_useSchemaCombine_handleSchemaCombine, vec![], "handleSchemaCombine"), p_useSchemaCombine_handleSchemaCombine as ProcFn);
        v_item_88 = declared_value(proc_value(p_useSchemaCombine_useSchemaCombine, vec![], "useSchemaCombine"), p_useSchemaCombine_useSchemaCombine as ProcFn);
        v_item_89 = declared_value(proc_value(p_ConditionalHandler_ConditionalHandler, vec![], "ConditionalHandler"), p_ConditionalHandler_ConditionalHandler as ProcFn);
        v_item_90 = declared_value(proc_value(p_handleIfElseThen_handleIfElseThen, vec![], "handleIfElseThen"), p_handleIfElseThen_handleIfElseThen as ProcFn);
        v_item_91 = declared_value(proc_value(p_DefaultHandler_DefaultHandler, vec![], "DefaultHandler"), p_DefaultHandler_DefaultHandler as ProcFn);
        v_item_92 = declared_value(proc_value(p_DependentHandler_DependentHandler, vec![], "DependentHandler"), p_DependentHandler_DependentHandler as ProcFn);
        v_item_93 = declared_value(proc_value(p_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin, vec![], "InjectSplitSchemaPlugin"), p_InjectSplitSchemaPlugin_InjectSplitSchemaPlugin as ProcFn);
        v_item_94 = declared_value(proc_value(p_ObjectRenderer_ObjectRendererBase, vec![], "ObjectRendererBase"), p_ObjectRenderer_ObjectRendererBase as ProcFn);
        v_item_95 = declared_value(proc_value(p_parseRefs_parseRefs, vec![], "parseRefs"), p_parseRefs_parseRefs as ProcFn);
        v_item_96 = declared_value(proc_value(p_ReferencingHandler_ReferencingHandler, vec![], "ReferencingHandler"), p_ReferencingHandler_ReferencingHandler as ProcFn);
        v_item_97 = class_value_of(&crate::lit!("resolveRef_SchemaRefPending"));
        v_item_98 = declared_value(proc_value(p_resolveRef_resolveRef, vec![], "resolveRef"), p_resolveRef_resolveRef as ProcFn);
        v_item_99 = declared_value(proc_value(p_schemaRefUtils_isRelUrl, vec![], "isRelUrl"), p_schemaRefUtils_isRelUrl as ProcFn);
        v_item_100 = declared_value(proc_value(p_schemaRefUtils_getFragmentFromUrl, vec![], "getFragmentFromUrl"), p_schemaRefUtils_getFragmentFromUrl as ProcFn);
        v_item_101 = declared_value(proc_value(p_schemaRefUtils_getCleanRefUrl, vec![], "getCleanRefUrl"), p_schemaRefUtils_getCleanRefUrl as ProcFn);
        v_item_102 = declared_value(proc_value(p_schemaRefUtils_makeUrlFromRef, vec![], "makeUrlFromRef"), p_schemaRefUtils_makeUrlFromRef as ProcFn);
        v_item_103 = declared_value(proc_value(p_useSchemaNetworkRef_useSchemaNetworkRef, vec![], "useSchemaNetworkRef"), p_useSchemaNetworkRef_useSchemaNetworkRef as ProcFn);
        v_item_104 = declared_value(proc_value(p_useSchemaRef_useSchemaRef, vec![], "useSchemaRef"), p_useSchemaRef_useSchemaRef as ProcFn);
        v_item_105 = declared_value(proc_value(p_SchemaRootProvider_isRootSchema, vec![], "isRootSchema"), p_SchemaRootProvider_isRootSchema as ProcFn);
        v_item_106 = declared_value(proc_value(p_SchemaRootProvider_SchemaRootProviderBase, vec![], "SchemaRootProviderBase"), p_SchemaRootProvider_SchemaRootProviderBase as ProcFn);
        v_item_107 = declared_value(proc_value(p_SchemaRootProvider_useSchemaRoot, vec![], "useSchemaRoot"), p_SchemaRootProvider_useSchemaRoot as ProcFn);
        v_item_108 = declared_value(proc_value(p_VirtualWidgetRenderer_VirtualArrayRenderer, vec![], "VirtualArrayRenderer"), p_VirtualWidgetRenderer_VirtualArrayRenderer as ProcFn);
        v_item_109 = declared_value(proc_value(p_VirtualWidgetRenderer_VirtualWidgetRenderer, vec![], "VirtualWidgetRenderer"), p_VirtualWidgetRenderer_VirtualWidgetRenderer as ProcFn);
        v_item_110 = declared_value(proc_value(p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder, vec![], "schemaPluginsAdapterBuilder"), p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder as ProcFn);
        v_item_111 = declared_value(proc_value(p_isInvalid_isInvalid, vec![], "isInvalid"), p_isInvalid_isInvalid as ProcFn);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index___package_engine_value"), arr(vec![v_item_35.clone(), v_item_36.clone(), v_value_1.clone(), v_item_37.clone(), v_item_38.clone(), v_value_2.clone(), v_item_39.clone(), v_item_40.clone(), v_item_41.clone(), v_item_42.clone(), v_item_43.clone(), v_item_44.clone(), v_item_45.clone(), v_item_46.clone(), v_item_47.clone(), v_item_48.clone(), v_value_3.clone(), v_item_49.clone(), v_item_50.clone(), V::Bool(false), crate::lit!("start"), V::Bool(true), crate::lit!("error"), v_item_51.clone(), v_value_4.clone(), v_item_52.clone(), v_value_5.clone(), v_item_53.clone(), v_item_54.clone(), v_item_55.clone(), v_item_56.clone(), v_item_57.clone(), v_item_58.clone(), v_item_59.clone(), v_value_6.clone(), v_item_60.clone(), v_value_7.clone(), v_value_8.clone(), v_item_61.clone(), v_item_62.clone(), v_item_63.clone(), v_item_64.clone(), v_item_65.clone(), v_item_66.clone(), v_item_67.clone(), v_item_68.clone(), v_item_69.clone(), v_item_70.clone(), v_item_71.clone(), v_item_72.clone(), v_item_73.clone(), v_item_74.clone(), v_item_75.clone(), v_item_76.clone(), v_item_77.clone(), v_item_78.clone(), v_item_79.clone(), v_item_80.clone(), v_item_81.clone(), v_item_82.clone(), v_value_9.clone(), v_item_83.clone(), v_item_84.clone(), v_item_85.clone(), v_item_86.clone(), v_item_87.clone(), v_item_88.clone(), v_item_89.clone(), v_item_90.clone(), v_item_91.clone(), v_item_92.clone(), v_item_93.clone(), v_item_94.clone(), v_value_10.clone(), v_item_95.clone(), v_item_96.clone(), v_item_97.clone(), v_item_98.clone(), v_item_99.clone(), v_item_100.clone(), v_item_101.clone(), v_item_102.clone(), v_item_103.clone(), v_item_104.clone(), v_value_11.clone(), v_item_105.clone(), v_item_106.clone(), v_value_12.clone(), v_item_107.clone(), v_item_108.clone(), v_value_13.clone(), v_item_109.clone(), v_item_110.clone(), v_item_111.clone(), v_port_14.clone(), v_port_15.clone(), v_port_16.clone(), v_port_17.clone(), v_port_18.clone(), v_port_19.clone(), v_port_20.clone(), v_port_21.clone(), v_port_22.clone(), v_port_23.clone(), v_port_24.clone(), v_port_25.clone(), v_port_26.clone(), v_port_27.clone(), v_port_28.clone(), v_port_29.clone(), v_port_30.clone(), v_port_31.clone(), v_port_32.clone(), v_port_33.clone(), v_port_34.clone()])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_engine_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_ds_material (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:259#__package_ds_material (made once)
pub fn p_ao_screen_host_src_index___package_ds_material_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_value_4: V = V::Undef;
    let mut v_value_5: V = V::Undef;
    let mut v_value_6: V = V::Undef;
    let mut v_value_7: V = V::Undef;
    let mut v_value_8: V = V::Undef;
    let mut v_value_9: V = V::Undef;
    let mut v_value_10: V = V::Undef;
    let mut v_value_11: V = V::Undef;
    let mut v_value_12: V = V::Undef;
    let mut v_value_13: V = V::Undef;
    let mut v_value_14: V = V::Undef;
    let mut v_value_15: V = V::Undef;
    let mut v_value_16: V = V::Undef;
    let mut v_value_17: V = V::Undef;
    let mut v_value_18: V = V::Undef;
    let mut v_value_19: V = V::Undef;
    let mut v_value_20: V = V::Undef;
    let mut v_value_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_port_44: V = V::Undef;
    let mut v_port_45: V = V::Undef;
    let mut v_port_46: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    let mut v_port_48: V = V::Undef;
    let mut v_port_49: V = V::Undef;
    let mut v_port_50: V = V::Undef;
    let mut v_port_51: V = V::Undef;
    let mut v_port_52: V = V::Undef;
    let mut v_port_53: V = V::Undef;
    let mut v_port_54: V = V::Undef;
    let mut v_port_55: V = V::Undef;
    let mut v_port_56: V = V::Undef;
    let mut v_port_57: V = V::Undef;
    let mut v_port_58: V = V::Undef;
    let mut v_port_59: V = V::Undef;
    let mut v_port_60: V = V::Undef;
    let mut v_port_61: V = V::Undef;
    let mut v_port_62: V = V::Undef;
    let mut v_port_63: V = V::Undef;
    let mut v_port_64: V = V::Undef;
    let mut v_port_65: V = V::Undef;
    let mut v_port_66: V = V::Undef;
    let mut v_port_67: V = V::Undef;
    let mut v_item_68: V = V::Undef;
    let mut v_item_69: V = V::Undef;
    let mut v_item_70: V = V::Undef;
    let mut v_item_71: V = V::Undef;
    let mut v_item_72: V = V::Undef;
    let mut v_item_73: V = V::Undef;
    let mut v_item_74: V = V::Undef;
    let mut v_item_75: V = V::Undef;
    let mut v_item_76: V = V::Undef;
    let mut v_item_77: V = V::Undef;
    let mut v_item_78: V = V::Undef;
    let mut v_item_79: V = V::Undef;
    let mut v_item_80: V = V::Undef;
    let mut v_item_81: V = V::Undef;
    let mut v_item_82: V = V::Undef;
    let mut v_item_83: V = V::Undef;
    let mut v_item_84: V = V::Undef;
    let mut v_item_85: V = V::Undef;
    let mut v_item_86: V = V::Undef;
    let mut v_item_87: V = V::Undef;
    let mut v_item_88: V = V::Undef;
    let mut v_item_89: V = V::Undef;
    let mut v_item_90: V = V::Undef;
    let mut v_item_91: V = V::Undef;
    let mut v_item_92: V = V::Undef;
    let mut v_item_93: V = V::Undef;
    let mut v_item_94: V = V::Undef;
    let mut v_item_95: V = V::Undef;
    let mut v_item_96: V = V::Undef;
    let mut v_item_97: V = V::Undef;
    let mut v_item_98: V = V::Undef;
    let mut v_item_99: V = V::Undef;
    let mut v_item_100: V = V::Undef;
    let mut v_item_101: V = V::Undef;
    let mut v_item_102: V = V::Undef;
    let mut v_item_103: V = V::Undef;
    let mut v_item_104: V = V::Undef;
    let mut v_item_105: V = V::Undef;
    let mut v_item_106: V = V::Undef;
    let mut v_item_107: V = V::Undef;
    let mut v_item_108: V = V::Undef;
    let mut v_item_109: V = V::Undef;
    let mut v_item_110: V = V::Undef;
    let mut v_item_111: V = V::Undef;
    let mut v_item_112: V = V::Undef;
    let mut v_item_113: V = V::Undef;
    let mut v_item_114: V = V::Undef;
    let mut v_item_115: V = V::Undef;
    let mut v_item_116: V = V::Undef;
    let mut v_item_117: V = V::Undef;
    let mut v_item_118: V = V::Undef;
    let mut v_item_119: V = V::Undef;
    let mut v_item_120: V = V::Undef;
    let mut v_item_121: V = V::Undef;
    let mut v_item_122: V = V::Undef;
    let mut v_item_123: V = V::Undef;
    let mut v_item_124: V = V::Undef;
    let mut v_item_125: V = V::Undef;
    let mut v_item_126: V = V::Undef;
    let mut v_item_127: V = V::Undef;
    let mut v_item_128: V = V::Undef;
    let mut v_item_129: V = V::Undef;
    let mut v_item_130: V = V::Undef;
    let mut v_item_131: V = V::Undef;
    let mut v_item_132: V = V::Undef;
    let mut v_item_133: V = V::Undef;
    let mut v_item_134: V = V::Undef;
    let mut v_items_135: V = V::Undef;
    let mut v_items_136: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index___package_ds_material_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_ds_material_value"))?);
    } else {
        v_value_1 = p_TableContext_TableContext_value(&[], &[])?;
        v_value_2 = p_TableFooter_TableFooterErrors_value(&[], &[])?;
        v_value_3 = p_TableFooter_TableFooter_value(&[], &[])?;
        v_value_4 = p_TableRenderer_TableRendererBaseMemo_value(&[], &[])?;
        v_value_5 = p_TableRenderer_TableRendererMemo_value(&[], &[])?;
        v_value_6 = p_TableRenderer_TableRenderer_value(&[], &[])?;
        v_value_7 = p_GenericListItem_GenericListItem_value(&[], &[])?;
        v_value_8 = p_ds_material_src_Binding_Components_Components_bindingComponents_value(&[], &[])?;
        v_value_9 = p_ds_material_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value(&[], &[])?;
        v_value_10 = p_ds_material_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value(&[], &[])?;
        v_value_11 = p_Accordions_AccordionStack_value(&[], &[])?;
        v_value_12 = p_Accordions_AccordionsRenderer_value(&[], &[])?;
        v_value_13 = p_FormGroup_FormGroup_value(&[], &[])?;
        v_value_14 = p_GenericList_GenericListContentMemo_value(&[], &[])?;
        v_value_15 = p_ds_material_src_Widgets_Select_SelectMulti_SelectMulti_value(&[], &[])?;
        v_value_16 = p_SelectChips_SelectChips_value(&[], &[])?;
        v_value_17 = p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItem_value(&[], &[])?;
        v_value_18 = p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListBase_value(&[], &[])?;
        v_value_19 = p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleList_value(&[], &[])?;
        v_value_20 = p_TableAdvanced_TableAdvanced_value(&[], &[])?;
        v_value_21 = p_WidgetChipsRead_WidgetChipsRead_value(&[], &[])?;
        v_port_22 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_88")], "")?;
        v_port_23 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_89")], "")?;
        v_port_24 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_90")], "")?;
        v_port_25 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_91")], "")?;
        v_port_26 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_92")], "")?;
        v_port_27 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_93")], "")?;
        v_port_28 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_94")], "")?;
        v_port_29 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_95")], "")?;
        v_port_30 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_96")], "")?;
        v_port_31 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_97")], "")?;
        v_port_32 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_98")], "")?;
        v_port_33 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_99")], "")?;
        v_port_34 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_100")], "")?;
        v_port_35 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_101")], "")?;
        v_port_36 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_102")], "")?;
        v_port_37 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_103")], "")?;
        v_port_38 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_104")], "")?;
        v_port_39 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_105")], "")?;
        v_port_40 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_106")], "")?;
        v_port_41 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_107")], "")?;
        v_port_42 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_108")], "")?;
        v_port_43 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_109")], "")?;
        v_port_44 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_110")], "")?;
        v_port_45 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_111")], "")?;
        v_port_46 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_112")], "")?;
        v_port_47 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_113")], "")?;
        v_port_48 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_114")], "")?;
        v_port_49 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_115")], "")?;
        v_port_50 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_116")], "")?;
        v_port_51 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_117")], "")?;
        v_port_52 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_118")], "")?;
        v_port_53 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_119")], "")?;
        v_port_54 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_120")], "")?;
        v_port_55 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_121")], "")?;
        v_port_56 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_122")], "")?;
        v_port_57 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_123")], "")?;
        v_port_58 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_124")], "")?;
        v_port_59 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_125")], "")?;
        v_port_60 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_126")], "")?;
        v_port_61 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_127")], "")?;
        v_port_62 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_128")], "")?;
        v_port_63 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_129")], "")?;
        v_port_64 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_130")], "")?;
        v_port_65 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_131")], "")?;
        v_port_66 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_132")], "")?;
        v_port_67 = adapters::port("js.globalNamed", &[crate::lit!("__ds_material_133")], "")?;
        v_item_68 = declared_value(proc_value(p_TableContext_withTable, vec![], "withTable"), p_TableContext_withTable as ProcFn);
        v_item_69 = declared_value(proc_value(p_TableContext_useTable, vec![], "useTable"), p_TableContext_useTable as ProcFn);
        v_item_70 = declared_value(proc_value(p_TableFooter_TableFooterErrorsBase, vec![], "TableFooterErrorsBase"), p_TableFooter_TableFooterErrorsBase as ProcFn);
        v_item_71 = declared_value(proc_value(p_TableFooter_TableFooterBase, vec![], "TableFooterBase"), p_TableFooter_TableFooterBase as ProcFn);
        v_item_72 = declared_value(proc_value(p_TableHeader_TableHeader, vec![], "TableHeader"), p_TableHeader_TableHeader as ProcFn);
        v_item_73 = declared_value(proc_value(p_TablePaginationActions_TablePaginationActions, vec![], "TablePaginationActions"), p_TablePaginationActions_TablePaginationActions as ProcFn);
        v_item_74 = declared_value(proc_value(p_TableRenderer_TableRendererBase, vec![], "TableRendererBase"), p_TableRenderer_TableRendererBase as ProcFn);
        v_item_75 = declared_value(proc_value(p_TableRenderer_TableRendererExtractor, vec![], "TableRendererExtractor"), p_TableRenderer_TableRendererExtractor as ProcFn);
        v_item_76 = declared_value(proc_value(p_TableRowActionDelete_TableRowActionDelete, vec![], "TableRowActionDelete"), p_TableRowActionDelete_TableRowActionDelete as ProcFn);
        v_item_77 = declared_value(proc_value(p_TableRowRenderer_TableRowRenderer, vec![], "TableRowRenderer"), p_TableRowRenderer_TableRowRenderer as ProcFn);
        v_item_78 = declared_value(proc_value(p_GenericListContent_GenericListContent, vec![], "GenericListContent"), p_GenericListContent_GenericListContent as ProcFn);
        v_item_79 = declared_value(proc_value(p_GenericListFooter_GenericListFooter, vec![], "GenericListFooter"), p_GenericListFooter_GenericListFooter as ProcFn);
        v_item_80 = declared_value(proc_value(p_GenericListItem_GenericListItemBase, vec![], "GenericListItemBase"), p_GenericListItem_GenericListItemBase as ProcFn);
        v_item_81 = declared_value(proc_value(p_GenericListItemMore_GenericListItemMore, vec![], "GenericListItemMore"), p_GenericListItemMore_GenericListItemMore as ProcFn);
        v_item_82 = declared_value(proc_value(p_GenericListItemPos_GenericListItemPos, vec![], "GenericListItemPos"), p_GenericListItemPos_GenericListItemPos as ProcFn);
        v_item_83 = declared_value(proc_value(p_InfoRenderer_InfoRenderer, vec![], "InfoRenderer"), p_InfoRenderer_InfoRenderer as ProcFn);
        v_item_84 = declared_value(proc_value(p_ListButton_ListButton, vec![], "ListButton"), p_ListButton_ListButton as ProcFn);
        v_item_85 = declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText, vec![], "LocaleHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText as ProcFn);
        v_item_86 = declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn);
        v_item_87 = declared_value(proc_value(p_TitleBoxRead_TitleBoxRead, vec![], "TitleBoxRead"), p_TitleBoxRead_TitleBoxRead as ProcFn);
        v_item_88 = declared_value(proc_value(p_Tooltip_AccessTooltipIcon, vec![], "AccessTooltipIcon"), p_Tooltip_AccessTooltipIcon as ProcFn);
        v_item_89 = declared_value(proc_value(p_ErrorFallback_ErrorFallback, vec![], "ErrorFallback"), p_ErrorFallback_ErrorFallback as ProcFn);
        v_item_90 = declared_value(proc_value(p_ds_material_src_Grid_Grid_SchemaGridItemLegacy, vec![], "SchemaGridItemLegacy"), p_ds_material_src_Grid_Grid_SchemaGridItemLegacy as ProcFn);
        v_item_91 = declared_value(proc_value(p_ds_material_src_Grid_Grid_SchemaGridHandler, vec![], "SchemaGridHandler"), p_ds_material_src_Grid_Grid_SchemaGridHandler as ProcFn);
        v_item_92 = declared_value(proc_value(p_ds_material_src_GridContainer_GridContainer_GridContainer, vec![], "GridContainer"), p_ds_material_src_GridContainer_GridContainer_GridContainer as ProcFn);
        v_item_93 = declared_value(proc_value(p_convertStringToNumber_convertStringToNumber, vec![], "convertStringToNumber"), p_convertStringToNumber_convertStringToNumber as ProcFn);
        v_item_94 = declared_value(proc_value(p_forbidInvalidNumber_forbidInvalidNumber, vec![], "forbidInvalidNumber"), p_forbidInvalidNumber_forbidInvalidNumber as ProcFn);
        v_item_95 = declared_value(proc_value(p_useOptionsFromSchema_getOptionsFromSchema, vec![], "getOptionsFromSchema"), p_useOptionsFromSchema_getOptionsFromSchema as ProcFn);
        v_item_96 = declared_value(proc_value(p_useOptionsFromSchema_useOptionsFromSchema, vec![], "useOptionsFromSchema"), p_useOptionsFromSchema_useOptionsFromSchema as ProcFn);
        v_item_97 = declared_value(proc_value(p_Accordions_AccordionsRendererBase, vec![], "AccordionsRendererBase"), p_Accordions_AccordionsRendererBase as ProcFn);
        v_item_98 = declared_value(proc_value(p_Card_CardRenderer, vec![], "CardRenderer"), p_Card_CardRenderer as ProcFn);
        v_item_99 = declared_value(proc_value(p_FormGroup_FormGroupBase, vec![], "FormGroupBase"), p_FormGroup_FormGroupBase as ProcFn);
        v_item_100 = declared_value(proc_value(p_GenericList_GenericList, vec![], "GenericList"), p_GenericList_GenericList as ProcFn);
        v_item_101 = declared_value(proc_value(p_LabelBox_LabelBox, vec![], "LabelBox"), p_LabelBox_LabelBox as ProcFn);
        v_item_102 = declared_value(proc_value(p_NumberSlider_NumberSlider, vec![], "NumberSlider"), p_NumberSlider_NumberSlider as ProcFn);
        v_item_103 = declared_value(proc_value(p_ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer, vec![], "BoolRenderer"), p_ds_material_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer as ProcFn);
        v_item_104 = declared_value(proc_value(p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck, vec![], "OptionsCheck"), p_ds_material_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck as ProcFn);
        v_item_105 = declared_value(proc_value(p_ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio, vec![], "OptionsRadio"), p_ds_material_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio as ProcFn);
        v_item_106 = declared_value(proc_value(p_ds_material_src_Widgets_Select_Select_Select, vec![], "Select"), p_ds_material_src_Widgets_Select_Select_Select as ProcFn);
        v_item_107 = declared_value(proc_value(p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase, vec![], "SelectMultiBase"), p_ds_material_src_Widgets_Select_SelectMulti_SelectMultiBase as ProcFn);
        v_item_108 = declared_value(proc_value(p_SelectChips_SelectChipsBase, vec![], "SelectChipsBase"), p_SelectChips_SelectChipsBase as ProcFn);
        v_item_109 = declared_value(proc_value(p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItemBase, vec![], "SimpleListItemBase"), p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListItemBase as ProcFn);
        v_item_110 = declared_value(proc_value(p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListInner, vec![], "SimpleListInner"), p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListInner as ProcFn);
        v_item_111 = declared_value(proc_value(p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListWrapper, vec![], "SimpleListWrapper"), p_ds_material_src_Widgets_SimpleList_SimpleList_SimpleListWrapper as ProcFn);
        v_item_112 = declared_value(proc_value(p_Table_Table, vec![], "Table"), p_Table_Table as ProcFn);
        v_item_113 = declared_value(proc_value(p_TableAdvanced_TableAdvancedBase, vec![], "TableAdvancedBase"), p_TableAdvanced_TableAdvancedBase as ProcFn);
        v_item_114 = declared_value(proc_value(p_ds_material_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), p_ds_material_src_Widgets_TextField_TextField_StringRenderer as ProcFn);
        v_item_115 = declared_value(proc_value(p_ds_material_src_Widgets_TextField_TextField_TextRenderer, vec![], "TextRenderer"), p_ds_material_src_Widgets_TextField_TextField_TextRenderer as ProcFn);
        v_item_116 = declared_value(proc_value(p_ds_material_src_Widgets_TextField_TextField_NumberRenderer, vec![], "NumberRenderer"), p_ds_material_src_Widgets_TextField_TextField_NumberRenderer as ProcFn);
        v_item_117 = declared_value(proc_value(p_TextFieldCell_StringRendererCell, vec![], "StringRendererCell"), p_TextFieldCell_StringRendererCell as ProcFn);
        v_item_118 = declared_value(proc_value(p_TextFieldCell_TextRendererCell, vec![], "TextRendererCell"), p_TextFieldCell_TextRendererCell as ProcFn);
        v_item_119 = declared_value(proc_value(p_TextFieldCell_NumberRendererCell, vec![], "NumberRendererCell"), p_TextFieldCell_NumberRendererCell as ProcFn);
        v_item_120 = declared_value(proc_value(p_TextFieldDebounced_StringRendererDebounced, vec![], "StringRendererDebounced"), p_TextFieldDebounced_StringRendererDebounced as ProcFn);
        v_item_121 = declared_value(proc_value(p_TextFieldDebounced_TextRendererDebounced, vec![], "TextRendererDebounced"), p_TextFieldDebounced_TextRendererDebounced as ProcFn);
        v_item_122 = declared_value(proc_value(p_TextFieldDebounced_NumberRendererDebounced, vec![], "NumberRendererDebounced"), p_TextFieldDebounced_NumberRendererDebounced as ProcFn);
        v_item_123 = declared_value(proc_value(p_TextFieldIcon_StringIconRenderer, vec![], "StringIconRenderer"), p_TextFieldIcon_StringIconRenderer as ProcFn);
        v_item_124 = declared_value(proc_value(p_TextFieldIcon_TextIconRenderer, vec![], "TextIconRenderer"), p_TextFieldIcon_TextIconRenderer as ProcFn);
        v_item_125 = declared_value(proc_value(p_TextFieldIcon_NumberIconRenderer, vec![], "NumberIconRenderer"), p_TextFieldIcon_NumberIconRenderer as ProcFn);
        v_item_126 = declared_value(proc_value(p_WidgetBooleanRead_WidgetBooleanRead, vec![], "WidgetBooleanRead"), p_WidgetBooleanRead_WidgetBooleanRead as ProcFn);
        v_item_127 = declared_value(proc_value(p_WidgetChipsRead_WidgetChipsReadBase, vec![], "WidgetChipsReadBase"), p_WidgetChipsRead_WidgetChipsReadBase as ProcFn);
        v_item_128 = declared_value(proc_value(p_WidgetOptionsRead_WidgetOptionsRead, vec![], "WidgetOptionsRead"), p_WidgetOptionsRead_WidgetOptionsRead as ProcFn);
        v_item_129 = declared_value(proc_value(p_WidgetTextFieldRead_StringRendererRead, vec![], "StringRendererRead"), p_WidgetTextFieldRead_StringRendererRead as ProcFn);
        v_item_130 = declared_value(proc_value(p_WidgetTextFieldRead_TextRendererRead, vec![], "TextRendererRead"), p_WidgetTextFieldRead_TextRendererRead as ProcFn);
        v_item_131 = declared_value(proc_value(p_WidgetTextFieldRead_NumberRendererRead, vec![], "NumberRendererRead"), p_WidgetTextFieldRead_NumberRendererRead as ProcFn);
        v_item_132 = declared_value(proc_value(p_GridItemPlugin_SchemaGridItem, vec![], "SchemaGridItem"), p_GridItemPlugin_SchemaGridItem as ProcFn);
        v_item_133 = declared_value(proc_value(p_GridItemPlugin_GridItemPlugin, vec![], "GridItemPlugin"), p_GridItemPlugin_GridItemPlugin as ProcFn);
        v_item_134 = declared_value(proc_value(p_GroupRenderer_GroupRenderer, vec![], "GroupRenderer"), p_GroupRenderer_GroupRenderer as ProcFn);
        v_items_135 = arr(vec![v_value_1.clone(), v_item_68.clone(), v_item_69.clone(), v_item_70.clone(), v_value_2.clone(), v_item_71.clone(), v_value_3.clone(), v_item_72.clone(), v_item_73.clone(), v_item_74.clone(), v_value_4.clone(), v_item_75.clone(), v_value_5.clone(), v_value_6.clone(), v_item_76.clone(), v_item_77.clone(), v_item_78.clone(), v_item_79.clone(), v_item_80.clone(), v_value_7.clone(), v_item_81.clone(), v_item_82.clone(), v_value_8.clone(), v_value_9.clone(), v_value_10.clone(), v_item_83.clone(), v_item_84.clone(), v_item_85.clone(), v_item_86.clone(), v_item_87.clone(), v_item_88.clone(), v_item_89.clone(), v_item_90.clone(), v_item_91.clone(), v_item_92.clone(), v_item_93.clone(), v_item_94.clone(), v_item_95.clone(), v_item_96.clone(), v_value_11.clone(), v_item_97.clone(), v_value_12.clone(), v_item_98.clone(), v_item_99.clone(), v_value_13.clone(), v_value_14.clone(), v_item_100.clone(), v_item_101.clone(), v_item_102.clone(), v_item_103.clone(), v_item_104.clone(), v_item_105.clone(), v_item_106.clone(), v_item_107.clone(), v_value_15.clone(), v_item_108.clone(), v_value_16.clone(), v_item_109.clone(), v_value_17.clone(), v_item_110.clone(), v_value_18.clone(), v_item_111.clone(), v_value_19.clone(), v_item_112.clone(), v_item_113.clone(), v_value_20.clone(), v_item_114.clone(), v_item_115.clone(), v_item_116.clone(), v_item_117.clone(), v_item_118.clone(), v_item_119.clone(), v_item_120.clone(), v_item_121.clone(), v_item_122.clone(), v_item_123.clone(), v_item_124.clone(), v_item_125.clone(), v_item_126.clone(), v_item_127.clone(), v_value_21.clone(), v_item_128.clone(), v_item_129.clone(), v_item_130.clone(), v_item_131.clone(), v_item_132.clone(), v_item_133.clone(), v_item_134.clone(), v_port_22.clone(), v_port_23.clone(), v_port_24.clone(), v_port_25.clone(), v_port_26.clone(), v_port_27.clone(), v_port_28.clone(), v_port_29.clone(), v_port_30.clone(), v_port_31.clone(), v_port_32.clone(), v_port_33.clone(), v_port_34.clone(), v_port_35.clone(), v_port_36.clone(), v_port_37.clone(), v_port_38.clone(), v_port_39.clone(), v_port_40.clone(), v_port_41.clone(), v_port_42.clone(), v_port_43.clone(), v_port_44.clone(), v_port_45.clone(), v_port_46.clone(), v_port_47.clone(), v_port_48.clone(), v_port_49.clone(), v_port_50.clone(), v_port_51.clone(), v_port_52.clone(), v_port_53.clone(), v_port_54.clone(), v_port_55.clone(), v_port_56.clone(), v_port_57.clone(), v_port_58.clone(), v_port_59.clone(), v_port_60.clone(), v_port_61.clone()]);
        v_items_136 = arr(vec![v_port_62.clone(), v_port_63.clone(), v_port_64.clone(), v_port_65.clone(), v_port_66.clone(), v_port_67.clone()]);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index___package_ds_material_value"), concatenate(&[v_items_135.clone(), v_items_136.clone()])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_ds_material_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_pro (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:261#__package_pro (made once)
pub fn p_ao_screen_host_src_index___package_pro_value(bound: &[V], args: &[V]) -> R {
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
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:272#__package_kit_dnd (made once)
pub fn p_ao_screen_host_src_index___package_kit_dnd_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index___package_kit_dnd_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_kit_dnd_value"))?);
    } else {
        v_value_1 = p_KitDnd_DndIntents_value(&[], &[])?;
        v_value_2 = p_KitDndProvider_KitDndProviderContext_value(&[], &[])?;
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index___package_kit_dnd_value"), arr(vec![declared_value(proc_value(p_calcIntentPos_calcIntentPos, vec![], "calcIntentPos"), p_calcIntentPos_calcIntentPos as ProcFn), declared_value(proc_value(p_calcIntentDataKeys_calcIntentDataKeys, vec![], "calcIntentDataKeys"), p_calcIntentDataKeys_calcIntentDataKeys as ProcFn), declared_value(proc_value(p_genId_genId, vec![], "genId"), p_genId_genId as ProcFn), v_value_1.clone(), v_value_2.clone(), declared_value(proc_value(p_KitDndProvider_useKitDnd, vec![], "useKitDnd"), p_KitDndProvider_useKitDnd as ProcFn), declared_value(proc_value(p_KitDndProvider_KitDndProvider, vec![], "KitDndProvider"), p_KitDndProvider_KitDndProvider as ProcFn), declared_value(proc_value(p_useDraggable_useDraggable, vec![], "useDraggable"), p_useDraggable_useDraggable as ProcFn), declared_value(proc_value(p_useOnIntent_useOnIntent, vec![], "useOnIntent"), p_useOnIntent_useOnIntent as ProcFn), declared_value(proc_value(p_addNestKey_addNestKey, vec![], "addNestKey"), p_addNestKey_addNestKey as ProcFn), declared_value(proc_value(p_checkIsOtherTarget_checkIsOtherTarget, vec![], "checkIsOtherTarget"), p_checkIsOtherTarget_checkIsOtherTarget as ProcFn), declared_value(proc_value(p_moveDraggedValue_moveDraggedValue, vec![], "moveDraggedValue"), p_moveDraggedValue_moveDraggedValue as ProcFn)])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_kit_dnd_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_material_pickers (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:276#__package_material_pickers (made once)
pub fn p_ao_screen_host_src_index___package_material_pickers_value(bound: &[V], args: &[V]) -> R {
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
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:290#__package_material_dnd (made once)
pub fn p_ao_screen_host_src_index___package_material_dnd_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_value_4: V = V::Undef;
    let mut v_value_5: V = V::Undef;
    let mut v_value_6: V = V::Undef;
    let mut v_value_7: V = V::Undef;
    let mut v_value_8: V = V::Undef;
    let mut v_item_9: V = V::Undef;
    let mut v_item_10: V = V::Undef;
    let mut v_item_11: V = V::Undef;
    let mut v_item_12: V = V::Undef;
    let mut v_item_13: V = V::Undef;
    let mut v_item_14: V = V::Undef;
    let mut v_item_15: V = V::Undef;
    let mut v_item_16: V = V::Undef;
    let mut v_item_17: V = V::Undef;
    let mut v_item_18: V = V::Undef;
    let mut v_item_19: V = V::Undef;
    let mut v_item_20: V = V::Undef;
    let mut v_item_21: V = V::Undef;
    let mut v_item_22: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index___package_material_dnd_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_material_dnd_value"))?);
    } else {
        v_value_1 = p_DndBlocksRenderer_DndBlocksRenderer_value(&[], &[])?;
        v_value_2 = p_DndListRenderer_DndListRenderer_value(&[], &[])?;
        v_value_3 = p_DragDropBlockProvider_DragDropBlockContext_value(&[], &[])?;
        v_value_4 = p_DragDropArea_DragDropArea_value(&[], &[])?;
        v_value_5 = p_DropArea_DropArea_value(&[], &[])?;
        v_value_6 = p_SortableList_SortableList_value(&[], &[])?;
        v_value_7 = p_AreaRenderer_AreaRenderer_value(&[], &[])?;
        v_value_8 = p_SortableListItem_SortableListItem_value(&[], &[])?;
        v_item_9 = declared_value(proc_value(p_DndBlocksRenderer_DndBlocksRendererBase, vec![], "DndBlocksRendererBase"), p_DndBlocksRenderer_DndBlocksRendererBase as ProcFn);
        v_item_10 = declared_value(proc_value(p_matchBlock_matchBlock, vec![], "matchBlock"), p_matchBlock_matchBlock as ProcFn);
        v_item_11 = declared_value(proc_value(p_DndListRenderer_DndListRendererBase, vec![], "DndListRendererBase"), p_DndListRenderer_DndListRendererBase as ProcFn);
        v_item_12 = declared_value(proc_value(p_DragDropBlockProvider_useBlocks, vec![], "useBlocks"), p_DragDropBlockProvider_useBlocks as ProcFn);
        v_item_13 = declared_value(proc_value(p_DragDropBlockProvider_DragDropBlockProvider, vec![], "DragDropBlockProvider"), p_DragDropBlockProvider_DragDropBlockProvider as ProcFn);
        v_item_14 = declared_value(proc_value(p_DragDropBlockSelector_DragDropBlockSelector, vec![], "DragDropBlockSelector"), p_DragDropBlockSelector_DragDropBlockSelector as ProcFn);
        v_item_15 = declared_value(proc_value(p_handleMouseMoveInDraggable_handleMouseMoveInDraggable, vec![], "handleMouseMoveInDraggable"), p_handleMouseMoveInDraggable_handleMouseMoveInDraggable as ProcFn);
        v_item_16 = declared_value(proc_value(p_injectBlock_injectBlock, vec![], "injectBlock"), p_injectBlock_injectBlock as ProcFn);
        v_item_17 = declared_value(proc_value(p_useOnDirectedMove_useOnDirectedMove, vec![], "useOnDirectedMove"), p_useOnDirectedMove_useOnDirectedMove as ProcFn);
        v_item_18 = declared_value(proc_value(p_DragDropArea_DragDropAreaBase, vec![], "DragDropAreaBase"), p_DragDropArea_DragDropAreaBase as ProcFn);
        v_item_19 = declared_value(proc_value(p_DropArea_DropAreaBase, vec![], "DropAreaBase"), p_DropArea_DropAreaBase as ProcFn);
        v_item_20 = declared_value(proc_value(p_SortableList_SortableListBase, vec![], "SortableListBase"), p_SortableList_SortableListBase as ProcFn);
        v_item_21 = declared_value(proc_value(p_AreaRenderer_AreaRendererBase, vec![], "AreaRendererBase"), p_AreaRenderer_AreaRendererBase as ProcFn);
        v_item_22 = declared_value(proc_value(p_SortableListItem_SortableListItemBase, vec![], "SortableListItemBase"), p_SortableListItem_SortableListItemBase as ProcFn);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index___package_material_dnd_value"), arr(vec![v_item_9.clone(), v_value_1.clone(), v_item_10.clone(), v_item_11.clone(), v_value_2.clone(), v_value_3.clone(), v_item_12.clone(), v_item_13.clone(), v_item_14.clone(), v_item_15.clone(), v_item_16.clone(), v_item_17.clone(), v_item_18.clone(), v_value_4.clone(), v_item_19.clone(), v_value_5.clone(), v_item_20.clone(), v_value_6.clone(), v_item_21.clone(), v_value_7.clone(), v_item_22.clone(), v_value_8.clone()])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_material_dnd_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_ds_bootstrap (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:307#__package_ds_bootstrap (made once)
pub fn p_ao_screen_host_src_index___package_ds_bootstrap_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_value_4: V = V::Undef;
    let mut v_value_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_item_14: V = V::Undef;
    let mut v_item_15: V = V::Undef;
    let mut v_item_16: V = V::Undef;
    let mut v_item_17: V = V::Undef;
    let mut v_item_18: V = V::Undef;
    let mut v_item_19: V = V::Undef;
    let mut v_item_20: V = V::Undef;
    let mut v_item_21: V = V::Undef;
    let mut v_item_22: V = V::Undef;
    let mut v_item_23: V = V::Undef;
    let mut v_item_24: V = V::Undef;
    let mut v_item_25: V = V::Undef;
    let mut v_item_26: V = V::Undef;
    let mut v_item_27: V = V::Undef;
    let mut v_item_28: V = V::Undef;
    let mut v_item_29: V = V::Undef;
    let mut v_item_30: V = V::Undef;
    let mut v_item_31: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index___package_ds_bootstrap_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_ds_bootstrap_value"))?);
    } else {
        v_value_1 = p_ds_bootstrap_src_Binding_Components_Components_bindingComponents_value(&[], &[])?;
        v_value_2 = p_ds_bootstrap_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value(&[], &[])?;
        v_value_3 = p_ds_bootstrap_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value(&[], &[])?;
        v_value_4 = p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value(&[], &[])?;
        v_value_5 = p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value(&[], &[])?;
        v_port_6 = adapters::port("js.globalNamed", &[crate::lit!("__ds_bootstrap_23")], "")?;
        v_port_7 = adapters::port("js.globalNamed", &[crate::lit!("__ds_bootstrap_24")], "")?;
        v_port_8 = adapters::port("js.globalNamed", &[crate::lit!("__ds_bootstrap_25")], "")?;
        v_port_9 = adapters::port("js.globalNamed", &[crate::lit!("__ds_bootstrap_26")], "")?;
        v_port_10 = adapters::port("js.globalNamed", &[crate::lit!("__ds_bootstrap_27")], "")?;
        v_port_11 = adapters::port("js.globalNamed", &[crate::lit!("__ds_bootstrap_28")], "")?;
        v_port_12 = adapters::port("js.globalNamed", &[crate::lit!("__ds_bootstrap_29")], "")?;
        v_port_13 = adapters::port("js.globalNamed", &[crate::lit!("__ds_bootstrap_30")], "")?;
        v_item_14 = declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText, vec![], "LocaleHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText as ProcFn);
        v_item_15 = declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn);
        v_item_16 = declared_value(proc_value(p_Icons_IconPlus, vec![], "IconPlus"), p_Icons_IconPlus as ProcFn);
        v_item_17 = declared_value(proc_value(p_Icons_IconMinus, vec![], "IconMinus"), p_Icons_IconMinus as ProcFn);
        v_item_18 = declared_value(proc_value(p_Required_Required, vec![], "Required"), p_Required_Required as ProcFn);
        v_item_19 = declared_value(proc_value(p_ds_bootstrap_src_Grid_Grid_getGridClasses, vec![], "getGridClasses"), p_ds_bootstrap_src_Grid_Grid_getGridClasses as ProcFn);
        v_item_20 = declared_value(proc_value(p_ds_bootstrap_src_Grid_Grid_SchemaGridHandler, vec![], "SchemaGridHandler"), p_ds_bootstrap_src_Grid_Grid_SchemaGridHandler as ProcFn);
        v_item_21 = declared_value(proc_value(p_ds_bootstrap_src_Grid_Grid_SchemaGridItem, vec![], "SchemaGridItem"), p_ds_bootstrap_src_Grid_Grid_SchemaGridItem as ProcFn);
        v_item_22 = declared_value(proc_value(p_ds_bootstrap_src_Grid_Grid_GroupRenderer, vec![], "GroupRenderer"), p_ds_bootstrap_src_Grid_Grid_GroupRenderer as ProcFn);
        v_item_23 = declared_value(proc_value(p_ds_bootstrap_src_GridContainer_GridContainer_GridContainer, vec![], "GridContainer"), p_ds_bootstrap_src_GridContainer_GridContainer_GridContainer as ProcFn);
        v_item_24 = declared_value(proc_value(p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer, vec![], "BoolRenderer"), p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer as ProcFn);
        v_item_25 = declared_value(proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck, vec![], "OptionsCheck"), p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck as ProcFn);
        v_item_26 = declared_value(proc_value(p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio, vec![], "OptionsRadio"), p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio as ProcFn);
        v_item_27 = declared_value(proc_value(p_ds_bootstrap_src_Widgets_Select_Select_Select, vec![], "Select"), p_ds_bootstrap_src_Widgets_Select_Select_Select as ProcFn);
        v_item_28 = declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_convertStringToNumber, vec![], "convertStringToNumber"), p_ds_bootstrap_src_Widgets_TextField_TextField_convertStringToNumber as ProcFn);
        v_item_29 = declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer as ProcFn);
        v_item_30 = declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer, vec![], "NumberRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer as ProcFn);
        v_item_31 = declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer, vec![], "TextRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer as ProcFn);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index___package_ds_bootstrap_value"), arr(vec![v_value_1.clone(), v_value_2.clone(), v_value_3.clone(), v_item_14.clone(), v_item_15.clone(), v_item_16.clone(), v_item_17.clone(), v_item_18.clone(), v_item_19.clone(), v_item_20.clone(), v_item_21.clone(), v_item_22.clone(), v_item_23.clone(), v_item_24.clone(), v_item_25.clone(), v_item_26.clone(), v_item_27.clone(), v_value_4.clone(), v_value_5.clone(), v_item_28.clone(), v_item_29.clone(), v_item_30.clone(), v_item_31.clone(), v_port_6.clone(), v_port_7.clone(), v_port_8.clone(), v_port_9.clone(), v_port_10.clone(), v_port_11.clone(), v_port_12.clone(), v_port_13.clone()])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index___package_ds_bootstrap_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_src_index_Screen_lambda_1 (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:112#ao_screen_host_src_index_Screen_lambda_1
pub fn p_ao_screen_host_src_index_Screen_lambda_1(bound: &[V], args: &[V]) -> R {
    let mut v_screen = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_t_2: V = V::Undef;
    let mut v_t_1: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_opt_4: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    v_t_2 = V::Bool(strict_eq(&kind_of(&member(&v_screen, &crate::lit!("data"))?), &crate::lit!("list")));
    if truthy(&not(&v_t_2)) {
        v_t_1 = member(&v_screen, &crate::lit!("data"))?;
        v_t_2 = (if truthy(&V::Bool(truthy(&v_t_1))) { V::Bool(strict_eq(&type_of(&member(&v_screen, &crate::lit!("data"))?), &crate::lit!("object"))) } else { v_t_1.clone() });
    }
    if truthy(&V::Bool(truthy(&v_t_2))) {
        v_r_3 = p_createMap_createOrdered(&[], &[member(&v_screen, &crate::lit!("data"))?])?;
        v_t_8 = v_r_3.clone();
    } else {
        if truthy(&{ let t = is_undefined(&member(&v_screen, &crate::lit!("data"))?); if truthy(&t) { t } else { V::Bool(strict_eq(&member(&v_screen, &crate::lit!("data"))?, &V::Null)) } }) {
            v_opt_4 = member(&v_screen, &crate::lit!("schema"))?;
            if truthy(&V::Bool(strict_eq(&(if truthy(&{ let t = V::Bool(strict_eq(&v_opt_4, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_4) } }) { V::Undef } else { member(&v_opt_4, &crate::lit!("type"))? }), &crate::lit!("boolean")))) {
                v_t_6 = (if truthy(&V::Bool(strict_eq(&type_of(&member(&member(&v_screen, &crate::lit!("schema"))?, &crate::lit!("default"))?), &crate::lit!("boolean")))) { member(&member(&v_screen, &crate::lit!("schema"))?, &crate::lit!("default"))? } else { V::Bool(false) });
            } else {
                v_r_5 = p_createMap_createOrdered(&[], &[obj(vec![])])?;
                v_t_6 = v_r_5.clone();
            }
            v_t_7 = v_t_6.clone();
        } else {
            v_t_7 = member(&v_screen, &crate::lit!("data"))?;
        }
        v_t_8 = v_t_7.clone();
    }
    v_r_9 = p_UIStore_createStore(&[], &[v_t_8.clone()])?;
    return Ok(v_r_9.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_src_index_Screen_lambda_2 (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:117#ao_screen_host_src_index_Screen_lambda_2
pub fn p_ao_screen_host_src_index_Screen_lambda_2(bound: &[V], args: &[V]) -> R {
    let mut v_screen = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_createMap_createOrderedMap(&[], &[member(&v_screen, &crate::lit!("schema"))?])?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_src_index_Screen_lambda_3 (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:118#ao_screen_host_src_index_Screen_lambda_3
pub fn p_ao_screen_host_src_index_Screen_lambda_3(bound: &[V], args: &[V]) -> R {
    let mut v_actions = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_setStore = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setStore, &[proc_value(p_ao_screen_host_src_index_Screen_lambda_3_lambda_4, vec![v_actions.clone()], "")], "setStore")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// bootstrapBinding (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:75#bootstrapBinding (made once)
pub fn p_ao_screen_host_src_index_bootstrapBinding_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_field_5: V = V::Undef;
    let mut v_value_6: V = V::Undef;
    let mut v_value_7: V = V::Undef;
    let mut v_value_8: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index_bootstrapBinding_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_bootstrapBinding_value"))?);
    } else {
        v_value_1 = p_ds_bootstrap_src_Binding_Components_Components_bindingComponents_value(&[], &[])?;
        v_value_2 = p_ValidatorPlugin_validatorPlugin_value(&[], &[])?;
        v_value_3 = p_RequiredPlugin_requiredPlugin_value(&[], &[])?;
        v_r_4 = p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder(&[], &[arr(vec![v_value_2.clone(), v_value_3.clone()])])?;
        v_field_5 = arr(vec![declared_value(proc_value(p_DefaultHandler_DefaultHandler, vec![], "DefaultHandler"), p_DefaultHandler_DefaultHandler as ProcFn), v_r_4.clone(), declared_value(proc_value(p_ds_bootstrap_src_Grid_Grid_SchemaGridHandler, vec![], "SchemaGridHandler"), p_ds_bootstrap_src_Grid_Grid_SchemaGridHandler as ProcFn), declared_value(proc_value(p_ValidityReporter_ValidityReporter, vec![], "ValidityReporter"), p_ValidityReporter_ValidityReporter as ProcFn)]);
        v_value_6 = p_ds_bootstrap_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value(&[], &[])?;
        v_value_7 = p_ds_bootstrap_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value(&[], &[])?;
        v_value_8 = p_ds_bootstrap_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value(&[], &[])?;
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index_bootstrapBinding_value"), merge_maps(&arr(vec![v_value_1.clone(), obj(vec![("widgetPlugins", v_field_5.clone()), ("widgets", merge_maps(&arr(vec![v_value_6.clone(), v_value_7.clone(), obj(vec![("array", member(&v_value_8, &crate::lit!("SimpleList"))?)])]))?), ("matchWidget", declared_value(proc_value(p_matchWidget_matchWidget, vec![], "matchWidget"), p_matchWidget_matchWidget as ProcFn))])]))?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_bootstrapBinding_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// t (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:93#t (made once)
pub fn p_ao_screen_host_src_index_t_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index_t_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_t_value"))?);
    } else {
        v_value_1 = p_ao_screen_host_src_index_dicEN_value(&[], &[])?;
        v_r_2 = p_makeTranslator_makeTranslator(&[], &[v_value_1.clone(), crate::lit!("en")])?;
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index_t_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_t_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validate (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:81#validate (made once)
pub fn p_ao_screen_host_src_index_validate_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index_validate_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_validate_value"))?);
    } else {
        v_value_1 = p_StandardValidators_standardValidators_value(&[], &[])?;
        v_port_2 = adapters::port("js.items", &[v_value_1.clone()], "standardValidators")?;
        v_value_3 = p_RequiredValidatorLegacy_requiredValidatorLegacy_value(&[], &[])?;
        v_r_4 = p_Validator_Validator(&[], &[concatenate(&[v_port_2.clone(), arr(vec![v_value_3.clone()])])])?;
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index_validate_value"), member(&v_r_4, &crate::lit!("validate"))?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_validate_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// binding (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:69#binding (made once)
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
    let mut v_value_10: V = V::Undef;
    let mut v_field_11: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index_binding_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_binding_value"))?);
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
        v_value_10 = p_SortableList_SortableList_value(&[], &[])?;
        v_field_11 = merge_maps(&arr(vec![v_value_6.clone(), v_value_7.clone(), obj(vec![("array", member(&v_value_8, &crate::lit!("GenericList"))?), ("SelectChips", declared_value(proc_value(p_SelectChips_SelectChipsBase, vec![], "SelectChipsBase"), p_SelectChips_SelectChipsBase as ProcFn)), ("Table", declared_value(proc_value(p_ao_screen_host_src_index_CustomTable, vec![], "CustomTable"), p_ao_screen_host_src_index_CustomTable as ProcFn)), ("TableAdvanced", v_value_9.clone()), ("DatePicker", declared_value(proc_value(p_ao_screen_host_src_index_DatePicker, vec![], "DatePicker"), p_ao_screen_host_src_index_DatePicker as ProcFn)), ("DateTimePicker", declared_value(proc_value(p_ao_screen_host_src_index_DateTimePicker, vec![], "DateTimePicker"), p_ao_screen_host_src_index_DateTimePicker as ProcFn)), ("TimePicker", declared_value(proc_value(p_ao_screen_host_src_index_TimePicker, vec![], "TimePicker"), p_ao_screen_host_src_index_TimePicker as ProcFn)), ("SortableList", v_value_10.clone())])]))?;
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index_binding_value"), merge_maps(&arr(vec![v_value_1.clone(), obj(vec![("InfoRenderer", declared_value(proc_value(p_InfoRenderer_InfoRenderer, vec![], "InfoRenderer"), p_InfoRenderer_InfoRenderer as ProcFn)), ("widgetPlugins", v_field_5.clone()), ("widgets", v_field_11.clone()), ("matchWidget", declared_value(proc_value(p_matchWidget_matchWidget, vec![], "matchWidget"), p_matchWidget_matchWidget as ProcFn)), ("GroupRenderer", declared_value(proc_value(p_GroupRenderer_GroupRenderer, vec![], "GroupRenderer"), p_GroupRenderer_GroupRenderer as ProcFn))])]))?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_binding_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DndScreen (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:103#DndScreen
pub fn p_ao_screen_host_src_index_DndScreen(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_check_5: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_onIntent: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_check_8: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_onMove: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("onChange"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_3.clone();
    v_r_4 = p_useOnIntent_useOnIntent(&[], &[obj(vec![("edgeSize", n(12.0_f64))])])?;
    v_check_5 = destructure(&v_r_4, &crate::lit!("onIntent"), &V::Null)?;
    v_part_6 = member(&v_r_4, &crate::lit!("onIntent"))?;
    v_onIntent = v_part_6.clone();
    v_r_7 = p_useOnDirectedMove_useOnDirectedMove(&[], &[v_onIntent.clone(), v_onChange.clone(), V::Undef])?;
    v_check_8 = destructure(&v_r_7, &crate::lit!("onMove"), &V::Null)?;
    v_part_9 = member(&v_r_7, &crate::lit!("onMove"))?;
    v_onMove = v_part_9.clone();
    v_port_10 = adapters::port("react-dnd.value.DndProvider", &[], "")?;
    v_port_11 = adapters::port("react-dnd-multi-backend.value.MultiBackend", &[], "")?;
    v_port_12 = adapters::port("rdndmb-html5-to-touch.value.HTML5toTouch", &[], "")?;
    v_port_13 = adapters::port("framework.element", &[v_port_10.clone(), obj(vec![("backend", v_port_11.clone()), ("options", v_port_12.clone())]), v_children.clone()], "")?;
    v_port_14 = adapters::port("framework.element", &[declared_value(proc_value(p_KitDndProvider_KitDndProvider, vec![], "KitDndProvider"), p_KitDndProvider_KitDndProvider as ProcFn), obj(vec![("onMove", v_onMove.clone())]), v_port_13.clone()], "")?;
    return Ok(v_port_14.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_src_index_Screen_lambda_3_lambda_4 (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:118#ao_screen_host_src_index_Screen_lambda_3_lambda_4
pub fn p_ao_screen_host_src_index_Screen_lambda_3_lambda_4(bound: &[V], args: &[V]) -> R {
    let mut v_prev = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_actions = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_fn_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    v_fn_1 = p_storeUpdater_storeUpdater_value(&[], &[])?;
    v_called_2 = call_text(&v_fn_1, &[v_actions.clone()], "fn_1")?;
    v_called_3 = call_text(&v_called_2, &[v_prev.clone()], "called_2")?;
    return Ok(v_called_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// dicEN (made once)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:84#dicEN (made once)
pub fn p_ao_screen_host_src_index_dicEN_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_value_4: V = V::Undef;
    let mut v_value_5: V = V::Undef;
    let mut v_value_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_src_index_dicEN_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_dicEN_value"))?);
    } else {
        v_value_1 = p_en_errors_errors_value(&[], &[])?;
        v_value_2 = p_en_labels_labels_value(&[], &[])?;
        v_value_3 = p_en_richText_richText_value(&[], &[])?;
        v_value_4 = p_en_dnd_dnd_value(&[], &[])?;
        v_value_5 = p_en_formats_formats_value(&[], &[])?;
        v_value_6 = p_en_pagination_pagination_value(&[], &[])?;
        v_r_7 = p_createMap_createMap(&[], &[obj(vec![("error", v_value_1.clone()), ("labels", merge_maps(&arr(vec![v_value_2.clone(), v_value_3.clone(), v_value_4.clone()]))?), ("formats", merge_maps(&arr(vec![v_value_5.clone()]))?), ("pagination", merge_maps(&arr(vec![v_value_6.clone()]))?), ("icons", obj(vec![("AccountBox", proc_value(p_ao_screen_host_src_index_dicEN_value_lambda_205, vec![], "AccountBox"))])), ("widget", obj(vec![("stepper", obj(vec![("step-1", obj(vec![("email", obj(vec![("title", crate::lit!("Email"))])), ("date", obj(vec![("title", crate::lit!("Date"))]))]))]))])), ("titles", obj(vec![("simple-number", crate::lit!("Simple Number"))]))])])?;
        let _ = put(&v_app, &crate::lit!("ao_screen_host_src_index_dicEN_value"), v_r_7.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_src_index_dicEN_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// CustomTable (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:64#CustomTable
pub fn p_ao_screen_host_src_index_CustomTable(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_binding: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_cells: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("binding"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("binding"))?;
    v_binding = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("binding")])], "")?;
    v_props = v_port_3.clone();
    v_port_4 = adapters::port("react.useMemo", &[proc_value(p_ao_screen_host_src_index_CustomTable_lambda_226, vec![v_binding.clone()], ""), arr(vec![v_binding.clone()])], "React.useMemo")?;
    v_cells = v_port_4.clone();
    v_port_5 = adapters::port("framework.element", &[declared_value(proc_value(p_Table_Table, vec![], "Table"), p_Table_Table as ProcFn), merge_maps(&arr(vec![v_props.clone(), obj(vec![("binding", v_cells.clone())])]))?], "")?;
    return Ok(v_port_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DatePicker (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:96#DatePicker
pub fn p_ao_screen_host_src_index_DatePicker(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("@mui/x-date-pickers/DesktopDatePicker.value.DesktopDatePicker", &[], "")?;
    v_port_2 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetDatePicker_WidgetDatePicker, vec![], "WidgetDatePicker"), p_WidgetDatePicker_WidgetDatePicker as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("Picker", v_port_1.clone())])]))?], "")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// DateTimePicker (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:97#DateTimePicker
pub fn p_ao_screen_host_src_index_DateTimePicker(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("@mui/x-date-pickers/DesktopDateTimePicker.value.DesktopDateTimePicker", &[], "")?;
    v_port_2 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetDateTimePicker_WidgetDateTimePicker, vec![], "WidgetDateTimePicker"), p_WidgetDateTimePicker_WidgetDateTimePicker as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("Picker", v_port_1.clone())])]))?], "")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TimePicker (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:98#TimePicker
pub fn p_ao_screen_host_src_index_TimePicker(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("@mui/x-date-pickers/DesktopTimePicker.value.DesktopTimePicker", &[], "")?;
    v_port_2 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetTimePicker_WidgetTimePicker, vec![], "WidgetTimePicker"), p_WidgetTimePicker_WidgetTimePicker as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("Picker", v_port_1.clone())])]))?], "")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_src_index_dicEN_value_lambda_205 (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:89#ao_screen_host_src_index_dicEN_value_lambda_205
pub fn p_ao_screen_host_src_index_dicEN_value_lambda_205(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("@mui/icons-material/AccountBox.value.AccountBox", &[], "")?;
    v_port_2 = adapters::port("framework.element", &[v_port_1.clone(), V::Null], "")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_src_index_CustomTable_lambda_226 (packages/ao-screen-host/src/index.tsx)
/// @origin @ui-schema/ao-screen-host@0.0.0/index.tsx:65#ao_screen_host_src_index_CustomTable_lambda_226
pub fn p_ao_screen_host_src_index_CustomTable_lambda_226(bound: &[V], args: &[V]) -> R {
    let mut v_binding = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_field_1: V = V::Undef;
    v_field_1 = merge_maps(&arr(vec![(if truthy(&{ let t = V::Bool(strict_eq(&v_binding, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_binding) } }) { V::Undef } else { member(&v_binding, &crate::lit!("widgets"))? }), obj(vec![("string", declared_value(proc_value(p_TextFieldCell_StringRendererCell, vec![], "StringRendererCell"), p_TextFieldCell_StringRendererCell as ProcFn)), ("number", declared_value(proc_value(p_TextFieldCell_NumberRendererCell, vec![], "NumberRendererCell"), p_TextFieldCell_NumberRendererCell as ProcFn)), ("integer", declared_value(proc_value(p_TextFieldCell_NumberRendererCell, vec![], "NumberRendererCell"), p_TextFieldCell_NumberRendererCell as ProcFn)), ("Text", declared_value(proc_value(p_TextFieldCell_TextRendererCell, vec![], "TextRendererCell"), p_TextFieldCell_TextRendererCell as ProcFn))])]))?;
    return Ok(merge_maps(&arr(vec![v_binding.clone(), obj(vec![("widgets", v_field_1.clone())])]))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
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
        "ao_screen_host_src_index_bootstrapBinding_value" => Some((p_ao_screen_host_src_index_bootstrapBinding_value as ProcFn, &[])),
        "ao_screen_host_src_index_t_value" => Some((p_ao_screen_host_src_index_t_value as ProcFn, &[])),
        "ao_screen_host_src_index_validate_value" => Some((p_ao_screen_host_src_index_validate_value as ProcFn, &[])),
        "ao_screen_host_src_index_binding_value" => Some((p_ao_screen_host_src_index_binding_value as ProcFn, &[])),
        "ao_screen_host_src_index_DndScreen" => Some((p_ao_screen_host_src_index_DndScreen as ProcFn, &["arg_0"])),
        "ao_screen_host_src_index_Screen_lambda_3_lambda_4" => Some((p_ao_screen_host_src_index_Screen_lambda_3_lambda_4 as ProcFn, &["prev", "actions"])),
        "ao_screen_host_src_index_dicEN_value" => Some((p_ao_screen_host_src_index_dicEN_value as ProcFn, &[])),
        "ao_screen_host_src_index_CustomTable" => Some((p_ao_screen_host_src_index_CustomTable as ProcFn, &["arg_0"])),
        "ao_screen_host_src_index_DatePicker" => Some((p_ao_screen_host_src_index_DatePicker as ProcFn, &["props"])),
        "ao_screen_host_src_index_DateTimePicker" => Some((p_ao_screen_host_src_index_DateTimePicker as ProcFn, &["props"])),
        "ao_screen_host_src_index_TimePicker" => Some((p_ao_screen_host_src_index_TimePicker as ProcFn, &["props"])),
        "ao_screen_host_src_index_dicEN_value_lambda_205" => Some((p_ao_screen_host_src_index_dicEN_value_lambda_205 as ProcFn, &[])),
        "ao_screen_host_src_index_CustomTable_lambda_226" => Some((p_ao_screen_host_src_index_CustomTable_lambda_226 as ProcFn, &["binding"])),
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
