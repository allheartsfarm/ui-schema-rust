// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust_engine::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust::model::*;

/// GridContainer (packages/ds-bootstrap/src/GridContainer/GridContainer.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/GridContainer/GridContainer.tsx:9#GridContainer
pub fn p_ds_bootstrap_src_GridContainer_GridContainer_GridContainer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_className: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("className"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("className"))?;
    v_className = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_3.clone();
    v_port_4 = adapters::port("clsx.clsx", &[crate::lit!("row"), crate::lit!("d-flex"), crate::lit!("flex-wrap"), crate::lit!("row-gap-2"), v_className.clone()], "clsx")?;
    v_port_5 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("className", v_port_4.clone())]), v_children.clone()], "")?;
    return Ok(v_port_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// bindingComponents (made once)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Binding/Components/Components.tsx:14#bindingComponents (made once)
pub fn p_ds_bootstrap_src_Binding_Components_Components_bindingComponents_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_bootstrap_src_Binding_Components_Components_bindingComponents_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Binding_Components_Components_bindingComponents_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ds_bootstrap_src_Binding_Components_Components_bindingComponents_value"), obj(vec![("ErrorFallback", declared_value(proc_value(p_ds_bootstrap_src_Binding_Components_Components_MyFallbackComponent, vec![], "MyFallbackComponent"), p_ds_bootstrap_src_Binding_Components_Components_MyFallbackComponent as ProcFn)), ("WidgetRenderer", declared_value(proc_value(p_WidgetRenderer_WidgetRenderer, vec![], "WidgetRenderer"), p_WidgetRenderer_WidgetRenderer as ProcFn)), ("GroupRenderer", declared_value(proc_value(p_ds_bootstrap_src_Grid_Grid_GroupRenderer, vec![], "GroupRenderer"), p_ds_bootstrap_src_Grid_Grid_GroupRenderer as ProcFn))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Binding_Components_Components_bindingComponents_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// widgetsDefault (made once)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Binding/WidgetsDefault/WidgetsDefault.ts:6#widgetsDefault (made once)
pub fn p_ds_bootstrap_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_bootstrap_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ds_bootstrap_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value"), obj(vec![("string", declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer as ProcFn)), ("boolean", declared_value(proc_value(p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer, vec![], "BoolRenderer"), p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer as ProcFn)), ("number", declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer, vec![], "NumberRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer as ProcFn)), ("integer", declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer, vec![], "NumberRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer as ProcFn)), ("integer+number", declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer, vec![], "NumberRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer as ProcFn)), ("object", declared_value(proc_value(p_ObjectRenderer_ObjectRendererBase, vec![], "ObjectRendererBase"), p_ObjectRenderer_ObjectRendererBase as ProcFn))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// widgetsExtended (made once)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Binding/WidgetsExtended/WidgetsExtended.ts:8#widgetsExtended (made once)
pub fn p_ds_bootstrap_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_bootstrap_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value"))?);
    } else {
        v_value_1 = p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value(&[], &[])?;
        v_value_2 = p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value(&[], &[])?;
        let _ = put(&v_app, &crate::lit!("ds_bootstrap_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value"), obj(vec![("Text", declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer, vec![], "TextRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer as ProcFn)), ("SimpleList", v_value_1.clone()), ("OptionsCheck", declared_value(proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck, vec![], "OptionsCheck"), p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck as ProcFn)), ("OptionsRadio", declared_value(proc_value(p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio, vec![], "OptionsRadio"), p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio as ProcFn)), ("Select", declared_value(proc_value(p_ds_bootstrap_src_Widgets_Select_Select_Select, vec![], "Select"), p_ds_bootstrap_src_Widgets_Select_Select_Select as ProcFn)), ("SelectMulti", v_value_2.clone())])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// LocaleHelperText (packages/ds-bootstrap/src/Component/LocaleHelperText/LocaleHelperText.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/LocaleHelperText/LocaleHelperText.tsx:19#LocaleHelperText
pub fn p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_text: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_context: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_className: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("text"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("text"))?;
    v_text = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("context"))?;
    v_context = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("className"))?;
    v_className = v_part_5.clone();
    if truthy(&V::Bool(truthy(&v_context))) {
        v_port_6 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("type")], "schema.get")?;
        v_port_7 = adapters::port("immutable.set", &[v_context.clone(), crate::lit!("type"), v_port_6.clone()], "context.set")?;
        v_port_8 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("widget")], "schema.get")?;
        v_port_9 = adapters::port("immutable.set", &[v_port_7.clone(), crate::lit!("widget"), v_port_8.clone()], "")?;
        v_t_10 = v_port_9.clone();
    } else {
        v_t_10 = V::Undef;
    }
    v_port_11 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", v_text.clone()), ("context", v_t_10.clone())])], "")?;
    v_port_12 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("className", v_className.clone())]), v_port_11.clone()], "")?;
    return Ok(v_port_12.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidityHelperText (packages/ds-bootstrap/src/Component/LocaleHelperText/LocaleHelperText.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/LocaleHelperText/LocaleHelperText.tsx:28#ValidityHelperText
pub fn p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("showValidity"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_4.clone();
    if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_showValidity))) { (if truthy(&{ let t = V::Bool(strict_eq(&v_errors, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_errors) } }) { V::Undef } else { member(&v_errors, &crate::lit!("size"))? }) } else { v_showValidity.clone() })))) {
        v_port_5 = adapters::port("immutable.map", &[v_errors.clone(), proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_191, vec![v_schema.clone()], "")], "errors.map")?;
        v_port_6 = adapters::port("immutable.valueSeq", &[v_port_5.clone()], "")?;
        v_t_7 = v_port_6.clone();
    } else {
        v_t_7 = V::Null;
    }
    return Ok(v_t_7.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// IconPlus (packages/ds-bootstrap/src/Component/Icons/Icons.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/Icons/Icons.tsx:45#IconPlus
pub fn p_Icons_IconPlus(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_onClick: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("onClick"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("onClick"))?;
    v_onClick = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("btnSize"))?;
    v_btnSize = v_part_3.clone();
    v_port_4 = adapters::port("framework.element", &[declared_value(proc_value(p_Icons_BaseIcon, vec![], "BaseIcon"), p_Icons_BaseIcon as ProcFn), obj(vec![("label", crate::lit!("labels.add")), ("iconName", crate::lit!("icons.Plus")), ("onClick", v_onClick.clone()), ("btnSize", v_btnSize.clone())])], "")?;
    return Ok(v_port_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// IconMinus (packages/ds-bootstrap/src/Component/Icons/Icons.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/Icons/Icons.tsx:49#IconMinus
pub fn p_Icons_IconMinus(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_onClick: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("onClick"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("onClick"))?;
    v_onClick = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("btnSize"))?;
    v_btnSize = v_part_3.clone();
    v_port_4 = adapters::port("framework.element", &[declared_value(proc_value(p_Icons_BaseIcon, vec![], "BaseIcon"), p_Icons_BaseIcon as ProcFn), obj(vec![("label", crate::lit!("labels.remove")), ("iconName", crate::lit!("icons.Minus")), ("onClick", v_onClick.clone()), ("btnSize", v_btnSize.clone())])], "")?;
    return Ok(v_port_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Required (packages/ds-bootstrap/src/Component/Required/Required.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/Required/Required.tsx:2#Required
pub fn p_Required_Required(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("required"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_2.clone();
    if truthy(&V::Bool(truthy(&v_required))) {
        v_port_3 = adapters::port("framework.element", &[crate::lit!("span"), obj(vec![("className", crate::lit!("text-nowrap")), ("aria-hidden", crate::lit!("true"))]), crate::lit!(" *")], "")?;
        v_t_4 = v_port_3.clone();
    } else {
        v_t_4 = V::Null;
    }
    return Ok(v_t_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getGridClasses (packages/ds-bootstrap/src/Grid/Grid.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Grid/Grid.tsx:7#getGridClasses
pub fn p_ds_bootstrap_src_Grid_Grid_getGridClasses(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let mut v_classNameArray: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_view: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_called_14: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_called_18: V = V::Undef;
    let mut v_t_21: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_called_22: V = V::Undef;
    v_classNameArray = arr(vec![]);
    if truthy(&V::Bool(truthy(v_schema))) {
        v_port_1 = adapters::port("immutable.getIn", &[(*v_schema).clone(), arr(vec![crate::lit!("view")])], "schema.getIn")?;
        v_t_2 = v_port_1.clone();
    } else {
        v_t_2 = V::Undef;
    }
    v_view = v_t_2.clone();
    v_t_4 = v_view.clone();
    if truthy(&V::Bool(truthy(&v_t_4))) {
        v_port_3 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeXs")], "view.get")?;
        v_t_4 = v_port_3.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_4))) {
        v_port_6 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeXs")], "view.get")?;
        v_called_5 = method_call(&v_classNameArray, &crate::lit!("push"), &[add(&crate::lit!("col-"), &v_port_6)?], false, false, "classNameArray.push")?;
    } else {
        v_called_7 = method_call(&v_classNameArray, &crate::lit!("push"), &[crate::lit!("col-12")], false, false, "classNameArray.push")?;
    }
    v_t_9 = v_view.clone();
    if truthy(&V::Bool(truthy(&v_t_9))) {
        v_port_8 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeSm")], "view.get")?;
        v_t_9 = v_port_8.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_9))) {
        v_port_11 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeSm")], "view.get")?;
        v_called_10 = method_call(&v_classNameArray, &crate::lit!("push"), &[add(&crate::lit!("col-sm-"), &v_port_11)?], false, false, "classNameArray.push")?;
    }
    v_t_13 = v_view.clone();
    if truthy(&V::Bool(truthy(&v_t_13))) {
        v_port_12 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeMd")], "view.get")?;
        v_t_13 = v_port_12.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_13))) {
        v_port_15 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeMd")], "view.get")?;
        v_called_14 = method_call(&v_classNameArray, &crate::lit!("push"), &[add(&crate::lit!("col-md-"), &v_port_15)?], false, false, "classNameArray.push")?;
    }
    v_t_17 = v_view.clone();
    if truthy(&V::Bool(truthy(&v_t_17))) {
        v_port_16 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeLg")], "view.get")?;
        v_t_17 = v_port_16.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_17))) {
        v_port_19 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeLg")], "view.get")?;
        v_called_18 = method_call(&v_classNameArray, &crate::lit!("push"), &[add(&crate::lit!("col-lg-"), &v_port_19)?], false, false, "classNameArray.push")?;
    }
    v_t_21 = v_view.clone();
    if truthy(&V::Bool(truthy(&v_t_21))) {
        v_port_20 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeXl")], "view.get")?;
        v_t_21 = v_port_20.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_21))) {
        v_port_23 = adapters::port("immutable.get", &[v_view.clone(), crate::lit!("sizeXl")], "view.get")?;
        v_called_22 = method_call(&v_classNameArray, &crate::lit!("push"), &[add(&crate::lit!("col-xl-"), &v_port_23)?], false, false, "classNameArray.push")?;
    }
    return Ok(v_classNameArray.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaGridHandler (packages/ds-bootstrap/src/Grid/Grid.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Grid/Grid.tsx:43#SchemaGridHandler
pub fn p_ds_bootstrap_src_Grid_Grid_SchemaGridHandler(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_noGrid: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_Next: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_isVirtual: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    v_check_1 = destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_part_2 = member(v_props, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_props, &crate::lit!("noGrid"))?;
    v_noGrid = v_part_3.clone();
    v_part_4 = member(v_props, &crate::lit!("Next"))?;
    v_Next = v_part_4.clone();
    v_part_5 = member(v_props, &crate::lit!("isVirtual"))?;
    v_isVirtual = v_part_5.clone();
    v_t_7 = (if truthy(&V::Bool(truthy(&v_noGrid))) { v_noGrid.clone() } else { v_isVirtual.clone() });
    if truthy(&not(&V::Bool(truthy(&v_t_7)))) {
        v_port_6 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("noGrid")])], "schema.getIn")?;
        v_t_7 = v_port_6.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_7))) {
        v_port_8 = adapters::port("framework.element", &[member(&v_Next, &crate::lit!("Component"))?, merge_maps(&arr(vec![(*v_props).clone()]))?], "")?;
        return Ok(v_port_8.clone());
    } else {
        v_port_9 = adapters::port("framework.element", &[member(&v_Next, &crate::lit!("Component"))?, merge_maps(&arr(vec![(*v_props).clone()]))?], "")?;
        v_port_10 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_bootstrap_src_Grid_Grid_SchemaGridItem, vec![], "SchemaGridItem"), p_ds_bootstrap_src_Grid_Grid_SchemaGridItem as ProcFn), obj(vec![("schema", v_schema.clone())]), v_port_9.clone()], "")?;
        return Ok(v_port_10.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaGridItem (packages/ds-bootstrap/src/Grid/Grid.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Grid/Grid.tsx:30#SchemaGridItem
pub fn p_ds_bootstrap_src_Grid_Grid_SchemaGridItem(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("children"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_r_4 = p_ds_bootstrap_src_Grid_Grid_getGridClasses(&[], &[v_schema.clone()])?;
    v_port_5 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("className", string_join(&v_r_4, &crate::lit!(" "))?)]), v_children.clone()], "")?;
    return Ok(v_port_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// GroupRenderer (packages/ds-bootstrap/src/Grid/Grid.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Grid/Grid.tsx:38#GroupRenderer
pub fn p_ds_bootstrap_src_Grid_Grid_GroupRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("children"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_2.clone();
    v_port_3 = adapters::port("clsx.clsx", &[crate::lit!("row"), crate::lit!("d-flex"), crate::lit!("row-gap-2"), crate::lit!("flex-wrap")], "clsx")?;
    v_port_4 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("className", v_port_3.clone())]), v_children.clone()], "")?;
    return Ok(v_port_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// BoolRenderer (packages/ds-bootstrap/src/Widgets/OptionsBoolean/OptionsBoolean.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsBoolean/OptionsBoolean.tsx:11#BoolRenderer
pub fn p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_id: V = V::Undef;
    let mut v_classForm: V = V::Undef;
    let mut v_classLabel: V = V::Undef;
    let mut v_classFormControl: V = V::Undef;
    let mut v_called_11: V = V::Undef;
    let mut v_called_12: V = V::Undef;
    let mut v_currentChecked: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    let mut v_prop_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("showValidity"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("keysToName"))?;
    v_keysToName = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_9.clone();
    v_port_10 = adapters::port("react.useId", &[], "React.useId")?;
    v_id = v_port_10.clone();
    v_classForm = arr(vec![crate::lit!("form-check"), crate::lit!("form-switch")]);
    v_classLabel = arr(vec![crate::lit!("form-check-label")]);
    v_classFormControl = arr(vec![crate::lit!("form-check-input")]);
    if truthy(&{ let t = V::Bool(truthy(&v_showValidity)); if truthy(&t) { V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_errors, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_errors) } }) { V::Undef } else { member(&v_errors, &crate::lit!("size"))? }))) } else { t } }) {
        v_called_11 = method_call(&v_classFormControl, &crate::lit!("push"), &[crate::lit!("is-invalid")], false, false, "classFormControl.push")?;
    }
    if truthy(&{ let t = V::Bool(truthy(&v_showValidity)); if truthy(&t) { not(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_errors, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_errors) } }) { V::Undef } else { member(&v_errors, &crate::lit!("size"))? })))) } else { t } }) {
        v_called_12 = method_call(&v_classForm, &crate::lit!("push"), &[crate::lit!("was-validated")], false, false, "classForm.push")?;
    }
    v_currentChecked = not(&not(&V::Bool(truthy(&v_value))));
    if truthy(&{ let t = V::Bool(strict_eq(&v_keysToName, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_keysToName) } }) {
        v_called_13 = V::Undef;
    } else {
        v_called_13 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
    }
    v_prop_14 = proc_value(p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_192, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], "");
    v_port_15 = adapters::port("framework.element", &[crate::lit!("input"), obj(vec![("type", crate::lit!("checkbox")), ("className", string_join(&v_classFormControl, &crate::lit!(" "))?), ("id", add(&crate::lit!("uis-"), &v_id)?), ("role", crate::lit!("switch")), ("checked", v_currentChecked.clone()), ("required", v_required.clone()), ("name", v_called_13.clone()), ("onChange", v_prop_14.clone())])], "")?;
    v_port_16 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
    v_port_17 = adapters::port("framework.element", &[declared_value(proc_value(p_Required_Required, vec![], "Required"), p_Required_Required as ProcFn), obj(vec![("required", v_required.clone())])], "")?;
    v_port_18 = adapters::port("framework.element", &[crate::lit!("label"), obj(vec![("className", string_join(&v_classLabel, &crate::lit!(" "))?), ("htmlFor", add(&crate::lit!("uis-"), &v_id)?)]), v_port_16.clone(), v_port_17.clone()], "")?;
    v_port_19 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_20 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("className", string_join(&v_classForm, &crate::lit!(" "))?)]), v_port_15.clone(), v_port_18.clone(), v_port_19.clone()], "")?;
    return Ok(v_port_20.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// OptionsCheck (packages/ds-bootstrap/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:75#OptionsCheck
pub fn p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_oneOfVal: V = V::Undef;
    let mut v_classForm: V = V::Undef;
    let mut v_classLabel: V = V::Undef;
    let mut v_classFormControl: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("keysToName"))?;
    v_keysToName = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_9.clone();
    v_port_10 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("oneOf")])], "schema.getIn")?;
    v_oneOfVal = v_port_10.clone();
    if truthy(&not(&V::Bool(truthy(&v_oneOfVal)))) {
        return Ok(V::Null);
    } else {
        v_classForm = arr(vec![crate::lit!("form-check")]);
        v_classLabel = arr(vec![crate::lit!("form-check-label")]);
        v_classFormControl = arr(vec![crate::lit!("form-check-input")]);
        if truthy(&{ let t = V::Bool(truthy(&v_showValidity)); if truthy(&t) { V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_errors, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_errors) } }) { V::Undef } else { member(&v_errors, &crate::lit!("size"))? }))) } else { t } }) {
            v_port_11 = adapters::port("immutable.push", &[v_classFormControl.clone(), crate::lit!("is-invalid")], "classFormControl.push")?;
        }
        if truthy(&{ let t = V::Bool(truthy(&v_showValidity)); if truthy(&t) { not(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_errors, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_errors) } }) { V::Undef } else { member(&v_errors, &crate::lit!("size"))? })))) } else { t } }) {
            v_port_12 = adapters::port("immutable.push", &[v_classForm.clone(), crate::lit!("was-validated")], "classForm.push")?;
        }
        v_port_13 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_port_14 = adapters::port("framework.element", &[declared_value(proc_value(p_Required_Required, vec![], "Required"), p_Required_Required as ProcFn), obj(vec![("required", v_required.clone())])], "")?;
        v_port_15 = adapters::port("framework.element", &[crate::lit!("label"), obj(vec![("className", crate::lit!("form-label d-block"))]), v_port_13.clone(), v_port_14.clone()], "")?;
        v_port_16 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue, vec![], "OptionsCheckValue"), p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue as ProcFn), obj(vec![("required", v_required.clone()), ("classForm", string_join(&v_classForm, &crate::lit!(" "))?), ("classLabel", string_join(&v_classLabel, &crate::lit!(" "))?), ("classFormControl", string_join(&v_classFormControl, &crate::lit!(" "))?), ("oneOfValues", v_oneOfVal.clone()), ("value", v_value.clone()), ("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone()), ("keysToName", v_keysToName.clone()), ("onChange", v_onChange.clone())])], "")?;
        v_port_17 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
        v_port_18 = adapters::port("framework.element", &[crate::lit!("div"), V::Null, v_port_15.clone(), v_port_16.clone(), v_port_17.clone()], "")?;
        return Ok(v_port_18.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// OptionsRadio (packages/ds-bootstrap/src/Widgets/OptionsRadio/OptionsRadio.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsRadio/OptionsRadio.tsx:43#OptionsRadio
pub fn p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_enumVal: V = V::Undef;
    let mut v_classForm: V = V::Undef;
    let mut v_classLabel: V = V::Undef;
    let mut v_classFormControl: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("keysToName"))?;
    v_keysToName = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_9.clone();
    v_port_10 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("enum")], "schema.get")?;
    v_enumVal = v_port_10.clone();
    if truthy(&not(&V::Bool(truthy(&v_enumVal)))) {
        return Ok(V::Null);
    } else {
        v_classForm = arr(vec![crate::lit!("form-check")]);
        v_classLabel = arr(vec![crate::lit!("form-check-label")]);
        v_classFormControl = arr(vec![crate::lit!("form-check-input")]);
        if truthy(&{ let t = V::Bool(truthy(&v_showValidity)); if truthy(&t) { V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_errors, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_errors) } }) { V::Undef } else { member(&v_errors, &crate::lit!("size"))? }))) } else { t } }) {
            v_port_11 = adapters::port("immutable.push", &[v_classFormControl.clone(), crate::lit!("is-invalid")], "classFormControl.push")?;
        }
        if truthy(&{ let t = V::Bool(truthy(&v_showValidity)); if truthy(&t) { not(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_errors, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_errors) } }) { V::Undef } else { member(&v_errors, &crate::lit!("size"))? })))) } else { t } }) {
            v_port_12 = adapters::port("immutable.push", &[v_classForm.clone(), crate::lit!("was-validated")], "classForm.push")?;
        }
        v_port_13 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_port_14 = adapters::port("framework.element", &[declared_value(proc_value(p_Required_Required, vec![], "Required"), p_Required_Required as ProcFn), obj(vec![("required", v_required.clone())])], "")?;
        v_port_15 = adapters::port("framework.element", &[crate::lit!("label"), obj(vec![("className", crate::lit!("form-label d-block"))]), v_port_13.clone(), v_port_14.clone()], "")?;
        if truthy(&V::Bool(truthy(&v_enumVal))) {
            v_port_16 = adapters::port("immutable.map", &[v_enumVal.clone(), proc_value(p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_193, vec![v_classForm.clone(), v_classLabel.clone(), v_required.clone(), v_classFormControl.clone(), v_value.clone(), v_onChange.clone(), v_keysToName.clone(), v_storeKeys.clone(), v_schema.clone()], "")], "enumVal.map")?;
            v_port_17 = adapters::port("immutable.valueSeq", &[v_port_16.clone()], "")?;
            v_t_18 = v_port_17.clone();
        } else {
            v_t_18 = V::Null;
        }
        v_port_19 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
        v_port_20 = adapters::port("framework.element", &[crate::lit!("div"), V::Null, v_port_15.clone(), v_t_18.clone(), v_port_19.clone()], "")?;
        return Ok(v_port_20.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Select (packages/ds-bootstrap/src/Widgets/Select/Select.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/Select.tsx:11#Select
pub fn p_ds_bootstrap_src_Widgets_Select_Select_Select(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_enum_val: V = V::Undef;
    let mut v_r_12: V = V::Undef;
    let mut v_check_13: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_t: V = V::Undef;
    let mut v_classForm: V = V::Undef;
    let mut v_classFormParent: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_currentValue: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_called_22: V = V::Undef;
    let mut v_prop_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_t_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("keysToName"))?;
    v_keysToName = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_9.clone();
    v_port_10 = adapters::port("react.useId", &[], "React.useId")?;
    v_uid = v_port_10.clone();
    v_port_11 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("enum")], "schema.get")?;
    v_enum_val = v_port_11.clone();
    v_r_12 = p_UIMeta_useUIMeta(&[], &[])?;
    v_check_13 = destructure(&v_r_12, &crate::lit!("t"), &V::Null)?;
    v_part_14 = member(&v_r_12, &crate::lit!("t"))?;
    v_t = v_part_14.clone();
    if truthy(&not(&V::Bool(truthy(&v_enum_val)))) {
        return Ok(V::Null);
    } else if truthy(&not(&V::Bool(truthy(&v_schema)))) {
        return Ok(V::Null);
    } else {
        v_classForm = arr(vec![crate::lit!("form-select")]);
        v_classFormParent = arr(vec![crate::lit!("")]);
        if truthy(&{ let t = V::Bool(truthy(&v_showValidity)); if truthy(&t) { V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_errors, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_errors) } }) { V::Undef } else { member(&v_errors, &crate::lit!("size"))? }))) } else { t } }) {
            v_port_15 = adapters::port("immutable.push", &[v_classForm.clone(), crate::lit!("is-invalid")], "classForm.push")?;
        }
        if truthy(&{ let t = V::Bool(truthy(&v_showValidity)); if truthy(&t) { not(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_errors, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_errors) } }) { V::Undef } else { member(&v_errors, &crate::lit!("size"))? })))) } else { t } }) {
            v_port_16 = adapters::port("immutable.push", &[v_classForm.clone(), crate::lit!("was-validated")], "classForm.push")?;
        }
        if truthy(&not(&is_undefined(&v_value))) {
            v_t_18 = v_value.clone();
        } else {
            v_port_17 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("default")], "schema.get")?;
            v_t_18 = (if truthy(&V::Bool(truthy(&v_port_17))) { v_port_17.clone() } else { crate::lit!("") });
        }
        v_currentValue = v_t_18.clone();
        v_port_19 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
        v_port_20 = adapters::port("framework.element", &[declared_value(proc_value(p_Required_Required, vec![], "Required"), p_Required_Required as ProcFn), obj(vec![("required", v_required.clone())])], "")?;
        v_port_21 = adapters::port("framework.element", &[crate::lit!("label"), obj(vec![("className", crate::lit!("form-label")), ("htmlFor", add(&crate::lit!("uis-"), &v_uid)?)]), v_port_19.clone(), v_port_20.clone()], "")?;
        if truthy(&{ let t = V::Bool(strict_eq(&v_keysToName, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_keysToName) } }) {
            v_called_22 = V::Undef;
        } else {
            v_called_22 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
        }
        v_prop_23 = proc_value(p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], "");
        if truthy(&V::Bool(truthy(&v_enum_val))) {
            v_port_24 = adapters::port("immutable.map", &[v_enum_val.clone(), proc_value(p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195, vec![v_t.clone(), v_schema.clone()], "")], "enum_val.map")?;
            v_port_25 = adapters::port("immutable.valueSeq", &[v_port_24.clone()], "")?;
            v_t_26 = v_port_25.clone();
        } else {
            v_t_26 = V::Null;
        }
        v_port_27 = adapters::port("framework.element", &[crate::lit!("select"), obj(vec![("id", add(&crate::lit!("uis-"), &v_uid)?), ("value", v_currentValue.clone()), ("className", string_join(&v_classForm, &crate::lit!(" "))?), ("name", v_called_22.clone()), ("onChange", v_prop_23.clone())]), v_t_26.clone()], "")?;
        v_port_28 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
        v_port_29 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("className", string_join(&v_classFormParent, &crate::lit!(" "))?)]), v_port_21.clone(), v_port_27.clone(), v_port_28.clone()], "")?;
        return Ok(v_port_29.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SelectMulti (made once)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/SelectMulti.tsx:13#SelectMulti (made once)
pub fn p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196, vec![], "")])?;
        v_r_2 = p_extractValue_extractValue(&[], &[v_r_1.clone()])?;
        let _ = put(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SimpleList (made once)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/SimpleList/SimpleList.tsx:13#SimpleList (made once)
pub fn p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value"))?);
    } else {
        v_r_1 = p_memo_memo(&[], &[proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197, vec![], "")])?;
        v_r_2 = p_extractValue_extractValue(&[], &[v_r_1.clone()])?;
        let _ = put(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// convertStringToNumber (packages/ds-bootstrap/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/TextField/TextField.tsx:19#convertStringToNumber
pub fn p_ds_bootstrap_src_Widgets_TextField_TextField_convertStringToNumber(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let v_type = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&V::Bool(strict_eq(v_type, &crate::lit!("number")))) {
        v_port_1 = adapters::port("js.isNaN", &[(match (v_value,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) * 1.0_f64)), _ => arith("mul", v_value, &n(1.0_f64))? })], "isNaN")?;
        if truthy(&V::Bool(truthy(&v_port_1))) {
            v_port_2 = adapters::port("js.console.error", &[crate::lit!("Invalid Type: input not a number in")], "console.error")?;
            return Ok(V::Undef);
        } else {
            return Ok((if truthy(&V::Bool(strict_eq(v_value, &crate::lit!("")))) { crate::lit!("") } else { (match (v_value,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) * 1.0_f64)), _ => arith("mul", v_value, &n(1.0_f64))? }) }));
        }
    } else {
        return Ok((*v_value).clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StringRenderer (packages/ds-bootstrap/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/TextField/TextField.tsx:30#StringRenderer
pub fn p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_multiline: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_rows: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    let mut v_format: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_Renderer: V = V::Undef;
    let mut v_classFormGroup: V = V::Undef;
    let mut v_classFormControl: V = V::Undef;
    let mut v_called_15: V = V::Undef;
    let mut v_called_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_inputPropsFromSchema: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_called_21: V = V::Undef;
    let mut v_prop_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("multiline"))?;
    if truthy(&is_undefined(&v_part_4)) {
        v_part_4 = V::Bool(false);
    }
    v_multiline = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("keysToName"))?;
    v_keysToName = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("type"))?;
    v_type = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("rows"))?;
    v_rows = v_part_12.clone();
    v_called_13 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("format")], false, false, "schema.get")?;
    v_format = v_called_13.clone();
    v_port_14 = adapters::port("react.useId", &[], "React.useId")?;
    v_uid = v_port_14.clone();
    v_Renderer = crate::lit!("input");
    if truthy(&V::Bool(truthy(&v_multiline))) {
        v_Renderer = crate::lit!("textarea");
    }
    v_classFormGroup = arr(vec![]);
    v_classFormControl = arr(vec![crate::lit!("form-control")]);
    if truthy(&{ let t = V::Bool(truthy(&v_showValidity)); if truthy(&t) { V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_errors, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_errors) } }) { V::Undef } else { member(&v_errors, &crate::lit!("size"))? }))) } else { t } }) {
        v_called_15 = method_call(&v_classFormControl, &crate::lit!("push"), &[crate::lit!("is-invalid")], false, false, "classFormControl.push")?;
    }
    if truthy(&{ let t = V::Bool(truthy(&v_showValidity)); if truthy(&t) { not(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_errors, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_errors) } }) { V::Undef } else { member(&v_errors, &crate::lit!("size"))? })))) } else { t } }) {
        v_called_16 = method_call(&v_classFormGroup, &crate::lit!("push"), &[crate::lit!("was-validated")], false, false, "classFormGroup.push")?;
    }
    v_port_17 = adapters::port("react.useMemo", &[proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_198, vec![v_schema.clone()], ""), arr(vec![v_schema.clone()])], "useMemo")?;
    v_inputPropsFromSchema = v_port_17.clone();
    v_port_18 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
    v_port_19 = adapters::port("framework.element", &[declared_value(proc_value(p_Required_Required, vec![], "Required"), p_Required_Required as ProcFn), obj(vec![("required", v_required.clone())])], "")?;
    v_port_20 = adapters::port("framework.element", &[crate::lit!("label"), obj(vec![("className", crate::lit!("form-label")), ("htmlFor", add(&crate::lit!("uis-"), &v_uid)?)]), v_port_18.clone(), v_port_19.clone()], "")?;
    if truthy(&{ let t = V::Bool(strict_eq(&v_keysToName, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_keysToName) } }) {
        v_called_21 = V::Undef;
    } else {
        v_called_21 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
    }
    v_prop_22 = proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], "");
    v_port_23 = adapters::port("framework.element", &[v_Renderer.clone(), merge_maps(&arr(vec![obj(vec![("id", add(&crate::lit!("uis-"), &v_uid)?), ("className", string_join(&v_classFormControl, &crate::lit!(" "))?), ("type", (if truthy(&V::Bool(truthy(&v_format))) { v_format.clone() } else { v_type.clone() })), ("required", v_required.clone()), ("rows", v_rows.clone()), ("name", v_called_21.clone())]), v_inputPropsFromSchema.clone(), obj(vec![("value", (if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_value), &crate::lit!("string"))); if truthy(&t) { t } else { V::Bool(strict_eq(&type_of(&v_value), &crate::lit!("number"))) } }) { v_value.clone() } else { crate::lit!("") })), ("onChange", v_prop_22.clone())])]))?], "")?;
    v_port_24 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_25 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("className", string_join(&v_classFormGroup, &crate::lit!(" "))?)]), v_port_20.clone(), v_port_23.clone(), v_port_24.clone()], "")?;
    return Ok(v_port_25.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberRenderer (packages/ds-bootstrap/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/TextField/TextField.tsx:92#NumberRenderer
pub fn p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema")])], "")?;
    v_props = v_port_3.clone();
    v_port_4 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer as ProcFn), merge_maps(&arr(vec![v_props.clone(), obj(vec![("schema", v_schema.clone()), ("type", crate::lit!("number"))])]))?], "")?;
    return Ok(v_port_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TextRenderer (packages/ds-bootstrap/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/TextField/TextField.tsx:82#TextRenderer
pub fn p_ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema")])], "")?;
    v_props = v_port_3.clone();
    v_called_4 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("rows")])], false, false, "schema.getIn")?;
    v_port_5 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer as ProcFn), merge_maps(&arr(vec![v_props.clone(), obj(vec![("schema", v_schema.clone()), ("rows", v_called_4.clone()), ("multiline", V::Bool(true))])]))?], "")?;
    return Ok(v_port_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// MyFallbackComponent (packages/ds-bootstrap/src/Binding/Components/Components.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Binding/Components/Components.tsx:6#MyFallbackComponent
pub fn p_ds_bootstrap_src_Binding_Components_Components_MyFallbackComponent(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_widget: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("type"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("type"))?;
    v_type = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("widget"))?;
    v_widget = v_part_3.clone();
    v_port_4 = adapters::port("framework.element", &[crate::lit!("strong"), V::Null, crate::lit!("System Error in Widget!")], "")?;
    v_port_5 = adapters::port("framework.element", &[crate::lit!("p"), V::Null, v_port_4.clone()], "")?;
    v_port_6 = adapters::port("framework.element", &[crate::lit!("strong"), V::Null, crate::lit!("Type:")], "")?;
    v_port_7 = adapters::port("framework.element", &[crate::lit!("p"), V::Null, v_port_6.clone(), crate::lit!(" "), v_type.clone()], "")?;
    v_port_8 = adapters::port("framework.element", &[crate::lit!("strong"), V::Null, crate::lit!("Widget:")], "")?;
    v_port_9 = adapters::port("framework.element", &[crate::lit!("p"), V::Null, v_port_8.clone(), crate::lit!(" "), v_widget.clone()], "")?;
    v_port_10 = adapters::port("framework.element", &[crate::lit!("div"), V::Null, v_port_5.clone(), v_port_7.clone(), v_port_9.clone()], "")?;
    return Ok(v_port_10.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_191 (packages/ds-bootstrap/src/Component/LocaleHelperText/LocaleHelperText.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/LocaleHelperText/LocaleHelperText.tsx:30#ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_191
pub fn p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_191(bound: &[V], args: &[V]) -> R {
    let mut v_err = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_i = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_err.clone(), crate::lit!("error")], "err.get")?;
    v_port_2 = adapters::port("immutable.get", &[v_err.clone(), crate::lit!("error")], "err.get")?;
    v_port_3 = adapters::port("immutable.get", &[v_err.clone(), crate::lit!("context")], "err.get")?;
    v_port_4 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText, vec![], "LocaleHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText as ProcFn), obj(vec![("key", add(&add(&v_port_1, &crate::lit!("."))?, &v_i)?), ("schema", v_schema.clone()), ("text", add(&crate::lit!("error."), &v_port_2)?), ("context", v_port_3.clone()), ("className", crate::lit!("invalid-feedback"))])], "")?;
    return Ok(v_port_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// BaseIcon (packages/ds-bootstrap/src/Component/Icons/Icons.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/Icons/Icons.tsx:13#BaseIcon
pub fn p_Icons_BaseIcon(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_onClick: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_label: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_iconName: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_check_7: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_t: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_btnScale: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("onClick"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("onClick"))?;
    v_onClick = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("label"))?;
    v_label = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("iconName"))?;
    v_iconName = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("btnSize"))?;
    v_btnSize = v_part_5.clone();
    v_r_6 = p_UIMeta_useUIMeta(&[], &[])?;
    v_check_7 = destructure(&v_r_6, &crate::lit!("t"), &V::Null)?;
    v_part_8 = member(&v_r_6, &crate::lit!("t"))?;
    v_t = v_part_8.clone();
    v_port_9 = adapters::port("react.useEffect", &[proc_value(p_Icons_BaseIcon_lambda_291, vec![], ""), arr(vec![])], "React.useEffect")?;
    v_btnScale = V::Undef;
    if truthy(&V::Bool(strict_eq(&v_btnSize, &crate::lit!("small")))) {
        v_btnScale = n(0.5_f64);
    } else if truthy(&V::Bool(strict_eq(&v_btnSize, &crate::lit!("big")))) {
        v_btnScale = n(2.0_f64);
    } else if truthy(&V::Bool(strict_eq(&v_btnSize, &crate::lit!("medium")))) {
        v_btnScale = n(1.0_f64);
    } else {
        v_btnScale = n(1.0_f64);
    }
    v_called_10 = call_text(&v_t, &[v_label.clone()], "t")?;
    v_port_11 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", v_iconName.clone())])], "")?;
    v_port_12 = adapters::port("framework.element", &[crate::lit!("button"), obj(vec![("type", crate::lit!("button")), ("className", string_join(&arr(vec![crate::lit!("btn")]), &crate::lit!(" "))?), ("style", obj(vec![("transform", add(&add(&add(&add(&crate::lit!("scale("), &v_btnScale)?, &crate::lit!(", "))?, &v_btnScale)?, &crate::lit!(")"))?)])), ("data-toggle", crate::lit!("tooltip")), ("data-placement", crate::lit!("right")), ("title", v_called_10.clone()), ("onClick", v_onClick.clone())]), v_port_11.clone()], "")?;
    return Ok(v_port_12.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_192 (packages/ds-bootstrap/src/Widgets/OptionsBoolean/OptionsBoolean.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsBoolean/OptionsBoolean.tsx:34#ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_192
pub fn p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_192(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_field_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_field_2 = proc_value(p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_192_lambda_292, vec![], "updater");
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// OptionsCheckValue (packages/ds-bootstrap/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:35#OptionsCheckValue
pub fn p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_oneOfValues: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_classLabel: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_classFormControl: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_classForm: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("oneOfValues"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("oneOfValues"))?;
    v_oneOfValues = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("keysToName"))?;
    v_keysToName = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("classLabel"))?;
    v_classLabel = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("classFormControl"))?;
    v_classFormControl = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("classForm"))?;
    v_classForm = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_11.clone();
    if truthy(&V::Bool(truthy(&v_oneOfValues))) {
        v_port_12 = adapters::port("immutable.map", &[v_oneOfValues.clone(), proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293, vec![v_value.clone(), v_classForm.clone(), v_classLabel.clone(), v_classFormControl.clone(), v_storeKeys.clone(), v_keysToName.clone(), v_onChange.clone(), v_schema.clone(), v_required.clone()], "")], "oneOfValues.map")?;
        v_port_13 = adapters::port("immutable.valueSeq", &[v_port_12.clone()], "")?;
        v_t_14 = v_port_13.clone();
    } else {
        v_t_14 = V::Null;
    }
    return Ok(v_t_14.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_193 (packages/ds-bootstrap/src/Widgets/OptionsRadio/OptionsRadio.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsRadio/OptionsRadio.tsx:62#ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_193
pub fn p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_193(bound: &[V], args: &[V]) -> R {
    let mut v_enum_name = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_classForm = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_classLabel = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_required = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_classFormControl = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_value = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 4) };
    let mut v_onChange = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 5) };
    let mut v_keysToName = if bound.is_empty() { arg(args, 7) } else { bound_arg(bound, 6) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 8) } else { bound_arg(bound, 7) };
    let mut v_schema = if bound.is_empty() { arg(args, 9) } else { bound_arg(bound, 8) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("t")], "schema.get")?;
    v_port_2 = adapters::port("immutable.insert", &[v_storeKeys.clone(), n(0.0_f64), crate::lit!("widget")], "storeKeys.insert")?;
    v_port_3 = adapters::port("immutable.List", &[arr(vec![crate::lit!("enum"), v_enum_name.clone()])], "List")?;
    v_port_4 = adapters::port("immutable.concat", &[v_port_2.clone(), v_port_3.clone()], "")?;
    v_port_5 = adapters::port("immutable.join", &[v_port_4.clone(), crate::lit!(".")], "")?;
    v_port_6 = adapters::port("immutable.List", &[arr(vec![crate::lit!("enum"), v_enum_name.clone()])], "List")?;
    v_port_7 = adapters::port("immutable.Map", &[obj(vec![("relative", v_port_6.clone())])], "Map")?;
    v_port_8 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("ttEnum")], "schema.get")?;
    v_r_9 = p_beautify_beautifyKey(&[], &[v_enum_name.clone(), v_port_8.clone()])?;
    v_port_10 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("schema", v_port_1.clone()), ("text", v_port_5.clone()), ("context", v_port_7.clone()), ("fallback", v_r_9.clone())])], "")?;
    v_port_11 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput, vec![], "RadioInput"), p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput as ProcFn), obj(vec![("key", v_enum_name.clone()), ("classForm", v_classForm.clone()), ("enumName", v_enum_name.clone()), ("classLabel", v_classLabel.clone()), ("required", v_required.clone()), ("classFormControl", v_classFormControl.clone()), ("value", v_value.clone()), ("onChange", v_onChange.clone()), ("keysToName", v_keysToName.clone()), ("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone()), ("label", v_port_10.clone())])], "")?;
    return Ok(v_port_11.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194 (packages/ds-bootstrap/src/Widgets/Select/Select.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/Select.tsx:38#ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194
pub fn p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_onChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_target: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_target = member(&v_e, &crate::lit!("target"))?;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", proc_value(p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194_lambda_294, vec![v_target.clone()], "updater")), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195 (packages/ds-bootstrap/src/Widgets/Select/Select.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/Select.tsx:51#ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195
pub fn p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195(bound: &[V], args: &[V]) -> R {
    let mut v_enum_name = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_t = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_s: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_Translated: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_s = add(&v_enum_name, &crate::lit!(""))?;
    v_port_2 = adapters::port("immutable.List", &[arr(vec![crate::lit!("enum"), v_s.clone()])], "List")?;
    v_port_3 = adapters::port("immutable.Map", &[obj(vec![("relative", v_port_2.clone())])], "Map")?;
    v_port_4 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("t")], "schema.get")?;
    v_called_1 = call_text(&v_t, &[v_s.clone(), v_port_3.clone(), v_port_4.clone()], "t")?;
    v_Translated = v_called_1.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_Translated), &crate::lit!("string"))); if truthy(&t) { t } else { V::Bool(strict_eq(&type_of(&v_Translated), &crate::lit!("number"))) } }) {
        v_t_7 = v_Translated.clone();
    } else {
        v_port_5 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("ttEnum")], "schema.get")?;
        v_r_6 = p_beautify_beautifyKey(&[], &[v_s.clone(), v_port_5.clone()])?;
        v_t_7 = v_r_6.clone();
    }
    v_port_8 = adapters::port("framework.element", &[crate::lit!("option"), obj(vec![("key", v_enum_name.clone()), ("value", v_enum_name.clone())]), v_t_7.clone()], "")?;
    return Ok(v_port_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196 (packages/ds-bootstrap/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/SelectMulti.tsx:13#ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196
pub fn p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_r_11: V = V::Undef;
    let mut v_check_12: V = V::Undef;
    let mut v_part_13: V = V::Undef;
    let mut v_t: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_oneOfValues: V = V::Undef;
    let mut v_classForm: V = V::Undef;
    let mut v_classFormParent: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_t_23: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_currentValue: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_called_28: V = V::Undef;
    let mut v_prop_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_t_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("keysToName"))?;
    v_keysToName = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_9.clone();
    v_port_10 = adapters::port("react.useId", &[], "React.useId")?;
    v_uid = v_port_10.clone();
    v_r_11 = p_UIMeta_useUIMeta(&[], &[])?;
    v_check_12 = destructure(&v_r_11, &crate::lit!("t"), &V::Null)?;
    v_part_13 = member(&v_r_11, &crate::lit!("t"))?;
    v_t = v_part_13.clone();
    if truthy(&not(&V::Bool(truthy(&v_schema)))) {
        return Ok(V::Null);
    } else {
        v_port_14 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("oneOf")])], "schema.getIn")?;
        v_oneOfValues = v_port_14.clone();
        if truthy(&not(&V::Bool(truthy(&v_oneOfValues)))) {
            return Ok(V::Null);
        } else {
            v_classForm = arr(vec![crate::lit!("form-select")]);
            v_classFormParent = arr(vec![]);
            if truthy(&{ let t = V::Bool(truthy(&v_showValidity)); if truthy(&t) { V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_errors, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_errors) } }) { V::Undef } else { member(&v_errors, &crate::lit!("size"))? }))) } else { t } }) {
                v_port_15 = adapters::port("immutable.push", &[v_classForm.clone(), crate::lit!("is-invalid")], "classForm.push")?;
            }
            if truthy(&{ let t = V::Bool(truthy(&v_showValidity)); if truthy(&t) { not(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_errors, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_errors) } }) { V::Undef } else { member(&v_errors, &crate::lit!("size"))? })))) } else { t } }) {
                v_port_16 = adapters::port("immutable.push", &[v_classForm.clone(), crate::lit!("was-validated")], "classForm.push")?;
            }
            v_port_17 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
            if truthy(&V::Bool(truthy(&v_port_17))) {
                v_t_23 = v_value.clone();
            } else {
                v_port_18 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("default")], "schema.get")?;
                if truthy(&V::Bool(truthy(&v_port_18))) {
                    v_port_19 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("default")], "schema.get")?;
                    v_port_20 = adapters::port("immutable.List", &[v_port_19.clone()], "List")?;
                    v_t_22 = v_port_20.clone();
                } else {
                    v_port_21 = adapters::port("immutable.List", &[arr(vec![])], "List")?;
                    v_t_22 = v_port_21.clone();
                }
                v_t_23 = v_t_22.clone();
            }
            v_currentValue = v_t_23.clone();
            v_port_24 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
            v_port_25 = adapters::port("framework.element", &[declared_value(proc_value(p_Required_Required, vec![], "Required"), p_Required_Required as ProcFn), obj(vec![("required", v_required.clone())])], "")?;
            v_port_26 = adapters::port("framework.element", &[crate::lit!("label"), obj(vec![("className", crate::lit!("form-label")), ("htmlFor", add(&crate::lit!("uis-"), &v_uid)?)]), v_port_24.clone(), v_port_25.clone()], "")?;
            v_port_27 = adapters::port("immutable.toArray", &[v_currentValue.clone()], "currentValue.toArray")?;
            if truthy(&{ let t = V::Bool(strict_eq(&v_keysToName, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_keysToName) } }) {
                v_called_28 = V::Undef;
            } else {
                v_called_28 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
            }
            v_prop_29 = proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], "");
            v_port_30 = adapters::port("immutable.List.isList", &[v_oneOfValues.clone()], "List.isList")?;
            if truthy(&V::Bool(truthy(&v_port_30))) {
                v_port_31 = adapters::port("immutable.map", &[v_oneOfValues.clone(), proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_296, vec![v_t.clone()], "")], "oneOfValues.map")?;
                v_port_32 = adapters::port("immutable.valueSeq", &[v_port_31.clone()], "")?;
                v_t_33 = v_port_32.clone();
            } else {
                v_t_33 = V::Null;
            }
            v_port_34 = adapters::port("framework.element", &[crate::lit!("select"), obj(vec![("id", add(&crate::lit!("uis-"), &v_uid)?), ("value", v_port_27.clone()), ("className", string_join(&v_classForm, &crate::lit!(" "))?), ("multiple", V::Bool(true)), ("name", v_called_28.clone()), ("onChange", v_prop_29.clone())]), v_t_33.clone()], "")?;
            v_port_35 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
            v_port_36 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("className", string_join(&v_classFormParent, &crate::lit!(" "))?)]), v_port_26.clone(), v_port_34.clone(), v_port_35.clone()], "")?;
            return Ok(v_port_36.clone());
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197 (packages/ds-bootstrap/src/Widgets/SimpleList/SimpleList.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/SimpleList/SimpleList.tsx:13#ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197
pub fn p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_prop_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_8.clone();
    v_port_9 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnSize")])], "schema.getIn")?;
    v_btnSize = (if truthy(&V::Bool(truthy(&v_port_9))) { v_port_9.clone() } else { crate::lit!("small") });
    v_port_10 = adapters::port("react.value.Fragment", &[], "")?;
    v_port_11 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())])], "")?;
    v_port_12 = adapters::port("framework.element", &[declared_value(proc_value(p_Required_Required, vec![], "Required"), p_Required_Required as ProcFn), obj(vec![("required", v_required.clone())])], "")?;
    v_port_13 = adapters::port("framework.element", &[crate::lit!("p"), obj(vec![("className", crate::lit!("form-label"))]), v_port_11.clone(), v_port_12.clone()], "")?;
    v_port_14 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
    if truthy(&V::Bool(truthy(&v_port_14))) {
        v_port_15 = adapters::port("immutable.map", &[v_value.clone(), proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297, vec![v_showValidity.clone(), v_storeKeys.clone(), v_schema.clone(), v_btnSize.clone(), v_onChange.clone(), v_required.clone()], "")], "value.map")?;
        v_port_16 = adapters::port("immutable.valueSeq", &[v_port_15.clone()], "")?;
        v_t_17 = v_port_16.clone();
    } else {
        v_t_17 = V::Null;
    }
    v_prop_18 = proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_298, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], "");
    v_port_19 = adapters::port("framework.element", &[declared_value(proc_value(p_Icons_IconPlus, vec![], "IconPlus"), p_Icons_IconPlus as ProcFn), obj(vec![("btnSize", v_btnSize.clone()), ("onClick", v_prop_18.clone())])], "")?;
    v_port_20 = adapters::port("framework.element", &[crate::lit!("div"), V::Null, v_port_19.clone()], "")?;
    v_port_21 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("className", crate::lit!("d-flex flex-column row-gap-3"))]), v_t_17.clone(), v_port_20.clone()], "")?;
    v_port_22 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_23 = adapters::port("framework.element", &[v_port_10.clone(), V::Null, v_port_13.clone(), v_port_21.clone(), v_port_22.clone()], "")?;
    return Ok(v_port_23.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_198 (packages/ds-bootstrap/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/TextField/TextField.tsx:48#ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_198
pub fn p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_198(bound: &[V], args: &[V]) -> R {
    let mut v_schema = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_schemaRulesToNative_schemaRulesToNative(&[], &[v_schema.clone()])?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199 (packages/ds-bootstrap/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/TextField/TextField.tsx:64#ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199
pub fn p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_onChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_val: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_val = member(&member(&v_e, &crate::lit!("target"))?, &crate::lit!("value"))?;
    v_called_2 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("type")], false, false, "schema.get")?;
    v_r_3 = p_ds_bootstrap_src_Widgets_TextField_TextField_convertStringToNumber(&[], &[v_val.clone(), v_called_2.clone()])?;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj(vec![("value", v_r_3.clone())])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Icons_BaseIcon_lambda_291 (packages/ds-bootstrap/src/Component/Icons/Icons.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/Icons/Icons.tsx:16#Icons_BaseIcon_lambda_291
pub fn p_Icons_BaseIcon_lambda_291(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    v_port_1 = adapters::port("js.global.window", &[], "")?;
    v_called_2 = method_call(&v_port_1, &crate::lit!("$"), &[crate::lit!("[data-toggle=\"tooltip\"]")], false, false, "window.$")?;
    if truthy(&{ let t = V::Bool(strict_eq(&member(&v_called_2, &crate::lit!("tooltip"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_called_2, &crate::lit!("tooltip"))?) } }) {
        v_called_3 = V::Undef;
    } else {
        v_called_3 = method_call(&v_called_2, &crate::lit!("tooltip"), &[], false, true, "")?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_192_lambda_292 (packages/ds-bootstrap/src/Widgets/OptionsBoolean/OptionsBoolean.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsBoolean/OptionsBoolean.tsx:39#ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_192_lambda_292
pub fn p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_192_lambda_292(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeValue: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("value"))?;
    v_storeValue = v_part_2.clone();
    return Ok(obj(vec![("value", not(&V::Bool(truthy(&v_storeValue))))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293 (packages/ds-bootstrap/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:37#ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293
pub fn p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293(bound: &[V], args: &[V]) -> R {
    let mut v_oneOfSchema = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_classForm = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_classLabel = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_classFormControl = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 4) };
    let mut v_keysToName = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 5) };
    let mut v_onChange = if bound.is_empty() { arg(args, 7) } else { bound_arg(bound, 6) };
    let mut v_schema = if bound.is_empty() { arg(args, 8) } else { bound_arg(bound, 7) };
    let mut v_required = if bound.is_empty() { arg(args, 9) } else { bound_arg(bound, 8) };
    let mut v_port_1: V = V::Undef;
    let mut v_oneOfVal: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_isActive: V = V::Undef;
    let mut v_prop_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_r_13: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("const")], "oneOfSchema.get")?;
    v_oneOfVal = v_port_1.clone();
    v_r_2 = p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_checkActive(&[], &[v_value.clone(), v_oneOfVal.clone()])?;
    v_isActive = v_r_2.clone();
    v_prop_3 = proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293_lambda_358, vec![v_onChange.clone(), v_storeKeys.clone(), v_oneOfVal.clone(), v_schema.clone(), v_required.clone()], "");
    v_port_4 = adapters::port("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("t")], "oneOfSchema.get")?;
    v_port_5 = adapters::port("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("title")], "oneOfSchema.get")?;
    v_t_7 = v_port_5.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_7)))) {
        v_port_6 = adapters::port("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("const")], "oneOfSchema.get")?;
        v_t_7 = v_port_6.clone();
    }
    v_port_8 = adapters::port("immutable.List", &[arr(vec![crate::lit!("title")])], "List")?;
    v_port_9 = adapters::port("immutable.Map", &[obj(vec![("relative", v_port_8.clone())])], "Map")?;
    v_port_10 = adapters::port("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("title")], "oneOfSchema.get")?;
    v_t_14 = v_port_10.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_14)))) {
        v_port_11 = adapters::port("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("const")], "oneOfSchema.get")?;
        v_port_12 = adapters::port("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("tt")], "oneOfSchema.get")?;
        v_r_13 = p_beautify_beautifyKey(&[], &[v_port_11.clone(), v_port_12.clone()])?;
        v_t_14 = v_r_13.clone();
    }
    v_port_15 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("schema", v_port_4.clone()), ("text", v_t_7.clone()), ("context", v_port_9.clone()), ("fallback", v_t_14.clone())])], "")?;
    v_port_16 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput, vec![], "CheckInput"), p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput as ProcFn), obj(vec![("key", v_oneOfVal.clone()), ("checked", v_isActive.clone()), ("classForm", v_classForm.clone()), ("classLabel", v_classLabel.clone()), ("classFormControl", v_classFormControl.clone()), ("currentValue", v_isActive.clone()), ("storeKeys", v_storeKeys.clone()), ("keysToName", v_keysToName.clone()), ("onChange", v_prop_3.clone()), ("label", v_port_15.clone())])], "")?;
    return Ok(v_port_16.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// RadioInput (packages/ds-bootstrap/src/Widgets/OptionsRadio/OptionsRadio.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsRadio/OptionsRadio.tsx:10#RadioInput
pub fn p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_classForm: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_enumName: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_classLabel: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_classFormControl: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_label: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_called_14: V = V::Undef;
    let mut v_prop_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("classForm"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("classForm"))?;
    v_classForm = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("enumName"))?;
    v_enumName = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("classLabel"))?;
    v_classLabel = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("classFormControl"))?;
    v_classFormControl = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("keysToName"))?;
    v_keysToName = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("label"))?;
    v_label = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_12.clone();
    v_port_13 = adapters::port("react.useId", &[], "React.useId")?;
    v_uid = v_port_13.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_keysToName, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_keysToName) } }) {
        v_called_14 = V::Undef;
    } else {
        v_called_14 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
    }
    v_prop_15 = proc_value(p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput_lambda_359, vec![v_onChange.clone(), v_storeKeys.clone(), v_enumName.clone(), v_schema.clone(), v_required.clone()], "");
    v_port_16 = adapters::port("framework.element", &[crate::lit!("input"), obj(vec![("required", v_required.clone()), ("id", add(&crate::lit!("uis-"), &v_uid)?), ("type", crate::lit!("radio")), ("className", string_join(&v_classFormControl, &crate::lit!(" "))?), ("checked", V::Bool(strict_eq(&v_enumName, &v_value))), ("name", v_called_14.clone()), ("onChange", v_prop_15.clone())])], "")?;
    v_port_17 = adapters::port("framework.element", &[crate::lit!("label"), obj(vec![("className", string_join(&v_classLabel, &crate::lit!(" "))?), ("htmlFor", add(&crate::lit!("uis-"), &v_uid)?)]), v_label.clone()], "")?;
    v_port_18 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("className", string_join(&v_classForm, &crate::lit!(" "))?)]), v_port_16.clone(), v_port_17.clone()], "")?;
    return Ok(v_port_18.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194_lambda_294 (packages/ds-bootstrap/src/Widgets/Select/Select.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/Select.tsx:44#ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194_lambda_294
pub fn p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194_lambda_294(bound: &[V], args: &[V]) -> R {
    let mut v_target = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok(obj(vec![("value", member(&v_target, &crate::lit!("value"))?)]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295 (packages/ds-bootstrap/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/SelectMulti.tsx:43#ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295
pub fn p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_onChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_target: V = V::Undef;
    let mut v_field_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_target = member(&v_e, &crate::lit!("target"))?;
    v_field_2 = proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360, vec![v_target.clone()], "updater");
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_296 (packages/ds-bootstrap/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/SelectMulti.tsx:57#ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_296
pub fn p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_296(bound: &[V], args: &[V]) -> R {
    let mut v_oneOfSchema = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_t = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_oneOfVal: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_Translated: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    v_port_1 = adapters::port("immutable.isImmutable", &[v_oneOfSchema.clone()], "isImmutable")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1)))) {
        return Ok(V::Null);
    } else {
        v_port_2 = adapters::port("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("const")], "oneOfSchema.get")?;
        v_oneOfVal = add(&v_port_2, &crate::lit!(""))?;
        v_port_4 = adapters::port("immutable.List", &[arr(vec![crate::lit!("title")])], "List")?;
        v_port_5 = adapters::port("immutable.Map", &[obj(vec![("relative", v_port_4.clone())])], "Map")?;
        v_port_6 = adapters::port("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("t")], "oneOfSchema.get")?;
        v_called_3 = call_text(&v_t, &[v_oneOfVal.clone(), v_port_5.clone(), v_port_6.clone()], "t")?;
        v_Translated = v_called_3.clone();
        if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_Translated), &crate::lit!("string"))); if truthy(&t) { t } else { V::Bool(strict_eq(&type_of(&v_Translated), &crate::lit!("number"))) } }) {
            v_t_9 = v_Translated.clone();
        } else {
            v_port_7 = adapters::port("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("tt")], "oneOfSchema.get")?;
            v_r_8 = p_beautify_beautifyKey(&[], &[v_oneOfVal.clone(), v_port_7.clone()])?;
            v_t_9 = v_r_8.clone();
        }
        v_port_10 = adapters::port("framework.element", &[crate::lit!("option"), obj(vec![("key", v_oneOfVal.clone()), ("value", v_oneOfVal.clone())]), v_t_9.clone()], "")?;
        return Ok(v_port_10.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297 (packages/ds-bootstrap/src/Widgets/SimpleList/SimpleList.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/SimpleList/SimpleList.tsx:27#ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297
pub fn p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297(bound: &[V], args: &[V]) -> R {
    let mut v__val = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_i = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_showValidity = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_btnSize = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_onChange = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 4) };
    let mut v_required = if bound.is_empty() { arg(args, 7) } else { bound_arg(bound, 5) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_prop_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_port_1 = adapters::port("immutable.push", &[v_storeKeys.clone(), v_i.clone()], "storeKeys.push")?;
    v_port_2 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema.get")?;
    v_port_3 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), obj(vec![("showValidity", v_showValidity.clone()), ("storeKeys", v_port_1.clone()), ("parentSchema", v_schema.clone()), ("schema", v_port_2.clone()), ("noGrid", V::Bool(true))])], "")?;
    v_port_4 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("className", crate::lit!("flex-grow-1"))]), v_port_3.clone()], "")?;
    v_prop_5 = proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297_lambda_361, vec![v_onChange.clone(), v_storeKeys.clone(), v_i.clone(), v_schema.clone(), v_required.clone()], "");
    v_port_6 = adapters::port("framework.element", &[declared_value(proc_value(p_Icons_IconMinus, vec![], "IconMinus"), p_Icons_IconMinus as ProcFn), obj(vec![("btnSize", v_btnSize.clone()), ("onClick", v_prop_5.clone())])], "")?;
    v_port_7 = adapters::port("framework.element", &[crate::lit!("div"), V::Null, v_port_6.clone()], "")?;
    v_port_8 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("key", v_i.clone()), ("className", crate::lit!("d-flex align-items-center"))]), v_port_4.clone(), v_port_7.clone()], "")?;
    return Ok(v_port_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_298 (packages/ds-bootstrap/src/Widgets/SimpleList/SimpleList.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/SimpleList/SimpleList.tsx:62#ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_298
pub fn p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_298(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_field_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_field_2 = proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_298_lambda_362, vec![], "updater");
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// checkActive (packages/ds-bootstrap/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:32#checkActive
pub fn p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_checkActive(bound: &[V], args: &[V]) -> R {
    let v_list = args.get(0).unwrap_or(&V::Undef);
    let v_name = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    v_t_2 = (if truthy(&V::Bool(truthy(v_list))) { member(v_list, &crate::lit!("contains"))? } else { (*v_list).clone() });
    if truthy(&V::Bool(truthy(&v_t_2))) {
        v_port_1 = adapters::port("immutable.contains", &[(*v_list).clone(), (*v_name).clone()], "list.contains")?;
        v_t_2 = not(&is_undefined(&v_port_1));
    }
    if truthy(&V::Bool(truthy(&v_t_2))) {
        v_port_3 = adapters::port("immutable.contains", &[(*v_list).clone(), (*v_name).clone()], "list.contains")?;
        v_t_4 = v_port_3.clone();
    } else {
        v_t_4 = V::Bool(false);
    }
    return Ok(v_t_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// CheckInput (packages/ds-bootstrap/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:11#CheckInput
pub fn p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_checked: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_label: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_classForm: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_classLabel: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_classFormControl: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_called_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("checked"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("checked"))?;
    v_checked = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("label"))?;
    v_label = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("keysToName"))?;
    v_keysToName = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("classForm"))?;
    v_classForm = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("classLabel"))?;
    v_classLabel = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("classFormControl"))?;
    v_classFormControl = v_part_10.clone();
    v_port_11 = adapters::port("react.useId", &[], "React.useId")?;
    v_uid = v_port_11.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_keysToName, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_keysToName) } }) {
        v_called_12 = V::Undef;
    } else {
        v_called_12 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
    }
    v_port_13 = adapters::port("framework.element", &[crate::lit!("input"), obj(vec![("id", add(&crate::lit!("uis-"), &v_uid)?), ("type", crate::lit!("checkbox")), ("className", v_classFormControl.clone()), ("value", v_value.clone()), ("checked", v_checked.clone()), ("onChange", v_onChange.clone()), ("name", v_called_12.clone())])], "")?;
    v_port_14 = adapters::port("framework.element", &[crate::lit!("label"), obj(vec![("className", v_classLabel.clone()), ("htmlFor", add(&crate::lit!("uis-"), &v_uid)?)]), v_label.clone()], "")?;
    v_port_15 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("className", v_classForm.clone())]), v_port_13.clone(), v_port_14.clone()], "")?;
    return Ok(v_port_15.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293_lambda_358 (packages/ds-bootstrap/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:50#ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293_lambda_358
pub fn p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293_lambda_358(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_oneOfVal = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_field_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_field_2 = proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293_lambda_358_lambda_383, vec![v_oneOfVal.clone()], "updater");
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput_lambda_359 (packages/ds-bootstrap/src/Widgets/OptionsRadio/OptionsRadio.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsRadio/OptionsRadio.tsx:23#ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput_lambda_359
pub fn p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput_lambda_359(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_enumName = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj(vec![("value", v_enumName.clone())])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360 (packages/ds-bootstrap/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/SelectMulti.tsx:49#ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360
pub fn p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360(bound: &[V], args: &[V]) -> R {
    let mut v_target = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    v_port_1 = adapters::port("js.items", &[member(&v_target, &crate::lit!("options"))?], "target.options")?;
    v_port_2 = adapters::port("immutable.filter", &[v_port_1.clone(), proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360_lambda_384, vec![], "")], "")?;
    v_port_3 = adapters::port("immutable.map", &[v_port_2.clone(), proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360_lambda_385, vec![], "")], "")?;
    v_port_4 = adapters::port("immutable.List", &[v_port_3.clone()], "List")?;
    v_r_5 = p_sortScalarList_sortScalarList(&[], &[v_port_4.clone()])?;
    return Ok(obj(vec![("value", v_r_5.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297_lambda_361 (packages/ds-bootstrap/src/Widgets/SimpleList/SimpleList.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/SimpleList/SimpleList.tsx:46#ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297_lambda_361
pub fn p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297_lambda_361(bound: &[V], args: &[V]) -> R {
    let mut v_onChange = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_i = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 4) };
    let mut v_field_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_field_2 = proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297_lambda_361_lambda_386, vec![v_i.clone()], "updater");
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_298_lambda_362 (packages/ds-bootstrap/src/Widgets/SimpleList/SimpleList.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/SimpleList/SimpleList.tsx:67#ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_298_lambda_362
pub fn p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_298_lambda_362(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_storeValue: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("value"))?;
    if truthy(&is_undefined(&v_part_2)) {
        v_port_3 = adapters::port("immutable.List", &[], "List")?;
        v_part_2 = v_port_3.clone();
    }
    v_storeValue = v_part_2.clone();
    v_port_4 = adapters::port("immutable.push", &[v_storeValue.clone(), crate::lit!("")], "storeValue.push")?;
    return Ok(obj(vec![("value", v_port_4.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293_lambda_358_lambda_383 (packages/ds-bootstrap/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:55#ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293_lambda_358_lambda_383
pub fn p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293_lambda_358_lambda_383(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_oneOfVal = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_val: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("value"))?;
    if truthy(&is_undefined(&v_part_2)) {
        v_port_3 = adapters::port("immutable.List", &[], "List")?;
        v_part_2 = v_port_3.clone();
    }
    v_val = v_part_2.clone();
    v_r_4 = p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_checkActive(&[], &[v_val.clone(), v_oneOfVal.clone()])?;
    if truthy(&V::Bool(truthy(&v_r_4))) {
        v_port_5 = adapters::port("immutable.indexOf", &[v_val.clone(), v_oneOfVal.clone()], "val.indexOf")?;
        v_port_6 = adapters::port("immutable.delete", &[v_val.clone(), v_port_5.clone()], "val.delete")?;
        v_t_8 = v_port_6.clone();
    } else {
        v_port_7 = adapters::port("immutable.push", &[v_val.clone(), v_oneOfVal.clone()], "val.push")?;
        v_t_8 = v_port_7.clone();
    }
    v_r_9 = p_sortScalarList_sortScalarList(&[], &[v_t_8.clone()])?;
    return Ok(obj(vec![("value", v_r_9.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360_lambda_384 (packages/ds-bootstrap/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/SelectMulti.tsx:50#ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360_lambda_384
pub fn p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360_lambda_384(bound: &[V], args: &[V]) -> R {
    let v_o = args.get(0).unwrap_or(&V::Undef);
    return Ok(member(v_o, &crate::lit!("selected"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360_lambda_385 (packages/ds-bootstrap/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/SelectMulti.tsx:50#ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360_lambda_385
pub fn p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360_lambda_385(bound: &[V], args: &[V]) -> R {
    let v_o = args.get(0).unwrap_or(&V::Undef);
    return Ok(member(v_o, &crate::lit!("value"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297_lambda_361_lambda_386 (packages/ds-bootstrap/src/Widgets/SimpleList/SimpleList.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/SimpleList/SimpleList.tsx:51#ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297_lambda_361_lambda_386
pub fn p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297_lambda_361_lambda_386(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_i = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeValue: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(&v_arg_0, &crate::lit!("value"))?;
    v_storeValue = v_part_2.clone();
    v_port_3 = adapters::port("immutable.splice", &[v_storeValue.clone(), v_i.clone(), n(1.0_f64)], "storeValue.splice")?;
    return Ok(obj(vec![("value", v_port_3.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "ds_bootstrap_src_GridContainer_GridContainer_GridContainer" => Some((p_ds_bootstrap_src_GridContainer_GridContainer_GridContainer as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Binding_Components_Components_bindingComponents_value" => Some((p_ds_bootstrap_src_Binding_Components_Components_bindingComponents_value as ProcFn, &[])),
        "ds_bootstrap_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value" => Some((p_ds_bootstrap_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value as ProcFn, &[])),
        "ds_bootstrap_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value" => Some((p_ds_bootstrap_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value as ProcFn, &[])),
        "ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText" => Some((p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText" => Some((p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn, &["arg_0"])),
        "Icons_IconPlus" => Some((p_Icons_IconPlus as ProcFn, &["arg_0"])),
        "Icons_IconMinus" => Some((p_Icons_IconMinus as ProcFn, &["arg_0"])),
        "Required_Required" => Some((p_Required_Required as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Grid_Grid_getGridClasses" => Some((p_ds_bootstrap_src_Grid_Grid_getGridClasses as ProcFn, &["schema"])),
        "ds_bootstrap_src_Grid_Grid_SchemaGridHandler" => Some((p_ds_bootstrap_src_Grid_Grid_SchemaGridHandler as ProcFn, &["props"])),
        "ds_bootstrap_src_Grid_Grid_SchemaGridItem" => Some((p_ds_bootstrap_src_Grid_Grid_SchemaGridItem as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Grid_Grid_GroupRenderer" => Some((p_ds_bootstrap_src_Grid_Grid_GroupRenderer as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer" => Some((p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck" => Some((p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio" => Some((p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_Select_Select_Select" => Some((p_ds_bootstrap_src_Widgets_Select_Select_Select as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value" => Some((p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value as ProcFn, &[])),
        "ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value" => Some((p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value as ProcFn, &[])),
        "ds_bootstrap_src_Widgets_TextField_TextField_convertStringToNumber" => Some((p_ds_bootstrap_src_Widgets_TextField_TextField_convertStringToNumber as ProcFn, &["value", "type"])),
        "ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer" => Some((p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer" => Some((p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer" => Some((p_ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Binding_Components_Components_MyFallbackComponent" => Some((p_ds_bootstrap_src_Binding_Components_Components_MyFallbackComponent as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_191" => Some((p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_191 as ProcFn, &["err", "i", "schema"])),
        "Icons_BaseIcon" => Some((p_Icons_BaseIcon as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_192" => Some((p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_192 as ProcFn, &["onChange", "storeKeys", "schema", "required"])),
        "ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue" => Some((p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_193" => Some((p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_193 as ProcFn, &["enum_name", "classForm", "classLabel", "required", "classFormControl", "value", "onChange", "keysToName", "storeKeys", "schema"])),
        "ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194" => Some((p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194 as ProcFn, &["e", "onChange", "storeKeys", "schema", "required"])),
        "ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195" => Some((p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195 as ProcFn, &["enum_name", "t", "schema"])),
        "ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196" => Some((p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196 as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197" => Some((p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197 as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_198" => Some((p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_198 as ProcFn, &["schema"])),
        "ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199" => Some((p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199 as ProcFn, &["e", "onChange", "storeKeys", "schema", "required"])),
        "Icons_BaseIcon_lambda_291" => Some((p_Icons_BaseIcon_lambda_291 as ProcFn, &[])),
        "ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_192_lambda_292" => Some((p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_192_lambda_292 as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293" => Some((p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293 as ProcFn, &["oneOfSchema", "value", "classForm", "classLabel", "classFormControl", "storeKeys", "keysToName", "onChange", "schema", "required"])),
        "ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput" => Some((p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194_lambda_294" => Some((p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194_lambda_294 as ProcFn, &["target"])),
        "ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295" => Some((p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295 as ProcFn, &["e", "onChange", "storeKeys", "schema", "required"])),
        "ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_296" => Some((p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_296 as ProcFn, &["oneOfSchema", "t"])),
        "ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297" => Some((p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297 as ProcFn, &["_val", "i", "showValidity", "storeKeys", "schema", "btnSize", "onChange", "required"])),
        "ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_298" => Some((p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_298 as ProcFn, &["onChange", "storeKeys", "schema", "required"])),
        "ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_checkActive" => Some((p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_checkActive as ProcFn, &["list", "name"])),
        "ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput" => Some((p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293_lambda_358" => Some((p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293_lambda_358 as ProcFn, &["onChange", "storeKeys", "oneOfVal", "schema", "required"])),
        "ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput_lambda_359" => Some((p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput_lambda_359 as ProcFn, &["onChange", "storeKeys", "enumName", "schema", "required"])),
        "ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360" => Some((p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360 as ProcFn, &["target"])),
        "ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297_lambda_361" => Some((p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297_lambda_361 as ProcFn, &["onChange", "storeKeys", "i", "schema", "required"])),
        "ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_298_lambda_362" => Some((p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_298_lambda_362 as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293_lambda_358_lambda_383" => Some((p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293_lambda_358_lambda_383 as ProcFn, &["arg_0", "oneOfVal"])),
        "ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360_lambda_384" => Some((p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360_lambda_384 as ProcFn, &["o"])),
        "ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360_lambda_385" => Some((p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360_lambda_385 as ProcFn, &["o"])),
        "ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297_lambda_361_lambda_386" => Some((p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297_lambda_361_lambda_386 as ProcFn, &["arg_0", "i"])),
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
