// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust_json_schema::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust::model::*;

/// typeToString (packages/dictionary/src/typeToString/typeToString.ts)
/// @origin @ui-schema/dictionary@0.0.0/typeToString/typeToString.ts:1#typeToString
pub fn p_typeToString_typeToString(bound: &[V], args: &[V]) -> R {
    let mut v_type = arg(args, 0);
    return Ok((if truthy(&V::Bool(strict_eq(&type_of(&v_type), &crate::lit!("string")))) { v_type.clone() } else { (if truthy(&{ let t = not(&is_undefined(&v_type)); if truthy(&t) { has_property(&v_type, &crate::lit!("join"))? } else { t } }) { string_join(&v_type, &crate::lit!(", "))? } else { crate::lit!("") }) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// errors (made once)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:20#errors (made once)
pub fn p_en_errors_errors_value(bound: &[V], args: &[V]) -> R {
    let mut v_field_1: V = V::Undef;
    let mut v_map_2: V = V::Undef;
    let mut v_field_3: V = V::Undef;
    let mut v_map_4: V = V::Undef;
    let mut v_field_5: V = V::Undef;
    let mut v_map_6: V = V::Undef;
    let mut v_field_7: V = V::Undef;
    let mut v_map_8: V = V::Undef;
    let mut v_field_9: V = V::Undef;
    let mut v_map_10: V = V::Undef;
    let mut v_field_11: V = V::Undef;
    let mut v_map_12: V = V::Undef;
    let mut v_field_13: V = V::Undef;
    let mut v_map_14: V = V::Undef;
    let mut v_field_15: V = V::Undef;
    let mut v_map_16: V = V::Undef;
    let mut v_field_17: V = V::Undef;
    let mut v_map_18: V = V::Undef;
    let mut v_field_19: V = V::Undef;
    let mut v_map_20: V = V::Undef;
    let mut v_field_21: V = V::Undef;
    let mut v_map_22: V = V::Undef;
    let mut v_field_23: V = V::Undef;
    let mut v_map_24: V = V::Undef;
    let mut v_field_25: V = V::Undef;
    let mut v_map_26: V = V::Undef;
    let mut v_field_27: V = V::Undef;
    let mut v_map_28: V = V::Undef;
    let mut v_field_29: V = V::Undef;
    let mut v_map_30: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("en_errors_errors_value"))?) {
        return Ok(property(&v_app, &crate::lit!("en_errors_errors_value"))?);
    } else {
        v_field_1 = crate::lit!("Please fill out this field.");
        v_map_2 = obj(vec![]);
        let _ = put(&v_map_2, &crate::lit!("required-not-set"), v_field_1.clone()).map(|_| V::Null)?;
        v_field_3 = proc_value(p_en_errors_errors_value_lambda_270, vec![], "const-mismatch");
        v_map_4 = obj(vec![]);
        let _ = put(&v_map_4, &crate::lit!("const-mismatch"), v_field_3.clone()).map(|_| V::Null)?;
        v_field_5 = proc_value(p_en_errors_errors_value_lambda_271, vec![], "enum-mismatch");
        v_map_6 = obj(vec![]);
        let _ = put(&v_map_6, &crate::lit!("enum-mismatch"), v_field_5.clone()).map(|_| V::Null)?;
        v_field_7 = proc_value(p_en_errors_errors_value_lambda_272, vec![], "one-of-is-invalid");
        v_map_8 = obj(vec![]);
        let _ = put(&v_map_8, &crate::lit!("one-of-is-invalid"), v_field_7.clone()).map(|_| V::Null)?;
        v_field_9 = crate::lit!("Remove duplicate entries.");
        v_map_10 = obj(vec![]);
        let _ = put(&v_map_10, &crate::lit!("duplicate-items"), v_field_9.clone()).map(|_| V::Null)?;
        v_field_11 = crate::lit!("Minimum one entry must exist like specified.");
        v_map_12 = obj(vec![]);
        let _ = put(&v_map_12, &crate::lit!("not-found-contains"), v_field_11.clone()).map(|_| V::Null)?;
        v_field_13 = proc_value(p_en_errors_errors_value_lambda_273, vec![], "min-length");
        v_map_14 = obj(vec![]);
        let _ = put(&v_map_14, &crate::lit!("min-length"), v_field_13.clone()).map(|_| V::Null)?;
        v_field_15 = proc_value(p_en_errors_errors_value_lambda_274, vec![], "max-length");
        v_map_16 = obj(vec![]);
        let _ = put(&v_map_16, &crate::lit!("max-length"), v_field_15.clone()).map(|_| V::Null)?;
        v_field_17 = proc_value(p_en_errors_errors_value_lambda_275, vec![], "multiple-of");
        v_map_18 = obj(vec![]);
        let _ = put(&v_map_18, &crate::lit!("multiple-of"), v_field_17.clone()).map(|_| V::Null)?;
        v_field_19 = proc_value(p_en_errors_errors_value_lambda_276, vec![], "pattern-not-matching");
        v_map_20 = obj(vec![]);
        let _ = put(&v_map_20, &crate::lit!("pattern-not-matching"), v_field_19.clone()).map(|_| V::Null)?;
        v_field_21 = proc_value(p_en_errors_errors_value_lambda_277, vec![], "wrong-type");
        v_map_22 = obj(vec![]);
        let _ = put(&v_map_22, &crate::lit!("wrong-type"), v_field_21.clone()).map(|_| V::Null)?;
        v_field_23 = crate::lit!("Must have only specified items, remove the additional.");
        v_map_24 = obj(vec![]);
        let _ = put(&v_map_24, &crate::lit!("additional-items"), v_field_23.clone()).map(|_| V::Null)?;
        v_field_25 = crate::lit!("Must have only specified properties, remove the additional.");
        v_map_26 = obj(vec![]);
        let _ = put(&v_map_26, &crate::lit!("additional-properties"), v_field_25.clone()).map(|_| V::Null)?;
        v_field_27 = proc_value(p_en_errors_errors_value_lambda_278, vec![], "min-contains");
        v_map_28 = obj(vec![]);
        let _ = put(&v_map_28, &crate::lit!("min-contains"), v_field_27.clone()).map(|_| V::Null)?;
        v_field_29 = proc_value(p_en_errors_errors_value_lambda_279, vec![], "max-contains");
        v_map_30 = obj(vec![]);
        let _ = put(&v_map_30, &crate::lit!("max-contains"), v_field_29.clone()).map(|_| V::Null)?;
        let _ = put(&v_app, &crate::lit!("en_errors_errors_value"), merge_maps(&arr(vec![v_map_2.clone(), v_map_4.clone(), v_map_6.clone(), v_map_8.clone(), v_map_10.clone(), v_map_12.clone(), v_map_14.clone(), v_map_16.clone(), v_map_18.clone(), v_map_20.clone(), v_map_22.clone(), v_map_24.clone(), v_map_26.clone(), v_map_28.clone(), v_map_30.clone()]))?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("en_errors_errors_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_270 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:22#en_errors_errors_value_lambda_270
pub fn p_en_errors_errors_value_lambda_270(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_context, &crate::lit!("get"), &[crate::lit!("const")], false, false, "context.get")?;
    return Ok(add(&add(&crate::lit!("Expected value is: "), &string_of(&v_called_1)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_271 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:23#en_errors_errors_value_lambda_271
pub fn p_en_errors_errors_value_lambda_271(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_context, &crate::lit!("get"), &[crate::lit!("enum")], false, false, "context.get")?;
    return Ok(add(&add(&crate::lit!("Please choose a valid entry, one of: "), &string_of(&v_called_1)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_272 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:25#en_errors_errors_value_lambda_272
pub fn p_en_errors_errors_value_lambda_272(bound: &[V], args: &[V]) -> R {
    return Ok(crate::lit!("Please choose a valid entry."));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_273 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:28#en_errors_errors_value_lambda_273
pub fn p_en_errors_errors_value_lambda_273(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    v_called_1 = method_call(&v_context, &crate::lit!("get"), &[crate::lit!("min")], false, false, "context.get")?;
    if truthy(&not(&is_undefined(&v_called_1))) {
        v_called_2 = method_call(&v_context, &crate::lit!("get"), &[crate::lit!("min")], false, false, "context.get")?;
        v_t_6 = v_called_2.clone();
    } else {
        v_called_3 = method_call(&v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?;
        if truthy(&not(&is_undefined(&v_called_3))) {
            v_called_4 = method_call(&v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?;
            v_t_5 = add(&v_called_4, &n(1.0_f64))?;
        } else {
            v_t_5 = crate::lit!("-");
        }
        v_t_6 = v_t_5.clone();
    }
    return Ok(add(&add(&crate::lit!("Min. Length: "), &string_of(&v_t_6)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_274 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:29#en_errors_errors_value_lambda_274
pub fn p_en_errors_errors_value_lambda_274(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    v_called_1 = method_call(&v_context, &crate::lit!("get"), &[crate::lit!("max")], false, false, "context.get")?;
    if truthy(&not(&is_undefined(&v_called_1))) {
        v_called_2 = method_call(&v_context, &crate::lit!("get"), &[crate::lit!("max")], false, false, "context.get")?;
        v_t_9 = v_called_2.clone();
    } else {
        v_called_3 = method_call(&v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?;
        if truthy(&not(&is_undefined(&v_called_3))) {
            v_called_4 = method_call(&v_context, &crate::lit!("get"), &[crate::lit!("exclMin")], false, false, "context.get")?;
            v_t_8 = arith("sub", &v_called_4, &n(1.0_f64))?;
        } else {
            v_called_5 = method_call(&v_context, &crate::lit!("get"), &[crate::lit!("exclMax")], false, false, "context.get")?;
            if truthy(&not(&is_undefined(&v_called_5))) {
                v_called_6 = method_call(&v_context, &crate::lit!("get"), &[crate::lit!("exclMax")], false, false, "context.get")?;
                v_t_7 = arith("sub", &v_called_6, &n(1.0_f64))?;
            } else {
                v_t_7 = crate::lit!("-");
            }
            v_t_8 = v_t_7.clone();
        }
        v_t_9 = v_t_8.clone();
    }
    return Ok(add(&add(&crate::lit!("Max. Length: "), &string_of(&v_t_9)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_275 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:34#en_errors_errors_value_lambda_275
pub fn p_en_errors_errors_value_lambda_275(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_context, &crate::lit!("get"), &[crate::lit!("multipleOf")], false, false, "context.get")?;
    return Ok(add(&add(&crate::lit!("Must be multiple of "), &string_of(&v_called_1)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_276 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:35#en_errors_errors_value_lambda_276
pub fn p_en_errors_errors_value_lambda_276(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    v_called_1 = method_call(&v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("patternError"), crate::lit!("en")])], false, false, "context.getIn")?;
    v_t_3 = v_called_1.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_3)))) {
        v_called_2 = method_call(&v_context, &crate::lit!("get"), &[crate::lit!("pattern")], false, false, "context.get")?;
        v_t_3 = add(&crate::lit!("match "), &v_called_2)?;
    }
    return Ok(add(&add(&crate::lit!("Input is invalid, must "), &string_of(&v_t_3)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_277 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:36#en_errors_errors_value_lambda_277
pub fn p_en_errors_errors_value_lambda_277(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    v_called_1 = method_call(&v_context, &crate::lit!("get"), &[crate::lit!("type")], false, false, "context.get")?;
    v_r_2 = p_typeToString_typeToString(&[], &[v_called_1.clone()])?;
    v_called_3 = method_call(&v_context, &crate::lit!("get"), &[crate::lit!("actual")], false, false, "context.get")?;
    return Ok(add(&add(&add(&add(&crate::lit!("Wrong type, expected "), &string_of(&v_r_2)?)?, &crate::lit!(" and got "))?, &string_of(&v_called_3)?)?, &crate::lit!("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_278 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:39#en_errors_errors_value_lambda_278
pub fn p_en_errors_errors_value_lambda_278(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_context, &crate::lit!("get"), &[crate::lit!("minContains")], false, false, "context.get")?;
    return Ok(add(&add(&crate::lit!("Must have at least "), &string_of(&v_called_1)?)?, &crate::lit!(" occurrences of the specified element."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_279 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:40#en_errors_errors_value_lambda_279
pub fn p_en_errors_errors_value_lambda_279(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_context, &crate::lit!("get"), &[crate::lit!("maxContains")], false, false, "context.get")?;
    return Ok(add(&add(&crate::lit!("Must have at max. "), &string_of(&v_called_1)?)?, &crate::lit!(" occurrences of the specified element."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// labels (made once)
/// @origin @ui-schema/dictionary@0.0.0/en/labels.ts:1#labels (made once)
pub fn p_en_labels_labels_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("en_labels_labels_value"))?) {
        return Ok(property(&v_app, &crate::lit!("en_labels_labels_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("en_labels_labels_value"), obj(vec![("loading", crate::lit!("Loading")), ("ok", crate::lit!("Ok")), ("add", crate::lit!("Add")), ("remove", crate::lit!("Remove")), ("delete", crate::lit!("Delete")), ("delete-confirm", crate::lit!("Confirm deletion")), ("add-number", crate::lit!("Add number")), ("add-entry", crate::lit!("Add entry")), ("entry", crate::lit!("Entry")), ("remove-entry", crate::lit!("Remove entry")), ("add-item", proc_value(p_en_labels_labels_value_lambda_280, vec![], "add-item")), ("remove-item", proc_value(p_en_labels_labels_value_lambda_281, vec![], "remove-item")), ("add-row", crate::lit!("Add row")), ("remove-row", crate::lit!("Remove row")), ("remove-rows", crate::lit!("Remove rows")), ("move-up", crate::lit!("Move up")), ("move-down", crate::lit!("Move down")), ("move-to-position", proc_value(p_en_labels_labels_value_lambda_282, vec![], "move-to-position"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("en_labels_labels_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_labels_labels_value_lambda_280 (packages/dictionary/src/en/labels.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/labels.ts:12#en_labels_labels_value_lambda_280
pub fn p_en_labels_labels_value_lambda_280(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_locale = arg(args, 1);
    let mut v_opt_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_opt_4: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&v_context, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_context) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_called_1 = method_call(&v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), v_locale.clone(), crate::lit!("add")])], true, false, "context?.getIn")?;
        v_opt_2 = v_called_1.clone();
    }
    if truthy(&V::Bool(truthy(&v_opt_2))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_context, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_context) } }) {
            v_opt_4 = V::Undef;
        } else {
            v_called_3 = method_call(&v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), v_locale.clone(), crate::lit!("add")])], true, false, "context?.getIn")?;
            v_opt_4 = v_called_3.clone();
        }
        v_t_5 = v_opt_4.clone();
    } else {
        v_t_5 = crate::lit!("Add item");
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_labels_labels_value_lambda_281 (packages/dictionary/src/en/labels.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/labels.ts:16#en_labels_labels_value_lambda_281
pub fn p_en_labels_labels_value_lambda_281(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_locale = arg(args, 1);
    let mut v_opt_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_opt_4: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&v_context, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_context) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_called_1 = method_call(&v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), v_locale.clone(), crate::lit!("remove")])], true, false, "context?.getIn")?;
        v_opt_2 = v_called_1.clone();
    }
    if truthy(&V::Bool(truthy(&v_opt_2))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_context, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_context) } }) {
            v_opt_4 = V::Undef;
        } else {
            v_called_3 = method_call(&v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("actionLabels"), v_locale.clone(), crate::lit!("remove")])], true, false, "context?.getIn")?;
            v_opt_4 = v_called_3.clone();
        }
        v_t_5 = v_opt_4.clone();
    } else {
        v_t_5 = crate::lit!("Remove item");
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_labels_labels_value_lambda_282 (packages/dictionary/src/en/labels.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/labels.ts:25#en_labels_labels_value_lambda_282
pub fn p_en_labels_labels_value_lambda_282(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_context, &crate::lit!("get"), &[crate::lit!("nextIndex")], false, false, "context.get")?;
    return Ok(add(&add(&crate::lit!("Move to "), &string_of(&v_called_1)?)?, &crate::lit!(". position"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// richText (made once)
/// @origin @ui-schema/dictionary@0.0.0/en/richText.ts:1#richText (made once)
pub fn p_en_richText_richText_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("en_richText_richText_value"))?) {
        return Ok(property(&v_app, &crate::lit!("en_richText_richText_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("en_richText_richText_value"), obj(vec![("rich-text-h1", crate::lit!("Headline 1")), ("rich-text-h2", crate::lit!("Headline 2")), ("rich-text-h3", crate::lit!("Headline 3")), ("rich-text-h4", crate::lit!("Headline 4")), ("rich-text-h5", crate::lit!("Headline 5")), ("rich-text-h6", crate::lit!("Headline 6")), ("rich-text-quote", crate::lit!("Quote")), ("rich-text-li", crate::lit!("List")), ("rich-text-ol", crate::lit!("Ordered List")), ("rich-text-code", crate::lit!("Code Block")), ("rich-text-code-inline", crate::lit!("Code Part")), ("rich-text-bold", crate::lit!("Format Bold")), ("rich-text-italic", crate::lit!("Format Italic")), ("rich-text-underline", crate::lit!("Format Underline")), ("rich-text-enabled-markdown", crate::lit!("MarkDown enabled"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("en_richText_richText_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// dnd (made once)
/// @origin @ui-schema/dictionary@0.0.0/en/dnd.ts:1#dnd (made once)
pub fn p_en_dnd_dnd_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("en_dnd_dnd_value"))?) {
        return Ok(property(&v_app, &crate::lit!("en_dnd_dnd_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("en_dnd_dnd_value"), obj(vec![("dnd-close-selection", crate::lit!("Close Selection")), ("dnd-add-new", proc_value(p_en_dnd_dnd_value_lambda_283, vec![], "dnd-add-new")), ("dnd-add-a-block", proc_value(p_en_dnd_dnd_value_lambda_284, vec![], "dnd-add-a-block")), ("dnd-selection-title", crate::lit!("Select Block")), ("dnd-show-block-info", crate::lit!("Show Info")), ("dnd-close-all", crate::lit!("Close All")), ("dnd-open-all", crate::lit!("Open All")), ("dnd-move-up-down", crate::lit!("Move up or down"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("en_dnd_dnd_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_dnd_dnd_value_lambda_283 (packages/dictionary/src/en/dnd.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/dnd.ts:3#en_dnd_dnd_value_lambda_283
pub fn p_en_dnd_dnd_value_lambda_283(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("name"), crate::lit!("en")])], false, false, "context.getIn")?;
    return Ok(add(&crate::lit!("Add new "), &(if truthy(&V::Bool(truthy(&v_called_1))) { v_called_1.clone() } else { crate::lit!("block") }))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_dnd_dnd_value_lambda_284 (packages/dictionary/src/en/dnd.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/dnd.ts:4#en_dnd_dnd_value_lambda_284
pub fn p_en_dnd_dnd_value_lambda_284(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_context, &crate::lit!("getIn"), &[arr(vec![crate::lit!("name"), crate::lit!("en")])], false, false, "context.getIn")?;
    return Ok(add(&add(&crate::lit!("Add a "), &(if truthy(&V::Bool(truthy(&v_called_1))) { v_called_1.clone() } else { crate::lit!("block") }))?, &crate::lit!("!"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// formats (made once)
/// @origin @ui-schema/dictionary@0.0.0/en/formats.ts:1#formats (made once)
pub fn p_en_formats_formats_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("en_formats_formats_value"))?) {
        return Ok(property(&v_app, &crate::lit!("en_formats_formats_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("en_formats_formats_value"), obj(vec![("css", crate::lit!("CSS")), ("mysql", crate::lit!("MySQL")), ("php", crate::lit!("PHP")), ("html", crate::lit!("HTML")), ("js", crate::lit!("JS")), ("json", crate::lit!("JSON")), ("jsx", crate::lit!("ReactJS")), ("tsx", crate::lit!("ReactTS")), ("ts", crate::lit!("Typescript")), ("nodejs", crate::lit!("NodeJS"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("en_formats_formats_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// pagination (made once)
/// @origin @ui-schema/dictionary@0.0.0/en/pagination.ts:1#pagination (made once)
pub fn p_en_pagination_pagination_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("en_pagination_pagination_value"))?) {
        return Ok(property(&v_app, &crate::lit!("en_pagination_pagination_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("en_pagination_pagination_value"), obj(vec![("first-page", crate::lit!("First page")), ("prev-page", crate::lit!("Prev. page")), ("next-page", crate::lit!("Next page")), ("last-page", crate::lit!("Last page")), ("total", crate::lit!("Total")), ("rows-per-page", crate::lit!("Rows per page")), ("of", crate::lit!("of")), ("all", crate::lit!("all"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("en_pagination_pagination_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "typeToString_typeToString" => Some((p_typeToString_typeToString as ProcFn, &["type"])),
        "en_errors_errors_value" => Some((p_en_errors_errors_value as ProcFn, &[])),
        "en_errors_errors_value_lambda_270" => Some((p_en_errors_errors_value_lambda_270 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_271" => Some((p_en_errors_errors_value_lambda_271 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_272" => Some((p_en_errors_errors_value_lambda_272 as ProcFn, &[])),
        "en_errors_errors_value_lambda_273" => Some((p_en_errors_errors_value_lambda_273 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_274" => Some((p_en_errors_errors_value_lambda_274 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_275" => Some((p_en_errors_errors_value_lambda_275 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_276" => Some((p_en_errors_errors_value_lambda_276 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_277" => Some((p_en_errors_errors_value_lambda_277 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_278" => Some((p_en_errors_errors_value_lambda_278 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_279" => Some((p_en_errors_errors_value_lambda_279 as ProcFn, &["context"])),
        "en_labels_labels_value" => Some((p_en_labels_labels_value as ProcFn, &[])),
        "en_labels_labels_value_lambda_280" => Some((p_en_labels_labels_value_lambda_280 as ProcFn, &["context", "locale"])),
        "en_labels_labels_value_lambda_281" => Some((p_en_labels_labels_value_lambda_281 as ProcFn, &["context", "locale"])),
        "en_labels_labels_value_lambda_282" => Some((p_en_labels_labels_value_lambda_282 as ProcFn, &["context"])),
        "en_richText_richText_value" => Some((p_en_richText_richText_value as ProcFn, &[])),
        "en_dnd_dnd_value" => Some((p_en_dnd_dnd_value as ProcFn, &[])),
        "en_dnd_dnd_value_lambda_283" => Some((p_en_dnd_dnd_value_lambda_283 as ProcFn, &["context"])),
        "en_dnd_dnd_value_lambda_284" => Some((p_en_dnd_dnd_value_lambda_284 as ProcFn, &["context"])),
        "en_formats_formats_value" => Some((p_en_formats_formats_value as ProcFn, &[])),
        "en_pagination_pagination_value" => Some((p_en_pagination_pagination_value as ProcFn, &[])),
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
