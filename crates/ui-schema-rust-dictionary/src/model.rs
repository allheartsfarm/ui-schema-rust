// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust_json_schema::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust::model::*;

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
    if truthy(&has_own(&v_app.clone(), &s("en_errors_errors_value"))?) {
        return Ok(property(&v_app.clone(), &s("en_errors_errors_value"))?);
    } else {
        v_field_1 = s("Please fill out this field.");
        v_map_2 = obj(vec![]);
        let _ = put(&v_map_2.clone(), &s("required-not-set"), v_field_1.clone()).map(|_| V::Null)?;
        v_field_3 = proc_value(p_en_errors_errors_value_lambda_79, vec![], "const-mismatch");
        v_map_4 = obj(vec![]);
        let _ = put(&v_map_4.clone(), &s("const-mismatch"), v_field_3.clone()).map(|_| V::Null)?;
        v_field_5 = proc_value(p_en_errors_errors_value_lambda_80, vec![], "enum-mismatch");
        v_map_6 = obj(vec![]);
        let _ = put(&v_map_6.clone(), &s("enum-mismatch"), v_field_5.clone()).map(|_| V::Null)?;
        v_field_7 = proc_value(p_en_errors_errors_value_lambda_81, vec![], "one-of-is-invalid");
        v_map_8 = obj(vec![]);
        let _ = put(&v_map_8.clone(), &s("one-of-is-invalid"), v_field_7.clone()).map(|_| V::Null)?;
        v_field_9 = s("Remove duplicate entries.");
        v_map_10 = obj(vec![]);
        let _ = put(&v_map_10.clone(), &s("duplicate-items"), v_field_9.clone()).map(|_| V::Null)?;
        v_field_11 = s("Minimum one entry must exist like specified.");
        v_map_12 = obj(vec![]);
        let _ = put(&v_map_12.clone(), &s("not-found-contains"), v_field_11.clone()).map(|_| V::Null)?;
        v_field_13 = proc_value(p_en_errors_errors_value_lambda_82, vec![], "min-length");
        v_map_14 = obj(vec![]);
        let _ = put(&v_map_14.clone(), &s("min-length"), v_field_13.clone()).map(|_| V::Null)?;
        v_field_15 = proc_value(p_en_errors_errors_value_lambda_83, vec![], "max-length");
        v_map_16 = obj(vec![]);
        let _ = put(&v_map_16.clone(), &s("max-length"), v_field_15.clone()).map(|_| V::Null)?;
        v_field_17 = proc_value(p_en_errors_errors_value_lambda_84, vec![], "multiple-of");
        v_map_18 = obj(vec![]);
        let _ = put(&v_map_18.clone(), &s("multiple-of"), v_field_17.clone()).map(|_| V::Null)?;
        v_field_19 = proc_value(p_en_errors_errors_value_lambda_85, vec![], "pattern-not-matching");
        v_map_20 = obj(vec![]);
        let _ = put(&v_map_20.clone(), &s("pattern-not-matching"), v_field_19.clone()).map(|_| V::Null)?;
        v_field_21 = proc_value(p_en_errors_errors_value_lambda_86, vec![], "wrong-type");
        v_map_22 = obj(vec![]);
        let _ = put(&v_map_22.clone(), &s("wrong-type"), v_field_21.clone()).map(|_| V::Null)?;
        v_field_23 = s("Must have only specified items, remove the additional.");
        v_map_24 = obj(vec![]);
        let _ = put(&v_map_24.clone(), &s("additional-items"), v_field_23.clone()).map(|_| V::Null)?;
        v_field_25 = s("Must have only specified properties, remove the additional.");
        v_map_26 = obj(vec![]);
        let _ = put(&v_map_26.clone(), &s("additional-properties"), v_field_25.clone()).map(|_| V::Null)?;
        v_field_27 = proc_value(p_en_errors_errors_value_lambda_87, vec![], "min-contains");
        v_map_28 = obj(vec![]);
        let _ = put(&v_map_28.clone(), &s("min-contains"), v_field_27.clone()).map(|_| V::Null)?;
        v_field_29 = proc_value(p_en_errors_errors_value_lambda_88, vec![], "max-contains");
        v_map_30 = obj(vec![]);
        let _ = put(&v_map_30.clone(), &s("max-contains"), v_field_29.clone()).map(|_| V::Null)?;
        let _ = put(&v_app.clone(), &s("en_errors_errors_value"), merge_maps(&arr(vec![v_map_2.clone(), v_map_4.clone(), v_map_6.clone(), v_map_8.clone(), v_map_10.clone(), v_map_12.clone(), v_map_14.clone(), v_map_16.clone(), v_map_18.clone(), v_map_20.clone(), v_map_22.clone(), v_map_24.clone(), v_map_26.clone(), v_map_28.clone(), v_map_30.clone()]))?).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("en_errors_errors_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_79 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:22#en_errors_errors_value_lambda_79
pub fn p_en_errors_errors_value_lambda_79(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_context.clone(), &s("get"), &[s("const")], false, false, "context.get")?;
    return Ok(add(&add(&s("Expected value is: "), &string_of(&v_called_1.clone())?)?, &s("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_80 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:23#en_errors_errors_value_lambda_80
pub fn p_en_errors_errors_value_lambda_80(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_context.clone(), &s("get"), &[s("enum")], false, false, "context.get")?;
    return Ok(add(&add(&s("Please choose a valid entry, one of: "), &string_of(&v_called_1.clone())?)?, &s("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_81 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:25#en_errors_errors_value_lambda_81
pub fn p_en_errors_errors_value_lambda_81(bound: &[V], args: &[V]) -> R {
    return Ok(s("Please choose a valid entry."));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_82 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:28#en_errors_errors_value_lambda_82
pub fn p_en_errors_errors_value_lambda_82(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    v_called_1 = method_call(&v_context.clone(), &s("get"), &[s("min")], false, false, "context.get")?;
    if truthy(&not(&is_undefined(&v_called_1.clone()))) {
        v_called_2 = method_call(&v_context.clone(), &s("get"), &[s("min")], false, false, "context.get")?;
        v_t_6 = v_called_2.clone();
    } else {
        v_called_3 = method_call(&v_context.clone(), &s("get"), &[s("exclMin")], false, false, "context.get")?;
        if truthy(&not(&is_undefined(&v_called_3.clone()))) {
            v_called_4 = method_call(&v_context.clone(), &s("get"), &[s("exclMin")], false, false, "context.get")?;
            v_t_5 = add(&v_called_4.clone(), &n(1.0_f64))?;
        } else {
            v_t_5 = s("-");
        }
        v_t_6 = v_t_5.clone();
    }
    return Ok(add(&add(&s("Min. Length: "), &string_of(&v_t_6.clone())?)?, &s("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_83 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:29#en_errors_errors_value_lambda_83
pub fn p_en_errors_errors_value_lambda_83(bound: &[V], args: &[V]) -> R {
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
    v_called_1 = method_call(&v_context.clone(), &s("get"), &[s("max")], false, false, "context.get")?;
    if truthy(&not(&is_undefined(&v_called_1.clone()))) {
        v_called_2 = method_call(&v_context.clone(), &s("get"), &[s("max")], false, false, "context.get")?;
        v_t_9 = v_called_2.clone();
    } else {
        v_called_3 = method_call(&v_context.clone(), &s("get"), &[s("exclMin")], false, false, "context.get")?;
        if truthy(&not(&is_undefined(&v_called_3.clone()))) {
            v_called_4 = method_call(&v_context.clone(), &s("get"), &[s("exclMin")], false, false, "context.get")?;
            v_t_8 = arith("sub", &v_called_4.clone(), &n(1.0_f64))?;
        } else {
            v_called_5 = method_call(&v_context.clone(), &s("get"), &[s("exclMax")], false, false, "context.get")?;
            if truthy(&not(&is_undefined(&v_called_5.clone()))) {
                v_called_6 = method_call(&v_context.clone(), &s("get"), &[s("exclMax")], false, false, "context.get")?;
                v_t_7 = arith("sub", &v_called_6.clone(), &n(1.0_f64))?;
            } else {
                v_t_7 = s("-");
            }
            v_t_8 = v_t_7.clone();
        }
        v_t_9 = v_t_8.clone();
    }
    return Ok(add(&add(&s("Max. Length: "), &string_of(&v_t_9.clone())?)?, &s("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_84 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:34#en_errors_errors_value_lambda_84
pub fn p_en_errors_errors_value_lambda_84(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_context.clone(), &s("get"), &[s("multipleOf")], false, false, "context.get")?;
    return Ok(add(&add(&s("Must be multiple of "), &string_of(&v_called_1.clone())?)?, &s("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_85 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:35#en_errors_errors_value_lambda_85
pub fn p_en_errors_errors_value_lambda_85(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    v_called_1 = method_call(&v_context.clone(), &s("getIn"), &[arr(vec![s("patternError"), s("en")])], false, false, "context.getIn")?;
    v_t_3 = v_called_1.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_3.clone())))) {
        v_called_2 = method_call(&v_context.clone(), &s("get"), &[s("pattern")], false, false, "context.get")?;
        v_t_3 = add(&s("match "), &v_called_2.clone())?;
    }
    return Ok(add(&add(&s("Input is invalid, must "), &string_of(&v_t_3.clone())?)?, &s("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_86 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:36#en_errors_errors_value_lambda_86
pub fn p_en_errors_errors_value_lambda_86(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    v_called_1 = method_call(&v_context.clone(), &s("get"), &[s("type")], false, false, "context.get")?;
    v_r_2 = p_typeToString_typeToString(&[], &[v_called_1.clone()])?;
    v_called_3 = method_call(&v_context.clone(), &s("get"), &[s("actual")], false, false, "context.get")?;
    return Ok(add(&add(&add(&add(&s("Wrong type, expected "), &string_of(&v_r_2.clone())?)?, &s(" and got "))?, &string_of(&v_called_3.clone())?)?, &s("."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_87 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:39#en_errors_errors_value_lambda_87
pub fn p_en_errors_errors_value_lambda_87(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_context.clone(), &s("get"), &[s("minContains")], false, false, "context.get")?;
    return Ok(add(&add(&s("Must have at least "), &string_of(&v_called_1.clone())?)?, &s(" occurrences of the specified element."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_errors_errors_value_lambda_88 (packages/dictionary/src/en/errors.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/errors.ts:40#en_errors_errors_value_lambda_88
pub fn p_en_errors_errors_value_lambda_88(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_context.clone(), &s("get"), &[s("maxContains")], false, false, "context.get")?;
    return Ok(add(&add(&s("Must have at max. "), &string_of(&v_called_1.clone())?)?, &s(" occurrences of the specified element."))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// labels (made once)
/// @origin @ui-schema/dictionary@0.0.0/en/labels.ts:1#labels (made once)
pub fn p_en_labels_labels_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("en_labels_labels_value"))?) {
        return Ok(property(&v_app.clone(), &s("en_labels_labels_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("en_labels_labels_value"), obj(vec![("loading", s("Loading")), ("ok", s("Ok")), ("add", s("Add")), ("remove", s("Remove")), ("delete", s("Delete")), ("delete-confirm", s("Confirm deletion")), ("add-number", s("Add number")), ("add-entry", s("Add entry")), ("entry", s("Entry")), ("remove-entry", s("Remove entry")), ("add-item", proc_value(p_en_labels_labels_value_lambda_89, vec![], "add-item")), ("remove-item", proc_value(p_en_labels_labels_value_lambda_90, vec![], "remove-item")), ("add-row", s("Add row")), ("remove-row", s("Remove row")), ("remove-rows", s("Remove rows")), ("move-up", s("Move up")), ("move-down", s("Move down")), ("move-to-position", proc_value(p_en_labels_labels_value_lambda_91, vec![], "move-to-position"))])).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("en_labels_labels_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_labels_labels_value_lambda_89 (packages/dictionary/src/en/labels.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/labels.ts:12#en_labels_labels_value_lambda_89
pub fn p_en_labels_labels_value_lambda_89(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_locale = arg(args, 1);
    let mut v_opt_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_opt_4: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&v_context.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_context.clone()) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_called_1 = method_call(&v_context.clone(), &s("getIn"), &[arr(vec![s("actionLabels"), v_locale.clone(), s("add")])], true, false, "context?.getIn")?;
        v_opt_2 = v_called_1.clone();
    }
    if truthy(&V::Bool(truthy(&v_opt_2.clone()))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_context.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_context.clone()) } }) {
            v_opt_4 = V::Undef;
        } else {
            v_called_3 = method_call(&v_context.clone(), &s("getIn"), &[arr(vec![s("actionLabels"), v_locale.clone(), s("add")])], true, false, "context?.getIn")?;
            v_opt_4 = v_called_3.clone();
        }
        v_t_5 = v_opt_4.clone();
    } else {
        v_t_5 = s("Add item");
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_labels_labels_value_lambda_90 (packages/dictionary/src/en/labels.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/labels.ts:16#en_labels_labels_value_lambda_90
pub fn p_en_labels_labels_value_lambda_90(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_locale = arg(args, 1);
    let mut v_opt_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_opt_4: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&v_context.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_context.clone()) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_called_1 = method_call(&v_context.clone(), &s("getIn"), &[arr(vec![s("actionLabels"), v_locale.clone(), s("remove")])], true, false, "context?.getIn")?;
        v_opt_2 = v_called_1.clone();
    }
    if truthy(&V::Bool(truthy(&v_opt_2.clone()))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_context.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_context.clone()) } }) {
            v_opt_4 = V::Undef;
        } else {
            v_called_3 = method_call(&v_context.clone(), &s("getIn"), &[arr(vec![s("actionLabels"), v_locale.clone(), s("remove")])], true, false, "context?.getIn")?;
            v_opt_4 = v_called_3.clone();
        }
        v_t_5 = v_opt_4.clone();
    } else {
        v_t_5 = s("Remove item");
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_labels_labels_value_lambda_91 (packages/dictionary/src/en/labels.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/labels.ts:25#en_labels_labels_value_lambda_91
pub fn p_en_labels_labels_value_lambda_91(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_context.clone(), &s("get"), &[s("nextIndex")], false, false, "context.get")?;
    return Ok(add(&add(&s("Move to "), &string_of(&v_called_1.clone())?)?, &s(". position"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// richText (made once)
/// @origin @ui-schema/dictionary@0.0.0/en/richText.ts:1#richText (made once)
pub fn p_en_richText_richText_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("en_richText_richText_value"))?) {
        return Ok(property(&v_app.clone(), &s("en_richText_richText_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("en_richText_richText_value"), obj(vec![("rich-text-h1", s("Headline 1")), ("rich-text-h2", s("Headline 2")), ("rich-text-h3", s("Headline 3")), ("rich-text-h4", s("Headline 4")), ("rich-text-h5", s("Headline 5")), ("rich-text-h6", s("Headline 6")), ("rich-text-quote", s("Quote")), ("rich-text-li", s("List")), ("rich-text-ol", s("Ordered List")), ("rich-text-code", s("Code Block")), ("rich-text-code-inline", s("Code Part")), ("rich-text-bold", s("Format Bold")), ("rich-text-italic", s("Format Italic")), ("rich-text-underline", s("Format Underline")), ("rich-text-enabled-markdown", s("MarkDown enabled"))])).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("en_richText_richText_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// dnd (made once)
/// @origin @ui-schema/dictionary@0.0.0/en/dnd.ts:1#dnd (made once)
pub fn p_en_dnd_dnd_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("en_dnd_dnd_value"))?) {
        return Ok(property(&v_app.clone(), &s("en_dnd_dnd_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("en_dnd_dnd_value"), obj(vec![("dnd-close-selection", s("Close Selection")), ("dnd-add-new", proc_value(p_en_dnd_dnd_value_lambda_92, vec![], "dnd-add-new")), ("dnd-add-a-block", proc_value(p_en_dnd_dnd_value_lambda_93, vec![], "dnd-add-a-block")), ("dnd-selection-title", s("Select Block")), ("dnd-show-block-info", s("Show Info")), ("dnd-close-all", s("Close All")), ("dnd-open-all", s("Open All")), ("dnd-move-up-down", s("Move up or down"))])).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("en_dnd_dnd_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_dnd_dnd_value_lambda_92 (packages/dictionary/src/en/dnd.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/dnd.ts:3#en_dnd_dnd_value_lambda_92
pub fn p_en_dnd_dnd_value_lambda_92(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_context.clone(), &s("getIn"), &[arr(vec![s("name"), s("en")])], false, false, "context.getIn")?;
    return Ok(add(&s("Add new "), &(if truthy(&V::Bool(truthy(&v_called_1.clone()))) { v_called_1.clone() } else { s("block") }))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// en_dnd_dnd_value_lambda_93 (packages/dictionary/src/en/dnd.ts)
/// @origin @ui-schema/dictionary@0.0.0/en/dnd.ts:4#en_dnd_dnd_value_lambda_93
pub fn p_en_dnd_dnd_value_lambda_93(bound: &[V], args: &[V]) -> R {
    let mut v_context = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_context.clone(), &s("getIn"), &[arr(vec![s("name"), s("en")])], false, false, "context.getIn")?;
    return Ok(add(&add(&s("Add a "), &(if truthy(&V::Bool(truthy(&v_called_1.clone()))) { v_called_1.clone() } else { s("block") }))?, &s("!"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// formats (made once)
/// @origin @ui-schema/dictionary@0.0.0/en/formats.ts:1#formats (made once)
pub fn p_en_formats_formats_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("en_formats_formats_value"))?) {
        return Ok(property(&v_app.clone(), &s("en_formats_formats_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("en_formats_formats_value"), obj(vec![("css", s("CSS")), ("mysql", s("MySQL")), ("php", s("PHP")), ("html", s("HTML")), ("js", s("JS")), ("json", s("JSON")), ("jsx", s("ReactJS")), ("tsx", s("ReactTS")), ("ts", s("Typescript")), ("nodejs", s("NodeJS"))])).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("en_formats_formats_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// pagination (made once)
/// @origin @ui-schema/dictionary@0.0.0/en/pagination.ts:1#pagination (made once)
pub fn p_en_pagination_pagination_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("en_pagination_pagination_value"))?) {
        return Ok(property(&v_app.clone(), &s("en_pagination_pagination_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("en_pagination_pagination_value"), obj(vec![("first-page", s("First page")), ("prev-page", s("Prev. page")), ("next-page", s("Next page")), ("last-page", s("Last page")), ("total", s("Total")), ("rows-per-page", s("Rows per page")), ("of", s("of")), ("all", s("all"))])).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("en_pagination_pagination_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typeToString (packages/dictionary/src/typeToString/typeToString.ts)
/// @origin @ui-schema/dictionary@0.0.0/typeToString/typeToString.ts:1#typeToString
pub fn p_typeToString_typeToString(bound: &[V], args: &[V]) -> R {
    let mut v_type = arg(args, 0);
    return Ok((if truthy(&V::Bool(strict_eq(&type_of(&v_type.clone()), &s("string")))) { v_type.clone() } else { (if truthy(&{ let t = not(&is_undefined(&v_type.clone())); if truthy(&t) { has_property(&v_type.clone(), &s("join"))? } else { t } }) { string_join(&v_type.clone(), &s(", "))? } else { s("") }) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "en_errors_errors_value" => Some((p_en_errors_errors_value as ProcFn, &[])),
        "en_errors_errors_value_lambda_79" => Some((p_en_errors_errors_value_lambda_79 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_80" => Some((p_en_errors_errors_value_lambda_80 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_81" => Some((p_en_errors_errors_value_lambda_81 as ProcFn, &[])),
        "en_errors_errors_value_lambda_82" => Some((p_en_errors_errors_value_lambda_82 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_83" => Some((p_en_errors_errors_value_lambda_83 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_84" => Some((p_en_errors_errors_value_lambda_84 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_85" => Some((p_en_errors_errors_value_lambda_85 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_86" => Some((p_en_errors_errors_value_lambda_86 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_87" => Some((p_en_errors_errors_value_lambda_87 as ProcFn, &["context"])),
        "en_errors_errors_value_lambda_88" => Some((p_en_errors_errors_value_lambda_88 as ProcFn, &["context"])),
        "en_labels_labels_value" => Some((p_en_labels_labels_value as ProcFn, &[])),
        "en_labels_labels_value_lambda_89" => Some((p_en_labels_labels_value_lambda_89 as ProcFn, &["context", "locale"])),
        "en_labels_labels_value_lambda_90" => Some((p_en_labels_labels_value_lambda_90 as ProcFn, &["context", "locale"])),
        "en_labels_labels_value_lambda_91" => Some((p_en_labels_labels_value_lambda_91 as ProcFn, &["context"])),
        "en_richText_richText_value" => Some((p_en_richText_richText_value as ProcFn, &[])),
        "en_dnd_dnd_value" => Some((p_en_dnd_dnd_value as ProcFn, &[])),
        "en_dnd_dnd_value_lambda_92" => Some((p_en_dnd_dnd_value_lambda_92 as ProcFn, &["context"])),
        "en_dnd_dnd_value_lambda_93" => Some((p_en_dnd_dnd_value_lambda_93 as ProcFn, &["context"])),
        "en_formats_formats_value" => Some((p_en_formats_formats_value as ProcFn, &[])),
        "en_pagination_pagination_value" => Some((p_en_pagination_pagination_value as ProcFn, &[])),
        "typeToString_typeToString" => Some((p_typeToString_typeToString as ProcFn, &["type"])),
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
