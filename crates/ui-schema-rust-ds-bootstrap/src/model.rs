// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust_engine::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust::model::*;


/// typed entry of ds_bootstrap_src_GridContainer_GridContainer_GridContainer (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_GridContainer_GridContainer_GridContainer(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_GridContainer_GridContainer_GridContainer(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("className"), &V::Null)?);
    let mut v_className = crate::rt::Lv::of((member_lit(v_arg_0, "className")?));
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    return Ok((adapters::element(crate::lit!("div"), &[("className", (adapters::port("clsx.clsx", &[crate::lit!("row"), crate::lit!("d-flex"), crate::lit!("flex-wrap"), crate::lit!("row-gap-2"), v_className.clone()], "clsx")?))], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// GridContainer (packages/ds-bootstrap/src/GridContainer/GridContainer.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/GridContainer/GridContainer.tsx:9#GridContainer
pub fn p_ds_bootstrap_src_GridContainer_GridContainer_GridContainer(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_GridContainer_GridContainer_GridContainer(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("className"), &V::Null)?);
    let mut v_className = crate::rt::Lv::of((member_lit(v_arg_0, "className")?));
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    return Ok((adapters::element(crate::lit!("div"), &[("className", (adapters::port("clsx.clsx", &[crate::lit!("row"), crate::lit!("d-flex"), crate::lit!("flex-wrap"), crate::lit!("row-gap-2"), v_className.clone()], "clsx")?))], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// bindingComponents (made once)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Binding/Components/Components.tsx:14#bindingComponents (made once)
pub fn p_ds_bootstrap_src_Binding_Components_Components_bindingComponents_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_ds_bootstrap_src_Binding_Components_Components_bindingComponents_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_ds_bootstrap_src_Binding_Components_Components_bindingComponents_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_bootstrap_src_Binding_Components_Components_bindingComponents_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Binding_Components_Components_bindingComponents_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ds_bootstrap_src_Binding_Components_Components_bindingComponents_value"), obj_lit(vec![("ErrorFallback", declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Binding_Components_Components_MyFallbackComponent, vec![], "MyFallbackComponent"), 2209869151, t_ds_bootstrap_src_Binding_Components_Components_MyFallbackComponent as usize), p_ds_bootstrap_src_Binding_Components_Components_MyFallbackComponent as ProcFn)), ("WidgetRenderer", declared_value(proc_value(p_WidgetRenderer_WidgetRenderer, vec![], "WidgetRenderer"), p_WidgetRenderer_WidgetRenderer as ProcFn)), ("GroupRenderer", declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Grid_Grid_GroupRenderer, vec![], "GroupRenderer"), 2209869151, t_ds_bootstrap_src_Grid_Grid_GroupRenderer as usize), p_ds_bootstrap_src_Grid_Grid_GroupRenderer as ProcFn))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Binding_Components_Components_bindingComponents_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// widgetsDefault (made once)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Binding/WidgetsDefault/WidgetsDefault.ts:6#widgetsDefault (made once)
pub fn p_ds_bootstrap_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_ds_bootstrap_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_ds_bootstrap_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_bootstrap_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ds_bootstrap_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value"), obj_lit(vec![("string", declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), 2209869151, t_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer as usize), p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer as ProcFn)), ("boolean", declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer, vec![], "BoolRenderer"), 2209869151, t_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer as usize), p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer as ProcFn)), ("number", declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer, vec![], "NumberRenderer"), 2209869151, t_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer as usize), p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer as ProcFn)), ("integer", declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer, vec![], "NumberRenderer"), 2209869151, t_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer as usize), p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer as ProcFn)), ("integer+number", declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer, vec![], "NumberRenderer"), 2209869151, t_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer as usize), p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer as ProcFn)), ("object", declared_value(proc_value(p_ObjectRenderer_ObjectRendererBase, vec![], "ObjectRendererBase"), p_ObjectRenderer_ObjectRendererBase as ProcFn))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// widgetsExtended (made once)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Binding/WidgetsExtended/WidgetsExtended.ts:8#widgetsExtended (made once)
pub fn p_ds_bootstrap_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = crate::rt::Lv::undef();
    let mut v_value_2 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_bootstrap_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value"))?);
    } else {
        crate::rt::put_v(&mut *v_value_1, p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_2, p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value(&[], &[])?);
        let _ = put(&v_app, &crate::lit!("ds_bootstrap_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value"), obj_lit(vec![("Text", declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer, vec![], "TextRenderer"), 2209869151, t_ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer as usize), p_ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer as ProcFn)), ("SimpleList", v_value_1.clone()), ("OptionsCheck", declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck, vec![], "OptionsCheck"), 2209869151, t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck as usize), p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck as ProcFn)), ("OptionsRadio", declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio, vec![], "OptionsRadio"), 2209869151, t_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio as usize), p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio as ProcFn)), ("Select", declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_Select_Select_Select, vec![], "Select"), 2209869151, t_ds_bootstrap_src_Widgets_Select_Select_Select as usize), p_ds_bootstrap_src_Widgets_Select_Select_Select as ProcFn)), ("SelectMulti", v_value_2.clone())])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Binding_WidgetsExtended_WidgetsExtended_widgetsExtended_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("text"), &V::Null)?);
    let mut v_text = crate::rt::Lv::of((member_lit(v_arg_0, "text")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_context = crate::rt::Lv::of((member_lit(v_arg_0, "context")?));
    let mut v_className = crate::rt::Lv::of((member_lit(v_arg_0, "className")?));
    if (truthy(&*v_context)) {
        crate::rt::put_v(&mut *v_port_6, adapters::im_get_slot(&*v_schema, crate::slot!("type"), &crate::lit!("type"), "schema.get")?);
        crate::rt::put_v(&mut *v_port_7, adapters::lib_method("immutable.set", &[v_context.clone(), crate::lit!("type"), v_port_6.clone()], "context.set")?);
        crate::rt::put_v(&mut *v_port_8, adapters::im_get_slot(&*v_schema, crate::slot!("widget"), &crate::lit!("widget"), "schema.get")?);
        crate::rt::put_v(&mut *v_t_10, (adapters::lib_method("immutable.set", &[v_port_7.clone(), crate::lit!("widget"), v_port_8.clone()], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_10, V::Undef);
    }
    let mut v_port_11 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", v_text.clone()), ("context", v_t_10.clone())], &[], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("className", v_className.clone())], &[v_port_11.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// LocaleHelperText (packages/ds-bootstrap/src/Component/LocaleHelperText/LocaleHelperText.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/LocaleHelperText/LocaleHelperText.tsx:19#LocaleHelperText
pub fn p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_t_10 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("text"), &V::Null)?);
    let mut v_text = crate::rt::Lv::of((member_lit(v_arg_0, "text")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_context = crate::rt::Lv::of((member_lit(v_arg_0, "context")?));
    let mut v_className = crate::rt::Lv::of((member_lit(v_arg_0, "className")?));
    if (truthy(&*v_context)) {
        crate::rt::put_v(&mut *v_port_6, adapters::im_get_slot(&*v_schema, crate::slot!("type"), &crate::lit!("type"), "schema.get")?);
        crate::rt::put_v(&mut *v_port_7, adapters::lib_method("immutable.set", &[v_context.clone(), crate::lit!("type"), v_port_6.clone()], "context.set")?);
        crate::rt::put_v(&mut *v_port_8, adapters::im_get_slot(&*v_schema, crate::slot!("widget"), &crate::lit!("widget"), "schema.get")?);
        crate::rt::put_v(&mut *v_t_10, (adapters::lib_method("immutable.set", &[v_port_7.clone(), crate::lit!("widget"), v_port_8.clone()], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_10, V::Undef);
    }
    let mut v_port_11 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", v_text.clone()), ("context", v_t_10.clone())], &[], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("className", v_className.clone())], &[v_port_11.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("showValidity"), &V::Null)?);
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    if (truthy(&(if (truthy(&*v_showValidity)) { (if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? }) } else { v_showValidity.clone() }))) {
        crate::rt::put_v(&mut *v_t_7, (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_errors.clone(), proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_192, vec![v_schema.clone()], "")], "errors.map")?)], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_7, V::Null);
    }
    return Ok(v_t_7.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ValidityHelperText (packages/ds-bootstrap/src/Component/LocaleHelperText/LocaleHelperText.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/LocaleHelperText/LocaleHelperText.tsx:28#ValidityHelperText
pub fn p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("showValidity"), &V::Null)?);
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    if (truthy(&(if (truthy(&*v_showValidity)) { (if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? }) } else { v_showValidity.clone() }))) {
        crate::rt::put_v(&mut *v_t_7, (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_errors.clone(), proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_192, vec![v_schema.clone()], "")], "errors.map")?)], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_7, V::Null);
    }
    return Ok(v_t_7.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Icons_IconPlus (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Icons_IconPlus(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Icons_IconPlus(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("onClick"), &V::Null)?);
    let mut v_onClick = crate::rt::Lv::of((member_lit(v_arg_0, "onClick")?));
    let mut v_btnSize = crate::rt::Lv::of((member_lit(v_arg_0, "btnSize")?));
    return Ok((adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Icons_BaseIcon, vec![], "BaseIcon"), 2209869151, t_Icons_BaseIcon as usize), p_Icons_BaseIcon as ProcFn), &[("label", crate::lit!("labels.add")), ("iconName", crate::lit!("icons.Plus")), ("onClick", v_onClick.clone()), ("btnSize", v_btnSize.clone())], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// IconPlus (packages/ds-bootstrap/src/Component/Icons/Icons.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/Icons/Icons.tsx:45#IconPlus
pub fn p_Icons_IconPlus(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_Icons_IconPlus(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("onClick"), &V::Null)?);
    let mut v_onClick = crate::rt::Lv::of((member_lit(v_arg_0, "onClick")?));
    let mut v_btnSize = crate::rt::Lv::of((member_lit(v_arg_0, "btnSize")?));
    return Ok((adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Icons_BaseIcon, vec![], "BaseIcon"), 2209869151, t_Icons_BaseIcon as usize), p_Icons_BaseIcon as ProcFn), &[("label", crate::lit!("labels.add")), ("iconName", crate::lit!("icons.Plus")), ("onClick", v_onClick.clone()), ("btnSize", v_btnSize.clone())], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Icons_IconMinus (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Icons_IconMinus(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Icons_IconMinus(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("onClick"), &V::Null)?);
    let mut v_onClick = crate::rt::Lv::of((member_lit(v_arg_0, "onClick")?));
    let mut v_btnSize = crate::rt::Lv::of((member_lit(v_arg_0, "btnSize")?));
    return Ok((adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Icons_BaseIcon, vec![], "BaseIcon"), 2209869151, t_Icons_BaseIcon as usize), p_Icons_BaseIcon as ProcFn), &[("label", crate::lit!("labels.remove")), ("iconName", crate::lit!("icons.Minus")), ("onClick", v_onClick.clone()), ("btnSize", v_btnSize.clone())], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// IconMinus (packages/ds-bootstrap/src/Component/Icons/Icons.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/Icons/Icons.tsx:49#IconMinus
pub fn p_Icons_IconMinus(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_Icons_IconMinus(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("onClick"), &V::Null)?);
    let mut v_onClick = crate::rt::Lv::of((member_lit(v_arg_0, "onClick")?));
    let mut v_btnSize = crate::rt::Lv::of((member_lit(v_arg_0, "btnSize")?));
    return Ok((adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Icons_BaseIcon, vec![], "BaseIcon"), 2209869151, t_Icons_BaseIcon as usize), p_Icons_BaseIcon as ProcFn), &[("label", crate::lit!("labels.remove")), ("iconName", crate::lit!("icons.Minus")), ("onClick", v_onClick.clone()), ("btnSize", v_btnSize.clone())], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Required_Required (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Required_Required(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Required_Required(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("required"), &V::Null)?);
    if (truthy(&((member_lit(v_arg_0, "required")?)))) {
        crate::rt::put_v(&mut *v_t_4, (adapters::element(crate::lit!("span"), &[("className", crate::lit!("text-nowrap")), ("aria-hidden", crate::lit!("true"))], &[crate::lit!(" *")], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_4, V::Null);
    }
    return Ok(v_t_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// Required (packages/ds-bootstrap/src/Component/Required/Required.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/Required/Required.tsx:2#Required
pub fn p_Required_Required(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_Required_Required(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("required"), &V::Null)?);
    if (truthy(&((member_lit(v_arg_0, "required")?)))) {
        crate::rt::put_v(&mut *v_t_4, (adapters::element(crate::lit!("span"), &[("className", crate::lit!("text-nowrap")), ("aria-hidden", crate::lit!("true"))], &[crate::lit!(" *")], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_4, V::Null);
    }
    return Ok(v_t_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Grid_Grid_getGridClasses (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Grid_Grid_getGridClasses(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Grid_Grid_getGridClasses(bound, a_0)); }
    let mut vl_classNameArray: Vec<V> = Vec::new();
    let v_schema: &V = a_0;
    let mut v_t_2 = crate::rt::Lv::undef();
    let mut v_called_5 = crate::rt::Lv::undef();
    let mut v_called_7 = crate::rt::Lv::undef();
    let mut v_called_10 = crate::rt::Lv::undef();
    let mut v_called_14 = crate::rt::Lv::undef();
    let mut v_called_18 = crate::rt::Lv::undef();
    let mut v_called_22 = crate::rt::Lv::undef();
    if (truthy(v_schema)) {
        crate::rt::put_v(&mut *v_t_2, (adapters::lib_method("immutable.getIn", &[(*v_schema).clone(), arr(vec![crate::lit!("view")])], "schema.getIn")?));
    } else {
        crate::rt::put_v(&mut *v_t_2, V::Undef);
    }
    let mut v_view = crate::rt::Lv::of(v_t_2.clone());
    let mut v_t_4 = crate::rt::Lv::of(v_view.clone());
    if (truthy(&*v_t_4)) {
        crate::rt::put_v(&mut *v_t_4, (adapters::im_get_slot(&*v_view, crate::slot!("sizeXs"), &crate::lit!("sizeXs"), "view.get")?));
    }
    if (truthy(&*v_t_4)) {
        vl_classNameArray.push(add(&crate::lit!("col-"), &(adapters::im_get_slot(&*v_view, crate::slot!("sizeXs"), &crate::lit!("sizeXs"), "view.get")?))?);
    } else {
        vl_classNameArray.push(crate::lit!("col-12"));
    }
    let mut v_t_9 = crate::rt::Lv::of(v_view.clone());
    if (truthy(&*v_t_9)) {
        crate::rt::put_v(&mut *v_t_9, (adapters::im_get_slot(&*v_view, crate::slot!("sizeSm"), &crate::lit!("sizeSm"), "view.get")?));
    }
    if (truthy(&*v_t_9)) {
        vl_classNameArray.push(add(&crate::lit!("col-sm-"), &(adapters::im_get_slot(&*v_view, crate::slot!("sizeSm"), &crate::lit!("sizeSm"), "view.get")?))?);
    }
    let mut v_t_13 = crate::rt::Lv::of(v_view.clone());
    if (truthy(&*v_t_13)) {
        crate::rt::put_v(&mut *v_t_13, (adapters::im_get_slot(&*v_view, crate::slot!("sizeMd"), &crate::lit!("sizeMd"), "view.get")?));
    }
    if (truthy(&*v_t_13)) {
        vl_classNameArray.push(add(&crate::lit!("col-md-"), &(adapters::im_get_slot(&*v_view, crate::slot!("sizeMd"), &crate::lit!("sizeMd"), "view.get")?))?);
    }
    let mut v_t_17 = crate::rt::Lv::of(v_view.clone());
    if (truthy(&*v_t_17)) {
        crate::rt::put_v(&mut *v_t_17, (adapters::im_get_slot(&*v_view, crate::slot!("sizeLg"), &crate::lit!("sizeLg"), "view.get")?));
    }
    if (truthy(&*v_t_17)) {
        vl_classNameArray.push(add(&crate::lit!("col-lg-"), &(adapters::im_get_slot(&*v_view, crate::slot!("sizeLg"), &crate::lit!("sizeLg"), "view.get")?))?);
    }
    let mut v_t_21 = crate::rt::Lv::of(v_view.clone());
    if (truthy(&*v_t_21)) {
        crate::rt::put_v(&mut *v_t_21, (adapters::im_get_slot(&*v_view, crate::slot!("sizeXl"), &crate::lit!("sizeXl"), "view.get")?));
    }
    if (truthy(&*v_t_21)) {
        vl_classNameArray.push(add(&crate::lit!("col-xl-"), &(adapters::im_get_slot(&*v_view, crate::slot!("sizeXl"), &crate::lit!("sizeXl"), "view.get")?))?);
    }
    return Ok(arr(std::mem::take(&mut vl_classNameArray)));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// getGridClasses (packages/ds-bootstrap/src/Grid/Grid.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Grid/Grid.tsx:7#getGridClasses
pub fn p_ds_bootstrap_src_Grid_Grid_getGridClasses(bound: &[V], args: &[V]) -> R {
    let mut vl_classNameArray: Vec<V> = Vec::new();
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_2 = crate::rt::Lv::undef();
    let mut v_called_5 = crate::rt::Lv::undef();
    let mut v_called_7 = crate::rt::Lv::undef();
    let mut v_called_10 = crate::rt::Lv::undef();
    let mut v_called_14 = crate::rt::Lv::undef();
    let mut v_called_18 = crate::rt::Lv::undef();
    let mut v_called_22 = crate::rt::Lv::undef();
    if (truthy(v_schema)) {
        crate::rt::put_v(&mut *v_t_2, (adapters::lib_method("immutable.getIn", &[(*v_schema).clone(), arr(vec![crate::lit!("view")])], "schema.getIn")?));
    } else {
        crate::rt::put_v(&mut *v_t_2, V::Undef);
    }
    let mut v_view = crate::rt::Lv::of(v_t_2.clone());
    let mut v_t_4 = crate::rt::Lv::of(v_view.clone());
    if (truthy(&*v_t_4)) {
        crate::rt::put_v(&mut *v_t_4, (adapters::im_get_slot(&*v_view, crate::slot!("sizeXs"), &crate::lit!("sizeXs"), "view.get")?));
    }
    if (truthy(&*v_t_4)) {
        vl_classNameArray.push(add(&crate::lit!("col-"), &(adapters::im_get_slot(&*v_view, crate::slot!("sizeXs"), &crate::lit!("sizeXs"), "view.get")?))?);
    } else {
        vl_classNameArray.push(crate::lit!("col-12"));
    }
    let mut v_t_9 = crate::rt::Lv::of(v_view.clone());
    if (truthy(&*v_t_9)) {
        crate::rt::put_v(&mut *v_t_9, (adapters::im_get_slot(&*v_view, crate::slot!("sizeSm"), &crate::lit!("sizeSm"), "view.get")?));
    }
    if (truthy(&*v_t_9)) {
        vl_classNameArray.push(add(&crate::lit!("col-sm-"), &(adapters::im_get_slot(&*v_view, crate::slot!("sizeSm"), &crate::lit!("sizeSm"), "view.get")?))?);
    }
    let mut v_t_13 = crate::rt::Lv::of(v_view.clone());
    if (truthy(&*v_t_13)) {
        crate::rt::put_v(&mut *v_t_13, (adapters::im_get_slot(&*v_view, crate::slot!("sizeMd"), &crate::lit!("sizeMd"), "view.get")?));
    }
    if (truthy(&*v_t_13)) {
        vl_classNameArray.push(add(&crate::lit!("col-md-"), &(adapters::im_get_slot(&*v_view, crate::slot!("sizeMd"), &crate::lit!("sizeMd"), "view.get")?))?);
    }
    let mut v_t_17 = crate::rt::Lv::of(v_view.clone());
    if (truthy(&*v_t_17)) {
        crate::rt::put_v(&mut *v_t_17, (adapters::im_get_slot(&*v_view, crate::slot!("sizeLg"), &crate::lit!("sizeLg"), "view.get")?));
    }
    if (truthy(&*v_t_17)) {
        vl_classNameArray.push(add(&crate::lit!("col-lg-"), &(adapters::im_get_slot(&*v_view, crate::slot!("sizeLg"), &crate::lit!("sizeLg"), "view.get")?))?);
    }
    let mut v_t_21 = crate::rt::Lv::of(v_view.clone());
    if (truthy(&*v_t_21)) {
        crate::rt::put_v(&mut *v_t_21, (adapters::im_get_slot(&*v_view, crate::slot!("sizeXl"), &crate::lit!("sizeXl"), "view.get")?));
    }
    if (truthy(&*v_t_21)) {
        vl_classNameArray.push(add(&crate::lit!("col-xl-"), &(adapters::im_get_slot(&*v_view, crate::slot!("sizeXl"), &crate::lit!("sizeXl"), "view.get")?))?);
    }
    return Ok(arr(std::mem::take(&mut vl_classNameArray)));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Grid_Grid_SchemaGridHandler (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Grid_Grid_SchemaGridHandler(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Grid_Grid_SchemaGridHandler(bound, a_0)); }
    let v_props: &V = a_0;
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_props, "schema")?));
    let mut v_noGrid = crate::rt::Lv::of((member_lit(v_props, "noGrid")?));
    let mut v_Next = crate::rt::Lv::of((member_lit(v_props, "Next")?));
    let mut v_isVirtual = crate::rt::Lv::of((member_lit(v_props, "isVirtual")?));
    let mut v_t_7 = crate::rt::Lv::of((if (truthy(&*v_noGrid)) { v_noGrid.clone() } else { v_isVirtual.clone() }));
    if !(truthy(&*v_t_7)) {
        crate::rt::put_v(&mut *v_t_7, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("noGrid")])], "schema.getIn")?));
    }
    if (truthy(&*v_t_7)) {
        return Ok((adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_list(&[(*v_props).clone()])?], "")?));
    } else {
        crate::rt::put_v(&mut *v_port_9, adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_list(&[(*v_props).clone()])?], "")?);
        return Ok((adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Grid_Grid_SchemaGridItem, vec![], "SchemaGridItem"), 2209869151, t_ds_bootstrap_src_Grid_Grid_SchemaGridItem as usize), p_ds_bootstrap_src_Grid_Grid_SchemaGridItem as ProcFn), &[("schema", v_schema.clone())], &[v_port_9.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaGridHandler (packages/ds-bootstrap/src/Grid/Grid.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Grid/Grid.tsx:43#SchemaGridHandler
pub fn p_ds_bootstrap_src_Grid_Grid_SchemaGridHandler(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Grid_Grid_SchemaGridHandler(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_props, &crate::lit!("schema"), &crate::lit!("props"))?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_props, "schema")?));
    let mut v_noGrid = crate::rt::Lv::of((member_lit(v_props, "noGrid")?));
    let mut v_Next = crate::rt::Lv::of((member_lit(v_props, "Next")?));
    let mut v_isVirtual = crate::rt::Lv::of((member_lit(v_props, "isVirtual")?));
    let mut v_t_7 = crate::rt::Lv::of((if (truthy(&*v_noGrid)) { v_noGrid.clone() } else { v_isVirtual.clone() }));
    if !(truthy(&*v_t_7)) {
        crate::rt::put_v(&mut *v_t_7, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("noGrid")])], "schema.getIn")?));
    }
    if (truthy(&*v_t_7)) {
        return Ok((adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_list(&[(*v_props).clone()])?], "")?));
    } else {
        crate::rt::put_v(&mut *v_port_9, adapters::port("framework.element", &[member_lit(&*v_Next, "Component")?, merge_list(&[(*v_props).clone()])?], "")?);
        return Ok((adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Grid_Grid_SchemaGridItem, vec![], "SchemaGridItem"), 2209869151, t_ds_bootstrap_src_Grid_Grid_SchemaGridItem as usize), p_ds_bootstrap_src_Grid_Grid_SchemaGridItem as ProcFn), &[("schema", v_schema.clone())], &[v_port_9.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Grid_Grid_SchemaGridItem (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Grid_Grid_SchemaGridItem(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Grid_Grid_SchemaGridItem(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("children"), &V::Null)?);
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    return Ok((adapters::element(crate::lit!("div"), &[("className", string_join(&(p_ds_bootstrap_src_Grid_Grid_getGridClasses(&[], &[((member_lit(v_arg_0, "schema")?))])?), &crate::lit!(" "))?)], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// SchemaGridItem (packages/ds-bootstrap/src/Grid/Grid.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Grid/Grid.tsx:30#SchemaGridItem
pub fn p_ds_bootstrap_src_Grid_Grid_SchemaGridItem(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Grid_Grid_SchemaGridItem(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("children"), &V::Null)?);
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    return Ok((adapters::element(crate::lit!("div"), &[("className", string_join(&(p_ds_bootstrap_src_Grid_Grid_getGridClasses(&[], &[((member_lit(v_arg_0, "schema")?))])?), &crate::lit!(" "))?)], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Grid_Grid_GroupRenderer (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Grid_Grid_GroupRenderer(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Grid_Grid_GroupRenderer(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("children"), &V::Null)?);
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    return Ok((adapters::element(crate::lit!("div"), &[("className", (adapters::port("clsx.clsx", &[crate::lit!("row"), crate::lit!("d-flex"), crate::lit!("row-gap-2"), crate::lit!("flex-wrap")], "clsx")?))], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// GroupRenderer (packages/ds-bootstrap/src/Grid/Grid.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Grid/Grid.tsx:38#GroupRenderer
pub fn p_ds_bootstrap_src_Grid_Grid_GroupRenderer(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Grid_Grid_GroupRenderer(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("children"), &V::Null)?);
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    return Ok((adapters::element(crate::lit!("div"), &[("className", (adapters::port("clsx.clsx", &[crate::lit!("row"), crate::lit!("d-flex"), crate::lit!("row-gap-2"), crate::lit!("flex-wrap")], "clsx")?))], &[v_children.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_called_11 = crate::rt::Lv::undef();
    let mut v_called_12 = crate::rt::Lv::undef();
    let mut v_called_13 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("showValidity"), &V::Null)?);
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_keysToName = crate::rt::Lv::of((member_lit(v_arg_0, "keysToName")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_id = crate::rt::Lv::of((adapters::state_id(&[]) /* state.id */?));
    let mut v_classForm = crate::rt::Lv::of(arr(vec![crate::lit!("form-check"), crate::lit!("form-switch")]));
    let mut v_classLabel = crate::rt::Lv::of(arr(vec![crate::lit!("form-check-label")]));
    let mut v_classFormControl = crate::rt::Lv::of(arr(vec![crate::lit!("form-check-input")]));
    if ((truthy(&*v_showValidity)) && (truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
        crate::rt::put_v(&mut *v_called_11, method_call(&*v_classFormControl, &crate::lit!("push"), &[crate::lit!("is-invalid")], false, false, "classFormControl.push")?);
    }
    if ((truthy(&*v_showValidity)) && !(truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
        crate::rt::put_v(&mut *v_called_12, method_call(&*v_classForm, &crate::lit!("push"), &[crate::lit!("was-validated")], false, false, "classForm.push")?);
    }
    let mut v_currentChecked = crate::rt::Lv::of(not(&not(&V::Bool(truthy(&*v_value)))));
    if ((strict_eq(&*v_keysToName, &V::Null)) || matches!(*v_keysToName, V::Undef)) {
        crate::rt::put_v(&mut *v_called_13, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_13, call_text(&*v_keysToName, &[v_storeKeys.clone()], "keysToName")?);
    }
    let mut v_prop_14 = crate::rt::Lv::of(proc_value(p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""));
    let mut v_port_15 = crate::rt::Lv::of(adapters::element(crate::lit!("input"), &[("type", crate::lit!("checkbox")), ("className", string_join(&*v_classFormControl, &crate::lit!(" "))?), ("id", add(&crate::lit!("uis-"), &*v_id)?), ("role", crate::lit!("switch")), ("checked", v_currentChecked.clone()), ("required", v_required.clone()), ("name", v_called_13.clone()), ("onChange", v_prop_14.clone())], &[], "")?);
    let mut v_port_16 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
    let mut v_port_17 = crate::rt::Lv::of(adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Required_Required, vec![], "Required"), 2209869151, t_Required_Required as usize), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?);
    let mut v_port_18 = crate::rt::Lv::of(adapters::element(crate::lit!("label"), &[("className", string_join(&*v_classLabel, &crate::lit!(" "))?), ("htmlFor", add(&crate::lit!("uis-"), &*v_id)?)], &[v_port_16.clone(), v_port_17.clone()], "")?);
    let mut v_port_19 = crate::rt::Lv::of(adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), 2209869151, t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as usize), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("className", string_join(&*v_classForm, &crate::lit!(" "))?)], &[v_port_15.clone(), v_port_18.clone(), v_port_19.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// BoolRenderer (packages/ds-bootstrap/src/Widgets/OptionsBoolean/OptionsBoolean.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsBoolean/OptionsBoolean.tsx:11#BoolRenderer
pub fn p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_called_11 = crate::rt::Lv::undef();
    let mut v_called_12 = crate::rt::Lv::undef();
    let mut v_called_13 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("showValidity"), &V::Null)?);
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_keysToName = crate::rt::Lv::of((member_lit(v_arg_0, "keysToName")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_id = crate::rt::Lv::of((adapters::state_id(&[]) /* state.id */?));
    let mut v_classForm = crate::rt::Lv::of(arr(vec![crate::lit!("form-check"), crate::lit!("form-switch")]));
    let mut v_classLabel = crate::rt::Lv::of(arr(vec![crate::lit!("form-check-label")]));
    let mut v_classFormControl = crate::rt::Lv::of(arr(vec![crate::lit!("form-check-input")]));
    if ((truthy(&*v_showValidity)) && (truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
        crate::rt::put_v(&mut *v_called_11, method_call(&*v_classFormControl, &crate::lit!("push"), &[crate::lit!("is-invalid")], false, false, "classFormControl.push")?);
    }
    if ((truthy(&*v_showValidity)) && !(truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
        crate::rt::put_v(&mut *v_called_12, method_call(&*v_classForm, &crate::lit!("push"), &[crate::lit!("was-validated")], false, false, "classForm.push")?);
    }
    let mut v_currentChecked = crate::rt::Lv::of(not(&not(&V::Bool(truthy(&*v_value)))));
    if ((strict_eq(&*v_keysToName, &V::Null)) || matches!(*v_keysToName, V::Undef)) {
        crate::rt::put_v(&mut *v_called_13, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_13, call_text(&*v_keysToName, &[v_storeKeys.clone()], "keysToName")?);
    }
    let mut v_prop_14 = crate::rt::Lv::of(proc_value(p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""));
    let mut v_port_15 = crate::rt::Lv::of(adapters::element(crate::lit!("input"), &[("type", crate::lit!("checkbox")), ("className", string_join(&*v_classFormControl, &crate::lit!(" "))?), ("id", add(&crate::lit!("uis-"), &*v_id)?), ("role", crate::lit!("switch")), ("checked", v_currentChecked.clone()), ("required", v_required.clone()), ("name", v_called_13.clone()), ("onChange", v_prop_14.clone())], &[], "")?);
    let mut v_port_16 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
    let mut v_port_17 = crate::rt::Lv::of(adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Required_Required, vec![], "Required"), 2209869151, t_Required_Required as usize), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?);
    let mut v_port_18 = crate::rt::Lv::of(adapters::element(crate::lit!("label"), &[("className", string_join(&*v_classLabel, &crate::lit!(" "))?), ("htmlFor", add(&crate::lit!("uis-"), &*v_id)?)], &[v_port_16.clone(), v_port_17.clone()], "")?);
    let mut v_port_19 = crate::rt::Lv::of(adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), 2209869151, t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as usize), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("className", string_join(&*v_classForm, &crate::lit!(" "))?)], &[v_port_15.clone(), v_port_18.clone(), v_port_19.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_classForm = crate::rt::Lv::undef();
    let mut v_classLabel = crate::rt::Lv::undef();
    let mut v_classFormControl = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_port_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_port_17 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_keysToName = crate::rt::Lv::of((member_lit(v_arg_0, "keysToName")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_oneOfVal = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("oneOf")])], "schema.getIn")?));
    if !(truthy(&*v_oneOfVal)) {
        return Ok(V::Null);
    } else {
        crate::rt::put_v(&mut *v_classForm, arr(vec![crate::lit!("form-check")]));
        crate::rt::put_v(&mut *v_classLabel, arr(vec![crate::lit!("form-check-label")]));
        crate::rt::put_v(&mut *v_classFormControl, arr(vec![crate::lit!("form-check-input")]));
        if ((truthy(&*v_showValidity)) && (truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
            crate::rt::put_v(&mut *v_port_11, adapters::lib_method("immutable.push", &[v_classFormControl.clone(), crate::lit!("is-invalid")], "classFormControl.push")?);
        }
        if ((truthy(&*v_showValidity)) && !(truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
            crate::rt::put_v(&mut *v_port_12, adapters::lib_method("immutable.push", &[v_classForm.clone(), crate::lit!("was-validated")], "classForm.push")?);
        }
        crate::rt::put_v(&mut *v_port_13, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_port_14, adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Required_Required, vec![], "Required"), 2209869151, t_Required_Required as usize), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_port_15, adapters::element(crate::lit!("label"), &[("className", crate::lit!("form-label d-block"))], &[v_port_13.clone(), v_port_14.clone()], "")?);
        crate::rt::put_v(&mut *v_port_16, adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue, vec![], "OptionsCheckValue"), 2209869151, t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue as usize), p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue as ProcFn), &[("required", v_required.clone()), ("classForm", string_join(&*v_classForm, &crate::lit!(" "))?), ("classLabel", string_join(&*v_classLabel, &crate::lit!(" "))?), ("classFormControl", string_join(&*v_classFormControl, &crate::lit!(" "))?), ("oneOfValues", v_oneOfVal.clone()), ("value", v_value.clone()), ("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone()), ("keysToName", v_keysToName.clone()), ("onChange", v_onChange.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_port_17, adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), 2209869151, t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as usize), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
        return Ok((adapters::port("framework.element", &[crate::lit!("div"), V::Null, v_port_15.clone(), v_port_16.clone(), v_port_17.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// OptionsCheck (packages/ds-bootstrap/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:75#OptionsCheck
pub fn p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheck(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_classForm = crate::rt::Lv::undef();
    let mut v_classLabel = crate::rt::Lv::undef();
    let mut v_classFormControl = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_port_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_port_17 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_keysToName = crate::rt::Lv::of((member_lit(v_arg_0, "keysToName")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_oneOfVal = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("oneOf")])], "schema.getIn")?));
    if !(truthy(&*v_oneOfVal)) {
        return Ok(V::Null);
    } else {
        crate::rt::put_v(&mut *v_classForm, arr(vec![crate::lit!("form-check")]));
        crate::rt::put_v(&mut *v_classLabel, arr(vec![crate::lit!("form-check-label")]));
        crate::rt::put_v(&mut *v_classFormControl, arr(vec![crate::lit!("form-check-input")]));
        if ((truthy(&*v_showValidity)) && (truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
            crate::rt::put_v(&mut *v_port_11, adapters::lib_method("immutable.push", &[v_classFormControl.clone(), crate::lit!("is-invalid")], "classFormControl.push")?);
        }
        if ((truthy(&*v_showValidity)) && !(truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
            crate::rt::put_v(&mut *v_port_12, adapters::lib_method("immutable.push", &[v_classForm.clone(), crate::lit!("was-validated")], "classForm.push")?);
        }
        crate::rt::put_v(&mut *v_port_13, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_port_14, adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Required_Required, vec![], "Required"), 2209869151, t_Required_Required as usize), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_port_15, adapters::element(crate::lit!("label"), &[("className", crate::lit!("form-label d-block"))], &[v_port_13.clone(), v_port_14.clone()], "")?);
        crate::rt::put_v(&mut *v_port_16, adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue, vec![], "OptionsCheckValue"), 2209869151, t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue as usize), p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue as ProcFn), &[("required", v_required.clone()), ("classForm", string_join(&*v_classForm, &crate::lit!(" "))?), ("classLabel", string_join(&*v_classLabel, &crate::lit!(" "))?), ("classFormControl", string_join(&*v_classFormControl, &crate::lit!(" "))?), ("oneOfValues", v_oneOfVal.clone()), ("value", v_value.clone()), ("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone()), ("keysToName", v_keysToName.clone()), ("onChange", v_onChange.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_port_17, adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), 2209869151, t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as usize), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
        return Ok((adapters::port("framework.element", &[crate::lit!("div"), V::Null, v_port_15.clone(), v_port_16.clone(), v_port_17.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_classForm = crate::rt::Lv::undef();
    let mut v_classLabel = crate::rt::Lv::undef();
    let mut v_classFormControl = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_port_15 = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_port_19 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_keysToName = crate::rt::Lv::of((member_lit(v_arg_0, "keysToName")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_enumVal = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("enum"), &crate::lit!("enum"), "schema.get")?));
    if !(truthy(&*v_enumVal)) {
        return Ok(V::Null);
    } else {
        crate::rt::put_v(&mut *v_classForm, arr(vec![crate::lit!("form-check")]));
        crate::rt::put_v(&mut *v_classLabel, arr(vec![crate::lit!("form-check-label")]));
        crate::rt::put_v(&mut *v_classFormControl, arr(vec![crate::lit!("form-check-input")]));
        if ((truthy(&*v_showValidity)) && (truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
            crate::rt::put_v(&mut *v_port_11, adapters::lib_method("immutable.push", &[v_classFormControl.clone(), crate::lit!("is-invalid")], "classFormControl.push")?);
        }
        if ((truthy(&*v_showValidity)) && !(truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
            crate::rt::put_v(&mut *v_port_12, adapters::lib_method("immutable.push", &[v_classForm.clone(), crate::lit!("was-validated")], "classForm.push")?);
        }
        crate::rt::put_v(&mut *v_port_13, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_port_14, adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Required_Required, vec![], "Required"), 2209869151, t_Required_Required as usize), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_port_15, adapters::element(crate::lit!("label"), &[("className", crate::lit!("form-label d-block"))], &[v_port_13.clone(), v_port_14.clone()], "")?);
        if (truthy(&*v_enumVal)) {
            crate::rt::put_v(&mut *v_t_18, (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_enumVal.clone(), proc_value(p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_194, vec![v_classForm.clone(), v_classLabel.clone(), v_required.clone(), v_classFormControl.clone(), v_value.clone(), v_onChange.clone(), v_keysToName.clone(), v_storeKeys.clone(), v_schema.clone()], "")], "enumVal.map")?)], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_18, V::Null);
        }
        crate::rt::put_v(&mut *v_port_19, adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), 2209869151, t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as usize), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
        return Ok((adapters::port("framework.element", &[crate::lit!("div"), V::Null, v_port_15.clone(), v_t_18.clone(), v_port_19.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// OptionsRadio (packages/ds-bootstrap/src/Widgets/OptionsRadio/OptionsRadio.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsRadio/OptionsRadio.tsx:43#OptionsRadio
pub fn p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_classForm = crate::rt::Lv::undef();
    let mut v_classLabel = crate::rt::Lv::undef();
    let mut v_classFormControl = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_port_14 = crate::rt::Lv::undef();
    let mut v_port_15 = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_port_19 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_keysToName = crate::rt::Lv::of((member_lit(v_arg_0, "keysToName")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_enumVal = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("enum"), &crate::lit!("enum"), "schema.get")?));
    if !(truthy(&*v_enumVal)) {
        return Ok(V::Null);
    } else {
        crate::rt::put_v(&mut *v_classForm, arr(vec![crate::lit!("form-check")]));
        crate::rt::put_v(&mut *v_classLabel, arr(vec![crate::lit!("form-check-label")]));
        crate::rt::put_v(&mut *v_classFormControl, arr(vec![crate::lit!("form-check-input")]));
        if ((truthy(&*v_showValidity)) && (truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
            crate::rt::put_v(&mut *v_port_11, adapters::lib_method("immutable.push", &[v_classFormControl.clone(), crate::lit!("is-invalid")], "classFormControl.push")?);
        }
        if ((truthy(&*v_showValidity)) && !(truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
            crate::rt::put_v(&mut *v_port_12, adapters::lib_method("immutable.push", &[v_classForm.clone(), crate::lit!("was-validated")], "classForm.push")?);
        }
        crate::rt::put_v(&mut *v_port_13, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_port_14, adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Required_Required, vec![], "Required"), 2209869151, t_Required_Required as usize), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_port_15, adapters::element(crate::lit!("label"), &[("className", crate::lit!("form-label d-block"))], &[v_port_13.clone(), v_port_14.clone()], "")?);
        if (truthy(&*v_enumVal)) {
            crate::rt::put_v(&mut *v_t_18, (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_enumVal.clone(), proc_value(p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_194, vec![v_classForm.clone(), v_classLabel.clone(), v_required.clone(), v_classFormControl.clone(), v_value.clone(), v_onChange.clone(), v_keysToName.clone(), v_storeKeys.clone(), v_schema.clone()], "")], "enumVal.map")?)], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_18, V::Null);
        }
        crate::rt::put_v(&mut *v_port_19, adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), 2209869151, t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as usize), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
        return Ok((adapters::port("framework.element", &[crate::lit!("div"), V::Null, v_port_15.clone(), v_t_18.clone(), v_port_19.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_Select_Select_Select (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_Select_Select_Select(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_Select_Select_Select(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_classForm = crate::rt::Lv::undef();
    let mut v_classFormParent = crate::rt::Lv::undef();
    let mut v_port_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_port_17 = crate::rt::Lv::undef();
    let mut v_currentValue = crate::rt::Lv::undef();
    let mut v_port_19 = crate::rt::Lv::undef();
    let mut v_port_20 = crate::rt::Lv::undef();
    let mut v_port_21 = crate::rt::Lv::undef();
    let mut v_called_22 = crate::rt::Lv::undef();
    let mut v_prop_23 = crate::rt::Lv::undef();
    let mut v_t_26 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_port_28 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_keysToName = crate::rt::Lv::of((member_lit(v_arg_0, "keysToName")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_uid = crate::rt::Lv::of((adapters::state_id(&[]) /* state.id */?));
    let mut v_enum_val = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("enum"), &crate::lit!("enum"), "schema.get")?));
    let mut v_r_12 = crate::rt::Lv::of(p_UIMeta_useUIMeta(&[], &[])?);
    let mut v_check_13 = crate::rt::Lv::of(destructure(&*v_r_12, &crate::lit!("t"), &V::Null)?);
    let mut v_t = crate::rt::Lv::of((member_lit(&*v_r_12, "t")?));
    if !(truthy(&*v_enum_val)) {
        return Ok(V::Null);
    } else if !(truthy(&*v_schema)) {
        return Ok(V::Null);
    } else {
        crate::rt::put_v(&mut *v_classForm, arr(vec![crate::lit!("form-select")]));
        crate::rt::put_v(&mut *v_classFormParent, arr(vec![crate::lit!("")]));
        if ((truthy(&*v_showValidity)) && (truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
            crate::rt::put_v(&mut *v_port_15, adapters::lib_method("immutable.push", &[v_classForm.clone(), crate::lit!("is-invalid")], "classForm.push")?);
        }
        if ((truthy(&*v_showValidity)) && !(truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
            crate::rt::put_v(&mut *v_port_16, adapters::lib_method("immutable.push", &[v_classForm.clone(), crate::lit!("was-validated")], "classForm.push")?);
        }
        if truthy(&not(&is_undefined(&*v_value))) {
            crate::rt::put_v(&mut *v_t_18, v_value.clone());
        } else {
            crate::rt::put_v(&mut *v_port_17, adapters::im_get_slot(&*v_schema, crate::slot!("default"), &crate::lit!("default"), "schema.get")?);
            crate::rt::put_v(&mut *v_t_18, (if (truthy(&*v_port_17)) { v_port_17.clone() } else { crate::lit!("") }));
        }
        crate::rt::put_v(&mut *v_currentValue, v_t_18.clone());
        crate::rt::put_v(&mut *v_port_19, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_port_20, adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Required_Required, vec![], "Required"), 2209869151, t_Required_Required as usize), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_port_21, adapters::element(crate::lit!("label"), &[("className", crate::lit!("form-label")), ("htmlFor", add(&crate::lit!("uis-"), &*v_uid)?)], &[v_port_19.clone(), v_port_20.clone()], "")?);
        if ((strict_eq(&*v_keysToName, &V::Null)) || matches!(*v_keysToName, V::Undef)) {
            crate::rt::put_v(&mut *v_called_22, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_called_22, call_text(&*v_keysToName, &[v_storeKeys.clone()], "keysToName")?);
        }
        crate::rt::put_v(&mut *v_prop_23, proc_value(p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""));
        if (truthy(&*v_enum_val)) {
            crate::rt::put_v(&mut *v_t_26, (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_enum_val.clone(), proc_value(p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_196, vec![v_t.clone(), v_schema.clone()], "")], "enum_val.map")?)], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_26, V::Null);
        }
        crate::rt::put_v(&mut *v_port_27, adapters::element(crate::lit!("select"), &[("id", add(&crate::lit!("uis-"), &*v_uid)?), ("value", v_currentValue.clone()), ("className", string_join(&*v_classForm, &crate::lit!(" "))?), ("name", v_called_22.clone()), ("onChange", v_prop_23.clone())], &[v_t_26.clone()], "")?);
        crate::rt::put_v(&mut *v_port_28, adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), 2209869151, t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as usize), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
        return Ok((adapters::element(crate::lit!("div"), &[("className", string_join(&*v_classFormParent, &crate::lit!(" "))?)], &[v_port_21.clone(), v_port_27.clone(), v_port_28.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// Select (packages/ds-bootstrap/src/Widgets/Select/Select.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/Select.tsx:11#Select
pub fn p_ds_bootstrap_src_Widgets_Select_Select_Select(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Widgets_Select_Select_Select(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_classForm = crate::rt::Lv::undef();
    let mut v_classFormParent = crate::rt::Lv::undef();
    let mut v_port_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_port_17 = crate::rt::Lv::undef();
    let mut v_currentValue = crate::rt::Lv::undef();
    let mut v_port_19 = crate::rt::Lv::undef();
    let mut v_port_20 = crate::rt::Lv::undef();
    let mut v_port_21 = crate::rt::Lv::undef();
    let mut v_called_22 = crate::rt::Lv::undef();
    let mut v_prop_23 = crate::rt::Lv::undef();
    let mut v_t_26 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_port_28 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_keysToName = crate::rt::Lv::of((member_lit(v_arg_0, "keysToName")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_uid = crate::rt::Lv::of((adapters::state_id(&[]) /* state.id */?));
    let mut v_enum_val = crate::rt::Lv::of((adapters::im_get_slot(&*v_schema, crate::slot!("enum"), &crate::lit!("enum"), "schema.get")?));
    let mut v_r_12 = crate::rt::Lv::of(p_UIMeta_useUIMeta(&[], &[])?);
    let mut v_check_13 = crate::rt::Lv::of(destructure(&*v_r_12, &crate::lit!("t"), &V::Null)?);
    let mut v_t = crate::rt::Lv::of((member_lit(&*v_r_12, "t")?));
    if !(truthy(&*v_enum_val)) {
        return Ok(V::Null);
    } else if !(truthy(&*v_schema)) {
        return Ok(V::Null);
    } else {
        crate::rt::put_v(&mut *v_classForm, arr(vec![crate::lit!("form-select")]));
        crate::rt::put_v(&mut *v_classFormParent, arr(vec![crate::lit!("")]));
        if ((truthy(&*v_showValidity)) && (truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
            crate::rt::put_v(&mut *v_port_15, adapters::lib_method("immutable.push", &[v_classForm.clone(), crate::lit!("is-invalid")], "classForm.push")?);
        }
        if ((truthy(&*v_showValidity)) && !(truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
            crate::rt::put_v(&mut *v_port_16, adapters::lib_method("immutable.push", &[v_classForm.clone(), crate::lit!("was-validated")], "classForm.push")?);
        }
        if truthy(&not(&is_undefined(&*v_value))) {
            crate::rt::put_v(&mut *v_t_18, v_value.clone());
        } else {
            crate::rt::put_v(&mut *v_port_17, adapters::im_get_slot(&*v_schema, crate::slot!("default"), &crate::lit!("default"), "schema.get")?);
            crate::rt::put_v(&mut *v_t_18, (if (truthy(&*v_port_17)) { v_port_17.clone() } else { crate::lit!("") }));
        }
        crate::rt::put_v(&mut *v_currentValue, v_t_18.clone());
        crate::rt::put_v(&mut *v_port_19, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_port_20, adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Required_Required, vec![], "Required"), 2209869151, t_Required_Required as usize), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_port_21, adapters::element(crate::lit!("label"), &[("className", crate::lit!("form-label")), ("htmlFor", add(&crate::lit!("uis-"), &*v_uid)?)], &[v_port_19.clone(), v_port_20.clone()], "")?);
        if ((strict_eq(&*v_keysToName, &V::Null)) || matches!(*v_keysToName, V::Undef)) {
            crate::rt::put_v(&mut *v_called_22, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_called_22, call_text(&*v_keysToName, &[v_storeKeys.clone()], "keysToName")?);
        }
        crate::rt::put_v(&mut *v_prop_23, proc_value(p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""));
        if (truthy(&*v_enum_val)) {
            crate::rt::put_v(&mut *v_t_26, (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_enum_val.clone(), proc_value(p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_196, vec![v_t.clone(), v_schema.clone()], "")], "enum_val.map")?)], "")?));
        } else {
            crate::rt::put_v(&mut *v_t_26, V::Null);
        }
        crate::rt::put_v(&mut *v_port_27, adapters::element(crate::lit!("select"), &[("id", add(&crate::lit!("uis-"), &*v_uid)?), ("value", v_currentValue.clone()), ("className", string_join(&*v_classForm, &crate::lit!(" "))?), ("name", v_called_22.clone()), ("onChange", v_prop_23.clone())], &[v_t_26.clone()], "")?);
        crate::rt::put_v(&mut *v_port_28, adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), 2209869151, t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as usize), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
        return Ok((adapters::element(crate::lit!("div"), &[("className", string_join(&*v_classFormParent, &crate::lit!(" "))?)], &[v_port_21.clone(), v_port_27.clone(), v_port_28.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SelectMulti (made once)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/SelectMulti.tsx:13#SelectMulti (made once)
pub fn p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_2, p_extractValue_extractValue(&[], &[(p_memo_memo(&[], &[crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197, vec![], ""), 2209869151, t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197 as usize)])?)])?);
        let _ = put(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SimpleList (made once)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/SimpleList/SimpleList.tsx:13#SimpleList (made once)
pub fn p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_2, p_extractValue_extractValue(&[], &[(p_memo_memo(&[], &[crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198, vec![], ""), 2209869151, t_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198 as usize)])?)])?);
        let _ = put(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_TextField_TextField_convertStringToNumber (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_TextField_TextField_convertStringToNumber(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_TextField_TextField_convertStringToNumber(bound, a_0, a_1)); }
    let v_value: &V = a_0;
    let v_type: &V = a_1;
    let mut v_port_2 = crate::rt::Lv::undef();
    if (strict_eq(v_type, &crate::lit!("number"))) {
        if (truthy(&(adapters::port("js.isNaN", &[(match (v_value,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) * 1.0_f64)), _ => arith("mul", v_value, &n(1.0_f64))? })], "isNaN")?))) {
            crate::rt::put_v(&mut *v_port_2, adapters::port("js.console.error", &[crate::lit!("Invalid Type: input not a number in")], "console.error")?);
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
/// convertStringToNumber (packages/ds-bootstrap/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/TextField/TextField.tsx:19#convertStringToNumber
pub fn p_ds_bootstrap_src_Widgets_TextField_TextField_convertStringToNumber(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Widgets_TextField_TextField_convertStringToNumber(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let v_type = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_2 = crate::rt::Lv::undef();
    if (strict_eq(v_type, &crate::lit!("number"))) {
        if (truthy(&(adapters::port("js.isNaN", &[(match (v_value,) { (V::Num(scalar_0),) => V::Num(((*scalar_0) * 1.0_f64)), _ => arith("mul", v_value, &n(1.0_f64))? })], "isNaN")?))) {
            crate::rt::put_v(&mut *v_port_2, adapters::port("js.console.error", &[crate::lit!("Invalid Type: input not a number in")], "console.error")?);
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

/// typed entry of ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_called_15 = crate::rt::Lv::undef();
    let mut v_called_16 = crate::rt::Lv::undef();
    let mut v_called_21 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_part_4 = crate::rt::Lv::of(member_lit(v_arg_0, "multiline")?);
    if matches!(*v_part_4, V::Undef) {
        crate::rt::put_v(&mut *v_part_4, V::Bool(false));
    }
    let mut v_multiline = crate::rt::Lv::of(v_part_4.clone());
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_keysToName = crate::rt::Lv::of((member_lit(v_arg_0, "keysToName")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_type = crate::rt::Lv::of((member_lit(v_arg_0, "type")?));
    let mut v_rows = crate::rt::Lv::of((member_lit(v_arg_0, "rows")?));
    let mut v_format = crate::rt::Lv::of((method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("format")], false, false, "schema.get")?));
    let mut v_uid = crate::rt::Lv::of((adapters::state_id(&[]) /* state.id */?));
    let mut v_Renderer = crate::rt::Lv::of(crate::lit!("input"));
    if (truthy(&*v_multiline)) {
        crate::rt::put_v(&mut *v_Renderer, crate::lit!("textarea"));
    }
    let mut v_classFormGroup = crate::rt::Lv::of(arr(vec![]));
    let mut v_classFormControl = crate::rt::Lv::of(arr(vec![crate::lit!("form-control")]));
    if ((truthy(&*v_showValidity)) && (truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
        crate::rt::put_v(&mut *v_called_15, method_call(&*v_classFormControl, &crate::lit!("push"), &[crate::lit!("is-invalid")], false, false, "classFormControl.push")?);
    }
    if ((truthy(&*v_showValidity)) && !(truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
        crate::rt::put_v(&mut *v_called_16, method_call(&*v_classFormGroup, &crate::lit!("push"), &[crate::lit!("was-validated")], false, false, "classFormGroup.push")?);
    }
    let mut v_inputPropsFromSchema = crate::rt::Lv::of((adapters::derived(&[proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199, vec![v_schema.clone()], ""), arr(vec![v_schema.clone()])]) /* state.derived */?));
    let mut v_port_18 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
    let mut v_port_19 = crate::rt::Lv::of(adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Required_Required, vec![], "Required"), 2209869151, t_Required_Required as usize), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?);
    let mut v_port_20 = crate::rt::Lv::of(adapters::element(crate::lit!("label"), &[("className", crate::lit!("form-label")), ("htmlFor", add(&crate::lit!("uis-"), &*v_uid)?)], &[v_port_18.clone(), v_port_19.clone()], "")?);
    if ((strict_eq(&*v_keysToName, &V::Null)) || matches!(*v_keysToName, V::Undef)) {
        crate::rt::put_v(&mut *v_called_21, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_21, call_text(&*v_keysToName, &[v_storeKeys.clone()], "keysToName")?);
    }
    let mut v_prop_22 = crate::rt::Lv::of(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_200, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""));
    let mut v_port_23 = crate::rt::Lv::of(adapters::port("framework.element", &[v_Renderer.clone(), merge_then(&[obj_lit(vec![("id", add(&crate::lit!("uis-"), &*v_uid)?), ("className", string_join(&*v_classFormControl, &crate::lit!(" "))?), ("type", (if (truthy(&*v_format)) { v_format.clone() } else { v_type.clone() })), ("required", v_required.clone()), ("rows", v_rows.clone()), ("name", v_called_21.clone())]), v_inputPropsFromSchema.clone()], vec![("value", (if ((type_is(&*v_value, "string")) || (type_is(&*v_value, "number"))) { v_value.clone() } else { crate::lit!("") })), ("onChange", v_prop_22.clone())])?], "")?);
    let mut v_port_24 = crate::rt::Lv::of(adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), 2209869151, t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as usize), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("className", string_join(&*v_classFormGroup, &crate::lit!(" "))?)], &[v_port_20.clone(), v_port_23.clone(), v_port_24.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// StringRenderer (packages/ds-bootstrap/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/TextField/TextField.tsx:30#StringRenderer
pub fn p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_called_15 = crate::rt::Lv::undef();
    let mut v_called_16 = crate::rt::Lv::undef();
    let mut v_called_21 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_part_4 = crate::rt::Lv::of(member_lit(v_arg_0, "multiline")?);
    if matches!(*v_part_4, V::Undef) {
        crate::rt::put_v(&mut *v_part_4, V::Bool(false));
    }
    let mut v_multiline = crate::rt::Lv::of(v_part_4.clone());
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_keysToName = crate::rt::Lv::of((member_lit(v_arg_0, "keysToName")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_type = crate::rt::Lv::of((member_lit(v_arg_0, "type")?));
    let mut v_rows = crate::rt::Lv::of((member_lit(v_arg_0, "rows")?));
    let mut v_format = crate::rt::Lv::of((method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("format")], false, false, "schema.get")?));
    let mut v_uid = crate::rt::Lv::of((adapters::state_id(&[]) /* state.id */?));
    let mut v_Renderer = crate::rt::Lv::of(crate::lit!("input"));
    if (truthy(&*v_multiline)) {
        crate::rt::put_v(&mut *v_Renderer, crate::lit!("textarea"));
    }
    let mut v_classFormGroup = crate::rt::Lv::of(arr(vec![]));
    let mut v_classFormControl = crate::rt::Lv::of(arr(vec![crate::lit!("form-control")]));
    if ((truthy(&*v_showValidity)) && (truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
        crate::rt::put_v(&mut *v_called_15, method_call(&*v_classFormControl, &crate::lit!("push"), &[crate::lit!("is-invalid")], false, false, "classFormControl.push")?);
    }
    if ((truthy(&*v_showValidity)) && !(truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
        crate::rt::put_v(&mut *v_called_16, method_call(&*v_classFormGroup, &crate::lit!("push"), &[crate::lit!("was-validated")], false, false, "classFormGroup.push")?);
    }
    let mut v_inputPropsFromSchema = crate::rt::Lv::of((adapters::derived(&[proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199, vec![v_schema.clone()], ""), arr(vec![v_schema.clone()])]) /* state.derived */?));
    let mut v_port_18 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
    let mut v_port_19 = crate::rt::Lv::of(adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Required_Required, vec![], "Required"), 2209869151, t_Required_Required as usize), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?);
    let mut v_port_20 = crate::rt::Lv::of(adapters::element(crate::lit!("label"), &[("className", crate::lit!("form-label")), ("htmlFor", add(&crate::lit!("uis-"), &*v_uid)?)], &[v_port_18.clone(), v_port_19.clone()], "")?);
    if ((strict_eq(&*v_keysToName, &V::Null)) || matches!(*v_keysToName, V::Undef)) {
        crate::rt::put_v(&mut *v_called_21, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_21, call_text(&*v_keysToName, &[v_storeKeys.clone()], "keysToName")?);
    }
    let mut v_prop_22 = crate::rt::Lv::of(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_200, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""));
    let mut v_port_23 = crate::rt::Lv::of(adapters::port("framework.element", &[v_Renderer.clone(), merge_then(&[obj_lit(vec![("id", add(&crate::lit!("uis-"), &*v_uid)?), ("className", string_join(&*v_classFormControl, &crate::lit!(" "))?), ("type", (if (truthy(&*v_format)) { v_format.clone() } else { v_type.clone() })), ("required", v_required.clone()), ("rows", v_rows.clone()), ("name", v_called_21.clone())]), v_inputPropsFromSchema.clone()], vec![("value", (if ((type_is(&*v_value, "string")) || (type_is(&*v_value, "number"))) { v_value.clone() } else { crate::lit!("") })), ("onChange", v_prop_22.clone())])?], "")?);
    let mut v_port_24 = crate::rt::Lv::of(adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), 2209869151, t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as usize), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("className", string_join(&*v_classFormGroup, &crate::lit!(" "))?)], &[v_port_20.clone(), v_port_23.clone(), v_port_24.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema")])], "")?));
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), 2209869151, t_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer as usize), p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer as ProcFn), merge_then(&[v_props.clone()], vec![("schema", v_schema.clone()), ("type", crate::lit!("number"))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// NumberRenderer (packages/ds-bootstrap/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/TextField/TextField.tsx:92#NumberRenderer
pub fn p_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Widgets_TextField_TextField_NumberRenderer(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema")])], "")?));
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), 2209869151, t_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer as usize), p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer as ProcFn), merge_then(&[v_props.clone()], vec![("schema", v_schema.clone()), ("type", crate::lit!("number"))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema")])], "")?));
    let mut v_called_4 = crate::rt::Lv::of(method_call(&*v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("rows")])], false, false, "schema.getIn")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), 2209869151, t_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer as usize), p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer as ProcFn), merge_then(&[v_props.clone()], vec![("schema", v_schema.clone()), ("rows", v_called_4.clone()), ("multiline", V::Bool(true))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// TextRenderer (packages/ds-bootstrap/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/TextField/TextField.tsx:82#TextRenderer
pub fn p_ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Widgets_TextField_TextField_TextRenderer(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("schema")])], "")?));
    let mut v_called_4 = crate::rt::Lv::of(method_call(&*v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("rows")])], false, false, "schema.getIn")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), 2209869151, t_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer as usize), p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer as ProcFn), merge_then(&[v_props.clone()], vec![("schema", v_schema.clone()), ("rows", v_called_4.clone()), ("multiline", V::Bool(true))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Binding_Components_Components_MyFallbackComponent (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Binding_Components_Components_MyFallbackComponent(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Binding_Components_Components_MyFallbackComponent(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("type"), &V::Null)?);
    let mut v_type = crate::rt::Lv::of((member_lit(v_arg_0, "type")?));
    let mut v_widget = crate::rt::Lv::of((member_lit(v_arg_0, "widget")?));
    let mut v_port_5 = crate::rt::Lv::of(adapters::port("framework.element", &[crate::lit!("p"), V::Null, (adapters::port("framework.element", &[crate::lit!("strong"), V::Null, crate::lit!("System Error in Widget!")], "")?)], "")?);
    let mut v_port_7 = crate::rt::Lv::of(adapters::port("framework.element", &[crate::lit!("p"), V::Null, (adapters::port("framework.element", &[crate::lit!("strong"), V::Null, crate::lit!("Type:")], "")?), crate::lit!(" "), v_type.clone()], "")?);
    let mut v_port_9 = crate::rt::Lv::of(adapters::port("framework.element", &[crate::lit!("p"), V::Null, (adapters::port("framework.element", &[crate::lit!("strong"), V::Null, crate::lit!("Widget:")], "")?), crate::lit!(" "), v_widget.clone()], "")?);
    return Ok((adapters::port("framework.element", &[crate::lit!("div"), V::Null, v_port_5.clone(), v_port_7.clone(), v_port_9.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// MyFallbackComponent (packages/ds-bootstrap/src/Binding/Components/Components.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Binding/Components/Components.tsx:6#MyFallbackComponent
pub fn p_ds_bootstrap_src_Binding_Components_Components_MyFallbackComponent(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Binding_Components_Components_MyFallbackComponent(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("type"), &V::Null)?);
    let mut v_type = crate::rt::Lv::of((member_lit(v_arg_0, "type")?));
    let mut v_widget = crate::rt::Lv::of((member_lit(v_arg_0, "widget")?));
    let mut v_port_5 = crate::rt::Lv::of(adapters::port("framework.element", &[crate::lit!("p"), V::Null, (adapters::port("framework.element", &[crate::lit!("strong"), V::Null, crate::lit!("System Error in Widget!")], "")?)], "")?);
    let mut v_port_7 = crate::rt::Lv::of(adapters::port("framework.element", &[crate::lit!("p"), V::Null, (adapters::port("framework.element", &[crate::lit!("strong"), V::Null, crate::lit!("Type:")], "")?), crate::lit!(" "), v_type.clone()], "")?);
    let mut v_port_9 = crate::rt::Lv::of(adapters::port("framework.element", &[crate::lit!("p"), V::Null, (adapters::port("framework.element", &[crate::lit!("strong"), V::Null, crate::lit!("Widget:")], "")?), crate::lit!(" "), v_widget.clone()], "")?);
    return Ok((adapters::port("framework.element", &[crate::lit!("div"), V::Null, v_port_5.clone(), v_port_7.clone(), v_port_9.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_192 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_192(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_192(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_err: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_i: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    let mut v_port_1 = crate::rt::Lv::of(adapters::im_get_slot(&v_err, crate::slot!("error"), &crate::lit!("error"), "err.get")?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::im_get_slot(&v_err, crate::slot!("error"), &crate::lit!("error"), "err.get")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::im_get_slot(&v_err, crate::slot!("context"), &crate::lit!("context"), "err.get")?);
    return Ok((adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText, vec![], "LocaleHelperText"), 2209869151, t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText as usize), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText as ProcFn), &[("key", add(&add(&*v_port_1, &crate::lit!("."))?, &v_i)?), ("schema", v_schema.clone()), ("text", add(&crate::lit!("error."), &*v_port_2)?), ("context", v_port_3.clone()), ("className", crate::lit!("invalid-feedback"))], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_192 (packages/ds-bootstrap/src/Component/LocaleHelperText/LocaleHelperText.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/LocaleHelperText/LocaleHelperText.tsx:30#ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_192
pub fn p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_192(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_err: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_i: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    let mut v_port_1 = crate::rt::Lv::of(adapters::im_get_slot(&v_err, crate::slot!("error"), &crate::lit!("error"), "err.get")?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::im_get_slot(&v_err, crate::slot!("error"), &crate::lit!("error"), "err.get")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::im_get_slot(&v_err, crate::slot!("context"), &crate::lit!("context"), "err.get")?);
    return Ok((adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText, vec![], "LocaleHelperText"), 2209869151, t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText as usize), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_LocaleHelperText as ProcFn), &[("key", add(&add(&*v_port_1, &crate::lit!("."))?, &v_i)?), ("schema", v_schema.clone()), ("text", add(&crate::lit!("error."), &*v_port_2)?), ("context", v_port_3.clone()), ("className", crate::lit!("invalid-feedback"))], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Icons_BaseIcon (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Icons_BaseIcon(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Icons_BaseIcon(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("onClick"), &V::Null)?);
    let mut v_onClick = crate::rt::Lv::of((member_lit(v_arg_0, "onClick")?));
    let mut v_label = crate::rt::Lv::of((member_lit(v_arg_0, "label")?));
    let mut v_iconName = crate::rt::Lv::of((member_lit(v_arg_0, "iconName")?));
    let mut v_btnSize = crate::rt::Lv::of((member_lit(v_arg_0, "btnSize")?));
    let mut v_r_6 = crate::rt::Lv::of(p_UIMeta_useUIMeta(&[], &[])?);
    let mut v_check_7 = crate::rt::Lv::of(destructure(&*v_r_6, &crate::lit!("t"), &V::Null)?);
    let mut v_t = crate::rt::Lv::of((member_lit(&*v_r_6, "t")?));
    let mut v_port_9 = crate::rt::Lv::of(adapters::effect(&[crate::rt::with_typed(proc_value(p_Icons_BaseIcon_lambda_292, vec![], ""), 2876370679, t_Icons_BaseIcon_lambda_292 as usize), arr(vec![])]) /* effect.after-commit */?);
    let mut v_btnScale = crate::rt::Lv::undef();
    if (strict_eq(&*v_btnSize, &crate::lit!("small"))) {
        crate::rt::put_v(&mut *v_btnScale, n(0.5_f64));
    } else if (strict_eq(&*v_btnSize, &crate::lit!("big"))) {
        crate::rt::put_v(&mut *v_btnScale, n(2.0_f64));
    } else if (strict_eq(&*v_btnSize, &crate::lit!("medium"))) {
        crate::rt::put_v(&mut *v_btnScale, n(1.0_f64));
    } else {
        crate::rt::put_v(&mut *v_btnScale, n(1.0_f64));
    }
    let mut v_called_10 = crate::rt::Lv::of(call_text(&*v_t, &[v_label.clone()], "t")?);
    let mut v_port_11 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", v_iconName.clone())], &[], "")?);
    return Ok((adapters::element(crate::lit!("button"), &[("type", crate::lit!("button")), ("className", string_join(&arr(vec![crate::lit!("btn")]), &crate::lit!(" "))?), ("style", obj_lit(vec![("transform", add(&add(&add(&add(&crate::lit!("scale("), &*v_btnScale)?, &crate::lit!(", "))?, &*v_btnScale)?, &crate::lit!(")"))?)])), ("data-toggle", crate::lit!("tooltip")), ("data-placement", crate::lit!("right")), ("title", v_called_10.clone()), ("onClick", v_onClick.clone())], &[v_port_11.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// BaseIcon (packages/ds-bootstrap/src/Component/Icons/Icons.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/Icons/Icons.tsx:13#BaseIcon
pub fn p_Icons_BaseIcon(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_Icons_BaseIcon(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("onClick"), &V::Null)?);
    let mut v_onClick = crate::rt::Lv::of((member_lit(v_arg_0, "onClick")?));
    let mut v_label = crate::rt::Lv::of((member_lit(v_arg_0, "label")?));
    let mut v_iconName = crate::rt::Lv::of((member_lit(v_arg_0, "iconName")?));
    let mut v_btnSize = crate::rt::Lv::of((member_lit(v_arg_0, "btnSize")?));
    let mut v_r_6 = crate::rt::Lv::of(p_UIMeta_useUIMeta(&[], &[])?);
    let mut v_check_7 = crate::rt::Lv::of(destructure(&*v_r_6, &crate::lit!("t"), &V::Null)?);
    let mut v_t = crate::rt::Lv::of((member_lit(&*v_r_6, "t")?));
    let mut v_port_9 = crate::rt::Lv::of(adapters::effect(&[crate::rt::with_typed(proc_value(p_Icons_BaseIcon_lambda_292, vec![], ""), 2876370679, t_Icons_BaseIcon_lambda_292 as usize), arr(vec![])]) /* effect.after-commit */?);
    let mut v_btnScale = crate::rt::Lv::undef();
    if (strict_eq(&*v_btnSize, &crate::lit!("small"))) {
        crate::rt::put_v(&mut *v_btnScale, n(0.5_f64));
    } else if (strict_eq(&*v_btnSize, &crate::lit!("big"))) {
        crate::rt::put_v(&mut *v_btnScale, n(2.0_f64));
    } else if (strict_eq(&*v_btnSize, &crate::lit!("medium"))) {
        crate::rt::put_v(&mut *v_btnScale, n(1.0_f64));
    } else {
        crate::rt::put_v(&mut *v_btnScale, n(1.0_f64));
    }
    let mut v_called_10 = crate::rt::Lv::of(call_text(&*v_t, &[v_label.clone()], "t")?);
    let mut v_port_11 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", v_iconName.clone())], &[], "")?);
    return Ok((adapters::element(crate::lit!("button"), &[("type", crate::lit!("button")), ("className", string_join(&arr(vec![crate::lit!("btn")]), &crate::lit!(" "))?), ("style", obj_lit(vec![("transform", add(&add(&add(&add(&crate::lit!("scale("), &*v_btnScale)?, &crate::lit!(", "))?, &*v_btnScale)?, &crate::lit!(")"))?)])), ("data-toggle", crate::lit!("tooltip")), ("data-placement", crate::lit!("right")), ("title", v_called_10.clone()), ("onClick", v_onClick.clone())], &[v_port_11.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_required) };
    let mut v_field_2 = crate::rt::Lv::of(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193_lambda_293, vec![], "updater"), 2209869151, t_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193_lambda_293 as usize));
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193 (packages/ds-bootstrap/src/Widgets/OptionsBoolean/OptionsBoolean.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsBoolean/OptionsBoolean.tsx:34#ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193
pub fn p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_required) };
    let mut v_field_2 = crate::rt::Lv::of(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193_lambda_293, vec![], "updater"), 2209869151, t_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193_lambda_293 as usize));
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_t_14 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("oneOfValues"), &V::Null)?);
    let mut v_oneOfValues = crate::rt::Lv::of((member_lit(v_arg_0, "oneOfValues")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_keysToName = crate::rt::Lv::of((member_lit(v_arg_0, "keysToName")?));
    let mut v_classLabel = crate::rt::Lv::of((member_lit(v_arg_0, "classLabel")?));
    let mut v_classFormControl = crate::rt::Lv::of((member_lit(v_arg_0, "classFormControl")?));
    let mut v_classForm = crate::rt::Lv::of((member_lit(v_arg_0, "classForm")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    if (truthy(&*v_oneOfValues)) {
        crate::rt::put_v(&mut *v_t_14, (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_oneOfValues.clone(), proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294, vec![v_value.clone(), v_classForm.clone(), v_classLabel.clone(), v_classFormControl.clone(), v_storeKeys.clone(), v_keysToName.clone(), v_onChange.clone(), v_schema.clone(), v_required.clone()], "")], "oneOfValues.map")?)], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_14, V::Null);
    }
    return Ok(v_t_14.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// OptionsCheckValue (packages/ds-bootstrap/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:35#OptionsCheckValue
pub fn p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_14 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("oneOfValues"), &V::Null)?);
    let mut v_oneOfValues = crate::rt::Lv::of((member_lit(v_arg_0, "oneOfValues")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_keysToName = crate::rt::Lv::of((member_lit(v_arg_0, "keysToName")?));
    let mut v_classLabel = crate::rt::Lv::of((member_lit(v_arg_0, "classLabel")?));
    let mut v_classFormControl = crate::rt::Lv::of((member_lit(v_arg_0, "classFormControl")?));
    let mut v_classForm = crate::rt::Lv::of((member_lit(v_arg_0, "classForm")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    if (truthy(&*v_oneOfValues)) {
        crate::rt::put_v(&mut *v_t_14, (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_oneOfValues.clone(), proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294, vec![v_value.clone(), v_classForm.clone(), v_classLabel.clone(), v_classFormControl.clone(), v_storeKeys.clone(), v_keysToName.clone(), v_onChange.clone(), v_schema.clone(), v_required.clone()], "")], "oneOfValues.map")?)], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_14, V::Null);
    }
    return Ok(v_t_14.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_194 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_194(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_194(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_enum_name: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_classForm = V::Undef;
    let v_classForm: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_classForm) };
    let mut ao_h_classLabel = V::Undef;
    let v_classLabel: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_classLabel) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_required) };
    let mut ao_h_classFormControl = V::Undef;
    let v_classFormControl: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_classFormControl) };
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_value) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_onChange) };
    let mut ao_h_keysToName = V::Undef;
    let v_keysToName: &V = if bound.is_empty() { args.get(7).unwrap_or(&ao_undef) } else { bound_lent(bound, 6, &mut ao_h_keysToName) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(8).unwrap_or(&ao_undef) } else { bound_lent(bound, 7, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(9).unwrap_or(&ao_undef) } else { bound_lent(bound, 8, &mut ao_h_schema) };
    let mut v_port_1 = crate::rt::Lv::of(adapters::im_get_slot(&v_schema, crate::slot!("t"), &crate::lit!("t"), "schema.get")?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::lib_method("immutable.insert", &[v_storeKeys.clone(), n(0.0_f64), crate::lit!("widget")], "storeKeys.insert")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::port("immutable.List", &[arr(vec![crate::lit!("enum"), v_enum_name.clone()])], "List")?);
    let mut v_port_5 = crate::rt::Lv::of(adapters::lib_method("immutable.join", &[(adapters::lib_method("immutable.concat", &[v_port_2.clone(), v_port_3.clone()], "")?), crate::lit!(".")], "")?);
    let mut v_port_7 = crate::rt::Lv::of(adapters::port("immutable.Map", &[obj_lit(vec![("relative", (adapters::port("immutable.List", &[arr(vec![crate::lit!("enum"), v_enum_name.clone()])], "List")?))])], "Map")?);
    let mut v_port_8 = crate::rt::Lv::of(adapters::im_get_slot(&v_schema, crate::slot!("ttEnum"), &crate::lit!("ttEnum"), "schema.get")?);
    let mut v_r_9 = crate::rt::Lv::of(p_beautify_beautifyKey(&[], &[v_enum_name.clone(), v_port_8.clone()])?);
    let mut v_port_10 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("schema", v_port_1.clone()), ("text", v_port_5.clone()), ("context", v_port_7.clone()), ("fallback", v_r_9.clone())], &[], "")?);
    return Ok((adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput, vec![], "RadioInput"), 2209869151, t_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput as usize), p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput as ProcFn), &[("key", v_enum_name.clone()), ("classForm", v_classForm.clone()), ("enumName", v_enum_name.clone()), ("classLabel", v_classLabel.clone()), ("required", v_required.clone()), ("classFormControl", v_classFormControl.clone()), ("value", v_value.clone()), ("onChange", v_onChange.clone()), ("keysToName", v_keysToName.clone()), ("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone()), ("label", v_port_10.clone())], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_194 (packages/ds-bootstrap/src/Widgets/OptionsRadio/OptionsRadio.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsRadio/OptionsRadio.tsx:62#ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_194
pub fn p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_194(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_enum_name: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_classForm = V::Undef;
    let v_classForm: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_classForm) };
    let mut ao_h_classLabel = V::Undef;
    let v_classLabel: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_classLabel) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_required) };
    let mut ao_h_classFormControl = V::Undef;
    let v_classFormControl: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_classFormControl) };
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_value) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_onChange) };
    let mut ao_h_keysToName = V::Undef;
    let v_keysToName: &V = if bound.is_empty() { args.get(7).unwrap_or(&ao_undef) } else { bound_lent(bound, 6, &mut ao_h_keysToName) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(8).unwrap_or(&ao_undef) } else { bound_lent(bound, 7, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(9).unwrap_or(&ao_undef) } else { bound_lent(bound, 8, &mut ao_h_schema) };
    let mut v_port_1 = crate::rt::Lv::of(adapters::im_get_slot(&v_schema, crate::slot!("t"), &crate::lit!("t"), "schema.get")?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::lib_method("immutable.insert", &[v_storeKeys.clone(), n(0.0_f64), crate::lit!("widget")], "storeKeys.insert")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::port("immutable.List", &[arr(vec![crate::lit!("enum"), v_enum_name.clone()])], "List")?);
    let mut v_port_5 = crate::rt::Lv::of(adapters::lib_method("immutable.join", &[(adapters::lib_method("immutable.concat", &[v_port_2.clone(), v_port_3.clone()], "")?), crate::lit!(".")], "")?);
    let mut v_port_7 = crate::rt::Lv::of(adapters::port("immutable.Map", &[obj_lit(vec![("relative", (adapters::port("immutable.List", &[arr(vec![crate::lit!("enum"), v_enum_name.clone()])], "List")?))])], "Map")?);
    let mut v_port_8 = crate::rt::Lv::of(adapters::im_get_slot(&v_schema, crate::slot!("ttEnum"), &crate::lit!("ttEnum"), "schema.get")?);
    let mut v_r_9 = crate::rt::Lv::of(p_beautify_beautifyKey(&[], &[v_enum_name.clone(), v_port_8.clone()])?);
    let mut v_port_10 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("schema", v_port_1.clone()), ("text", v_port_5.clone()), ("context", v_port_7.clone()), ("fallback", v_r_9.clone())], &[], "")?);
    return Ok((adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput, vec![], "RadioInput"), 2209869151, t_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput as usize), p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput as ProcFn), &[("key", v_enum_name.clone()), ("classForm", v_classForm.clone()), ("enumName", v_enum_name.clone()), ("classLabel", v_classLabel.clone()), ("required", v_required.clone()), ("classFormControl", v_classFormControl.clone()), ("value", v_value.clone()), ("onChange", v_onChange.clone()), ("keysToName", v_keysToName.clone()), ("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone()), ("label", v_port_10.clone())], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_required) };
    let mut v_target = crate::rt::Lv::of(member_lit(&v_e, "target")?);
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", proc_value(p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195_lambda_295, vec![v_target.clone()], "updater")), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195 (packages/ds-bootstrap/src/Widgets/Select/Select.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/Select.tsx:38#ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195
pub fn p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_required) };
    let mut v_target = crate::rt::Lv::of(member_lit(&v_e, "target")?);
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", proc_value(p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195_lambda_295, vec![v_target.clone()], "updater")), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_Select_Select_Select_lambda_196 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_196(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_196(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_enum_name: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_t = V::Undef;
    let v_t: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_t) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_schema) };
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_s = crate::rt::Lv::of(add(&v_enum_name, &crate::lit!(""))?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::port("immutable.Map", &[obj_lit(vec![("relative", (adapters::port("immutable.List", &[arr(vec![crate::lit!("enum"), v_s.clone()])], "List")?))])], "Map")?);
    let mut v_port_4 = crate::rt::Lv::of(adapters::im_get_slot(&v_schema, crate::slot!("t"), &crate::lit!("t"), "schema.get")?);
    let mut v_Translated = crate::rt::Lv::of((call_text(&v_t, &[v_s.clone(), v_port_3.clone(), v_port_4.clone()], "t")?));
    if ((type_is(&*v_Translated, "string")) || (type_is(&*v_Translated, "number"))) {
        crate::rt::put_v(&mut *v_t_7, v_Translated.clone());
    } else {
        crate::rt::put_v(&mut *v_port_5, adapters::im_get_slot(&v_schema, crate::slot!("ttEnum"), &crate::lit!("ttEnum"), "schema.get")?);
        crate::rt::put_v(&mut *v_t_7, (p_beautify_beautifyKey(&[], &[v_s.clone(), v_port_5.clone()])?));
    }
    return Ok((adapters::element(crate::lit!("option"), &[("key", v_enum_name.clone()), ("value", v_enum_name.clone())], &[v_t_7.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_Select_Select_Select_lambda_196 (packages/ds-bootstrap/src/Widgets/Select/Select.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/Select.tsx:51#ds_bootstrap_src_Widgets_Select_Select_Select_lambda_196
pub fn p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_196(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_enum_name: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_t = V::Undef;
    let v_t: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_t) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_schema) };
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_s = crate::rt::Lv::of(add(&v_enum_name, &crate::lit!(""))?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::port("immutable.Map", &[obj_lit(vec![("relative", (adapters::port("immutable.List", &[arr(vec![crate::lit!("enum"), v_s.clone()])], "List")?))])], "Map")?);
    let mut v_port_4 = crate::rt::Lv::of(adapters::im_get_slot(&v_schema, crate::slot!("t"), &crate::lit!("t"), "schema.get")?);
    let mut v_Translated = crate::rt::Lv::of((call_text(&v_t, &[v_s.clone(), v_port_3.clone(), v_port_4.clone()], "t")?));
    if ((type_is(&*v_Translated, "string")) || (type_is(&*v_Translated, "number"))) {
        crate::rt::put_v(&mut *v_t_7, v_Translated.clone());
    } else {
        crate::rt::put_v(&mut *v_port_5, adapters::im_get_slot(&v_schema, crate::slot!("ttEnum"), &crate::lit!("ttEnum"), "schema.get")?);
        crate::rt::put_v(&mut *v_t_7, (p_beautify_beautifyKey(&[], &[v_s.clone(), v_port_5.clone()])?));
    }
    return Ok((adapters::element(crate::lit!("option"), &[("key", v_enum_name.clone()), ("value", v_enum_name.clone())], &[v_t_7.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_oneOfValues = crate::rt::Lv::undef();
    let mut v_classForm = crate::rt::Lv::undef();
    let mut v_classFormParent = crate::rt::Lv::undef();
    let mut v_port_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_t_23 = crate::rt::Lv::undef();
    let mut v_t_22 = crate::rt::Lv::undef();
    let mut v_currentValue = crate::rt::Lv::undef();
    let mut v_port_24 = crate::rt::Lv::undef();
    let mut v_port_25 = crate::rt::Lv::undef();
    let mut v_port_26 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_called_28 = crate::rt::Lv::undef();
    let mut v_prop_29 = crate::rt::Lv::undef();
    let mut v_t_33 = crate::rt::Lv::undef();
    let mut v_port_34 = crate::rt::Lv::undef();
    let mut v_port_35 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_keysToName = crate::rt::Lv::of((member_lit(v_arg_0, "keysToName")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_uid = crate::rt::Lv::of((adapters::state_id(&[]) /* state.id */?));
    let mut v_r_11 = crate::rt::Lv::of(p_UIMeta_useUIMeta(&[], &[])?);
    let mut v_check_12 = crate::rt::Lv::of(destructure(&*v_r_11, &crate::lit!("t"), &V::Null)?);
    let mut v_t = crate::rt::Lv::of((member_lit(&*v_r_11, "t")?));
    if !(truthy(&*v_schema)) {
        return Ok(V::Null);
    } else {
        crate::rt::put_v(&mut *v_oneOfValues, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("oneOf")])], "schema.getIn")?));
        if !(truthy(&*v_oneOfValues)) {
            return Ok(V::Null);
        } else {
            crate::rt::put_v(&mut *v_classForm, arr(vec![crate::lit!("form-select")]));
            crate::rt::put_v(&mut *v_classFormParent, arr(vec![]));
            if ((truthy(&*v_showValidity)) && (truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
                crate::rt::put_v(&mut *v_port_15, adapters::lib_method("immutable.push", &[v_classForm.clone(), crate::lit!("is-invalid")], "classForm.push")?);
            }
            if ((truthy(&*v_showValidity)) && !(truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
                crate::rt::put_v(&mut *v_port_16, adapters::lib_method("immutable.push", &[v_classForm.clone(), crate::lit!("was-validated")], "classForm.push")?);
            }
            if (truthy(&(adapters::is_list_of(&*v_value)?))) {
                crate::rt::put_v(&mut *v_t_23, v_value.clone());
            } else {
                if (truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("default"), &crate::lit!("default"), "schema.get")?))) {
                    crate::rt::put_v(&mut *v_t_22, (adapters::port("immutable.List", &[(adapters::im_get_slot(&*v_schema, crate::slot!("default"), &crate::lit!("default"), "schema.get")?)], "List")?));
                } else {
                    crate::rt::put_v(&mut *v_t_22, (adapters::port("immutable.List", &[arr(vec![])], "List")?));
                }
                crate::rt::put_v(&mut *v_t_23, v_t_22.clone());
            }
            crate::rt::put_v(&mut *v_currentValue, v_t_23.clone());
            crate::rt::put_v(&mut *v_port_24, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
            crate::rt::put_v(&mut *v_port_25, adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Required_Required, vec![], "Required"), 2209869151, t_Required_Required as usize), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?);
            crate::rt::put_v(&mut *v_port_26, adapters::element(crate::lit!("label"), &[("className", crate::lit!("form-label")), ("htmlFor", add(&crate::lit!("uis-"), &*v_uid)?)], &[v_port_24.clone(), v_port_25.clone()], "")?);
            crate::rt::put_v(&mut *v_port_27, adapters::lib_method("immutable.toArray", &[v_currentValue.clone()], "currentValue.toArray")?);
            if ((strict_eq(&*v_keysToName, &V::Null)) || matches!(*v_keysToName, V::Undef)) {
                crate::rt::put_v(&mut *v_called_28, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_called_28, call_text(&*v_keysToName, &[v_storeKeys.clone()], "keysToName")?);
            }
            crate::rt::put_v(&mut *v_prop_29, proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""));
            if (truthy(&(adapters::is_list_of(&*v_oneOfValues)?))) {
                crate::rt::put_v(&mut *v_t_33, (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_oneOfValues.clone(), proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_297, vec![v_t.clone()], "")], "oneOfValues.map")?)], "")?));
            } else {
                crate::rt::put_v(&mut *v_t_33, V::Null);
            }
            crate::rt::put_v(&mut *v_port_34, adapters::element(crate::lit!("select"), &[("id", add(&crate::lit!("uis-"), &*v_uid)?), ("value", v_port_27.clone()), ("className", string_join(&*v_classForm, &crate::lit!(" "))?), ("multiple", V::Bool(true)), ("name", v_called_28.clone()), ("onChange", v_prop_29.clone())], &[v_t_33.clone()], "")?);
            crate::rt::put_v(&mut *v_port_35, adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), 2209869151, t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as usize), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
            return Ok((adapters::element(crate::lit!("div"), &[("className", string_join(&*v_classFormParent, &crate::lit!(" "))?)], &[v_port_26.clone(), v_port_34.clone(), v_port_35.clone()], "")?));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197 (packages/ds-bootstrap/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/SelectMulti.tsx:13#ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197
pub fn p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_oneOfValues = crate::rt::Lv::undef();
    let mut v_classForm = crate::rt::Lv::undef();
    let mut v_classFormParent = crate::rt::Lv::undef();
    let mut v_port_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_t_23 = crate::rt::Lv::undef();
    let mut v_t_22 = crate::rt::Lv::undef();
    let mut v_currentValue = crate::rt::Lv::undef();
    let mut v_port_24 = crate::rt::Lv::undef();
    let mut v_port_25 = crate::rt::Lv::undef();
    let mut v_port_26 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_called_28 = crate::rt::Lv::undef();
    let mut v_prop_29 = crate::rt::Lv::undef();
    let mut v_t_33 = crate::rt::Lv::undef();
    let mut v_port_34 = crate::rt::Lv::undef();
    let mut v_port_35 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?);
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_keysToName = crate::rt::Lv::of((member_lit(v_arg_0, "keysToName")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_uid = crate::rt::Lv::of((adapters::state_id(&[]) /* state.id */?));
    let mut v_r_11 = crate::rt::Lv::of(p_UIMeta_useUIMeta(&[], &[])?);
    let mut v_check_12 = crate::rt::Lv::of(destructure(&*v_r_11, &crate::lit!("t"), &V::Null)?);
    let mut v_t = crate::rt::Lv::of((member_lit(&*v_r_11, "t")?));
    if !(truthy(&*v_schema)) {
        return Ok(V::Null);
    } else {
        crate::rt::put_v(&mut *v_oneOfValues, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("items"), crate::lit!("oneOf")])], "schema.getIn")?));
        if !(truthy(&*v_oneOfValues)) {
            return Ok(V::Null);
        } else {
            crate::rt::put_v(&mut *v_classForm, arr(vec![crate::lit!("form-select")]));
            crate::rt::put_v(&mut *v_classFormParent, arr(vec![]));
            if ((truthy(&*v_showValidity)) && (truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
                crate::rt::put_v(&mut *v_port_15, adapters::lib_method("immutable.push", &[v_classForm.clone(), crate::lit!("is-invalid")], "classForm.push")?);
            }
            if ((truthy(&*v_showValidity)) && !(truthy(&(if ((strict_eq(&*v_errors, &V::Null)) || matches!(*v_errors, V::Undef)) { V::Undef } else { member_lit(&*v_errors, "size")? })))) {
                crate::rt::put_v(&mut *v_port_16, adapters::lib_method("immutable.push", &[v_classForm.clone(), crate::lit!("was-validated")], "classForm.push")?);
            }
            if (truthy(&(adapters::is_list_of(&*v_value)?))) {
                crate::rt::put_v(&mut *v_t_23, v_value.clone());
            } else {
                if (truthy(&(adapters::im_get_slot(&*v_schema, crate::slot!("default"), &crate::lit!("default"), "schema.get")?))) {
                    crate::rt::put_v(&mut *v_t_22, (adapters::port("immutable.List", &[(adapters::im_get_slot(&*v_schema, crate::slot!("default"), &crate::lit!("default"), "schema.get")?)], "List")?));
                } else {
                    crate::rt::put_v(&mut *v_t_22, (adapters::port("immutable.List", &[arr(vec![])], "List")?));
                }
                crate::rt::put_v(&mut *v_t_23, v_t_22.clone());
            }
            crate::rt::put_v(&mut *v_currentValue, v_t_23.clone());
            crate::rt::put_v(&mut *v_port_24, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
            crate::rt::put_v(&mut *v_port_25, adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Required_Required, vec![], "Required"), 2209869151, t_Required_Required as usize), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?);
            crate::rt::put_v(&mut *v_port_26, adapters::element(crate::lit!("label"), &[("className", crate::lit!("form-label")), ("htmlFor", add(&crate::lit!("uis-"), &*v_uid)?)], &[v_port_24.clone(), v_port_25.clone()], "")?);
            crate::rt::put_v(&mut *v_port_27, adapters::lib_method("immutable.toArray", &[v_currentValue.clone()], "currentValue.toArray")?);
            if ((strict_eq(&*v_keysToName, &V::Null)) || matches!(*v_keysToName, V::Undef)) {
                crate::rt::put_v(&mut *v_called_28, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_called_28, call_text(&*v_keysToName, &[v_storeKeys.clone()], "keysToName")?);
            }
            crate::rt::put_v(&mut *v_prop_29, proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""));
            if (truthy(&(adapters::is_list_of(&*v_oneOfValues)?))) {
                crate::rt::put_v(&mut *v_t_33, (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_oneOfValues.clone(), proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_297, vec![v_t.clone()], "")], "oneOfValues.map")?)], "")?));
            } else {
                crate::rt::put_v(&mut *v_t_33, V::Null);
            }
            crate::rt::put_v(&mut *v_port_34, adapters::element(crate::lit!("select"), &[("id", add(&crate::lit!("uis-"), &*v_uid)?), ("value", v_port_27.clone()), ("className", string_join(&*v_classForm, &crate::lit!(" "))?), ("multiple", V::Bool(true)), ("name", v_called_28.clone()), ("onChange", v_prop_29.clone())], &[v_t_33.clone()], "")?);
            crate::rt::put_v(&mut *v_port_35, adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), 2209869151, t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as usize), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
            return Ok((adapters::element(crate::lit!("div"), &[("className", string_join(&*v_classFormParent, &crate::lit!(" "))?)], &[v_port_26.clone(), v_port_34.clone(), v_port_35.clone()], "")?));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_t_17 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?);
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_port_9 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnSize")])], "schema.getIn")?);
    let mut v_btnSize = crate::rt::Lv::of((if (truthy(&*v_port_9)) { v_port_9.clone() } else { crate::lit!("small") }));
    let mut v_port_10 = crate::rt::Lv::of(adapters::group(&[]) /* node.group */?);
    let mut v_port_11 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
    let mut v_port_12 = crate::rt::Lv::of(adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Required_Required, vec![], "Required"), 2209869151, t_Required_Required as usize), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?);
    let mut v_port_13 = crate::rt::Lv::of(adapters::element(crate::lit!("p"), &[("className", crate::lit!("form-label"))], &[v_port_11.clone(), v_port_12.clone()], "")?);
    if (truthy(&(adapters::is_list_of(&*v_value)?))) {
        crate::rt::put_v(&mut *v_t_17, (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_value.clone(), proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298, vec![v_showValidity.clone(), v_storeKeys.clone(), v_schema.clone(), v_btnSize.clone(), v_onChange.clone(), v_required.clone()], "")], "value.map")?)], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_17, V::Null);
    }
    let mut v_prop_18 = crate::rt::Lv::of(proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""));
    let mut v_port_20 = crate::rt::Lv::of(adapters::port("framework.element", &[crate::lit!("div"), V::Null, (adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Icons_IconPlus, vec![], "IconPlus"), 2209869151, t_Icons_IconPlus as usize), p_Icons_IconPlus as ProcFn), &[("btnSize", v_btnSize.clone()), ("onClick", v_prop_18.clone())], &[], "")?)], "")?);
    let mut v_port_21 = crate::rt::Lv::of(adapters::element(crate::lit!("div"), &[("className", crate::lit!("d-flex flex-column row-gap-3"))], &[v_t_17.clone(), v_port_20.clone()], "")?);
    let mut v_port_22 = crate::rt::Lv::of(adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), 2209869151, t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as usize), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
    return Ok((adapters::port("framework.element", &[v_port_10.clone(), V::Null, v_port_13.clone(), v_port_21.clone(), v_port_22.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198 (packages/ds-bootstrap/src/Widgets/SimpleList/SimpleList.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/SimpleList/SimpleList.tsx:13#ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198
pub fn p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_17 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?);
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_port_9 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("btnSize")])], "schema.getIn")?);
    let mut v_btnSize = crate::rt::Lv::of((if (truthy(&*v_port_9)) { v_port_9.clone() } else { crate::lit!("small") }));
    let mut v_port_10 = crate::rt::Lv::of(adapters::group(&[]) /* node.group */?);
    let mut v_port_11 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
    let mut v_port_12 = crate::rt::Lv::of(adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Required_Required, vec![], "Required"), 2209869151, t_Required_Required as usize), p_Required_Required as ProcFn), &[("required", v_required.clone())], &[], "")?);
    let mut v_port_13 = crate::rt::Lv::of(adapters::element(crate::lit!("p"), &[("className", crate::lit!("form-label"))], &[v_port_11.clone(), v_port_12.clone()], "")?);
    if (truthy(&(adapters::is_list_of(&*v_value)?))) {
        crate::rt::put_v(&mut *v_t_17, (adapters::lib_method("immutable.valueSeq", &[(adapters::lib_method("immutable.map", &[v_value.clone(), proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298, vec![v_showValidity.clone(), v_storeKeys.clone(), v_schema.clone(), v_btnSize.clone(), v_onChange.clone(), v_required.clone()], "")], "value.map")?)], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_17, V::Null);
    }
    let mut v_prop_18 = crate::rt::Lv::of(proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""));
    let mut v_port_20 = crate::rt::Lv::of(adapters::port("framework.element", &[crate::lit!("div"), V::Null, (adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Icons_IconPlus, vec![], "IconPlus"), 2209869151, t_Icons_IconPlus as usize), p_Icons_IconPlus as ProcFn), &[("btnSize", v_btnSize.clone()), ("onClick", v_prop_18.clone())], &[], "")?)], "")?);
    let mut v_port_21 = crate::rt::Lv::of(adapters::element(crate::lit!("div"), &[("className", crate::lit!("d-flex flex-column row-gap-3"))], &[v_t_17.clone(), v_port_20.clone()], "")?);
    let mut v_port_22 = crate::rt::Lv::of(adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), 2209869151, t_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as usize), p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
    return Ok((adapters::port("framework.element", &[v_port_10.clone(), V::Null, v_port_13.clone(), v_port_21.clone(), v_port_22.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    return Ok((p_schemaRulesToNative_schemaRulesToNative(&[], &[v_schema.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199 (packages/ds-bootstrap/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/TextField/TextField.tsx:48#ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199
pub fn p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_schema) };
    return Ok((p_schemaRulesToNative_schemaRulesToNative(&[], &[v_schema.clone()])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_200 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_200(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_200(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_required) };
    let mut v_val = crate::rt::Lv::of(member_lit(&member_lit(&v_e, "target")?, "value")?);
    let mut v_called_2 = crate::rt::Lv::of(method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("type")], false, false, "schema.get")?);
    let mut v_r_3 = crate::rt::Lv::of(p_ds_bootstrap_src_Widgets_TextField_TextField_convertStringToNumber(&[], &[v_val.clone(), v_called_2.clone()])?);
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj_lit(vec![("value", v_r_3.clone())])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_200 (packages/ds-bootstrap/src/Widgets/TextField/TextField.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/TextField/TextField.tsx:64#ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_200
pub fn p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_200(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_required) };
    let mut v_val = crate::rt::Lv::of(member_lit(&member_lit(&v_e, "target")?, "value")?);
    let mut v_called_2 = crate::rt::Lv::of(method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("type")], false, false, "schema.get")?);
    let mut v_r_3 = crate::rt::Lv::of(p_ds_bootstrap_src_Widgets_TextField_TextField_convertStringToNumber(&[], &[v_val.clone(), v_called_2.clone()])?);
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj_lit(vec![("value", v_r_3.clone())])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Icons_BaseIcon_lambda_292 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Icons_BaseIcon_lambda_292(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Icons_BaseIcon_lambda_292(bound)); }
    let mut v_called_3 = crate::rt::Lv::undef();
    let mut v_called_2 = crate::rt::Lv::of(method_call(&(adapters::port("js.global.window", &[], "")?), &crate::lit!("$"), &[crate::lit!("[data-toggle=\"tooltip\"]")], false, false, "window.$")?);
    if ((strict_eq(&member_lit(&*v_called_2, "tooltip")?, &V::Null)) || matches!(member_lit(&*v_called_2, "tooltip")?, V::Undef)) {
        crate::rt::put_v(&mut *v_called_3, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_3, method_call(&*v_called_2, &crate::lit!("tooltip"), &[], false, true, "")?);
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// Icons_BaseIcon_lambda_292 (packages/ds-bootstrap/src/Component/Icons/Icons.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Component/Icons/Icons.tsx:16#Icons_BaseIcon_lambda_292
pub fn p_Icons_BaseIcon_lambda_292(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_Icons_BaseIcon_lambda_292(bound);
        }
    }
    let mut v_called_3 = crate::rt::Lv::undef();
    let mut v_called_2 = crate::rt::Lv::of(method_call(&(adapters::port("js.global.window", &[], "")?), &crate::lit!("$"), &[crate::lit!("[data-toggle=\"tooltip\"]")], false, false, "window.$")?);
    if ((strict_eq(&member_lit(&*v_called_2, "tooltip")?, &V::Null)) || matches!(member_lit(&*v_called_2, "tooltip")?, V::Undef)) {
        crate::rt::put_v(&mut *v_called_3, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_3, method_call(&*v_called_2, &crate::lit!("tooltip"), &[], false, true, "")?);
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193_lambda_293 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193_lambda_293(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193_lambda_293(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("value"), &V::Null)?);
    return Ok(obj_lit(vec![("value", not(&V::Bool(truthy(&((member_lit(v_arg_0, "value")?))))))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193_lambda_293 (packages/ds-bootstrap/src/Widgets/OptionsBoolean/OptionsBoolean.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsBoolean/OptionsBoolean.tsx:39#ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193_lambda_293
pub fn p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193_lambda_293(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193_lambda_293(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("value"), &V::Null)?);
    return Ok(obj_lit(vec![("value", not(&V::Bool(truthy(&((member_lit(v_arg_0, "value")?))))))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_oneOfSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_value) };
    let mut ao_h_classForm = V::Undef;
    let v_classForm: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_classForm) };
    let mut ao_h_classLabel = V::Undef;
    let v_classLabel: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_classLabel) };
    let mut ao_h_classFormControl = V::Undef;
    let v_classFormControl: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_classFormControl) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_storeKeys) };
    let mut ao_h_keysToName = V::Undef;
    let v_keysToName: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_keysToName) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(7).unwrap_or(&ao_undef) } else { bound_lent(bound, 6, &mut ao_h_onChange) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(8).unwrap_or(&ao_undef) } else { bound_lent(bound, 7, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(9).unwrap_or(&ao_undef) } else { bound_lent(bound, 8, &mut ao_h_required) };
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_oneOfVal = crate::rt::Lv::of((adapters::im_get_slot(&v_oneOfSchema, crate::slot!("const"), &crate::lit!("const"), "oneOfSchema.get")?));
    let mut v_isActive = crate::rt::Lv::of((p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_checkActive(&[], &[v_value.clone(), v_oneOfVal.clone()])?));
    let mut v_prop_3 = crate::rt::Lv::of(proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359, vec![v_onChange.clone(), v_storeKeys.clone(), v_oneOfVal.clone(), v_schema.clone(), v_required.clone()], ""));
    let mut v_port_4 = crate::rt::Lv::of(adapters::im_get_slot(&v_oneOfSchema, crate::slot!("t"), &crate::lit!("t"), "oneOfSchema.get")?);
    let mut v_t_7 = crate::rt::Lv::of((adapters::im_get_slot(&v_oneOfSchema, crate::slot!("title"), &crate::lit!("title"), "oneOfSchema.get")?));
    if !(truthy(&*v_t_7)) {
        crate::rt::put_v(&mut *v_t_7, (adapters::im_get_slot(&v_oneOfSchema, crate::slot!("const"), &crate::lit!("const"), "oneOfSchema.get")?));
    }
    let mut v_port_9 = crate::rt::Lv::of(adapters::port("immutable.Map", &[obj_lit(vec![("relative", (adapters::port("immutable.List", &[arr(vec![crate::lit!("title")])], "List")?))])], "Map")?);
    let mut v_t_14 = crate::rt::Lv::of((adapters::im_get_slot(&v_oneOfSchema, crate::slot!("title"), &crate::lit!("title"), "oneOfSchema.get")?));
    if !(truthy(&*v_t_14)) {
        crate::rt::put_v(&mut *v_port_11, adapters::im_get_slot(&v_oneOfSchema, crate::slot!("const"), &crate::lit!("const"), "oneOfSchema.get")?);
        crate::rt::put_v(&mut *v_port_12, adapters::im_get_slot(&v_oneOfSchema, crate::slot!("tt"), &crate::lit!("tt"), "oneOfSchema.get")?);
        crate::rt::put_v(&mut *v_t_14, (p_beautify_beautifyKey(&[], &[v_port_11.clone(), v_port_12.clone()])?));
    }
    let mut v_port_15 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("schema", v_port_4.clone()), ("text", v_t_7.clone()), ("context", v_port_9.clone()), ("fallback", v_t_14.clone())], &[], "")?);
    return Ok((adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput, vec![], "CheckInput"), 2209869151, t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput as usize), p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput as ProcFn), &[("key", v_oneOfVal.clone()), ("checked", v_isActive.clone()), ("classForm", v_classForm.clone()), ("classLabel", v_classLabel.clone()), ("classFormControl", v_classFormControl.clone()), ("currentValue", v_isActive.clone()), ("storeKeys", v_storeKeys.clone()), ("keysToName", v_keysToName.clone()), ("onChange", v_prop_3.clone()), ("label", v_port_15.clone())], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294 (packages/ds-bootstrap/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:37#ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294
pub fn p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_oneOfSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_value = V::Undef;
    let v_value: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_value) };
    let mut ao_h_classForm = V::Undef;
    let v_classForm: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_classForm) };
    let mut ao_h_classLabel = V::Undef;
    let v_classLabel: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_classLabel) };
    let mut ao_h_classFormControl = V::Undef;
    let v_classFormControl: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_classFormControl) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_storeKeys) };
    let mut ao_h_keysToName = V::Undef;
    let v_keysToName: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_keysToName) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(7).unwrap_or(&ao_undef) } else { bound_lent(bound, 6, &mut ao_h_onChange) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(8).unwrap_or(&ao_undef) } else { bound_lent(bound, 7, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(9).unwrap_or(&ao_undef) } else { bound_lent(bound, 8, &mut ao_h_required) };
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_oneOfVal = crate::rt::Lv::of((adapters::im_get_slot(&v_oneOfSchema, crate::slot!("const"), &crate::lit!("const"), "oneOfSchema.get")?));
    let mut v_isActive = crate::rt::Lv::of((p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_checkActive(&[], &[v_value.clone(), v_oneOfVal.clone()])?));
    let mut v_prop_3 = crate::rt::Lv::of(proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359, vec![v_onChange.clone(), v_storeKeys.clone(), v_oneOfVal.clone(), v_schema.clone(), v_required.clone()], ""));
    let mut v_port_4 = crate::rt::Lv::of(adapters::im_get_slot(&v_oneOfSchema, crate::slot!("t"), &crate::lit!("t"), "oneOfSchema.get")?);
    let mut v_t_7 = crate::rt::Lv::of((adapters::im_get_slot(&v_oneOfSchema, crate::slot!("title"), &crate::lit!("title"), "oneOfSchema.get")?));
    if !(truthy(&*v_t_7)) {
        crate::rt::put_v(&mut *v_t_7, (adapters::im_get_slot(&v_oneOfSchema, crate::slot!("const"), &crate::lit!("const"), "oneOfSchema.get")?));
    }
    let mut v_port_9 = crate::rt::Lv::of(adapters::port("immutable.Map", &[obj_lit(vec![("relative", (adapters::port("immutable.List", &[arr(vec![crate::lit!("title")])], "List")?))])], "Map")?);
    let mut v_t_14 = crate::rt::Lv::of((adapters::im_get_slot(&v_oneOfSchema, crate::slot!("title"), &crate::lit!("title"), "oneOfSchema.get")?));
    if !(truthy(&*v_t_14)) {
        crate::rt::put_v(&mut *v_port_11, adapters::im_get_slot(&v_oneOfSchema, crate::slot!("const"), &crate::lit!("const"), "oneOfSchema.get")?);
        crate::rt::put_v(&mut *v_port_12, adapters::im_get_slot(&v_oneOfSchema, crate::slot!("tt"), &crate::lit!("tt"), "oneOfSchema.get")?);
        crate::rt::put_v(&mut *v_t_14, (p_beautify_beautifyKey(&[], &[v_port_11.clone(), v_port_12.clone()])?));
    }
    let mut v_port_15 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("schema", v_port_4.clone()), ("text", v_t_7.clone()), ("context", v_port_9.clone()), ("fallback", v_t_14.clone())], &[], "")?);
    return Ok((adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput, vec![], "CheckInput"), 2209869151, t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput as usize), p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput as ProcFn), &[("key", v_oneOfVal.clone()), ("checked", v_isActive.clone()), ("classForm", v_classForm.clone()), ("classLabel", v_classLabel.clone()), ("classFormControl", v_classFormControl.clone()), ("currentValue", v_isActive.clone()), ("storeKeys", v_storeKeys.clone()), ("keysToName", v_keysToName.clone()), ("onChange", v_prop_3.clone()), ("label", v_port_15.clone())], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_called_14 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("classForm"), &V::Null)?);
    let mut v_classForm = crate::rt::Lv::of((member_lit(v_arg_0, "classForm")?));
    let mut v_enumName = crate::rt::Lv::of((member_lit(v_arg_0, "enumName")?));
    let mut v_classLabel = crate::rt::Lv::of((member_lit(v_arg_0, "classLabel")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_classFormControl = crate::rt::Lv::of((member_lit(v_arg_0, "classFormControl")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_keysToName = crate::rt::Lv::of((member_lit(v_arg_0, "keysToName")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_label = crate::rt::Lv::of((member_lit(v_arg_0, "label")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_uid = crate::rt::Lv::of((adapters::state_id(&[]) /* state.id */?));
    if ((strict_eq(&*v_keysToName, &V::Null)) || matches!(*v_keysToName, V::Undef)) {
        crate::rt::put_v(&mut *v_called_14, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_14, call_text(&*v_keysToName, &[v_storeKeys.clone()], "keysToName")?);
    }
    let mut v_prop_15 = crate::rt::Lv::of(proc_value(p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput_lambda_360, vec![v_onChange.clone(), v_storeKeys.clone(), v_enumName.clone(), v_schema.clone(), v_required.clone()], ""));
    let mut v_port_16 = crate::rt::Lv::of(adapters::element(crate::lit!("input"), &[("required", v_required.clone()), ("id", add(&crate::lit!("uis-"), &*v_uid)?), ("type", crate::lit!("radio")), ("className", string_join(&*v_classFormControl, &crate::lit!(" "))?), ("checked", V::Bool(strict_eq(&*v_enumName, &*v_value))), ("name", v_called_14.clone()), ("onChange", v_prop_15.clone())], &[], "")?);
    let mut v_port_17 = crate::rt::Lv::of(adapters::element(crate::lit!("label"), &[("className", string_join(&*v_classLabel, &crate::lit!(" "))?), ("htmlFor", add(&crate::lit!("uis-"), &*v_uid)?)], &[v_label.clone()], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("className", string_join(&*v_classForm, &crate::lit!(" "))?)], &[v_port_16.clone(), v_port_17.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// RadioInput (packages/ds-bootstrap/src/Widgets/OptionsRadio/OptionsRadio.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsRadio/OptionsRadio.tsx:10#RadioInput
pub fn p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_called_14 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("classForm"), &V::Null)?);
    let mut v_classForm = crate::rt::Lv::of((member_lit(v_arg_0, "classForm")?));
    let mut v_enumName = crate::rt::Lv::of((member_lit(v_arg_0, "enumName")?));
    let mut v_classLabel = crate::rt::Lv::of((member_lit(v_arg_0, "classLabel")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_classFormControl = crate::rt::Lv::of((member_lit(v_arg_0, "classFormControl")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_keysToName = crate::rt::Lv::of((member_lit(v_arg_0, "keysToName")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_label = crate::rt::Lv::of((member_lit(v_arg_0, "label")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_uid = crate::rt::Lv::of((adapters::state_id(&[]) /* state.id */?));
    if ((strict_eq(&*v_keysToName, &V::Null)) || matches!(*v_keysToName, V::Undef)) {
        crate::rt::put_v(&mut *v_called_14, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_14, call_text(&*v_keysToName, &[v_storeKeys.clone()], "keysToName")?);
    }
    let mut v_prop_15 = crate::rt::Lv::of(proc_value(p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput_lambda_360, vec![v_onChange.clone(), v_storeKeys.clone(), v_enumName.clone(), v_schema.clone(), v_required.clone()], ""));
    let mut v_port_16 = crate::rt::Lv::of(adapters::element(crate::lit!("input"), &[("required", v_required.clone()), ("id", add(&crate::lit!("uis-"), &*v_uid)?), ("type", crate::lit!("radio")), ("className", string_join(&*v_classFormControl, &crate::lit!(" "))?), ("checked", V::Bool(strict_eq(&*v_enumName, &*v_value))), ("name", v_called_14.clone()), ("onChange", v_prop_15.clone())], &[], "")?);
    let mut v_port_17 = crate::rt::Lv::of(adapters::element(crate::lit!("label"), &[("className", string_join(&*v_classLabel, &crate::lit!(" "))?), ("htmlFor", add(&crate::lit!("uis-"), &*v_uid)?)], &[v_label.clone()], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("className", string_join(&*v_classForm, &crate::lit!(" "))?)], &[v_port_16.clone(), v_port_17.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195_lambda_295 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195_lambda_295(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195_lambda_295(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_target = V::Undef;
    let v_target: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_target) };
    return Ok(obj_lit(vec![("value", member_lit(&v_target, "value")?)]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195_lambda_295 (packages/ds-bootstrap/src/Widgets/Select/Select.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/Select.tsx:44#ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195_lambda_295
pub fn p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195_lambda_295(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_target = V::Undef;
    let v_target: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_target) };
    return Ok(obj_lit(vec![("value", member_lit(&v_target, "value")?)]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_required) };
    let mut v_field_2 = crate::rt::Lv::of(proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361, vec![(member_lit(&v_e, "target")?)], "updater"));
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296 (packages/ds-bootstrap/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/SelectMulti.tsx:43#ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296
pub fn p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_required) };
    let mut v_field_2 = crate::rt::Lv::of(proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361, vec![(member_lit(&v_e, "target")?)], "updater"));
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_297 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_297(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_297(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_oneOfSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_t = V::Undef;
    let v_t: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_t) };
    let mut v_oneOfVal = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_Translated = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::port("immutable.isImmutable", &[v_oneOfSchema.clone()], "isImmutable")?))) {
        return Ok(V::Null);
    } else {
        crate::rt::put_v(&mut *v_oneOfVal, add(&(adapters::im_get_slot(&v_oneOfSchema, crate::slot!("const"), &crate::lit!("const"), "oneOfSchema.get")?), &crate::lit!(""))?);
        crate::rt::put_v(&mut *v_port_5, adapters::port("immutable.Map", &[obj_lit(vec![("relative", (adapters::port("immutable.List", &[arr(vec![crate::lit!("title")])], "List")?))])], "Map")?);
        crate::rt::put_v(&mut *v_port_6, adapters::im_get_slot(&v_oneOfSchema, crate::slot!("t"), &crate::lit!("t"), "oneOfSchema.get")?);
        crate::rt::put_v(&mut *v_Translated, (call_text(&v_t, &[v_oneOfVal.clone(), v_port_5.clone(), v_port_6.clone()], "t")?));
        if ((type_is(&*v_Translated, "string")) || (type_is(&*v_Translated, "number"))) {
            crate::rt::put_v(&mut *v_t_9, v_Translated.clone());
        } else {
            crate::rt::put_v(&mut *v_port_7, adapters::im_get_slot(&v_oneOfSchema, crate::slot!("tt"), &crate::lit!("tt"), "oneOfSchema.get")?);
            crate::rt::put_v(&mut *v_t_9, (p_beautify_beautifyKey(&[], &[v_oneOfVal.clone(), v_port_7.clone()])?));
        }
        return Ok((adapters::element(crate::lit!("option"), &[("key", v_oneOfVal.clone()), ("value", v_oneOfVal.clone())], &[v_t_9.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_297 (packages/ds-bootstrap/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/SelectMulti.tsx:57#ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_297
pub fn p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_297(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_oneOfSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_t = V::Undef;
    let v_t: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_t) };
    let mut v_oneOfVal = crate::rt::Lv::undef();
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_Translated = crate::rt::Lv::undef();
    let mut v_t_9 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    if !(truthy(&(adapters::port("immutable.isImmutable", &[v_oneOfSchema.clone()], "isImmutable")?))) {
        return Ok(V::Null);
    } else {
        crate::rt::put_v(&mut *v_oneOfVal, add(&(adapters::im_get_slot(&v_oneOfSchema, crate::slot!("const"), &crate::lit!("const"), "oneOfSchema.get")?), &crate::lit!(""))?);
        crate::rt::put_v(&mut *v_port_5, adapters::port("immutable.Map", &[obj_lit(vec![("relative", (adapters::port("immutable.List", &[arr(vec![crate::lit!("title")])], "List")?))])], "Map")?);
        crate::rt::put_v(&mut *v_port_6, adapters::im_get_slot(&v_oneOfSchema, crate::slot!("t"), &crate::lit!("t"), "oneOfSchema.get")?);
        crate::rt::put_v(&mut *v_Translated, (call_text(&v_t, &[v_oneOfVal.clone(), v_port_5.clone(), v_port_6.clone()], "t")?));
        if ((type_is(&*v_Translated, "string")) || (type_is(&*v_Translated, "number"))) {
            crate::rt::put_v(&mut *v_t_9, v_Translated.clone());
        } else {
            crate::rt::put_v(&mut *v_port_7, adapters::im_get_slot(&v_oneOfSchema, crate::slot!("tt"), &crate::lit!("tt"), "oneOfSchema.get")?);
            crate::rt::put_v(&mut *v_t_9, (p_beautify_beautifyKey(&[], &[v_oneOfVal.clone(), v_port_7.clone()])?));
        }
        return Ok((adapters::element(crate::lit!("option"), &[("key", v_oneOfVal.clone()), ("value", v_oneOfVal.clone())], &[v_t_9.clone()], "")?));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v__val: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_i: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_showValidity = V::Undef;
    let v_showValidity: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_showValidity) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut ao_h_btnSize = V::Undef;
    let v_btnSize: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_btnSize) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_onChange) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(7).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_required) };
    let mut v_port_1 = crate::rt::Lv::of(adapters::lib_method("immutable.push", &[v_storeKeys.clone(), v_i.clone()], "storeKeys.push")?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::im_get_slot(&v_schema, crate::slot!("items"), &crate::lit!("items"), "schema.get")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("showValidity", v_showValidity.clone()), ("storeKeys", v_port_1.clone()), ("parentSchema", v_schema.clone()), ("schema", v_port_2.clone()), ("noGrid", V::Bool(true))], &[], "")?);
    let mut v_port_4 = crate::rt::Lv::of(adapters::element(crate::lit!("div"), &[("className", crate::lit!("flex-grow-1"))], &[v_port_3.clone()], "")?);
    let mut v_prop_5 = crate::rt::Lv::of(proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362, vec![v_onChange.clone(), v_storeKeys.clone(), v_i.clone(), v_schema.clone(), v_required.clone()], ""));
    let mut v_port_7 = crate::rt::Lv::of(adapters::port("framework.element", &[crate::lit!("div"), V::Null, (adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Icons_IconMinus, vec![], "IconMinus"), 2209869151, t_Icons_IconMinus as usize), p_Icons_IconMinus as ProcFn), &[("btnSize", v_btnSize.clone()), ("onClick", v_prop_5.clone())], &[], "")?)], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("key", v_i.clone()), ("className", crate::lit!("d-flex align-items-center"))], &[v_port_4.clone(), v_port_7.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298 (packages/ds-bootstrap/src/Widgets/SimpleList/SimpleList.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/SimpleList/SimpleList.tsx:27#ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298
pub fn p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v__val: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_i: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_showValidity = V::Undef;
    let v_showValidity: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_showValidity) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut ao_h_btnSize = V::Undef;
    let v_btnSize: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_btnSize) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_onChange) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(7).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_required) };
    let mut v_port_1 = crate::rt::Lv::of(adapters::lib_method("immutable.push", &[v_storeKeys.clone(), v_i.clone()], "storeKeys.push")?);
    let mut v_port_2 = crate::rt::Lv::of(adapters::im_get_slot(&v_schema, crate::slot!("items"), &crate::lit!("items"), "schema.get")?);
    let mut v_port_3 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("showValidity", v_showValidity.clone()), ("storeKeys", v_port_1.clone()), ("parentSchema", v_schema.clone()), ("schema", v_port_2.clone()), ("noGrid", V::Bool(true))], &[], "")?);
    let mut v_port_4 = crate::rt::Lv::of(adapters::element(crate::lit!("div"), &[("className", crate::lit!("flex-grow-1"))], &[v_port_3.clone()], "")?);
    let mut v_prop_5 = crate::rt::Lv::of(proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362, vec![v_onChange.clone(), v_storeKeys.clone(), v_i.clone(), v_schema.clone(), v_required.clone()], ""));
    let mut v_port_7 = crate::rt::Lv::of(adapters::port("framework.element", &[crate::lit!("div"), V::Null, (adapters::element(declared_value(crate::rt::with_typed(proc_value(p_Icons_IconMinus, vec![], "IconMinus"), 2209869151, t_Icons_IconMinus as usize), p_Icons_IconMinus as ProcFn), &[("btnSize", v_btnSize.clone()), ("onClick", v_prop_5.clone())], &[], "")?)], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("key", v_i.clone()), ("className", crate::lit!("d-flex align-items-center"))], &[v_port_4.clone(), v_port_7.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_required) };
    let mut v_field_2 = crate::rt::Lv::of(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299_lambda_363, vec![], "updater"), 2209869151, t_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299_lambda_363 as usize));
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299 (packages/ds-bootstrap/src/Widgets/SimpleList/SimpleList.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/SimpleList/SimpleList.tsx:62#ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299
pub fn p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_required) };
    let mut v_field_2 = crate::rt::Lv::of(crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299_lambda_363, vec![], "updater"), 2209869151, t_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299_lambda_363 as usize));
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// checkActive (packages/ds-bootstrap/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:32#checkActive
pub fn p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_checkActive(bound: &[V], args: &[V]) -> R {
    let v_list = args.get(0).unwrap_or(&V::Undef);
    let v_name = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_t_2 = crate::rt::Lv::of((if (truthy(v_list)) { member_lit(v_list, "contains")? } else { (*v_list).clone() }));
    if (truthy(&*v_t_2)) {
        crate::rt::put_v(&mut *v_t_2, not(&is_undefined(&(adapters::lib_method("immutable.contains", &[(*v_list).clone(), (*v_name).clone()], "list.contains")?))));
    }
    if (truthy(&*v_t_2)) {
        crate::rt::put_v(&mut *v_t_4, (adapters::lib_method("immutable.contains", &[(*v_list).clone(), (*v_name).clone()], "list.contains")?));
    } else {
        crate::rt::put_v(&mut *v_t_4, V::Bool(false));
    }
    return Ok(v_t_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_called_12 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("checked"), &V::Null)?);
    let mut v_checked = crate::rt::Lv::of((member_lit(v_arg_0, "checked")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_label = crate::rt::Lv::of((member_lit(v_arg_0, "label")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_keysToName = crate::rt::Lv::of((member_lit(v_arg_0, "keysToName")?));
    let mut v_classForm = crate::rt::Lv::of((member_lit(v_arg_0, "classForm")?));
    let mut v_classLabel = crate::rt::Lv::of((member_lit(v_arg_0, "classLabel")?));
    let mut v_classFormControl = crate::rt::Lv::of((member_lit(v_arg_0, "classFormControl")?));
    let mut v_uid = crate::rt::Lv::of((adapters::state_id(&[]) /* state.id */?));
    if ((strict_eq(&*v_keysToName, &V::Null)) || matches!(*v_keysToName, V::Undef)) {
        crate::rt::put_v(&mut *v_called_12, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_12, call_text(&*v_keysToName, &[v_storeKeys.clone()], "keysToName")?);
    }
    let mut v_port_13 = crate::rt::Lv::of(adapters::element(crate::lit!("input"), &[("id", add(&crate::lit!("uis-"), &*v_uid)?), ("type", crate::lit!("checkbox")), ("className", v_classFormControl.clone()), ("value", v_value.clone()), ("checked", v_checked.clone()), ("onChange", v_onChange.clone()), ("name", v_called_12.clone())], &[], "")?);
    let mut v_port_14 = crate::rt::Lv::of(adapters::element(crate::lit!("label"), &[("className", v_classLabel.clone()), ("htmlFor", add(&crate::lit!("uis-"), &*v_uid)?)], &[v_label.clone()], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("className", v_classForm.clone())], &[v_port_13.clone(), v_port_14.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// CheckInput (packages/ds-bootstrap/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:11#CheckInput
pub fn p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_called_12 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("checked"), &V::Null)?);
    let mut v_checked = crate::rt::Lv::of((member_lit(v_arg_0, "checked")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_label = crate::rt::Lv::of((member_lit(v_arg_0, "label")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_keysToName = crate::rt::Lv::of((member_lit(v_arg_0, "keysToName")?));
    let mut v_classForm = crate::rt::Lv::of((member_lit(v_arg_0, "classForm")?));
    let mut v_classLabel = crate::rt::Lv::of((member_lit(v_arg_0, "classLabel")?));
    let mut v_classFormControl = crate::rt::Lv::of((member_lit(v_arg_0, "classFormControl")?));
    let mut v_uid = crate::rt::Lv::of((adapters::state_id(&[]) /* state.id */?));
    if ((strict_eq(&*v_keysToName, &V::Null)) || matches!(*v_keysToName, V::Undef)) {
        crate::rt::put_v(&mut *v_called_12, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_called_12, call_text(&*v_keysToName, &[v_storeKeys.clone()], "keysToName")?);
    }
    let mut v_port_13 = crate::rt::Lv::of(adapters::element(crate::lit!("input"), &[("id", add(&crate::lit!("uis-"), &*v_uid)?), ("type", crate::lit!("checkbox")), ("className", v_classFormControl.clone()), ("value", v_value.clone()), ("checked", v_checked.clone()), ("onChange", v_onChange.clone()), ("name", v_called_12.clone())], &[], "")?);
    let mut v_port_14 = crate::rt::Lv::of(adapters::element(crate::lit!("label"), &[("className", v_classLabel.clone()), ("htmlFor", add(&crate::lit!("uis-"), &*v_uid)?)], &[v_label.clone()], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("className", v_classForm.clone())], &[v_port_13.clone(), v_port_14.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_oneOfVal = V::Undef;
    let v_oneOfVal: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_oneOfVal) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_required) };
    let mut v_field_2 = crate::rt::Lv::of(proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359_lambda_384, vec![v_oneOfVal.clone()], "updater"));
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359 (packages/ds-bootstrap/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:50#ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359
pub fn p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_oneOfVal = V::Undef;
    let v_oneOfVal: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_oneOfVal) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_required) };
    let mut v_field_2 = crate::rt::Lv::of(proc_value(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359_lambda_384, vec![v_oneOfVal.clone()], "updater"));
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput_lambda_360 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput_lambda_360(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput_lambda_360(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_enumName = V::Undef;
    let v_enumName: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_enumName) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_required) };
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj_lit(vec![("value", v_enumName.clone())])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput_lambda_360 (packages/ds-bootstrap/src/Widgets/OptionsRadio/OptionsRadio.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsRadio/OptionsRadio.tsx:23#ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput_lambda_360
pub fn p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput_lambda_360(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_enumName = V::Undef;
    let v_enumName: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_enumName) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_required) };
    return Ok((call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj_lit(vec![("value", v_enumName.clone())])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_target = V::Undef;
    let v_target: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_target) };
    return Ok(obj_lit(vec![("value", (p_sortScalarList_sortScalarList(&[], &[(adapters::port("immutable.List", &[(adapters::lib_method("immutable.map", &[(adapters::lib_method("immutable.filter", &[(adapters::loop_port("items", &[member_lit(&v_target, "options")?], "target.options")?), crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_385, vec![], ""), 2209869151, t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_385 as usize)], "")?), crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_386, vec![], ""), 2209869151, t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_386 as usize)], "")?)], "List")?)])?))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361 (packages/ds-bootstrap/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/SelectMulti.tsx:49#ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361
pub fn p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_target = V::Undef;
    let v_target: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_target) };
    return Ok(obj_lit(vec![("value", (p_sortScalarList_sortScalarList(&[], &[(adapters::port("immutable.List", &[(adapters::lib_method("immutable.map", &[(adapters::lib_method("immutable.filter", &[(adapters::loop_port("items", &[member_lit(&v_target, "options")?], "target.options")?), crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_385, vec![], ""), 2209869151, t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_385 as usize)], "")?), crate::rt::with_typed(proc_value(p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_386, vec![], ""), 2209869151, t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_386 as usize)], "")?)], "List")?)])?))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_i = V::Undef;
    let v_i: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_i) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_required) };
    let mut v_field_2 = crate::rt::Lv::of(proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362_lambda_387, vec![v_i.clone()], "updater"));
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362 (packages/ds-bootstrap/src/Widgets/SimpleList/SimpleList.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/SimpleList/SimpleList.tsx:46#ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362
pub fn p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_i = V::Undef;
    let v_i: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_i) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_required) };
    let mut v_field_2 = crate::rt::Lv::of(proc_value(p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362_lambda_387, vec![v_i.clone()], "updater"));
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("update")), ("updater", v_field_2.clone()), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299_lambda_363 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299_lambda_363(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299_lambda_363(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(v_arg_0, "value")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, (adapters::port("immutable.List", &[], "List")?));
    }
    return Ok(obj_lit(vec![("value", (adapters::lib_method("immutable.push", &[(v_part_2.clone()), crate::lit!("")], "storeValue.push")?))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299_lambda_363 (packages/ds-bootstrap/src/Widgets/SimpleList/SimpleList.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/SimpleList/SimpleList.tsx:67#ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299_lambda_363
pub fn p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299_lambda_363(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299_lambda_363(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(v_arg_0, "value")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, (adapters::port("immutable.List", &[], "List")?));
    }
    return Ok(obj_lit(vec![("value", (adapters::lib_method("immutable.push", &[(v_part_2.clone()), crate::lit!("")], "storeValue.push")?))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359_lambda_384 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359_lambda_384(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359_lambda_384(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_arg_0: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_oneOfVal = V::Undef;
    let v_oneOfVal: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_oneOfVal) };
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(&v_arg_0, "value")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, (adapters::port("immutable.List", &[], "List")?));
    }
    let mut v_val = crate::rt::Lv::of(v_part_2.clone());
    if (truthy(&(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_checkActive(&[], &[v_val.clone(), v_oneOfVal.clone()])?))) {
        crate::rt::put_v(&mut *v_port_5, adapters::lib_method("immutable.indexOf", &[v_val.clone(), v_oneOfVal.clone()], "val.indexOf")?);
        crate::rt::put_v(&mut *v_t_8, (adapters::lib_method("immutable.delete", &[v_val.clone(), v_port_5.clone()], "val.delete")?));
    } else {
        crate::rt::put_v(&mut *v_t_8, (adapters::lib_method("immutable.push", &[v_val.clone(), v_oneOfVal.clone()], "val.push")?));
    }
    return Ok(obj_lit(vec![("value", (p_sortScalarList_sortScalarList(&[], &[v_t_8.clone()])?))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359_lambda_384 (packages/ds-bootstrap/src/Widgets/OptionsCheck/OptionsCheck.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/OptionsCheck/OptionsCheck.tsx:55#ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359_lambda_384
pub fn p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359_lambda_384(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_arg_0: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_oneOfVal = V::Undef;
    let v_oneOfVal: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_oneOfVal) };
    let mut v_port_5 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(&v_arg_0, "value")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, (adapters::port("immutable.List", &[], "List")?));
    }
    let mut v_val = crate::rt::Lv::of(v_part_2.clone());
    if (truthy(&(p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_checkActive(&[], &[v_val.clone(), v_oneOfVal.clone()])?))) {
        crate::rt::put_v(&mut *v_port_5, adapters::lib_method("immutable.indexOf", &[v_val.clone(), v_oneOfVal.clone()], "val.indexOf")?);
        crate::rt::put_v(&mut *v_t_8, (adapters::lib_method("immutable.delete", &[v_val.clone(), v_port_5.clone()], "val.delete")?));
    } else {
        crate::rt::put_v(&mut *v_t_8, (adapters::lib_method("immutable.push", &[v_val.clone(), v_oneOfVal.clone()], "val.push")?));
    }
    return Ok(obj_lit(vec![("value", (p_sortScalarList_sortScalarList(&[], &[v_t_8.clone()])?))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_385 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_385(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_385(bound, a_0)); }
    let v_o: &V = a_0;
    return Ok(member_lit(v_o, "selected")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_385 (packages/ds-bootstrap/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/SelectMulti.tsx:50#ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_385
pub fn p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_385(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_385(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_o = args.get(0).unwrap_or(&V::Undef);
    return Ok(member_lit(v_o, "selected")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_386 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_386(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_386(bound, a_0)); }
    let v_o: &V = a_0;
    return Ok(member_lit(v_o, "value")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_386 (packages/ds-bootstrap/src/Widgets/Select/SelectMulti.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/Select/SelectMulti.tsx:50#ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_386
pub fn p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_386(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_386(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_o = args.get(0).unwrap_or(&V::Undef);
    return Ok(member_lit(v_o, "value")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362_lambda_387 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362_lambda_387(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362_lambda_387(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_arg_0: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_i = V::Undef;
    let v_i: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_i) };
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?);
    return Ok(obj_lit(vec![("value", (adapters::lib_method("immutable.splice", &[((member_lit(&v_arg_0, "value")?)), v_i.clone(), n(1.0_f64)], "storeValue.splice")?))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362_lambda_387 (packages/ds-bootstrap/src/Widgets/SimpleList/SimpleList.tsx)
/// @origin @ui-schema/ds-bootstrap@0.0.0/Widgets/SimpleList/SimpleList.tsx:51#ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362_lambda_387
pub fn p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362_lambda_387(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_arg_0: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_i = V::Undef;
    let v_i: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_i) };
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("value"), &V::Null)?);
    return Ok(obj_lit(vec![("value", (adapters::lib_method("immutable.splice", &[((member_lit(&v_arg_0, "value")?)), v_i.clone(), n(1.0_f64)], "storeValue.splice")?))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// clsx (dist/clsx.mjs)
/// @origin clsx@2.1.1/dist/clsx.mjs:1#clsx
pub fn p_dist_clsx_clsx(bound: &[V], args: &[V]) -> R {
    let mut v_arguments = arr(args.to_vec());
    let mut v_t_2 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_r_1 = crate::rt::Lv::undef();
    let mut v_e = crate::rt::Lv::undef();
    let mut v_t = crate::rt::Lv::undef();
    let mut v_f = crate::rt::Lv::of(n(0.0_f64));
    let mut v_n = crate::rt::Lv::of(crate::lit!(""));
    let mut v_o = crate::rt::Lv::of(member_lit(&v_arguments, "length")?);
    while (true) {
        if truthy(&not(&(match (&*v_f, &*v_o,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", &*v_f, &*v_o)? }))) {
        } else {
            crate::rt::put_v(&mut *v_e, member(&v_arguments, &*v_f)?);
            crate::rt::put_v(&mut *v_t_2, v_e.clone());
            if (truthy(&*v_t_2)) {
            } else {
                crate::rt::put_v(&mut *v_t_4, v_t_2.clone());
                if (truthy(&*v_t_4)) {
                    crate::rt::put_v(&mut *v_t_3, v_n.clone());
                    if (truthy(&*v_t_3)) {
                        *v_n = add(&*v_n, &crate::lit!(" "))?;
                        crate::rt::put_v(&mut *v_t_3, v_n.clone());
                    }
                    *v_n = add(&*v_n, &*v_t)?;
                    crate::rt::put_v(&mut *v_t_4, v_n.clone());
                }
                *v_f = increment(&to_numeric(&*v_f)?)?;
                continue;
            }
            crate::rt::put_v(&mut *v_r_1, p_dist_clsx_r(&[], &[v_e.clone()])?);
            if (kind_is(&*v_r_1, "error")) {
            } else {
                crate::rt::put_v(&mut *v_t, v_r_1.clone());
                crate::rt::put_v(&mut *v_t_2, v_t.clone());
                crate::rt::put_v(&mut *v_t_4, v_t_2.clone());
                if (truthy(&*v_t_4)) {
                    crate::rt::put_v(&mut *v_t_3, v_n.clone());
                    if (truthy(&*v_t_3)) {
                        *v_n = add(&*v_n, &crate::lit!(" "))?;
                        crate::rt::put_v(&mut *v_t_3, v_n.clone());
                    }
                    *v_n = add(&*v_n, &*v_t)?;
                    crate::rt::put_v(&mut *v_t_4, v_n.clone());
                }
                *v_f = increment(&to_numeric(&*v_f)?)?;
                continue;
            }
            return Ok(v_r_1.clone());
        }
        break;
    }
    return Ok(v_n.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// clsx (dist/lite.mjs)
/// @origin clsx@2.1.1/dist/lite.mjs:1#clsx
pub fn p_dist_lite_clsx(bound: &[V], args: &[V]) -> R {
    let mut v_arguments = arr(args.to_vec());
    let mut v_t_1 = crate::rt::Lv::undef();
    let mut v_t = crate::rt::Lv::undef();
    let mut v_r = crate::rt::Lv::of(n(0.0_f64));
    let mut v_e = crate::rt::Lv::of(crate::lit!(""));
    let mut v_n = crate::rt::Lv::of(member_lit(&v_arguments, "length")?);
    while (true) {
        if truthy(&not(&(match (&*v_r, &*v_n,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", &*v_r, &*v_n)? }))) {
        } else {
            crate::rt::put_v(&mut *v_t, member(&v_arguments, &*v_r)?);
            crate::rt::put_v(&mut *v_t_1, (if (truthy(&*v_t)) { V::Bool(type_is(&*v_t, "string")) } else { v_t.clone() }));
            if (truthy(&*v_t_1)) {
                *v_e = add(&*v_e, &add(&(if (truthy(&*v_e)) { crate::lit!(" ") } else { v_e.clone() }), &*v_t)?)?;
                crate::rt::put_v(&mut *v_t_1, v_e.clone());
            }
            *v_r = increment(&to_numeric(&*v_r)?)?;
            continue;
        }
        break;
    }
    return Ok(v_e.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// r (dist/clsx.mjs)
/// @origin clsx@2.1.1/dist/clsx.mjs:1#r
pub fn p_dist_clsx_r(bound: &[V], args: &[V]) -> R {
    let v_e = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_2 = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_r_1 = crate::rt::Lv::undef();
    let mut v_keys_5 = crate::rt::Lv::undef();
    let mut v_i_6 = crate::rt::Lv::undef();
    let mut v_t_8 = crate::rt::Lv::undef();
    let mut v_t_7 = crate::rt::Lv::undef();
    let mut v_o = crate::rt::Lv::undef();
    let mut v_t = crate::rt::Lv::undef();
    let mut v_f = crate::rt::Lv::undef();
    let mut v_n = crate::rt::Lv::of(crate::lit!(""));
    if ((type_is(v_e, "string")) || (type_is(v_e, "number"))) {
        *v_n = add(&*v_n, v_e)?;
    } else if (type_is(v_e, "object")) {
        if (kind_is(v_e, "list")) {
            crate::rt::put_v(&mut *v_o, length_of(v_e));
            crate::rt::put_v(&mut *v_t, n(0.0_f64));
            while (true) {
                if truthy(&not(&(match (&*v_t, &*v_o,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", &*v_t, &*v_o)? }))) {
                } else {
                    crate::rt::put_v(&mut *v_t_2, member(v_e, &*v_t)?);
                    if (truthy(&*v_t_2)) {
                    } else {
                        crate::rt::put_v(&mut *v_t_4, v_t_2.clone());
                        if (truthy(&*v_t_4)) {
                            crate::rt::put_v(&mut *v_t_3, v_n.clone());
                            if (truthy(&*v_t_3)) {
                                *v_n = add(&*v_n, &crate::lit!(" "))?;
                                crate::rt::put_v(&mut *v_t_3, v_n.clone());
                            }
                            *v_n = add(&*v_n, &*v_f)?;
                            crate::rt::put_v(&mut *v_t_4, v_n.clone());
                        }
                        *v_t = increment(&to_numeric(&*v_t)?)?;
                        continue;
                    }
                    crate::rt::put_v(&mut *v_r_1, p_dist_clsx_r(&[], &[member(v_e, &*v_t)?])?);
                    if (kind_is(&*v_r_1, "error")) {
                    } else {
                        crate::rt::put_v(&mut *v_f, v_r_1.clone());
                        crate::rt::put_v(&mut *v_t_2, v_f.clone());
                        crate::rt::put_v(&mut *v_t_4, v_t_2.clone());
                        if (truthy(&*v_t_4)) {
                            crate::rt::put_v(&mut *v_t_3, v_n.clone());
                            if (truthy(&*v_t_3)) {
                                *v_n = add(&*v_n, &crate::lit!(" "))?;
                                crate::rt::put_v(&mut *v_t_3, v_n.clone());
                            }
                            *v_n = add(&*v_n, &*v_f)?;
                            crate::rt::put_v(&mut *v_t_4, v_n.clone());
                        }
                        *v_t = increment(&to_numeric(&*v_t)?)?;
                        continue;
                    }
                    return Ok(v_r_1.clone());
                }
                break;
            }
        } else {
            crate::rt::put_v(&mut *v_keys_5, keys_in(v_e)?);
            crate::rt::put_v(&mut *v_i_6, n(1.0_f64));
            while truthy(&compare("le", &*v_i_6, &count(&*v_keys_5)?)?) {
                crate::rt::put_v(&mut *v_f, at(&*v_keys_5, &*v_i_6)?);
                crate::rt::put_v(&mut *v_t_8, member(v_e, &*v_f)?);
                if (truthy(&*v_t_8)) {
                    crate::rt::put_v(&mut *v_t_7, v_n.clone());
                    if (truthy(&*v_t_7)) {
                        *v_n = add(&*v_n, &crate::lit!(" "))?;
                        crate::rt::put_v(&mut *v_t_7, v_n.clone());
                    }
                    *v_n = add(&*v_n, &*v_f)?;
                    crate::rt::put_v(&mut *v_t_8, v_n.clone());
                }
                *v_i_6 = add(&*v_i_6, &n(1.0_f64))?;
            }
        }
    }
    return Ok(v_n.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "clsx.clsx" => Some((p_dist_clsx_clsx as ProcFn, &[])),
        "clsx.default" => Some((p_dist_clsx_clsx as ProcFn, &[])),
        "clsx/lite.clsx" => Some((p_dist_lite_clsx as ProcFn, &[])),
        "clsx/lite.default" => Some((p_dist_lite_clsx as ProcFn, &[])),
        _ => crate::by_name!(process_by_name(id), None),
    }
}
/// every other process by its model id (the runtime's "by-name" feature)
fn process_by_name(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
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
        "ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_192" => Some((p_ds_bootstrap_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText_lambda_192 as ProcFn, &["err", "i", "schema"])),
        "Icons_BaseIcon" => Some((p_Icons_BaseIcon as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193" => Some((p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193 as ProcFn, &["onChange", "storeKeys", "schema", "required"])),
        "ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue" => Some((p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_194" => Some((p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_OptionsRadio_lambda_194 as ProcFn, &["enum_name", "classForm", "classLabel", "required", "classFormControl", "value", "onChange", "keysToName", "storeKeys", "schema"])),
        "ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195" => Some((p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195 as ProcFn, &["e", "onChange", "storeKeys", "schema", "required"])),
        "ds_bootstrap_src_Widgets_Select_Select_Select_lambda_196" => Some((p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_196 as ProcFn, &["enum_name", "t", "schema"])),
        "ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197" => Some((p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197 as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198" => Some((p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198 as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199" => Some((p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_199 as ProcFn, &["schema"])),
        "ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_200" => Some((p_ds_bootstrap_src_Widgets_TextField_TextField_StringRenderer_lambda_200 as ProcFn, &["e", "onChange", "storeKeys", "schema", "required"])),
        "Icons_BaseIcon_lambda_292" => Some((p_Icons_BaseIcon_lambda_292 as ProcFn, &[])),
        "ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193_lambda_293" => Some((p_ds_bootstrap_src_Widgets_OptionsBoolean_OptionsBoolean_BoolRenderer_lambda_193_lambda_293 as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294" => Some((p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294 as ProcFn, &["oneOfSchema", "value", "classForm", "classLabel", "classFormControl", "storeKeys", "keysToName", "onChange", "schema", "required"])),
        "ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput" => Some((p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195_lambda_295" => Some((p_ds_bootstrap_src_Widgets_Select_Select_Select_lambda_195_lambda_295 as ProcFn, &["target"])),
        "ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296" => Some((p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296 as ProcFn, &["e", "onChange", "storeKeys", "schema", "required"])),
        "ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_297" => Some((p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_297 as ProcFn, &["oneOfSchema", "t"])),
        "ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298" => Some((p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298 as ProcFn, &["_val", "i", "showValidity", "storeKeys", "schema", "btnSize", "onChange", "required"])),
        "ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299" => Some((p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299 as ProcFn, &["onChange", "storeKeys", "schema", "required"])),
        "ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_checkActive" => Some((p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_checkActive as ProcFn, &["list", "name"])),
        "ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput" => Some((p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_CheckInput as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359" => Some((p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359 as ProcFn, &["onChange", "storeKeys", "oneOfVal", "schema", "required"])),
        "ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput_lambda_360" => Some((p_ds_bootstrap_src_Widgets_OptionsRadio_OptionsRadio_RadioInput_lambda_360 as ProcFn, &["onChange", "storeKeys", "enumName", "schema", "required"])),
        "ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361" => Some((p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361 as ProcFn, &["target"])),
        "ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362" => Some((p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362 as ProcFn, &["onChange", "storeKeys", "i", "schema", "required"])),
        "ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299_lambda_363" => Some((p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_299_lambda_363 as ProcFn, &["arg_0"])),
        "ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359_lambda_384" => Some((p_ds_bootstrap_src_Widgets_OptionsCheck_OptionsCheck_OptionsCheckValue_lambda_294_lambda_359_lambda_384 as ProcFn, &["arg_0", "oneOfVal"])),
        "ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_385" => Some((p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_385 as ProcFn, &["o"])),
        "ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_386" => Some((p_ds_bootstrap_src_Widgets_Select_SelectMulti_SelectMulti_value_lambda_197_lambda_296_lambda_361_lambda_386 as ProcFn, &["o"])),
        "ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362_lambda_387" => Some((p_ds_bootstrap_src_Widgets_SimpleList_SimpleList_SimpleList_value_lambda_198_lambda_298_lambda_362_lambda_387 as ProcFn, &["arg_0", "i"])),
        "dist_clsx_clsx" => Some((p_dist_clsx_clsx as ProcFn, &[])),
        "dist_lite_clsx" => Some((p_dist_lite_clsx as ProcFn, &[])),
        "dist_clsx_r" => Some((p_dist_clsx_r as ProcFn, &["e"])),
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
