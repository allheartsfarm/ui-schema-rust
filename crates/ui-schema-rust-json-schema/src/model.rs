// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/json-pointer@0.5.0-alpha.2 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust_json_pointer::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust::model::*;

/// InheritKeywords (packages/json-schema/src/InheritKeywords/InheritKeywords.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/InheritKeywords/InheritKeywords.ts:5#InheritKeywords
pub fn p_InheritKeywords_InheritKeywords(bound: &[V], args: &[V]) -> R {
    let v_keywords = args.get(0).unwrap_or(&V::Undef);
    let v_should = args.get(1).unwrap_or(&V::Undef);
    return Ok(obj(vec![("handle", proc_value(p_InheritKeywords_InheritKeywords_lambda_1, vec![(*v_should).clone(), (*v_keywords).clone()], "handle"))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// requiredPlugin (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/RequiredPlugin/RequiredPlugin.ts:11#requiredPlugin (made once)
pub fn p_RequiredPlugin_requiredPlugin_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("RequiredPlugin_requiredPlugin_value"))?) {
        return Ok(property(&v_app, &crate::lit!("RequiredPlugin_requiredPlugin_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("RequiredPlugin_requiredPlugin_value"), obj(vec![("handle", export_value(p_RequiredPlugin_requiredPlugin_value_lambda_2, "handle", "RequiredPlugin_requiredPlugin_value_lambda_2"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("RequiredPlugin_requiredPlugin_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortPlugin (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/SortPlugin/SortPlugin.ts:5#SortPlugin (made once)
pub fn p_SortPlugin_SortPlugin_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("SortPlugin_SortPlugin_value"))?) {
        return Ok(property(&v_app, &crate::lit!("SortPlugin_SortPlugin_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("SortPlugin_SortPlugin_value"), obj(vec![("handle", export_value(p_SortPlugin_SortPlugin_value_lambda_3, "handle", "SortPlugin_SortPlugin_value_lambda_3"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("SortPlugin_SortPlugin_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// standardValidators (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:23#standardValidators (made once)
pub fn p_StandardValidators_standardValidators_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_value_4: V = V::Undef;
    let mut v_value_5: V = V::Undef;
    let mut v_item_6: V = V::Undef;
    let mut v_item_7: V = V::Undef;
    let mut v_item_8: V = V::Undef;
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
    if truthy(&has_own(&v_app, &crate::lit!("StandardValidators_standardValidators_value"))?) {
        return Ok(property(&v_app, &crate::lit!("StandardValidators_standardValidators_value"))?);
    } else {
        v_value_1 = p_ObjectValidator_objectValidator_value(&[], &[])?;
        v_value_2 = p_ArrayValidator_arrayItemsValidator_value(&[], &[])?;
        v_value_3 = p_ArrayValidator_arrayContainsValidator_value(&[], &[])?;
        v_value_4 = p_ArrayValidator_arrayUniqueValidator_value(&[], &[])?;
        v_value_5 = p_OneOfValidator_oneOfValidator_value(&[], &[])?;
        v_item_6 = obj(vec![("id", crate::lit!("ref")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_4, "validate", "StandardValidators_standardValidators_value_lambda_4"))]);
        v_item_7 = obj(vec![("id", crate::lit!("type")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_5, "validate", "StandardValidators_standardValidators_value_lambda_5"))]);
        v_item_8 = obj(vec![("validate", export_value(p_StandardValidators_standardValidators_value_lambda_6, "validate", "StandardValidators_standardValidators_value_lambda_6"))]);
        v_item_9 = obj(vec![("types", arr(vec![crate::lit!("string")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_7, "validate", "StandardValidators_standardValidators_value_lambda_7"))]);
        v_item_10 = obj(vec![("validate", export_value(p_StandardValidators_standardValidators_value_lambda_8, "validate", "StandardValidators_standardValidators_value_lambda_8"))]);
        v_item_11 = obj(vec![("validate", export_value(p_StandardValidators_standardValidators_value_lambda_9, "validate", "StandardValidators_standardValidators_value_lambda_9"))]);
        v_item_12 = obj(vec![("types", arr(vec![crate::lit!("number")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_10, "validate", "StandardValidators_standardValidators_value_lambda_10"))]);
        v_item_13 = obj(vec![("types", arr(vec![crate::lit!("string")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_11, "validate", "StandardValidators_standardValidators_value_lambda_11"))]);
        v_item_14 = obj(vec![("types", arr(vec![crate::lit!("number")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_12, "validate", "StandardValidators_standardValidators_value_lambda_12"))]);
        v_item_15 = obj(vec![("types", arr(vec![crate::lit!("array")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_13, "validate", "StandardValidators_standardValidators_value_lambda_13"))]);
        v_item_16 = obj(vec![("types", arr(vec![crate::lit!("object")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_14, "validate", "StandardValidators_standardValidators_value_lambda_14"))]);
        v_item_17 = obj(vec![("id", crate::lit!("required")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_15, "validate", "StandardValidators_standardValidators_value_lambda_15"))]);
        v_item_18 = obj(vec![("id", crate::lit!("unevaluatedProperties")), ("types", arr(vec![crate::lit!("object")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_16, "validate", "StandardValidators_standardValidators_value_lambda_16"))]);
        v_item_19 = obj(vec![("id", crate::lit!("if")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_17, "validate", "StandardValidators_standardValidators_value_lambda_17"))]);
        v_item_20 = obj(vec![("id", crate::lit!("allOf")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_18, "validate", "StandardValidators_standardValidators_value_lambda_18"))]);
        v_item_21 = obj(vec![("id", crate::lit!("anyOf")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_19, "validate", "StandardValidators_standardValidators_value_lambda_19"))]);
        v_item_22 = obj(vec![("id", crate::lit!("dependent")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_20, "validate", "StandardValidators_standardValidators_value_lambda_20"))]);
        let _ = put(&v_app, &crate::lit!("StandardValidators_standardValidators_value"), arr(vec![v_item_6.clone(), v_item_7.clone(), v_item_8.clone(), v_item_9.clone(), v_item_10.clone(), v_item_11.clone(), v_item_12.clone(), v_item_13.clone(), v_item_14.clone(), v_item_15.clone(), v_item_16.clone(), v_item_17.clone(), v_value_1.clone(), v_item_18.clone(), v_value_2.clone(), v_value_3.clone(), v_value_4.clone(), v_item_19.clone(), v_value_5.clone(), v_item_20.clone(), v_item_21.clone(), v_item_22.clone()])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("StandardValidators_standardValidators_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getValueType (packages/json-schema/src/Validator/getValueType.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/getValueType.ts:10#getValueType
pub fn p_getValueType_getValueType(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_left_6: V = V::Undef;
    let mut v_value_5: V = V::Undef;
    let mut v_value_7: V = V::Undef;
    if truthy(&V::Bool(strict_eq(v_value, &V::Null))) {
        return Ok(crate::lit!("null"));
    } else {
        v_port_1 = adapters::port("immutable.List.isList", &[(*v_value).clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_1))) {
            return Ok(crate::lit!("array"));
        } else {
            v_port_2 = adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "Map.isMap")?;
            v_t_4 = v_port_2.clone();
            if truthy(&not(&V::Bool(truthy(&v_t_4)))) {
                v_port_3 = adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?;
                v_t_4 = v_port_3.clone();
            }
            if truthy(&V::Bool(truthy(&v_t_4))) {
                return Ok(crate::lit!("object"));
            } else if truthy(&V::Bool(strict_eq(&type_of(v_value), &crate::lit!("object")))) {
                return Ok((if truthy(&V::Bool(strict_eq(&kind_of(v_value), &crate::lit!("list")))) { crate::lit!("array") } else { crate::lit!("object") }));
            } else {
                v_type = type_of(v_value);
                v_left_6 = v_type.clone();
                v_value_5 = p_getValueType_jsonTypes_value(&[], &[])?;
                if truthy(&has_property(&v_value_5, &v_left_6)?) {
                    v_value_7 = p_getValueType_jsonTypes_value(&[], &[])?;
                    return Ok(member(&v_value_7, &v_type)?);
                } else {
                    return Ok(V::Undef);
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createRegister (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:75#createRegister
pub fn p_Validator_createRegister(bound: &[V], args: &[V]) -> R {
    let v_validators = args.get(0).unwrap_or(&V::Undef);
    let mut v_scope_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_method_5: V = V::Undef;
    let mut v_register: V = V::Undef;
    let mut v_i_3: V = V::Undef;
    let mut v_validator: V = V::Undef;
    let mut v_ret_6: V = V::Undef;
    let mut v_opt_8: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let late_v_register = late_cell();
    v_scope_1 = obj(vec![]);
    v_r_2 = p_Validator_deduplicateByLast(&[], &[(*v_validators).clone()])?;
    v_port_4 = adapters::port("js.new.Map", &[], "")?;
    v_method_5 = proc_value(p_Validator_createRegister_lambda_21, vec![late_cap(&v_register, &late_v_register), (*v_validators).clone()], "toJSON");
    v_register = obj(vec![("valueHandlers", v_port_4.clone()), ("handlers", arr(vec![])), ("toJSON", v_method_5.clone())]);
    late_set(&late_v_register, &v_register);
    v_i_3 = n(1.0_f64);
    while truthy(&compare("le", &v_i_3, &count(&coalesce(&v_r_2, &arr(vec![])))?)?) {
        v_validator = at(&v_r_2, &v_i_3)?;
        v_ret_6 = V::Null;
        if truthy(&V::Bool(true)) {
            if truthy(&V::Bool(truthy(&member(&v_validator, &crate::lit!("types"))?))) {
                if truthy(&{ let t = V::Bool(strict_eq(&member(&v_validator, &crate::lit!("types"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_validator, &crate::lit!("types"))?) } }) {
                    v_opt_8 = V::Undef;
                } else {
                    v_called_7 = method_call(&member(&v_validator, &crate::lit!("types"))?, &crate::lit!("forEach"), &[proc_value(p_Validator_createRegister_lambda_22, vec![v_register.clone(), v_validator.clone()], "")], true, false, "validator.types?.forEach")?;
                    v_opt_8 = v_called_7.clone();
                }
            } else {
                v_called_9 = method_call(&member(&v_register, &crate::lit!("handlers"))?, &crate::lit!("push"), &[member(&v_validator, &crate::lit!("validate"))?], false, false, "register.handlers.push")?;
            }
            v_ret_6 = v_register.clone();
        }
        v_register = v_ret_6.clone();
        late_set(&late_v_register, &v_register);
        v_i_3 = add(&v_i_3, &n(1.0_f64))?;
    }
    v_register = v_register.clone();
    late_set(&late_v_register, &v_register);
    return Ok(v_register.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// makeParams (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:103#makeParams
pub fn p_Validator_makeParams(bound: &[V], args: &[V]) -> R {
    return Ok(obj(vec![("instanceLocation", arr(vec![])), ("keywordLocation", arr(vec![]))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Validator (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:124#Validator
pub fn p_Validator_Validator(bound: &[V], args: &[V]) -> R {
    let v_validators = args.get(0).unwrap_or(&V::Undef);
    let mut v_scope_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_register: V = V::Undef;
    let mut v_obj_3: V = V::Undef;
    let mut v_obj_4: V = V::Undef;
    v_scope_1 = obj(vec![]);
    v_r_2 = traced("Validator_createRegister", &[(*v_validators).clone()], p_Validator_createRegister)?;
    v_register = v_r_2.clone();
    let _ = put(&v_scope_1, &crate::lit!("validate"), proc_value(p_Validator_Validator_lambda_23, vec![v_register.clone(), (*v_validators).clone(), v_scope_1.clone()], "validate")).map(|_| V::Null)?;
    let _ = put(&v_scope_1, &crate::lit!("validateValue"), proc_value(p_Validator_Validator_lambda_24, vec![v_scope_1.clone()], "validateValue")).map(|_| V::Null)?;
    v_obj_3 = member(&v_scope_1, &crate::lit!("validateValue"))?;
    let _ = put(&v_obj_3, &crate::lit!("errors"), arr(vec![])).map(|_| V::Null)?;
    v_obj_4 = member(&v_scope_1, &crate::lit!("validateValue"))?;
    let _ = put(&v_obj_4, &crate::lit!("annotations"), arr(vec![])).map(|_| V::Null)?;
    return Ok(obj(vec![("validateValue", member(&v_scope_1, &crate::lit!("validateValue"))?), ("validate", member(&v_scope_1, &crate::lit!("validate"))?)]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// findLeastCommonMultiple (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:40#findLeastCommonMultiple
pub fn p_ValidatorPlugin_findLeastCommonMultiple(bound: &[V], args: &[V]) -> R {
    let mut v_values = arr(args.get(0..).map(|a| a.to_vec()).unwrap_or_default());
    let mut v_port_5: V = V::Undef;
    let mut v_holds_2: V = V::Undef;
    let mut v_i_1: V = V::Undef;
    let mut v_item_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_acc_9: V = V::Undef;
    let mut v_i_8: V = V::Undef;
    let mut v_item_10: V = V::Undef;
    let mut v_r_11: V = V::Undef;
    let mut v_scaleFactors: V = V::Undef;
    let mut v_a: V = V::Undef;
    let mut v_i_13: V = V::Undef;
    let mut v_b: V = V::Undef;
    let mut v_overallScale: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_acc_15: V = V::Undef;
    let mut v_i_14: V = V::Undef;
    let mut v_v: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_intValues: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_values), &crate::lit!("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_values, &crate::lit!("every"))?), &crate::lit!("function")))) } else { t } }) {
        v_port_5 = adapters::port("js.new.TypeError", &[crate::lit!("values.every is not a function")], "values.every")?;
        return Err(v_port_5.clone());
    } else {
        v_holds_2 = V::Bool(true);
        v_i_1 = n(1.0_f64);
        while truthy(&compare("le", &v_i_1, &count(&coalesce(&v_values, &arr(vec![])))?)?) {
            v_item_3 = at(&v_values, &v_i_1)?;
            v_r_4 = p_ValidatorPlugin_isFiniteNumber(&[], &[v_item_3.clone()])?;
            if truthy(&not(&V::Bool(truthy(&v_r_4)))) {
                v_holds_2 = V::Bool(false);
            } else {
                v_i_1 = add(&v_i_1, &n(1.0_f64))?;
                continue;
            }
            break;
        }
        if truthy(&not(&v_holds_2)) {
            v_port_6 = adapters::port("js.new.Error", &[crate::lit!("Non-finite input")], "")?;
            return Err(v_port_6.clone());
        } else {
            v_called_7 = method_call(&v_values, &crate::lit!("includes"), &[n(0.0_f64)], false, false, "values.includes")?;
            if truthy(&V::Bool(truthy(&v_called_7))) {
                return Ok(n(0.0_f64));
            } else if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_values), &crate::lit!("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_values, &crate::lit!("map"))?), &crate::lit!("function")))) } else { t } }) {
                v_port_12 = adapters::port("js.new.TypeError", &[crate::lit!("values.map is not a function")], "values.map")?;
                return Err(v_port_12.clone());
            } else {
                v_acc_9 = arr(vec![]);
                v_i_8 = n(1.0_f64);
                while truthy(&compare("le", &v_i_8, &count(&coalesce(&v_values, &arr(vec![])))?)?) {
                    v_item_10 = at(&v_values, &v_i_8)?;
                    v_r_11 = p_ValidatorPlugin_getScale(&[], &[v_item_10.clone()])?;
                    v_acc_9 = append(&v_acc_9, &[v_r_11.clone()])?;
                    v_i_8 = add(&v_i_8, &n(1.0_f64))?;
                }
                v_scaleFactors = v_acc_9.clone();
                v_a = n(1.0_f64);
                v_i_13 = n(1.0_f64);
                while truthy(&compare("le", &v_i_13, &count(&coalesce(&v_scaleFactors, &arr(vec![])))?)?) {
                    v_b = at(&v_scaleFactors, &v_i_13)?;
                    v_a = (match (&v_a, &v_b,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) * (*scalar_1))), _ => arith("mul", &v_a, &v_b)? });
                    v_i_13 = add(&v_i_13, &n(1.0_f64))?;
                }
                v_overallScale = v_a.clone();
                if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_values), &crate::lit!("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_values, &crate::lit!("map"))?), &crate::lit!("function")))) } else { t } }) {
                    v_port_16 = adapters::port("js.new.TypeError", &[crate::lit!("values.map is not a function")], "values.map")?;
                    return Err(v_port_16.clone());
                } else {
                    v_acc_15 = arr(vec![]);
                    v_i_14 = n(1.0_f64);
                    while truthy(&compare("le", &v_i_14, &count(&coalesce(&v_values, &arr(vec![])))?)?) {
                        v_v = at(&v_values, &v_i_14)?;
                        v_port_17 = adapters::port("js.Math.round", &[(match (&v_v, &v_overallScale,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) * (*scalar_1))), _ => arith("mul", &v_v, &v_overallScale)? })], "Math.round")?;
                        v_port_18 = adapters::port("js.BigInt", &[v_port_17.clone()], "BigInt")?;
                        v_acc_15 = append(&v_acc_15, &[v_port_18.clone()])?;
                        v_i_14 = add(&v_i_14, &n(1.0_f64))?;
                    }
                    v_intValues = v_acc_15.clone();
                    v_port_19 = adapters::port("immutable.reduce", &[v_intValues.clone(), proc_value(p_ValidatorPlugin_findLeastCommonMultiple_lambda_25, vec![], "")], "intValues.reduce")?;
                    v_port_20 = adapters::port("js.Number", &[v_port_19.clone()], "Number")?;
                    return Ok((match (&v_port_20, &v_overallScale,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) / (*scalar_1))), _ => arith("div", &v_port_20, &v_overallScale)? }));
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// mergeSchemas (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:81#mergeSchemas
pub fn p_ValidatorPlugin_mergeSchemas(bound: &[V], args: &[V]) -> R {
    let v_baseSchema = args.get(0).unwrap_or(&V::Undef);
    let mut v_appliedSchemas = arr(args.get(1..).map(|a| a.to_vec()).unwrap_or_default());
    let mut v_scope_1: V = V::Undef;
    let mut v_mergedSchema: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_i_7: V = V::Undef;
    let mut v_appliedSchema: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    v_scope_1 = obj(vec![]);
    v_mergedSchema = V::Undef;
    v_port_2 = adapters::port("immutable.instanceof.Map", &[(*v_baseSchema).clone()], "")?;
    if truthy(&v_port_2) {
        v_mergedSchema = (*v_baseSchema).clone();
    } else {
        if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(v_baseSchema))) { V::Bool(strict_eq(&type_of(v_baseSchema), &crate::lit!("object"))) } else { (*v_baseSchema).clone() })))) {
            v_r_3 = traced("createMap_fromJSOrdered", &[(*v_baseSchema).clone()], p_createMap_fromJSOrdered)?;
            v_t_4 = v_r_3.clone();
        } else {
            v_t_4 = V::Undef;
        }
        v_mergedSchema = v_t_4.clone();
    }
    v_port_5 = adapters::port("immutable.has", &[v_mergedSchema.clone(), crate::lit!("allOf")], "mergedSchema.has")?;
    if truthy(&V::Bool(truthy(&v_port_5))) {
        v_port_6 = adapters::port("immutable.remove", &[v_mergedSchema.clone(), crate::lit!("allOf")], "mergedSchema.remove")?;
        v_mergedSchema = v_port_6.clone();
    }
    let _ = put(&v_scope_1, &crate::lit!("typeConflict"), V::Bool(false)).map(|_| V::Null)?;
    v_i_7 = n(1.0_f64);
    while truthy(&compare("le", &v_i_7, &count(&v_appliedSchemas)?)?) {
        v_appliedSchema = at(&v_appliedSchemas, &v_i_7)?;
        v_t_9 = not(&V::Bool(truthy(&v_appliedSchema)));
        if truthy(&not(&v_t_9)) {
            v_r_8 = traced("CommonTypings_isSomeSchema", &[v_appliedSchema.clone()], p_CommonTypings_isSomeSchema)?;
            v_t_9 = not(&V::Bool(truthy(&v_r_8)));
        }
        if truthy(&V::Bool(truthy(&v_t_9))) {
        } else {
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_mergedSchema.clone()).map(|_| V::Null)?;
            v_port_10 = adapters::port("immutable.forEach", &[v_appliedSchema.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26, vec![v_scope_1.clone()], "")], "appliedSchema.forEach")?;
            v_mergedSchema = member(&v_scope_1, &crate::lit!("tmpSchema"))?;
        }
        v_i_7 = add(&v_i_7, &n(1.0_f64))?;
    }
    return Ok(v_mergedSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validatorPlugin (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:379#validatorPlugin (made once)
pub fn p_ValidatorPlugin_validatorPlugin_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ValidatorPlugin_validatorPlugin_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ValidatorPlugin_validatorPlugin_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ValidatorPlugin_validatorPlugin_value"), obj(vec![("handle", export_value(p_ValidatorPlugin_validatorPlugin_value_lambda_27, "handle", "ValidatorPlugin_validatorPlugin_value_lambda_27"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ValidatorPlugin_validatorPlugin_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_DUPLICATE_ITEMS (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:7#ERROR_DUPLICATE_ITEMS (made once)
pub fn p_ArrayValidator_ERROR_DUPLICATE_ITEMS_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ArrayValidator_ERROR_DUPLICATE_ITEMS_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_DUPLICATE_ITEMS_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ArrayValidator_ERROR_DUPLICATE_ITEMS_value"), crate::lit!("duplicate-items")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_DUPLICATE_ITEMS_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_NOT_FOUND_CONTAINS (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:8#ERROR_NOT_FOUND_CONTAINS (made once)
pub fn p_ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value"), crate::lit!("not-found-contains")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_MIN_CONTAINS (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:9#ERROR_MIN_CONTAINS (made once)
pub fn p_ArrayValidator_ERROR_MIN_CONTAINS_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ArrayValidator_ERROR_MIN_CONTAINS_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_MIN_CONTAINS_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ArrayValidator_ERROR_MIN_CONTAINS_value"), crate::lit!("min-contains")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_MIN_CONTAINS_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_MAX_CONTAINS (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:10#ERROR_MAX_CONTAINS (made once)
pub fn p_ArrayValidator_ERROR_MAX_CONTAINS_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ArrayValidator_ERROR_MAX_CONTAINS_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_MAX_CONTAINS_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ArrayValidator_ERROR_MAX_CONTAINS_value"), crate::lit!("max-contains")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_MAX_CONTAINS_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_ADDITIONAL_ITEMS (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:11#ERROR_ADDITIONAL_ITEMS (made once)
pub fn p_ArrayValidator_ERROR_ADDITIONAL_ITEMS_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ArrayValidator_ERROR_ADDITIONAL_ITEMS_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_ADDITIONAL_ITEMS_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ArrayValidator_ERROR_ADDITIONAL_ITEMS_value"), crate::lit!("additional-items")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_ERROR_ADDITIONAL_ITEMS_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateUniqueItems (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:52#validateUniqueItems
pub fn p_ArrayValidator_validateUniqueItems(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_uniqueItems: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_duplicates: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_acc_10: V = V::Undef;
    let mut v_i_9: V = V::Undef;
    let mut v_d: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("uniqueItems")], "schema.get")?;
    v_uniqueItems = v_port_1.clone();
    if truthy(&not(&V::Bool(truthy(&v_uniqueItems)))) {
        return Ok(V::Bool(true));
    } else {
        v_port_2 = adapters::port("immutable.value.is", &[], "")?;
        v_r_3 = p_ArrayValidator_findDuplicates(&[], &[(*v_value).clone(), v_port_2.clone()])?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_3), &crate::lit!("error")))) {
            return Ok(v_r_3.clone());
        } else {
            v_duplicates = v_r_3.clone();
            v_t_4 = compare("gt", &length_of(&v_duplicates), &n(0.0_f64))?;
            if truthy(&{ let t = v_t_4.clone(); if truthy(&t) { V::Bool(truthy(v_params)) } else { t } }) {
                v_port_6 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
                v_r_7 = traced("toPointer_toPointer", &[concatenate(&[v_port_6.clone(), arr(vec![crate::lit!("uniqueItems")])])], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_7), &crate::lit!("error")))) {
                    return Ok(v_r_7.clone());
                } else {
                    v_r_8 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_8), &crate::lit!("error")))) {
                        return Ok(v_r_8.clone());
                    } else if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_duplicates), &crate::lit!("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_duplicates, &crate::lit!("map"))?), &crate::lit!("function")))) } else { t } }) {
                        v_port_11 = adapters::port("js.new.TypeError", &[crate::lit!("duplicates.map is not a function")], "duplicates.map")?;
                        return Err(v_port_11.clone());
                    } else {
                        v_acc_10 = arr(vec![]);
                        v_i_9 = n(1.0_f64);
                        while truthy(&compare("le", &v_i_9, &count(&coalesce(&v_duplicates, &arr(vec![])))?)?) {
                            v_d = at(&v_duplicates, &v_i_9)?;
                            v_acc_10 = append(&v_acc_10, &[obj(vec![("value", member(&v_d, &crate::lit!("value"))?), ("indexes", member(&v_d, &crate::lit!("indexes"))?)])])?;
                            v_i_9 = add(&v_i_9, &n(1.0_f64))?;
                        }
                        v_called_5 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("duplicate-items")), ("keywordLocation", v_r_7.clone()), ("instanceLocation", v_r_8.clone()), ("context", obj(vec![("duplicates", v_acc_10.clone())]))])], false, false, "params.output.addError")?;
                    }
                }
            }
            return Ok(V::Bool(strict_eq(&length_of(&v_duplicates), &n(0.0_f64))));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateItemsAgainstSchema (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:86#validateItemsAgainstSchema
pub fn p_ArrayValidator_validateItemsAgainstSchema(bound: &[V], args: &[V]) -> R {
    let v_itemsToValidate = args.get(0).unwrap_or(&V::Undef);
    let v_schemaToValidate = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_found: V = V::Undef;
    let mut v_i: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_val: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_made_5: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_result: V = V::Undef;
    v_found = n(0.0_f64);
    v_i = n(0.0_f64);
    v_port_1 = adapters::port("js.iterator", &[(*v_itemsToValidate).clone()], "itemsToValidate")?;
    while truthy(&V::Bool(true)) {
        v_port_2 = adapters::port("js.next", &[v_port_1.clone()], "")?;
        if truthy(&member(&v_port_2, &crate::lit!("done"))?) {
        } else {
            v_val = member(&v_port_2, &crate::lit!("value"))?;
            v_port_4 = adapters::port("js.items", &[member(v_params, &crate::lit!("instanceLocation"))?], "params.instanceLocation")?;
            v_made_5 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
            v_called_3 = method_call(v_params, &crate::lit!("validate"), &[(*v_schemaToValidate).clone(), v_val.clone(), merge_maps(&arr(vec![(*v_params).clone(), obj(vec![("instanceLocation", concatenate(&[v_port_4.clone(), arr(vec![v_i.clone()])])), ("instanceKey", v_i.clone()), ("output", v_made_5.clone()), ("context", obj(vec![]))])]))?], false, false, "params.validate")?;
            v_result = v_called_3.clone();
            if truthy(&V::Bool(truthy(&member(&v_result, &crate::lit!("valid"))?))) {
                v_found = increment(&to_numeric(&v_found)?)?;
            }
            v_i = increment(&to_numeric(&v_i)?)?;
            continue;
        }
        break;
    }
    return Ok(obj(vec![("found", v_found.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateItems (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:159#validateItems
pub fn p_ArrayValidator_validateItems(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_r_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_prefixItems: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_items: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_additionalItemsAllowed: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_prefixItemsCount: V = V::Undef;
    let mut v_i: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_val: V = V::Undef;
    let mut v_itemSchema: V = V::Undef;
    let mut v_keyword: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_opt_19: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_called_17: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_r_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_r_16: V = V::Undef;
    let mut v_called_11: V = V::Undef;
    v_r_1 = p_ArrayValidator_normalizeArraySchema(&[], &[(*v_schema).clone()])?;
    v_check_2 = destructure(&v_r_1, &crate::lit!("prefixItems"), &V::Null)?;
    v_part_3 = member(&v_r_1, &crate::lit!("prefixItems"))?;
    v_prefixItems = v_part_3.clone();
    v_part_4 = member(&v_r_1, &crate::lit!("items"))?;
    v_items = v_part_4.clone();
    v_part_5 = member(&v_r_1, &crate::lit!("additionalItemsAllowed"))?;
    v_additionalItemsAllowed = v_part_5.clone();
    v_t_6 = (if truthy(&{ let t = V::Bool(strict_eq(&v_prefixItems, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_prefixItems) } }) { V::Undef } else { member(&v_prefixItems, &crate::lit!("size"))? });
    v_prefixItemsCount = (if truthy(&V::Bool(truthy(&v_t_6))) { v_t_6.clone() } else { n(0.0_f64) });
    v_i = n(0.0_f64);
    v_port_7 = adapters::port("js.iterator", &[(*v_value).clone()], "value")?;
    while truthy(&V::Bool(true)) {
        v_port_8 = adapters::port("js.next", &[v_port_7.clone()], "")?;
        if truthy(&member(&v_port_8, &crate::lit!("done"))?) {
        } else {
            v_val = member(&v_port_8, &crate::lit!("value"))?;
            v_itemSchema = V::Undef;
            v_keyword = V::Undef;
            if (match (&v_i, &v_prefixItemsCount,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &v_i, &v_prefixItemsCount)?) }) {
                v_port_9 = adapters::port("immutable.get", &[v_prefixItems.clone(), v_i.clone()], "")?;
                v_itemSchema = v_port_9.clone();
                v_port_10 = adapters::port("immutable.has", &[(*v_schema).clone(), crate::lit!("prefixItems")], "schema.has")?;
                v_keyword = (if truthy(&V::Bool(truthy(&v_port_10))) { crate::lit!("prefixItems") } else { crate::lit!("items") });
                if truthy(&V::Bool(truthy(&v_itemSchema))) {
                    if truthy(&{ let t = V::Bool(strict_eq(&v_prefixItems, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_prefixItems) } }) {
                        v_opt_19 = V::Undef;
                    } else {
                        v_port_18 = adapters::port("immutable.has", &[v_prefixItems.clone(), v_i.clone()], "prefixItems?.has")?;
                        v_opt_19 = v_port_18.clone();
                    }
                    if truthy(&V::Bool(truthy(&v_opt_19))) {
                        v_port_20 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
                        v_t_22 = concatenate(&[v_port_20.clone(), arr(vec![v_keyword.clone(), v_i.clone()])]);
                    } else {
                        v_port_21 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
                        v_t_22 = concatenate(&[v_port_21.clone(), arr(vec![v_keyword.clone()])]);
                    }
                    v_port_23 = adapters::port("js.items", &[member(v_params, &crate::lit!("instanceLocation"))?], "params.instanceLocation")?;
                    v_called_17 = method_call(v_params, &crate::lit!("validate"), &[v_itemSchema.clone(), v_val.clone(), merge_maps(&arr(vec![(*v_params).clone(), obj(vec![("keywordLocation", v_t_22.clone()), ("instanceLocation", concatenate(&[v_port_23.clone(), arr(vec![v_i.clone()])])), ("instanceKey", v_i.clone())])]))?], false, false, "params.validate")?;
                }
                v_i = increment(&to_numeric(&v_i)?)?;
                continue;
            }
            if truthy(&not(&V::Bool(truthy(&v_additionalItemsAllowed)))) {
                v_port_12 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
                v_port_13 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("items")], "schema.get")?;
                v_r_14 = traced("toPointer_toPointer", &[concatenate(&[v_port_12.clone(), arr(vec![(if truthy(&V::Bool(strict_eq(&v_port_13, &V::Bool(false)))) { crate::lit!("items") } else { crate::lit!("additionalItems") })])])], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_14), &crate::lit!("error")))) {
                } else {
                    v_port_15 = adapters::port("js.items", &[member(v_params, &crate::lit!("instanceLocation"))?], "params.instanceLocation")?;
                    v_r_16 = traced("toPointer_toPointer", &[concatenate(&[v_port_15.clone(), arr(vec![v_i.clone()])])], p_toPointer_toPointer)?;
                    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_16), &crate::lit!("error")))) {
                    } else {
                        v_called_11 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("additional-items")), ("keywordLocation", v_r_14.clone()), ("instanceLocation", v_r_16.clone())])], false, false, "params.output.addError")?;
                        v_i = increment(&to_numeric(&v_i)?)?;
                        continue;
                    }
                    return Ok(v_r_16.clone());
                }
                return Ok(v_r_14.clone());
            }
            v_itemSchema = v_items.clone();
            v_keyword = crate::lit!("items");
            if truthy(&V::Bool(truthy(&v_itemSchema))) {
                if truthy(&{ let t = V::Bool(strict_eq(&v_prefixItems, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_prefixItems) } }) {
                    v_opt_19 = V::Undef;
                } else {
                    v_port_18 = adapters::port("immutable.has", &[v_prefixItems.clone(), v_i.clone()], "prefixItems?.has")?;
                    v_opt_19 = v_port_18.clone();
                }
                if truthy(&V::Bool(truthy(&v_opt_19))) {
                    v_port_20 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
                    v_t_22 = concatenate(&[v_port_20.clone(), arr(vec![v_keyword.clone(), v_i.clone()])]);
                } else {
                    v_port_21 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
                    v_t_22 = concatenate(&[v_port_21.clone(), arr(vec![v_keyword.clone()])]);
                }
                v_port_23 = adapters::port("js.items", &[member(v_params, &crate::lit!("instanceLocation"))?], "params.instanceLocation")?;
                v_called_17 = method_call(v_params, &crate::lit!("validate"), &[v_itemSchema.clone(), v_val.clone(), merge_maps(&arr(vec![(*v_params).clone(), obj(vec![("keywordLocation", v_t_22.clone()), ("instanceLocation", concatenate(&[v_port_23.clone(), arr(vec![v_i.clone()])])), ("instanceKey", v_i.clone())])]))?], false, false, "params.validate")?;
            }
            v_i = increment(&to_numeric(&v_i)?)?;
            continue;
        }
        break;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateContains (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:220#validateContains
pub fn p_ArrayValidator_validateContains(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_containsSchema: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_minContains: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_maxContains: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_check_5: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_found: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_isDefaultMinContains: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_r_11: V = V::Undef;
    let mut v_r_12: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_r_15: V = V::Undef;
    let mut v_r_16: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("contains")], "schema.get")?;
    v_containsSchema = v_port_1.clone();
    if truthy(&{ let t = not(&V::Bool(strict_eq(&type_of(&v_containsSchema), &crate::lit!("object")))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_containsSchema, &V::Null)) } }) {
        return Ok(V::Undef);
    } else {
        v_port_2 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("minContains")], "schema.get")?;
        v_minContains = (if truthy(&{ let t = V::Bool(strict_eq(&v_port_2, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_2) } }) { n(1.0_f64) } else { v_port_2.clone() });
        v_port_3 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("maxContains")], "schema.get")?;
        v_maxContains = v_port_3.clone();
        v_r_4 = traced("ArrayValidator_validateItemsAgainstSchema", &[(*v_value).clone(), v_containsSchema.clone(), (*v_params).clone()], p_ArrayValidator_validateItemsAgainstSchema)?;
        v_check_5 = destructure(&v_r_4, &crate::lit!("found"), &V::Null)?;
        v_part_6 = member(&v_r_4, &crate::lit!("found"))?;
        v_found = v_part_6.clone();
        if (match (&v_found, &v_minContains,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &v_found, &v_minContains)?) }) {
            v_t_8 = V::Bool(strict_eq(&v_minContains, &n(1.0_f64)));
            if truthy(&v_t_8) {
                v_port_7 = adapters::port("immutable.has", &[(*v_schema).clone(), crate::lit!("minContains")], "schema.has")?;
                v_t_8 = not(&V::Bool(truthy(&v_port_7)));
            }
            v_isDefaultMinContains = v_t_8.clone();
            v_port_10 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
            v_r_11 = traced("toPointer_toPointer", &[concatenate(&[v_port_10.clone(), arr(vec![(if truthy(&V::Bool(truthy(&v_isDefaultMinContains))) { crate::lit!("contains") } else { crate::lit!("minContains") })])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_11), &crate::lit!("error")))) {
                return Ok(v_r_11.clone());
            } else {
                v_r_12 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_12), &crate::lit!("error")))) {
                    return Ok(v_r_12.clone());
                } else {
                    v_called_9 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj(vec![("error", (if truthy(&V::Bool(truthy(&v_isDefaultMinContains))) { crate::lit!("not-found-contains") } else { crate::lit!("min-contains") })), ("keywordLocation", v_r_11.clone()), ("instanceLocation", v_r_12.clone()), ("context", obj(vec![("minContains", v_minContains.clone()), ("found", v_found.clone())]))])], false, false, "params.output.addError")?;
                }
            }
        }
        if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_maxContains), &crate::lit!("number"))); if truthy(&t) { (match (&v_found, &v_maxContains,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) > (*scalar_1))), _ => compare("gt", &v_found, &v_maxContains)? }) } else { t } }) {
            v_port_14 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
            v_r_15 = traced("toPointer_toPointer", &[concatenate(&[v_port_14.clone(), arr(vec![crate::lit!("maxContains")])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_15), &crate::lit!("error")))) {
                return Ok(v_r_15.clone());
            } else {
                v_r_16 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_16), &crate::lit!("error")))) {
                    return Ok(v_r_16.clone());
                } else {
                    v_called_13 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("max-contains")), ("keywordLocation", v_r_15.clone()), ("instanceLocation", v_r_16.clone()), ("context", obj(vec![("maxContains", v_maxContains.clone()), ("found", v_found.clone())]))])], false, false, "params.output.addError")?;
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// arrayItemsValidator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:263#arrayItemsValidator (made once)
pub fn p_ArrayValidator_arrayItemsValidator_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ArrayValidator_arrayItemsValidator_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_arrayItemsValidator_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ArrayValidator_arrayItemsValidator_value"), obj(vec![("id", crate::lit!("arrayItems")), ("types", arr(vec![crate::lit!("array")])), ("validate", export_value(p_ArrayValidator_arrayItemsValidator_value_lambda_28, "validate", "ArrayValidator_arrayItemsValidator_value_lambda_28"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_arrayItemsValidator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// arrayContainsValidator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:283#arrayContainsValidator (made once)
pub fn p_ArrayValidator_arrayContainsValidator_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ArrayValidator_arrayContainsValidator_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_arrayContainsValidator_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ArrayValidator_arrayContainsValidator_value"), obj(vec![("id", crate::lit!("arrayContains")), ("types", arr(vec![crate::lit!("array")])), ("validate", export_value(p_ArrayValidator_arrayContainsValidator_value_lambda_29, "validate", "ArrayValidator_arrayContainsValidator_value_lambda_29"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_arrayContainsValidator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// arrayUniqueValidator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:295#arrayUniqueValidator (made once)
pub fn p_ArrayValidator_arrayUniqueValidator_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ArrayValidator_arrayUniqueValidator_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_arrayUniqueValidator_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ArrayValidator_arrayUniqueValidator_value"), obj(vec![("id", crate::lit!("arrayUnique")), ("types", arr(vec![crate::lit!("array")])), ("validate", export_value(p_ArrayValidator_arrayUniqueValidator_value_lambda_30, "validate", "ArrayValidator_arrayUniqueValidator_value_lambda_30"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ArrayValidator_arrayUniqueValidator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_EMAIL_INVALID (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/EmailValidator/EmailValidator.ts:3#ERROR_EMAIL_INVALID (made once)
pub fn p_EmailValidator_ERROR_EMAIL_INVALID_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("EmailValidator_ERROR_EMAIL_INVALID_value"))?) {
        return Ok(property(&v_app, &crate::lit!("EmailValidator_ERROR_EMAIL_INVALID_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("EmailValidator_ERROR_EMAIL_INVALID_value"), crate::lit!("email-invalid")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("EmailValidator_ERROR_EMAIL_INVALID_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateEmail (packages/json-schema/src/Validators/EmailValidator/EmailValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/EmailValidator/EmailValidator.ts:5#validateEmail
pub fn p_EmailValidator_validateEmail(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_3: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_t_3 = V::Bool(strict_eq(&type_of(v_value), &crate::lit!("string")));
    if truthy(&v_t_3) {
        v_port_1 = adapters::port("js.new.RegExp", &[crate::lit!("^(([^<>()[\\]\\\\.,;:\\s@\"]+(\\.[^<>()[\\]\\\\.,;:\\s@\"]+)*)|(\".+\"))@((\\[[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}])|(([a-zA-Z\\-0-9]+\\.)+[a-zA-Z]{2,}))$"), crate::lit!("")], "")?;
        v_port_2 = adapters::port("js.test", &[v_port_1.clone(), (*v_value).clone()], "")?;
        v_t_3 = not(&V::Bool(truthy(&v_port_2)));
    }
    if truthy(&V::Bool(truthy(&v_t_3))) {
        return Ok(V::Bool(false));
    } else {
        return Ok(V::Bool(true));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// emailValidator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/EmailValidator/EmailValidator.ts:18#emailValidator (made once)
pub fn p_EmailValidator_emailValidator_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("EmailValidator_emailValidator_value"))?) {
        return Ok(property(&v_app, &crate::lit!("EmailValidator_emailValidator_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("EmailValidator_emailValidator_value"), obj(vec![("id", crate::lit!("format:email")), ("types", arr(vec![crate::lit!("string")])), ("validate", export_value(p_EmailValidator_emailValidator_value_lambda_31, "validate", "EmailValidator_emailValidator_value_lambda_31"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("EmailValidator_emailValidator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_MIN_LENGTH (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MinMaxValidator/MinMaxValidatorErrorCodes.ts:1#ERROR_MIN_LENGTH (made once)
pub fn p_MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value"))?) {
        return Ok(property(&v_app, &crate::lit!("MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value"), crate::lit!("min-length")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_MAX_LENGTH (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MinMaxValidator/MinMaxValidatorErrorCodes.ts:2#ERROR_MAX_LENGTH (made once)
pub fn p_MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value"))?) {
        return Ok(property(&v_app, &crate::lit!("MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value"), crate::lit!("max-length")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateMinMaxArray (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidatorArray.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MinMaxValidator/MinMaxValidatorArray.ts:6#validateMinMaxArray
pub fn p_MinMaxValidatorArray_validateMinMaxArray(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_output = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_minItems: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_maxItems: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    if truthy(&is_undefined(v_value)) {
        return Ok(V::Undef);
    } else {
        v_port_1 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("minItems")], "schema.get")?;
        v_minItems = v_port_1.clone();
        v_port_2 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("maxItems")], "schema.get")?;
        v_maxItems = v_port_2.clone();
        if truthy(&V::Bool(truthy(&v_minItems))) {
            v_port_3 = adapters::port("immutable.List.isList", &[(*v_value).clone()], "List.isList")?;
            if truthy(&V::Bool(truthy(&v_port_3))) {
                v_port_4 = adapters::port("immutable.size", &[(*v_value).clone()], "")?;
                if (match (&v_port_4, &v_minItems,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &v_port_4, &v_minItems)?) }) {
                    v_called_5 = method_call(v_output, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("min-length")), ("context", obj(vec![("min", v_minItems.clone())]))])], false, false, "output.addError")?;
                }
            } else if truthy(&V::Bool(strict_eq(&kind_of(v_value), &crate::lit!("list")))) {
                if truthy(&compare("lt", &length_of(v_value), &v_minItems)?) {
                    v_called_6 = method_call(v_output, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("min-length")), ("context", obj(vec![("min", v_minItems.clone())]))])], false, false, "output.addError")?;
                }
            }
        }
        if truthy(&V::Bool(truthy(&v_maxItems))) {
            v_port_7 = adapters::port("immutable.List.isList", &[(*v_value).clone()], "List.isList")?;
            if truthy(&V::Bool(truthy(&v_port_7))) {
                v_port_8 = adapters::port("immutable.size", &[(*v_value).clone()], "")?;
                if (match (&v_port_8, &v_maxItems,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) > (*scalar_1)), _ => truthy(&compare("gt", &v_port_8, &v_maxItems)?) }) {
                    v_called_9 = method_call(v_output, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("max-length")), ("context", obj(vec![("max", v_maxItems.clone())]))])], false, false, "output.addError")?;
                }
            } else if truthy(&V::Bool(strict_eq(&kind_of(v_value), &crate::lit!("list")))) {
                if truthy(&compare("gt", &length_of(v_value), &v_maxItems)?) {
                    v_called_10 = method_call(v_output, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("max-length")), ("context", obj(vec![("max", v_maxItems.clone())]))])], false, false, "output.addError")?;
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateMinMaxNumber (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidatorNumber.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MinMaxValidator/MinMaxValidatorNumber.ts:5#validateMinMaxNumber
pub fn p_MinMaxValidatorNumber_validateMinMaxNumber(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_output = args.get(2).unwrap_or(&V::Undef);
    let mut v_called_1: V = V::Undef;
    let mut v_minimum: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_exclusiveMinimum: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_maximum: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_exclusiveMaximum: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_called_11: V = V::Undef;
    let mut v_called_12: V = V::Undef;
    if truthy(&is_undefined(v_value)) {
        return Ok(V::Undef);
    } else {
        v_called_1 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("minimum")], false, false, "schema.get")?;
        v_minimum = v_called_1.clone();
        v_called_2 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMinimum")], false, false, "schema.get")?;
        v_exclusiveMinimum = v_called_2.clone();
        v_called_3 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("maximum")], false, false, "schema.get")?;
        v_maximum = v_called_3.clone();
        v_called_4 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMaximum")], false, false, "schema.get")?;
        v_exclusiveMaximum = v_called_4.clone();
        if truthy(&V::Bool(strict_eq(&type_of(v_value), &crate::lit!("number")))) {
            if truthy(&V::Bool(strict_eq(&type_of(&v_minimum), &crate::lit!("number")))) {
                if truthy(&V::Bool(strict_eq(&type_of(&v_exclusiveMinimum), &crate::lit!("boolean")))) {
                    if truthy(&{ let t = V::Bool(truthy(&v_exclusiveMinimum)); if truthy(&t) { (match (v_value, &v_minimum,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) <= (*scalar_1))), _ => compare("le", v_value, &v_minimum)? }) } else { t } }) {
                        v_called_5 = method_call(v_output, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("min-length")), ("context", obj(vec![("exclMin", v_minimum.clone())]))])], false, false, "output.addError")?;
                    } else if truthy(&{ let t = not(&V::Bool(truthy(&v_exclusiveMinimum))); if truthy(&t) { (match (v_value, &v_minimum,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", v_value, &v_minimum)? }) } else { t } }) {
                        v_called_6 = method_call(v_output, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("min-length")), ("context", obj(vec![("min", v_minimum.clone())]))])], false, false, "output.addError")?;
                    }
                } else if (match (v_value, &v_minimum,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", v_value, &v_minimum)?) }) {
                    v_called_7 = method_call(v_output, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("min-length")), ("context", obj(vec![("min", v_minimum.clone())]))])], false, false, "output.addError")?;
                }
            }
            if truthy(&V::Bool(strict_eq(&type_of(&v_exclusiveMinimum), &crate::lit!("number")))) {
                if (match (v_value, &v_exclusiveMinimum,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) <= (*scalar_1)), _ => truthy(&compare("le", v_value, &v_exclusiveMinimum)?) }) {
                    v_called_8 = method_call(v_output, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("min-length")), ("context", obj(vec![("exclMin", v_exclusiveMinimum.clone())]))])], false, false, "output.addError")?;
                }
            }
            if truthy(&V::Bool(strict_eq(&type_of(&v_maximum), &crate::lit!("number")))) {
                if truthy(&V::Bool(strict_eq(&type_of(&v_exclusiveMaximum), &crate::lit!("boolean")))) {
                    if truthy(&{ let t = V::Bool(truthy(&v_exclusiveMaximum)); if truthy(&t) { (match (v_value, &v_maximum,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) >= (*scalar_1))), _ => compare("ge", v_value, &v_maximum)? }) } else { t } }) {
                        v_called_9 = method_call(v_output, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("max-length")), ("context", obj(vec![("exclMax", v_maximum.clone())]))])], false, false, "output.addError")?;
                    } else if truthy(&{ let t = not(&V::Bool(truthy(&v_exclusiveMaximum))); if truthy(&t) { (match (v_value, &v_maximum,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) > (*scalar_1))), _ => compare("gt", v_value, &v_maximum)? }) } else { t } }) {
                        v_called_10 = method_call(v_output, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("max-length")), ("context", obj(vec![("max", v_maximum.clone())]))])], false, false, "output.addError")?;
                    }
                } else if (match (v_value, &v_maximum,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) > (*scalar_1)), _ => truthy(&compare("gt", v_value, &v_maximum)?) }) {
                    v_called_11 = method_call(v_output, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("max-length")), ("context", obj(vec![("max", v_maximum.clone())]))])], false, false, "output.addError")?;
                }
            }
            if truthy(&V::Bool(strict_eq(&type_of(&v_exclusiveMaximum), &crate::lit!("number")))) {
                if (match (v_value, &v_exclusiveMaximum,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) >= (*scalar_1)), _ => truthy(&compare("ge", v_value, &v_exclusiveMaximum)?) }) {
                    v_called_12 = method_call(v_output, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("max-length")), ("context", obj(vec![("exclMax", v_exclusiveMaximum.clone())]))])], false, false, "output.addError")?;
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateMinMaxString (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidatorString.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MinMaxValidator/MinMaxValidatorString.ts:5#validateMinMaxString
pub fn p_MinMaxValidatorString_validateMinMaxString(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_output = args.get(2).unwrap_or(&V::Undef);
    let mut v_called_1: V = V::Undef;
    let mut v_minLength: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_maxLength: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if truthy(&is_undefined(v_value)) {
        return Ok(V::Undef);
    } else {
        if truthy(&V::Bool(strict_eq(&type_of(v_value), &crate::lit!("string")))) {
            v_called_1 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("minLength")], false, false, "schema.get")?;
            v_minLength = v_called_1.clone();
            v_called_2 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("maxLength")], false, false, "schema.get")?;
            v_maxLength = v_called_2.clone();
            if truthy(&{ let t = V::Bool(truthy(&v_minLength)); if truthy(&t) { (match (&v_minLength,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) > 0.0_f64)), _ => compare("gt", &v_minLength, &n(0.0_f64))? }) } else { t } }) {
                if truthy(&compare("lt", &member(v_value, &crate::lit!("length"))?, &v_minLength)?) {
                    v_called_3 = method_call(v_output, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("min-length")), ("context", obj(vec![("min", v_minLength.clone())]))])], false, false, "output.addError")?;
                }
            }
            if truthy(&{ let t = V::Bool(truthy(&v_maxLength)); if truthy(&t) { (match (&v_maxLength,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) > 0.0_f64)), _ => compare("gt", &v_maxLength, &n(0.0_f64))? }) } else { t } }) {
                if truthy(&compare("gt", &member(v_value, &crate::lit!("length"))?, &v_maxLength)?) {
                    v_called_4 = method_call(v_output, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("max-length")), ("context", obj(vec![("max", v_maxLength.clone())]))])], false, false, "output.addError")?;
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateMinMaxObject (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidatorObject.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MinMaxValidator/MinMaxValidatorObject.ts:6#validateMinMaxObject
pub fn p_MinMaxValidatorObject_validateMinMaxObject(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_output = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_minProperties: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_maxProperties: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_called_17: V = V::Undef;
    let mut v_called_18: V = V::Undef;
    if truthy(&is_undefined(v_value)) {
        return Ok(V::Undef);
    } else {
        v_port_1 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("minProperties")], "schema.get")?;
        v_minProperties = v_port_1.clone();
        v_port_2 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("maxProperties")], "schema.get")?;
        v_maxProperties = v_port_2.clone();
        if truthy(&V::Bool(truthy(&v_minProperties))) {
            v_port_3 = adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "Map.isMap")?;
            v_t_5 = v_port_3.clone();
            if truthy(&not(&V::Bool(truthy(&v_t_5)))) {
                v_port_4 = adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?;
                v_t_5 = v_port_4.clone();
            }
            if truthy(&V::Bool(truthy(&v_t_5))) {
                v_port_6 = adapters::port("immutable.toSeq", &[(*v_value).clone()], "value.toSeq")?;
                v_port_7 = adapters::port("immutable.keySeq", &[v_port_6.clone()], "")?;
                v_port_8 = adapters::port("immutable.size", &[v_port_7.clone()], "")?;
                if truthy(&compare("lt", &(if truthy(&V::Bool(truthy(&v_port_8))) { v_port_8.clone() } else { n(0.0_f64) }), &v_minProperties)?) {
                    v_called_9 = method_call(v_output, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("min-length")), ("context", obj(vec![("min", v_minProperties.clone())]))])], false, false, "output.addError")?;
                }
            } else if truthy(&V::Bool(strict_eq(&type_of(v_value), &crate::lit!("object")))) {
                if truthy(&compare("lt", &length_of(&keys_of(v_value)?), &v_minProperties)?) {
                    v_called_10 = method_call(v_output, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("min-length")), ("context", obj(vec![("min", v_minProperties.clone())]))])], false, false, "output.addError")?;
                }
            }
        }
        if truthy(&V::Bool(truthy(&v_maxProperties))) {
            v_port_11 = adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "Map.isMap")?;
            v_t_13 = v_port_11.clone();
            if truthy(&not(&V::Bool(truthy(&v_t_13)))) {
                v_port_12 = adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?;
                v_t_13 = v_port_12.clone();
            }
            if truthy(&V::Bool(truthy(&v_t_13))) {
                v_port_14 = adapters::port("immutable.toSeq", &[(*v_value).clone()], "value.toSeq")?;
                v_port_15 = adapters::port("immutable.keySeq", &[v_port_14.clone()], "")?;
                v_port_16 = adapters::port("immutable.size", &[v_port_15.clone()], "")?;
                if truthy(&compare("gt", &(if truthy(&V::Bool(truthy(&v_port_16))) { v_port_16.clone() } else { n(0.0_f64) }), &v_maxProperties)?) {
                    v_called_17 = method_call(v_output, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("max-length")), ("context", obj(vec![("max", v_maxProperties.clone())]))])], false, false, "output.addError")?;
                }
            } else if truthy(&V::Bool(strict_eq(&type_of(v_value), &crate::lit!("object")))) {
                if truthy(&compare("gt", &length_of(&keys_of(v_value)?), &v_maxProperties)?) {
                    v_called_18 = method_call(v_output, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("max-length")), ("context", obj(vec![("max", v_maxProperties.clone())]))])], false, false, "output.addError")?;
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_MULTIPLE_OF (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MultipleOfValidator/MultipleOfValidator.ts:1#ERROR_MULTIPLE_OF (made once)
pub fn p_MultipleOfValidator_ERROR_MULTIPLE_OF_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("MultipleOfValidator_ERROR_MULTIPLE_OF_value"))?) {
        return Ok(property(&v_app, &crate::lit!("MultipleOfValidator_ERROR_MULTIPLE_OF_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("MultipleOfValidator_ERROR_MULTIPLE_OF_value"), crate::lit!("multiple-of")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("MultipleOfValidator_ERROR_MULTIPLE_OF_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateMultipleOf (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MultipleOfValidator/MultipleOfValidator.ts:8#validateMultipleOf
pub fn p_MultipleOfValidator_validateMultipleOf(bound: &[V], args: &[V]) -> R {
    let v_multipleOf = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_scale: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_scaledValue: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_scaledMultipleOf: V = V::Undef;
    let mut v_left_12: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&type_of(v_value), &crate::lit!("number"))); if truthy(&t) { V::Bool(strict_eq(&type_of(v_multipleOf), &crate::lit!("number"))) } else { t } }) {
        v_port_1 = adapters::port("js.Number.isFinite", &[(*v_value).clone()], "Number.isFinite")?;
        v_t_3 = not(&V::Bool(truthy(&v_port_1)));
        if truthy(&not(&v_t_3)) {
            v_port_2 = adapters::port("js.Number.isFinite", &[(*v_multipleOf).clone()], "Number.isFinite")?;
            v_t_3 = not(&V::Bool(truthy(&v_port_2)));
        }
        if truthy(&{ let t = V::Bool(truthy(&v_t_3)); if truthy(&t) { t } else { V::Bool(strict_eq(v_multipleOf, &n(0.0_f64))) } }) {
            return Ok(V::Bool(false));
        } else {
            v_r_4 = p_MultipleOfValidator_getScale(&[], &[(*v_value).clone()])?;
            v_r_5 = p_MultipleOfValidator_getScale(&[], &[(*v_multipleOf).clone()])?;
            v_port_6 = adapters::port("js.Math.max", &[v_r_4.clone(), v_r_5.clone()], "Math.max")?;
            v_scale = v_port_6.clone();
            v_port_7 = adapters::port("js.Math.round", &[(match (v_value, &v_scale,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) * (*scalar_1))), _ => arith("mul", v_value, &v_scale)? })], "Math.round")?;
            v_port_8 = adapters::port("js.BigInt", &[v_port_7.clone()], "BigInt")?;
            v_scaledValue = v_port_8.clone();
            v_port_9 = adapters::port("js.Math.round", &[arith("mul", v_multipleOf, &v_scale)?], "Math.round")?;
            v_port_10 = adapters::port("js.BigInt", &[v_port_9.clone()], "BigInt")?;
            v_scaledMultipleOf = v_port_10.clone();
            v_left_12 = remainder(&v_scaledValue, &v_scaledMultipleOf)?;
            v_port_11 = adapters::port("js.BigInt", &[crate::lit!("0")], "")?;
            return Ok(V::Bool(strict_eq(&v_left_12, &v_port_11)));
        }
    } else {
        return Ok(V::Bool(true));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_ADDITIONAL_PROPERTIES (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:6#ERROR_ADDITIONAL_PROPERTIES (made once)
pub fn p_ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value"), crate::lit!("additional-properties")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateObject (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:8#validateObject
pub fn p_ObjectValidator_validateObject(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_scope_1: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_isRealObject: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_properties: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_t_15: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_valueProperties: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_schemaProperties: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_r_23: V = V::Undef;
    let mut v_r_24: V = V::Undef;
    let mut v_called_21: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_propertyNames: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_t_28: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_t_31: V = V::Undef;
    let mut v_keys: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_t_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_opt_36: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    v_scope_1 = obj(vec![]);
    v_t_6 = not(&is_undefined(v_value));
    if truthy(&v_t_6) {
        v_t_3 = { let t = V::Bool(strict_eq(&type_of(v_value), &crate::lit!("object"))); if truthy(&t) { V::Bool(!strict_eq(v_value, &V::Null)) } else { t } };
        if truthy(&not(&v_t_3)) {
            v_port_2 = adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "ImmutableMap.isMap")?;
            v_t_3 = v_port_2.clone();
        }
        v_t_5 = v_t_3.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_5)))) {
            v_port_4 = adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?;
            v_t_5 = v_port_4.clone();
        }
        v_t_6 = v_t_5.clone();
    }
    v_t_8 = v_t_6.clone();
    if truthy(&V::Bool(truthy(&v_t_8))) {
        v_port_7 = adapters::port("immutable.List.isList", &[(*v_value).clone()], "List.isList")?;
        v_t_8 = not(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_port_7))) { v_port_7.clone() } else { V::Bool(strict_eq(&kind_of(v_value), &crate::lit!("list"))) }))));
    }
    v_isRealObject = v_t_8.clone();
    v_port_9 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("properties")], "schema.get")?;
    v_properties = v_port_9.clone();
    v_port_10 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("additionalProperties")], "schema.get")?;
    v_t_11 = V::Bool(strict_eq(&v_port_10, &V::Bool(false)));
    v_t_12 = (if truthy(&v_t_11) { v_properties.clone() } else { v_t_11.clone() });
    if truthy(&{ let t = V::Bool(truthy(&v_t_12)); if truthy(&t) { V::Bool(truthy(&v_isRealObject)) } else { t } }) {
        let _ = put(&v_scope_1, &crate::lit!("hasAdditional"), V::Bool(false)).map(|_| V::Null)?;
        v_port_13 = adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "ImmutableMap.isMap")?;
        v_t_15 = v_port_13.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_15)))) {
            v_port_14 = adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?;
            v_t_15 = v_port_14.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_15))) {
            v_port_16 = adapters::port("immutable.toSeq", &[(*v_value).clone()], "value.toSeq")?;
            v_port_17 = adapters::port("immutable.keySeq", &[v_port_16.clone()], "")?;
            v_t_18 = v_port_17.clone();
        } else {
            v_t_18 = keys_of(v_value)?;
        }
        v_valueProperties = v_t_18.clone();
        v_port_19 = adapters::port("immutable.keySeq", &[v_properties.clone()], "properties.keySeq")?;
        v_schemaProperties = v_port_19.clone();
        v_port_20 = adapters::port("immutable.forEach", &[v_valueProperties.clone(), proc_value(p_ObjectValidator_validateObject_lambda_32, vec![v_schemaProperties.clone(), v_scope_1.clone()], "")], "valueProperties.forEach")?;
        if truthy(&V::Bool(truthy(&member(&v_scope_1, &crate::lit!("hasAdditional"))?))) {
            v_port_22 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
            v_r_23 = traced("toPointer_toPointer", &[concatenate(&[v_port_22.clone(), arr(vec![crate::lit!("additionalProperties")])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_23), &crate::lit!("error")))) {
                return Ok(v_r_23.clone());
            } else {
                v_r_24 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_24), &crate::lit!("error")))) {
                    return Ok(v_r_24.clone());
                } else {
                    v_called_21 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("additional-properties")), ("keywordLocation", v_r_23.clone()), ("instanceLocation", v_r_24.clone())])], false, false, "params.output.addError")?;
                }
            }
        }
    }
    v_port_25 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("propertyNames")], "schema.get")?;
    v_propertyNames = v_port_25.clone();
    if truthy(&{ let t = V::Bool(truthy(&v_propertyNames)); if truthy(&t) { V::Bool(truthy(&v_isRealObject)) } else { t } }) {
        v_port_26 = adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "ImmutableMap.isMap")?;
        v_t_28 = v_port_26.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_28)))) {
            v_port_27 = adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?;
            v_t_28 = v_port_27.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_28))) {
            v_port_29 = adapters::port("immutable.toSeq", &[(*v_value).clone()], "value.toSeq")?;
            v_port_30 = adapters::port("immutable.keySeq", &[v_port_29.clone()], "")?;
            v_t_31 = v_port_30.clone();
        } else {
            v_t_31 = keys_of(v_value)?;
        }
        v_keys = v_t_31.clone();
        v_port_32 = adapters::port("immutable.forEach", &[v_keys.clone(), proc_value(p_ObjectValidator_validateObject_lambda_33, vec![(*v_params).clone(), v_propertyNames.clone()], "")], "keys.forEach")?;
    }
    v_t_33 = member(v_params, &crate::lit!("recursive"))?;
    if truthy(&{ let t = V::Bool(truthy(&v_t_33)); if truthy(&t) { V::Bool(truthy(&v_properties)) } else { t } }) {
        v_port_34 = adapters::port("immutable.forEach", &[v_properties.clone(), proc_value(p_ObjectValidator_validateObject_lambda_34, vec![v_isRealObject.clone(), (*v_value).clone(), (*v_params).clone(), (*v_schema).clone()], "")], "properties.forEach")?;
    } else if truthy(&{ let t = V::Bool(strict_eq(&v_properties, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_properties) } }) {
        v_opt_36 = V::Undef;
    } else {
        v_port_35 = adapters::port("immutable.forEach", &[v_properties.clone(), proc_value(p_ObjectValidator_validateObject_lambda_35, vec![(*v_params).clone()], "")], "properties?.forEach")?;
        v_opt_36 = v_port_35.clone();
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// objectValidator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:95#objectValidator (made once)
pub fn p_ObjectValidator_objectValidator_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ObjectValidator_objectValidator_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ObjectValidator_objectValidator_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ObjectValidator_objectValidator_value"), obj(vec![("types", arr(vec![crate::lit!("object")])), ("validate", export_value(p_ObjectValidator_objectValidator_value_lambda_36, "validate", "ObjectValidator_objectValidator_value_lambda_36"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ObjectValidator_objectValidator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_ONE_OF_INVALID (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/OneOfValidator/OneOfValidator.ts:6#ERROR_ONE_OF_INVALID (made once)
pub fn p_OneOfValidator_ERROR_ONE_OF_INVALID_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("OneOfValidator_ERROR_ONE_OF_INVALID_value"))?) {
        return Ok(property(&v_app, &crate::lit!("OneOfValidator_ERROR_ONE_OF_INVALID_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("OneOfValidator_ERROR_ONE_OF_INVALID_value"), crate::lit!("one-of-is-invalid")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("OneOfValidator_ERROR_ONE_OF_INVALID_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateOneOf (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/OneOfValidator/OneOfValidator.ts:8#validateOneOf
pub fn p_OneOfValidator_validateOneOf(bound: &[V], args: &[V]) -> R {
    let v_oneOfSchemas = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_errorCount: V = V::Undef;
    let mut v_made_1: V = V::Undef;
    let mut v_output: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_i_4: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_made_7: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_result: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_list_9: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_acc_11: V = V::Undef;
    let mut v_i_10: V = V::Undef;
    let mut v_err: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    v_errorCount = n(0.0_f64);
    v_made_1 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
    v_output = v_made_1.clone();
    v_port_2 = adapters::port("immutable.List.isList", &[(*v_oneOfSchemas).clone()], "List.isList")?;
    if truthy(&V::Bool(truthy(&v_port_2))) {
        v_port_3 = adapters::port("immutable.items", &[(*v_oneOfSchemas).clone()], "")?;
        v_i_4 = n(1.0_f64);
        while truthy(&compare("le", &v_i_4, &count(&v_port_3)?)?) {
            v_schema = at(&v_port_3, &v_i_4)?;
            v_port_6 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
            v_made_7 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
            v_called_5 = method_call(v_params, &crate::lit!("validate"), &[v_schema.clone(), (*v_value).clone(), merge_maps(&arr(vec![(*v_params).clone(), obj(vec![("keywordLocation", concatenate(&[v_port_6.clone(), arr(vec![crate::lit!("oneOf")])])), ("output", v_made_7.clone()), ("context", obj(vec![]))])]))?], false, false, "params.validate")?;
            v_result = v_called_5.clone();
            if truthy(&V::Bool(truthy(&member(&v_result, &crate::lit!("valid"))?))) {
                v_errorCount = n(0.0_f64);
            } else {
                v_errorCount = increment(&to_numeric(&v_errorCount)?)?;
                v_port_8 = adapters::port("immutable.forEach", &[member(&v_result, &crate::lit!("errors"))?, proc_value(p_OneOfValidator_validateOneOf_lambda_37, vec![v_output.clone()], "")], "result.errors.forEach")?;
                v_i_4 = add(&v_i_4, &n(1.0_f64))?;
                continue;
            }
            break;
        }
    }
    if truthy(&V::Bool(truthy(&v_errorCount))) {
        v_list_9 = member(&v_output, &crate::lit!("errors"))?;
        if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_list_9), &crate::lit!("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_list_9, &crate::lit!("forEach"))?), &crate::lit!("function")))) } else { t } }) {
            v_port_12 = adapters::port("js.new.TypeError", &[crate::lit!("output.errors.forEach is not a function")], "output.errors.forEach")?;
            return Err(v_port_12.clone());
        } else {
            v_acc_11 = V::Null;
            v_i_10 = n(1.0_f64);
            while truthy(&compare("le", &v_i_10, &count(&coalesce(&v_list_9, &arr(vec![])))?)?) {
                v_err = at(&v_list_9, &v_i_10)?;
                v_called_13 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[v_err.clone()], false, false, "params.output.addError")?;
                v_i_10 = add(&v_i_10, &n(1.0_f64))?;
            }
        }
    }
    return Ok(obj(vec![("errorCount", v_errorCount.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// oneOfValidator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/OneOfValidator/OneOfValidator.ts:50#oneOfValidator (made once)
pub fn p_OneOfValidator_oneOfValidator_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("OneOfValidator_oneOfValidator_value"))?) {
        return Ok(property(&v_app, &crate::lit!("OneOfValidator_oneOfValidator_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("OneOfValidator_oneOfValidator_value"), obj(vec![("validate", export_value(p_OneOfValidator_oneOfValidator_value_lambda_38, "validate", "OneOfValidator_oneOfValidator_value_lambda_38"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("OneOfValidator_oneOfValidator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_PATTERN (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/PatternValidator/PatternValidator.ts:1#ERROR_PATTERN (made once)
pub fn p_PatternValidator_ERROR_PATTERN_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("PatternValidator_ERROR_PATTERN_value"))?) {
        return Ok(property(&v_app, &crate::lit!("PatternValidator_ERROR_PATTERN_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("PatternValidator_ERROR_PATTERN_value"), crate::lit!("pattern-not-matching")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("PatternValidator_ERROR_PATTERN_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validatePattern (packages/json-schema/src/Validators/PatternValidator/PatternValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/PatternValidator/PatternValidator.ts:3#validatePattern
pub fn p_PatternValidator_validatePattern(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let v_pattern = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    v_t_1 = V::Bool(strict_eq(&type_of(v_value), &crate::lit!("string")));
    if truthy(&{ let t = v_t_1.clone(); if truthy(&t) { V::Bool(truthy(v_pattern)) } else { t } }) {
        v_called_2 = method_call(v_value, &crate::lit!("match"), &[(*v_pattern).clone()], false, false, "value.match")?;
        return Ok(V::Bool(!strict_eq(&V::Null, &v_called_2)));
    } else {
        return Ok(V::Bool(true));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_NOT_SET (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/RequiredValidator/RequiredValidator.ts:6#ERROR_NOT_SET (made once)
pub fn p_RequiredValidator_ERROR_NOT_SET_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("RequiredValidator_ERROR_NOT_SET_value"))?) {
        return Ok(property(&v_app, &crate::lit!("RequiredValidator_ERROR_NOT_SET_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("RequiredValidator_ERROR_NOT_SET_value"), crate::lit!("required-not-set")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("RequiredValidator_ERROR_NOT_SET_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// checkValueExists (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/RequiredValidator/RequiredValidator.ts:8#checkValueExists
pub fn p_RequiredValidator_checkValueExists(bound: &[V], args: &[V]) -> R {
    let v_type = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let mut v_valType: V = V::Undef;
    let mut v_r_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_valType = type_of(v_value);
    if truthy(&V::Bool(strict_eq(&v_valType, &crate::lit!("undefined")))) {
        return Ok(V::Bool(false));
    } else {
        v_r_1 = traced("schemaTypeIs_schemaTypeIs", &[(*v_type).clone(), crate::lit!("string")], p_schemaTypeIs_schemaTypeIs)?;
        if truthy(&{ let t = V::Bool(truthy(&v_r_1)); if truthy(&t) { V::Bool(strict_eq(&v_valType, &crate::lit!("string"))) } else { t } }) {
            return Ok(V::Bool(!strict_eq(v_value, &crate::lit!(""))));
        } else {
            v_t_3 = V::Bool(strict_eq(&v_valType, &crate::lit!("string")));
            if truthy(&v_t_3) {
                v_r_2 = traced("schemaTypeIs_schemaTypeIsNumeric", &[(*v_type).clone()], p_schemaTypeIs_schemaTypeIsNumeric)?;
                v_t_3 = v_r_2.clone();
            }
            if truthy(&V::Bool(truthy(&v_t_3))) {
                return Ok(V::Bool(!strict_eq(v_value, &crate::lit!(""))));
            } else {
                return Ok(V::Bool(true));
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// requiredValidator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/RequiredValidator/RequiredValidator.ts:29#requiredValidator (made once)
pub fn p_RequiredValidator_requiredValidator_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("RequiredValidator_requiredValidator_value"))?) {
        return Ok(property(&v_app, &crate::lit!("RequiredValidator_requiredValidator_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("RequiredValidator_requiredValidator_value"), obj(vec![("handle", export_value(p_RequiredValidator_requiredValidator_value_lambda_39, "handle", "RequiredValidator_requiredValidator_value_lambda_39"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("RequiredValidator_requiredValidator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// requiredValidatorLegacy (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/RequiredValidatorLegacy/RequiredValidatorLegacy.ts:8#requiredValidatorLegacy (made once)
pub fn p_RequiredValidatorLegacy_requiredValidatorLegacy_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("RequiredValidatorLegacy_requiredValidatorLegacy_value"))?) {
        return Ok(property(&v_app, &crate::lit!("RequiredValidatorLegacy_requiredValidatorLegacy_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("RequiredValidatorLegacy_requiredValidatorLegacy_value"), obj(vec![("id", crate::lit!("required")), ("validate", export_value(p_RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40, "validate", "RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("RequiredValidatorLegacy_requiredValidatorLegacy_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_WRONG_TYPE (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/TypeValidator/TypeValidator.ts:4#ERROR_WRONG_TYPE (made once)
pub fn p_TypeValidator_ERROR_WRONG_TYPE_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("TypeValidator_ERROR_WRONG_TYPE_value"))?) {
        return Ok(property(&v_app, &crate::lit!("TypeValidator_ERROR_WRONG_TYPE_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("TypeValidator_ERROR_WRONG_TYPE_value"), crate::lit!("wrong-type")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("TypeValidator_ERROR_WRONG_TYPE_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateType (packages/json-schema/src/Validators/TypeValidator/TypeValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/TypeValidator/TypeValidator.ts:6#validateType
pub fn p_TypeValidator_validateType(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let v_type = args.get(1).unwrap_or(&V::Undef);
    let mut v_isValidType: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_t_16: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_t_15: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    if truthy(&{ let t = is_undefined(v_value); if truthy(&t) { t } else { is_undefined(v_type) } }) {
        return Ok(V::Bool(true));
    } else {
        v_isValidType = proc_value(p_TypeValidator_validateType_lambda_41, vec![], "isValidType");
        if truthy(&V::Bool(strict_eq(v_type, &crate::lit!("string")))) {
            v_called_1 = call_text(&v_isValidType, &[(*v_value).clone(), crate::lit!("string")], "isValidType")?;
            return Ok(v_called_1.clone());
        } else if truthy(&V::Bool(strict_eq(v_type, &crate::lit!("number")))) {
            v_called_2 = call_text(&v_isValidType, &[(*v_value).clone(), crate::lit!("number")], "isValidType")?;
            return Ok(v_called_2.clone());
        } else if truthy(&V::Bool(strict_eq(v_type, &crate::lit!("integer")))) {
            v_port_3 = adapters::port("js.Number", &[(*v_value).clone()], "Number")?;
            v_port_4 = adapters::port("js.isNaN", &[v_port_3.clone()], "isNaN")?;
            v_t_6 = not(&V::Bool(truthy(&v_port_4)));
            if truthy(&v_t_6) {
                v_port_5 = adapters::port("js.Number.isInteger", &[(*v_value).clone()], "Number.isInteger")?;
                v_t_6 = v_port_5.clone();
            }
            return Ok(v_t_6.clone());
        } else if truthy(&V::Bool(strict_eq(v_type, &crate::lit!("boolean")))) {
            v_called_7 = call_text(&v_isValidType, &[(*v_value).clone(), crate::lit!("boolean")], "isValidType")?;
            return Ok(v_called_7.clone());
        } else if truthy(&V::Bool(strict_eq(v_type, &crate::lit!("array")))) {
            v_t_9 = V::Bool(strict_eq(&kind_of(v_value), &crate::lit!("list")));
            if truthy(&not(&v_t_9)) {
                v_port_8 = adapters::port("immutable.List.isList", &[(*v_value).clone()], "List.isList")?;
                v_t_9 = v_port_8.clone();
            }
            return Ok(v_t_9.clone());
        } else if truthy(&V::Bool(strict_eq(v_type, &crate::lit!("object")))) {
            v_t_17 = V::Bool(!strict_eq(&V::Null, v_value));
            if truthy(&v_t_17) {
                v_t_11 = V::Bool(strict_eq(&kind_of(v_value), &crate::lit!("list")));
                if truthy(&not(&v_t_11)) {
                    v_port_10 = adapters::port("immutable.List.isList", &[(*v_value).clone()], "List.isList")?;
                    v_t_11 = v_port_10.clone();
                }
                v_t_16 = not(&V::Bool(truthy(&v_t_11)));
                if truthy(&v_t_16) {
                    v_t_13 = V::Bool(strict_eq(&type_of(v_value), &crate::lit!("object")));
                    if truthy(&not(&v_t_13)) {
                        v_port_12 = adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "Map.isMap")?;
                        v_t_13 = v_port_12.clone();
                    }
                    v_t_15 = v_t_13.clone();
                    if truthy(&not(&V::Bool(truthy(&v_t_15)))) {
                        v_port_14 = adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?;
                        v_t_15 = v_port_14.clone();
                    }
                    v_t_16 = v_t_15.clone();
                }
                v_t_17 = v_t_16.clone();
            }
            return Ok(v_t_17.clone());
        } else if truthy(&V::Bool(strict_eq(v_type, &crate::lit!("null")))) {
            return Ok(V::Bool(strict_eq(&V::Null, v_value)));
        } else {
            return Ok(V::Bool(false));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateTypes (packages/json-schema/src/Validators/TypeValidator/TypeValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/TypeValidator/TypeValidator.ts:45#validateTypes
pub fn p_TypeValidator_validateTypes(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let mut v_type = arg(args, 1);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&is_undefined(v_value)) {
        return Ok(V::Bool(true));
    } else {
        if truthy(&V::Bool(strict_eq(&type_of(&v_type), &crate::lit!("string")))) {
            v_port_1 = adapters::port("immutable.List", &[arr(vec![v_type.clone()])], "List")?;
            v_type = v_port_1.clone();
        }
        v_port_2 = adapters::port("immutable.reduce", &[v_type.clone(), proc_value(p_TypeValidator_validateTypes_lambda_42, vec![(*v_value).clone()], ""), V::Bool(false)], "")?;
        return Ok(v_port_2.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_CONST_MISMATCH (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ValueValidator/valueValidatorConst.ts:4#ERROR_CONST_MISMATCH (made once)
pub fn p_valueValidatorConst_ERROR_CONST_MISMATCH_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("valueValidatorConst_ERROR_CONST_MISMATCH_value"))?) {
        return Ok(property(&v_app, &crate::lit!("valueValidatorConst_ERROR_CONST_MISMATCH_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("valueValidatorConst_ERROR_CONST_MISMATCH_value"), crate::lit!("const-mismatch")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("valueValidatorConst_ERROR_CONST_MISMATCH_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateConst (packages/json-schema/src/Validators/ValueValidator/valueValidatorConst.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ValueValidator/valueValidatorConst.ts:6#validateConst
pub fn p_valueValidatorConst_validateConst(bound: &[V], args: &[V]) -> R {
    let mut v__const = arg(args, 0);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let mut v_tValue: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_r_15: V = V::Undef;
    if truthy(&{ let t = is_undefined(&v__const); if truthy(&t) { t } else { is_undefined(v_value) } }) {
        return Ok(V::Bool(true));
    } else {
        v_tValue = (*v_value).clone();
        if truthy(&V::Bool(strict_eq(&kind_of(v_value), &crate::lit!("list")))) {
            v_port_1 = adapters::port("immutable.fromJS", &[(*v_value).clone()], "fromJS")?;
            v_port_2 = adapters::port("immutable.List", &[v_port_1.clone()], "List")?;
            v_tValue = v_port_2.clone();
        } else {
            v_t_4 = { let t = V::Bool(strict_eq(&type_of(v_value), &crate::lit!("object"))); if truthy(&t) { V::Bool(!strict_eq(v_value, &V::Null)) } else { t } };
            if truthy(&v_t_4) {
                v_port_3 = adapters::port("immutable.isImmutable", &[(*v_value).clone()], "isImmutable")?;
                v_t_4 = not(&V::Bool(truthy(&v_port_3)));
            }
            v_t_6 = v_t_4.clone();
            if truthy(&V::Bool(truthy(&v_t_6))) {
                v_port_5 = adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?;
                v_t_6 = not(&V::Bool(truthy(&v_port_5)));
            }
            if truthy(&V::Bool(truthy(&v_t_6))) {
                v_port_7 = adapters::port("immutable.fromJS", &[(*v_value).clone()], "fromJS")?;
                v_port_8 = adapters::port("immutable.Map", &[v_port_7.clone()], "Map")?;
                v_tValue = v_port_8.clone();
            }
        }
        v_t_9 = V::Bool(strict_eq(&type_of(&v__const), &crate::lit!("object")));
        v_t_11 = (if truthy(&v_t_9) { v__const.clone() } else { v_t_9.clone() });
        if truthy(&V::Bool(truthy(&v_t_11))) {
            v_port_10 = adapters::port("immutable.isImmutable", &[v__const.clone()], "isImmutable")?;
            v_t_11 = not(&V::Bool(truthy(&v_port_10)));
        }
        v_t_13 = v_t_11.clone();
        if truthy(&V::Bool(truthy(&v_t_13))) {
            v_port_12 = adapters::port("immutable.Record.isRecord", &[v__const.clone()], "Record.isRecord")?;
            v_t_13 = not(&V::Bool(truthy(&v_port_12)));
        }
        if truthy(&V::Bool(truthy(&v_t_13))) {
            v_port_14 = adapters::port("immutable.fromJS", &[v__const.clone()], "fromJS")?;
            v__const = v_port_14.clone();
        }
        v_r_15 = traced("isEqual_isEqual", &[v_tValue.clone(), v__const.clone()], p_isEqual_isEqual)?;
        return Ok(v_r_15.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_ENUM_MISMATCH (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ValueValidator/valueValidatorEnum.ts:3#ERROR_ENUM_MISMATCH (made once)
pub fn p_valueValidatorEnum_ERROR_ENUM_MISMATCH_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("valueValidatorEnum_ERROR_ENUM_MISMATCH_value"))?) {
        return Ok(property(&v_app, &crate::lit!("valueValidatorEnum_ERROR_ENUM_MISMATCH_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("valueValidatorEnum_ERROR_ENUM_MISMATCH_value"), crate::lit!("enum-mismatch")).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("valueValidatorEnum_ERROR_ENUM_MISMATCH_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateEnum (packages/json-schema/src/Validators/ValueValidator/valueValidatorEnum.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ValueValidator/valueValidatorEnum.ts:5#validateEnum
pub fn p_valueValidatorEnum_validateEnum(bound: &[V], args: &[V]) -> R {
    let mut v__enum = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_enm: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    if truthy(&{ let t = is_undefined(&v__enum); if truthy(&t) { t } else { is_undefined(&v_value) } }) {
        return Ok(V::Bool(true));
    } else {
        if truthy(&V::Bool(strict_eq(&kind_of(&v__enum), &crate::lit!("list")))) {
            v_port_1 = adapters::port("immutable.fromJS", &[v__enum.clone()], "fromJS")?;
            v_port_2 = adapters::port("immutable.List", &[v_port_1.clone()], "List")?;
            v__enum = v_port_2.clone();
        }
        if truthy(&{ let t = V::Bool(!strict_eq(&v_value, &V::Null)); if truthy(&t) { V::Bool(strict_eq(&type_of(&v_value), &crate::lit!("object"))) } else { t } }) {
            if truthy(&V::Bool(strict_eq(&kind_of(&v_value), &crate::lit!("list")))) {
                v_port_3 = adapters::port("immutable.fromJS", &[v_value.clone()], "fromJS")?;
                v_port_4 = adapters::port("immutable.List", &[v_port_3.clone()], "List")?;
                v_value = v_port_4.clone();
            } else {
                v_port_5 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
                v_t_7 = not(&V::Bool(truthy(&v_port_5)));
                if truthy(&v_t_7) {
                    v_port_6 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
                    v_t_7 = not(&V::Bool(truthy(&v_port_6)));
                }
                if truthy(&V::Bool(truthy(&v_t_7))) {
                    v_port_8 = adapters::port("immutable.fromJS", &[v_value.clone()], "fromJS")?;
                    v_port_9 = adapters::port("immutable.Map", &[v_port_8.clone()], "Map")?;
                    v_value = v_port_9.clone();
                }
            }
            v_port_10 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
            v_t_12 = v_port_10.clone();
            if truthy(&not(&V::Bool(truthy(&v_t_12)))) {
                v_port_11 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
                v_t_12 = v_port_11.clone();
            }
            if truthy(&V::Bool(truthy(&v_t_12))) {
                v_port_13 = adapters::port("js.iterator", &[v__enum.clone()], "_enum")?;
                while truthy(&V::Bool(true)) {
                    v_port_14 = adapters::port("js.next", &[v_port_13.clone()], "")?;
                    if truthy(&member(&v_port_14, &crate::lit!("done"))?) {
                    } else {
                        v_enm = member(&v_port_14, &crate::lit!("value"))?;
                        v_port_15 = adapters::port("immutable.equals", &[v_value.clone(), v_enm.clone()], "value.equals")?;
                        if truthy(&V::Bool(truthy(&v_port_15))) {
                        } else {
                            continue;
                        }
                        return Ok(V::Bool(true));
                    }
                    break;
                }
                return Ok(V::Bool(false));
            }
        }
        v_port_16 = adapters::port("immutable.List.isList", &[v__enum.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_16))) {
            v_port_17 = adapters::port("immutable.contains", &[v__enum.clone(), v_value.clone()], "_enum.contains")?;
            if truthy(&not(&V::Bool(truthy(&v_port_17)))) {
                return Ok(V::Bool(false));
            }
        }
        return Ok(V::Bool(true));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// newMockStateNested (packages/json-schema/tests/mocks/ValidatorState.mock.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/tests/mocks/ValidatorState.mock.ts:8#newMockStateNested
pub fn p_ValidatorState_mock_newMockStateNested(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    v_value_1 = p_ValidatorState_mock_validate_value(&[], &[])?;
    return Ok(obj(vec![("validate", v_value_1.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// newMockState (packages/json-schema/tests/mocks/ValidatorState.mock.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/tests/mocks/ValidatorState.mock.ts:12#newMockState
pub fn p_ValidatorState_mock_newMockState(bound: &[V], args: &[V]) -> R {
    let mut v_made_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    v_made_1 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
    v_value_2 = p_ValidatorState_mock_validate_value(&[], &[])?;
    return Ok(obj(vec![("output", v_made_1.clone()), ("validate", v_value_2.clone()), ("context", obj(vec![]))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// InheritKeywords_InheritKeywords_lambda_1 (packages/json-schema/src/InheritKeywords/InheritKeywords.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/InheritKeywords/InheritKeywords.ts:9#InheritKeywords_InheritKeywords_lambda_1
pub fn p_InheritKeywords_InheritKeywords_lambda_1(bound: &[V], args: &[V]) -> R {
    let mut v_props = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_should = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_keywords = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_scope_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_check_4: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_parentSchema: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_acc_8: V = V::Undef;
    let mut v_i_7: V = V::Undef;
    let mut v_keyword: V = V::Undef;
    let mut v_ret_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_foundKeyword: V = V::Undef;
    let mut v_was_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    v_scope_1 = obj(vec![]);
    v_t_3 = v_should.clone();
    if truthy(&V::Bool(truthy(&v_t_3))) {
        v_called_2 = call_text(&v_should, &[v_props.clone()], "should")?;
        v_t_3 = not(&V::Bool(truthy(&v_called_2)));
    }
    if truthy(&V::Bool(truthy(&v_t_3))) {
        return Ok(V::Null);
    } else {
        v_check_4 = destructure(&v_props, &crate::lit!("parentSchema"), &crate::lit!("props"))?;
        v_part_5 = member(&v_props, &crate::lit!("parentSchema"))?;
        v_parentSchema = v_part_5.clone();
        v_part_6 = member(&v_props, &crate::lit!("schema"))?;
        v_schema = v_part_6.clone();
        let _ = put(&v_scope_1, &crate::lit!("newSchema"), v_schema.clone()).map(|_| V::Null)?;
        if truthy(&V::Bool(truthy(&v_parentSchema))) {
            if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_keywords), &crate::lit!("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_keywords, &crate::lit!("forEach"))?), &crate::lit!("function")))) } else { t } }) {
                v_port_9 = adapters::port("js.new.TypeError", &[crate::lit!("keywords.forEach is not a function")], "keywords.forEach")?;
                return Err(v_port_9.clone());
            } else {
                v_acc_8 = V::Null;
                v_i_7 = n(1.0_f64);
                while truthy(&compare("le", &v_i_7, &count(&coalesce(&v_keywords, &arr(vec![])))?)?) {
                    v_keyword = at(&v_keywords, &v_i_7)?;
                    v_ret_10 = V::Null;
                    if truthy(&V::Bool(true)) {
                        if truthy(&V::Bool(strict_eq(&kind_of(&v_keyword), &crate::lit!("list")))) {
                            v_port_11 = adapters::port("immutable.getIn", &[v_parentSchema.clone(), v_keyword.clone()], "parentSchema.getIn")?;
                            v_t_13 = v_port_11.clone();
                        } else {
                            v_port_12 = adapters::port("immutable.get", &[v_parentSchema.clone(), v_keyword.clone()], "parentSchema.get")?;
                            v_t_13 = v_port_12.clone();
                        }
                        v_foundKeyword = v_t_13.clone();
                        if truthy(&not(&is_undefined(&v_foundKeyword))) {
                            v_was_14 = member(&v_scope_1, &crate::lit!("newSchema"))?;
                            if truthy(&not(&V::Bool(truthy(&v_was_14)))) {
                                v_port_15 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
                                v_was_14 = v_port_15.clone();
                                let _ = put(&v_scope_1, &crate::lit!("newSchema"), v_was_14.clone()).map(|_| V::Null)?;
                            }
                            if truthy(&V::Bool(strict_eq(&kind_of(&v_keyword), &crate::lit!("list")))) {
                                v_port_16 = adapters::port("immutable.setIn", &[member(&v_scope_1, &crate::lit!("newSchema"))?, v_keyword.clone(), v_foundKeyword.clone()], "newSchema.setIn")?;
                                v_t_18 = v_port_16.clone();
                            } else {
                                v_port_17 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("newSchema"))?, v_keyword.clone(), v_foundKeyword.clone()], "newSchema.set")?;
                                v_t_18 = v_port_17.clone();
                            }
                            let _ = put(&v_scope_1, &crate::lit!("newSchema"), v_t_18.clone()).map(|_| V::Null)?;
                        }
                    }
                    v_i_7 = add(&v_i_7, &n(1.0_f64))?;
                }
            }
        }
        return Ok(obj(vec![("schema", member(&v_scope_1, &crate::lit!("newSchema"))?)]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// RequiredPlugin_requiredPlugin_value_lambda_2 (packages/json-schema/src/RequiredPlugin/RequiredPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/RequiredPlugin/RequiredPlugin.ts:12#RequiredPlugin_requiredPlugin_value_lambda_2
pub fn p_RequiredPlugin_requiredPlugin_value_lambda_2(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_parentSchema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_opt_5: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_requiredList: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_ownKey: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("parentSchema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("parentSchema"))?;
    v_parentSchema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_3.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_parentSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_parentSchema) } }) {
        v_opt_5 = V::Undef;
    } else {
        v_port_4 = adapters::port("immutable.get", &[v_parentSchema.clone(), crate::lit!("required")], "parentSchema?.get")?;
        v_opt_5 = v_port_4.clone();
    }
    v_requiredList = v_opt_5.clone();
    v_t_7 = not(&V::Bool(truthy(&v_requiredList)));
    if truthy(&not(&v_t_7)) {
        v_port_6 = adapters::port("immutable.List.isList", &[v_requiredList.clone()], "List.isList")?;
        v_t_7 = not(&V::Bool(truthy(&v_port_6)));
    }
    if truthy(&{ let t = V::Bool(truthy(&v_t_7)); if truthy(&t) { t } else { not(&V::Bool(truthy(&v_storeKeys))) } }) {
        return Ok(obj(vec![("required", V::Bool(false))]));
    } else {
        v_port_8 = adapters::port("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?;
        v_ownKey = v_port_8.clone();
        v_t_10 = V::Bool(strict_eq(&type_of(&v_ownKey), &crate::lit!("string")));
        if truthy(&v_t_10) {
            v_port_9 = adapters::port("immutable.contains", &[v_requiredList.clone(), v_ownKey.clone()], "requiredList.contains")?;
            v_t_10 = v_port_9.clone();
        }
        return Ok(obj(vec![("required", v_t_10.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortPlugin_SortPlugin_value_lambda_3 (packages/json-schema/src/SortPlugin/SortPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/SortPlugin/SortPlugin.ts:6#SortPlugin_SortPlugin_value_lambda_3
pub fn p_SortPlugin_SortPlugin_value_lambda_3(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_opt_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_sortOrder: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_opt_7: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_keys: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_nonSortedProps: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_2.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_4 = V::Undef;
    } else {
        v_port_3 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("sortOrder")], "schema?.get")?;
        v_opt_4 = v_port_3.clone();
    }
    v_sortOrder = v_opt_4.clone();
    if truthy(&not(&V::Bool(truthy(&v_sortOrder)))) {
        return Ok(obj(vec![]));
    } else {
        v_port_5 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("properties")], "schema.get")?;
        if truthy(&{ let t = V::Bool(strict_eq(&v_port_5, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_5) } }) {
            v_opt_7 = V::Undef;
        } else {
            v_port_6 = adapters::port("immutable.keySeq", &[v_port_5.clone()], "")?;
            v_opt_7 = v_port_6.clone();
        }
        v_keys = v_opt_7.clone();
        if truthy(&not(&V::Bool(truthy(&v_keys)))) {
            return Ok(obj(vec![]));
        } else {
            v_port_8 = adapters::port("immutable.filter", &[v_keys.clone(), proc_value(p_SortPlugin_SortPlugin_value_lambda_3_lambda_51, vec![v_sortOrder.clone()], "")], "keys.filter")?;
            v_nonSortedProps = v_port_8.clone();
            v_port_9 = adapters::port("immutable.filter", &[v_sortOrder.clone(), proc_value(p_SortPlugin_SortPlugin_value_lambda_3_lambda_52, vec![v_keys.clone()], "")], "sortOrder.filter")?;
            v_port_10 = adapters::port("immutable.concat", &[v_port_9.clone(), v_nonSortedProps.clone()], "")?;
            v_port_11 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
            v_port_12 = adapters::port("immutable.reduce", &[v_port_10.clone(), proc_value(p_SortPlugin_SortPlugin_value_lambda_3_lambda_53, vec![v_schema.clone()], ""), v_port_11.clone()], "")?;
            v_port_13 = adapters::port("immutable.set", &[v_schema.clone(), crate::lit!("properties"), v_port_12.clone()], "schema.set")?;
            return Ok(obj(vec![("schema", v_port_13.clone())]));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_4 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:26#StandardValidators_standardValidators_value_lambda_4
pub fn p_StandardValidators_standardValidators_value_lambda_4(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_opt_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_refSchema: V = V::Undef;
    let mut v_applied: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_result: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[(*v_schema).clone(), crate::lit!("$ref")], "schema.has")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1)))) {
        return Ok(V::Undef);
    } else {
        if truthy(&{ let t = V::Bool(strict_eq(&member(v_params, &crate::lit!("resource"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(v_params, &crate::lit!("resource"))?) } }) {
            v_opt_4 = V::Undef;
        } else {
            v_port_3 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("$ref")], "schema.get")?;
            v_called_2 = method_call(&member(v_params, &crate::lit!("resource"))?, &crate::lit!("findRef"), &[v_port_3.clone()], true, false, "params.resource?.findRef")?;
            v_opt_4 = v_called_2.clone();
        }
        v_refSchema = v_opt_4.clone();
        v_applied = arr(vec![]);
        if truthy(&V::Bool(truthy(&v_refSchema))) {
            v_called_6 = method_call(&v_refSchema, &crate::lit!("value"), &[], false, false, "refSchema.value")?;
            v_port_7 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
            v_called_5 = method_call(v_params, &crate::lit!("validate"), &[v_called_6.clone(), (*v_value).clone(), merge_maps(&arr(vec![(*v_params).clone(), obj(vec![("keywordLocation", concatenate(&[v_port_7.clone(), arr(vec![crate::lit!("$ref")])])), ("parentSchema", V::Undef)])]))?], false, false, "params.validate")?;
            v_result = v_called_5.clone();
            v_called_9 = method_call(&v_refSchema, &crate::lit!("value"), &[], false, false, "refSchema.value")?;
            v_called_8 = method_call(&v_applied, &crate::lit!("push"), &[v_called_9.clone()], false, false, "applied.push")?;
            v_t_11 = member(&v_result, &crate::lit!("applied"))?;
            v_port_12 = adapters::port("js.items", &[(if truthy(&V::Bool(truthy(&v_t_11))) { v_t_11.clone() } else { arr(vec![]) })], "")?;
            v_called_10 = method_call(&v_applied, &crate::lit!("push"), &spread(&v_port_12), false, false, "applied.push")?;
        }
        return Ok(obj(vec![("applied", v_applied.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_5 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:51#StandardValidators_standardValidators_value_lambda_5
pub fn p_StandardValidators_standardValidators_value_lambda_5(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_r_12: V = V::Undef;
    let mut v_r_13: V = V::Undef;
    let mut v_r_14: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("type")], "schema.get")?;
    v_type = v_port_1.clone();
    if truthy(&not(&V::Bool(truthy(&v_type)))) {
        return Ok(V::Undef);
    } else {
        v_t_2 = is_undefined(v_value);
        v_t_3 = (if truthy(&v_t_2) { v_type.clone() } else { v_t_2.clone() });
        if truthy(&{ let t = V::Bool(truthy(&v_t_3)); if truthy(&t) { V::Bool(strict_eq(&member(&member(v_params, &crate::lit!("instanceLocation"))?, &crate::lit!("length"))?, &n(0.0_f64))) } else { t } }) {
            v_port_5 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
            v_r_6 = traced("toPointer_toPointer", &[concatenate(&[v_port_5.clone(), arr(vec![crate::lit!("type")])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_6), &crate::lit!("error")))) {
                return Ok(v_r_6.clone());
            } else {
                v_r_7 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_7), &crate::lit!("error")))) {
                    return Ok(v_r_7.clone());
                } else {
                    v_called_4 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("wrong-type")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj(vec![("actual", crate::lit!("undefined"))]))])], false, false, "params.output.addError")?;
                    return Ok(V::Undef);
                }
            }
        } else {
            v_t_9 = not(&is_undefined(&v_type));
            if truthy(&v_t_9) {
                v_r_8 = traced("TypeValidator_validateTypes", &[(*v_value).clone(), v_type.clone()], p_TypeValidator_validateTypes)?;
                v_t_9 = not(&V::Bool(truthy(&v_r_8)));
            }
            if truthy(&V::Bool(truthy(&v_t_9))) {
                v_port_11 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
                v_r_12 = traced("toPointer_toPointer", &[concatenate(&[v_port_11.clone(), arr(vec![crate::lit!("type")])])], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_12), &crate::lit!("error")))) {
                    return Ok(v_r_12.clone());
                } else {
                    v_r_13 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_13), &crate::lit!("error")))) {
                        return Ok(v_r_13.clone());
                    } else {
                        v_r_14 = traced("getValueType_getValueType", &[(*v_value).clone()], p_getValueType_getValueType)?;
                        v_called_10 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("wrong-type")), ("keywordLocation", v_r_12.clone()), ("instanceLocation", v_r_13.clone()), ("context", obj(vec![("actual", v_r_14.clone())]))])], false, false, "params.output.addError")?;
                    }
                }
            }
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_6 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:81#StandardValidators_standardValidators_value_lambda_6
pub fn p_StandardValidators_standardValidators_value_lambda_6(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_not_: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_made_4: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_tmpNot: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("not")], "schema.get")?;
    v_not_ = v_port_1.clone();
    if truthy(&{ let t = not(&V::Bool(truthy(&v_not_))); if truthy(&t) { t } else { is_undefined(v_value) } }) {
        return Ok(V::Undef);
    } else {
        v_port_3 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
        v_made_4 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
        v_called_2 = method_call(v_params, &crate::lit!("validate"), &[v_not_.clone(), (*v_value).clone(), merge_maps(&arr(vec![(*v_params).clone(), obj(vec![("keywordLocation", concatenate(&[v_port_3.clone(), arr(vec![crate::lit!("not")])])), ("parentSchema", V::Undef), ("output", v_made_4.clone()), ("context", obj(vec![]))])]))?], false, false, "params.validate")?;
        v_tmpNot = v_called_2.clone();
        if truthy(&V::Bool(truthy(&member(&v_tmpNot, &crate::lit!("valid"))?))) {
            v_port_6 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
            v_r_7 = traced("toPointer_toPointer", &[concatenate(&[v_port_6.clone(), arr(vec![crate::lit!("not")])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_7), &crate::lit!("error")))) {
                return Ok(v_r_7.clone());
            } else {
                v_r_8 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_8), &crate::lit!("error")))) {
                    return Ok(v_r_8.clone());
                } else {
                    v_called_5 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("not-is-valid")), ("keywordLocation", v_r_7.clone()), ("instanceLocation", v_r_8.clone())])], false, false, "params.output.addError")?;
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_7 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:113#StandardValidators_standardValidators_value_lambda_7
pub fn p_StandardValidators_standardValidators_value_lambda_7(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[(*v_schema).clone(), crate::lit!("pattern")], "schema.has")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1)))) {
        return Ok(V::Undef);
    } else {
        v_port_2 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("pattern")], "schema.get")?;
        v_r_3 = traced("PatternValidator_validatePattern", &[(*v_value).clone(), v_port_2.clone()], p_PatternValidator_validatePattern)?;
        if truthy(&not(&V::Bool(truthy(&v_r_3)))) {
            v_port_5 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
            v_r_6 = traced("toPointer_toPointer", &[concatenate(&[v_port_5.clone(), arr(vec![crate::lit!("pattern")])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_6), &crate::lit!("error")))) {
                return Ok(v_r_6.clone());
            } else {
                v_r_7 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_7), &crate::lit!("error")))) {
                    return Ok(v_r_7.clone());
                } else {
                    v_port_8 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("pattern")], "schema.get")?;
                    v_port_9 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("patternError")], "schema.get")?;
                    v_called_4 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("pattern-not-matching")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj(vec![("pattern", v_port_8.clone()), ("patternError", v_port_9.clone())]))])], false, false, "params.output.addError")?;
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_8 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:129#StandardValidators_standardValidators_value_lambda_8
pub fn p_StandardValidators_standardValidators_value_lambda_8(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[(*v_schema).clone(), crate::lit!("const")], "schema.has")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1)))) {
        return Ok(V::Undef);
    } else {
        v_port_2 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("const")], "schema.get")?;
        v_r_3 = traced("valueValidatorConst_validateConst", &[v_port_2.clone(), (*v_value).clone()], p_valueValidatorConst_validateConst)?;
        if truthy(&not(&V::Bool(truthy(&v_r_3)))) {
            v_port_5 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
            v_r_6 = traced("toPointer_toPointer", &[concatenate(&[v_port_5.clone(), arr(vec![crate::lit!("const")])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_6), &crate::lit!("error")))) {
                return Ok(v_r_6.clone());
            } else {
                v_r_7 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_7), &crate::lit!("error")))) {
                    return Ok(v_r_7.clone());
                } else {
                    v_port_8 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("const")], "schema.get")?;
                    v_called_4 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("const-mismatch")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj(vec![("const", v_port_8.clone())]))])], false, false, "params.output.addError")?;
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_9 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:142#StandardValidators_standardValidators_value_lambda_9
pub fn p_StandardValidators_standardValidators_value_lambda_9(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[(*v_schema).clone(), crate::lit!("enum")], "schema.has")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1)))) {
        return Ok(V::Undef);
    } else {
        v_port_2 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("enum")], "schema.get")?;
        v_r_3 = traced("valueValidatorEnum_validateEnum", &[v_port_2.clone(), (*v_value).clone()], p_valueValidatorEnum_validateEnum)?;
        if truthy(&not(&V::Bool(truthy(&v_r_3)))) {
            v_port_5 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
            v_r_6 = traced("toPointer_toPointer", &[concatenate(&[v_port_5.clone(), arr(vec![crate::lit!("enum")])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_6), &crate::lit!("error")))) {
                return Ok(v_r_6.clone());
            } else {
                v_r_7 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_7), &crate::lit!("error")))) {
                    return Ok(v_r_7.clone());
                } else {
                    v_port_8 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("enum")], "schema.get")?;
                    v_called_4 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("enum-mismatch")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj(vec![("enum", v_port_8.clone())]))])], false, false, "params.output.addError")?;
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_10 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:156#StandardValidators_standardValidators_value_lambda_10
pub fn p_StandardValidators_standardValidators_value_lambda_10(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[(*v_schema).clone(), crate::lit!("multipleOf")], "schema.has")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1)))) {
        return Ok(V::Undef);
    } else {
        v_port_2 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("multipleOf")], "schema.get")?;
        v_r_3 = traced("MultipleOfValidator_validateMultipleOf", &[v_port_2.clone(), (*v_value).clone()], p_MultipleOfValidator_validateMultipleOf)?;
        if truthy(&not(&V::Bool(truthy(&v_r_3)))) {
            v_port_5 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
            v_r_6 = traced("toPointer_toPointer", &[concatenate(&[v_port_5.clone(), arr(vec![crate::lit!("multipleOf")])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_6), &crate::lit!("error")))) {
                return Ok(v_r_6.clone());
            } else {
                v_r_7 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_7), &crate::lit!("error")))) {
                    return Ok(v_r_7.clone());
                } else {
                    v_port_8 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("multipleOf")], "schema.get")?;
                    v_called_4 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("multiple-of")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj(vec![("multipleOf", v_port_8.clone())]))])], false, false, "params.output.addError")?;
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_11 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:170#StandardValidators_standardValidators_value_lambda_11
pub fn p_StandardValidators_standardValidators_value_lambda_11(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.some", &[arr(vec![crate::lit!("minLength"), crate::lit!("maxLength")]), proc_value(p_StandardValidators_standardValidators_value_lambda_11_lambda_54, vec![(*v_schema).clone()], "")], "")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1)))) {
        return Ok(V::Undef);
    } else {
        v_r_2 = traced("MinMaxValidatorString_validateMinMaxString", &[(*v_schema).clone(), (*v_value).clone(), member(v_params, &crate::lit!("output"))?], p_MinMaxValidatorString_validateMinMaxString)?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_12 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:180#StandardValidators_standardValidators_value_lambda_12
pub fn p_StandardValidators_standardValidators_value_lambda_12(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.some", &[arr(vec![crate::lit!("minimum"), crate::lit!("exclusiveMinimum"), crate::lit!("maximum"), crate::lit!("exclusiveMaximum")]), proc_value(p_StandardValidators_standardValidators_value_lambda_12_lambda_55, vec![(*v_schema).clone()], "")], "")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1)))) {
        return Ok(V::Undef);
    } else {
        v_r_2 = traced("MinMaxValidatorNumber_validateMinMaxNumber", &[(*v_schema).clone(), (*v_value).clone(), member(v_params, &crate::lit!("output"))?], p_MinMaxValidatorNumber_validateMinMaxNumber)?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_13 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:190#StandardValidators_standardValidators_value_lambda_13
pub fn p_StandardValidators_standardValidators_value_lambda_13(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.some", &[arr(vec![crate::lit!("minItems"), crate::lit!("maxItems")]), proc_value(p_StandardValidators_standardValidators_value_lambda_13_lambda_56, vec![(*v_schema).clone()], "")], "")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1)))) {
        return Ok(V::Undef);
    } else {
        v_r_2 = traced("MinMaxValidatorArray_validateMinMaxArray", &[(*v_schema).clone(), (*v_value).clone(), member(v_params, &crate::lit!("output"))?], p_MinMaxValidatorArray_validateMinMaxArray)?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_14 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:200#StandardValidators_standardValidators_value_lambda_14
pub fn p_StandardValidators_standardValidators_value_lambda_14(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.some", &[arr(vec![crate::lit!("minProperties"), crate::lit!("maxProperties")]), proc_value(p_StandardValidators_standardValidators_value_lambda_14_lambda_57, vec![(*v_schema).clone()], "")], "")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1)))) {
        return Ok(V::Undef);
    } else {
        v_r_2 = traced("MinMaxValidatorObject_validateMinMaxObject", &[(*v_schema).clone(), (*v_value).clone(), member(v_params, &crate::lit!("output"))?], p_MinMaxValidatorObject_validateMinMaxObject)?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_15 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:226#StandardValidators_standardValidators_value_lambda_15
pub fn p_StandardValidators_standardValidators_value_lambda_15(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_opt_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_requiredList: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(v_schema) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_port_1 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("required")], "schema?.get")?;
        v_opt_2 = v_port_1.clone();
    }
    v_requiredList = v_opt_2.clone();
    v_t_4 = not(&V::Bool(truthy(&v_requiredList)));
    if truthy(&not(&v_t_4)) {
        v_t_3 = member(v_params, &crate::lit!("recursive"))?;
        v_t_4 = (if truthy(&V::Bool(truthy(&v_t_3))) { not(&V::Bool(truthy(v_value))) } else { v_t_3.clone() });
    }
    if truthy(&V::Bool(truthy(&v_t_4))) {
        return Ok(V::Undef);
    } else {
        v_port_5 = adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "Map.isMap")?;
        v_t_7 = v_port_5.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_7)))) {
            v_port_6 = adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?;
            v_t_7 = v_port_6.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_7))) {
            v_port_8 = adapters::port("immutable.forEach", &[v_requiredList.clone(), proc_value(p_StandardValidators_standardValidators_value_lambda_15_lambda_58, vec![(*v_value).clone(), (*v_params).clone()], "")], "requiredList.forEach")?;
        } else if truthy(&{ let t = V::Bool(strict_eq(&type_of(v_value), &crate::lit!("object"))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(v_value), &crate::lit!("list")))) } else { t } }) {
            v_port_9 = adapters::port("immutable.forEach", &[v_requiredList.clone(), proc_value(p_StandardValidators_standardValidators_value_lambda_15_lambda_59, vec![(*v_value).clone(), (*v_params).clone()], "")], "requiredList.forEach")?;
        } else if truthy(&{ let t = is_undefined(v_value); if truthy(&t) { t } else { V::Bool(strict_eq(v_value, &V::Null)) } }) {
            v_port_10 = adapters::port("immutable.forEach", &[v_requiredList.clone(), proc_value(p_StandardValidators_standardValidators_value_lambda_15_lambda_60, vec![(*v_params).clone()], "")], "requiredList.forEach")?;
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_16 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:272#StandardValidators_standardValidators_value_lambda_16
pub fn p_StandardValidators_standardValidators_value_lambda_16(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_field_4: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("unevaluatedProperties")], "schema.get")?;
    v_t_3 = V::Bool(strict_eq(&v_port_1, &V::Bool(false)));
    if truthy(&v_t_3) {
        v_port_2 = adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "Map.isMap")?;
        v_t_3 = v_port_2.clone();
    }
    if truthy(&{ let t = V::Bool(truthy(&v_t_3)); if truthy(&t) { V::Bool(truthy(&member(v_value, &crate::lit!("size"))?)) } else { t } }) {
        v_field_4 = proc_value(p_StandardValidators_standardValidators_value_lambda_16_lambda_61, vec![(*v_value).clone(), (*v_params).clone()], "afterAll");
        return Ok(obj(vec![("afterAll", v_field_4.clone())]));
    } else {
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_17 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:306#StandardValidators_standardValidators_value_lambda_17
pub fn p_StandardValidators_standardValidators_value_lambda_17(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_keyIf: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_keyThen: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_keyElse: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_made_6: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_tmpIf: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_result: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_called_11: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("if")], "schema.get")?;
    v_keyIf = v_port_1.clone();
    if truthy(&{ let t = not(&V::Bool(truthy(&v_keyIf))); if truthy(&t) { t } else { is_undefined(v_value) } }) {
        return Ok(V::Undef);
    } else {
        v_port_2 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("then")], "schema.get")?;
        v_keyThen = v_port_2.clone();
        v_port_3 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("else")], "schema.get")?;
        v_keyElse = v_port_3.clone();
        v_port_5 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
        v_made_6 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
        v_called_4 = method_call(v_params, &crate::lit!("validate"), &[v_keyIf.clone(), (*v_value).clone(), merge_maps(&arr(vec![(*v_params).clone(), obj(vec![("keywordLocation", concatenate(&[v_port_5.clone(), arr(vec![crate::lit!("if")])])), ("instanceLocation", arr(vec![])), ("instanceKey", V::Undef), ("parentSchema", V::Undef), ("recursive", V::Bool(true)), ("output", v_made_6.clone()), ("context", obj(vec![]))])]))?], false, false, "params.validate")?;
        v_tmpIf = v_called_4.clone();
        if truthy(&V::Bool(truthy(&member(&v_tmpIf, &crate::lit!("valid"))?))) {
            if truthy(&V::Bool(truthy(&v_keyThen))) {
                v_port_8 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
                v_called_7 = method_call(v_params, &crate::lit!("validate"), &[v_keyThen.clone(), (*v_value).clone(), merge_maps(&arr(vec![(*v_params).clone(), obj(vec![("keywordLocation", concatenate(&[v_port_8.clone(), arr(vec![crate::lit!("then")])])), ("parentSchema", V::Undef)])]))?], false, false, "params.validate")?;
                v_result = v_called_7.clone();
                v_t_9 = member(&v_result, &crate::lit!("applied"))?;
                v_port_10 = adapters::port("js.items", &[(if truthy(&V::Bool(truthy(&v_t_9))) { v_t_9.clone() } else { arr(vec![]) })], "")?;
                return Ok(obj(vec![("applied", concatenate(&[arr(vec![v_keyThen.clone()]), v_port_10.clone()]))]));
            }
        } else if truthy(&V::Bool(truthy(&v_keyElse))) {
            v_port_12 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
            v_called_11 = method_call(v_params, &crate::lit!("validate"), &[v_keyElse.clone(), (*v_value).clone(), merge_maps(&arr(vec![(*v_params).clone(), obj(vec![("keywordLocation", concatenate(&[v_port_12.clone(), arr(vec![crate::lit!("else")])])), ("parentSchema", V::Undef)])]))?], false, false, "params.validate")?;
            v_result = v_called_11.clone();
            v_t_13 = member(&v_result, &crate::lit!("applied"))?;
            v_port_14 = adapters::port("js.items", &[(if truthy(&V::Bool(truthy(&v_t_13))) { v_t_13.clone() } else { arr(vec![]) })], "")?;
            return Ok(obj(vec![("applied", concatenate(&[arr(vec![v_keyElse.clone()]), v_port_14.clone()]))]));
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_18 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:373#StandardValidators_standardValidators_value_lambda_18
pub fn p_StandardValidators_standardValidators_value_lambda_18(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_schemas: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_applied: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_i_7: V = V::Undef;
    let mut v_schema_5: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_result: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("allOf")], "schema.get")?;
    v_schemas = v_port_1.clone();
    if truthy(&not(&V::Bool(truthy(&v_schemas)))) {
        return Ok(V::Undef);
    } else {
        v_port_2 = or_not_iterable(adapters::port("immutable.toArray", &[v_schemas.clone()], "schemas.toArray"))?;
        v_port_3 = adapters::port("js.items", &[v_port_2.clone()], "")?;
        v_applied = v_port_3.clone();
        v_port_4 = adapters::port("immutable.List.isList", &[v_schemas.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_4))) {
            v_port_6 = adapters::port("immutable.items", &[v_schemas.clone()], "")?;
            v_i_7 = n(1.0_f64);
            while truthy(&compare("le", &v_i_7, &count(&v_port_6)?)?) {
                v_schema_5 = at(&v_port_6, &v_i_7)?;
                v_port_9 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
                v_called_8 = method_call(v_params, &crate::lit!("validate"), &[v_schema_5.clone(), (*v_value).clone(), merge_maps(&arr(vec![(*v_params).clone(), obj(vec![("keywordLocation", concatenate(&[v_port_9.clone(), arr(vec![crate::lit!("allOf")])])), ("parentSchema", V::Undef)])]))?], false, false, "params.validate")?;
                v_result = v_called_8.clone();
                v_t_10 = member(&v_result, &crate::lit!("applied"))?;
                v_port_11 = adapters::port("js.items", &[(if truthy(&V::Bool(truthy(&v_t_10))) { v_t_10.clone() } else { arr(vec![]) })], "")?;
                v_port_12 = adapters::port("immutable.push", &spread(&concatenate(&[arr(vec![v_applied.clone()]), v_port_11.clone()])), "applied.push")?;
                v_i_7 = add(&v_i_7, &n(1.0_f64))?;
            }
        }
        return Ok(obj(vec![("applied", v_applied.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_19 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:401#StandardValidators_standardValidators_value_lambda_19
pub fn p_StandardValidators_standardValidators_value_lambda_19(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_schemas: V = V::Undef;
    let mut v_errorCount: V = V::Undef;
    let mut v_appliedSchema: V = V::Undef;
    let mut v_made_2: V = V::Undef;
    let mut v_output: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_i_6: V = V::Undef;
    let mut v_schema_4: V = V::Undef;
    let mut v_context: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_made_9: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_result: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_list_11: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_acc_13: V = V::Undef;
    let mut v_i_12: V = V::Undef;
    let mut v_err: V = V::Undef;
    let mut v_called_15: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("anyOf")], "schema.get")?;
    v_schemas = v_port_1.clone();
    if truthy(&not(&V::Bool(truthy(&v_schemas)))) {
        return Ok(V::Undef);
    } else {
        v_errorCount = n(0.0_f64);
        v_appliedSchema = V::Undef;
        v_made_2 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
        v_output = v_made_2.clone();
        v_port_3 = adapters::port("immutable.List.isList", &[v_schemas.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_3))) {
            v_port_5 = adapters::port("immutable.items", &[v_schemas.clone()], "")?;
            v_i_6 = n(1.0_f64);
            while truthy(&compare("le", &v_i_6, &count(&v_port_5)?)?) {
                v_schema_4 = at(&v_port_5, &v_i_6)?;
                v_context = obj(vec![]);
                v_port_8 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
                v_made_9 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
                v_called_7 = method_call(v_params, &crate::lit!("validate"), &[v_schema_4.clone(), (*v_value).clone(), merge_maps(&arr(vec![(*v_params).clone(), obj(vec![("keywordLocation", concatenate(&[v_port_8.clone(), arr(vec![crate::lit!("anyOf")])])), ("parentSchema", V::Undef), ("recursive", V::Bool(true)), ("output", v_made_9.clone()), ("context", v_context.clone())])]))?], false, false, "params.validate")?;
                v_result = v_called_7.clone();
                if truthy(&V::Bool(truthy(&member(&v_result, &crate::lit!("valid"))?))) {
                    v_errorCount = n(0.0_f64);
                    v_appliedSchema = v_schema_4.clone();
                } else {
                    v_errorCount = increment(&to_numeric(&v_errorCount)?)?;
                    v_port_10 = adapters::port("immutable.forEach", &[member(&v_result, &crate::lit!("errors"))?, proc_value(p_StandardValidators_standardValidators_value_lambda_19_lambda_62, vec![v_output.clone()], "")], "result.errors.forEach")?;
                    v_i_6 = add(&v_i_6, &n(1.0_f64))?;
                    continue;
                }
                break;
            }
        }
        if truthy(&V::Bool(truthy(&v_errorCount))) {
            v_list_11 = member(&v_output, &crate::lit!("errors"))?;
            if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_list_11), &crate::lit!("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_list_11, &crate::lit!("forEach"))?), &crate::lit!("function")))) } else { t } }) {
                v_port_14 = adapters::port("js.new.TypeError", &[crate::lit!("output.errors.forEach is not a function")], "output.errors.forEach")?;
                return Err(v_port_14.clone());
            } else {
                v_acc_13 = V::Null;
                v_i_12 = n(1.0_f64);
                while truthy(&compare("le", &v_i_12, &count(&coalesce(&v_list_11, &arr(vec![])))?)?) {
                    v_err = at(&v_list_11, &v_i_12)?;
                    v_called_15 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[v_err.clone()], false, false, "params.output.addError")?;
                    v_i_12 = add(&v_i_12, &n(1.0_f64))?;
                }
            }
        }
        return Ok(obj(vec![("applied", arr(vec![v_appliedSchema.clone()]))]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_20 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:448#StandardValidators_standardValidators_value_lambda_20
pub fn p_StandardValidators_standardValidators_value_lambda_20(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_dependencies: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_dependentSchemas: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_dependentRequired: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_applied: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("dependencies")], "schema.get")?;
    v_dependencies = v_port_1.clone();
    v_port_2 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("dependentSchemas")], "schema.get")?;
    v_dependentSchemas = v_port_2.clone();
    v_port_3 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("dependentRequired")], "schema.get")?;
    v_dependentRequired = v_port_3.clone();
    v_port_4 = adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "Map.isMap")?;
    if truthy(&not(&V::Bool(truthy(&v_port_4)))) {
        return Ok(V::Undef);
    } else if truthy(&{ let t = { let t = not(&V::Bool(truthy(&v_dependencies))); if truthy(&t) { not(&V::Bool(truthy(&v_dependentSchemas))) } else { t } }; if truthy(&t) { not(&V::Bool(truthy(&v_dependentRequired))) } else { t } }) {
        return Ok(V::Undef);
    } else {
        v_applied = arr(vec![]);
        v_port_5 = adapters::port("immutable.keySeq", &[(*v_value).clone()], "value.keySeq")?;
        v_port_6 = adapters::port("immutable.forEach", &[v_port_5.clone(), proc_value(p_StandardValidators_standardValidators_value_lambda_20_lambda_63, vec![v_dependencies.clone(), v_dependentSchemas.clone(), v_dependentRequired.clone(), (*v_value).clone(), v_applied.clone(), (*v_params).clone()], "")], "")?;
        return Ok(obj(vec![("applied", v_applied.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// jsonTypes (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/getValueType.ts:4#jsonTypes (made once)
pub fn p_getValueType_jsonTypes_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("getValueType_jsonTypes_value"))?) {
        return Ok(property(&v_app, &crate::lit!("getValueType_jsonTypes_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("getValueType_jsonTypes_value"), obj(vec![("string", crate::lit!("string")), ("number", crate::lit!("number")), ("boolean", crate::lit!("boolean"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("getValueType_jsonTypes_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// deduplicateByLast (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:65#deduplicateByLast
pub fn p_Validator_deduplicateByLast(bound: &[V], args: &[V]) -> R {
    let v_array = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_map: V = V::Undef;
    let mut v_i_2: V = V::Undef;
    let mut v_item: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    v_port_1 = adapters::port("js.new.Map", &[], "")?;
    v_map = v_port_1.clone();
    v_i_2 = n(1.0_f64);
    while truthy(&compare("le", &v_i_2, &count(v_array)?)?) {
        v_item = at(v_array, &v_i_2)?;
        v_t_4 = member(&v_item, &crate::lit!("id"))?;
        if truthy(&not(&V::Bool(truthy(&v_t_4)))) {
            v_port_3 = adapters::port("js.Symbol", &[], "Symbol")?;
            v_t_4 = v_port_3.clone();
        }
        v_port_5 = adapters::port("js.set", &[v_map.clone(), v_t_4.clone(), v_item.clone()], "map.set")?;
        v_i_2 = add(&v_i_2, &n(1.0_f64))?;
    }
    v_port_6 = adapters::port("js.values", &[v_map.clone()], "map.values")?;
    v_port_7 = adapters::port("js.Array.from", &[v_port_6.clone()], "Array.from")?;
    return Ok(v_port_7.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Validator_createRegister_lambda_21 (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:95#Validator_createRegister_lambda_21
pub fn p_Validator_createRegister_lambda_21(bound: &[V], args: &[V]) -> R {
    let mut v_register = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_validators = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_Validator_registerToJSON(&[], &[v_register.clone(), v_validators.clone()])?;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_1), &crate::lit!("error")))) {
        return Ok(v_r_1.clone());
    } else {
        return Ok(v_r_1.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Validator_createRegister_lambda_22 (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:80#Validator_createRegister_lambda_22
pub fn p_Validator_createRegister_lambda_22(bound: &[V], args: &[V]) -> R {
    let mut v_type = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_register = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_validator = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_called_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    v_called_1 = method_call(&member(&v_register, &crate::lit!("valueHandlers"))?, &crate::lit!("has"), &[v_type.clone()], false, false, "register.valueHandlers.has")?;
    if truthy(&not(&V::Bool(truthy(&v_called_1)))) {
        v_called_2 = method_call(&member(&v_register, &crate::lit!("valueHandlers"))?, &crate::lit!("set"), &[v_type.clone(), arr(vec![])], false, false, "register.valueHandlers.set")?;
    }
    v_called_3 = method_call(&member(&v_register, &crate::lit!("valueHandlers"))?, &crate::lit!("get"), &[v_type.clone()], false, false, "register.valueHandlers.get")?;
    v_called_4 = method_call(&v_called_3, &crate::lit!("push"), &[member(&v_validator, &crate::lit!("validate"))?], false, false, "")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Validator_Validator_lambda_23 (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:132#Validator_Validator_lambda_23
pub fn p_Validator_Validator_lambda_23(bound: &[V], args: &[V]) -> R {
    let mut v_schema = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_params = if bound.is_empty() { arg(args, 2) } else { arg(args, 2) };
    let mut v_register = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 0) };
    let mut v_validators = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 1) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 2) };
    let mut v_r_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_made_3: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_scopedParams: V = V::Undef;
    let mut v_applied: V = V::Undef;
    let mut v_afterAll: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_validator: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_result: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_called_12: V = V::Undef;
    let mut v_r_13: V = V::Undef;
    let mut v_valueType: V = V::Undef;
    let mut v_called_15: V = V::Undef;
    let mut v_validators_14: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_called_18: V = V::Undef;
    let mut v_t_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_called_19: V = V::Undef;
    let mut v_called_22: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_acc_24: V = V::Undef;
    let mut v_i_23: V = V::Undef;
    let mut v_afterAllValidator: V = V::Undef;
    let mut v_ret_26: V = V::Undef;
    let mut v_called_27: V = V::Undef;
    if truthy(&is_undefined(&v_params)) {
        v_r_1 = traced("Validator_makeParams", &[], p_Validator_makeParams)?;
        v_params = v_r_1.clone();
    }
    v_t_2 = member(&v_params, &crate::lit!("context"))?;
    v_t_4 = member(&v_params, &crate::lit!("output"))?;
    if truthy(&not(&V::Bool(truthy(&v_t_4)))) {
        v_made_3 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
        v_t_4 = v_made_3.clone();
    }
    v_t_5 = member(&v_params, &crate::lit!("validate"))?;
    v_scopedParams = merge_maps(&arr(vec![v_params.clone(), obj(vec![("context", (if truthy(&V::Bool(truthy(&v_t_2))) { v_t_2.clone() } else { obj(vec![]) })), ("output", v_t_4.clone()), ("validate", (if truthy(&V::Bool(truthy(&v_t_5))) { v_t_5.clone() } else { member(&v_scope_1, &crate::lit!("validate"))? }))])]))?;
    v_applied = arr(vec![]);
    v_afterAll = arr(vec![]);
    v_port_6 = adapters::port("js.iterator", &[member(&v_register, &crate::lit!("handlers"))?], "register.handlers")?;
    while truthy(&V::Bool(true)) {
        v_port_7 = adapters::port("js.next", &[v_port_6.clone()], "")?;
        if truthy(&member(&v_port_7, &crate::lit!("done"))?) {
        } else {
            v_validator = member(&v_port_7, &crate::lit!("value"))?;
            v_called_8 = call_text(&v_validator, &[v_schema.clone(), v_value.clone(), v_scopedParams.clone()], "validator")?;
            v_result = v_called_8.clone();
            v_t_10 = (if truthy(&{ let t = V::Bool(strict_eq(&v_result, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_result) } }) { V::Undef } else { member(&v_result, &crate::lit!("applied"))? });
            v_port_11 = adapters::port("js.items", &[(if truthy(&V::Bool(truthy(&v_t_10))) { v_t_10.clone() } else { arr(vec![]) })], "")?;
            v_called_9 = method_call(&v_applied, &crate::lit!("push"), &spread(&v_port_11), false, false, "applied.push")?;
            if truthy(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_result, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_result) } }) { V::Undef } else { member(&v_result, &crate::lit!("afterAll"))? })))) {
                v_called_12 = method_call(&v_afterAll, &crate::lit!("push"), &[member(&v_result, &crate::lit!("afterAll"))?], false, false, "afterAll.push")?;
            }
            continue;
        }
        break;
    }
    v_r_13 = traced("getValueType_getValueType", &[v_value.clone()], p_getValueType_getValueType)?;
    v_valueType = v_r_13.clone();
    if truthy(&V::Bool(truthy(&v_valueType))) {
        v_called_15 = method_call(&member(&v_register, &crate::lit!("valueHandlers"))?, &crate::lit!("get"), &[v_valueType.clone()], false, false, "register.valueHandlers.get")?;
        v_validators_14 = v_called_15.clone();
        if truthy(&V::Bool(truthy(&v_validators_14))) {
            v_port_16 = adapters::port("js.iterator", &[v_validators_14.clone()], "validators")?;
            while truthy(&V::Bool(true)) {
                v_port_17 = adapters::port("js.next", &[v_port_16.clone()], "")?;
                if truthy(&member(&v_port_17, &crate::lit!("done"))?) {
                } else {
                    v_validator = member(&v_port_17, &crate::lit!("value"))?;
                    v_called_18 = call_text(&v_validator, &[v_schema.clone(), v_value.clone(), v_scopedParams.clone()], "validator")?;
                    v_result = v_called_18.clone();
                    v_t_20 = (if truthy(&{ let t = V::Bool(strict_eq(&v_result, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_result) } }) { V::Undef } else { member(&v_result, &crate::lit!("applied"))? });
                    v_port_21 = adapters::port("js.items", &[(if truthy(&V::Bool(truthy(&v_t_20))) { v_t_20.clone() } else { arr(vec![]) })], "")?;
                    v_called_19 = method_call(&v_applied, &crate::lit!("push"), &spread(&v_port_21), false, false, "applied.push")?;
                    if truthy(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_result, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_result) } }) { V::Undef } else { member(&v_result, &crate::lit!("afterAll"))? })))) {
                        v_called_22 = method_call(&v_afterAll, &crate::lit!("push"), &[member(&v_result, &crate::lit!("afterAll"))?], false, false, "afterAll.push")?;
                    }
                    continue;
                }
                break;
            }
        }
    }
    if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_afterAll), &crate::lit!("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_afterAll, &crate::lit!("forEach"))?), &crate::lit!("function")))) } else { t } }) {
        v_port_25 = adapters::port("js.new.TypeError", &[crate::lit!("afterAll.forEach is not a function")], "afterAll.forEach")?;
        return Err(v_port_25.clone());
    } else {
        v_acc_24 = V::Null;
        v_i_23 = n(1.0_f64);
        while truthy(&compare("le", &v_i_23, &count(&coalesce(&v_afterAll, &arr(vec![])))?)?) {
            v_afterAllValidator = at(&v_afterAll, &v_i_23)?;
            v_ret_26 = V::Null;
            if truthy(&V::Bool(true)) {
                v_called_27 = call_text(&v_afterAllValidator, &[obj(vec![("context", member(&v_scopedParams, &crate::lit!("context"))?), ("output", member(&v_scopedParams, &crate::lit!("output"))?)])], "afterAllValidator")?;
            }
            v_i_23 = add(&v_i_23, &n(1.0_f64))?;
        }
        if truthy(&V::Bool(truthy(&member(&member(&v_scopedParams, &crate::lit!("output"))?, &crate::lit!("errCount"))?))) {
            return Ok(obj(vec![("valid", V::Bool(false)), ("errors", member(&member(&v_scopedParams, &crate::lit!("output"))?, &crate::lit!("errors"))?), ("applied", v_applied.clone())]));
        } else {
            return Ok(obj(vec![("valid", V::Bool(true)), ("value", v_value.clone()), ("applied", v_applied.clone())]));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Validator_Validator_lambda_24 (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:199#Validator_Validator_lambda_24
pub fn p_Validator_Validator_lambda_24(bound: &[V], args: &[V]) -> R {
    let mut v_schema = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_params = if bound.is_empty() { arg(args, 2) } else { arg(args, 2) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 0) };
    let mut v_made_1: V = V::Undef;
    let mut v_output: V = V::Undef;
    let mut v_obj_2: V = V::Undef;
    let mut v_obj_3: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    v_made_1 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
    v_output = v_made_1.clone();
    v_obj_2 = member(&v_scope_1, &crate::lit!("validateValue"))?;
    let _ = put(&v_obj_2, &crate::lit!("errors"), member(&v_output, &crate::lit!("errors"))?).map(|_| V::Null)?;
    v_obj_3 = member(&v_scope_1, &crate::lit!("validateValue"))?;
    let _ = put(&v_obj_3, &crate::lit!("annotations"), member(&v_output, &crate::lit!("annotations"))?).map(|_| V::Null)?;
    v_called_4 = call_text(&member(&v_scope_1, &crate::lit!("validate"))?, &[v_schema.clone(), v_value.clone(), merge_maps(&arr(vec![obj(vec![("instanceLocation", arr(vec![])), ("keywordLocation", arr(vec![]))]), (if truthy(&V::Bool(truthy(&v_params))) { v_params.clone() } else { obj(vec![]) }), obj(vec![("output", v_output.clone())])]))?], "")?;
    return Ok(member(&v_called_4, &crate::lit!("valid"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isFiniteNumber (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:25#isFiniteNumber
pub fn p_ValidatorPlugin_isFiniteNumber(bound: &[V], args: &[V]) -> R {
    let v_n = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    v_t_2 = V::Bool(strict_eq(&type_of(v_n), &crate::lit!("number")));
    if truthy(&v_t_2) {
        v_port_1 = adapters::port("js.Number.isFinite", &[(*v_n).clone()], "Number.isFinite")?;
        v_t_2 = v_port_1.clone();
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getScale (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:27#getScale
pub fn p_ValidatorPlugin_getScale(bound: &[V], args: &[V]) -> R {
    let v_n = args.get(0).unwrap_or(&V::Undef);
    let mut v_s: V = V::Undef;
    v_s = member(&split(&to_text(v_n)?, &crate::lit!("\\."))?, &n(1.0_f64))?;
    return Ok((if truthy(&V::Bool(truthy(&v_s))) { arith("pow", &n(10.0_f64), &member(&v_s, &crate::lit!("length"))?)? } else { n(1.0_f64) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidatorPlugin_findLeastCommonMultiple_lambda_25 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:49#ValidatorPlugin_findLeastCommonMultiple_lambda_25
pub fn p_ValidatorPlugin_findLeastCommonMultiple_lambda_25(bound: &[V], args: &[V]) -> R {
    let v_a = args.get(0).unwrap_or(&V::Undef);
    let v_b = args.get(1).unwrap_or(&V::Undef);
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_ValidatorPlugin_getLCM(&[], &[(*v_a).clone(), (*v_b).clone()])?;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_1), &crate::lit!("error")))) {
        return Ok(v_r_1.clone());
    } else {
        return Ok(v_r_1.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidatorPlugin_mergeSchemas_lambda_26 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:106#ValidatorPlugin_mergeSchemas_lambda_26
pub fn p_ValidatorPlugin_mergeSchemas_lambda_26(bound: &[V], args: &[V]) -> R {
    let mut v_value = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_key = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_scope_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_baseRequired: V = V::Undef;
    let mut v_appliedRequired: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_baseEnum: V = V::Undef;
    let mut v_appliedEnum: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_baseSet: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_appliedSet: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_baseType: V = V::Undef;
    let mut v_appliedType: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_t_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_baseTypes: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_t_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_appliedTypes: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_r_35: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_r_38: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_baseMultipleOf: V = V::Undef;
    let mut v_r_41: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_port_44: V = V::Undef;
    let mut v_port_45: V = V::Undef;
    let mut v_port_46: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    let mut v_baseProperties: V = V::Undef;
    let mut v_appliedProperties: V = V::Undef;
    let mut v_port_48: V = V::Undef;
    let mut v_port_49: V = V::Undef;
    let mut v_port_50: V = V::Undef;
    let mut v_port_51: V = V::Undef;
    let mut v_basePatterns: V = V::Undef;
    let mut v_appliedPatterns: V = V::Undef;
    let mut v_port_52: V = V::Undef;
    let mut v_port_53: V = V::Undef;
    let mut v_port_54: V = V::Undef;
    let mut v_t_56: V = V::Undef;
    let mut v_port_55: V = V::Undef;
    let mut v_isTuple: V = V::Undef;
    let mut v_port_57: V = V::Undef;
    let mut v_base: V = V::Undef;
    let mut v_t_59: V = V::Undef;
    let mut v_port_58: V = V::Undef;
    let mut v_port_60: V = V::Undef;
    let mut v_merged: V = V::Undef;
    let mut v_port_61: V = V::Undef;
    let mut v_port_62: V = V::Undef;
    let mut v_t_64: V = V::Undef;
    let mut v_port_63: V = V::Undef;
    let mut v_port_65: V = V::Undef;
    let mut v_port_66: V = V::Undef;
    let mut v_port_67: V = V::Undef;
    let mut v_port_68: V = V::Undef;
    let mut v_port_69: V = V::Undef;
    let mut v_port_70: V = V::Undef;
    let mut v_t_72: V = V::Undef;
    let mut v_port_71: V = V::Undef;
    let mut v_port_73: V = V::Undef;
    let mut v_baseAddProps: V = V::Undef;
    let mut v_port_74: V = V::Undef;
    let mut v_port_75: V = V::Undef;
    let mut v_port_76: V = V::Undef;
    let mut v_port_77: V = V::Undef;
    let mut v_port_78: V = V::Undef;
    let mut v_port_79: V = V::Undef;
    let mut v_port_80: V = V::Undef;
    let mut v_port_81: V = V::Undef;
    let mut v_t_84: V = V::Undef;
    let mut v_port_82: V = V::Undef;
    let mut v_port_83: V = V::Undef;
    let mut v_port_85: V = V::Undef;
    let mut v_port_86: V = V::Undef;
    let mut v_port_87: V = V::Undef;
    let mut v_port_88: V = V::Undef;
    let mut v_baseAnyOf: V = V::Undef;
    let mut v_t_90: V = V::Undef;
    let mut v_port_89: V = V::Undef;
    let mut v_appliedAnyOf: V = V::Undef;
    let mut v_port_91: V = V::Undef;
    let mut v_port_92: V = V::Undef;
    let mut v_port_93: V = V::Undef;
    let mut v_port_94: V = V::Undef;
    let mut v_port_95: V = V::Undef;
    let mut v_port_96: V = V::Undef;
    let mut v_port_97: V = V::Undef;
    let mut v_baseOneOf: V = V::Undef;
    let mut v_t_99: V = V::Undef;
    let mut v_port_98: V = V::Undef;
    let mut v_appliedOneOf: V = V::Undef;
    let mut v_port_100: V = V::Undef;
    let mut v_port_101: V = V::Undef;
    let mut v_port_102: V = V::Undef;
    let mut v_port_103: V = V::Undef;
    let mut v_port_104: V = V::Undef;
    let mut v_port_105: V = V::Undef;
    let mut v_t_108: V = V::Undef;
    let mut v_port_106: V = V::Undef;
    let mut v_port_107: V = V::Undef;
    let mut v_t_110: V = V::Undef;
    let mut v_port_109: V = V::Undef;
    let mut v_port_111: V = V::Undef;
    let mut v_port_112: V = V::Undef;
    let mut v_port_113: V = V::Undef;
    let mut v_port_114: V = V::Undef;
    v_scope_2 = obj(vec![]);
    if truthy(&V::Bool(true)) {
        if truthy(&V::Bool(strict_eq(&v_key, &crate::lit!("required")))) {
            v_port_3 = adapters::port("immutable.List", &[], "List")?;
            v_port_4 = adapters::port("immutable.get", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("required"), v_port_3.clone()], "tmpSchema.get")?;
            v_baseRequired = v_port_4.clone();
            v_appliedRequired = v_value.clone();
            v_port_5 = adapters::port("immutable.toSet", &[v_baseRequired.clone()], "baseRequired.toSet")?;
            v_port_6 = adapters::port("immutable.toSet", &[v_appliedRequired.clone()], "appliedRequired.toSet")?;
            v_port_7 = adapters::port("immutable.union", &[v_port_5.clone(), v_port_6.clone()], "")?;
            v_port_8 = adapters::port("immutable.toList", &[v_port_7.clone()], "")?;
            v_port_9 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("required"), v_port_8.clone()], "tmpSchema.set")?;
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_9.clone()).map(|_| V::Null)?;
        } else if truthy(&V::Bool(strict_eq(&v_key, &crate::lit!("enum")))) {
            v_port_10 = adapters::port("immutable.get", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("enum")], "tmpSchema.get")?;
            v_baseEnum = v_port_10.clone();
            v_appliedEnum = v_value.clone();
            if truthy(&V::Bool(truthy(&v_baseEnum))) {
                v_port_11 = adapters::port("immutable.toSet", &[v_baseEnum.clone()], "baseEnum.toSet")?;
                v_baseSet = v_port_11.clone();
                v_port_12 = adapters::port("immutable.toSet", &[v_appliedEnum.clone()], "appliedEnum.toSet")?;
                v_appliedSet = v_port_12.clone();
                v_port_13 = adapters::port("immutable.intersect", &[v_baseSet.clone(), v_appliedSet.clone()], "baseSet.intersect")?;
                v_port_14 = adapters::port("immutable.toList", &[v_port_13.clone()], "")?;
                v_port_15 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("enum"), v_port_14.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_15.clone()).map(|_| V::Null)?;
            } else {
                v_port_16 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("enum"), v_appliedEnum.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_16.clone()).map(|_| V::Null)?;
            }
        } else if truthy(&V::Bool(strict_eq(&v_key, &crate::lit!("type")))) {
            if truthy(&V::Bool(truthy(&member(&v_scope_1, &crate::lit!("typeConflict"))?))) {
            } else {
                v_port_17 = adapters::port("immutable.get", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("type")], "tmpSchema.get")?;
                v_baseType = v_port_17.clone();
                v_appliedType = v_value.clone();
                v_port_18 = adapters::port("immutable.List.isList", &[v_baseType.clone()], "List.isList")?;
                if truthy(&V::Bool(truthy(&v_port_18))) {
                    v_port_19 = adapters::port("immutable.toArray", &[v_baseType.clone()], "baseType.toArray")?;
                    v_t_20 = v_port_19.clone();
                } else {
                    v_t_20 = arr(vec![v_baseType.clone()]);
                }
                v_port_21 = adapters::port("immutable.Set", &[v_t_20.clone()], "Set")?;
                v_baseTypes = v_port_21.clone();
                v_port_22 = adapters::port("immutable.List.isList", &[v_appliedType.clone()], "List.isList")?;
                if truthy(&V::Bool(truthy(&v_port_22))) {
                    v_port_23 = adapters::port("immutable.toArray", &[v_appliedType.clone()], "appliedType.toArray")?;
                    v_t_24 = v_port_23.clone();
                } else {
                    v_t_24 = arr(vec![v_appliedType.clone()]);
                }
                v_port_25 = adapters::port("immutable.Set", &[v_t_24.clone()], "Set")?;
                v_appliedTypes = v_port_25.clone();
                v_port_26 = adapters::port("immutable.has", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("type")], "tmpSchema.has")?;
                if truthy(&V::Bool(truthy(&v_port_26))) {
                    v_port_27 = adapters::port("immutable.intersect", &[v_baseTypes.clone(), v_appliedTypes.clone()], "baseTypes.intersect")?;
                    v_baseTypes = v_port_27.clone();
                } else {
                    v_baseTypes = v_appliedTypes.clone();
                }
                v_port_28 = adapters::port("immutable.size", &[v_baseTypes.clone()], "")?;
                if truthy(&V::Bool(strict_eq(&v_port_28, &n(1.0_f64)))) {
                    v_port_29 = adapters::port("immutable.first", &[v_baseTypes.clone()], "baseTypes.first")?;
                    v_port_30 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("type"), v_port_29.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_30.clone()).map(|_| V::Null)?;
                } else {
                    v_port_31 = adapters::port("immutable.size", &[v_baseTypes.clone()], "")?;
                    if truthy(&V::Bool(strict_eq(&v_port_31, &n(0.0_f64)))) {
                        let _ = put(&v_scope_1, &crate::lit!("typeConflict"), V::Bool(true)).map(|_| V::Null)?;
                    } else {
                        v_port_32 = adapters::port("immutable.toList", &[v_baseTypes.clone()], "baseTypes.toList")?;
                        v_port_33 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("type"), v_port_32.clone()], "tmpSchema.set")?;
                        let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_33.clone()).map(|_| V::Null)?;
                    }
                }
            }
        } else if truthy(&{ let t = { let t = { let t = V::Bool(strict_eq(&v_key, &crate::lit!("minLength"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("minItems"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("minimum"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("exclusiveMinimum"))) } }) {
            v_port_34 = adapters::port("immutable.get", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, v_key.clone()], "tmpSchema.get")?;
            v_r_35 = p_ValidatorPlugin_findMax(&[], &[v_port_34.clone(), v_value.clone()])?;
            v_port_36 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, v_key.clone(), v_r_35.clone()], "tmpSchema.set")?;
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_36.clone()).map(|_| V::Null)?;
        } else if truthy(&{ let t = { let t = { let t = V::Bool(strict_eq(&v_key, &crate::lit!("maxLength"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("maxItems"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("maximum"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("exclusiveMaximum"))) } }) {
            v_port_37 = adapters::port("immutable.get", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, v_key.clone()], "tmpSchema.get")?;
            v_r_38 = p_ValidatorPlugin_findMin(&[], &[v_port_37.clone(), v_value.clone()])?;
            v_port_39 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, v_key.clone(), v_r_38.clone()], "tmpSchema.set")?;
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_39.clone()).map(|_| V::Null)?;
        } else if truthy(&V::Bool(strict_eq(&v_key, &crate::lit!("multipleOf")))) {
            v_port_40 = adapters::port("immutable.get", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("multipleOf")], "tmpSchema.get")?;
            v_baseMultipleOf = v_port_40.clone();
            if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_baseMultipleOf), &crate::lit!("number"))); if truthy(&t) { V::Bool(strict_eq(&type_of(&v_value), &crate::lit!("number"))) } else { t } }) {
                v_r_41 = traced("ValidatorPlugin_findLeastCommonMultiple", &[].into_iter().chain(spread(&arr(vec![v_baseMultipleOf.clone(), v_value.clone()]))).collect::<Vec<V>>(), p_ValidatorPlugin_findLeastCommonMultiple)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_41), &crate::lit!("error")))) {
                    return Ok(v_r_41.clone());
                } else {
                    v_port_42 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("multipleOf"), v_r_41.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_42.clone()).map(|_| V::Null)?;
                }
            } else {
                v_port_43 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("multipleOf"), v_value.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_43.clone()).map(|_| V::Null)?;
            }
        } else if truthy(&V::Bool(strict_eq(&v_key, &crate::lit!("uniqueItems")))) {
            v_port_44 = adapters::port("immutable.get", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("uniqueItems"), V::Bool(false)], "tmpSchema.get")?;
            v_port_45 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("uniqueItems"), (if truthy(&V::Bool(truthy(&v_port_44))) { v_port_44.clone() } else { v_value.clone() })], "tmpSchema.set")?;
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_45.clone()).map(|_| V::Null)?;
        } else if truthy(&V::Bool(strict_eq(&v_key, &crate::lit!("properties")))) {
            v_port_46 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
            v_port_47 = adapters::port("immutable.get", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("properties"), v_port_46.clone()], "tmpSchema.get")?;
            v_baseProperties = v_port_47.clone();
            v_appliedProperties = v_value.clone();
            let _ = put(&v_scope_2, &crate::lit!("newProperties"), v_baseProperties.clone()).map(|_| V::Null)?;
            v_port_48 = adapters::port("immutable.forEach", &[v_appliedProperties.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_64, vec![v_scope_2.clone()], "")], "appliedProperties.forEach")?;
            v_port_49 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("properties"), member(&v_scope_2, &crate::lit!("newProperties"))?], "tmpSchema.set")?;
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_49.clone()).map(|_| V::Null)?;
        } else if truthy(&V::Bool(strict_eq(&v_key, &crate::lit!("patternProperties")))) {
            v_port_50 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
            v_port_51 = adapters::port("immutable.get", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("patternProperties"), v_port_50.clone()], "tmpSchema.get")?;
            v_basePatterns = v_port_51.clone();
            v_appliedPatterns = v_value.clone();
            let _ = put(&v_scope_2, &crate::lit!("newPatterns"), v_basePatterns.clone()).map(|_| V::Null)?;
            v_port_52 = adapters::port("immutable.forEach", &[v_appliedPatterns.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_65, vec![v_scope_2.clone()], "")], "appliedPatterns.forEach")?;
            v_port_53 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("patternProperties"), member(&v_scope_2, &crate::lit!("newPatterns"))?], "tmpSchema.set")?;
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_53.clone()).map(|_| V::Null)?;
        } else if truthy(&{ let t = V::Bool(strict_eq(&v_key, &crate::lit!("items"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("prefixItems"))) } }) {
            v_port_54 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
            v_t_56 = v_port_54.clone();
            if truthy(&V::Bool(truthy(&v_t_56))) {
                v_port_55 = adapters::port("immutable.every", &[v_value.clone(), declared_value(export_value(p_CommonTypings_isSomeSchema, "isSomeSchema", "CommonTypings_isSomeSchema"), p_CommonTypings_isSomeSchema as ProcFn)], "value.every")?;
                v_t_56 = v_port_55.clone();
            }
            v_isTuple = v_t_56.clone();
            v_port_57 = adapters::port("immutable.get", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, v_key.clone()], "tmpSchema.get")?;
            v_base = v_port_57.clone();
            v_t_59 = v_isTuple.clone();
            if truthy(&V::Bool(truthy(&v_t_59))) {
                v_port_58 = adapters::port("immutable.List.isList", &[v_base.clone()], "List.isList")?;
                v_t_59 = v_port_58.clone();
            }
            if truthy(&V::Bool(truthy(&v_t_59))) {
                v_port_60 = adapters::port("immutable.map", &[v_base.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_66, vec![v_value.clone()], "")], "base.map")?;
                v_merged = v_port_60.clone();
                v_port_61 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, v_key.clone(), v_merged.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_61.clone()).map(|_| V::Null)?;
            } else {
                v_port_62 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
                v_t_64 = v_port_62.clone();
                if truthy(&V::Bool(truthy(&v_t_64))) {
                    v_port_63 = adapters::port("immutable.Map.isMap", &[v_base.clone()], "Map.isMap")?;
                    v_t_64 = v_port_63.clone();
                }
                if truthy(&V::Bool(truthy(&v_t_64))) {
                    v_port_65 = adapters::port("immutable.List", &[arr(vec![v_base.clone(), v_value.clone()])], "List")?;
                    v_port_66 = adapters::port("immutable.OrderedMap", &[obj(vec![("allOf", v_port_65.clone())])], "OrderedMap")?;
                    v_port_67 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, v_key.clone(), v_port_66.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_67.clone()).map(|_| V::Null)?;
                } else {
                    v_port_68 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, v_key.clone(), v_value.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_68.clone()).map(|_| V::Null)?;
                }
            }
        } else if truthy(&V::Bool(strict_eq(&v_key, &crate::lit!("additionalProperties")))) {
            if truthy(&V::Bool(strict_eq(&v_value, &V::Bool(false)))) {
                v_port_69 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("additionalProperties"), V::Bool(false)], "tmpSchema.set")?;
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_69.clone()).map(|_| V::Null)?;
            } else {
                v_port_70 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
                v_t_72 = v_port_70.clone();
                if truthy(&V::Bool(truthy(&v_t_72))) {
                    v_port_71 = adapters::port("immutable.get", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("additionalProperties")], "tmpSchema.get")?;
                    v_t_72 = V::Bool(!strict_eq(&v_port_71, &V::Bool(false)));
                }
                if truthy(&V::Bool(truthy(&v_t_72))) {
                    v_port_73 = adapters::port("immutable.get", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("additionalProperties")], "tmpSchema.get")?;
                    v_baseAddProps = v_port_73.clone();
                    v_port_74 = adapters::port("immutable.Map.isMap", &[v_baseAddProps.clone()], "Map.isMap")?;
                    if truthy(&V::Bool(truthy(&v_port_74))) {
                        v_port_75 = adapters::port("immutable.List", &[arr(vec![v_baseAddProps.clone(), v_value.clone()])], "List")?;
                        v_port_76 = adapters::port("immutable.OrderedMap", &[obj(vec![("allOf", v_port_75.clone())])], "OrderedMap")?;
                        v_port_77 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("additionalProperties"), v_port_76.clone()], "tmpSchema.set")?;
                        let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_77.clone()).map(|_| V::Null)?;
                    } else {
                        v_port_78 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("additionalProperties"), v_value.clone()], "tmpSchema.set")?;
                        let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_78.clone()).map(|_| V::Null)?;
                    }
                } else {
                    v_port_79 = adapters::port("immutable.has", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("additionalProperties")], "tmpSchema.has")?;
                    if truthy(&not(&V::Bool(truthy(&v_port_79)))) {
                        v_port_80 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("additionalProperties"), v_value.clone()], "tmpSchema.set")?;
                        let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_80.clone()).map(|_| V::Null)?;
                    }
                }
            }
        } else if truthy(&V::Bool(strict_eq(&v_key, &crate::lit!("const")))) {
            v_port_81 = adapters::port("immutable.has", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("const")], "tmpSchema.has")?;
            v_t_84 = v_port_81.clone();
            if truthy(&V::Bool(truthy(&v_t_84))) {
                v_port_82 = adapters::port("immutable.get", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("const")], "tmpSchema.get")?;
                v_port_83 = adapters::port("immutable.is", &[v_port_82.clone(), v_value.clone()], "is")?;
                v_t_84 = not(&V::Bool(truthy(&v_port_83)));
            }
            if truthy(&V::Bool(truthy(&v_t_84))) {
                v_port_85 = adapters::port("immutable.update", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("allOf"), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_67, vec![v_value.clone()], "")], "tmpSchema.update")?;
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_85.clone()).map(|_| V::Null)?;
            } else {
                v_port_86 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("const"), v_value.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_86.clone()).map(|_| V::Null)?;
            }
        } else if truthy(&{ let t = { let t = { let t = { let t = { let t = { let t = { let t = V::Bool(strict_eq(&v_key, &crate::lit!("allOf"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("not"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("if"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("then"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("else"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("dependentSchemas"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("$defs"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("definitions"))) } }) {
        } else if truthy(&V::Bool(strict_eq(&v_key, &crate::lit!("anyOf")))) {
            v_port_87 = adapters::port("immutable.List", &[], "List")?;
            v_port_88 = adapters::port("immutable.get", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("anyOf"), v_port_87.clone()], "tmpSchema.get")?;
            v_baseAnyOf = v_port_88.clone();
            if truthy(&V::Bool(strict_eq(&v_key, &crate::lit!("anyOf")))) {
                v_t_90 = v_value.clone();
            } else {
                v_port_89 = adapters::port("immutable.List", &[], "List")?;
                v_t_90 = v_port_89.clone();
            }
            v_appliedAnyOf = v_t_90.clone();
            if truthy(&compare("gt", &member(&v_appliedAnyOf, &crate::lit!("size"))?, &n(0.0_f64))?) {
                if truthy(&compare("gt", &member(&v_baseAnyOf, &crate::lit!("size"))?, &n(0.0_f64))?) {
                    v_port_91 = adapters::port("immutable.OrderedMap", &[obj(vec![("anyOf", v_baseAnyOf.clone())])], "OrderedMap")?;
                    v_port_92 = adapters::port("immutable.OrderedMap", &[obj(vec![("anyOf", v_appliedAnyOf.clone())])], "OrderedMap")?;
                    v_port_93 = adapters::port("immutable.List", &[arr(vec![v_port_91.clone(), v_port_92.clone()])], "List")?;
                    v_port_94 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("anyOf"), v_port_93.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_94.clone()).map(|_| V::Null)?;
                } else {
                    v_port_95 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("anyOf"), v_appliedAnyOf.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_95.clone()).map(|_| V::Null)?;
                }
            }
        } else if truthy(&V::Bool(strict_eq(&v_key, &crate::lit!("oneOf")))) {
            v_port_96 = adapters::port("immutable.List", &[], "List")?;
            v_port_97 = adapters::port("immutable.get", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("oneOf"), v_port_96.clone()], "tmpSchema.get")?;
            v_baseOneOf = v_port_97.clone();
            if truthy(&V::Bool(strict_eq(&v_key, &crate::lit!("oneOf")))) {
                v_t_99 = v_value.clone();
            } else {
                v_port_98 = adapters::port("immutable.List", &[], "List")?;
                v_t_99 = v_port_98.clone();
            }
            v_appliedOneOf = v_t_99.clone();
            if truthy(&compare("gt", &member(&v_appliedOneOf, &crate::lit!("size"))?, &n(0.0_f64))?) {
                if truthy(&compare("gt", &member(&v_baseOneOf, &crate::lit!("size"))?, &n(0.0_f64))?) {
                    v_port_100 = adapters::port("immutable.OrderedMap", &[obj(vec![("oneOf", v_baseOneOf.clone())])], "OrderedMap")?;
                    v_port_101 = adapters::port("immutable.OrderedMap", &[obj(vec![("oneOf", v_appliedOneOf.clone())])], "OrderedMap")?;
                    v_port_102 = adapters::port("immutable.List", &[arr(vec![v_port_100.clone(), v_port_101.clone()])], "List")?;
                    v_port_103 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("oneOf"), v_port_102.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_103.clone()).map(|_| V::Null)?;
                } else {
                    v_port_104 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, crate::lit!("oneOf"), v_appliedOneOf.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_104.clone()).map(|_| V::Null)?;
                }
            }
        } else if truthy(&V::Bool(strict_eq(&v_key, &crate::lit!("$ref")))) {
        } else {
            v_port_105 = adapters::port("immutable.has", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, v_key.clone()], "tmpSchema.has")?;
            v_t_108 = v_port_105.clone();
            if truthy(&V::Bool(truthy(&v_t_108))) {
                v_port_106 = adapters::port("immutable.get", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, v_key.clone()], "tmpSchema.get")?;
                v_port_107 = adapters::port("immutable.Map.isMap", &[v_port_106.clone()], "Map.isMap")?;
                v_t_108 = v_port_107.clone();
            }
            v_t_110 = v_t_108.clone();
            if truthy(&V::Bool(truthy(&v_t_110))) {
                v_port_109 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
                v_t_110 = v_port_109.clone();
            }
            if truthy(&V::Bool(truthy(&v_t_110))) {
                v_port_111 = adapters::port("immutable.get", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, v_key.clone()], "tmpSchema.get")?;
                v_port_112 = adapters::port("immutable.mergeDeep", &[v_port_111.clone(), v_value.clone()], "")?;
                v_port_113 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, v_key.clone(), v_port_112.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_113.clone()).map(|_| V::Null)?;
            } else {
                v_port_114 = adapters::port("immutable.set", &[member(&v_scope_1, &crate::lit!("tmpSchema"))?, v_key.clone(), v_value.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_114.clone()).map(|_| V::Null)?;
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidatorPlugin_validatorPlugin_value_lambda_27 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:380#ValidatorPlugin_validatorPlugin_value_lambda_27
pub fn p_ValidatorPlugin_validatorPlugin_value_lambda_27(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_ownKey: V = V::Undef;
    let mut v_opt_5: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_result: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_applicableSchema: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    let mut v_errors: V = V::Undef;
    if truthy(&not(&V::Bool(truthy(&member(v_props, &crate::lit!("validate"))?)))) {
        return Ok(obj(vec![]));
    } else {
        if truthy(&{ let t = V::Bool(strict_eq(&member(v_props, &crate::lit!("storeKeys"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(v_props, &crate::lit!("storeKeys"))?) } }) {
            v_opt_2 = V::Undef;
        } else {
            v_port_1 = adapters::port("immutable.last", &[member(v_props, &crate::lit!("storeKeys"))?], "props.storeKeys?.last")?;
            v_opt_2 = v_port_1.clone();
        }
        v_ownKey = v_opt_2.clone();
        if truthy(&{ let t = V::Bool(strict_eq(&member(v_props, &crate::lit!("storeKeys"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(v_props, &crate::lit!("storeKeys"))?) } }) {
            v_opt_5 = V::Undef;
        } else {
            v_port_4 = adapters::port("immutable.toArray", &[member(v_props, &crate::lit!("storeKeys"))?], "props.storeKeys?.toArray")?;
            v_opt_5 = v_port_4.clone();
        }
        v_called_3 = method_call(v_props, &crate::lit!("validate"), &[member(v_props, &crate::lit!("schema"))?, member(v_props, &crate::lit!("value"))?, obj(vec![("instanceLocation", (if truthy(&V::Bool(truthy(&v_opt_5))) { v_opt_5.clone() } else { arr(vec![]) })), ("keywordLocation", arr(vec![])), ("instanceKey", v_ownKey.clone()), ("parentSchema", member(v_props, &crate::lit!("parentSchema"))?), ("resource", member(v_props, &crate::lit!("resource"))?)])], false, false, "props.validate")?;
        v_result = v_called_3.clone();
        v_t_6 = member(&v_result, &crate::lit!("applied"))?;
        v_port_7 = adapters::port("js.items", &[(if truthy(&V::Bool(truthy(&v_t_6))) { v_t_6.clone() } else { arr(vec![]) })], "")?;
        v_r_8 = traced("ValidatorPlugin_mergeSchemas", &[member(v_props, &crate::lit!("schema"))?].into_iter().chain(spread(&v_port_7)).collect::<Vec<V>>(), p_ValidatorPlugin_mergeSchemas)?;
        v_applicableSchema = v_r_8.clone();
        if truthy(&V::Bool(truthy(&member(&v_result, &crate::lit!("valid"))?))) {
            return Ok(obj(vec![("valid", V::Bool(true)), ("schema", v_applicableSchema.clone())]));
        } else {
            v_r_9 = traced("createMap_createOrdered", &[member(&v_result, &crate::lit!("errors"))?], p_createMap_createOrdered)?;
            v_errors = v_r_9.clone();
            return Ok(obj(vec![("valid", V::Bool(false)), ("errors", v_errors.clone()), ("schema", v_applicableSchema.clone())]));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// findDuplicates (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:18#findDuplicates
pub fn p_ArrayValidator_findDuplicates(bound: &[V], args: &[V]) -> R {
    let v_arr = args.get(0).unwrap_or(&V::Undef);
    let v_isEqual = args.get(1).unwrap_or(&V::Undef);
    let mut v_scope_1: V = V::Undef;
    let mut v_arrInterop: V = V::Undef;
    let mut v_seen: V = V::Undef;
    let mut v_i_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_val: V = V::Undef;
    let mut v_acc_5: V = V::Undef;
    let mut v_i_4: V = V::Undef;
    let mut v_entry: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_existing: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_acc_11: V = V::Undef;
    let mut v_i_10: V = V::Undef;
    v_scope_1 = obj(vec![]);
    v_arrInterop = (if truthy(&V::Bool(strict_eq(&kind_of(v_arr), &crate::lit!("list")))) { obj(vec![("size", length_of(v_arr)), ("get", proc_value(p_ArrayValidator_findDuplicates_lambda_68, vec![(*v_arr).clone()], "get"))]) } else { (*v_arr).clone() });
    v_seen = arr(vec![]);
    v_i_2 = n(0.0_f64);
    while truthy(&V::Bool(true)) {
        if truthy(&not(&compare("lt", &v_i_2, &member(&v_arrInterop, &crate::lit!("size"))?)?)) {
        } else {
            v_port_3 = adapters::port("immutable.get", &[v_arrInterop.clone(), v_i_2.clone()], "arrInterop.get")?;
            v_val = v_port_3.clone();
            if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_seen), &crate::lit!("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_seen, &crate::lit!("find"))?), &crate::lit!("function")))) } else { t } }) {
            } else {
                v_acc_5 = V::Null;
                v_i_4 = n(1.0_f64);
                while truthy(&compare("le", &v_i_4, &count(&coalesce(&v_seen, &arr(vec![])))?)?) {
                    v_entry = at(&v_seen, &v_i_4)?;
                    v_called_7 = call_text(v_isEqual, &[member(&v_entry, &crate::lit!("value"))?, v_val.clone()], "isEqual")?;
                    if truthy(&V::Bool(truthy(&v_called_7))) {
                        v_acc_5 = v_entry.clone();
                    } else {
                        v_i_4 = add(&v_i_4, &n(1.0_f64))?;
                        continue;
                    }
                    break;
                }
                v_existing = v_acc_5.clone();
                if truthy(&V::Bool(truthy(&v_existing))) {
                    v_port_8 = adapters::port("immutable.push", &[member(&v_existing, &crate::lit!("indexes"))?, v_i_2.clone()], "existing.indexes.push")?;
                } else {
                    v_called_9 = method_call(&v_seen, &crate::lit!("push"), &[obj(vec![("value", v_val.clone()), ("indexes", arr(vec![v_i_2.clone()]))])], false, false, "seen.push")?;
                }
                v_i_2 = increment(&to_numeric(&v_i_2)?)?;
                continue;
            }
            v_port_6 = adapters::port("js.new.TypeError", &[crate::lit!("seen.find is not a function")], "seen.find")?;
            return Err(v_port_6.clone());
        }
        break;
    }
    if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_seen), &crate::lit!("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_seen, &crate::lit!("filter"))?), &crate::lit!("function")))) } else { t } }) {
        v_port_12 = adapters::port("js.new.TypeError", &[crate::lit!("seen.filter is not a function")], "seen.filter")?;
        return Err(v_port_12.clone());
    } else {
        v_acc_11 = arr(vec![]);
        v_i_10 = n(1.0_f64);
        while truthy(&compare("le", &v_i_10, &count(&coalesce(&v_seen, &arr(vec![])))?)?) {
            v_entry = at(&v_seen, &v_i_10)?;
            if truthy(&compare("gt", &member(&member(&v_entry, &crate::lit!("indexes"))?, &crate::lit!("length"))?, &n(1.0_f64))?) {
                v_acc_11 = append(&v_acc_11, &[v_entry.clone()])?;
            }
            v_i_10 = add(&v_i_10, &n(1.0_f64))?;
        }
        return Ok(v_acc_11.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// normalizeArraySchema (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:120#normalizeArraySchema
pub fn p_ArrayValidator_normalizeArraySchema(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_itemsTmp: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_prefixItemsTmp: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_additionalItemsTmp: V = V::Undef;
    let mut v_prefixItems: V = V::Undef;
    let mut v_items: V = V::Undef;
    let mut v_additionalItemsAllowed: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("items")], "schema.get")?;
    v_itemsTmp = v_port_1.clone();
    v_port_2 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("prefixItems")], "schema.get")?;
    v_prefixItemsTmp = v_port_2.clone();
    v_port_3 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("additionalItems")], "schema.get")?;
    v_additionalItemsTmp = v_port_3.clone();
    v_prefixItems = V::Undef;
    v_items = V::Undef;
    v_additionalItemsAllowed = V::Bool(true);
    v_t_5 = not(&is_undefined(&v_prefixItemsTmp));
    if truthy(&v_t_5) {
        v_port_4 = adapters::port("immutable.List.isList", &[v_prefixItemsTmp.clone()], "List.isList")?;
        v_t_5 = v_port_4.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_5))) {
        v_prefixItems = v_prefixItemsTmp.clone();
        if truthy(&V::Bool(strict_eq(&v_itemsTmp, &V::Bool(false)))) {
            v_additionalItemsAllowed = V::Bool(false);
        } else if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_itemsTmp), &crate::lit!("object"))); if truthy(&t) { V::Bool(!strict_eq(&v_itemsTmp, &V::Null)) } else { t } }) {
            v_items = v_itemsTmp.clone();
        }
    } else {
        v_port_6 = adapters::port("immutable.List.isList", &[v_itemsTmp.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_6))) {
            v_prefixItems = v_itemsTmp.clone();
            if truthy(&V::Bool(strict_eq(&v_additionalItemsTmp, &V::Bool(false)))) {
                v_additionalItemsAllowed = V::Bool(false);
            } else if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_additionalItemsTmp), &crate::lit!("object"))); if truthy(&t) { V::Bool(!strict_eq(&v_additionalItemsTmp, &V::Null)) } else { t } }) {
                v_items = v_additionalItemsTmp.clone();
            }
        } else if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_itemsTmp), &crate::lit!("object"))); if truthy(&t) { V::Bool(!strict_eq(&v_itemsTmp, &V::Null)) } else { t } }) {
            v_items = v_itemsTmp.clone();
        } else if truthy(&V::Bool(strict_eq(&v_itemsTmp, &V::Bool(false)))) {
            v_additionalItemsAllowed = V::Bool(false);
        }
    }
    return Ok(obj(vec![("prefixItems", v_prefixItems.clone()), ("items", v_items.clone()), ("additionalItemsAllowed", v_additionalItemsAllowed.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ArrayValidator_arrayItemsValidator_value_lambda_28 (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:266#ArrayValidator_arrayItemsValidator_value_lambda_28
pub fn p_ArrayValidator_arrayItemsValidator_value_lambda_28(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.List.isList", &[(*v_value).clone()], "List.isList")?;
    if truthy(&not(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_port_1))) { v_port_1.clone() } else { V::Bool(strict_eq(&kind_of(v_value), &crate::lit!("list"))) }))))) {
        return Ok(V::Undef);
    } else {
        if truthy(&V::Bool(truthy(&member(v_params, &crate::lit!("recursive"))?))) {
            v_r_2 = traced("ArrayValidator_validateItems", &[(*v_schema).clone(), (*v_value).clone(), (*v_params).clone()], p_ArrayValidator_validateItems)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_2), &crate::lit!("error")))) {
                return Ok(v_r_2.clone());
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ArrayValidator_arrayContainsValidator_value_lambda_29 (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:286#ArrayValidator_arrayContainsValidator_value_lambda_29
pub fn p_ArrayValidator_arrayContainsValidator_value_lambda_29(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.some", &[arr(vec![crate::lit!("contains"), crate::lit!("minContains"), crate::lit!("maxContains")]), proc_value(p_ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_69, vec![(*v_schema).clone()], "")], "")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1)))) {
        return Ok(V::Undef);
    } else {
        v_r_2 = traced("ArrayValidator_validateContains", &[(*v_schema).clone(), (*v_value).clone(), (*v_params).clone()], p_ArrayValidator_validateContains)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_2), &crate::lit!("error")))) {
            return Ok(v_r_2.clone());
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ArrayValidator_arrayUniqueValidator_value_lambda_30 (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:298#ArrayValidator_arrayUniqueValidator_value_lambda_30
pub fn p_ArrayValidator_arrayUniqueValidator_value_lambda_30(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[(*v_schema).clone(), crate::lit!("uniqueItems")], "schema.has")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1)))) {
        return Ok(V::Undef);
    } else {
        v_r_2 = traced("ArrayValidator_validateUniqueItems", &[(*v_schema).clone(), (*v_value).clone(), (*v_params).clone()], p_ArrayValidator_validateUniqueItems)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_2), &crate::lit!("error")))) {
            return Ok(v_r_2.clone());
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// EmailValidator_emailValidator_value_lambda_31 (packages/json-schema/src/Validators/EmailValidator/EmailValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/EmailValidator/EmailValidator.ts:22#EmailValidator_emailValidator_value_lambda_31
pub fn p_EmailValidator_emailValidator_value_lambda_31(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_called_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    v_called_1 = method_call(v_schema, &crate::lit!("get"), &[crate::lit!("format")], false, false, "schema.get")?;
    if truthy(&V::Bool(!strict_eq(&v_called_1, &crate::lit!("email")))) {
        return Ok(V::Undef);
    } else {
        v_r_2 = traced("EmailValidator_validateEmail", &[(*v_value).clone()], p_EmailValidator_validateEmail)?;
        if truthy(&not(&V::Bool(truthy(&v_r_2)))) {
            v_port_4 = adapters::port("js.items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
            v_r_5 = traced("toPointer_toPointer", &[concatenate(&[v_port_4.clone(), arr(vec![crate::lit!("format")])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_5), &crate::lit!("error")))) {
                return Ok(v_r_5.clone());
            } else {
                v_r_6 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_6), &crate::lit!("error")))) {
                    return Ok(v_r_6.clone());
                } else {
                    v_called_3 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("email-invalid")), ("keywordLocation", v_r_5.clone()), ("instanceLocation", v_r_6.clone())])], false, false, "params.output.addError")?;
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getScale (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MultipleOfValidator/MultipleOfValidator.ts:3#getScale
pub fn p_MultipleOfValidator_getScale(bound: &[V], args: &[V]) -> R {
    let v_n = args.get(0).unwrap_or(&V::Undef);
    let mut v_s: V = V::Undef;
    v_s = member(&split(&to_text(v_n)?, &crate::lit!("\\."))?, &n(1.0_f64))?;
    return Ok((if truthy(&V::Bool(truthy(&v_s))) { arith("pow", &n(10.0_f64), &member(&v_s, &crate::lit!("length"))?)? } else { n(1.0_f64) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ObjectValidator_validateObject_lambda_32 (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:22#ObjectValidator_validateObject_lambda_32
pub fn p_ObjectValidator_validateObject_lambda_32(bound: &[V], args: &[V]) -> R {
    let mut v_key = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schemaProperties = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_opt_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&v_schemaProperties, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schemaProperties) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_port_1 = adapters::port("immutable.indexOf", &[v_schemaProperties.clone(), v_key.clone()], "schemaProperties?.indexOf")?;
        v_opt_2 = v_port_1.clone();
    }
    if truthy(&V::Bool(strict_eq(&v_opt_2, &n(-1.0_f64)))) {
        let _ = put(&v_scope_1, &crate::lit!("hasAdditional"), V::Bool(true)).map(|_| V::Null)?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ObjectValidator_validateObject_lambda_33 (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:38#ObjectValidator_validateObject_lambda_33
pub fn p_ObjectValidator_validateObject_lambda_33(bound: &[V], args: &[V]) -> R {
    let mut v_key = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_params = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_propertyNames = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_port_2 = adapters::port("immutable.set", &[v_propertyNames.clone(), crate::lit!("type"), crate::lit!("string")], "propertyNames.set")?;
    v_port_3 = adapters::port("js.items", &[member(&v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
    v_called_1 = method_call(&v_params, &crate::lit!("validate"), &[v_port_2.clone(), v_key.clone(), merge_maps(&arr(vec![v_params.clone(), obj(vec![("keywordLocation", concatenate(&[v_port_3.clone(), arr(vec![crate::lit!("propertyNames")])]))])]))?], false, false, "params.validate")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ObjectValidator_validateObject_lambda_34 (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:51#ObjectValidator_validateObject_lambda_34
pub fn p_ObjectValidator_validateObject_lambda_34(bound: &[V], args: &[V]) -> R {
    let mut v_subSchema = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_key = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_isRealObject = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_params = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_schema = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_val: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_obj_10: V = V::Undef;
    let mut v_was_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    if truthy(&{ let t = not(&V::Bool(truthy(&v_subSchema))); if truthy(&t) { t } else { not(&V::Bool(strict_eq(&type_of(&v_key), &crate::lit!("string")))) } }) {
        return Ok(V::Undef);
    } else {
        if truthy(&V::Bool(truthy(&v_isRealObject))) {
            v_port_1 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "ImmutableMap.isMap")?;
            v_t_3 = v_port_1.clone();
            if truthy(&not(&V::Bool(truthy(&v_t_3)))) {
                v_port_2 = adapters::port("immutable.Record.isRecord", &[v_value.clone()], "Record.isRecord")?;
                v_t_3 = v_port_2.clone();
            }
            if truthy(&V::Bool(truthy(&v_t_3))) {
                v_port_4 = adapters::port("immutable.get", &[v_value.clone(), v_key.clone()], "value.get")?;
                v_t_5 = v_port_4.clone();
            } else {
                v_t_5 = member(&v_value, &v_key)?;
            }
            v_t_6 = v_t_5.clone();
        } else {
            v_t_6 = V::Undef;
        }
        v_val = v_t_6.clone();
        v_port_8 = adapters::port("js.items", &[member(&v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
        v_port_9 = adapters::port("js.items", &[member(&v_params, &crate::lit!("instanceLocation"))?], "params.instanceLocation")?;
        v_called_7 = method_call(&v_params, &crate::lit!("validate"), &[v_subSchema.clone(), v_val.clone(), merge_maps(&arr(vec![v_params.clone(), obj(vec![("parentSchema", v_schema.clone()), ("keywordLocation", concatenate(&[v_port_8.clone(), arr(vec![crate::lit!("properties"), v_key.clone()])])), ("instanceLocation", concatenate(&[v_port_9.clone(), arr(vec![v_key.clone()])])), ("instanceKey", v_key.clone()), ("context", obj(vec![]))])]))?], false, false, "params.validate")?;
        v_obj_10 = member(&v_params, &crate::lit!("context"))?;
        v_was_11 = member(&v_obj_10, &crate::lit!("evaluatedProperties"))?;
        if truthy(&not(&V::Bool(truthy(&v_was_11)))) {
            v_port_12 = adapters::port("js.new.Map", &[], "")?;
            v_was_11 = v_port_12.clone();
            let _ = put(&v_obj_10, &crate::lit!("evaluatedProperties"), v_was_11.clone()).map(|_| V::Null)?;
        }
        v_port_13 = adapters::port("immutable.has", &[member(&member(&v_params, &crate::lit!("context"))?, &crate::lit!("evaluatedProperties"))?, v_key.clone()], "params.context.evaluatedProperties.has")?;
        if truthy(&not(&V::Bool(truthy(&v_port_13)))) {
            v_port_14 = adapters::port("immutable.set", &[member(&member(&v_params, &crate::lit!("context"))?, &crate::lit!("evaluatedProperties"))?, v_key.clone(), arr(vec![])], "params.context.evaluatedProperties.set")?;
        }
        v_port_15 = adapters::port("immutable.get", &[member(&member(&v_params, &crate::lit!("context"))?, &crate::lit!("evaluatedProperties"))?, v_key.clone()], "params.context.evaluatedProperties.get")?;
        v_port_16 = adapters::port("immutable.push", &[v_port_15.clone(), v_subSchema.clone()], "")?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ObjectValidator_validateObject_lambda_35 (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:83#ObjectValidator_validateObject_lambda_35
pub fn p_ObjectValidator_validateObject_lambda_35(bound: &[V], args: &[V]) -> R {
    let mut v_subSchema = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_key = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_params = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_obj_1: V = V::Undef;
    let mut v_was_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    if truthy(&not(&V::Bool(strict_eq(&type_of(&v_key), &crate::lit!("string"))))) {
        return Ok(V::Undef);
    } else {
        v_obj_1 = member(&v_params, &crate::lit!("context"))?;
        v_was_2 = member(&v_obj_1, &crate::lit!("evaluatedProperties"))?;
        if truthy(&not(&V::Bool(truthy(&v_was_2)))) {
            v_port_3 = adapters::port("js.new.Map", &[], "")?;
            v_was_2 = v_port_3.clone();
            let _ = put(&v_obj_1, &crate::lit!("evaluatedProperties"), v_was_2.clone()).map(|_| V::Null)?;
        }
        v_port_4 = adapters::port("immutable.has", &[member(&member(&v_params, &crate::lit!("context"))?, &crate::lit!("evaluatedProperties"))?, v_key.clone()], "params.context.evaluatedProperties.has")?;
        if truthy(&not(&V::Bool(truthy(&v_port_4)))) {
            v_port_5 = adapters::port("immutable.set", &[member(&member(&v_params, &crate::lit!("context"))?, &crate::lit!("evaluatedProperties"))?, v_key.clone(), arr(vec![])], "params.context.evaluatedProperties.set")?;
        }
        v_port_6 = adapters::port("immutable.get", &[member(&member(&v_params, &crate::lit!("context"))?, &crate::lit!("evaluatedProperties"))?, v_key.clone()], "params.context.evaluatedProperties.get")?;
        v_port_7 = adapters::port("immutable.push", &[v_port_6.clone(), v_subSchema.clone()], "")?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ObjectValidator_objectValidator_value_lambda_36 (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:97#ObjectValidator_objectValidator_value_lambda_36
pub fn p_ObjectValidator_objectValidator_value_lambda_36(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_r_1: V = V::Undef;
    if truthy(&not(&V::Bool(truthy(v_schema)))) {
        return Ok(V::Undef);
    } else {
        v_r_1 = traced("ObjectValidator_validateObject", &[(*v_schema).clone(), (*v_value).clone(), (*v_params).clone()], p_ObjectValidator_validateObject)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_1), &crate::lit!("error")))) {
            return Ok(v_r_1.clone());
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// OneOfValidator_validateOneOf_lambda_37 (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/OneOfValidator/OneOfValidator.ts:34#OneOfValidator_validateOneOf_lambda_37
pub fn p_OneOfValidator_validateOneOf_lambda_37(bound: &[V], args: &[V]) -> R {
    let mut v_err = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_output = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_output, &crate::lit!("addError"), &[v_err.clone()], false, false, "output.addError")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// OneOfValidator_oneOfValidator_value_lambda_38 (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/OneOfValidator/OneOfValidator.ts:51#OneOfValidator_oneOfValidator_value_lambda_38
pub fn p_OneOfValidator_oneOfValidator_value_lambda_38(bound: &[V], args: &[V]) -> R {
    let v_schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_opt_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_oneOfSchemas: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(v_schema) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_port_1 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("oneOf")], "schema?.get")?;
        v_opt_2 = v_port_1.clone();
    }
    v_oneOfSchemas = v_opt_2.clone();
    if truthy(&not(&V::Bool(truthy(&v_oneOfSchemas)))) {
        return Ok(V::Undef);
    } else {
        v_r_3 = traced("OneOfValidator_validateOneOf", &[v_oneOfSchemas.clone(), (*v_value).clone(), merge_maps(&arr(vec![(*v_params).clone(), obj(vec![("recursive", V::Bool(true))])]))?], p_OneOfValidator_validateOneOf)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_3), &crate::lit!("error")))) {
            return Ok(v_r_3.clone());
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// RequiredValidator_requiredValidator_value_lambda_39 (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/RequiredValidator/RequiredValidator.ts:30#RequiredValidator_requiredValidator_value_lambda_39
pub fn p_RequiredValidator_requiredValidator_value_lambda_39(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_parentSchema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_opt_9: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_requiredList: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_ownKey: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_r_16: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("parentSchema"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("parentSchema"))?;
    v_parentSchema = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_7.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_parentSchema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_parentSchema) } }) {
        v_opt_9 = V::Undef;
    } else {
        v_port_8 = adapters::port("immutable.get", &[v_parentSchema.clone(), crate::lit!("required")], "parentSchema?.get")?;
        v_opt_9 = v_port_8.clone();
    }
    v_requiredList = v_opt_9.clone();
    v_t_11 = { let t = not(&V::Bool(truthy(&v_schema))); if truthy(&t) { t } else { not(&V::Bool(truthy(&v_requiredList))) } };
    if truthy(&not(&v_t_11)) {
        v_port_10 = adapters::port("immutable.List.isList", &[v_requiredList.clone()], "List.isList")?;
        v_t_11 = not(&V::Bool(truthy(&v_port_10)));
    }
    if truthy(&{ let t = V::Bool(truthy(&v_t_11)); if truthy(&t) { t } else { not(&V::Bool(truthy(&v_storeKeys))) } }) {
        return Ok(obj(vec![("required", V::Bool(false))]));
    } else {
        v_port_12 = adapters::port("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?;
        v_ownKey = v_port_12.clone();
        v_t_14 = not(&V::Bool(strict_eq(&type_of(&v_ownKey), &crate::lit!("string"))));
        if truthy(&not(&v_t_14)) {
            v_port_13 = adapters::port("immutable.contains", &[v_requiredList.clone(), v_ownKey.clone()], "requiredList.contains")?;
            v_t_14 = not(&V::Bool(truthy(&v_port_13)));
        }
        if truthy(&V::Bool(truthy(&v_t_14))) {
            return Ok(obj(vec![("required", V::Bool(false))]));
        } else {
            v_port_15 = adapters::port("immutable.get", &[v_schema.clone(), crate::lit!("type")], "schema.get")?;
            v_type = v_port_15.clone();
            v_r_16 = traced("RequiredValidator_checkValueExists", &[v_type.clone(), v_value.clone()], p_RequiredValidator_checkValueExists)?;
            if truthy(&not(&V::Bool(truthy(&v_r_16)))) {
                v_valid = V::Bool(false);
                v_t_18 = v_errors.clone();
                if truthy(&not(&V::Bool(truthy(&v_t_18)))) {
                    v_port_17 = adapters::port("immutable.List", &[arr(vec![])], "List")?;
                    v_t_18 = v_port_17.clone();
                }
                v_port_19 = adapters::port("immutable.Map", &[obj(vec![("error", crate::lit!("required-not-set"))])], "Map")?;
                v_port_20 = adapters::port("immutable.push", &[v_t_18.clone(), v_port_19.clone()], "")?;
                v_errors = v_port_20.clone();
            }
            return Ok(obj(vec![("errors", v_errors.clone()), ("valid", v_valid.clone()), ("required", V::Bool(true))]));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40 (packages/json-schema/src/Validators/RequiredValidatorLegacy/RequiredValidatorLegacy.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/RequiredValidatorLegacy/RequiredValidatorLegacy.ts:10#RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40
pub fn p_RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40(bound: &[V], args: &[V]) -> R {
    let v__schema = args.get(0).unwrap_or(&V::Undef);
    let v_value = args.get(1).unwrap_or(&V::Undef);
    let v_params = args.get(2).unwrap_or(&V::Undef);
    let mut v_opt_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_requiredList: V = V::Undef;
    let mut v_ownKey: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&member(v_params, &crate::lit!("parentSchema"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(v_params, &crate::lit!("parentSchema"))?) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_port_1 = adapters::port("immutable.get", &[member(v_params, &crate::lit!("parentSchema"))?, crate::lit!("required")], "params.parentSchema?.get")?;
        v_opt_2 = v_port_1.clone();
    }
    v_requiredList = v_opt_2.clone();
    if truthy(&{ let t = not(&V::Bool(truthy(&v_requiredList))); if truthy(&t) { t } else { not(&V::Bool(strict_eq(&type_of(&member(v_params, &crate::lit!("instanceKey"))?), &crate::lit!("string")))) } }) {
        return Ok(V::Undef);
    } else {
        v_ownKey = member(v_params, &crate::lit!("instanceKey"))?;
        v_port_3 = adapters::port("immutable.includes", &[v_requiredList.clone(), v_ownKey.clone()], "requiredList.includes")?;
        if truthy(&not(&V::Bool(truthy(&v_port_3)))) {
            return Ok(V::Undef);
        } else {
            if truthy(&{ let t = { let t = is_undefined(v_value); if truthy(&t) { t } else { V::Bool(strict_eq(v_value, &crate::lit!(""))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(v_value, &V::Bool(false))) } }) {
                v_called_4 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[crate::lit!("required-not-set")], false, false, "params.output.addError")?;
            }
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TypeValidator_validateType_lambda_41 (packages/json-schema/src/Validators/TypeValidator/TypeValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/TypeValidator/TypeValidator.ts:12#TypeValidator_validateType_lambda_41
pub fn p_TypeValidator_validateType_lambda_41(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let v_type = args.get(1).unwrap_or(&V::Undef);
    return Ok(V::Bool(strict_eq(&type_of(v_value), v_type)));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TypeValidator_validateTypes_lambda_42 (packages/json-schema/src/Validators/TypeValidator/TypeValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/TypeValidator/TypeValidator.ts:55#TypeValidator_validateTypes_lambda_42
pub fn p_TypeValidator_validateTypes_lambda_42(bound: &[V], args: &[V]) -> R {
    let mut v_c = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_t = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_value = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_t_2: V = V::Undef;
    let mut v_r_1: V = V::Undef;
    v_t_2 = v_c.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_2)))) {
        v_r_1 = traced("TypeValidator_validateType", &[v_value.clone(), v_t.clone()], p_TypeValidator_validateType)?;
        v_t_2 = v_r_1.clone();
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validate (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/tests/mocks/ValidatorState.mock.ts:6#validate (made once)
pub fn p_ValidatorState_mock_validate_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ValidatorState_mock_validate_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ValidatorState_mock_validate_value"))?);
    } else {
        v_value_1 = p_ValidatorState_mock_validator_value(&[], &[])?;
        let _ = put(&v_app, &crate::lit!("ValidatorState_mock_validate_value"), member(&v_value_1, &crate::lit!("validate"))?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ValidatorState_mock_validate_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortPlugin_SortPlugin_value_lambda_3_lambda_51 (packages/json-schema/src/SortPlugin/SortPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/SortPlugin/SortPlugin.ts:11#SortPlugin_SortPlugin_value_lambda_3_lambda_51
pub fn p_SortPlugin_SortPlugin_value_lambda_3_lambda_51(bound: &[V], args: &[V]) -> R {
    let mut v_k = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_sortOrder = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.includes", &[v_sortOrder.clone(), v_k.clone()], "sortOrder.includes")?;
    return Ok(not(&V::Bool(truthy(&v_port_1))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortPlugin_SortPlugin_value_lambda_3_lambda_52 (packages/json-schema/src/SortPlugin/SortPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/SortPlugin/SortPlugin.ts:15#SortPlugin_SortPlugin_value_lambda_3_lambda_52
pub fn p_SortPlugin_SortPlugin_value_lambda_3_lambda_52(bound: &[V], args: &[V]) -> R {
    let mut v_key = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_keys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.includes", &[v_keys.clone(), v_key.clone()], "keys.includes")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortPlugin_SortPlugin_value_lambda_3_lambda_53 (packages/json-schema/src/SortPlugin/SortPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/SortPlugin/SortPlugin.ts:18#SortPlugin_SortPlugin_value_lambda_3_lambda_53
pub fn p_SortPlugin_SortPlugin_value_lambda_3_lambda_53(bound: &[V], args: &[V]) -> R {
    let mut v_properties = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_key = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("properties"), v_key.clone()])], "schema.getIn")?;
    v_port_2 = adapters::port("immutable.set", &[v_properties.clone(), v_key.clone(), v_port_1.clone()], "properties.set")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_11_lambda_54 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:173#StandardValidators_standardValidators_value_lambda_11_lambda_54
pub fn p_StandardValidators_standardValidators_value_lambda_11_lambda_54(bound: &[V], args: &[V]) -> R {
    let mut v_keyword = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[v_schema.clone(), v_keyword.clone()], "schema.has")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_12_lambda_55 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:183#StandardValidators_standardValidators_value_lambda_12_lambda_55
pub fn p_StandardValidators_standardValidators_value_lambda_12_lambda_55(bound: &[V], args: &[V]) -> R {
    let mut v_keyword = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[v_schema.clone(), v_keyword.clone()], "schema.has")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_13_lambda_56 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:193#StandardValidators_standardValidators_value_lambda_13_lambda_56
pub fn p_StandardValidators_standardValidators_value_lambda_13_lambda_56(bound: &[V], args: &[V]) -> R {
    let mut v_keyword = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[v_schema.clone(), v_keyword.clone()], "schema.has")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_14_lambda_57 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:203#StandardValidators_standardValidators_value_lambda_14_lambda_57
pub fn p_StandardValidators_standardValidators_value_lambda_14_lambda_57(bound: &[V], args: &[V]) -> R {
    let mut v_keyword = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[v_schema.clone(), v_keyword.clone()], "schema.has")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_15_lambda_58 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:235#StandardValidators_standardValidators_value_lambda_15_lambda_58
pub fn p_StandardValidators_standardValidators_value_lambda_15_lambda_58(bound: &[V], args: &[V]) -> R {
    let mut v_requiredKey = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_params = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[v_value.clone(), v_requiredKey.clone()], "value.has")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1)))) {
        v_port_3 = adapters::port("js.items", &[member(&v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
        v_r_4 = traced("toPointer_toPointer", &[concatenate(&[v_port_3.clone(), arr(vec![crate::lit!("required")])])], p_toPointer_toPointer)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_4), &crate::lit!("error")))) {
            return Ok(v_r_4.clone());
        } else {
            v_r_5 = traced("toPointer_toPointer", &[member(&v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_5), &crate::lit!("error")))) {
                return Ok(v_r_5.clone());
            } else {
                v_called_2 = method_call(&member(&v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("required-not-set")), ("keywordLocation", v_r_4.clone()), ("instanceLocation", v_r_5.clone()), ("context", obj(vec![("requiredKey", v_requiredKey.clone())]))])], false, false, "params.output.addError")?;
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_15_lambda_59 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:246#StandardValidators_standardValidators_value_lambda_15_lambda_59
pub fn p_StandardValidators_standardValidators_value_lambda_15_lambda_59(bound: &[V], args: &[V]) -> R {
    let mut v_requiredKey = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_params = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_port_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    if truthy(&not(&has_own(&v_value, &v_requiredKey)?)) {
        v_port_2 = adapters::port("js.items", &[member(&v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
        v_r_3 = traced("toPointer_toPointer", &[concatenate(&[v_port_2.clone(), arr(vec![crate::lit!("required")])])], p_toPointer_toPointer)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_3), &crate::lit!("error")))) {
            return Ok(v_r_3.clone());
        } else {
            v_r_4 = traced("toPointer_toPointer", &[member(&v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_4), &crate::lit!("error")))) {
                return Ok(v_r_4.clone());
            } else {
                v_called_1 = method_call(&member(&v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("required-not-set")), ("keywordLocation", v_r_3.clone()), ("instanceLocation", v_r_4.clone()), ("context", obj(vec![("requiredKey", v_requiredKey.clone())]))])], false, false, "params.output.addError")?;
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_15_lambda_60 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:257#StandardValidators_standardValidators_value_lambda_15_lambda_60
pub fn p_StandardValidators_standardValidators_value_lambda_15_lambda_60(bound: &[V], args: &[V]) -> R {
    let mut v_requiredKey = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_params = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_port_2 = adapters::port("js.items", &[member(&v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
    v_r_3 = traced("toPointer_toPointer", &[concatenate(&[v_port_2.clone(), arr(vec![crate::lit!("required")])])], p_toPointer_toPointer)?;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_3), &crate::lit!("error")))) {
        return Ok(v_r_3.clone());
    } else {
        v_r_4 = traced("toPointer_toPointer", &[member(&v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_4), &crate::lit!("error")))) {
            return Ok(v_r_4.clone());
        } else {
            v_called_1 = method_call(&member(&v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("required-not-set")), ("keywordLocation", v_r_3.clone()), ("instanceLocation", v_r_4.clone()), ("context", obj(vec![("requiredKey", v_requiredKey.clone())]))])], false, false, "params.output.addError")?;
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_16_lambda_61 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:276#StandardValidators_standardValidators_value_lambda_16_lambda_61
pub fn p_StandardValidators_standardValidators_value_lambda_16_lambda_61(bound: &[V], args: &[V]) -> R {
    let mut v_result = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_params = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    let mut v_keys: V = V::Undef;
    let mut v_opt_2: V = V::Undef;
    let mut v_evaluatedProperties: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_key: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    v_port_1 = adapters::port("immutable.keys", &[v_value.clone()], "value.keys")?;
    v_keys = v_port_1.clone();
    v_opt_2 = member(&v_result, &crate::lit!("context"))?;
    v_evaluatedProperties = (if truthy(&{ let t = V::Bool(strict_eq(&v_opt_2, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_2) } }) { V::Undef } else { member(&v_opt_2, &crate::lit!("evaluatedProperties"))? });
    if truthy(&not(&V::Bool(truthy(&v_evaluatedProperties)))) {
        v_port_4 = adapters::port("js.Array.from", &[v_keys.clone()], "Array.from")?;
        v_called_3 = method_call(&member(&v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("unevaluated-property")), ("context", obj(vec![("keys", v_port_4.clone())]))])], false, false, "params.output.addError")?;
        return Ok(V::Undef);
    } else {
        v_port_5 = adapters::port("js.iterator", &[v_keys.clone()], "keys")?;
        while truthy(&V::Bool(true)) {
            v_port_6 = adapters::port("js.next", &[v_port_5.clone()], "")?;
            if truthy(&member(&v_port_6, &crate::lit!("done"))?) {
            } else {
                v_key = member(&v_port_6, &crate::lit!("value"))?;
                v_port_7 = adapters::port("immutable.has", &[v_evaluatedProperties.clone(), v_key.clone()], "evaluatedProperties.has")?;
                if truthy(&not(&V::Bool(truthy(&v_port_7)))) {
                    v_called_8 = method_call(&member(&v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("unevaluated-property")), ("context", obj(vec![("key", v_key.clone())]))])], false, false, "params.output.addError")?;
                } else {
                    continue;
                }
            }
            break;
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_19_lambda_62 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:432#StandardValidators_standardValidators_value_lambda_19_lambda_62
pub fn p_StandardValidators_standardValidators_value_lambda_19_lambda_62(bound: &[V], args: &[V]) -> R {
    let mut v_err = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_output = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_output, &crate::lit!("addError"), &[v_err.clone()], false, false, "output.addError")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_20_lambda_63 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:456#StandardValidators_standardValidators_value_lambda_20_lambda_63
pub fn p_StandardValidators_standardValidators_value_lambda_20_lambda_63(bound: &[V], args: &[V]) -> R {
    let mut v_key = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_dependencies = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_dependentSchemas = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_dependentRequired = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_value = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_applied = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 4) };
    let mut v_params = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 5) };
    let mut v_port_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_key_dependencies: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_key_dependentSchemas: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_key_dependentRequired: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_called_11: V = V::Undef;
    let mut v_result: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_called_16: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    if truthy(&V::Bool(truthy(&v_dependencies))) {
        v_port_1 = adapters::port("immutable.get", &[v_dependencies.clone(), v_key.clone()], "dependencies.get")?;
        v_t_2 = v_port_1.clone();
    } else {
        v_t_2 = V::Undef;
    }
    v_key_dependencies = v_t_2.clone();
    if truthy(&V::Bool(truthy(&v_dependentSchemas))) {
        v_port_3 = adapters::port("immutable.get", &[v_dependentSchemas.clone(), v_key.clone()], "dependentSchemas.get")?;
        v_t_5 = v_port_3.clone();
    } else {
        v_port_4 = adapters::port("immutable.Map.isMap", &[v_key_dependencies.clone()], "Map.isMap")?;
        v_t_5 = (if truthy(&V::Bool(truthy(&v_port_4))) { v_key_dependencies.clone() } else { V::Undef });
    }
    v_key_dependentSchemas = v_t_5.clone();
    if truthy(&V::Bool(truthy(&v_dependentRequired))) {
        v_port_6 = adapters::port("immutable.get", &[v_dependentRequired.clone(), v_key.clone()], "dependentRequired.get")?;
        v_t_8 = v_port_6.clone();
    } else {
        v_port_7 = adapters::port("immutable.List.isList", &[v_key_dependencies.clone()], "List.isList")?;
        v_t_8 = (if truthy(&V::Bool(truthy(&v_port_7))) { v_key_dependencies.clone() } else { V::Undef });
    }
    v_key_dependentRequired = v_t_8.clone();
    v_port_9 = adapters::port("immutable.get", &[v_value.clone(), v_key.clone()], "value.get")?;
    if truthy(&not(&is_undefined(&v_port_9))) {
        if truthy(&V::Bool(truthy(&v_key_dependentSchemas))) {
            v_called_10 = method_call(&v_applied, &crate::lit!("push"), &[v_key_dependentSchemas.clone()], false, false, "applied.push")?;
            v_port_12 = adapters::port("js.items", &[member(&v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
            v_called_11 = method_call(&v_params, &crate::lit!("validate"), &[v_key_dependentSchemas.clone(), v_value.clone(), merge_maps(&arr(vec![v_params.clone(), obj(vec![("keywordLocation", concatenate(&[v_port_12.clone(), arr(vec![crate::lit!("dependentRequired")])])), ("instanceLocation", arr(vec![])), ("instanceKey", V::Undef), ("parentSchema", V::Undef)])]))?], false, false, "params.validate")?;
            v_result = v_called_11.clone();
            v_t_14 = member(&v_result, &crate::lit!("applied"))?;
            v_port_15 = adapters::port("js.items", &[(if truthy(&V::Bool(truthy(&v_t_14))) { v_t_14.clone() } else { arr(vec![]) })], "")?;
            v_called_13 = method_call(&v_applied, &crate::lit!("push"), &spread(&v_port_15), false, false, "applied.push")?;
        }
        if truthy(&V::Bool(truthy(&v_key_dependentRequired))) {
            v_port_17 = adapters::port("immutable.Map", &[obj(vec![("required", v_key_dependentRequired.clone())])], "Map")?;
            v_called_16 = method_call(&v_applied, &crate::lit!("push"), &[v_port_17.clone()], false, false, "applied.push")?;
            v_port_18 = adapters::port("immutable.forEach", &[v_key_dependentRequired.clone(), proc_value(p_StandardValidators_standardValidators_value_lambda_20_lambda_63_lambda_75, vec![v_value.clone(), v_params.clone(), v_key.clone()], "")], "key_dependentRequired.forEach")?;
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// registerToJSON (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:246#registerToJSON
pub fn p_Validator_registerToJSON(bound: &[V], args: &[V]) -> R {
    let v_register = args.get(0).unwrap_or(&V::Undef);
    let v_validators = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_3: V = V::Undef;
    let mut v_acc_2: V = V::Undef;
    let mut v_i_1: V = V::Undef;
    let mut v_v: V = V::Undef;
    let mut v_validatorFns: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(v_validators), &crate::lit!("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(v_validators, &crate::lit!("map"))?), &crate::lit!("function")))) } else { t } }) {
        v_port_3 = adapters::port("js.new.TypeError", &[crate::lit!("validators.map is not a function")], "validators.map")?;
        return Err(v_port_3.clone());
    } else {
        v_acc_2 = arr(vec![]);
        v_i_1 = n(1.0_f64);
        while truthy(&compare("le", &v_i_1, &count(&coalesce(v_validators, &arr(vec![])))?)?) {
            v_v = at(v_validators, &v_i_1)?;
            v_acc_2 = append(&v_acc_2, &[member(&v_v, &crate::lit!("validate"))?])?;
            v_i_1 = add(&v_i_1, &n(1.0_f64))?;
        }
        v_validatorFns = v_acc_2.clone();
        v_r_4 = p_Validator_serializeValidatorsArray(&[], &[v_validatorFns.clone()])?;
        v_r_5 = p_Validator_mapToObject(&[], &[member(v_register, &crate::lit!("valueHandlers"))?, v_r_4.clone()])?;
        v_r_6 = p_Validator_serializeValidatorsArray(&[], &[v_validatorFns.clone()])?;
        v_called_7 = call_text(&v_r_6, &[member(v_register, &crate::lit!("handlers"))?], "r_6")?;
        return Ok(obj(vec![("valueHandlers", v_r_5.clone()), ("handlers", v_called_7.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getLCM (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:37#getLCM
pub fn p_ValidatorPlugin_getLCM(bound: &[V], args: &[V]) -> R {
    let v_a = args.get(0).unwrap_or(&V::Undef);
    let v_b = args.get(1).unwrap_or(&V::Undef);
    let mut v_left_2: V = V::Undef;
    let mut v_r_1: V = V::Undef;
    v_left_2 = arith("mul", v_a, v_b)?;
    v_r_1 = p_ValidatorPlugin_getGCD(&[], &[(*v_a).clone(), (*v_b).clone()])?;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_1), &crate::lit!("error")))) {
        return Ok(v_r_1.clone());
    } else {
        return Ok((match (&v_left_2, &v_r_1,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) / (*scalar_1))), _ => arith("div", &v_left_2, &v_r_1)? }));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// findMax (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:8#findMax
pub fn p_ValidatorPlugin_findMax(bound: &[V], args: &[V]) -> R {
    let v_currentVal = args.get(0).unwrap_or(&V::Undef);
    let v_newVal = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&type_of(v_newVal), &crate::lit!("number")))) {
        if truthy(&V::Bool(strict_eq(&type_of(v_currentVal), &crate::lit!("number")))) {
            v_port_1 = adapters::port("js.Math.max", &[(*v_currentVal).clone(), (*v_newVal).clone()], "Math.max")?;
            v_t_2 = v_port_1.clone();
        } else {
            v_t_2 = (*v_newVal).clone();
        }
        return Ok(v_t_2.clone());
    } else {
        return Ok((*v_currentVal).clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// findMin (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:16#findMin
pub fn p_ValidatorPlugin_findMin(bound: &[V], args: &[V]) -> R {
    let v_currentVal = args.get(0).unwrap_or(&V::Undef);
    let v_newVal = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&type_of(v_newVal), &crate::lit!("number")))) {
        if truthy(&V::Bool(strict_eq(&type_of(v_currentVal), &crate::lit!("number")))) {
            v_port_1 = adapters::port("js.Math.min", &[(*v_currentVal).clone(), (*v_newVal).clone()], "Math.min")?;
            v_t_2 = v_port_1.clone();
        } else {
            v_t_2 = (*v_newVal).clone();
        }
        return Ok(v_t_2.clone());
    } else {
        return Ok((*v_currentVal).clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidatorPlugin_mergeSchemas_lambda_26_lambda_64 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:197#ValidatorPlugin_mergeSchemas_lambda_26_lambda_64
pub fn p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_64(bound: &[V], args: &[V]) -> R {
    let mut v_subSchema = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_propKey = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_scope_2 = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[member(&v_scope_2, &crate::lit!("newProperties"))?, v_propKey.clone()], "newProperties.has")?;
    if truthy(&V::Bool(truthy(&v_port_1))) {
        v_port_2 = adapters::port("immutable.updateIn", &[member(&v_scope_2, &crate::lit!("newProperties"))?, arr(vec![v_propKey.clone(), crate::lit!("allOf")]), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_64_lambda_76, vec![v_subSchema.clone()], "")], "newProperties.updateIn")?;
        let _ = put(&v_scope_2, &crate::lit!("newProperties"), v_port_2.clone()).map(|_| V::Null)?;
    } else {
        v_port_3 = adapters::port("immutable.set", &[member(&v_scope_2, &crate::lit!("newProperties"))?, v_propKey.clone(), v_subSchema.clone()], "newProperties.set")?;
        let _ = put(&v_scope_2, &crate::lit!("newProperties"), v_port_3.clone()).map(|_| V::Null)?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidatorPlugin_mergeSchemas_lambda_26_lambda_65 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:217#ValidatorPlugin_mergeSchemas_lambda_26_lambda_65
pub fn p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_65(bound: &[V], args: &[V]) -> R {
    let mut v_subSchema = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_pattern = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_scope_2 = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[member(&v_scope_2, &crate::lit!("newPatterns"))?, v_pattern.clone()], "newPatterns.has")?;
    if truthy(&V::Bool(truthy(&v_port_1))) {
        v_port_2 = adapters::port("immutable.updateIn", &[member(&v_scope_2, &crate::lit!("newPatterns"))?, arr(vec![v_pattern.clone(), crate::lit!("allOf")]), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_65_lambda_77, vec![v_subSchema.clone()], "")], "newPatterns.updateIn")?;
        let _ = put(&v_scope_2, &crate::lit!("newPatterns"), v_port_2.clone()).map(|_| V::Null)?;
    } else {
        v_port_3 = adapters::port("immutable.set", &[member(&v_scope_2, &crate::lit!("newPatterns"))?, v_pattern.clone(), v_subSchema.clone()], "newPatterns.set")?;
        let _ = put(&v_scope_2, &crate::lit!("newPatterns"), v_port_3.clone()).map(|_| V::Null)?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidatorPlugin_mergeSchemas_lambda_26_lambda_66 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:238#ValidatorPlugin_mergeSchemas_lambda_26_lambda_66
pub fn p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_66(bound: &[V], args: &[V]) -> R {
    let mut v_baseItem = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_idx = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_value = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_appliedItem: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_value.clone(), v_idx.clone()], "value.get")?;
    v_appliedItem = v_port_1.clone();
    if truthy(&V::Bool(truthy(&v_appliedItem))) {
        v_port_2 = adapters::port("immutable.List", &[arr(vec![v_baseItem.clone(), v_appliedItem.clone()])], "List")?;
        v_port_3 = adapters::port("immutable.OrderedMap", &[obj(vec![("allOf", v_port_2.clone())])], "OrderedMap")?;
        v_t_4 = v_port_3.clone();
    } else {
        v_t_4 = v_baseItem.clone();
    }
    return Ok(v_t_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidatorPlugin_mergeSchemas_lambda_26_lambda_67 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:280#ValidatorPlugin_mergeSchemas_lambda_26_lambda_67
pub fn p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_67(bound: &[V], args: &[V]) -> R {
    let mut v_allOf = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    if truthy(&is_undefined(&v_allOf)) {
        v_port_1 = adapters::port("immutable.List", &[], "List")?;
        v_allOf = v_port_1.clone();
    }
    v_port_2 = adapters::port("immutable.OrderedMap", &[obj(vec![("const", v_value.clone())])], "OrderedMap")?;
    v_port_3 = adapters::port("immutable.push", &[v_allOf.clone(), v_port_2.clone()], "allOf.push")?;
    return Ok(v_port_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ArrayValidator_findDuplicates_lambda_68 (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:26#ArrayValidator_findDuplicates_lambda_68
pub fn p_ArrayValidator_findDuplicates_lambda_68(bound: &[V], args: &[V]) -> R {
    let mut v_i = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_arr = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    return Ok(member(&v_arr, &v_i)?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_69 (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:289#ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_69
pub fn p_ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_69(bound: &[V], args: &[V]) -> R {
    let mut v_keyword = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[v_schema.clone(), v_keyword.clone()], "schema.has")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/tests/mocks/ValidatorState.mock.ts:5#validator (made once)
pub fn p_ValidatorState_mock_validator_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ValidatorState_mock_validator_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ValidatorState_mock_validator_value"))?);
    } else {
        v_value_1 = p_StandardValidators_standardValidators_value(&[], &[])?;
        v_r_2 = traced("Validator_Validator", &[v_value_1.clone()], p_Validator_Validator)?;
        let _ = put(&v_app, &crate::lit!("ValidatorState_mock_validator_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ValidatorState_mock_validator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_20_lambda_63_lambda_75 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:491#StandardValidators_standardValidators_value_lambda_20_lambda_63_lambda_75
pub fn p_StandardValidators_standardValidators_value_lambda_20_lambda_63_lambda_75(bound: &[V], args: &[V]) -> R {
    let mut v_req = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_params = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_key = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_value.clone(), v_req.clone()], "value.get")?;
    if truthy(&is_undefined(&v_port_1)) {
        v_port_3 = adapters::port("js.items", &[member(&v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
        v_r_4 = traced("toPointer_toPointer", &[concatenate(&[v_port_3.clone(), arr(vec![crate::lit!("dependentRequired"), v_key.clone()])])], p_toPointer_toPointer)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_4), &crate::lit!("error")))) {
            return Ok(v_r_4.clone());
        } else {
            v_r_5 = traced("toPointer_toPointer", &[member(&v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_5), &crate::lit!("error")))) {
                return Ok(v_r_5.clone());
            } else {
                v_called_2 = method_call(&member(&v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj(vec![("error", crate::lit!("required-not-set")), ("keywordLocation", v_r_4.clone()), ("instanceLocation", v_r_5.clone())])], false, false, "params.output.addError")?;
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// mapToObject (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:229#mapToObject
pub fn p_Validator_mapToObject(bound: &[V], args: &[V]) -> R {
    let v_map = args.get(0).unwrap_or(&V::Undef);
    let v_valueConverter = args.get(1).unwrap_or(&V::Undef);
    let mut v_obj: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_item_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_done_6: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_key: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    v_obj = obj(vec![]);
    v_called_1 = method_call(v_map, &crate::lit!("entries"), &[], false, false, "map.entries")?;
    v_port_2 = adapters::port("js.iterator", &[v_called_1.clone()], "map.entries")?;
    while truthy(&V::Bool(true)) {
        v_port_3 = adapters::port("js.next", &[v_port_2.clone()], "map.entries")?;
        if truthy(&member(&v_port_3, &crate::lit!("done"))?) {
        } else {
            v_item_4 = member(&v_port_3, &crate::lit!("value"))?;
            v_port_5 = adapters::port("js.iterator", &[v_item_4.clone()], "")?;
            v_done_6 = V::Bool(false);
            v_part_7 = V::Undef;
            if truthy(&not(&v_done_6)) {
                v_port_8 = adapters::port("js.next", &[v_port_5.clone()], "")?;
                if truthy(&member(&v_port_8, &crate::lit!("done"))?) {
                    v_done_6 = V::Bool(true);
                } else {
                    v_part_7 = member(&v_port_8, &crate::lit!("value"))?;
                }
            }
            v_key = v_part_7.clone();
            v_part_9 = V::Undef;
            if truthy(&not(&v_done_6)) {
                v_port_10 = adapters::port("js.next", &[v_port_5.clone()], "")?;
                if truthy(&member(&v_port_10, &crate::lit!("done"))?) {
                    v_done_6 = V::Bool(true);
                } else {
                    v_part_9 = member(&v_port_10, &crate::lit!("value"))?;
                }
            }
            v_value = v_part_9.clone();
            if truthy(&not(&v_done_6)) {
                v_port_11 = adapters::port("js.iteratorClose", &[v_port_5.clone()], "")?;
            }
            v_port_12 = adapters::port("js.String", &[v_key.clone()], "String")?;
            v_called_13 = call_text(v_valueConverter, &[v_value.clone()], "valueConverter")?;
            let _ = put(&v_obj, &v_port_12, v_called_13.clone()).map(|_| V::Null)?;
            continue;
        }
        break;
    }
    return Ok(v_obj.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// serializeValidatorsArray (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:240#serializeValidatorsArray
pub fn p_Validator_serializeValidatorsArray(bound: &[V], args: &[V]) -> R {
    let v_validatorFns = args.get(0).unwrap_or(&V::Undef);
    return Ok(proc_value(p_Validator_serializeValidatorsArray_lambda_79, vec![(*v_validatorFns).clone()], "serializeValidatorsArray2"));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getGCD (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:33#getGCD
pub fn p_ValidatorPlugin_getGCD(bound: &[V], args: &[V]) -> R {
    let v_a = args.get(0).unwrap_or(&V::Undef);
    let v_b = args.get(1).unwrap_or(&V::Undef);
    let mut v_left_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    v_left_2 = (*v_b).clone();
    v_port_1 = adapters::port("js.BigInt", &[crate::lit!("0")], "")?;
    if truthy(&V::Bool(strict_eq(&v_left_2, &v_port_1))) {
        v_t_4 = (*v_a).clone();
    } else {
        v_r_3 = p_ValidatorPlugin_getGCD(&[], &[(*v_b).clone(), remainder(v_a, v_b)?])?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_3), &crate::lit!("error")))) {
            return Ok(v_r_3.clone());
        } else {
            v_t_4 = v_r_3.clone();
        }
    }
    return Ok(v_t_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidatorPlugin_mergeSchemas_lambda_26_lambda_64_lambda_76 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:202#ValidatorPlugin_mergeSchemas_lambda_26_lambda_64_lambda_76
pub fn p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_64_lambda_76(bound: &[V], args: &[V]) -> R {
    let mut v_allOf = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_subSchema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&is_undefined(&v_allOf)) {
        v_port_1 = adapters::port("immutable.List", &[], "List")?;
        v_allOf = v_port_1.clone();
    }
    v_port_2 = adapters::port("immutable.push", &[v_allOf.clone(), v_subSchema.clone()], "allOf.push")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidatorPlugin_mergeSchemas_lambda_26_lambda_65_lambda_77 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:222#ValidatorPlugin_mergeSchemas_lambda_26_lambda_65_lambda_77
pub fn p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_65_lambda_77(bound: &[V], args: &[V]) -> R {
    let mut v_allOf = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_subSchema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&is_undefined(&v_allOf)) {
        v_port_1 = adapters::port("immutable.List", &[], "List")?;
        v_allOf = v_port_1.clone();
    }
    v_port_2 = adapters::port("immutable.push", &[v_allOf.clone(), v_subSchema.clone()], "allOf.push")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Validator_serializeValidatorsArray_lambda_79 (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:241#Validator_serializeValidatorsArray_lambda_79
pub fn p_Validator_serializeValidatorsArray_lambda_79(bound: &[V], args: &[V]) -> R {
    let mut v_validators = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_validatorFns = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_3: V = V::Undef;
    let mut v_acc_2: V = V::Undef;
    let mut v_i_1: V = V::Undef;
    let mut v_v: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_validators), &crate::lit!("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_validators, &crate::lit!("map"))?), &crate::lit!("function")))) } else { t } }) {
        v_port_3 = adapters::port("js.new.TypeError", &[crate::lit!("validators.map is not a function")], "validators.map")?;
        return Err(v_port_3.clone());
    } else {
        v_acc_2 = arr(vec![]);
        v_i_1 = n(1.0_f64);
        while truthy(&compare("le", &v_i_1, &count(&coalesce(&v_validators, &arr(vec![])))?)?) {
            v_v = at(&v_validators, &v_i_1)?;
            v_called_4 = method_call(&v_validatorFns, &crate::lit!("indexOf"), &[v_v.clone()], false, false, "validatorFns.indexOf")?;
            v_acc_2 = append(&v_acc_2, &[add(&add(&crate::lit!("[Validator Function "), &string_of(&v_called_4)?)?, &crate::lit!("]"))?])?;
            v_i_1 = add(&v_i_1, &n(1.0_f64))?;
        }
        return Ok(v_acc_2.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "InheritKeywords_InheritKeywords" => Some((p_InheritKeywords_InheritKeywords as ProcFn, &["keywords", "should"])),
        "RequiredPlugin_requiredPlugin_value" => Some((p_RequiredPlugin_requiredPlugin_value as ProcFn, &[])),
        "SortPlugin_SortPlugin_value" => Some((p_SortPlugin_SortPlugin_value as ProcFn, &[])),
        "StandardValidators_standardValidators_value" => Some((p_StandardValidators_standardValidators_value as ProcFn, &[])),
        "getValueType_getValueType" => Some((p_getValueType_getValueType as ProcFn, &["value"])),
        "Validator_createRegister" => Some((p_Validator_createRegister as ProcFn, &["validators"])),
        "Validator_makeParams" => Some((p_Validator_makeParams as ProcFn, &[])),
        "Validator_Validator" => Some((p_Validator_Validator as ProcFn, &["validators"])),
        "ValidatorPlugin_findLeastCommonMultiple" => Some((p_ValidatorPlugin_findLeastCommonMultiple as ProcFn, &["values"])),
        "ValidatorPlugin_mergeSchemas" => Some((p_ValidatorPlugin_mergeSchemas as ProcFn, &["baseSchema", "appliedSchemas"])),
        "ValidatorPlugin_validatorPlugin_value" => Some((p_ValidatorPlugin_validatorPlugin_value as ProcFn, &[])),
        "ArrayValidator_ERROR_DUPLICATE_ITEMS_value" => Some((p_ArrayValidator_ERROR_DUPLICATE_ITEMS_value as ProcFn, &[])),
        "ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value" => Some((p_ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value as ProcFn, &[])),
        "ArrayValidator_ERROR_MIN_CONTAINS_value" => Some((p_ArrayValidator_ERROR_MIN_CONTAINS_value as ProcFn, &[])),
        "ArrayValidator_ERROR_MAX_CONTAINS_value" => Some((p_ArrayValidator_ERROR_MAX_CONTAINS_value as ProcFn, &[])),
        "ArrayValidator_ERROR_ADDITIONAL_ITEMS_value" => Some((p_ArrayValidator_ERROR_ADDITIONAL_ITEMS_value as ProcFn, &[])),
        "ArrayValidator_validateUniqueItems" => Some((p_ArrayValidator_validateUniqueItems as ProcFn, &["schema", "value", "params"])),
        "ArrayValidator_validateItemsAgainstSchema" => Some((p_ArrayValidator_validateItemsAgainstSchema as ProcFn, &["itemsToValidate", "schemaToValidate", "params"])),
        "ArrayValidator_validateItems" => Some((p_ArrayValidator_validateItems as ProcFn, &["schema", "value", "params"])),
        "ArrayValidator_validateContains" => Some((p_ArrayValidator_validateContains as ProcFn, &["schema", "value", "params"])),
        "ArrayValidator_arrayItemsValidator_value" => Some((p_ArrayValidator_arrayItemsValidator_value as ProcFn, &[])),
        "ArrayValidator_arrayContainsValidator_value" => Some((p_ArrayValidator_arrayContainsValidator_value as ProcFn, &[])),
        "ArrayValidator_arrayUniqueValidator_value" => Some((p_ArrayValidator_arrayUniqueValidator_value as ProcFn, &[])),
        "EmailValidator_ERROR_EMAIL_INVALID_value" => Some((p_EmailValidator_ERROR_EMAIL_INVALID_value as ProcFn, &[])),
        "EmailValidator_validateEmail" => Some((p_EmailValidator_validateEmail as ProcFn, &["value"])),
        "EmailValidator_emailValidator_value" => Some((p_EmailValidator_emailValidator_value as ProcFn, &[])),
        "MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value" => Some((p_MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value as ProcFn, &[])),
        "MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value" => Some((p_MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value as ProcFn, &[])),
        "MinMaxValidatorArray_validateMinMaxArray" => Some((p_MinMaxValidatorArray_validateMinMaxArray as ProcFn, &["schema", "value", "output"])),
        "MinMaxValidatorNumber_validateMinMaxNumber" => Some((p_MinMaxValidatorNumber_validateMinMaxNumber as ProcFn, &["schema", "value", "output"])),
        "MinMaxValidatorString_validateMinMaxString" => Some((p_MinMaxValidatorString_validateMinMaxString as ProcFn, &["schema", "value", "output"])),
        "MinMaxValidatorObject_validateMinMaxObject" => Some((p_MinMaxValidatorObject_validateMinMaxObject as ProcFn, &["schema", "value", "output"])),
        "MultipleOfValidator_ERROR_MULTIPLE_OF_value" => Some((p_MultipleOfValidator_ERROR_MULTIPLE_OF_value as ProcFn, &[])),
        "MultipleOfValidator_validateMultipleOf" => Some((p_MultipleOfValidator_validateMultipleOf as ProcFn, &["multipleOf", "value"])),
        "ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value" => Some((p_ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value as ProcFn, &[])),
        "ObjectValidator_validateObject" => Some((p_ObjectValidator_validateObject as ProcFn, &["schema", "value", "params"])),
        "ObjectValidator_objectValidator_value" => Some((p_ObjectValidator_objectValidator_value as ProcFn, &[])),
        "OneOfValidator_ERROR_ONE_OF_INVALID_value" => Some((p_OneOfValidator_ERROR_ONE_OF_INVALID_value as ProcFn, &[])),
        "OneOfValidator_validateOneOf" => Some((p_OneOfValidator_validateOneOf as ProcFn, &["oneOfSchemas", "value", "params"])),
        "OneOfValidator_oneOfValidator_value" => Some((p_OneOfValidator_oneOfValidator_value as ProcFn, &[])),
        "PatternValidator_ERROR_PATTERN_value" => Some((p_PatternValidator_ERROR_PATTERN_value as ProcFn, &[])),
        "PatternValidator_validatePattern" => Some((p_PatternValidator_validatePattern as ProcFn, &["value", "pattern"])),
        "RequiredValidator_ERROR_NOT_SET_value" => Some((p_RequiredValidator_ERROR_NOT_SET_value as ProcFn, &[])),
        "RequiredValidator_checkValueExists" => Some((p_RequiredValidator_checkValueExists as ProcFn, &["type", "value"])),
        "RequiredValidator_requiredValidator_value" => Some((p_RequiredValidator_requiredValidator_value as ProcFn, &[])),
        "RequiredValidatorLegacy_requiredValidatorLegacy_value" => Some((p_RequiredValidatorLegacy_requiredValidatorLegacy_value as ProcFn, &[])),
        "TypeValidator_ERROR_WRONG_TYPE_value" => Some((p_TypeValidator_ERROR_WRONG_TYPE_value as ProcFn, &[])),
        "TypeValidator_validateType" => Some((p_TypeValidator_validateType as ProcFn, &["value", "type"])),
        "TypeValidator_validateTypes" => Some((p_TypeValidator_validateTypes as ProcFn, &["value", "type"])),
        "valueValidatorConst_ERROR_CONST_MISMATCH_value" => Some((p_valueValidatorConst_ERROR_CONST_MISMATCH_value as ProcFn, &[])),
        "valueValidatorConst_validateConst" => Some((p_valueValidatorConst_validateConst as ProcFn, &["_const", "value"])),
        "valueValidatorEnum_ERROR_ENUM_MISMATCH_value" => Some((p_valueValidatorEnum_ERROR_ENUM_MISMATCH_value as ProcFn, &[])),
        "valueValidatorEnum_validateEnum" => Some((p_valueValidatorEnum_validateEnum as ProcFn, &["_enum", "value"])),
        "ValidatorState_mock_newMockStateNested" => Some((p_ValidatorState_mock_newMockStateNested as ProcFn, &[])),
        "ValidatorState_mock_newMockState" => Some((p_ValidatorState_mock_newMockState as ProcFn, &[])),
        "InheritKeywords_InheritKeywords_lambda_1" => Some((p_InheritKeywords_InheritKeywords_lambda_1 as ProcFn, &["props", "should", "keywords"])),
        "RequiredPlugin_requiredPlugin_value_lambda_2" => Some((p_RequiredPlugin_requiredPlugin_value_lambda_2 as ProcFn, &["arg_0"])),
        "SortPlugin_SortPlugin_value_lambda_3" => Some((p_SortPlugin_SortPlugin_value_lambda_3 as ProcFn, &["arg_0"])),
        "StandardValidators_standardValidators_value_lambda_4" => Some((p_StandardValidators_standardValidators_value_lambda_4 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_5" => Some((p_StandardValidators_standardValidators_value_lambda_5 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_6" => Some((p_StandardValidators_standardValidators_value_lambda_6 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_7" => Some((p_StandardValidators_standardValidators_value_lambda_7 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_8" => Some((p_StandardValidators_standardValidators_value_lambda_8 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_9" => Some((p_StandardValidators_standardValidators_value_lambda_9 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_10" => Some((p_StandardValidators_standardValidators_value_lambda_10 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_11" => Some((p_StandardValidators_standardValidators_value_lambda_11 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_12" => Some((p_StandardValidators_standardValidators_value_lambda_12 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_13" => Some((p_StandardValidators_standardValidators_value_lambda_13 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_14" => Some((p_StandardValidators_standardValidators_value_lambda_14 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_15" => Some((p_StandardValidators_standardValidators_value_lambda_15 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_16" => Some((p_StandardValidators_standardValidators_value_lambda_16 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_17" => Some((p_StandardValidators_standardValidators_value_lambda_17 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_18" => Some((p_StandardValidators_standardValidators_value_lambda_18 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_19" => Some((p_StandardValidators_standardValidators_value_lambda_19 as ProcFn, &["schema", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_20" => Some((p_StandardValidators_standardValidators_value_lambda_20 as ProcFn, &["schema", "value", "params"])),
        "getValueType_jsonTypes_value" => Some((p_getValueType_jsonTypes_value as ProcFn, &[])),
        "Validator_deduplicateByLast" => Some((p_Validator_deduplicateByLast as ProcFn, &["array"])),
        "Validator_createRegister_lambda_21" => Some((p_Validator_createRegister_lambda_21 as ProcFn, &["register", "validators"])),
        "Validator_createRegister_lambda_22" => Some((p_Validator_createRegister_lambda_22 as ProcFn, &["type", "register", "validator"])),
        "Validator_Validator_lambda_23" => Some((p_Validator_Validator_lambda_23 as ProcFn, &["schema", "value", "params", "register", "validators", "scope_1"])),
        "Validator_Validator_lambda_24" => Some((p_Validator_Validator_lambda_24 as ProcFn, &["schema", "value", "params", "scope_1"])),
        "ValidatorPlugin_isFiniteNumber" => Some((p_ValidatorPlugin_isFiniteNumber as ProcFn, &["n"])),
        "ValidatorPlugin_getScale" => Some((p_ValidatorPlugin_getScale as ProcFn, &["n"])),
        "ValidatorPlugin_findLeastCommonMultiple_lambda_25" => Some((p_ValidatorPlugin_findLeastCommonMultiple_lambda_25 as ProcFn, &["a", "b"])),
        "ValidatorPlugin_mergeSchemas_lambda_26" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26 as ProcFn, &["value", "key", "scope_1"])),
        "ValidatorPlugin_validatorPlugin_value_lambda_27" => Some((p_ValidatorPlugin_validatorPlugin_value_lambda_27 as ProcFn, &["props"])),
        "ArrayValidator_findDuplicates" => Some((p_ArrayValidator_findDuplicates as ProcFn, &["arr", "isEqual"])),
        "ArrayValidator_normalizeArraySchema" => Some((p_ArrayValidator_normalizeArraySchema as ProcFn, &["schema"])),
        "ArrayValidator_arrayItemsValidator_value_lambda_28" => Some((p_ArrayValidator_arrayItemsValidator_value_lambda_28 as ProcFn, &["schema", "value", "params"])),
        "ArrayValidator_arrayContainsValidator_value_lambda_29" => Some((p_ArrayValidator_arrayContainsValidator_value_lambda_29 as ProcFn, &["schema", "value", "params"])),
        "ArrayValidator_arrayUniqueValidator_value_lambda_30" => Some((p_ArrayValidator_arrayUniqueValidator_value_lambda_30 as ProcFn, &["schema", "value", "params"])),
        "EmailValidator_emailValidator_value_lambda_31" => Some((p_EmailValidator_emailValidator_value_lambda_31 as ProcFn, &["schema", "value", "params"])),
        "MultipleOfValidator_getScale" => Some((p_MultipleOfValidator_getScale as ProcFn, &["n"])),
        "ObjectValidator_validateObject_lambda_32" => Some((p_ObjectValidator_validateObject_lambda_32 as ProcFn, &["key", "schemaProperties", "scope_1"])),
        "ObjectValidator_validateObject_lambda_33" => Some((p_ObjectValidator_validateObject_lambda_33 as ProcFn, &["key", "params", "propertyNames"])),
        "ObjectValidator_validateObject_lambda_34" => Some((p_ObjectValidator_validateObject_lambda_34 as ProcFn, &["subSchema", "key", "isRealObject", "value", "params", "schema"])),
        "ObjectValidator_validateObject_lambda_35" => Some((p_ObjectValidator_validateObject_lambda_35 as ProcFn, &["subSchema", "key", "params"])),
        "ObjectValidator_objectValidator_value_lambda_36" => Some((p_ObjectValidator_objectValidator_value_lambda_36 as ProcFn, &["schema", "value", "params"])),
        "OneOfValidator_validateOneOf_lambda_37" => Some((p_OneOfValidator_validateOneOf_lambda_37 as ProcFn, &["err", "output"])),
        "OneOfValidator_oneOfValidator_value_lambda_38" => Some((p_OneOfValidator_oneOfValidator_value_lambda_38 as ProcFn, &["schema", "value", "params"])),
        "RequiredValidator_requiredValidator_value_lambda_39" => Some((p_RequiredValidator_requiredValidator_value_lambda_39 as ProcFn, &["arg_0"])),
        "RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40" => Some((p_RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40 as ProcFn, &["_schema", "value", "params"])),
        "TypeValidator_validateType_lambda_41" => Some((p_TypeValidator_validateType_lambda_41 as ProcFn, &["value", "type"])),
        "TypeValidator_validateTypes_lambda_42" => Some((p_TypeValidator_validateTypes_lambda_42 as ProcFn, &["c", "t", "value"])),
        "ValidatorState_mock_validate_value" => Some((p_ValidatorState_mock_validate_value as ProcFn, &[])),
        "SortPlugin_SortPlugin_value_lambda_3_lambda_51" => Some((p_SortPlugin_SortPlugin_value_lambda_3_lambda_51 as ProcFn, &["k", "sortOrder"])),
        "SortPlugin_SortPlugin_value_lambda_3_lambda_52" => Some((p_SortPlugin_SortPlugin_value_lambda_3_lambda_52 as ProcFn, &["key", "keys"])),
        "SortPlugin_SortPlugin_value_lambda_3_lambda_53" => Some((p_SortPlugin_SortPlugin_value_lambda_3_lambda_53 as ProcFn, &["properties", "key", "schema"])),
        "StandardValidators_standardValidators_value_lambda_11_lambda_54" => Some((p_StandardValidators_standardValidators_value_lambda_11_lambda_54 as ProcFn, &["keyword", "schema"])),
        "StandardValidators_standardValidators_value_lambda_12_lambda_55" => Some((p_StandardValidators_standardValidators_value_lambda_12_lambda_55 as ProcFn, &["keyword", "schema"])),
        "StandardValidators_standardValidators_value_lambda_13_lambda_56" => Some((p_StandardValidators_standardValidators_value_lambda_13_lambda_56 as ProcFn, &["keyword", "schema"])),
        "StandardValidators_standardValidators_value_lambda_14_lambda_57" => Some((p_StandardValidators_standardValidators_value_lambda_14_lambda_57 as ProcFn, &["keyword", "schema"])),
        "StandardValidators_standardValidators_value_lambda_15_lambda_58" => Some((p_StandardValidators_standardValidators_value_lambda_15_lambda_58 as ProcFn, &["requiredKey", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_15_lambda_59" => Some((p_StandardValidators_standardValidators_value_lambda_15_lambda_59 as ProcFn, &["requiredKey", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_15_lambda_60" => Some((p_StandardValidators_standardValidators_value_lambda_15_lambda_60 as ProcFn, &["requiredKey", "params"])),
        "StandardValidators_standardValidators_value_lambda_16_lambda_61" => Some((p_StandardValidators_standardValidators_value_lambda_16_lambda_61 as ProcFn, &["result", "value", "params"])),
        "StandardValidators_standardValidators_value_lambda_19_lambda_62" => Some((p_StandardValidators_standardValidators_value_lambda_19_lambda_62 as ProcFn, &["err", "output"])),
        "StandardValidators_standardValidators_value_lambda_20_lambda_63" => Some((p_StandardValidators_standardValidators_value_lambda_20_lambda_63 as ProcFn, &["key", "dependencies", "dependentSchemas", "dependentRequired", "value", "applied", "params"])),
        "Validator_registerToJSON" => Some((p_Validator_registerToJSON as ProcFn, &["register", "validators"])),
        "ValidatorPlugin_getLCM" => Some((p_ValidatorPlugin_getLCM as ProcFn, &["a", "b"])),
        "ValidatorPlugin_findMax" => Some((p_ValidatorPlugin_findMax as ProcFn, &["currentVal", "newVal"])),
        "ValidatorPlugin_findMin" => Some((p_ValidatorPlugin_findMin as ProcFn, &["currentVal", "newVal"])),
        "ValidatorPlugin_mergeSchemas_lambda_26_lambda_64" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_64 as ProcFn, &["subSchema", "propKey", "scope_2"])),
        "ValidatorPlugin_mergeSchemas_lambda_26_lambda_65" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_65 as ProcFn, &["subSchema", "pattern", "scope_2"])),
        "ValidatorPlugin_mergeSchemas_lambda_26_lambda_66" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_66 as ProcFn, &["baseItem", "idx", "value"])),
        "ValidatorPlugin_mergeSchemas_lambda_26_lambda_67" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_67 as ProcFn, &["allOf", "value"])),
        "ArrayValidator_findDuplicates_lambda_68" => Some((p_ArrayValidator_findDuplicates_lambda_68 as ProcFn, &["i", "arr"])),
        "ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_69" => Some((p_ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_69 as ProcFn, &["keyword", "schema"])),
        "ValidatorState_mock_validator_value" => Some((p_ValidatorState_mock_validator_value as ProcFn, &[])),
        "StandardValidators_standardValidators_value_lambda_20_lambda_63_lambda_75" => Some((p_StandardValidators_standardValidators_value_lambda_20_lambda_63_lambda_75 as ProcFn, &["req", "value", "params", "key"])),
        "Validator_mapToObject" => Some((p_Validator_mapToObject as ProcFn, &["map", "valueConverter"])),
        "Validator_serializeValidatorsArray" => Some((p_Validator_serializeValidatorsArray as ProcFn, &["validatorFns"])),
        "ValidatorPlugin_getGCD" => Some((p_ValidatorPlugin_getGCD as ProcFn, &["a", "b"])),
        "ValidatorPlugin_mergeSchemas_lambda_26_lambda_64_lambda_76" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_64_lambda_76 as ProcFn, &["allOf", "subSchema"])),
        "ValidatorPlugin_mergeSchemas_lambda_26_lambda_65_lambda_77" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_65_lambda_77 as ProcFn, &["allOf", "subSchema"])),
        "Validator_serializeValidatorsArray_lambda_79" => Some((p_Validator_serializeValidatorsArray_lambda_79 as ProcFn, &["validators", "validatorFns"])),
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
