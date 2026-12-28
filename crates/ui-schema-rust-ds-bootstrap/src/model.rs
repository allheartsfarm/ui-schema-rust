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
    let mut v_className: V = V::Undef;
    let mut v_children: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("className"), &V::Null)?;
    v_className = (member(v_arg_0, &crate::lit!("className"))?);
    v_children = (member(v_arg_0, &crate::lit!("children"))?);
    return Ok((adapters::element(crate::lit!("div"), &[("className", (adapters::port("clsx.clsx", &[crate::lit!("row"), crate::lit!("d-flex"), crate::lit!("flex-wrap"), crate::lit!("row-gap-2"), v_className.clone()], "clsx")?))], &[v_children.clone()], "")?));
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
        let _ = put(&v_app, &crate::lit!("ds_bootstrap_src_Binding_Components_Components_bindingComponents_value"), obj_lit(vec![("ErrorFallback", declared_value(proc_value(p_ds_bootstrap_src_Binding_Components_Components_MyFallbackComponent, vec![], "MyFallbackComponent"), p_ds_bootstrap_src_Binding_Components_Components_MyFallbackComponent as ProcFn)), ("WidgetRenderer", declared_value(proc_value(p_WidgetRenderer_WidgetRenderer, vec![], "WidgetRenderer"), p_WidgetRenderer_WidgetRenderer as ProcFn)), ("GroupRenderer", declared_value(proc_value(p_ds_bootstrap_src_Grid_Grid_GroupRenderer, vec![], "GroupRenderer"), p_ds_bootstrap_src_Grid_Grid_GroupRenderer as ProcFn))])).map(|_| V::Null)?;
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
        let _ = put(&v_app, &crate::lit!("ds_bootstrap_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value"), obj_lit(vec![("string", declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer as ProcFn)), ("boolean", declared_value(proc_value(p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer, vec![], "BoolRenderer"), p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer as ProcFn)), ("number", declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer, vec![], "NumberRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer as ProcFn)), ("integer", declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer, vec![], "NumberRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer as ProcFn)), ("integer+number", declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer, vec![], "NumberRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer as ProcFn)), ("object", declared_value(proc_value(p_ObjectRenderer_ObjectRendererBase, vec![], "ObjectRendererBase"), p_ObjectRenderer_ObjectRendererBase as ProcFn))])).map(|_| V::Null)?;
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
        let _ = put(&v_app, &crate::lit!("ds_bootstrap_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value"), obj_lit(vec![("Text", declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer, vec![], "TextRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer as ProcFn)), ("SimpleList", v_value_1.clone()), ("OptionsCheck", declared_value(proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck, vec![], "OptionsCheck"), p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck as ProcFn)), ("OptionsRadio", declared_value(proc_value(p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio, vec![], "OptionsRadio"), p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio as ProcFn)), ("Select", declared_value(proc_value(p_ds_bootstrap_src_Widgets_Select_Select_Select, vec![], "Select"), p_ds_bootstrap_src_Widgets_Select_Select_Select as ProcFn)), ("SelectMulti", v_value_2.clone())])).map(|_| V::Null)?;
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
    let mut v_text: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_context: V = V::Undef;
    let mut v_className: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("text"), &V::Null)?;
    v_text = (member(v_arg_0, &crate::lit!("text"))?);
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    v_context = (member(v_arg_0, &crate::lit!("context"))?);
    v_className = (member(v_arg_0, &crate::lit!("className"))?);
    if (truthy(&v_context)) {
        v_port_6 = adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("type")], "schema.get")?;
        v_port_7 = adapters::lib_method("immutable.set", &[v_context.clone(), crate::lit!("type"), v_port_6.clone()], "context.set")?;
        v_port_8 = adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("widget")], "schema.get")?;
        v_t_10 = (adapters::lib_method("immutable.set", &[v_port_7.clone(), crate::lit!("widget"), v_port_8.clone()], "")?);
    } else {
        v_t_10 = V::Undef;
    }
    v_port_11 = adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", v_text.clone()), ("context", v_t_10.clone())], &[], "")?;
    return Ok((adapters::element(crate::lit!("div"), &[("className", v_className.clone())], &[v_port_11.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidityHelperText (packages/ds-bootstrap/src/Component/LocaleHelperText/LocaleHelperText.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/LocaleHelperText/LocaleHelperText.tsx:28#ValidityHelperText
pub fn p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("showValidity"), &V::Null)?;
    v_showValidity = (member(v_arg_0, &crate::lit!("showValidity"))?);
    v_errors = (member(v_arg_0, &crate::lit!("errors"))?);
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    if (truthy(&(if (truthy(&v_showValidity)) { (if ((strict_eq(&v_errors, &V::Null)) || matches!(v_errors, V::Undef)) { V::Undef } else { member_lit(&v_errors, "size")? }) } else { v_showValidity.clone() }))) {
        v_t_7 = (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_errors.clone(), proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_191, vec![v_schema.clone()], "")], "errors.map")?)], "")?);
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
    let mut v_onClick: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("onClick"), &V::Null)?;
    v_onClick = (member(v_arg_0, &crate::lit!("onClick"))?);
    v_btnSize = (member(v_arg_0, &crate::lit!("btnSize"))?);
    return Ok((adapters::element(declared_value(proc_value(p_Icons_BaseIcon, vec![], "BaseIcon"), p_Icons_BaseIcon as ProcFn), &[("label", crate::lit!("labels.add")), ("iconName", crate::lit!("icons.Plus")), ("onClick", v_onClick.clone()), ("btnSize", v_btnSize.clone())], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// IconMinus (packages/ds-bootstrap/src/Component/Icons/Icons.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/Icons/Icons.tsx:49#IconMinus
pub fn p_Icons_IconMinus(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_onClick: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("onClick"), &V::Null)?;
    v_onClick = (member(v_arg_0, &crate::lit!("onClick"))?);
    v_btnSize = (member(v_arg_0, &crate::lit!("btnSize"))?);
    return Ok((adapters::element(declared_value(proc_value(p_Icons_BaseIcon, vec![], "BaseIcon"), p_Icons_BaseIcon as ProcFn), &[("label", crate::lit!("labels.remove")), ("iconName", crate::lit!("icons.Minus")), ("onClick", v_onClick.clone()), ("btnSize", v_btnSize.clone())], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Required (packages/ds-bootstrap/src/Component/Required/Required.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/Required/Required.tsx:2#Required
pub fn p_Required_Required(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("required"), &V::Null)?;
    if (truthy(&((member(v_arg_0, &crate::lit!("required"))?)))) {
        v_t_4 = (adapters::element(crate::lit!("span"), &[("className", crate::lit!("text-nowrap")), ("aria-hidden", crate::lit!("true"))], &[crate::lit!(" *")], "")?);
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
    let mut vl_classNameArray: Vec<V> = Vec::new();
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_2: V = V::Undef;
    let mut v_view: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_called_14: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_called_18: V = V::Undef;
    let mut v_t_21: V = V::Undef;
    let mut v_called_22: V = V::Undef;
    if (truthy(v_schema)) {
        v_t_2 = (adapters::lib_method("immutable.getIn", &[(*v_schema).clone(), arr(vec![crate::lit!("view")])], "schema.getIn")?);
    } else {
        v_t_2 = V::Undef;
    }
    v_view = v_t_2.clone();
    v_t_4 = v_view.clone();
    if (truthy(&v_t_4)) {
        v_t_4 = (adapters::lib_method("immutable.get", &[v_view.clone(), crate::lit!("sizeXs")], "view.get")?);
    }
    if (truthy(&v_t_4)) {
        vl_classNameArray.push(add(&crate::lit!("col-"), &(adapters::lib_method("immutable.get", &[v_view.clone(), crate::lit!("sizeXs")], "view.get")?))?);
    } else {
        vl_classNameArray.push(crate::lit!("col-12"));
    }
    v_t_9 = v_view.clone();
    if (truthy(&v_t_9)) {
        v_t_9 = (adapters::lib_method("immutable.get", &[v_view.clone(), crate::lit!("sizeSm")], "view.get")?);
    }
    if (truthy(&v_t_9)) {
        vl_classNameArray.push(add(&crate::lit!("col-sm-"), &(adapters::lib_method("immutable.get", &[v_view.clone(), crate::lit!("sizeSm")], "view.get")?))?);
    }
    v_t_13 = v_view.clone();
    if (truthy(&v_t_13)) {
        v_t_13 = (adapters::lib_method("immutable.get", &[v_view.clone(), crate::lit!("sizeMd")], "view.get")?);
    }
    if (truthy(&v_t_13)) {
        vl_classNameArray.push(add(&crate::lit!("col-md-"), &(adapters::lib_method("immutable.get", &[v_view.clone(), crate::lit!("sizeMd")], "view.get")?))?);
    }
    v_t_17 = v_view.clone();
    if (truthy(&v_t_17)) {
        v_t_17 = (adapters::lib_method("immutable.get", &[v_view.clone(), crate::lit!("sizeLg")], "view.get")?);
    }
    if (truthy(&v_t_17)) {
        vl_classNameArray.push(add(&crate::lit!("col-lg-"), &(adapters::lib_method("immutable.get", &[v_view.clone(), crate::lit!("sizeLg")], "view.get")?))?);
    }
    v_t_21 = v_view.clone();
    if (truthy(&v_t_21)) {
        v_t_21 = (adapters::lib_method("immutable.get", &[v_view.clone(), crate::lit!("sizeXl")], "view.get")?);
    }
    if (truthy(&v_t_21)) {
        vl_classNameArray.push(add(&crate::lit!("col-xl-"), &(adapters::lib_method("immutable.get", &[v_view.clone(), crate::lit!("sizeXl")], "view.get")?))?);
    }
    return Ok(arr(std::mem::take(&mut vl_classNameArray)));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaGridHandler (packages/ds-bootstrap/src/Grid/Grid.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Grid/Grid.tsx:43#SchemaGridHandler
pub fn p_ds_bootstrap_src_Grid_Grid_SchemaGridHandler(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_noGrid: V = V::Undef;
    let mut v_Next: V = V::Undef;
    let mut v_isVirtual: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    v_check_1 = destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?;
    v_schema = (member(v_props, &crate::lit!("schema"))?);
    v_noGrid = (member(v_props, &crate::lit!("noGrid"))?);
    v_Next = (member(v_props, &crate::lit!("Next"))?);
    v_isVirtual = (member(v_props, &crate::lit!("isVirtual"))?);
    v_t_7 = (if (truthy(&v_noGrid)) { v_noGrid.clone() } else { v_isVirtual.clone() });
    if !(truthy(&v_t_7)) {
        v_t_7 = (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("noGrid")])], "schema.getIn")?);
    }
    if (truthy(&v_t_7)) {
        return Ok((adapters::port("framework.element", &[member_lit(&v_Next, "Component")?, merge_list(&[(*v_props).clone()])?], "")?));
    } else {
        v_port_9 = adapters::port("framework.element", &[member_lit(&v_Next, "Component")?, merge_list(&[(*v_props).clone()])?], "")?;
        return Ok((adapters::element(declared_value(proc_value(p_ds_bootstrap_src_Grid_Grid_SchemaGridItem, vec![], "SchemaGridItem"), p_ds_bootstrap_src_Grid_Grid_SchemaGridItem as ProcFn), &[("schema", v_schema.clone())], &[v_port_9.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaGridItem (packages/ds-bootstrap/src/Grid/Grid.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Grid/Grid.tsx:30#SchemaGridItem
pub fn p_ds_bootstrap_src_Grid_Grid_SchemaGridItem(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_children: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("children"), &V::Null)?;
    v_children = (member(v_arg_0, &crate::lit!("children"))?);
    return Ok((adapters::element(crate::lit!("div"), &[("className", string_join(&(p_ds_bootstrap_src_Grid_Grid_getGridClasses(&[], &[((member(v_arg_0, &crate::lit!("schema"))?))])?), &crate::lit!(" "))?)], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// GroupRenderer (packages/ds-bootstrap/src/Grid/Grid.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Grid/Grid.tsx:38#GroupRenderer
pub fn p_ds_bootstrap_src_Grid_Grid_GroupRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_children: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("children"), &V::Null)?;
    v_children = (member(v_arg_0, &crate::lit!("children"))?);
    return Ok((adapters::element(crate::lit!("div"), &[("className", (adapters::port("clsx.clsx", &[crate::lit!("row"), crate::lit!("d-flex"), crate::lit!("row-gap-2"), crate::lit!("flex-wrap")], "clsx")?))], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// BoolRenderer (packages/ds-bootstrap/src/Widgets/OptionsBoolean/OptionsBoolean.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsBoolean/OptionsBoolean.tsx:11#BoolRenderer
pub fn p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_schema: V = V::Undef;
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
    v_check_1 = destructure(v_arg_0, &crate::lit!("showValidity"), &V::Null)?;
    v_showValidity = (member(v_arg_0, &crate::lit!("showValidity"))?);
    v_required = (member(v_arg_0, &crate::lit!("required"))?);
    v_errors = (member(v_arg_0, &crate::lit!("errors"))?);
    v_value = (member(v_arg_0, &crate::lit!("value"))?);
    v_keysToName = (member(v_arg_0, &crate::lit!("keysToName"))?);
    v_storeKeys = (member(v_arg_0, &crate::lit!("storeKeys"))?);
    v_onChange = (member(v_arg_0, &crate::lit!("onChange"))?);
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    v_id = (adapters::port("react.useId", &[], "React.useId")?);
    v_classForm = arr(vec![crate::lit!("form-check"), crate::lit!("form-switch")]);
    v_classLabel = arr(vec![crate::lit!("form-check-label")]);
    v_classFormControl = arr(vec![crate::lit!("form-check-input")]);
    if ((truthy(&v_showValidity)) && (truthy(&(if ((strict_eq(&v_errors, &V::Null)) || matches!(v_errors, V::Undef)) { V::Undef } else { member_lit(&v_errors, "size")? })))) {
        v_called_11 = method_call(&v_classFormControl, &crate::lit!("push"), &[crate::lit!("is-invalid")], false, false, "classFormControl.push")?;
    }
    if ((truthy(&v_showValidity)) && !(truthy(&(if ((strict_eq(&v_errors, &V::Null)) || matches!(v_errors, V::Undef)) { V::Undef } else { member_lit(&v_errors, "size")? })))) {
        v_called_12 = method_call(&v_classForm, &crate::lit!("push"), &[crate::lit!("was-validated")], false, false, "classForm.push")?;
    }
    v_currentChecked = not(&not(&V::Bool(truthy(&v_value))));
    if ((strict_eq(&v_keysToName, &V::Null)) || matches!(v_keysToName, V::Undef)) {
        v_called_13 = V::Undef;
    } else {
        v_called_13 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
    }
    v_prop_14 = proc_value(p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_192, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], "");
    v_port_15 = adapters::element(crate::lit!("input"), &[("type", crate::lit!("checkbox")), ("className", string_join(&v_classFormControl, &crate::lit!(" "))?), ("id", add(&crate::lit!("uis-"), &v_id)?), ("role", crate::lit!("switch")), ("checked", v_currentChecked.clone()), ("required", v_required.clone()), ("name", v_called_13.clone()), ("onChange", v_prop_14.clone())], &[], "")?;
    v_port_16 = adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?;
    v_port_17 = adapters::element(declared_value(proc_value(p_Required_Required, vec![], "Required"), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?;
    v_port_18 = adapters::element(crate::lit!("label"), &[("className", string_join(&v_classLabel, &crate::lit!(" "))?), ("htmlFor", add(&crate::lit!("uis-"), &v_id)?)], &[v_port_16.clone(), v_port_17.clone()], "")?;
    v_port_19 = adapters::element(declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?;
    return Ok((adapters::element(crate::lit!("div"), &[("className", string_join(&v_classForm, &crate::lit!(" "))?)], &[v_port_15.clone(), v_port_18.clone(), v_port_19.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// OptionsCheck (packages/ds-bootstrap/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:75#OptionsCheck
pub fn p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_required: V = V::Undef;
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
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    v_storeKeys = (member(v_arg_0, &crate::lit!("storeKeys"))?);
    v_showValidity = (member(v_arg_0, &crate::lit!("showValidity"))?);
    v_keysToName = (member(v_arg_0, &crate::lit!("keysToName"))?);
    v_onChange = (member(v_arg_0, &crate::lit!("onChange"))?);
    v_value = (member(v_arg_0, &crate::lit!("value"))?);
    v_errors = (member(v_arg_0, &crate::lit!("errors"))?);
    v_required = (member(v_arg_0, &crate::lit!("required"))?);
    v_oneOfVal = (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("oneOf")])], "schema.getIn")?);
    if !(truthy(&v_oneOfVal)) {
        return Ok(V::Null);
    } else {
        v_classForm = arr(vec![crate::lit!("form-check")]);
        v_classLabel = arr(vec![crate::lit!("form-check-label")]);
        v_classFormControl = arr(vec![crate::lit!("form-check-input")]);
        if ((truthy(&v_showValidity)) && (truthy(&(if ((strict_eq(&v_errors, &V::Null)) || matches!(v_errors, V::Undef)) { V::Undef } else { member_lit(&v_errors, "size")? })))) {
            v_port_11 = adapters::lib_method("immutable.push", &[v_classFormControl.clone(), crate::lit!("is-invalid")], "classFormControl.push")?;
        }
        if ((truthy(&v_showValidity)) && !(truthy(&(if ((strict_eq(&v_errors, &V::Null)) || matches!(v_errors, V::Undef)) { V::Undef } else { member_lit(&v_errors, "size")? })))) {
            v_port_12 = adapters::lib_method("immutable.push", &[v_classForm.clone(), crate::lit!("was-validated")], "classForm.push")?;
        }
        v_port_13 = adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?;
        v_port_14 = adapters::element(declared_value(proc_value(p_Required_Required, vec![], "Required"), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?;
        v_port_15 = adapters::element(crate::lit!("label"), &[("className", crate::lit!("form-label d-block"))], &[v_port_13.clone(), v_port_14.clone()], "")?;
        v_port_16 = adapters::element(declared_value(proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue, vec![], "OptionsCheckValue"), p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue as ProcFn), &[("required", v_required.clone()), ("classForm", string_join(&v_classForm, &crate::lit!(" "))?), ("classLabel", string_join(&v_classLabel, &crate::lit!(" "))?), ("classFormControl", string_join(&v_classFormControl, &crate::lit!(" "))?), ("oneOfValues", v_oneOfVal.clone()), ("value", v_value.clone()), ("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone()), ("keysToName", v_keysToName.clone()), ("onChange", v_onChange.clone())], &[], "")?;
        v_port_17 = adapters::element(declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?;
        return Ok((adapters::port("framework.element", &[crate::lit!("div"), V::Null, v_port_15.clone(), v_port_16.clone(), v_port_17.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// OptionsRadio (packages/ds-bootstrap/src/Widgets/OptionsRadio/OptionsRadio.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsRadio/OptionsRadio.tsx:43#OptionsRadio
pub fn p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_enumVal: V = V::Undef;
    let mut v_classForm: V = V::Undef;
    let mut v_classLabel: V = V::Undef;
    let mut v_classFormControl: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    v_value = (member(v_arg_0, &crate::lit!("value"))?);
    v_onChange = (member(v_arg_0, &crate::lit!("onChange"))?);
    v_keysToName = (member(v_arg_0, &crate::lit!("keysToName"))?);
    v_storeKeys = (member(v_arg_0, &crate::lit!("storeKeys"))?);
    v_showValidity = (member(v_arg_0, &crate::lit!("showValidity"))?);
    v_required = (member(v_arg_0, &crate::lit!("required"))?);
    v_errors = (member(v_arg_0, &crate::lit!("errors"))?);
    v_enumVal = (adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("enum")], "schema.get")?);
    if !(truthy(&v_enumVal)) {
        return Ok(V::Null);
    } else {
        v_classForm = arr(vec![crate::lit!("form-check")]);
        v_classLabel = arr(vec![crate::lit!("form-check-label")]);
        v_classFormControl = arr(vec![crate::lit!("form-check-input")]);
        if ((truthy(&v_showValidity)) && (truthy(&(if ((strict_eq(&v_errors, &V::Null)) || matches!(v_errors, V::Undef)) { V::Undef } else { member_lit(&v_errors, "size")? })))) {
            v_port_11 = adapters::lib_method("immutable.push", &[v_classFormControl.clone(), crate::lit!("is-invalid")], "classFormControl.push")?;
        }
        if ((truthy(&v_showValidity)) && !(truthy(&(if ((strict_eq(&v_errors, &V::Null)) || matches!(v_errors, V::Undef)) { V::Undef } else { member_lit(&v_errors, "size")? })))) {
            v_port_12 = adapters::lib_method("immutable.push", &[v_classForm.clone(), crate::lit!("was-validated")], "classForm.push")?;
        }
        v_port_13 = adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?;
        v_port_14 = adapters::element(declared_value(proc_value(p_Required_Required, vec![], "Required"), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?;
        v_port_15 = adapters::element(crate::lit!("label"), &[("className", crate::lit!("form-label d-block"))], &[v_port_13.clone(), v_port_14.clone()], "")?;
        if (truthy(&v_enumVal)) {
            v_t_18 = (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_enumVal.clone(), proc_value(p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_193, vec![v_classForm.clone(), v_classLabel.clone(), v_required.clone(), v_classFormControl.clone(), v_value.clone(), v_onChange.clone(), v_keysToName.clone(), v_storeKeys.clone(), v_schema.clone()], "")], "enumVal.map")?)], "")?);
        } else {
            v_t_18 = V::Null;
        }
        v_port_19 = adapters::element(declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?;
        return Ok((adapters::port("framework.element", &[crate::lit!("div"), V::Null, v_port_15.clone(), v_t_18.clone(), v_port_19.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Select (packages/ds-bootstrap/src/Widgets/Select/Select.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/Select.tsx:11#Select
pub fn p_ds_bootstrap_src_Widgets_Select_Select_Select(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_enum_val: V = V::Undef;
    let mut v_r_12: V = V::Undef;
    let mut v_check_13: V = V::Undef;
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
    let mut v_t_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    v_storeKeys = (member(v_arg_0, &crate::lit!("storeKeys"))?);
    v_showValidity = (member(v_arg_0, &crate::lit!("showValidity"))?);
    v_keysToName = (member(v_arg_0, &crate::lit!("keysToName"))?);
    v_errors = (member(v_arg_0, &crate::lit!("errors"))?);
    v_value = (member(v_arg_0, &crate::lit!("value"))?);
    v_onChange = (member(v_arg_0, &crate::lit!("onChange"))?);
    v_required = (member(v_arg_0, &crate::lit!("required"))?);
    v_uid = (adapters::port("react.useId", &[], "React.useId")?);
    v_enum_val = (adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("enum")], "schema.get")?);
    v_r_12 = p_UIMeta_useUIMeta(&[], &[])?;
    v_check_13 = destructure(&v_r_12, &crate::lit!("t"), &V::Null)?;
    v_t = (member_lit(&v_r_12, "t")?);
    if !(truthy(&v_enum_val)) {
        return Ok(V::Null);
    } else if !(truthy(&v_schema)) {
        return Ok(V::Null);
    } else {
        v_classForm = arr(vec![crate::lit!("form-select")]);
        v_classFormParent = arr(vec![crate::lit!("")]);
        if ((truthy(&v_showValidity)) && (truthy(&(if ((strict_eq(&v_errors, &V::Null)) || matches!(v_errors, V::Undef)) { V::Undef } else { member_lit(&v_errors, "size")? })))) {
            v_port_15 = adapters::lib_method("immutable.push", &[v_classForm.clone(), crate::lit!("is-invalid")], "classForm.push")?;
        }
        if ((truthy(&v_showValidity)) && !(truthy(&(if ((strict_eq(&v_errors, &V::Null)) || matches!(v_errors, V::Undef)) { V::Undef } else { member_lit(&v_errors, "size")? })))) {
            v_port_16 = adapters::lib_method("immutable.push", &[v_classForm.clone(), crate::lit!("was-validated")], "classForm.push")?;
        }
        if truthy(&not(&is_undefined(&v_value))) {
            v_t_18 = v_value.clone();
        } else {
            v_port_17 = adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("default")], "schema.get")?;
            v_t_18 = (if (truthy(&v_port_17)) { v_port_17.clone() } else { crate::lit!("") });
        }
        v_currentValue = v_t_18.clone();
        v_port_19 = adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?;
        v_port_20 = adapters::element(declared_value(proc_value(p_Required_Required, vec![], "Required"), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?;
        v_port_21 = adapters::element(crate::lit!("label"), &[("className", crate::lit!("form-label")), ("htmlFor", add(&crate::lit!("uis-"), &v_uid)?)], &[v_port_19.clone(), v_port_20.clone()], "")?;
        if ((strict_eq(&v_keysToName, &V::Null)) || matches!(v_keysToName, V::Undef)) {
            v_called_22 = V::Undef;
        } else {
            v_called_22 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
        }
        v_prop_23 = proc_value(p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], "");
        if (truthy(&v_enum_val)) {
            v_t_26 = (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_enum_val.clone(), proc_value(p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195, vec![v_t.clone(), v_schema.clone()], "")], "enum_val.map")?)], "")?);
        } else {
            v_t_26 = V::Null;
        }
        v_port_27 = adapters::element(crate::lit!("select"), &[("id", add(&crate::lit!("uis-"), &v_uid)?), ("value", v_currentValue.clone()), ("className", string_join(&v_classForm, &crate::lit!(" "))?), ("name", v_called_22.clone()), ("onChange", v_prop_23.clone())], &[v_t_26.clone()], "")?;
        v_port_28 = adapters::element(declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?;
        return Ok((adapters::element(crate::lit!("div"), &[("className", string_join(&v_classFormParent, &crate::lit!(" "))?)], &[v_port_21.clone(), v_port_27.clone(), v_port_28.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SelectMulti (made once)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/SelectMulti.tsx:13#SelectMulti (made once)
pub fn p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value"))?);
    } else {
        v_r_2 = p_extractValue_extractValue(&[], &[(p_memo_memo(&[], &[proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196, vec![], "")])?)])?;
        let _ = put(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SimpleList (made once)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/SimpleList/SimpleList.tsx:13#SimpleList (made once)
pub fn p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value"))?);
    } else {
        v_r_2 = p_extractValue_extractValue(&[], &[(p_memo_memo(&[], &[proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197, vec![], "")])?)])?;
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
    let mut v_port_2: V = V::Undef;
    if (strict_eq(v_type, &crate::lit!("number"))) {
        if (truthy(&(adapters::port("js.isNaN", &[(match (v_value,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) * 1.0_f64)), _ => arith("mul", v_value, &n(1.0_f64))? })], "isNaN")?))) {
            v_port_2 = adapters::port("js.console.error", &[crate::lit!("Invalid Type: input not a number in")], "console.error")?;
            return Ok(V::Undef);
        } else {
            return Ok((if (strict_eq(v_value, &crate::lit!(""))) { crate::lit!("") } else { (match (v_value,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) * 1.0_f64)), _ => arith("mul", v_value, &n(1.0_f64))? }) }));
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
    let mut v_schema: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_multiline: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_rows: V = V::Undef;
    let mut v_format: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_Renderer: V = V::Undef;
    let mut v_classFormGroup: V = V::Undef;
    let mut v_classFormControl: V = V::Undef;
    let mut v_called_15: V = V::Undef;
    let mut v_called_16: V = V::Undef;
    let mut v_inputPropsFromSchema: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_called_21: V = V::Undef;
    let mut v_prop_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    v_value = (member(v_arg_0, &crate::lit!("value"))?);
    v_part_4 = member(v_arg_0, &crate::lit!("multiline"))?;
    if matches!(v_part_4, V::Undef) {
        v_part_4 = V::Bool(false);
    }
    v_multiline = v_part_4.clone();
    v_onChange = (member(v_arg_0, &crate::lit!("onChange"))?);
    v_keysToName = (member(v_arg_0, &crate::lit!("keysToName"))?);
    v_storeKeys = (member(v_arg_0, &crate::lit!("storeKeys"))?);
    v_showValidity = (member(v_arg_0, &crate::lit!("showValidity"))?);
    v_required = (member(v_arg_0, &crate::lit!("required"))?);
    v_errors = (member(v_arg_0, &crate::lit!("errors"))?);
    v_type = (member(v_arg_0, &crate::lit!("type"))?);
    v_rows = (member(v_arg_0, &crate::lit!("rows"))?);
    v_format = (method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("format")], false, false, "schema.get")?);
    v_uid = (adapters::port("react.useId", &[], "React.useId")?);
    v_Renderer = crate::lit!("input");
    if (truthy(&v_multiline)) {
        v_Renderer = crate::lit!("textarea");
    }
    v_classFormGroup = arr(vec![]);
    v_classFormControl = arr(vec![crate::lit!("form-control")]);
    if ((truthy(&v_showValidity)) && (truthy(&(if ((strict_eq(&v_errors, &V::Null)) || matches!(v_errors, V::Undef)) { V::Undef } else { member_lit(&v_errors, "size")? })))) {
        v_called_15 = method_call(&v_classFormControl, &crate::lit!("push"), &[crate::lit!("is-invalid")], false, false, "classFormControl.push")?;
    }
    if ((truthy(&v_showValidity)) && !(truthy(&(if ((strict_eq(&v_errors, &V::Null)) || matches!(v_errors, V::Undef)) { V::Undef } else { member_lit(&v_errors, "size")? })))) {
        v_called_16 = method_call(&v_classFormGroup, &crate::lit!("push"), &[crate::lit!("was-validated")], false, false, "classFormGroup.push")?;
    }
    v_inputPropsFromSchema = (adapters::port("react.useMemo", &[proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_198, vec![v_schema.clone()], ""), arr(vec![v_schema.clone()])], "useMemo")?);
    v_port_18 = adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?;
    v_port_19 = adapters::element(declared_value(proc_value(p_Required_Required, vec![], "Required"), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?;
    v_port_20 = adapters::element(crate::lit!("label"), &[("className", crate::lit!("form-label")), ("htmlFor", add(&crate::lit!("uis-"), &v_uid)?)], &[v_port_18.clone(), v_port_19.clone()], "")?;
    if ((strict_eq(&v_keysToName, &V::Null)) || matches!(v_keysToName, V::Undef)) {
        v_called_21 = V::Undef;
    } else {
        v_called_21 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
    }
    v_prop_22 = proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], "");
    v_port_23 = adapters::port("framework.element", &[v_Renderer.clone(), merge_then(&[obj_lit(vec![("id", add(&crate::lit!("uis-"), &v_uid)?), ("className", string_join(&v_classFormControl, &crate::lit!(" "))?), ("type", (if (truthy(&v_format)) { v_format.clone() } else { v_type.clone() })), ("required", v_required.clone()), ("rows", v_rows.clone()), ("name", v_called_21.clone())]), v_inputPropsFromSchema.clone()], vec![("value", (if ((type_is(&v_value, "string")) || (type_is(&v_value, "number"))) { v_value.clone() } else { crate::lit!("") })), ("onChange", v_prop_22.clone())])?], "")?;
    v_port_24 = adapters::element(declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?;
    return Ok((adapters::element(crate::lit!("div"), &[("className", string_join(&v_classFormGroup, &crate::lit!(" "))?)], &[v_port_20.clone(), v_port_23.clone(), v_port_24.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// NumberRenderer (packages/ds-bootstrap/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/TextField/TextField.tsx:92#NumberRenderer
pub fn p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_props: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    v_props = (adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema")])], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer as ProcFn), merge_then(&[v_props.clone()], vec![("schema", v_schema.clone()), ("type", crate::lit!("number"))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TextRenderer (packages/ds-bootstrap/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/TextField/TextField.tsx:82#TextRenderer
pub fn p_ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    v_props = (adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema")])], "")?);
    v_called_4 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("rows")])], false, false, "schema.getIn")?;
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer as ProcFn), merge_then(&[v_props.clone()], vec![("schema", v_schema.clone()), ("rows", v_called_4.clone()), ("multiline", V::Bool(true))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// MyFallbackComponent (packages/ds-bootstrap/src/Binding/Components/Components.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Binding/Components/Components.tsx:6#MyFallbackComponent
pub fn p_ds_bootstrap_src_Binding_Components_Components_MyFallbackComponent(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_widget: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("type"), &V::Null)?;
    v_type = (member(v_arg_0, &crate::lit!("type"))?);
    v_widget = (member(v_arg_0, &crate::lit!("widget"))?);
    v_port_5 = adapters::port("framework.element", &[crate::lit!("p"), V::Null, (adapters::port("framework.element", &[crate::lit!("strong"), V::Null, crate::lit!("System Error in Widget!")], "")?)], "")?;
    v_port_7 = adapters::port("framework.element", &[crate::lit!("p"), V::Null, (adapters::port("framework.element", &[crate::lit!("strong"), V::Null, crate::lit!("Type:")], "")?), crate::lit!(" "), v_type.clone()], "")?;
    v_port_9 = adapters::port("framework.element", &[crate::lit!("p"), V::Null, (adapters::port("framework.element", &[crate::lit!("strong"), V::Null, crate::lit!("Widget:")], "")?), crate::lit!(" "), v_widget.clone()], "")?;
    return Ok((adapters::port("framework.element", &[crate::lit!("div"), V::Null, v_port_5.clone(), v_port_7.clone(), v_port_9.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_191 (packages/ds-bootstrap/src/Component/LocaleHelperText/LocaleHelperText.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/LocaleHelperText/LocaleHelperText.tsx:30#ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_191
pub fn p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_191(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_err: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_i: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_port_1 = adapters::lib_method("immutable.get", &[v_err.clone(), crate::lit!("error")], "err.get")?;
    v_port_2 = adapters::lib_method("immutable.get", &[v_err.clone(), crate::lit!("error")], "err.get")?;
    v_port_3 = adapters::lib_method("immutable.get", &[v_err.clone(), crate::lit!("context")], "err.get")?;
    return Ok((adapters::element(declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText, vec![], "LocaleHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText as ProcFn), &[("key", add(&add(&v_port_1, &crate::lit!("."))?, &v_i)?), ("schema", v_schema.clone()), ("text", add(&crate::lit!("error."), &v_port_2)?), ("context", v_port_3.clone()), ("className", crate::lit!("invalid-feedback"))], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// BaseIcon (packages/ds-bootstrap/src/Component/Icons/Icons.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/Icons/Icons.tsx:13#BaseIcon
pub fn p_Icons_BaseIcon(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_onClick: V = V::Undef;
    let mut v_label: V = V::Undef;
    let mut v_iconName: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_check_7: V = V::Undef;
    let mut v_t: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_btnScale: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("onClick"), &V::Null)?;
    v_onClick = (member(v_arg_0, &crate::lit!("onClick"))?);
    v_label = (member(v_arg_0, &crate::lit!("label"))?);
    v_iconName = (member(v_arg_0, &crate::lit!("iconName"))?);
    v_btnSize = (member(v_arg_0, &crate::lit!("btnSize"))?);
    v_r_6 = p_UIMeta_useUIMeta(&[], &[])?;
    v_check_7 = destructure(&v_r_6, &crate::lit!("t"), &V::Null)?;
    v_t = (member_lit(&v_r_6, "t")?);
    v_port_9 = adapters::port("react.useEffect", &[proc_value(p_Icons_BaseIcon_lambda_291, vec![], ""), arr(vec![])], "React.useEffect")?;
    v_btnScale = V::Undef;
    if (strict_eq(&v_btnSize, &crate::lit!("small"))) {
        v_btnScale = n(0.5_f64);
    } else if (strict_eq(&v_btnSize, &crate::lit!("big"))) {
        v_btnScale = n(2.0_f64);
    } else if (strict_eq(&v_btnSize, &crate::lit!("medium"))) {
        v_btnScale = n(1.0_f64);
    } else {
        v_btnScale = n(1.0_f64);
    }
    v_called_10 = call_text(&v_t, &[v_label.clone()], "t")?;
    v_port_11 = adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", v_iconName.clone())], &[], "")?;
    return Ok((adapters::element(crate::lit!("button"), &[("type", crate::lit!("button")), ("className", string_join(&arr(vec![crate::lit!("btn")]), &crate::lit!(" "))?), ("style", obj_lit(vec![("transform", add(&add(&add(&add(&crate::lit!("scale("), &v_btnScale)?, &crate::lit!(", "))?, &v_btnScale)?, &crate::lit!(")"))?)])), ("data-toggle", crate::lit!("tooltip")), ("data-placement", crate::lit!("right")), ("title", v_called_10.clone()), ("onClick", v_onClick.clone())], &[v_port_11.clone()], "")?));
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
    v_field_2 = proc_value(p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_192_lambda_292, vec![], "updater");
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// OptionsCheckValue (packages/ds-bootstrap/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:35#OptionsCheckValue
pub fn p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_oneOfValues: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_classLabel: V = V::Undef;
    let mut v_classFormControl: V = V::Undef;
    let mut v_classForm: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("oneOfValues"), &V::Null)?;
    v_oneOfValues = (member(v_arg_0, &crate::lit!("oneOfValues"))?);
    v_storeKeys = (member(v_arg_0, &crate::lit!("storeKeys"))?);
    v_value = (member(v_arg_0, &crate::lit!("value"))?);
    v_onChange = (member(v_arg_0, &crate::lit!("onChange"))?);
    v_keysToName = (member(v_arg_0, &crate::lit!("keysToName"))?);
    v_classLabel = (member(v_arg_0, &crate::lit!("classLabel"))?);
    v_classFormControl = (member(v_arg_0, &crate::lit!("classFormControl"))?);
    v_classForm = (member(v_arg_0, &crate::lit!("classForm"))?);
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    v_required = (member(v_arg_0, &crate::lit!("required"))?);
    if (truthy(&v_oneOfValues)) {
        v_t_14 = (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_oneOfValues.clone(), proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293, vec![v_value.clone(), v_classForm.clone(), v_classLabel.clone(), v_classFormControl.clone(), v_storeKeys.clone(), v_keysToName.clone(), v_onChange.clone(), v_schema.clone(), v_required.clone()], "")], "oneOfValues.map")?)], "")?);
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
    let ao_undef = V::Undef;
    let v_enum_name: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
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
    let mut v_port_5: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    v_port_1 = adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("t")], "schema.get")?;
    v_port_2 = adapters::lib_method("immutable.insert", &[v_storeKeys.clone(), n(0.0_f64), crate::lit!("widget")], "storeKeys.insert")?;
    v_port_3 = adapters::port("immutable.List", &[arr(vec![crate::lit!("enum"), v_enum_name.clone()])], "List")?;
    v_port_5 = adapters::lib_method("immutable.join", &[(adapters::lib_method("immutable.concat", &[v_port_2.clone(), v_port_3.clone()], "")?), crate::lit!(".")], "")?;
    v_port_7 = adapters::port("immutable.Map", &[obj_lit(vec![("relative", (adapters::port("immutable.List", &[arr(vec![crate::lit!("enum"), v_enum_name.clone()])], "List")?))])], "Map")?;
    v_port_8 = adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("ttEnum")], "schema.get")?;
    v_r_9 = p_beautify_beautifyKey(&[], &[v_enum_name.clone(), v_port_8.clone()])?;
    v_port_10 = adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("schema", v_port_1.clone()), ("text", v_port_5.clone()), ("context", v_port_7.clone()), ("fallback", v_r_9.clone())], &[], "")?;
    return Ok((adapters::element(declared_value(proc_value(p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput, vec![], "RadioInput"), p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput as ProcFn), &[("key", v_enum_name.clone()), ("classForm", v_classForm.clone()), ("enumName", v_enum_name.clone()), ("classLabel", v_classLabel.clone()), ("required", v_required.clone()), ("classFormControl", v_classFormControl.clone()), ("value", v_value.clone()), ("onChange", v_onChange.clone()), ("keysToName", v_keysToName.clone()), ("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone()), ("label", v_port_10.clone())], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194 (packages/ds-bootstrap/src/Widgets/Select/Select.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/Select.tsx:38#ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194
pub fn p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_onChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_target: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_target = member_lit(&v_e, "target")?;
    v_called_1 = call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", proc_value(p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194_lambda_294, vec![v_target.clone()], "updater")), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195 (packages/ds-bootstrap/src/Widgets/Select/Select.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/Select.tsx:51#ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195
pub fn p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_enum_name: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_t = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_s: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_Translated: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_s = add(&v_enum_name, &crate::lit!(""))?;
    v_port_3 = adapters::port("immutable.Map", &[obj_lit(vec![("relative", (adapters::port("immutable.List", &[arr(vec![crate::lit!("enum"), v_s.clone()])], "List")?))])], "Map")?;
    v_port_4 = adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("t")], "schema.get")?;
    v_Translated = (call_text(&v_t, &[v_s.clone(), v_port_3.clone(), v_port_4.clone()], "t")?);
    if ((type_is(&v_Translated, "string")) || (type_is(&v_Translated, "number"))) {
        v_t_7 = v_Translated.clone();
    } else {
        v_port_5 = adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("ttEnum")], "schema.get")?;
        v_t_7 = (p_beautify_beautifyKey(&[], &[v_s.clone(), v_port_5.clone()])?);
    }
    return Ok((adapters::element(crate::lit!("option"), &[("key", v_enum_name.clone()), ("value", v_enum_name.clone())], &[v_t_7.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196 (packages/ds-bootstrap/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/SelectMulti.tsx:13#ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196
pub fn p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_r_11: V = V::Undef;
    let mut v_check_12: V = V::Undef;
    let mut v_t: V = V::Undef;
    let mut v_oneOfValues: V = V::Undef;
    let mut v_classForm: V = V::Undef;
    let mut v_classFormParent: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_t_23: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_currentValue: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_called_28: V = V::Undef;
    let mut v_prop_29: V = V::Undef;
    let mut v_t_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    v_storeKeys = (member(v_arg_0, &crate::lit!("storeKeys"))?);
    v_keysToName = (member(v_arg_0, &crate::lit!("keysToName"))?);
    v_showValidity = (member(v_arg_0, &crate::lit!("showValidity"))?);
    v_errors = (member(v_arg_0, &crate::lit!("errors"))?);
    v_value = (member(v_arg_0, &crate::lit!("value"))?);
    v_onChange = (member(v_arg_0, &crate::lit!("onChange"))?);
    v_required = (member(v_arg_0, &crate::lit!("required"))?);
    v_uid = (adapters::port("react.useId", &[], "React.useId")?);
    v_r_11 = p_UIMeta_useUIMeta(&[], &[])?;
    v_check_12 = destructure(&v_r_11, &crate::lit!("t"), &V::Null)?;
    v_t = (member_lit(&v_r_11, "t")?);
    if !(truthy(&v_schema)) {
        return Ok(V::Null);
    } else {
        v_oneOfValues = (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("oneOf")])], "schema.getIn")?);
        if !(truthy(&v_oneOfValues)) {
            return Ok(V::Null);
        } else {
            v_classForm = arr(vec![crate::lit!("form-select")]);
            v_classFormParent = arr(vec![]);
            if ((truthy(&v_showValidity)) && (truthy(&(if ((strict_eq(&v_errors, &V::Null)) || matches!(v_errors, V::Undef)) { V::Undef } else { member_lit(&v_errors, "size")? })))) {
                v_port_15 = adapters::lib_method("immutable.push", &[v_classForm.clone(), crate::lit!("is-invalid")], "classForm.push")?;
            }
            if ((truthy(&v_showValidity)) && !(truthy(&(if ((strict_eq(&v_errors, &V::Null)) || matches!(v_errors, V::Undef)) { V::Undef } else { member_lit(&v_errors, "size")? })))) {
                v_port_16 = adapters::lib_method("immutable.push", &[v_classForm.clone(), crate::lit!("was-validated")], "classForm.push")?;
            }
            if (truthy(&(adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?))) {
                v_t_23 = v_value.clone();
            } else {
                if (truthy(&(adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("default")], "schema.get")?))) {
                    v_t_22 = (adapters::port("immutable.List", &[(adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("default")], "schema.get")?)], "List")?);
                } else {
                    v_t_22 = (adapters::port("immutable.List", &[arr(vec![])], "List")?);
                }
                v_t_23 = v_t_22.clone();
            }
            v_currentValue = v_t_23.clone();
            v_port_24 = adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?;
            v_port_25 = adapters::element(declared_value(proc_value(p_Required_Required, vec![], "Required"), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?;
            v_port_26 = adapters::element(crate::lit!("label"), &[("className", crate::lit!("form-label")), ("htmlFor", add(&crate::lit!("uis-"), &v_uid)?)], &[v_port_24.clone(), v_port_25.clone()], "")?;
            v_port_27 = adapters::lib_method("immutable.toArray", &[v_currentValue.clone()], "currentValue.toArray")?;
            if ((strict_eq(&v_keysToName, &V::Null)) || matches!(v_keysToName, V::Undef)) {
                v_called_28 = V::Undef;
            } else {
                v_called_28 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
            }
            v_prop_29 = proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], "");
            if (truthy(&(adapters::port("immutable.List.isList", &[v_oneOfValues.clone()], "List.isList")?))) {
                v_t_33 = (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_oneOfValues.clone(), proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_296, vec![v_t.clone()], "")], "oneOfValues.map")?)], "")?);
            } else {
                v_t_33 = V::Null;
            }
            v_port_34 = adapters::element(crate::lit!("select"), &[("id", add(&crate::lit!("uis-"), &v_uid)?), ("value", v_port_27.clone()), ("className", string_join(&v_classForm, &crate::lit!(" "))?), ("multiple", V::Bool(true)), ("name", v_called_28.clone()), ("onChange", v_prop_29.clone())], &[v_t_33.clone()], "")?;
            v_port_35 = adapters::element(declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?;
            return Ok((adapters::element(crate::lit!("div"), &[("className", string_join(&v_classFormParent, &crate::lit!(" "))?)], &[v_port_26.clone(), v_port_34.clone(), v_port_35.clone()], "")?));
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
    let mut v_storeKeys: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_showValidity: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_btnSize: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_prop_18: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?;
    v_storeKeys = (member(v_arg_0, &crate::lit!("storeKeys"))?);
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    v_value = (member(v_arg_0, &crate::lit!("value"))?);
    v_onChange = (member(v_arg_0, &crate::lit!("onChange"))?);
    v_showValidity = (member(v_arg_0, &crate::lit!("showValidity"))?);
    v_errors = (member(v_arg_0, &crate::lit!("errors"))?);
    v_required = (member(v_arg_0, &crate::lit!("required"))?);
    v_port_9 = adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnSize")])], "schema.getIn")?;
    v_btnSize = (if (truthy(&v_port_9)) { v_port_9.clone() } else { crate::lit!("small") });
    v_port_10 = adapters::port("react.value.Fragment", &[], "")?;
    v_port_11 = adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?;
    v_port_12 = adapters::element(declared_value(proc_value(p_Required_Required, vec![], "Required"), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?;
    v_port_13 = adapters::element(crate::lit!("p"), &[("className", crate::lit!("form-label"))], &[v_port_11.clone(), v_port_12.clone()], "")?;
    if (truthy(&(adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?))) {
        v_t_17 = (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_value.clone(), proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297, vec![v_showValidity.clone(), v_storeKeys.clone(), v_schema.clone(), v_btnSize.clone(), v_onChange.clone(), v_required.clone()], "")], "value.map")?)], "")?);
    } else {
        v_t_17 = V::Null;
    }
    v_prop_18 = proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_298, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], "");
    v_port_20 = adapters::port("framework.element", &[crate::lit!("div"), V::Null, (adapters::element(declared_value(proc_value(p_Icons_IconPlus, vec![], "IconPlus"), p_Icons_IconPlus as ProcFn), &[("btnSize", v_btnSize.clone()), ("onClick", v_prop_18.clone())], &[], "")?)], "")?;
    v_port_21 = adapters::element(crate::lit!("div"), &[("className", crate::lit!("d-flex flex-column row-gap-3"))], &[v_t_17.clone(), v_port_20.clone()], "")?;
    v_port_22 = adapters::element(declared_value(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?;
    return Ok((adapters::port("framework.element", &[v_port_10.clone(), V::Null, v_port_13.clone(), v_port_21.clone(), v_port_22.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_198 (packages/ds-bootstrap/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/TextField/TextField.tsx:48#ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_198
pub fn p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_198(bound: &[V], args: &[V]) -> R {
    let mut v_schema = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok((p_schemaRulesToNative_schemaRulesToNative(&[], &[v_schema.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199 (packages/ds-bootstrap/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/TextField/TextField.tsx:64#ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199
pub fn p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_onChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_val: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_val = member_lit(&member_lit(&v_e, "target")?, "value")?;
    v_called_2 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("type")], false, false, "schema.get")?;
    v_r_3 = p_ds_bootstrap_src_Widgets_TextField_TextField_convertStringToNumber(&[], &[v_val.clone(), v_called_2.clone()])?;
    v_called_1 = call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj_lit(vec![("value", v_r_3.clone())])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Icons_BaseIcon_lambda_291 (packages/ds-bootstrap/src/Component/Icons/Icons.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/Icons/Icons.tsx:16#Icons_BaseIcon_lambda_291
pub fn p_Icons_BaseIcon_lambda_291(bound: &[V], args: &[V]) -> R {
    let mut v_called_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    v_called_2 = method_call(&(adapters::port("js.global.window", &[], "")?), &crate::lit!("$"), &[crate::lit!("[data-toggle=\"tooltip\"]")], false, false, "window.$")?;
    if ((strict_eq(&member_lit(&v_called_2, "tooltip")?, &V::Null)) || matches!(member_lit(&v_called_2, "tooltip")?, V::Undef)) {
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
    v_check_1 = destructure(v_arg_0, &crate::lit!("value"), &V::Null)?;
    return Ok(obj_lit(vec![("value", not(&V::Bool(truthy(&((member(v_arg_0, &crate::lit!("value"))?))))))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293 (packages/ds-bootstrap/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:37#ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293
pub fn p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_oneOfSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_classForm = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_classLabel = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_classFormControl = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 4) };
    let mut v_keysToName = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 5) };
    let mut v_onChange = if bound.is_empty() { arg(args, 7) } else { bound_arg(bound, 6) };
    let mut v_schema = if bound.is_empty() { arg(args, 8) } else { bound_arg(bound, 7) };
    let mut v_required = if bound.is_empty() { arg(args, 9) } else { bound_arg(bound, 8) };
    let mut v_oneOfVal: V = V::Undef;
    let mut v_isActive: V = V::Undef;
    let mut v_prop_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    v_oneOfVal = (adapters::lib_method("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("const")], "oneOfSchema.get")?);
    v_isActive = (p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_checkActive(&[], &[v_value.clone(), v_oneOfVal.clone()])?);
    v_prop_3 = proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293_lambda_358, vec![v_onChange.clone(), v_storeKeys.clone(), v_oneOfVal.clone(), v_schema.clone(), v_required.clone()], "");
    v_port_4 = adapters::lib_method("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("t")], "oneOfSchema.get")?;
    v_t_7 = (adapters::lib_method("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("title")], "oneOfSchema.get")?);
    if !(truthy(&v_t_7)) {
        v_t_7 = (adapters::lib_method("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("const")], "oneOfSchema.get")?);
    }
    v_port_9 = adapters::port("immutable.Map", &[obj_lit(vec![("relative", (adapters::port("immutable.List", &[arr(vec![crate::lit!("title")])], "List")?))])], "Map")?;
    v_t_14 = (adapters::lib_method("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("title")], "oneOfSchema.get")?);
    if !(truthy(&v_t_14)) {
        v_port_11 = adapters::lib_method("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("const")], "oneOfSchema.get")?;
        v_port_12 = adapters::lib_method("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("tt")], "oneOfSchema.get")?;
        v_t_14 = (p_beautify_beautifyKey(&[], &[v_port_11.clone(), v_port_12.clone()])?);
    }
    v_port_15 = adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("schema", v_port_4.clone()), ("text", v_t_7.clone()), ("context", v_port_9.clone()), ("fallback", v_t_14.clone())], &[], "")?;
    return Ok((adapters::element(declared_value(proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput, vec![], "CheckInput"), p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput as ProcFn), &[("key", v_oneOfVal.clone()), ("checked", v_isActive.clone()), ("classForm", v_classForm.clone()), ("classLabel", v_classLabel.clone()), ("classFormControl", v_classFormControl.clone()), ("currentValue", v_isActive.clone()), ("storeKeys", v_storeKeys.clone()), ("keysToName", v_keysToName.clone()), ("onChange", v_prop_3.clone()), ("label", v_port_15.clone())], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// RadioInput (packages/ds-bootstrap/src/Widgets/OptionsRadio/OptionsRadio.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsRadio/OptionsRadio.tsx:10#RadioInput
pub fn p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_classForm: V = V::Undef;
    let mut v_enumName: V = V::Undef;
    let mut v_classLabel: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_classFormControl: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_label: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_called_14: V = V::Undef;
    let mut v_prop_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("classForm"), &V::Null)?;
    v_classForm = (member(v_arg_0, &crate::lit!("classForm"))?);
    v_enumName = (member(v_arg_0, &crate::lit!("enumName"))?);
    v_classLabel = (member(v_arg_0, &crate::lit!("classLabel"))?);
    v_required = (member(v_arg_0, &crate::lit!("required"))?);
    v_classFormControl = (member(v_arg_0, &crate::lit!("classFormControl"))?);
    v_value = (member(v_arg_0, &crate::lit!("value"))?);
    v_onChange = (member(v_arg_0, &crate::lit!("onChange"))?);
    v_keysToName = (member(v_arg_0, &crate::lit!("keysToName"))?);
    v_storeKeys = (member(v_arg_0, &crate::lit!("storeKeys"))?);
    v_label = (member(v_arg_0, &crate::lit!("label"))?);
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    v_uid = (adapters::port("react.useId", &[], "React.useId")?);
    if ((strict_eq(&v_keysToName, &V::Null)) || matches!(v_keysToName, V::Undef)) {
        v_called_14 = V::Undef;
    } else {
        v_called_14 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
    }
    v_prop_15 = proc_value(p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput_lambda_359, vec![v_onChange.clone(), v_storeKeys.clone(), v_enumName.clone(), v_schema.clone(), v_required.clone()], "");
    v_port_16 = adapters::element(crate::lit!("input"), &[("required", v_required.clone()), ("id", add(&crate::lit!("uis-"), &v_uid)?), ("type", crate::lit!("radio")), ("className", string_join(&v_classFormControl, &crate::lit!(" "))?), ("checked", V::Bool(strict_eq(&v_enumName, &v_value))), ("name", v_called_14.clone()), ("onChange", v_prop_15.clone())], &[], "")?;
    v_port_17 = adapters::element(crate::lit!("label"), &[("className", string_join(&v_classLabel, &crate::lit!(" "))?), ("htmlFor", add(&crate::lit!("uis-"), &v_uid)?)], &[v_label.clone()], "")?;
    return Ok((adapters::element(crate::lit!("div"), &[("className", string_join(&v_classForm, &crate::lit!(" "))?)], &[v_port_16.clone(), v_port_17.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194_lambda_294 (packages/ds-bootstrap/src/Widgets/Select/Select.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/Select.tsx:44#ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194_lambda_294
pub fn p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_194_lambda_294(bound: &[V], args: &[V]) -> R {
    let mut v_target = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok(obj_lit(vec![("value", member_lit(&v_target, "value")?)]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295 (packages/ds-bootstrap/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/SelectMulti.tsx:43#ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295
pub fn p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_onChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_field_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_field_2 = proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360, vec![(member_lit(&v_e, "target")?)], "updater");
    v_called_1 = call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_296 (packages/ds-bootstrap/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/SelectMulti.tsx:57#ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_296
pub fn p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_296(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_oneOfSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_t = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_oneOfVal: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_Translated: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    if !(truthy(&(adapters::port("immutable.isImmutable", &[v_oneOfSchema.clone()], "isImmutable")?))) {
        return Ok(V::Null);
    } else {
        v_oneOfVal = add(&(adapters::lib_method("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("const")], "oneOfSchema.get")?), &crate::lit!(""))?;
        v_port_5 = adapters::port("immutable.Map", &[obj_lit(vec![("relative", (adapters::port("immutable.List", &[arr(vec![crate::lit!("title")])], "List")?))])], "Map")?;
        v_port_6 = adapters::lib_method("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("t")], "oneOfSchema.get")?;
        v_Translated = (call_text(&v_t, &[v_oneOfVal.clone(), v_port_5.clone(), v_port_6.clone()], "t")?);
        if ((type_is(&v_Translated, "string")) || (type_is(&v_Translated, "number"))) {
            v_t_9 = v_Translated.clone();
        } else {
            v_port_7 = adapters::lib_method("immutable.get", &[v_oneOfSchema.clone(), crate::lit!("tt")], "oneOfSchema.get")?;
            v_t_9 = (p_beautify_beautifyKey(&[], &[v_oneOfVal.clone(), v_port_7.clone()])?);
        }
        return Ok((adapters::element(crate::lit!("option"), &[("key", v_oneOfVal.clone()), ("value", v_oneOfVal.clone())], &[v_t_9.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297 (packages/ds-bootstrap/src/Widgets/SimpleList/SimpleList.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/SimpleList/SimpleList.tsx:27#ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297
pub fn p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v__val: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_i: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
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
    let mut v_port_7: V = V::Undef;
    v_port_1 = adapters::lib_method("immutable.push", &[v_storeKeys.clone(), v_i.clone()], "storeKeys.push")?;
    v_port_2 = adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("items")], "schema.get")?;
    v_port_3 = adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("showValidity", v_showValidity.clone()), ("storeKeys", v_port_1.clone()), ("parentSchema", v_schema.clone()), ("schema", v_port_2.clone()), ("noGrid", V::Bool(true))], &[], "")?;
    v_port_4 = adapters::element(crate::lit!("div"), &[("className", crate::lit!("flex-grow-1"))], &[v_port_3.clone()], "")?;
    v_prop_5 = proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_197_lambda_297_lambda_361, vec![v_onChange.clone(), v_storeKeys.clone(), v_i.clone(), v_schema.clone(), v_required.clone()], "");
    v_port_7 = adapters::port("framework.element", &[crate::lit!("div"), V::Null, (adapters::element(declared_value(proc_value(p_Icons_IconMinus, vec![], "IconMinus"), p_Icons_IconMinus as ProcFn), &[("btnSize", v_btnSize.clone()), ("onClick", v_prop_5.clone())], &[], "")?)], "")?;
    return Ok((adapters::element(crate::lit!("div"), &[("key", v_i.clone()), ("className", crate::lit!("d-flex align-items-center"))], &[v_port_4.clone(), v_port_7.clone()], "")?));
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
    v_called_1 = call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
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
    let mut v_t_4: V = V::Undef;
    v_t_2 = (if (truthy(v_list)) { member(v_list, &crate::lit!("contains"))? } else { (*v_list).clone() });
    if (truthy(&v_t_2)) {
        v_t_2 = not(&is_undefined(&(adapters::lib_method("immutable.contains", &[(*v_list).clone(), (*v_name).clone()], "list.contains")?)));
    }
    if (truthy(&v_t_2)) {
        v_t_4 = (adapters::lib_method("immutable.contains", &[(*v_list).clone(), (*v_name).clone()], "list.contains")?);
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
    let mut v_checked: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_label: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_keysToName: V = V::Undef;
    let mut v_classForm: V = V::Undef;
    let mut v_classLabel: V = V::Undef;
    let mut v_classFormControl: V = V::Undef;
    let mut v_uid: V = V::Undef;
    let mut v_called_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("checked"), &V::Null)?;
    v_checked = (member(v_arg_0, &crate::lit!("checked"))?);
    v_onChange = (member(v_arg_0, &crate::lit!("onChange"))?);
    v_label = (member(v_arg_0, &crate::lit!("label"))?);
    v_value = (member(v_arg_0, &crate::lit!("value"))?);
    v_storeKeys = (member(v_arg_0, &crate::lit!("storeKeys"))?);
    v_keysToName = (member(v_arg_0, &crate::lit!("keysToName"))?);
    v_classForm = (member(v_arg_0, &crate::lit!("classForm"))?);
    v_classLabel = (member(v_arg_0, &crate::lit!("classLabel"))?);
    v_classFormControl = (member(v_arg_0, &crate::lit!("classFormControl"))?);
    v_uid = (adapters::port("react.useId", &[], "React.useId")?);
    if ((strict_eq(&v_keysToName, &V::Null)) || matches!(v_keysToName, V::Undef)) {
        v_called_12 = V::Undef;
    } else {
        v_called_12 = call_text(&v_keysToName, &[v_storeKeys.clone()], "keysToName")?;
    }
    v_port_13 = adapters::element(crate::lit!("input"), &[("id", add(&crate::lit!("uis-"), &v_uid)?), ("type", crate::lit!("checkbox")), ("className", v_classFormControl.clone()), ("value", v_value.clone()), ("checked", v_checked.clone()), ("onChange", v_onChange.clone()), ("name", v_called_12.clone())], &[], "")?;
    v_port_14 = adapters::element(crate::lit!("label"), &[("className", v_classLabel.clone()), ("htmlFor", add(&crate::lit!("uis-"), &v_uid)?)], &[v_label.clone()], "")?;
    return Ok((adapters::element(crate::lit!("div"), &[("className", v_classForm.clone())], &[v_port_13.clone(), v_port_14.clone()], "")?));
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
    v_called_1 = call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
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
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj_lit(vec![("value", v_enumName.clone())])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360 (packages/ds-bootstrap/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/SelectMulti.tsx:49#ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360
pub fn p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360(bound: &[V], args: &[V]) -> R {
    let mut v_target = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok(obj_lit(vec![("value", (p_sortScalarList_sortScalarList(&[], &[(adapters::port("immutable.List", &[(adapters::lib_method("immutable.map", &[(adapters::lib_method("immutable.filter", &[(adapters::loop_port("items", &[member_lit(&v_target, "options")?], "target.options")?), proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360_lambda_384, vec![], "")], "")?), proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_196_lambda_295_lambda_360_lambda_385, vec![], "")], "")?)], "List")?)])?))]));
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
    v_called_1 = call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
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
    v_check_1 = destructure(v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("value"))?;
    if matches!(v_part_2, V::Undef) {
        v_part_2 = (adapters::port("immutable.List", &[], "List")?);
    }
    return Ok(obj_lit(vec![("value", (adapters::lib_method("immutable.push", &[(v_part_2.clone()), crate::lit!("")], "storeValue.push")?))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293_lambda_358_lambda_383 (packages/ds-bootstrap/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:55#ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293_lambda_358_lambda_383
pub fn p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_293_lambda_358_lambda_383(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_arg_0: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_oneOfVal = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_val: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_part_2 = member_lit(&v_arg_0, "value")?;
    if matches!(v_part_2, V::Undef) {
        v_part_2 = (adapters::port("immutable.List", &[], "List")?);
    }
    v_val = v_part_2.clone();
    if (truthy(&(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_checkActive(&[], &[v_val.clone(), v_oneOfVal.clone()])?))) {
        v_port_5 = adapters::lib_method("immutable.indexOf", &[v_val.clone(), v_oneOfVal.clone()], "val.indexOf")?;
        v_t_8 = (adapters::lib_method("immutable.delete", &[v_val.clone(), v_port_5.clone()], "val.delete")?);
    } else {
        v_t_8 = (adapters::lib_method("immutable.push", &[v_val.clone(), v_oneOfVal.clone()], "val.push")?);
    }
    return Ok(obj_lit(vec![("value", (p_sortScalarList_sortScalarList(&[], &[v_t_8.clone()])?))]));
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
    let ao_undef = V::Undef;
    let v_arg_0: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_i = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_check_1: V = V::Undef;
    v_check_1 = destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?;
    return Ok(obj_lit(vec![("value", (adapters::lib_method("immutable.splice", &[((member_lit(&v_arg_0, "value")?)), v_i.clone(), n(1.0_f64)], "storeValue.splice")?))]));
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
