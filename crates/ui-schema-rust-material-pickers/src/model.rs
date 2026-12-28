// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust_engine::model::*;

/// WidgetDatePicker (packages/material-pickers/src/WidgetDatePicker/WidgetDatePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetDatePicker/WidgetDatePicker.tsx:14#WidgetDatePicker
pub fn p_WidgetDatePicker_WidgetDatePicker(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_Picker: V = V::Undef;
    let mut v_pickerProps: V = V::Undef;
    let mut v_adapter: V = V::Undef;
    let mut v_obj_11: V = V::Undef;
    let mut v_check_12: V = V::Undef;
    let mut v_utils: V = V::Undef;
    let mut v_dense: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_dateFormat: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_dateFormatData: V = V::Undef;
    let mut v_dateValue: V = V::Undef;
    let mut v_viewsList: V = V::Undef;
    let mut v_views: V = V::Undef;
    let mut v_openTo: V = V::Undef;
    let mut v_orientation: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_prop_26: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_value = (member(v_arg_0, &crate::lit!("value"))?);
    v_storeKeys = (member(v_arg_0, &crate::lit!("storeKeys"))?);
    v_onChange = (member(v_arg_0, &crate::lit!("onChange"))?);
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    v_required = (member(v_arg_0, &crate::lit!("required"))?);
    v_Picker = (member(v_arg_0, &crate::lit!("Picker"))?);
    v_pickerProps = (member(v_arg_0, &crate::lit!("pickerProps"))?);
    v_adapter = (adapters::port("react.useContext", &[(adapters::port("@mui/x-date-pickers/LocalizationProvider.value.MuiPickersAdapterContext", &[], "")?)], "React.useContext")?);
    v_obj_11 = (if (truthy(&v_adapter)) { v_adapter.clone() } else { obj(vec![]) });
    v_check_12 = destructure(&v_obj_11, &crate::lit!("utils"), &crate::lit!("adapter || {}"))?;
    v_utils = (member_lit(&v_obj_11, "utils")?);
    v_dense = (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("dense")]), V::Bool(false)], "schema.getIn")?);
    v_port_15 = adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("format")])], "schema.getIn")?;
    v_dateFormat = (if (truthy(&v_port_15)) { v_port_15.clone() } else { crate::lit!("yyyy-MM-dd") });
    v_port_16 = adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("formatData")])], "schema.getIn")?;
    v_dateFormatData = (if (truthy(&v_port_16)) { v_port_16.clone() } else { v_dateFormat.clone() });
    v_dateValue = (adapters::port("react.useMemo", &[proc_value(p_WidgetDatePicker_WidgetDatePicker_lambda_162, vec![v_utils.clone(), v_value.clone(), v_dateFormatData.clone()], ""), arr(vec![v_value.clone(), v_utils.clone(), v_dateFormatData.clone()])], "React.useMemo")?);
    v_viewsList = (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("views")])], "schema.getIn")?);
    v_views = (adapters::port("react.useMemo", &[proc_value(p_WidgetDatePicker_WidgetDatePicker_lambda_163, vec![v_viewsList.clone()], ""), arr(vec![v_viewsList.clone()])], "React.useMemo")?);
    v_openTo = (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("openTo")])], "schema.getIn")?);
    v_orientation = (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("orientation")])], "schema.getIn")?);
    if !(truthy(&v_views)) {
        v_port_23 = adapters::port("js.console.error", &[crate::lit!("WidgetDatePicker invalid, requires `views` at: "), (adapters::lib_method("immutable.toJS", &[v_storeKeys.clone()], "storeKeys.toJS")?)], "console.error")?;
    }
    v_port_24 = adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?;
    v_port_25 = adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
    v_prop_26 = proc_value(p_WidgetDatePicker_WidgetDatePicker_lambda_164, vec![v_utils.clone(), v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_dateFormatData.clone()], "");
    return Ok((adapters::port("framework.element", &[v_Picker.clone(), merge_list(&[obj_lit(vec![("label", v_port_24.clone()), ("value", v_dateValue.clone()), ("inputFormat", v_dateFormat.clone()), ("orientation", v_orientation.clone()), ("openTo", v_openTo.clone()), ("views", v_views.clone()), ("readOnly", v_port_25.clone()), ("onChange", v_prop_26.clone()), ("slotProps", obj_lit(vec![("textField", obj_lit(vec![("fullWidth", V::Bool(true)), ("size", (if (truthy(&v_dense)) { crate::lit!("small") } else { V::Undef }))]))]))]), (if (truthy(&v_pickerProps)) { v_pickerProps.clone() } else { obj(vec![]) })])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetDateTimePicker (packages/material-pickers/src/WidgetDateTimePicker/WidgetDateTimePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetDateTimePicker/WidgetDateTimePicker.tsx:14#WidgetDateTimePicker
pub fn p_WidgetDateTimePicker_WidgetDateTimePicker(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_Picker: V = V::Undef;
    let mut v_pickerProps: V = V::Undef;
    let mut v_adapter: V = V::Undef;
    let mut v_obj_11: V = V::Undef;
    let mut v_check_12: V = V::Undef;
    let mut v_utils: V = V::Undef;
    let mut v_dense: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_dateFormat: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_dateFormatData: V = V::Undef;
    let mut v_dateValue: V = V::Undef;
    let mut v_viewsList: V = V::Undef;
    let mut v_views: V = V::Undef;
    let mut v_openTo: V = V::Undef;
    let mut v_orientation: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_prop_26: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_value = (member(v_arg_0, &crate::lit!("value"))?);
    v_storeKeys = (member(v_arg_0, &crate::lit!("storeKeys"))?);
    v_onChange = (member(v_arg_0, &crate::lit!("onChange"))?);
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    v_required = (member(v_arg_0, &crate::lit!("required"))?);
    v_Picker = (member(v_arg_0, &crate::lit!("Picker"))?);
    v_pickerProps = (member(v_arg_0, &crate::lit!("pickerProps"))?);
    v_adapter = (adapters::port("react.useContext", &[(adapters::port("@mui/x-date-pickers/LocalizationProvider.value.MuiPickersAdapterContext", &[], "")?)], "React.useContext")?);
    v_obj_11 = (if (truthy(&v_adapter)) { v_adapter.clone() } else { obj(vec![]) });
    v_check_12 = destructure(&v_obj_11, &crate::lit!("utils"), &crate::lit!("adapter || {}"))?;
    v_utils = (member_lit(&v_obj_11, "utils")?);
    v_dense = (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("dense")]), V::Bool(false)], "schema.getIn")?);
    v_port_15 = adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("format")])], "schema.getIn")?;
    v_dateFormat = (if (truthy(&v_port_15)) { v_port_15.clone() } else { crate::lit!("yyyy-MM-dd HH:mm") });
    v_port_16 = adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("formatData")])], "schema.getIn")?;
    v_dateFormatData = (if (truthy(&v_port_16)) { v_port_16.clone() } else { v_dateFormat.clone() });
    v_dateValue = (adapters::port("react.useMemo", &[proc_value(p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_165, vec![v_utils.clone(), v_value.clone(), v_dateFormatData.clone()], ""), arr(vec![v_value.clone(), v_utils.clone(), v_dateFormatData.clone()])], "React.useMemo")?);
    v_viewsList = (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("views")])], "schema.getIn")?);
    v_views = (adapters::port("react.useMemo", &[proc_value(p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_166, vec![v_viewsList.clone()], ""), arr(vec![v_viewsList.clone()])], "React.useMemo")?);
    v_openTo = (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("openTo")])], "schema.getIn")?);
    v_orientation = (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("orientation")])], "schema.getIn")?);
    if !(truthy(&v_views)) {
        v_port_23 = adapters::port("js.console.error", &[crate::lit!("WidgetDatePicker invalid, requires `views` at: "), (adapters::lib_method("immutable.toJS", &[v_storeKeys.clone()], "storeKeys.toJS")?)], "console.error")?;
    }
    v_port_24 = adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?;
    v_port_25 = adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
    v_prop_26 = proc_value(p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_167, vec![v_utils.clone(), v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_dateFormatData.clone()], "");
    return Ok((adapters::port("framework.element", &[v_Picker.clone(), merge_list(&[obj_lit(vec![("label", v_port_24.clone()), ("value", v_dateValue.clone()), ("inputFormat", v_dateFormat.clone()), ("orientation", v_orientation.clone()), ("openTo", v_openTo.clone()), ("views", v_views.clone()), ("readOnly", v_port_25.clone()), ("onChange", v_prop_26.clone()), ("slotProps", obj_lit(vec![("textField", obj_lit(vec![("fullWidth", V::Bool(true)), ("size", (if (truthy(&v_dense)) { crate::lit!("small") } else { V::Undef }))]))]))]), (if (truthy(&v_pickerProps)) { v_pickerProps.clone() } else { obj(vec![]) })])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetTimePicker (packages/material-pickers/src/WidgetTimePicker/WidgetTimePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetTimePicker/WidgetTimePicker.tsx:15#WidgetTimePicker
pub fn p_WidgetTimePicker_WidgetTimePicker(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_Picker: V = V::Undef;
    let mut v_pickerProps: V = V::Undef;
    let mut v_adapter: V = V::Undef;
    let mut v_obj_11: V = V::Undef;
    let mut v_check_12: V = V::Undef;
    let mut v_utils: V = V::Undef;
    let mut v_dense: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_dateFormat: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_dateFormatData: V = V::Undef;
    let mut v_dateValue: V = V::Undef;
    let mut v_viewsList: V = V::Undef;
    let mut v_views: V = V::Undef;
    let mut v_openTo: V = V::Undef;
    let mut v_orientation: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_prop_26: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("value"), &V::Null)?;
    v_value = (member(v_arg_0, &crate::lit!("value"))?);
    v_storeKeys = (member(v_arg_0, &crate::lit!("storeKeys"))?);
    v_onChange = (member(v_arg_0, &crate::lit!("onChange"))?);
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    v_required = (member(v_arg_0, &crate::lit!("required"))?);
    v_Picker = (member(v_arg_0, &crate::lit!("Picker"))?);
    v_pickerProps = (member(v_arg_0, &crate::lit!("pickerProps"))?);
    v_adapter = (adapters::port("react.useContext", &[(adapters::port("@mui/x-date-pickers/LocalizationProvider.value.MuiPickersAdapterContext", &[], "")?)], "React.useContext")?);
    v_obj_11 = (if (truthy(&v_adapter)) { v_adapter.clone() } else { obj(vec![]) });
    v_check_12 = destructure(&v_obj_11, &crate::lit!("utils"), &crate::lit!("adapter || {}"))?;
    v_utils = (member_lit(&v_obj_11, "utils")?);
    v_dense = (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("dense")]), V::Bool(false)], "schema.getIn")?);
    v_port_15 = adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("format")])], "schema.getIn")?;
    v_dateFormat = (if (truthy(&v_port_15)) { v_port_15.clone() } else { crate::lit!("HH:mm") });
    v_port_16 = adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("formatData")])], "schema.getIn")?;
    v_dateFormatData = (if (truthy(&v_port_16)) { v_port_16.clone() } else { v_dateFormat.clone() });
    v_dateValue = (adapters::port("react.useMemo", &[proc_value(p_WidgetTimePicker_WidgetTimePicker_lambda_168, vec![v_utils.clone(), v_value.clone(), v_dateFormatData.clone()], ""), arr(vec![v_value.clone(), v_utils.clone(), v_dateFormatData.clone()])], "React.useMemo")?);
    v_viewsList = (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("views")])], "schema.getIn")?);
    v_views = (adapters::port("react.useMemo", &[proc_value(p_WidgetTimePicker_WidgetTimePicker_lambda_169, vec![v_viewsList.clone()], ""), arr(vec![v_viewsList.clone()])], "React.useMemo")?);
    v_openTo = (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("openTo")])], "schema.getIn")?);
    v_orientation = (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("date"), crate::lit!("orientation")])], "schema.getIn")?);
    if !(truthy(&v_views)) {
        v_port_23 = adapters::port("js.console.error", &[crate::lit!("WidgetDatePicker invalid, requires `views` at: "), (adapters::lib_method("immutable.toJS", &[v_storeKeys.clone()], "storeKeys.toJS")?)], "console.error")?;
    }
    v_port_24 = adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("schema", v_schema.clone()), ("storeKeys", v_storeKeys.clone())], &[], "")?;
    v_port_25 = adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("readOnly")], "schema.get")?;
    v_prop_26 = proc_value(p_WidgetTimePicker_WidgetTimePicker_lambda_170, vec![v_utils.clone(), v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_dateFormatData.clone()], "");
    return Ok((adapters::port("framework.element", &[v_Picker.clone(), merge_list(&[obj_lit(vec![("label", v_port_24.clone()), ("value", v_dateValue.clone()), ("inputFormat", v_dateFormat.clone()), ("orientation", v_orientation.clone()), ("openTo", v_openTo.clone()), ("views", v_views.clone()), ("readOnly", v_port_25.clone()), ("onChange", v_prop_26.clone()), ("slotProps", obj_lit(vec![("textField", obj_lit(vec![("fullWidth", V::Bool(true)), ("size", (if (truthy(&v_dense)) { crate::lit!("small") } else { V::Undef }))]))]))]), (if (truthy(&v_pickerProps)) { v_pickerProps.clone() } else { obj(vec![]) })])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetDatePicker_WidgetDatePicker_lambda_162 (packages/material-pickers/src/WidgetDatePicker/WidgetDatePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetDatePicker/WidgetDatePicker.tsx:27#WidgetDatePicker_WidgetDatePicker_lambda_162
pub fn p_WidgetDatePicker_WidgetDatePicker_lambda_162(bound: &[V], args: &[V]) -> R {
    let mut v_utils = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_dateFormatData = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_t_2: V = V::Undef;
    if (!(truthy(&v_utils)) || matches!(v_value, V::Undef)) {
        v_t_2 = V::Null;
    } else {
        v_t_2 = (method_call(&v_utils, &crate::lit!("parse"), &[v_value.clone(), v_dateFormatData.clone()], false, false, "utils.parse")?);
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetDatePicker_WidgetDatePicker_lambda_163 (packages/material-pickers/src/WidgetDatePicker/WidgetDatePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetDatePicker/WidgetDatePicker.tsx:35#WidgetDatePicker_WidgetDatePicker_lambda_163
pub fn p_WidgetDatePicker_WidgetDatePicker_lambda_163(bound: &[V], args: &[V]) -> R {
    let mut v_viewsList = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_t_3: V = V::Undef;
    if (truthy(&(adapters::port("immutable.List.isList", &[v_viewsList.clone()], "List.isList")?))) {
        v_t_3 = (adapters::lib_method("immutable.toArray", &[v_viewsList.clone()], "viewsList.toArray")?);
    } else {
        v_t_3 = arr(vec![]);
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetDatePicker_WidgetDatePicker_lambda_164 (packages/material-pickers/src/WidgetDatePicker/WidgetDatePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetDatePicker/WidgetDatePicker.tsx:53#WidgetDatePicker_WidgetDatePicker_lambda_164
pub fn p_WidgetDatePicker_WidgetDatePicker_lambda_164(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_utils = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_onChange = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_schema = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_required = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 4) };
    let mut v_dateFormatData = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 5) };
    let mut v_t_3: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    if !(truthy(&v_utils)) {
        return Ok(V::Undef);
    } else {
        if (truthy(&v_e)) {
            v_t_3 = (method_call(&v_utils, &crate::lit!("formatByString"), &[v_e.clone(), v_dateFormatData.clone()], false, false, "utils.formatByString")?);
        } else {
            v_t_3 = crate::lit!("");
        }
        v_called_1 = call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj_lit(vec![("value", v_t_3.clone())]))])], "onChange")?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetDateTimePicker_WidgetDateTimePicker_lambda_165 (packages/material-pickers/src/WidgetDateTimePicker/WidgetDateTimePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetDateTimePicker/WidgetDateTimePicker.tsx:27#WidgetDateTimePicker_WidgetDateTimePicker_lambda_165
pub fn p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_165(bound: &[V], args: &[V]) -> R {
    let mut v_utils = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_dateFormatData = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_t_2: V = V::Undef;
    if (!(truthy(&v_utils)) || matches!(v_value, V::Undef)) {
        v_t_2 = V::Null;
    } else {
        v_t_2 = (method_call(&v_utils, &crate::lit!("parse"), &[v_value.clone(), v_dateFormatData.clone()], false, false, "utils.parse")?);
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetDateTimePicker_WidgetDateTimePicker_lambda_166 (packages/material-pickers/src/WidgetDateTimePicker/WidgetDateTimePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetDateTimePicker/WidgetDateTimePicker.tsx:35#WidgetDateTimePicker_WidgetDateTimePicker_lambda_166
pub fn p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_166(bound: &[V], args: &[V]) -> R {
    let mut v_viewsList = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_t_3: V = V::Undef;
    if (truthy(&(adapters::port("immutable.List.isList", &[v_viewsList.clone()], "List.isList")?))) {
        v_t_3 = (adapters::lib_method("immutable.toArray", &[v_viewsList.clone()], "viewsList.toArray")?);
    } else {
        v_t_3 = V::Undef;
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetDateTimePicker_WidgetDateTimePicker_lambda_167 (packages/material-pickers/src/WidgetDateTimePicker/WidgetDateTimePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetDateTimePicker/WidgetDateTimePicker.tsx:53#WidgetDateTimePicker_WidgetDateTimePicker_lambda_167
pub fn p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_167(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_utils = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_onChange = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_schema = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_required = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 4) };
    let mut v_dateFormatData = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 5) };
    let mut v_t_3: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    if !(truthy(&v_utils)) {
        return Ok(V::Undef);
    } else {
        if (truthy(&v_e)) {
            v_t_3 = (method_call(&v_utils, &crate::lit!("formatByString"), &[v_e.clone(), v_dateFormatData.clone()], false, false, "utils.formatByString")?);
        } else {
            v_t_3 = crate::lit!("");
        }
        v_called_1 = call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj_lit(vec![("value", v_t_3.clone())]))])], "onChange")?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetTimePicker_WidgetTimePicker_lambda_168 (packages/material-pickers/src/WidgetTimePicker/WidgetTimePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetTimePicker/WidgetTimePicker.tsx:28#WidgetTimePicker_WidgetTimePicker_lambda_168
pub fn p_WidgetTimePicker_WidgetTimePicker_lambda_168(bound: &[V], args: &[V]) -> R {
    let mut v_utils = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_dateFormatData = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_t_2: V = V::Undef;
    if (!(truthy(&v_utils)) || matches!(v_value, V::Undef)) {
        v_t_2 = V::Null;
    } else {
        v_t_2 = (method_call(&v_utils, &crate::lit!("parse"), &[v_value.clone(), v_dateFormatData.clone()], false, false, "utils.parse")?);
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetTimePicker_WidgetTimePicker_lambda_169 (packages/material-pickers/src/WidgetTimePicker/WidgetTimePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetTimePicker/WidgetTimePicker.tsx:36#WidgetTimePicker_WidgetTimePicker_lambda_169
pub fn p_WidgetTimePicker_WidgetTimePicker_lambda_169(bound: &[V], args: &[V]) -> R {
    let mut v_viewsList = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_t_3: V = V::Undef;
    if (truthy(&(adapters::port("immutable.List.isList", &[v_viewsList.clone()], "List.isList")?))) {
        v_t_3 = (adapters::lib_method("immutable.toArray", &[v_viewsList.clone()], "viewsList.toArray")?);
    } else {
        v_t_3 = V::Undef;
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetTimePicker_WidgetTimePicker_lambda_170 (packages/material-pickers/src/WidgetTimePicker/WidgetTimePicker.tsx)
/// @origin @ui-schema/material-pickers@0.0.0/WidgetTimePicker/WidgetTimePicker.tsx:54#WidgetTimePicker_WidgetTimePicker_lambda_170
pub fn p_WidgetTimePicker_WidgetTimePicker_lambda_170(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_e: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_utils = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_onChange = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_schema = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_required = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 4) };
    let mut v_dateFormatData = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 5) };
    let mut v_t_3: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    if !(truthy(&v_utils)) {
        return Ok(V::Undef);
    } else {
        if (truthy(&v_e)) {
            v_t_3 = (method_call(&v_utils, &crate::lit!("formatByString"), &[v_e.clone(), v_dateFormatData.clone()], false, false, "utils.formatByString")?);
        } else {
            v_t_3 = crate::lit!("");
        }
        v_called_1 = call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj_lit(vec![("value", v_t_3.clone())]))])], "onChange")?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "WidgetDatePicker_WidgetDatePicker" => Some((p_WidgetDatePicker_WidgetDatePicker as ProcFn, &["arg_0"])),
        "WidgetDateTimePicker_WidgetDateTimePicker" => Some((p_WidgetDateTimePicker_WidgetDateTimePicker as ProcFn, &["arg_0"])),
        "WidgetTimePicker_WidgetTimePicker" => Some((p_WidgetTimePicker_WidgetTimePicker as ProcFn, &["arg_0"])),
        "WidgetDatePicker_WidgetDatePicker_lambda_162" => Some((p_WidgetDatePicker_WidgetDatePicker_lambda_162 as ProcFn, &["utils", "value", "dateFormatData"])),
        "WidgetDatePicker_WidgetDatePicker_lambda_163" => Some((p_WidgetDatePicker_WidgetDatePicker_lambda_163 as ProcFn, &["viewsList"])),
        "WidgetDatePicker_WidgetDatePicker_lambda_164" => Some((p_WidgetDatePicker_WidgetDatePicker_lambda_164 as ProcFn, &["e", "utils", "onChange", "storeKeys", "schema", "required", "dateFormatData"])),
        "WidgetDateTimePicker_WidgetDateTimePicker_lambda_165" => Some((p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_165 as ProcFn, &["utils", "value", "dateFormatData"])),
        "WidgetDateTimePicker_WidgetDateTimePicker_lambda_166" => Some((p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_166 as ProcFn, &["viewsList"])),
        "WidgetDateTimePicker_WidgetDateTimePicker_lambda_167" => Some((p_WidgetDateTimePicker_WidgetDateTimePicker_lambda_167 as ProcFn, &["e", "utils", "onChange", "storeKeys", "schema", "required", "dateFormatData"])),
        "WidgetTimePicker_WidgetTimePicker_lambda_168" => Some((p_WidgetTimePicker_WidgetTimePicker_lambda_168 as ProcFn, &["utils", "value", "dateFormatData"])),
        "WidgetTimePicker_WidgetTimePicker_lambda_169" => Some((p_WidgetTimePicker_WidgetTimePicker_lambda_169 as ProcFn, &["viewsList"])),
        "WidgetTimePicker_WidgetTimePicker_lambda_170" => Some((p_WidgetTimePicker_WidgetTimePicker_lambda_170 as ProcFn, &["e", "utils", "onChange", "storeKeys", "schema", "required", "dateFormatData"])),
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
