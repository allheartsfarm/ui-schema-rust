// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust_engine::model::*;


/// typed entry of WidgetDatePicker_WidgetDatePicker (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetDatePicker_WidgetDatePicker(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetDatePicker_WidgetDatePicker(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_port_23 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_Picker = crate::rt::Lv::of((member_lit(v_arg_0, "Picker")?));
    let mut v_pickerProps = crate::rt::Lv::of((member_lit(v_arg_0, "pickerProps")?));
    let mut v_adapter = crate::rt::Lv::of((adapters::context_read(&[(adapters::port("@mui/x-date-pickers/LocalizationProvider.value.MuiPickersAdapterContext", &[], "")?)]) /* state.read */?));
    let mut v_obj_11 = crate::rt::Lv::of((if (truthy(&*v_adapter)) { v_adapter.clone() } else { obj(vec![]) }));
    let mut v_check_12 = crate::rt::Lv::of(destructure(&*v_obj_11, &crate::lit!("utils"), &crate::lit!("adapter || {}"))?);
    let mut v_utils = crate::rt::Lv::of((member_lit(&*v_obj_11, "utils")?));
    let mut v_dense = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("dense")]), V::Bool(false)], "schema.getIn")?));
    let mut v_port_15 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("format")])], "schema.getIn")?);
    let mut v_dateFormat = crate::rt::Lv::of((if (truthy(&*v_port_15)) { v_port_15.clone() } else { crate::lit!("yyyy-MM-dd") }));
    let mut v_port_16 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("formatData")])], "schema.getIn")?);
    let mut v_dateFormatData = crate::rt::Lv::of((if (truthy(&*v_port_16)) { v_port_16.clone() } else { v_dateFormat.clone() }));
    let mut v_dateValue = crate::rt::Lv::of((adapters::derived(&[proc_value(p_WidgetDatePicker_WidgetDatePicker_lambda_163, vec![v_utils.clone(), v_value.clone(), v_dateFormatData.clone()], ""), arr(vec![v_value.clone(), v_utils.clone(), v_dateFormatData.clone()])]) /* state.derived */?));
    let mut v_viewsList = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("views")])], "schema.getIn")?));
    let mut v_views = crate::rt::Lv::of((adapters::derived(&[proc_value(p_WidgetDatePicker_WidgetDatePicker_lambda_164, vec![v_viewsList.clone()], ""), arr(vec![v_viewsList.clone()])]) /* state.derived */?));
    let mut v_openTo = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("openTo")])], "schema.getIn")?));
    let mut v_orientation = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("orientation")])], "schema.getIn")?));
    if !(truthy(&*v_views)) {
        crate::rt::put_v(&mut *v_port_23, adapters::port("js.console.error", &[crate::lit!("WidgetDatePicker invalid, requires `views` at: "), (adapters::lib_method("immutable.toJS", &[v_storeKeys.clone()], "storeKeys.toJS")?)], "console.error")?);
    }
    let mut v_port_24 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
    let mut v_port_25 = crate::rt::Lv::of(adapters::im_get_slot(&*v_schema, crate::slot!("readOnly"), &crate::lit!("readOnly"), "schema.get")?);
    let mut v_prop_26 = crate::rt::Lv::of(proc_value(p_WidgetDatePicker_WidgetDatePicker_lambda_165, vec![v_utils.clone(), v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_dateFormatData.clone()], ""));
    return Ok((adapters::port("framework.element", &[v_Picker.clone(), merge_list(&[obj_lit(vec![("label", v_port_24.clone()), ("value", v_dateValue.clone()), ("inputFormat", v_dateFormat.clone()), ("orientation", v_orientation.clone()), ("openTo", v_openTo.clone()), ("views", v_views.clone()), ("readOnly", v_port_25.clone()), ("onChange", v_prop_26.clone()), ("slotProps", obj_lit(vec![("textField", obj_lit(vec![("fullWidth", V::Bool(true)), ("size", (if (truthy(&*v_dense)) { crate::lit!("small") } else { V::Undef }))]))]))]), (if (truthy(&*v_pickerProps)) { v_pickerProps.clone() } else { obj(vec![]) })])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetDatePicker (packages/material-pickers/src/WidgetDatePicker/WidgetDatePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetDatePicker/WidgetDatePicker.tsx:14#WidgetDatePicker
pub fn p_WidgetDatePicker_WidgetDatePicker(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_WidgetDatePicker_WidgetDatePicker(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_23 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_Picker = crate::rt::Lv::of((member_lit(v_arg_0, "Picker")?));
    let mut v_pickerProps = crate::rt::Lv::of((member_lit(v_arg_0, "pickerProps")?));
    let mut v_adapter = crate::rt::Lv::of((adapters::context_read(&[(adapters::port("@mui/x-date-pickers/LocalizationProvider.value.MuiPickersAdapterContext", &[], "")?)]) /* state.read */?));
    let mut v_obj_11 = crate::rt::Lv::of((if (truthy(&*v_adapter)) { v_adapter.clone() } else { obj(vec![]) }));
    let mut v_check_12 = crate::rt::Lv::of(destructure(&*v_obj_11, &crate::lit!("utils"), &crate::lit!("adapter || {}"))?);
    let mut v_utils = crate::rt::Lv::of((member_lit(&*v_obj_11, "utils")?));
    let mut v_dense = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("dense")]), V::Bool(false)], "schema.getIn")?));
    let mut v_port_15 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("format")])], "schema.getIn")?);
    let mut v_dateFormat = crate::rt::Lv::of((if (truthy(&*v_port_15)) { v_port_15.clone() } else { crate::lit!("yyyy-MM-dd") }));
    let mut v_port_16 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("formatData")])], "schema.getIn")?);
    let mut v_dateFormatData = crate::rt::Lv::of((if (truthy(&*v_port_16)) { v_port_16.clone() } else { v_dateFormat.clone() }));
    let mut v_dateValue = crate::rt::Lv::of((adapters::derived(&[proc_value(p_WidgetDatePicker_WidgetDatePicker_lambda_163, vec![v_utils.clone(), v_value.clone(), v_dateFormatData.clone()], ""), arr(vec![v_value.clone(), v_utils.clone(), v_dateFormatData.clone()])]) /* state.derived */?));
    let mut v_viewsList = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("views")])], "schema.getIn")?));
    let mut v_views = crate::rt::Lv::of((adapters::derived(&[proc_value(p_WidgetDatePicker_WidgetDatePicker_lambda_164, vec![v_viewsList.clone()], ""), arr(vec![v_viewsList.clone()])]) /* state.derived */?));
    let mut v_openTo = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("openTo")])], "schema.getIn")?));
    let mut v_orientation = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("orientation")])], "schema.getIn")?));
    if !(truthy(&*v_views)) {
        crate::rt::put_v(&mut *v_port_23, adapters::port("js.console.error", &[crate::lit!("WidgetDatePicker invalid, requires `views` at: "), (adapters::lib_method("immutable.toJS", &[v_storeKeys.clone()], "storeKeys.toJS")?)], "console.error")?);
    }
    let mut v_port_24 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
    let mut v_port_25 = crate::rt::Lv::of(adapters::im_get_slot(&*v_schema, crate::slot!("readOnly"), &crate::lit!("readOnly"), "schema.get")?);
    let mut v_prop_26 = crate::rt::Lv::of(proc_value(p_WidgetDatePicker_WidgetDatePicker_lambda_165, vec![v_utils.clone(), v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_dateFormatData.clone()], ""));
    return Ok((adapters::port("framework.element", &[v_Picker.clone(), merge_list(&[obj_lit(vec![("label", v_port_24.clone()), ("value", v_dateValue.clone()), ("inputFormat", v_dateFormat.clone()), ("orientation", v_orientation.clone()), ("openTo", v_openTo.clone()), ("views", v_views.clone()), ("readOnly", v_port_25.clone()), ("onChange", v_prop_26.clone()), ("slotProps", obj_lit(vec![("textField", obj_lit(vec![("fullWidth", V::Bool(true)), ("size", (if (truthy(&*v_dense)) { crate::lit!("small") } else { V::Undef }))]))]))]), (if (truthy(&*v_pickerProps)) { v_pickerProps.clone() } else { obj(vec![]) })])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetDateTimePicker_WidgetDateTimePicker (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetDateTimePicker_WidgetDateTimePicker(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetDateTimePicker_WidgetDateTimePicker(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_port_23 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_Picker = crate::rt::Lv::of((member_lit(v_arg_0, "Picker")?));
    let mut v_pickerProps = crate::rt::Lv::of((member_lit(v_arg_0, "pickerProps")?));
    let mut v_adapter = crate::rt::Lv::of((adapters::context_read(&[(adapters::port("@mui/x-date-pickers/LocalizationProvider.value.MuiPickersAdapterContext", &[], "")?)]) /* state.read */?));
    let mut v_obj_11 = crate::rt::Lv::of((if (truthy(&*v_adapter)) { v_adapter.clone() } else { obj(vec![]) }));
    let mut v_check_12 = crate::rt::Lv::of(destructure(&*v_obj_11, &crate::lit!("utils"), &crate::lit!("adapter || {}"))?);
    let mut v_utils = crate::rt::Lv::of((member_lit(&*v_obj_11, "utils")?));
    let mut v_dense = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("dense")]), V::Bool(false)], "schema.getIn")?));
    let mut v_port_15 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("format")])], "schema.getIn")?);
    let mut v_dateFormat = crate::rt::Lv::of((if (truthy(&*v_port_15)) { v_port_15.clone() } else { crate::lit!("yyyy-MM-dd HH:mm") }));
    let mut v_port_16 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("formatData")])], "schema.getIn")?);
    let mut v_dateFormatData = crate::rt::Lv::of((if (truthy(&*v_port_16)) { v_port_16.clone() } else { v_dateFormat.clone() }));
    let mut v_dateValue = crate::rt::Lv::of((adapters::derived(&[proc_value(p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_166, vec![v_utils.clone(), v_value.clone(), v_dateFormatData.clone()], ""), arr(vec![v_value.clone(), v_utils.clone(), v_dateFormatData.clone()])]) /* state.derived */?));
    let mut v_viewsList = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("views")])], "schema.getIn")?));
    let mut v_views = crate::rt::Lv::of((adapters::derived(&[proc_value(p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_167, vec![v_viewsList.clone()], ""), arr(vec![v_viewsList.clone()])]) /* state.derived */?));
    let mut v_openTo = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("openTo")])], "schema.getIn")?));
    let mut v_orientation = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("orientation")])], "schema.getIn")?));
    if !(truthy(&*v_views)) {
        crate::rt::put_v(&mut *v_port_23, adapters::port("js.console.error", &[crate::lit!("WidgetDatePicker invalid, requires `views` at: "), (adapters::lib_method("immutable.toJS", &[v_storeKeys.clone()], "storeKeys.toJS")?)], "console.error")?);
    }
    let mut v_port_24 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
    let mut v_port_25 = crate::rt::Lv::of(adapters::im_get_slot(&*v_schema, crate::slot!("readOnly"), &crate::lit!("readOnly"), "schema.get")?);
    let mut v_prop_26 = crate::rt::Lv::of(proc_value(p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_168, vec![v_utils.clone(), v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_dateFormatData.clone()], ""));
    return Ok((adapters::port("framework.element", &[v_Picker.clone(), merge_list(&[obj_lit(vec![("label", v_port_24.clone()), ("value", v_dateValue.clone()), ("inputFormat", v_dateFormat.clone()), ("orientation", v_orientation.clone()), ("openTo", v_openTo.clone()), ("views", v_views.clone()), ("readOnly", v_port_25.clone()), ("onChange", v_prop_26.clone()), ("slotProps", obj_lit(vec![("textField", obj_lit(vec![("fullWidth", V::Bool(true)), ("size", (if (truthy(&*v_dense)) { crate::lit!("small") } else { V::Undef }))]))]))]), (if (truthy(&*v_pickerProps)) { v_pickerProps.clone() } else { obj(vec![]) })])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetDateTimePicker (packages/material-pickers/src/WidgetDateTimePicker/WidgetDateTimePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetDateTimePicker/WidgetDateTimePicker.tsx:14#WidgetDateTimePicker
pub fn p_WidgetDateTimePicker_WidgetDateTimePicker(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_WidgetDateTimePicker_WidgetDateTimePicker(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_23 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_Picker = crate::rt::Lv::of((member_lit(v_arg_0, "Picker")?));
    let mut v_pickerProps = crate::rt::Lv::of((member_lit(v_arg_0, "pickerProps")?));
    let mut v_adapter = crate::rt::Lv::of((adapters::context_read(&[(adapters::port("@mui/x-date-pickers/LocalizationProvider.value.MuiPickersAdapterContext", &[], "")?)]) /* state.read */?));
    let mut v_obj_11 = crate::rt::Lv::of((if (truthy(&*v_adapter)) { v_adapter.clone() } else { obj(vec![]) }));
    let mut v_check_12 = crate::rt::Lv::of(destructure(&*v_obj_11, &crate::lit!("utils"), &crate::lit!("adapter || {}"))?);
    let mut v_utils = crate::rt::Lv::of((member_lit(&*v_obj_11, "utils")?));
    let mut v_dense = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("dense")]), V::Bool(false)], "schema.getIn")?));
    let mut v_port_15 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("format")])], "schema.getIn")?);
    let mut v_dateFormat = crate::rt::Lv::of((if (truthy(&*v_port_15)) { v_port_15.clone() } else { crate::lit!("yyyy-MM-dd HH:mm") }));
    let mut v_port_16 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("formatData")])], "schema.getIn")?);
    let mut v_dateFormatData = crate::rt::Lv::of((if (truthy(&*v_port_16)) { v_port_16.clone() } else { v_dateFormat.clone() }));
    let mut v_dateValue = crate::rt::Lv::of((adapters::derived(&[proc_value(p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_166, vec![v_utils.clone(), v_value.clone(), v_dateFormatData.clone()], ""), arr(vec![v_value.clone(), v_utils.clone(), v_dateFormatData.clone()])]) /* state.derived */?));
    let mut v_viewsList = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("views")])], "schema.getIn")?));
    let mut v_views = crate::rt::Lv::of((adapters::derived(&[proc_value(p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_167, vec![v_viewsList.clone()], ""), arr(vec![v_viewsList.clone()])]) /* state.derived */?));
    let mut v_openTo = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("openTo")])], "schema.getIn")?));
    let mut v_orientation = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("orientation")])], "schema.getIn")?));
    if !(truthy(&*v_views)) {
        crate::rt::put_v(&mut *v_port_23, adapters::port("js.console.error", &[crate::lit!("WidgetDatePicker invalid, requires `views` at: "), (adapters::lib_method("immutable.toJS", &[v_storeKeys.clone()], "storeKeys.toJS")?)], "console.error")?);
    }
    let mut v_port_24 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
    let mut v_port_25 = crate::rt::Lv::of(adapters::im_get_slot(&*v_schema, crate::slot!("readOnly"), &crate::lit!("readOnly"), "schema.get")?);
    let mut v_prop_26 = crate::rt::Lv::of(proc_value(p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_168, vec![v_utils.clone(), v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_dateFormatData.clone()], ""));
    return Ok((adapters::port("framework.element", &[v_Picker.clone(), merge_list(&[obj_lit(vec![("label", v_port_24.clone()), ("value", v_dateValue.clone()), ("inputFormat", v_dateFormat.clone()), ("orientation", v_orientation.clone()), ("openTo", v_openTo.clone()), ("views", v_views.clone()), ("readOnly", v_port_25.clone()), ("onChange", v_prop_26.clone()), ("slotProps", obj_lit(vec![("textField", obj_lit(vec![("fullWidth", V::Bool(true)), ("size", (if (truthy(&*v_dense)) { crate::lit!("small") } else { V::Undef }))]))]))]), (if (truthy(&*v_pickerProps)) { v_pickerProps.clone() } else { obj(vec![]) })])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetTimePicker_WidgetTimePicker (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetTimePicker_WidgetTimePicker(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetTimePicker_WidgetTimePicker(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_port_23 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_Picker = crate::rt::Lv::of((member_lit(v_arg_0, "Picker")?));
    let mut v_pickerProps = crate::rt::Lv::of((member_lit(v_arg_0, "pickerProps")?));
    let mut v_adapter = crate::rt::Lv::of((adapters::context_read(&[(adapters::port("@mui/x-date-pickers/LocalizationProvider.value.MuiPickersAdapterContext", &[], "")?)]) /* state.read */?));
    let mut v_obj_11 = crate::rt::Lv::of((if (truthy(&*v_adapter)) { v_adapter.clone() } else { obj(vec![]) }));
    let mut v_check_12 = crate::rt::Lv::of(destructure(&*v_obj_11, &crate::lit!("utils"), &crate::lit!("adapter || {}"))?);
    let mut v_utils = crate::rt::Lv::of((member_lit(&*v_obj_11, "utils")?));
    let mut v_dense = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("dense")]), V::Bool(false)], "schema.getIn")?));
    let mut v_port_15 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("format")])], "schema.getIn")?);
    let mut v_dateFormat = crate::rt::Lv::of((if (truthy(&*v_port_15)) { v_port_15.clone() } else { crate::lit!("HH:mm") }));
    let mut v_port_16 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("formatData")])], "schema.getIn")?);
    let mut v_dateFormatData = crate::rt::Lv::of((if (truthy(&*v_port_16)) { v_port_16.clone() } else { v_dateFormat.clone() }));
    let mut v_dateValue = crate::rt::Lv::of((adapters::derived(&[proc_value(p_WidgetTimePicker_WidgetTimePicker_lambda_169, vec![v_utils.clone(), v_value.clone(), v_dateFormatData.clone()], ""), arr(vec![v_value.clone(), v_utils.clone(), v_dateFormatData.clone()])]) /* state.derived */?));
    let mut v_viewsList = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("views")])], "schema.getIn")?));
    let mut v_views = crate::rt::Lv::of((adapters::derived(&[proc_value(p_WidgetTimePicker_WidgetTimePicker_lambda_170, vec![v_viewsList.clone()], ""), arr(vec![v_viewsList.clone()])]) /* state.derived */?));
    let mut v_openTo = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("openTo")])], "schema.getIn")?));
    let mut v_orientation = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("orientation")])], "schema.getIn")?));
    if !(truthy(&*v_views)) {
        crate::rt::put_v(&mut *v_port_23, adapters::port("js.console.error", &[crate::lit!("WidgetDatePicker invalid, requires `views` at: "), (adapters::lib_method("immutable.toJS", &[v_storeKeys.clone()], "storeKeys.toJS")?)], "console.error")?);
    }
    let mut v_port_24 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
    let mut v_port_25 = crate::rt::Lv::of(adapters::im_get_slot(&*v_schema, crate::slot!("readOnly"), &crate::lit!("readOnly"), "schema.get")?);
    let mut v_prop_26 = crate::rt::Lv::of(proc_value(p_WidgetTimePicker_WidgetTimePicker_lambda_171, vec![v_utils.clone(), v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_dateFormatData.clone()], ""));
    return Ok((adapters::port("framework.element", &[v_Picker.clone(), merge_list(&[obj_lit(vec![("label", v_port_24.clone()), ("value", v_dateValue.clone()), ("inputFormat", v_dateFormat.clone()), ("orientation", v_orientation.clone()), ("openTo", v_openTo.clone()), ("views", v_views.clone()), ("readOnly", v_port_25.clone()), ("onChange", v_prop_26.clone()), ("slotProps", obj_lit(vec![("textField", obj_lit(vec![("fullWidth", V::Bool(true)), ("size", (if (truthy(&*v_dense)) { crate::lit!("small") } else { V::Undef }))]))]))]), (if (truthy(&*v_pickerProps)) { v_pickerProps.clone() } else { obj(vec![]) })])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetTimePicker (packages/material-pickers/src/WidgetTimePicker/WidgetTimePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetTimePicker/WidgetTimePicker.tsx:15#WidgetTimePicker
pub fn p_WidgetTimePicker_WidgetTimePicker(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_WidgetTimePicker_WidgetTimePicker(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_23 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("value"), &V::Null)?);
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_Picker = crate::rt::Lv::of((member_lit(v_arg_0, "Picker")?));
    let mut v_pickerProps = crate::rt::Lv::of((member_lit(v_arg_0, "pickerProps")?));
    let mut v_adapter = crate::rt::Lv::of((adapters::context_read(&[(adapters::port("@mui/x-date-pickers/LocalizationProvider.value.MuiPickersAdapterContext", &[], "")?)]) /* state.read */?));
    let mut v_obj_11 = crate::rt::Lv::of((if (truthy(&*v_adapter)) { v_adapter.clone() } else { obj(vec![]) }));
    let mut v_check_12 = crate::rt::Lv::of(destructure(&*v_obj_11, &crate::lit!("utils"), &crate::lit!("adapter || {}"))?);
    let mut v_utils = crate::rt::Lv::of((member_lit(&*v_obj_11, "utils")?));
    let mut v_dense = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("dense")]), V::Bool(false)], "schema.getIn")?));
    let mut v_port_15 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("format")])], "schema.getIn")?);
    let mut v_dateFormat = crate::rt::Lv::of((if (truthy(&*v_port_15)) { v_port_15.clone() } else { crate::lit!("HH:mm") }));
    let mut v_port_16 = crate::rt::Lv::of(adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("formatData")])], "schema.getIn")?);
    let mut v_dateFormatData = crate::rt::Lv::of((if (truthy(&*v_port_16)) { v_port_16.clone() } else { v_dateFormat.clone() }));
    let mut v_dateValue = crate::rt::Lv::of((adapters::derived(&[proc_value(p_WidgetTimePicker_WidgetTimePicker_lambda_169, vec![v_utils.clone(), v_value.clone(), v_dateFormatData.clone()], ""), arr(vec![v_value.clone(), v_utils.clone(), v_dateFormatData.clone()])]) /* state.derived */?));
    let mut v_viewsList = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("views")])], "schema.getIn")?));
    let mut v_views = crate::rt::Lv::of((adapters::derived(&[proc_value(p_WidgetTimePicker_WidgetTimePicker_lambda_170, vec![v_viewsList.clone()], ""), arr(vec![v_viewsList.clone()])]) /* state.derived */?));
    let mut v_openTo = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("openTo")])], "schema.getIn")?));
    let mut v_orientation = crate::rt::Lv::of((adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("orientation")])], "schema.getIn")?));
    if !(truthy(&*v_views)) {
        crate::rt::put_v(&mut *v_port_23, adapters::port("js.console.error", &[crate::lit!("WidgetDatePicker invalid, requires `views` at: "), (adapters::lib_method("immutable.toJS", &[v_storeKeys.clone()], "storeKeys.toJS")?)], "console.error")?);
    }
    let mut v_port_24 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?);
    let mut v_port_25 = crate::rt::Lv::of(adapters::im_get_slot(&*v_schema, crate::slot!("readOnly"), &crate::lit!("readOnly"), "schema.get")?);
    let mut v_prop_26 = crate::rt::Lv::of(proc_value(p_WidgetTimePicker_WidgetTimePicker_lambda_171, vec![v_utils.clone(), v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_dateFormatData.clone()], ""));
    return Ok((adapters::port("framework.element", &[v_Picker.clone(), merge_list(&[obj_lit(vec![("label", v_port_24.clone()), ("value", v_dateValue.clone()), ("inputFormat", v_dateFormat.clone()), ("orientation", v_orientation.clone()), ("openTo", v_openTo.clone()), ("views", v_views.clone()), ("readOnly", v_port_25.clone()), ("onChange", v_prop_26.clone()), ("slotProps", obj_lit(vec![("textField", obj_lit(vec![("fullWidth", V::Bool(true)), ("size", (if (truthy(&*v_dense)) { crate::lit!("small") } else { V::Undef }))]))]))]), (if (truthy(&*v_pickerProps)) { v_pickerProps.clone() } else { obj(vec![]) })])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetDatePicker_WidgetDatePicker_lambda_163 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetDatePicker_WidgetDatePicker_lambda_163(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetDatePicker_WidgetDatePicker_lambda_163(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_utils = V::Undef;
    let v_utils: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_utils) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut ao_h_dateFormatData = V::Undef;
    let v_dateFormatData: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_dateFormatData) };
    let mut v_t_2 = crate::rt::Lv::undef();
    if (!(truthy(&v_utils)) || matches!(v_value, V::Undef)) {
        crate::rt::put_v(&mut *v_t_2, V::Null);
    } else {
        crate::rt::put_v(&mut *v_t_2, (method_call(&v_utils, &crate::lit!("parse"), &[v_value.clone(), v_dateFormatData.clone()], false, false, "utils.parse")?));
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetDatePicker_WidgetDatePicker_lambda_163 (packages/material-pickers/src/WidgetDatePicker/WidgetDatePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetDatePicker/WidgetDatePicker.tsx:27#WidgetDatePicker_WidgetDatePicker_lambda_163
pub fn p_WidgetDatePicker_WidgetDatePicker_lambda_163(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_utils = V::Undef;
    let v_utils: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_utils) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut ao_h_dateFormatData = V::Undef;
    let v_dateFormatData: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_dateFormatData) };
    let mut v_t_2 = crate::rt::Lv::undef();
    if (!(truthy(&v_utils)) || matches!(v_value, V::Undef)) {
        crate::rt::put_v(&mut *v_t_2, V::Null);
    } else {
        crate::rt::put_v(&mut *v_t_2, (method_call(&v_utils, &crate::lit!("parse"), &[v_value.clone(), v_dateFormatData.clone()], false, false, "utils.parse")?));
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetDatePicker_WidgetDatePicker_lambda_164 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetDatePicker_WidgetDatePicker_lambda_164(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetDatePicker_WidgetDatePicker_lambda_164(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_viewsList = V::Undef;
    let v_viewsList: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_viewsList) };
    let mut v_t_3 = crate::rt::Lv::undef();
    if (truthy(&(adapters::is_list_of(&v_viewsList)?))) {
        crate::rt::put_v(&mut *v_t_3, (adapters::lib_method("immutable.toArray", &[v_viewsList.clone()], "viewsList.toArray")?));
    } else {
        crate::rt::put_v(&mut *v_t_3, arr(vec![]));
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetDatePicker_WidgetDatePicker_lambda_164 (packages/material-pickers/src/WidgetDatePicker/WidgetDatePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetDatePicker/WidgetDatePicker.tsx:35#WidgetDatePicker_WidgetDatePicker_lambda_164
pub fn p_WidgetDatePicker_WidgetDatePicker_lambda_164(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_viewsList = V::Undef;
    let v_viewsList: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_viewsList) };
    let mut v_t_3 = crate::rt::Lv::undef();
    if (truthy(&(adapters::is_list_of(&v_viewsList)?))) {
        crate::rt::put_v(&mut *v_t_3, (adapters::lib_method("immutable.toArray", &[v_viewsList.clone()], "viewsList.toArray")?));
    } else {
        crate::rt::put_v(&mut *v_t_3, arr(vec![]));
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetDatePicker_WidgetDatePicker_lambda_165 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetDatePicker_WidgetDatePicker_lambda_165(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetDatePicker_WidgetDatePicker_lambda_165(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_utils = V::Undef;
    let v_utils: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_utils) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_required) };
    let mut ao_h_dateFormatData = V::Undef;
    let v_dateFormatData: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_dateFormatData) };
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_called_1 = crate::rt::Lv::undef();
    if !(truthy(&v_utils)) {
        return Ok(V::Undef);
    } else {
        if (truthy(&v_e)) {
            crate::rt::put_v(&mut *v_t_3, (method_call(&v_utils, &crate::lit!("formatByString"), &[v_e.clone(), v_dateFormatData.clone()], false, false, "utils.formatByString")?));
        } else {
            crate::rt::put_v(&mut *v_t_3, crate::lit!(""));
        }
        crate::rt::put_v(&mut *v_called_1, call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj_lit(vec![("value", v_t_3.clone())]))])], "onChange")?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetDatePicker_WidgetDatePicker_lambda_165 (packages/material-pickers/src/WidgetDatePicker/WidgetDatePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetDatePicker/WidgetDatePicker.tsx:53#WidgetDatePicker_WidgetDatePicker_lambda_165
pub fn p_WidgetDatePicker_WidgetDatePicker_lambda_165(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_utils = V::Undef;
    let v_utils: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_utils) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_required) };
    let mut ao_h_dateFormatData = V::Undef;
    let v_dateFormatData: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_dateFormatData) };
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_called_1 = crate::rt::Lv::undef();
    if !(truthy(&v_utils)) {
        return Ok(V::Undef);
    } else {
        if (truthy(&v_e)) {
            crate::rt::put_v(&mut *v_t_3, (method_call(&v_utils, &crate::lit!("formatByString"), &[v_e.clone(), v_dateFormatData.clone()], false, false, "utils.formatByString")?));
        } else {
            crate::rt::put_v(&mut *v_t_3, crate::lit!(""));
        }
        crate::rt::put_v(&mut *v_called_1, call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj_lit(vec![("value", v_t_3.clone())]))])], "onChange")?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetDateTimePicker_WidgetDateTimePicker_lambda_166 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetDateTimePicker_WidgetDateTimePicker_lambda_166(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetDateTimePicker_WidgetDateTimePicker_lambda_166(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_utils = V::Undef;
    let v_utils: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_utils) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut ao_h_dateFormatData = V::Undef;
    let v_dateFormatData: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_dateFormatData) };
    let mut v_t_2 = crate::rt::Lv::undef();
    if (!(truthy(&v_utils)) || matches!(v_value, V::Undef)) {
        crate::rt::put_v(&mut *v_t_2, V::Null);
    } else {
        crate::rt::put_v(&mut *v_t_2, (method_call(&v_utils, &crate::lit!("parse"), &[v_value.clone(), v_dateFormatData.clone()], false, false, "utils.parse")?));
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetDateTimePicker_WidgetDateTimePicker_lambda_166 (packages/material-pickers/src/WidgetDateTimePicker/WidgetDateTimePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetDateTimePicker/WidgetDateTimePicker.tsx:27#WidgetDateTimePicker_WidgetDateTimePicker_lambda_166
pub fn p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_166(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_utils = V::Undef;
    let v_utils: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_utils) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut ao_h_dateFormatData = V::Undef;
    let v_dateFormatData: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_dateFormatData) };
    let mut v_t_2 = crate::rt::Lv::undef();
    if (!(truthy(&v_utils)) || matches!(v_value, V::Undef)) {
        crate::rt::put_v(&mut *v_t_2, V::Null);
    } else {
        crate::rt::put_v(&mut *v_t_2, (method_call(&v_utils, &crate::lit!("parse"), &[v_value.clone(), v_dateFormatData.clone()], false, false, "utils.parse")?));
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetDateTimePicker_WidgetDateTimePicker_lambda_167 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetDateTimePicker_WidgetDateTimePicker_lambda_167(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetDateTimePicker_WidgetDateTimePicker_lambda_167(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_viewsList = V::Undef;
    let v_viewsList: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_viewsList) };
    let mut v_t_3 = crate::rt::Lv::undef();
    if (truthy(&(adapters::is_list_of(&v_viewsList)?))) {
        crate::rt::put_v(&mut *v_t_3, (adapters::lib_method("immutable.toArray", &[v_viewsList.clone()], "viewsList.toArray")?));
    } else {
        crate::rt::put_v(&mut *v_t_3, V::Undef);
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetDateTimePicker_WidgetDateTimePicker_lambda_167 (packages/material-pickers/src/WidgetDateTimePicker/WidgetDateTimePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetDateTimePicker/WidgetDateTimePicker.tsx:35#WidgetDateTimePicker_WidgetDateTimePicker_lambda_167
pub fn p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_167(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_viewsList = V::Undef;
    let v_viewsList: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_viewsList) };
    let mut v_t_3 = crate::rt::Lv::undef();
    if (truthy(&(adapters::is_list_of(&v_viewsList)?))) {
        crate::rt::put_v(&mut *v_t_3, (adapters::lib_method("immutable.toArray", &[v_viewsList.clone()], "viewsList.toArray")?));
    } else {
        crate::rt::put_v(&mut *v_t_3, V::Undef);
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetDateTimePicker_WidgetDateTimePicker_lambda_168 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetDateTimePicker_WidgetDateTimePicker_lambda_168(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetDateTimePicker_WidgetDateTimePicker_lambda_168(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_utils = V::Undef;
    let v_utils: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_utils) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_required) };
    let mut ao_h_dateFormatData = V::Undef;
    let v_dateFormatData: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_dateFormatData) };
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_called_1 = crate::rt::Lv::undef();
    if !(truthy(&v_utils)) {
        return Ok(V::Undef);
    } else {
        if (truthy(&v_e)) {
            crate::rt::put_v(&mut *v_t_3, (method_call(&v_utils, &crate::lit!("formatByString"), &[v_e.clone(), v_dateFormatData.clone()], false, false, "utils.formatByString")?));
        } else {
            crate::rt::put_v(&mut *v_t_3, crate::lit!(""));
        }
        crate::rt::put_v(&mut *v_called_1, call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj_lit(vec![("value", v_t_3.clone())]))])], "onChange")?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetDateTimePicker_WidgetDateTimePicker_lambda_168 (packages/material-pickers/src/WidgetDateTimePicker/WidgetDateTimePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetDateTimePicker/WidgetDateTimePicker.tsx:53#WidgetDateTimePicker_WidgetDateTimePicker_lambda_168
pub fn p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_168(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_utils = V::Undef;
    let v_utils: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_utils) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_required) };
    let mut ao_h_dateFormatData = V::Undef;
    let v_dateFormatData: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_dateFormatData) };
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_called_1 = crate::rt::Lv::undef();
    if !(truthy(&v_utils)) {
        return Ok(V::Undef);
    } else {
        if (truthy(&v_e)) {
            crate::rt::put_v(&mut *v_t_3, (method_call(&v_utils, &crate::lit!("formatByString"), &[v_e.clone(), v_dateFormatData.clone()], false, false, "utils.formatByString")?));
        } else {
            crate::rt::put_v(&mut *v_t_3, crate::lit!(""));
        }
        crate::rt::put_v(&mut *v_called_1, call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj_lit(vec![("value", v_t_3.clone())]))])], "onChange")?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetTimePicker_WidgetTimePicker_lambda_169 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetTimePicker_WidgetTimePicker_lambda_169(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetTimePicker_WidgetTimePicker_lambda_169(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_utils = V::Undef;
    let v_utils: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_utils) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut ao_h_dateFormatData = V::Undef;
    let v_dateFormatData: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_dateFormatData) };
    let mut v_t_2 = crate::rt::Lv::undef();
    if (!(truthy(&v_utils)) || matches!(v_value, V::Undef)) {
        crate::rt::put_v(&mut *v_t_2, V::Null);
    } else {
        crate::rt::put_v(&mut *v_t_2, (method_call(&v_utils, &crate::lit!("parse"), &[v_value.clone(), v_dateFormatData.clone()], false, false, "utils.parse")?));
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetTimePicker_WidgetTimePicker_lambda_169 (packages/material-pickers/src/WidgetTimePicker/WidgetTimePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetTimePicker/WidgetTimePicker.tsx:28#WidgetTimePicker_WidgetTimePicker_lambda_169
pub fn p_WidgetTimePicker_WidgetTimePicker_lambda_169(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_utils = V::Undef;
    let v_utils: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_utils) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut ao_h_dateFormatData = V::Undef;
    let v_dateFormatData: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_dateFormatData) };
    let mut v_t_2 = crate::rt::Lv::undef();
    if (!(truthy(&v_utils)) || matches!(v_value, V::Undef)) {
        crate::rt::put_v(&mut *v_t_2, V::Null);
    } else {
        crate::rt::put_v(&mut *v_t_2, (method_call(&v_utils, &crate::lit!("parse"), &[v_value.clone(), v_dateFormatData.clone()], false, false, "utils.parse")?));
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetTimePicker_WidgetTimePicker_lambda_170 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetTimePicker_WidgetTimePicker_lambda_170(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetTimePicker_WidgetTimePicker_lambda_170(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_viewsList = V::Undef;
    let v_viewsList: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_viewsList) };
    let mut v_t_3 = crate::rt::Lv::undef();
    if (truthy(&(adapters::is_list_of(&v_viewsList)?))) {
        crate::rt::put_v(&mut *v_t_3, (adapters::lib_method("immutable.toArray", &[v_viewsList.clone()], "viewsList.toArray")?));
    } else {
        crate::rt::put_v(&mut *v_t_3, V::Undef);
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetTimePicker_WidgetTimePicker_lambda_170 (packages/material-pickers/src/WidgetTimePicker/WidgetTimePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetTimePicker/WidgetTimePicker.tsx:36#WidgetTimePicker_WidgetTimePicker_lambda_170
pub fn p_WidgetTimePicker_WidgetTimePicker_lambda_170(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_viewsList = V::Undef;
    let v_viewsList: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_viewsList) };
    let mut v_t_3 = crate::rt::Lv::undef();
    if (truthy(&(adapters::is_list_of(&v_viewsList)?))) {
        crate::rt::put_v(&mut *v_t_3, (adapters::lib_method("immutable.toArray", &[v_viewsList.clone()], "viewsList.toArray")?));
    } else {
        crate::rt::put_v(&mut *v_t_3, V::Undef);
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetTimePicker_WidgetTimePicker_lambda_171 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetTimePicker_WidgetTimePicker_lambda_171(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetTimePicker_WidgetTimePicker_lambda_171(bound, a_0)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_utils = V::Undef;
    let v_utils: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_utils) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_required) };
    let mut ao_h_dateFormatData = V::Undef;
    let v_dateFormatData: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_dateFormatData) };
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_called_1 = crate::rt::Lv::undef();
    if !(truthy(&v_utils)) {
        return Ok(V::Undef);
    } else {
        if (truthy(&v_e)) {
            crate::rt::put_v(&mut *v_t_3, (method_call(&v_utils, &crate::lit!("formatByString"), &[v_e.clone(), v_dateFormatData.clone()], false, false, "utils.formatByString")?));
        } else {
            crate::rt::put_v(&mut *v_t_3, crate::lit!(""));
        }
        crate::rt::put_v(&mut *v_called_1, call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj_lit(vec![("value", v_t_3.clone())]))])], "onChange")?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetTimePicker_WidgetTimePicker_lambda_171 (packages/material-pickers/src/WidgetTimePicker/WidgetTimePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetTimePicker/WidgetTimePicker.tsx:54#WidgetTimePicker_WidgetTimePicker_lambda_171
pub fn p_WidgetTimePicker_WidgetTimePicker_lambda_171(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_utils = V::Undef;
    let v_utils: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_utils) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_required) };
    let mut ao_h_dateFormatData = V::Undef;
    let v_dateFormatData: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_dateFormatData) };
    let mut v_t_3 = crate::rt::Lv::undef();
    let mut v_called_1 = crate::rt::Lv::undef();
    if !(truthy(&v_utils)) {
        return Ok(V::Undef);
    } else {
        if (truthy(&v_e)) {
            crate::rt::put_v(&mut *v_t_3, (method_call(&v_utils, &crate::lit!("formatByString"), &[v_e.clone(), v_dateFormatData.clone()], false, false, "utils.formatByString")?));
        } else {
            crate::rt::put_v(&mut *v_t_3, crate::lit!(""));
        }
        crate::rt::put_v(&mut *v_called_1, call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj_lit(vec![("value", v_t_3.clone())]))])], "onChange")?);
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {

        _ => crate::by_name!(process_by_name(id), None),
    }
}
/// every other process by its model id (the runtime's "by-name" feature)
fn process_by_name(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "WidgetDatePicker_WidgetDatePicker" => Some((p_WidgetDatePicker_WidgetDatePicker as ProcFn, &["arg_0"])),
        "WidgetDateTimePicker_WidgetDateTimePicker" => Some((p_WidgetDateTimePicker_WidgetDateTimePicker as ProcFn, &["arg_0"])),
        "WidgetTimePicker_WidgetTimePicker" => Some((p_WidgetTimePicker_WidgetTimePicker as ProcFn, &["arg_0"])),
        "WidgetDatePicker_WidgetDatePicker_lambda_163" => Some((p_WidgetDatePicker_WidgetDatePicker_lambda_163 as ProcFn, &["utils", "value", "dateFormatData"])),
        "WidgetDatePicker_WidgetDatePicker_lambda_164" => Some((p_WidgetDatePicker_WidgetDatePicker_lambda_164 as ProcFn, &["viewsList"])),
        "WidgetDatePicker_WidgetDatePicker_lambda_165" => Some((p_WidgetDatePicker_WidgetDatePicker_lambda_165 as ProcFn, &["e", "utils", "onChange", "storeKeys", "schema", "required", "dateFormatData"])),
        "WidgetDateTimePicker_WidgetDateTimePicker_lambda_166" => Some((p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_166 as ProcFn, &["utils", "value", "dateFormatData"])),
        "WidgetDateTimePicker_WidgetDateTimePicker_lambda_167" => Some((p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_167 as ProcFn, &["viewsList"])),
        "WidgetDateTimePicker_WidgetDateTimePicker_lambda_168" => Some((p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_168 as ProcFn, &["e", "utils", "onChange", "storeKeys", "schema", "required", "dateFormatData"])),
        "WidgetTimePicker_WidgetTimePicker_lambda_169" => Some((p_WidgetTimePicker_WidgetTimePicker_lambda_169 as ProcFn, &["utils", "value", "dateFormatData"])),
        "WidgetTimePicker_WidgetTimePicker_lambda_170" => Some((p_WidgetTimePicker_WidgetTimePicker_lambda_170 as ProcFn, &["viewsList"])),
        "WidgetTimePicker_WidgetTimePicker_lambda_171" => Some((p_WidgetTimePicker_WidgetTimePicker_lambda_171 as ProcFn, &["e", "utils", "onChange", "storeKeys", "schema", "required", "dateFormatData"])),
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
