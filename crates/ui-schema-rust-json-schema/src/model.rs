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
    return Ok(obj_lit(vec![("handle", proc_value(p_InheritKeywords_InheritKeywords_lambda_1, vec![(*v_should).clone(), (*v_keywords).clone()], "handle"))]));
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
        let _ = put(&v_app, &crate::lit!("RequiredPlugin_requiredPlugin_value"), obj_lit(vec![("handle", export_value(p_RequiredPlugin_requiredPlugin_value_lambda_2, "handle", "RequiredPlugin_requiredPlugin_value_lambda_2"))])).map(|_| V::Null)?;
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
        let _ = put(&v_app, &crate::lit!("SortPlugin_SortPlugin_value"), obj_lit(vec![("handle", export_value(p_SortPlugin_SortPlugin_value_lambda_3, "handle", "SortPlugin_SortPlugin_value_lambda_3"))])).map(|_| V::Null)?;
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
        v_item_6 = obj_lit(vec![("id", crate::lit!("ref")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_4, "validate", "StandardValidators_standardValidators_value_lambda_4"))]);
        v_item_7 = obj_lit(vec![("id", crate::lit!("type")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_5, "validate", "StandardValidators_standardValidators_value_lambda_5"))]);
        v_item_8 = obj_lit(vec![("validate", export_value(p_StandardValidators_standardValidators_value_lambda_6, "validate", "StandardValidators_standardValidators_value_lambda_6"))]);
        v_item_9 = obj_lit(vec![("types", arr(vec![crate::lit!("string")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_7, "validate", "StandardValidators_standardValidators_value_lambda_7"))]);
        v_item_10 = obj_lit(vec![("validate", export_value(p_StandardValidators_standardValidators_value_lambda_8, "validate", "StandardValidators_standardValidators_value_lambda_8"))]);
        v_item_11 = obj_lit(vec![("validate", export_value(p_StandardValidators_standardValidators_value_lambda_9, "validate", "StandardValidators_standardValidators_value_lambda_9"))]);
        v_item_12 = obj_lit(vec![("types", arr(vec![crate::lit!("number")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_10, "validate", "StandardValidators_standardValidators_value_lambda_10"))]);
        v_item_13 = obj_lit(vec![("types", arr(vec![crate::lit!("string")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_11, "validate", "StandardValidators_standardValidators_value_lambda_11"))]);
        v_item_14 = obj_lit(vec![("types", arr(vec![crate::lit!("number")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_12, "validate", "StandardValidators_standardValidators_value_lambda_12"))]);
        v_item_15 = obj_lit(vec![("types", arr(vec![crate::lit!("array")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_13, "validate", "StandardValidators_standardValidators_value_lambda_13"))]);
        v_item_16 = obj_lit(vec![("types", arr(vec![crate::lit!("object")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_14, "validate", "StandardValidators_standardValidators_value_lambda_14"))]);
        v_item_17 = obj_lit(vec![("id", crate::lit!("required")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_15, "validate", "StandardValidators_standardValidators_value_lambda_15"))]);
        v_item_18 = obj_lit(vec![("id", crate::lit!("unevaluatedProperties")), ("types", arr(vec![crate::lit!("object")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_16, "validate", "StandardValidators_standardValidators_value_lambda_16"))]);
        v_item_19 = obj_lit(vec![("id", crate::lit!("if")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_17, "validate", "StandardValidators_standardValidators_value_lambda_17"))]);
        v_item_20 = obj_lit(vec![("id", crate::lit!("allOf")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_18, "validate", "StandardValidators_standardValidators_value_lambda_18"))]);
        v_item_21 = obj_lit(vec![("id", crate::lit!("anyOf")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_19, "validate", "StandardValidators_standardValidators_value_lambda_19"))]);
        v_item_22 = obj_lit(vec![("id", crate::lit!("dependent")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_20, "validate", "StandardValidators_standardValidators_value_lambda_20"))]);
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
    let mut v_t_4: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_left_6: V = V::Undef;
    if (strict_eq(v_value, &V::Null)) {
        return Ok(crate::lit!("null"));
    } else {
        if (truthy(&(adapters::port("immutable.List.isList", &[(*v_value).clone()], "List.isList")?))) {
            return Ok(crate::lit!("array"));
        } else {
            v_t_4 = (adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "Map.isMap")?);
            if !(truthy(&v_t_4)) {
                v_t_4 = (adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?);
            }
            if (truthy(&v_t_4)) {
                return Ok(crate::lit!("object"));
            } else if (type_is(v_value, "object")) {
                return Ok((if (kind_is(v_value, "list")) { crate::lit!("array") } else { crate::lit!("object") }));
            } else {
                v_type = type_of(v_value);
                v_left_6 = v_type.clone();
                if truthy(&has_property(&(p_getValueType_jsonTypes_value(&[], &[])?), &v_left_6)?) {
                    return Ok(member(&(p_getValueType_jsonTypes_value(&[], &[])?), &v_type)?);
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
    let mut v_called_9: V = V::Undef;
    let late_v_register = late_cell();
    v_scope_1 = obj(vec![]);
    v_r_2 = p_Validator_deduplicateByLast(&[], &[(*v_validators).clone()])?;
    v_port_4 = adapters::port("js.new.Map", &[], "")?;
    v_method_5 = proc_value(p_Validator_createRegister_lambda_21, vec![late_cap(&v_register, &late_v_register), (*v_validators).clone()], "toJSON");
    v_register = obj_lit(vec![("valueHandlers", v_port_4.clone()), ("handlers", arr(vec![])), ("toJSON", v_method_5.clone())]);
    late_set(&late_v_register, &v_register);
    v_i_3 = n(1.0_f64);
    while truthy(&compare("le", &v_i_3, &count(&coalesce(&v_r_2, &arr(vec![])))?)?) {
        v_validator = at(&v_r_2, &v_i_3)?;
        v_ret_6 = V::Null;
        if (true) {
            if (truthy(&member_lit(&v_validator, "types")?)) {
                if ((strict_eq(&member_lit(&v_validator, "types")?, &V::Null)) || matches!(member_lit(&v_validator, "types")?, V::Undef)) {
                    v_opt_8 = V::Undef;
                } else {
                    v_opt_8 = (method_call(&member_lit(&v_validator, "types")?, &crate::lit!("forEach"), &[proc_value(p_Validator_createRegister_lambda_22, vec![v_register.clone(), v_validator.clone()], "")], true, false, "validator.types?.forEach")?);
                }
            } else {
                v_called_9 = method_call(&member_lit(&v_register, "handlers")?, &crate::lit!("push"), &[member_lit(&v_validator, "validate")?], false, false, "register.handlers.push")?;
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
    return Ok(obj_lit(vec![("instanceLocation", arr(vec![])), ("keywordLocation", arr(vec![]))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Validator (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:124#Validator
pub fn p_Validator_Validator(bound: &[V], args: &[V]) -> R {
    let v_validators = args.get(0).unwrap_or(&V::Undef);
    let mut v_scope_1: V = V::Undef;
    let mut v_register: V = V::Undef;
    let mut v_obj_3: V = V::Undef;
    let mut v_obj_4: V = V::Undef;
    v_scope_1 = obj(vec![]);
    v_register = (traced("Validator_createRegister", &[(*v_validators).clone()], p_Validator_createRegister)?);
    let _ = put(&v_scope_1, &crate::lit!("validate"), proc_value(p_Validator_Validator_lambda_23, vec![v_register.clone(), (*v_validators).clone(), v_scope_1.clone()], "validate")).map(|_| V::Null)?;
    let _ = put(&v_scope_1, &crate::lit!("validateValue"), proc_value(p_Validator_Validator_lambda_24, vec![v_scope_1.clone()], "validateValue")).map(|_| V::Null)?;
    v_obj_3 = member_lit(&v_scope_1, "validateValue")?;
    let _ = put(&v_obj_3, &crate::lit!("errors"), arr(vec![])).map(|_| V::Null)?;
    v_obj_4 = member_lit(&v_scope_1, "validateValue")?;
    let _ = put(&v_obj_4, &crate::lit!("annotations"), arr(vec![])).map(|_| V::Null)?;
    return Ok(obj_lit(vec![("validateValue", member_lit(&v_scope_1, "validateValue")?), ("validate", member_lit(&v_scope_1, "validate")?)]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// findLeastCommonMultiple (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:40#findLeastCommonMultiple
pub fn p_ValidatorPlugin_findLeastCommonMultiple(bound: &[V], args: &[V]) -> R {
    let mut v_values = arr(args.get(0..).map(|a| a.to_vec()).unwrap_or_default());
    let mut v_holds_2: V = V::Undef;
    let mut v_i_1: V = V::Undef;
    let mut v_acc_9: V = V::Undef;
    let mut v_i_8: V = V::Undef;
    let mut v_scaleFactors: V = V::Undef;
    let mut v_a: V = V::Undef;
    let mut v_i_13: V = V::Undef;
    let mut v_b: V = V::Undef;
    let mut v_overallScale: V = V::Undef;
    let mut v_acc_15: V = V::Undef;
    let mut v_i_14: V = V::Undef;
    let mut v_v: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    if (!(kind_is(&v_values, "list")) && !(kind_is(&property(&v_values, &crate::lit!("every"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("values.every is not a function")], "values.every")?));
    } else {
        v_holds_2 = V::Bool(true);
        v_i_1 = n(1.0_f64);
        while truthy(&compare("le", &v_i_1, &count(&coalesce(&v_values, &arr(vec![])))?)?) {
            if !(truthy(&(p_ValidatorPlugin_isFiniteNumber(&[], &[(at(&v_values, &v_i_1)?)])?))) {
                v_holds_2 = V::Bool(false);
            } else {
                v_i_1 = add(&v_i_1, &n(1.0_f64))?;
                continue;
            }
            break;
        }
        if truthy(&not(&v_holds_2)) {
            return Err((adapters::port("js.new.Error", &[crate::lit!("Non-finite input")], "")?));
        } else {
            if (truthy(&(method_call(&v_values, &crate::lit!("includes"), &[n(0.0_f64)], false, false, "values.includes")?))) {
                return Ok(n(0.0_f64));
            } else if (!(kind_is(&v_values, "list")) && !(kind_is(&property(&v_values, &crate::lit!("map"))?, "function"))) {
                return Err((adapters::port("js.new.TypeError", &[crate::lit!("values.map is not a function")], "values.map")?));
            } else {
                v_acc_9 = arr(vec![]);
                v_i_8 = n(1.0_f64);
                while truthy(&compare("le", &v_i_8, &count(&coalesce(&v_values, &arr(vec![])))?)?) {
                    v_acc_9 = append(&v_acc_9, &[(p_ValidatorPlugin_getScale(&[], &[(at(&v_values, &v_i_8)?)])?)])?;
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
                if (!(kind_is(&v_values, "list")) && !(kind_is(&property(&v_values, &crate::lit!("map"))?, "function"))) {
                    return Err((adapters::port("js.new.TypeError", &[crate::lit!("values.map is not a function")], "values.map")?));
                } else {
                    v_acc_15 = arr(vec![]);
                    v_i_14 = n(1.0_f64);
                    while truthy(&compare("le", &v_i_14, &count(&coalesce(&v_values, &arr(vec![])))?)?) {
                        v_v = at(&v_values, &v_i_14)?;
                        v_acc_15 = append(&v_acc_15, &[(adapters::port("js.BigInt", &[(adapters::port("js.Math.round", &[(match (&v_v, &v_overallScale,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) * (*scalar_1))), _ => arith("mul", &v_v, &v_overallScale)? })], "Math.round")?)], "BigInt")?)])?;
                        v_i_14 = add(&v_i_14, &n(1.0_f64))?;
                    }
                    v_port_20 = adapters::port("js.Number", &[(adapters::lib_method("immutable.reduce", &[(v_acc_15.clone()), proc_value(p_ValidatorPlugin_findLeastCommonMultiple_lambda_25, vec![], "")], "intValues.reduce")?)], "Number")?;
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
    let mut v_t_4: V = V::Undef;
    let mut v_i_7: V = V::Undef;
    let mut v_appliedSchema: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    v_scope_1 = obj(vec![]);
    v_mergedSchema = V::Undef;
    if truthy(&(adapters::port("immutable.instanceof.Map", &[(*v_baseSchema).clone()], "")?)) {
        v_mergedSchema = (*v_baseSchema).clone();
    } else {
        if (truthy(&(if (truthy(v_baseSchema)) { V::Bool(type_is(v_baseSchema, "object")) } else { (*v_baseSchema).clone() }))) {
            v_t_4 = (traced("createMap_fromJSOrdered", &[(*v_baseSchema).clone()], p_createMap_fromJSOrdered)?);
        } else {
            v_t_4 = V::Undef;
        }
        v_mergedSchema = v_t_4.clone();
    }
    if (truthy(&(adapters::lib_method("immutable.has", &[v_mergedSchema.clone(), crate::lit!("allOf")], "mergedSchema.has")?))) {
        v_mergedSchema = (adapters::lib_method("immutable.remove", &[v_mergedSchema.clone(), crate::lit!("allOf")], "mergedSchema.remove")?);
    }
    let _ = put(&v_scope_1, &crate::lit!("typeConflict"), V::Bool(false)).map(|_| V::Null)?;
    v_i_7 = n(1.0_f64);
    while truthy(&compare("le", &v_i_7, &count(&v_appliedSchemas)?)?) {
        v_appliedSchema = at(&v_appliedSchemas, &v_i_7)?;
        v_t_9 = not(&V::Bool(truthy(&v_appliedSchema)));
        if truthy(&not(&v_t_9)) {
            v_t_9 = not(&V::Bool(truthy(&(traced("CommonTypings_isSomeSchema", &[v_appliedSchema.clone()], p_CommonTypings_isSomeSchema)?))));
        }
        if (truthy(&v_t_9)) {
        } else {
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_mergedSchema.clone()).map(|_| V::Null)?;
            v_port_10 = adapters::lib_method("immutable.forEach", &[v_appliedSchema.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26, vec![v_scope_1.clone()], "")], "appliedSchema.forEach")?;
            v_mergedSchema = member_lit(&v_scope_1, "tmpSchema")?;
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
        let _ = put(&v_app, &crate::lit!("ValidatorPlugin_validatorPlugin_value"), obj_lit(vec![("handle", export_value(p_ValidatorPlugin_validatorPlugin_value_lambda_27, "handle", "ValidatorPlugin_validatorPlugin_value_lambda_27"))])).map(|_| V::Null)?;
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
    let mut v_port_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_duplicates: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_acc_10: V = V::Undef;
    let mut v_i_9: V = V::Undef;
    let mut v_d: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    if !(truthy(&((adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("uniqueItems")], "schema.get")?)))) {
        return Ok(V::Bool(true));
    } else {
        v_port_2 = adapters::port("immutable.value.is", &[], "")?;
        v_r_3 = p_ArrayValidator_findDuplicates(&[], &[(*v_value).clone(), v_port_2.clone()])?;
        if (kind_is(&v_r_3, "error")) {
            return Ok(v_r_3.clone());
        } else {
            v_duplicates = v_r_3.clone();
            if (truthy(&(compare("gt", &length_of(&v_duplicates), &n(0.0_f64))?)) && (truthy(v_params))) {
                v_r_7 = traced("toPointer_toPointer", &[concat_then(&[(adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?)], vec![crate::lit!("uniqueItems")])], p_toPointer_toPointer)?;
                if (kind_is(&v_r_7, "error")) {
                    return Ok(v_r_7.clone());
                } else {
                    v_r_8 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                    if (kind_is(&v_r_8, "error")) {
                        return Ok(v_r_8.clone());
                    } else if (!(kind_is(&v_duplicates, "list")) && !(kind_is(&property(&v_duplicates, &crate::lit!("map"))?, "function"))) {
                        return Err((adapters::port("js.new.TypeError", &[crate::lit!("duplicates.map is not a function")], "duplicates.map")?));
                    } else {
                        v_acc_10 = arr(vec![]);
                        v_i_9 = n(1.0_f64);
                        while truthy(&compare("le", &v_i_9, &count(&coalesce(&v_duplicates, &arr(vec![])))?)?) {
                            v_d = at(&v_duplicates, &v_i_9)?;
                            v_acc_10 = append(&v_acc_10, &[obj_lit(vec![("value", member_lit(&v_d, "value")?), ("indexes", member_lit(&v_d, "indexes")?)])])?;
                            v_i_9 = add(&v_i_9, &n(1.0_f64))?;
                        }
                        v_called_5 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("duplicate-items")), ("keywordLocation", v_r_7.clone()), ("instanceLocation", v_r_8.clone()), ("context", obj_lit(vec![("duplicates", v_acc_10.clone())]))])], false, false, "params.output.addError")?;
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
    let mut v_val: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_made_5: V = V::Undef;
    v_found = n(0.0_f64);
    v_i = n(0.0_f64);
    let mut ao_it_port_1 = adapters::for_of(&[(*v_itemsToValidate).clone()], "itemsToValidate")?;
    while let Some(ao_x) = ao_it_port_1.next_value()? {
        v_val = ao_x;
        v_port_4 = adapters::loop_port("items", &[member(v_params, &crate::lit!("instanceLocation"))?], "params.instanceLocation")?;
        v_made_5 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
        if (truthy(&member_lit(&((method_call(v_params, &crate::lit!("validate"), &[(*v_schemaToValidate).clone(), v_val.clone(), merge_then(&[(*v_params).clone()], vec![("instanceLocation", concat_then(&[v_port_4.clone()], vec![v_i.clone()])), ("instanceKey", v_i.clone()), ("output", v_made_5.clone()), ("context", obj(vec![]))])?], false, false, "params.validate")?)), "valid")?)) {
            v_found = increment(&to_numeric(&v_found)?)?;
        }
        v_i = increment(&to_numeric(&v_i)?)?;
        continue;
    }
    return Ok(obj_lit(vec![("found", v_found.clone())]));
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
    let mut v_prefixItems: V = V::Undef;
    let mut v_items: V = V::Undef;
    let mut v_additionalItemsAllowed: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_prefixItemsCount: V = V::Undef;
    let mut v_i: V = V::Undef;
    let mut v_val: V = V::Undef;
    let mut v_itemSchema: V = V::Undef;
    let mut v_keyword: V = V::Undef;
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
    let mut v_r_16: V = V::Undef;
    let mut v_called_11: V = V::Undef;
    v_r_1 = p_ArrayValidator_normalizeArraySchema(&[], &[(*v_schema).clone()])?;
    v_check_2 = destructure(&v_r_1, &crate::lit!("prefixItems"), &V::Null)?;
    v_prefixItems = (member_lit(&v_r_1, "prefixItems")?);
    v_items = (member_lit(&v_r_1, "items")?);
    v_additionalItemsAllowed = (member_lit(&v_r_1, "additionalItemsAllowed")?);
    v_t_6 = (if ((strict_eq(&v_prefixItems, &V::Null)) || matches!(v_prefixItems, V::Undef)) { V::Undef } else { member_lit(&v_prefixItems, "size")? });
    v_prefixItemsCount = (if (truthy(&v_t_6)) { v_t_6.clone() } else { n(0.0_f64) });
    v_i = n(0.0_f64);
    let mut ao_it_port_7 = adapters::for_of(&[(*v_value).clone()], "value")?;
    while let Some(ao_x) = ao_it_port_7.next_value()? {
        v_val = ao_x;
        v_itemSchema = V::Undef;
        v_keyword = V::Undef;
        if (match (&v_i, &v_prefixItemsCount,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &v_i, &v_prefixItemsCount)?) }) {
            v_itemSchema = (adapters::lib_method("immutable.get", &[v_prefixItems.clone(), v_i.clone()], "")?);
            v_keyword = (if (truthy(&(adapters::lib_method("immutable.has", &[(*v_schema).clone(), crate::lit!("prefixItems")], "schema.has")?))) { crate::lit!("prefixItems") } else { crate::lit!("items") });
            if (truthy(&v_itemSchema)) {
                if ((strict_eq(&v_prefixItems, &V::Null)) || matches!(v_prefixItems, V::Undef)) {
                    v_opt_19 = V::Undef;
                } else {
                    v_port_18 = adapters::lib_method("immutable.has", &[v_prefixItems.clone(), v_i.clone()], "prefixItems?.has")?;
                    v_opt_19 = v_port_18.clone();
                }
                if (truthy(&v_opt_19)) {
                    v_port_20 = adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
                    v_t_22 = concat_then(&[v_port_20.clone()], vec![v_keyword.clone(), v_i.clone()]);
                } else {
                    v_port_21 = adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
                    v_t_22 = concat_then(&[v_port_21.clone()], vec![v_keyword.clone()]);
                }
                v_port_23 = adapters::loop_port("items", &[member(v_params, &crate::lit!("instanceLocation"))?], "params.instanceLocation")?;
                v_called_17 = method_call(v_params, &crate::lit!("validate"), &[v_itemSchema.clone(), v_val.clone(), merge_then(&[(*v_params).clone()], vec![("keywordLocation", v_t_22.clone()), ("instanceLocation", concat_then(&[v_port_23.clone()], vec![v_i.clone()])), ("instanceKey", v_i.clone())])?], false, false, "params.validate")?;
            }
            v_i = increment(&to_numeric(&v_i)?)?;
            continue;
        }
        if !(truthy(&v_additionalItemsAllowed)) {
            v_port_12 = adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
            v_port_13 = adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("items")], "schema.get")?;
            v_r_14 = traced("toPointer_toPointer", &[concat_then(&[v_port_12.clone()], vec![(if (strict_eq(&v_port_13, &V::Bool(false))) { crate::lit!("items") } else { crate::lit!("additionalItems") })])], p_toPointer_toPointer)?;
            if (kind_is(&v_r_14, "error")) {
            } else {
                v_r_16 = traced("toPointer_toPointer", &[concat_then(&[(adapters::loop_port("items", &[member(v_params, &crate::lit!("instanceLocation"))?], "params.instanceLocation")?)], vec![v_i.clone()])], p_toPointer_toPointer)?;
                if (kind_is(&v_r_16, "error")) {
                } else {
                    v_called_11 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("additional-items")), ("keywordLocation", v_r_14.clone()), ("instanceLocation", v_r_16.clone())])], false, false, "params.output.addError")?;
                    v_i = increment(&to_numeric(&v_i)?)?;
                    continue;
                }
                return Ok(v_r_16.clone());
            }
            return Ok(v_r_14.clone());
        }
        v_itemSchema = v_items.clone();
        v_keyword = crate::lit!("items");
        if (truthy(&v_itemSchema)) {
            if ((strict_eq(&v_prefixItems, &V::Null)) || matches!(v_prefixItems, V::Undef)) {
                v_opt_19 = V::Undef;
            } else {
                v_port_18 = adapters::lib_method("immutable.has", &[v_prefixItems.clone(), v_i.clone()], "prefixItems?.has")?;
                v_opt_19 = v_port_18.clone();
            }
            if (truthy(&v_opt_19)) {
                v_port_20 = adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
                v_t_22 = concat_then(&[v_port_20.clone()], vec![v_keyword.clone(), v_i.clone()]);
            } else {
                v_port_21 = adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
                v_t_22 = concat_then(&[v_port_21.clone()], vec![v_keyword.clone()]);
            }
            v_port_23 = adapters::loop_port("items", &[member(v_params, &crate::lit!("instanceLocation"))?], "params.instanceLocation")?;
            v_called_17 = method_call(v_params, &crate::lit!("validate"), &[v_itemSchema.clone(), v_val.clone(), merge_then(&[(*v_params).clone()], vec![("keywordLocation", v_t_22.clone()), ("instanceLocation", concat_then(&[v_port_23.clone()], vec![v_i.clone()])), ("instanceKey", v_i.clone())])?], false, false, "params.validate")?;
        }
        v_i = increment(&to_numeric(&v_i)?)?;
        continue;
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
    let mut v_containsSchema: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_minContains: V = V::Undef;
    let mut v_maxContains: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_check_5: V = V::Undef;
    let mut v_found: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_isDefaultMinContains: V = V::Undef;
    let mut v_r_11: V = V::Undef;
    let mut v_r_12: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_r_15: V = V::Undef;
    let mut v_r_16: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    v_containsSchema = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("contains")], "schema.get")?);
    if (!(type_is(&v_containsSchema, "object")) || (strict_eq(&v_containsSchema, &V::Null))) {
        return Ok(V::Undef);
    } else {
        v_port_2 = adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("minContains")], "schema.get")?;
        v_minContains = (if ((strict_eq(&v_port_2, &V::Null)) || matches!(v_port_2, V::Undef)) { n(1.0_f64) } else { v_port_2.clone() });
        v_maxContains = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("maxContains")], "schema.get")?);
        v_r_4 = traced("ArrayValidator_validateItemsAgainstSchema", &[(*v_value).clone(), v_containsSchema.clone(), (*v_params).clone()], p_ArrayValidator_validateItemsAgainstSchema)?;
        v_check_5 = destructure(&v_r_4, &crate::lit!("found"), &V::Null)?;
        v_found = (member_lit(&v_r_4, "found")?);
        if (match (&v_found, &v_minContains,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &v_found, &v_minContains)?) }) {
            v_t_8 = (match (&v_minContains,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) == 1.0_f64)), _ => V::Bool(strict_eq(&v_minContains, &n(1.0_f64))) });
            if truthy(&v_t_8) {
                v_t_8 = not(&V::Bool(truthy(&(adapters::lib_method("immutable.has", &[(*v_schema).clone(), crate::lit!("minContains")], "schema.has")?))));
            }
            v_isDefaultMinContains = v_t_8.clone();
            v_r_11 = traced("toPointer_toPointer", &[concat_then(&[(adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?)], vec![(if (truthy(&v_isDefaultMinContains)) { crate::lit!("contains") } else { crate::lit!("minContains") })])], p_toPointer_toPointer)?;
            if (kind_is(&v_r_11, "error")) {
                return Ok(v_r_11.clone());
            } else {
                v_r_12 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if (kind_is(&v_r_12, "error")) {
                    return Ok(v_r_12.clone());
                } else {
                    v_called_9 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj_lit(vec![("error", (if (truthy(&v_isDefaultMinContains)) { crate::lit!("not-found-contains") } else { crate::lit!("min-contains") })), ("keywordLocation", v_r_11.clone()), ("instanceLocation", v_r_12.clone()), ("context", obj_lit(vec![("minContains", v_minContains.clone()), ("found", v_found.clone())]))])], false, false, "params.output.addError")?;
                }
            }
        }
        if ((type_is(&v_maxContains, "number")) && truthy(&(match (&v_found, &v_maxContains,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) > (*scalar_1))), _ => compare("gt", &v_found, &v_maxContains)? }))) {
            v_r_15 = traced("toPointer_toPointer", &[concat_then(&[(adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?)], vec![crate::lit!("maxContains")])], p_toPointer_toPointer)?;
            if (kind_is(&v_r_15, "error")) {
                return Ok(v_r_15.clone());
            } else {
                v_r_16 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if (kind_is(&v_r_16, "error")) {
                    return Ok(v_r_16.clone());
                } else {
                    v_called_13 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-contains")), ("keywordLocation", v_r_15.clone()), ("instanceLocation", v_r_16.clone()), ("context", obj_lit(vec![("maxContains", v_maxContains.clone()), ("found", v_found.clone())]))])], false, false, "params.output.addError")?;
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
        let _ = put(&v_app, &crate::lit!("ArrayValidator_arrayItemsValidator_value"), obj_lit(vec![("id", crate::lit!("arrayItems")), ("types", arr(vec![crate::lit!("array")])), ("validate", export_value(p_ArrayValidator_arrayItemsValidator_value_lambda_28, "validate", "ArrayValidator_arrayItemsValidator_value_lambda_28"))])).map(|_| V::Null)?;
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
        let _ = put(&v_app, &crate::lit!("ArrayValidator_arrayContainsValidator_value"), obj_lit(vec![("id", crate::lit!("arrayContains")), ("types", arr(vec![crate::lit!("array")])), ("validate", export_value(p_ArrayValidator_arrayContainsValidator_value_lambda_29, "validate", "ArrayValidator_arrayContainsValidator_value_lambda_29"))])).map(|_| V::Null)?;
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
        let _ = put(&v_app, &crate::lit!("ArrayValidator_arrayUniqueValidator_value"), obj_lit(vec![("id", crate::lit!("arrayUnique")), ("types", arr(vec![crate::lit!("array")])), ("validate", export_value(p_ArrayValidator_arrayUniqueValidator_value_lambda_30, "validate", "ArrayValidator_arrayUniqueValidator_value_lambda_30"))])).map(|_| V::Null)?;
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
    v_t_3 = V::Bool(type_is(v_value, "string"));
    if truthy(&v_t_3) {
        v_t_3 = not(&V::Bool(truthy(&(adapters::port("js.test", &[(adapters::port("js.new.RegExp", &[crate::lit!("^(([^<>()[\\]\\\\.,;:\\s@\"]+(\\.[^<>()[\\]\\\\.,;:\\s@\"]+)*)|(\".+\"))@((\\[[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}])|(([a-zA-Z\\-0-9]+\\.)+[a-zA-Z]{2,}))$"), crate::lit!("")], "")?), (*v_value).clone()], "")?))));
    }
    if (truthy(&v_t_3)) {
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
        let _ = put(&v_app, &crate::lit!("EmailValidator_emailValidator_value"), obj_lit(vec![("id", crate::lit!("format:email")), ("types", arr(vec![crate::lit!("string")])), ("validate", export_value(p_EmailValidator_emailValidator_value_lambda_31, "validate", "EmailValidator_emailValidator_value_lambda_31"))])).map(|_| V::Null)?;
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
    let mut v_minItems: V = V::Undef;
    let mut v_maxItems: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    if truthy(&is_undefined(v_value)) {
        return Ok(V::Undef);
    } else {
        v_minItems = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("minItems")], "schema.get")?);
        v_maxItems = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("maxItems")], "schema.get")?);
        if (truthy(&v_minItems)) {
            if (truthy(&(adapters::port("immutable.List.isList", &[(*v_value).clone()], "List.isList")?))) {
                v_port_4 = adapters::port("immutable.size", &[(*v_value).clone()], "")?;
                if (match (&v_port_4, &v_minItems,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", &v_port_4, &v_minItems)?) }) {
                    v_called_5 = method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("min-length")), ("context", obj_lit(vec![("min", v_minItems.clone())]))])], false, false, "output.addError")?;
                }
            } else if (kind_is(v_value, "list")) {
                if truthy(&compare("lt", &length_of(v_value), &v_minItems)?) {
                    v_called_6 = method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("min-length")), ("context", obj_lit(vec![("min", v_minItems.clone())]))])], false, false, "output.addError")?;
                }
            }
        }
        if (truthy(&v_maxItems)) {
            if (truthy(&(adapters::port("immutable.List.isList", &[(*v_value).clone()], "List.isList")?))) {
                v_port_8 = adapters::port("immutable.size", &[(*v_value).clone()], "")?;
                if (match (&v_port_8, &v_maxItems,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) > (*scalar_1)), _ => truthy(&compare("gt", &v_port_8, &v_maxItems)?) }) {
                    v_called_9 = method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-length")), ("context", obj_lit(vec![("max", v_maxItems.clone())]))])], false, false, "output.addError")?;
                }
            } else if (kind_is(v_value, "list")) {
                if truthy(&compare("gt", &length_of(v_value), &v_maxItems)?) {
                    v_called_10 = method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-length")), ("context", obj_lit(vec![("max", v_maxItems.clone())]))])], false, false, "output.addError")?;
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
    let mut v_minimum: V = V::Undef;
    let mut v_exclusiveMinimum: V = V::Undef;
    let mut v_maximum: V = V::Undef;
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
        v_minimum = (method_call(v_schema, &crate::lit!("get"), &[crate::lit!("minimum")], false, false, "schema.get")?);
        v_exclusiveMinimum = (method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMinimum")], false, false, "schema.get")?);
        v_maximum = (method_call(v_schema, &crate::lit!("get"), &[crate::lit!("maximum")], false, false, "schema.get")?);
        v_exclusiveMaximum = (method_call(v_schema, &crate::lit!("get"), &[crate::lit!("exclusiveMaximum")], false, false, "schema.get")?);
        if (type_is(v_value, "number")) {
            if (type_is(&v_minimum, "number")) {
                if (type_is(&v_exclusiveMinimum, "boolean")) {
                    if ((truthy(&v_exclusiveMinimum)) && truthy(&(match (v_value, &v_minimum,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) <= (*scalar_1))), _ => compare("le", v_value, &v_minimum)? }))) {
                        v_called_5 = method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("min-length")), ("context", obj_lit(vec![("exclMin", v_minimum.clone())]))])], false, false, "output.addError")?;
                    } else if (!(truthy(&v_exclusiveMinimum)) && truthy(&(match (v_value, &v_minimum,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) < (*scalar_1))), _ => compare("lt", v_value, &v_minimum)? }))) {
                        v_called_6 = method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("min-length")), ("context", obj_lit(vec![("min", v_minimum.clone())]))])], false, false, "output.addError")?;
                    }
                } else if (match (v_value, &v_minimum,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) < (*scalar_1)), _ => truthy(&compare("lt", v_value, &v_minimum)?) }) {
                    v_called_7 = method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("min-length")), ("context", obj_lit(vec![("min", v_minimum.clone())]))])], false, false, "output.addError")?;
                }
            }
            if (type_is(&v_exclusiveMinimum, "number")) {
                if (match (v_value, &v_exclusiveMinimum,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) <= (*scalar_1)), _ => truthy(&compare("le", v_value, &v_exclusiveMinimum)?) }) {
                    v_called_8 = method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("min-length")), ("context", obj_lit(vec![("exclMin", v_exclusiveMinimum.clone())]))])], false, false, "output.addError")?;
                }
            }
            if (type_is(&v_maximum, "number")) {
                if (type_is(&v_exclusiveMaximum, "boolean")) {
                    if ((truthy(&v_exclusiveMaximum)) && truthy(&(match (v_value, &v_maximum,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) >= (*scalar_1))), _ => compare("ge", v_value, &v_maximum)? }))) {
                        v_called_9 = method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-length")), ("context", obj_lit(vec![("exclMax", v_maximum.clone())]))])], false, false, "output.addError")?;
                    } else if (!(truthy(&v_exclusiveMaximum)) && truthy(&(match (v_value, &v_maximum,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Bool(((*scalar_0) > (*scalar_1))), _ => compare("gt", v_value, &v_maximum)? }))) {
                        v_called_10 = method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-length")), ("context", obj_lit(vec![("max", v_maximum.clone())]))])], false, false, "output.addError")?;
                    }
                } else if (match (v_value, &v_maximum,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) > (*scalar_1)), _ => truthy(&compare("gt", v_value, &v_maximum)?) }) {
                    v_called_11 = method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-length")), ("context", obj_lit(vec![("max", v_maximum.clone())]))])], false, false, "output.addError")?;
                }
            }
            if (type_is(&v_exclusiveMaximum, "number")) {
                if (match (v_value, &v_exclusiveMaximum,) { (V::Num(scalar_0), V::Num(scalar_1),) => ((*scalar_0) >= (*scalar_1)), _ => truthy(&compare("ge", v_value, &v_exclusiveMaximum)?) }) {
                    v_called_12 = method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-length")), ("context", obj_lit(vec![("exclMax", v_exclusiveMaximum.clone())]))])], false, false, "output.addError")?;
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
    let mut v_minLength: V = V::Undef;
    let mut v_maxLength: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if truthy(&is_undefined(v_value)) {
        return Ok(V::Undef);
    } else {
        if (type_is(v_value, "string")) {
            v_minLength = (method_call(v_schema, &crate::lit!("get"), &[crate::lit!("minLength")], false, false, "schema.get")?);
            v_maxLength = (method_call(v_schema, &crate::lit!("get"), &[crate::lit!("maxLength")], false, false, "schema.get")?);
            if ((truthy(&v_minLength)) && truthy(&(match (&v_minLength,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) > 0.0_f64)), _ => compare("gt", &v_minLength, &n(0.0_f64))? }))) {
                if truthy(&compare("lt", &member(v_value, &crate::lit!("length"))?, &v_minLength)?) {
                    v_called_3 = method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("min-length")), ("context", obj_lit(vec![("min", v_minLength.clone())]))])], false, false, "output.addError")?;
                }
            }
            if ((truthy(&v_maxLength)) && truthy(&(match (&v_maxLength,) { (V::Num(scalar_0),) => V::Bool(((*scalar_0) > 0.0_f64)), _ => compare("gt", &v_maxLength, &n(0.0_f64))? }))) {
                if truthy(&compare("gt", &member(v_value, &crate::lit!("length"))?, &v_maxLength)?) {
                    v_called_4 = method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-length")), ("context", obj_lit(vec![("max", v_maxLength.clone())]))])], false, false, "output.addError")?;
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
    let mut v_minProperties: V = V::Undef;
    let mut v_maxProperties: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_called_17: V = V::Undef;
    let mut v_called_18: V = V::Undef;
    if truthy(&is_undefined(v_value)) {
        return Ok(V::Undef);
    } else {
        v_minProperties = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("minProperties")], "schema.get")?);
        v_maxProperties = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("maxProperties")], "schema.get")?);
        if (truthy(&v_minProperties)) {
            v_t_5 = (adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "Map.isMap")?);
            if !(truthy(&v_t_5)) {
                v_t_5 = (adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?);
            }
            if (truthy(&v_t_5)) {
                v_port_8 = adapters::port("immutable.size", &[(adapters::lib_method("immutable.keySeq", &[(adapters::lib_method("immutable.toSeq", &[(*v_value).clone()], "value.toSeq")?)], "")?)], "")?;
                if truthy(&compare("lt", &(if (truthy(&v_port_8)) { v_port_8.clone() } else { n(0.0_f64) }), &v_minProperties)?) {
                    v_called_9 = method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("min-length")), ("context", obj_lit(vec![("min", v_minProperties.clone())]))])], false, false, "output.addError")?;
                }
            } else if (type_is(v_value, "object")) {
                if truthy(&compare("lt", &length_of(&keys_of(v_value)?), &v_minProperties)?) {
                    v_called_10 = method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("min-length")), ("context", obj_lit(vec![("min", v_minProperties.clone())]))])], false, false, "output.addError")?;
                }
            }
        }
        if (truthy(&v_maxProperties)) {
            v_t_13 = (adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "Map.isMap")?);
            if !(truthy(&v_t_13)) {
                v_t_13 = (adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?);
            }
            if (truthy(&v_t_13)) {
                v_port_16 = adapters::port("immutable.size", &[(adapters::lib_method("immutable.keySeq", &[(adapters::lib_method("immutable.toSeq", &[(*v_value).clone()], "value.toSeq")?)], "")?)], "")?;
                if truthy(&compare("gt", &(if (truthy(&v_port_16)) { v_port_16.clone() } else { n(0.0_f64) }), &v_maxProperties)?) {
                    v_called_17 = method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-length")), ("context", obj_lit(vec![("max", v_maxProperties.clone())]))])], false, false, "output.addError")?;
                }
            } else if (type_is(v_value, "object")) {
                if truthy(&compare("gt", &length_of(&keys_of(v_value)?), &v_maxProperties)?) {
                    v_called_18 = method_call(v_output, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("max-length")), ("context", obj_lit(vec![("max", v_maxProperties.clone())]))])], false, false, "output.addError")?;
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
    let mut v_t_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_scale: V = V::Undef;
    if ((type_is(v_value, "number")) && (type_is(v_multipleOf, "number"))) {
        v_t_3 = not(&V::Bool(truthy(&(adapters::port("js.Number.isFinite", &[(*v_value).clone()], "Number.isFinite")?))));
        if truthy(&not(&v_t_3)) {
            v_t_3 = not(&V::Bool(truthy(&(adapters::port("js.Number.isFinite", &[(*v_multipleOf).clone()], "Number.isFinite")?))));
        }
        if ((truthy(&v_t_3)) || (strict_eq(v_multipleOf, &n(0.0_f64)))) {
            return Ok(V::Bool(false));
        } else {
            v_r_4 = p_MultipleOfValidator_getScale(&[], &[(*v_value).clone()])?;
            v_r_5 = p_MultipleOfValidator_getScale(&[], &[(*v_multipleOf).clone()])?;
            v_scale = (adapters::port("js.Math.max", &[v_r_4.clone(), v_r_5.clone()], "Math.max")?);
            return Ok(V::Bool(strict_eq(&(remainder(&((adapters::port("js.BigInt", &[(adapters::port("js.Math.round", &[(match (v_value, &v_scale,) { (V::Num(scalar_0), V::Num(scalar_1),) => V::Num(((*scalar_0) * (*scalar_1))), _ => arith("mul", v_value, &v_scale)? })], "Math.round")?)], "BigInt")?)), &((adapters::port("js.BigInt", &[(adapters::port("js.Math.round", &[arith("mul", v_multipleOf, &v_scale)?], "Math.round")?)], "BigInt")?)))?), &(adapters::port("js.BigInt", &[crate::lit!("0")], "")?))));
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
    let mut v_t_5: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_isRealObject: V = V::Undef;
    let mut v_properties: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_t_15: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_valueProperties: V = V::Undef;
    let mut v_schemaProperties: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_r_23: V = V::Undef;
    let mut v_r_24: V = V::Undef;
    let mut v_called_21: V = V::Undef;
    let mut v_propertyNames: V = V::Undef;
    let mut v_t_28: V = V::Undef;
    let mut v_t_31: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_opt_36: V = V::Undef;
    v_scope_1 = obj(vec![]);
    v_t_6 = not(&is_undefined(v_value));
    if truthy(&v_t_6) {
        v_t_3 = { let t = V::Bool(type_is(v_value, "object")); if truthy(&t) { V::Bool(!strict_eq(v_value, &V::Null)) } else { t } };
        if truthy(&not(&v_t_3)) {
            v_t_3 = (adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "ImmutableMap.isMap")?);
        }
        v_t_5 = v_t_3.clone();
        if !(truthy(&v_t_5)) {
            v_t_5 = (adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?);
        }
        v_t_6 = v_t_5.clone();
    }
    v_t_8 = v_t_6.clone();
    if (truthy(&v_t_8)) {
        v_port_7 = adapters::port("immutable.List.isList", &[(*v_value).clone()], "List.isList")?;
        v_t_8 = not(&V::Bool(truthy(&(if (truthy(&v_port_7)) { v_port_7.clone() } else { V::Bool(kind_is(v_value, "list")) }))));
    }
    v_isRealObject = v_t_8.clone();
    v_properties = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("properties")], "schema.get")?);
    v_t_11 = V::Bool(strict_eq(&(adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("additionalProperties")], "schema.get")?), &V::Bool(false)));
    if ((truthy(&((if truthy(&v_t_11) { v_properties.clone() } else { v_t_11.clone() })))) && (truthy(&v_isRealObject))) {
        let _ = put(&v_scope_1, &crate::lit!("hasAdditional"), V::Bool(false)).map(|_| V::Null)?;
        v_t_15 = (adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "ImmutableMap.isMap")?);
        if !(truthy(&v_t_15)) {
            v_t_15 = (adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?);
        }
        if (truthy(&v_t_15)) {
            v_t_18 = (adapters::lib_method("immutable.keySeq", &[(adapters::lib_method("immutable.toSeq", &[(*v_value).clone()], "value.toSeq")?)], "")?);
        } else {
            v_t_18 = keys_of(v_value)?;
        }
        v_valueProperties = v_t_18.clone();
        v_schemaProperties = (adapters::lib_method("immutable.keySeq", &[v_properties.clone()], "properties.keySeq")?);
        v_port_20 = adapters::lib_method("immutable.forEach", &[v_valueProperties.clone(), proc_value(p_ObjectValidator_validateObject_lambda_32, vec![v_schemaProperties.clone(), v_scope_1.clone()], "")], "valueProperties.forEach")?;
        if (truthy(&member_lit(&v_scope_1, "hasAdditional")?)) {
            v_r_23 = traced("toPointer_toPointer", &[concat_then(&[(adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?)], vec![crate::lit!("additionalProperties")])], p_toPointer_toPointer)?;
            if (kind_is(&v_r_23, "error")) {
                return Ok(v_r_23.clone());
            } else {
                v_r_24 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if (kind_is(&v_r_24, "error")) {
                    return Ok(v_r_24.clone());
                } else {
                    v_called_21 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("additional-properties")), ("keywordLocation", v_r_23.clone()), ("instanceLocation", v_r_24.clone())])], false, false, "params.output.addError")?;
                }
            }
        }
    }
    v_propertyNames = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("propertyNames")], "schema.get")?);
    if ((truthy(&v_propertyNames)) && (truthy(&v_isRealObject))) {
        v_t_28 = (adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "ImmutableMap.isMap")?);
        if !(truthy(&v_t_28)) {
            v_t_28 = (adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?);
        }
        if (truthy(&v_t_28)) {
            v_t_31 = (adapters::lib_method("immutable.keySeq", &[(adapters::lib_method("immutable.toSeq", &[(*v_value).clone()], "value.toSeq")?)], "")?);
        } else {
            v_t_31 = keys_of(v_value)?;
        }
        v_port_32 = adapters::lib_method("immutable.forEach", &[(v_t_31.clone()), proc_value(p_ObjectValidator_validateObject_lambda_33, vec![(*v_params).clone(), v_propertyNames.clone()], "")], "keys.forEach")?;
    }
    if ((truthy(&(member(v_params, &crate::lit!("recursive"))?))) && (truthy(&v_properties))) {
        v_port_34 = adapters::lib_method("immutable.forEach", &[v_properties.clone(), proc_value(p_ObjectValidator_validateObject_lambda_34, vec![v_isRealObject.clone(), (*v_value).clone(), (*v_params).clone(), (*v_schema).clone()], "")], "properties.forEach")?;
    } else if ((strict_eq(&v_properties, &V::Null)) || matches!(v_properties, V::Undef)) {
        v_opt_36 = V::Undef;
    } else {
        v_opt_36 = (adapters::lib_method("immutable.forEach", &[v_properties.clone(), proc_value(p_ObjectValidator_validateObject_lambda_35, vec![(*v_params).clone()], "")], "properties?.forEach")?);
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
        let _ = put(&v_app, &crate::lit!("ObjectValidator_objectValidator_value"), obj_lit(vec![("types", arr(vec![crate::lit!("object")])), ("validate", export_value(p_ObjectValidator_objectValidator_value_lambda_36, "validate", "ObjectValidator_objectValidator_value_lambda_36"))])).map(|_| V::Null)?;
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
    let mut v_output: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_i_4: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_made_7: V = V::Undef;
    let mut v_result: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_list_9: V = V::Undef;
    let mut v_acc_11: V = V::Undef;
    let mut v_i_10: V = V::Undef;
    let mut v_err: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    v_errorCount = n(0.0_f64);
    v_output = (class_new(class_ValidatorOutput_ValidatorOutput(), &[])?);
    if (truthy(&(adapters::port("immutable.List.isList", &[(*v_oneOfSchemas).clone()], "List.isList")?))) {
        v_port_3 = adapters::port("immutable.items", &[(*v_oneOfSchemas).clone()], "")?;
        v_i_4 = n(1.0_f64);
        while truthy(&compare("le", &v_i_4, &count(&v_port_3)?)?) {
            v_schema = at(&v_port_3, &v_i_4)?;
            v_port_6 = adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
            v_made_7 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
            v_result = (method_call(v_params, &crate::lit!("validate"), &[v_schema.clone(), (*v_value).clone(), merge_then(&[(*v_params).clone()], vec![("keywordLocation", concat_then(&[v_port_6.clone()], vec![crate::lit!("oneOf")])), ("output", v_made_7.clone()), ("context", obj(vec![]))])?], false, false, "params.validate")?);
            if (truthy(&member_lit(&v_result, "valid")?)) {
                v_errorCount = n(0.0_f64);
            } else {
                v_errorCount = increment(&to_numeric(&v_errorCount)?)?;
                v_port_8 = adapters::lib_method("immutable.forEach", &[member_lit(&v_result, "errors")?, proc_value(p_OneOfValidator_validateOneOf_lambda_37, vec![v_output.clone()], "")], "result.errors.forEach")?;
                v_i_4 = add(&v_i_4, &n(1.0_f64))?;
                continue;
            }
            break;
        }
    }
    if (truthy(&v_errorCount)) {
        v_list_9 = member_lit(&v_output, "errors")?;
        if (!(kind_is(&v_list_9, "list")) && !(kind_is(&property(&v_list_9, &crate::lit!("forEach"))?, "function"))) {
            return Err((adapters::port("js.new.TypeError", &[crate::lit!("output.errors.forEach is not a function")], "output.errors.forEach")?));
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
    return Ok(obj_lit(vec![("errorCount", v_errorCount.clone())]));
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
        let _ = put(&v_app, &crate::lit!("OneOfValidator_oneOfValidator_value"), obj_lit(vec![("validate", export_value(p_OneOfValidator_oneOfValidator_value_lambda_38, "validate", "OneOfValidator_oneOfValidator_value_lambda_38"))])).map(|_| V::Null)?;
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
    if (truthy(&(V::Bool(type_is(v_value, "string")))) && (truthy(v_pattern))) {
        return Ok(V::Bool(!strict_eq(&V::Null, &(method_call(v_value, &crate::lit!("match"), &[(*v_pattern).clone()], false, false, "value.match")?))));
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
    let mut v_t_3: V = V::Undef;
    v_valType = type_of(v_value);
    if (strict_eq(&v_valType, &crate::lit!("undefined"))) {
        return Ok(V::Bool(false));
    } else {
        if ((truthy(&(traced("schemaTypeIs_schemaTypeIs", &[(*v_type).clone(), crate::lit!("string")], p_schemaTypeIs_schemaTypeIs)?))) && (strict_eq(&v_valType, &crate::lit!("string")))) {
            return Ok(V::Bool(!strict_eq(v_value, &crate::lit!(""))));
        } else {
            v_t_3 = V::Bool(strict_eq(&v_valType, &crate::lit!("string")));
            if truthy(&v_t_3) {
                v_t_3 = (traced("schemaTypeIs_schemaTypeIsNumeric", &[(*v_type).clone()], p_schemaTypeIs_schemaTypeIsNumeric)?);
            }
            if (truthy(&v_t_3)) {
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
        let _ = put(&v_app, &crate::lit!("RequiredValidator_requiredValidator_value"), obj_lit(vec![("handle", export_value(p_RequiredValidator_requiredValidator_value_lambda_39, "handle", "RequiredValidator_requiredValidator_value_lambda_39"))])).map(|_| V::Null)?;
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
        let _ = put(&v_app, &crate::lit!("RequiredValidatorLegacy_requiredValidatorLegacy_value"), obj_lit(vec![("id", crate::lit!("required")), ("validate", export_value(p_RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40, "validate", "RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40"))])).map(|_| V::Null)?;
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
    crate::rt::reuse_call({ static SITE: u8 = 0; &SITE as *const u8 as usize }, bound, args, usize::MAX, "", p_TypeValidator_validateType_run)
}
fn p_TypeValidator_validateType_run(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let v_type = args.get(1).unwrap_or(&V::Undef);
    let mut v_isValidType: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_t_17: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_t_16: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_t_15: V = V::Undef;
    if (truthy(&is_undefined(v_value)) || truthy(&is_undefined(v_type))) {
        return Ok(V::Bool(true));
    } else {
        v_isValidType = proc_value(p_TypeValidator_validateType_lambda_41, vec![], "isValidType");
        if (strict_eq(v_type, &crate::lit!("string"))) {
            return Ok((call_text(&v_isValidType, &[(*v_value).clone(), crate::lit!("string")], "isValidType")?));
        } else if (strict_eq(v_type, &crate::lit!("number"))) {
            return Ok((call_text(&v_isValidType, &[(*v_value).clone(), crate::lit!("number")], "isValidType")?));
        } else if (strict_eq(v_type, &crate::lit!("integer"))) {
            v_t_6 = not(&V::Bool(truthy(&(adapters::port("js.isNaN", &[(adapters::port("js.Number", &[(*v_value).clone()], "Number")?)], "isNaN")?))));
            if truthy(&v_t_6) {
                v_t_6 = (adapters::port("js.Number.isInteger", &[(*v_value).clone()], "Number.isInteger")?);
            }
            return Ok(v_t_6.clone());
        } else if (strict_eq(v_type, &crate::lit!("boolean"))) {
            return Ok((call_text(&v_isValidType, &[(*v_value).clone(), crate::lit!("boolean")], "isValidType")?));
        } else if (strict_eq(v_type, &crate::lit!("array"))) {
            v_t_9 = V::Bool(kind_is(v_value, "list"));
            if truthy(&not(&v_t_9)) {
                v_t_9 = (adapters::port("immutable.List.isList", &[(*v_value).clone()], "List.isList")?);
            }
            return Ok(v_t_9.clone());
        } else if (strict_eq(v_type, &crate::lit!("object"))) {
            v_t_17 = V::Bool(!strict_eq(&V::Null, v_value));
            if truthy(&v_t_17) {
                v_t_11 = V::Bool(kind_is(v_value, "list"));
                if truthy(&not(&v_t_11)) {
                    v_t_11 = (adapters::port("immutable.List.isList", &[(*v_value).clone()], "List.isList")?);
                }
                v_t_16 = not(&V::Bool(truthy(&v_t_11)));
                if truthy(&v_t_16) {
                    v_t_13 = V::Bool(type_is(v_value, "object"));
                    if truthy(&not(&v_t_13)) {
                        v_t_13 = (adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "Map.isMap")?);
                    }
                    v_t_15 = v_t_13.clone();
                    if !(truthy(&v_t_15)) {
                        v_t_15 = (adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?);
                    }
                    v_t_16 = v_t_15.clone();
                }
                v_t_17 = v_t_16.clone();
            }
            return Ok(v_t_17.clone());
        } else if (strict_eq(v_type, &crate::lit!("null"))) {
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
    crate::rt::reuse_call({ static SITE: u8 = 0; &SITE as *const u8 as usize }, bound, args, usize::MAX, "", p_TypeValidator_validateTypes_run)
}
fn p_TypeValidator_validateTypes_run(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let mut v_type = arg(args, 1);
    if truthy(&is_undefined(v_value)) {
        return Ok(V::Bool(true));
    } else {
        if (type_is(&v_type, "string")) {
            v_type = (adapters::port("immutable.List", &[arr(vec![v_type.clone()])], "List")?);
        }
        return Ok((adapters::lib_method("immutable.reduce", &[v_type.clone(), proc_value(p_TypeValidator_validateTypes_lambda_42, vec![(*v_value).clone()], ""), V::Bool(false)], "")?));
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
    let mut v_t_4: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    if (matches!(v__const, V::Undef) || truthy(&is_undefined(v_value))) {
        return Ok(V::Bool(true));
    } else {
        v_tValue = (*v_value).clone();
        if (kind_is(v_value, "list")) {
            v_tValue = (adapters::port("immutable.List", &[(adapters::port("immutable.fromJS", &[(*v_value).clone()], "fromJS")?)], "List")?);
        } else {
            v_t_4 = { let t = V::Bool(type_is(v_value, "object")); if truthy(&t) { V::Bool(!strict_eq(v_value, &V::Null)) } else { t } };
            if truthy(&v_t_4) {
                v_t_4 = not(&V::Bool(truthy(&(adapters::port("immutable.isImmutable", &[(*v_value).clone()], "isImmutable")?))));
            }
            v_t_6 = v_t_4.clone();
            if (truthy(&v_t_6)) {
                v_t_6 = not(&V::Bool(truthy(&(adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?))));
            }
            if (truthy(&v_t_6)) {
                v_tValue = (adapters::port("immutable.Map", &[(adapters::port("immutable.fromJS", &[(*v_value).clone()], "fromJS")?)], "Map")?);
            }
        }
        v_t_9 = V::Bool(type_is(&v__const, "object"));
        v_t_11 = (if truthy(&v_t_9) { v__const.clone() } else { v_t_9.clone() });
        if (truthy(&v_t_11)) {
            v_t_11 = not(&V::Bool(truthy(&(adapters::port("immutable.isImmutable", &[v__const.clone()], "isImmutable")?))));
        }
        v_t_13 = v_t_11.clone();
        if (truthy(&v_t_13)) {
            v_t_13 = not(&V::Bool(truthy(&(adapters::port("immutable.Record.isRecord", &[v__const.clone()], "Record.isRecord")?))));
        }
        if (truthy(&v_t_13)) {
            v__const = (adapters::port("immutable.fromJS", &[v__const.clone()], "fromJS")?);
        }
        return Ok((traced("isEqual_isEqual", &[v_tValue.clone(), v__const.clone()], p_isEqual_isEqual)?));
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
    crate::rt::reuse_call({ static SITE: u8 = 0; &SITE as *const u8 as usize }, bound, args, usize::MAX, "", p_valueValidatorEnum_validateEnum_run)
}
fn p_valueValidatorEnum_validateEnum_run(bound: &[V], args: &[V]) -> R {
    let mut v__enum = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_t_7: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_enm: V = V::Undef;
    if (matches!(v__enum, V::Undef) || matches!(v_value, V::Undef)) {
        return Ok(V::Bool(true));
    } else {
        if (kind_is(&v__enum, "list")) {
            v__enum = (adapters::port("immutable.List", &[(adapters::port("immutable.fromJS", &[v__enum.clone()], "fromJS")?)], "List")?);
        }
        if ((!strict_eq(&v_value, &V::Null)) && (type_is(&v_value, "object"))) {
            if (kind_is(&v_value, "list")) {
                v_value = (adapters::port("immutable.List", &[(adapters::port("immutable.fromJS", &[v_value.clone()], "fromJS")?)], "List")?);
            } else {
                v_t_7 = not(&V::Bool(truthy(&(adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?))));
                if truthy(&v_t_7) {
                    v_t_7 = not(&V::Bool(truthy(&(adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?))));
                }
                if (truthy(&v_t_7)) {
                    v_value = (adapters::port("immutable.Map", &[(adapters::port("immutable.fromJS", &[v_value.clone()], "fromJS")?)], "Map")?);
                }
            }
            v_t_12 = (adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?);
            if !(truthy(&v_t_12)) {
                v_t_12 = (adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?);
            }
            if (truthy(&v_t_12)) {
                let mut ao_it_port_13 = adapters::for_of(&[v__enum.clone()], "_enum")?;
                while let Some(ao_x) = ao_it_port_13.next_value()? {
                    v_enm = ao_x;
                    if (truthy(&(adapters::lib_method("immutable.equals", &[v_value.clone(), v_enm.clone()], "value.equals")?))) {
                    } else {
                        continue;
                    }
                    return Ok(V::Bool(true));
                    break;
                }
                return Ok(V::Bool(false));
            }
        }
        if (truthy(&(adapters::port("immutable.List.isList", &[v__enum.clone()], "List.isList")?))) {
            if !(truthy(&(adapters::lib_method("immutable.contains", &[v__enum.clone(), v_value.clone()], "_enum.contains")?))) {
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
    return Ok(obj_lit(vec![("validate", (p_ValidatorState_mock_validate_value(&[], &[])?))]));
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
    return Ok(obj_lit(vec![("output", v_made_1.clone()), ("validate", v_value_2.clone()), ("context", obj(vec![]))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// InheritKeywords_InheritKeywords_lambda_1 (packages/json-schema/src/InheritKeywords/InheritKeywords.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/InheritKeywords/InheritKeywords.ts:9#InheritKeywords_InheritKeywords_lambda_1
pub fn p_InheritKeywords_InheritKeywords_lambda_1(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_props: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_should = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_keywords = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_scope_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_check_4: V = V::Undef;
    let mut v_parentSchema: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_acc_8: V = V::Undef;
    let mut v_i_7: V = V::Undef;
    let mut v_keyword: V = V::Undef;
    let mut v_ret_10: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_foundKeyword: V = V::Undef;
    let mut v_was_14: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    v_scope_1 = obj(vec![]);
    v_t_3 = v_should.clone();
    if (truthy(&v_t_3)) {
        v_t_3 = not(&V::Bool(truthy(&(call_text(&v_should, &[v_props.clone()], "should")?))));
    }
    if (truthy(&v_t_3)) {
        return Ok(V::Null);
    } else {
        v_check_4 = destructure(&v_props, &crate::lit!("parentSchema"), &crate::lit!("props"))?;
        v_parentSchema = (member_lit(&v_props, "parentSchema")?);
        v_schema = (member_lit(&v_props, "schema")?);
        let _ = put(&v_scope_1, &crate::lit!("newSchema"), v_schema.clone()).map(|_| V::Null)?;
        if (truthy(&v_parentSchema)) {
            if (!(kind_is(&v_keywords, "list")) && !(kind_is(&property(&v_keywords, &crate::lit!("forEach"))?, "function"))) {
                return Err((adapters::port("js.new.TypeError", &[crate::lit!("keywords.forEach is not a function")], "keywords.forEach")?));
            } else {
                v_acc_8 = V::Null;
                v_i_7 = n(1.0_f64);
                while truthy(&compare("le", &v_i_7, &count(&coalesce(&v_keywords, &arr(vec![])))?)?) {
                    v_keyword = at(&v_keywords, &v_i_7)?;
                    v_ret_10 = V::Null;
                    if (true) {
                        if (kind_is(&v_keyword, "list")) {
                            v_t_13 = (adapters::lib_method("immutable.getIn", &[v_parentSchema.clone(), v_keyword.clone()], "parentSchema.getIn")?);
                        } else {
                            v_t_13 = (adapters::lib_method("immutable.get", &[v_parentSchema.clone(), v_keyword.clone()], "parentSchema.get")?);
                        }
                        v_foundKeyword = v_t_13.clone();
                        if truthy(&not(&is_undefined(&v_foundKeyword))) {
                            v_was_14 = member_lit(&v_scope_1, "newSchema")?;
                            if !(truthy(&v_was_14)) {
                                v_was_14 = (adapters::port("immutable.OrderedMap", &[], "OrderedMap")?);
                                let _ = put(&v_scope_1, &crate::lit!("newSchema"), v_was_14.clone()).map(|_| V::Null)?;
                            }
                            if (kind_is(&v_keyword, "list")) {
                                v_t_18 = (adapters::lib_method("immutable.setIn", &[member_lit(&v_scope_1, "newSchema")?, v_keyword.clone(), v_foundKeyword.clone()], "newSchema.setIn")?);
                            } else {
                                v_t_18 = (adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "newSchema")?, v_keyword.clone(), v_foundKeyword.clone()], "newSchema.set")?);
                            }
                            let _ = put(&v_scope_1, &crate::lit!("newSchema"), v_t_18.clone()).map(|_| V::Null)?;
                        }
                    }
                    v_i_7 = add(&v_i_7, &n(1.0_f64))?;
                }
            }
        }
        return Ok(obj_lit(vec![("schema", member_lit(&v_scope_1, "newSchema")?)]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// RequiredPlugin_requiredPlugin_value_lambda_2 (packages/json-schema/src/RequiredPlugin/RequiredPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/RequiredPlugin/RequiredPlugin.ts:12#RequiredPlugin_requiredPlugin_value_lambda_2
pub fn p_RequiredPlugin_requiredPlugin_value_lambda_2(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_parentSchema: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_opt_5: V = V::Undef;
    let mut v_requiredList: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_ownKey: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("parentSchema"), &V::Null)?;
    v_parentSchema = (member(v_arg_0, &crate::lit!("parentSchema"))?);
    v_storeKeys = (member(v_arg_0, &crate::lit!("storeKeys"))?);
    if ((strict_eq(&v_parentSchema, &V::Null)) || matches!(v_parentSchema, V::Undef)) {
        v_opt_5 = V::Undef;
    } else {
        v_opt_5 = (adapters::lib_method("immutable.get", &[v_parentSchema.clone(), crate::lit!("required")], "parentSchema?.get")?);
    }
    v_requiredList = v_opt_5.clone();
    v_t_7 = not(&V::Bool(truthy(&v_requiredList)));
    if truthy(&not(&v_t_7)) {
        v_t_7 = not(&V::Bool(truthy(&(adapters::port("immutable.List.isList", &[v_requiredList.clone()], "List.isList")?))));
    }
    if ((truthy(&v_t_7)) || !(truthy(&v_storeKeys))) {
        return Ok(obj_lit(vec![("required", V::Bool(false))]));
    } else {
        v_ownKey = (adapters::lib_method("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?);
        v_t_10 = V::Bool(type_is(&v_ownKey, "string"));
        if truthy(&v_t_10) {
            v_t_10 = (adapters::lib_method("immutable.contains", &[v_requiredList.clone(), v_ownKey.clone()], "requiredList.contains")?);
        }
        return Ok(obj_lit(vec![("required", v_t_10.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortPlugin_SortPlugin_value_lambda_3 (packages/json-schema/src/SortPlugin/SortPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/SortPlugin/SortPlugin.ts:6#SortPlugin_SortPlugin_value_lambda_3
pub fn p_SortPlugin_SortPlugin_value_lambda_3(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_opt_4: V = V::Undef;
    let mut v_sortOrder: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_opt_7: V = V::Undef;
    let mut v_keys: V = V::Undef;
    let mut v_nonSortedProps: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("schema"), &V::Null)?;
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    if ((strict_eq(&v_schema, &V::Null)) || matches!(v_schema, V::Undef)) {
        v_opt_4 = V::Undef;
    } else {
        v_opt_4 = (adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("sortOrder")], "schema?.get")?);
    }
    v_sortOrder = v_opt_4.clone();
    if !(truthy(&v_sortOrder)) {
        return Ok(obj(vec![]));
    } else {
        v_port_5 = adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("properties")], "schema.get")?;
        if ((strict_eq(&v_port_5, &V::Null)) || matches!(v_port_5, V::Undef)) {
            v_opt_7 = V::Undef;
        } else {
            v_opt_7 = (adapters::lib_method("immutable.keySeq", &[v_port_5.clone()], "")?);
        }
        v_keys = v_opt_7.clone();
        if !(truthy(&v_keys)) {
            return Ok(obj(vec![]));
        } else {
            v_nonSortedProps = (adapters::lib_method("immutable.filter", &[v_keys.clone(), proc_value(p_SortPlugin_SortPlugin_value_lambda_3_lambda_51, vec![v_sortOrder.clone()], "")], "keys.filter")?);
            v_port_10 = adapters::lib_method("immutable.concat", &[(adapters::lib_method("immutable.filter", &[v_sortOrder.clone(), proc_value(p_SortPlugin_SortPlugin_value_lambda_3_lambda_52, vec![v_keys.clone()], "")], "sortOrder.filter")?), v_nonSortedProps.clone()], "")?;
            v_port_11 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
            v_port_12 = adapters::lib_method("immutable.reduce", &[v_port_10.clone(), proc_value(p_SortPlugin_SortPlugin_value_lambda_3_lambda_53, vec![v_schema.clone()], ""), v_port_11.clone()], "")?;
            return Ok(obj_lit(vec![("schema", (adapters::lib_method("immutable.set", &[v_schema.clone(), crate::lit!("properties"), v_port_12.clone()], "schema.set")?))]));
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
    let mut v_opt_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_refSchema: V = V::Undef;
    let mut v_applied: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_result: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::lib_method("immutable.has", &[(*v_schema).clone(), crate::lit!("$ref")], "schema.has")?)))))? {
        return Ok(V::Undef);
    } else {
        if ((strict_eq(&member(v_params, &crate::lit!("resource"))?, &V::Null)) || matches!(member(v_params, &crate::lit!("resource"))?, V::Undef)) {
            v_opt_4 = V::Undef;
        } else {
            v_port_3 = adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("$ref")], "schema.get")?;
            v_opt_4 = (method_call(&member(v_params, &crate::lit!("resource"))?, &crate::lit!("findRef"), &[v_port_3.clone()], true, false, "params.resource?.findRef")?);
        }
        v_refSchema = v_opt_4.clone();
        v_applied = arr(vec![]);
        if (truthy(&v_refSchema)) {
            v_called_6 = method_call(&v_refSchema, &crate::lit!("value"), &[], false, false, "refSchema.value")?;
            v_port_7 = adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
            v_result = (method_call(v_params, &crate::lit!("validate"), &[v_called_6.clone(), (*v_value).clone(), merge_then(&[(*v_params).clone()], vec![("keywordLocation", concat_then(&[v_port_7.clone()], vec![crate::lit!("$ref")])), ("parentSchema", V::Undef)])?], false, false, "params.validate")?);
            v_called_8 = method_call(&v_applied, &crate::lit!("push"), &[(method_call(&v_refSchema, &crate::lit!("value"), &[], false, false, "refSchema.value")?)], false, false, "applied.push")?;
            v_t_11 = member_lit(&v_result, "applied")?;
            v_called_10 = crate::rt::push_items_or(&v_applied, &v_t_11, "applied.push")?;
        }
        return Ok(obj_lit(vec![("applied", v_applied.clone())]));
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
    let mut v_type: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_r_12: V = V::Undef;
    let mut v_r_13: V = V::Undef;
    let mut v_r_14: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    v_type = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("type")], "schema.get")?);
    if !(truthy(&v_type)) {
        return Ok(V::Undef);
    } else {
        v_t_2 = is_undefined(v_value);
        if ((truthy(&((if truthy(&v_t_2) { v_type.clone() } else { v_t_2.clone() })))) && (strict_eq(&member_lit(&member(v_params, &crate::lit!("instanceLocation"))?, "length")?, &n(0.0_f64)))) {
            v_r_6 = traced("toPointer_toPointer", &[concat_then(&[(adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?)], vec![crate::lit!("type")])], p_toPointer_toPointer)?;
            if (kind_is(&v_r_6, "error")) {
                return Ok(v_r_6.clone());
            } else {
                v_r_7 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if (kind_is(&v_r_7, "error")) {
                    return Ok(v_r_7.clone());
                } else {
                    v_called_4 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("wrong-type")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj_lit(vec![("actual", crate::lit!("undefined"))]))])], false, false, "params.output.addError")?;
                    return Ok(V::Undef);
                }
            }
        } else {
            v_t_9 = not(&is_undefined(&v_type));
            if truthy(&v_t_9) {
                v_t_9 = not(&V::Bool(truthy(&(traced("TypeValidator_validateTypes", &[(*v_value).clone(), v_type.clone()], p_TypeValidator_validateTypes)?))));
            }
            if (truthy(&v_t_9)) {
                v_r_12 = traced("toPointer_toPointer", &[concat_then(&[(adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?)], vec![crate::lit!("type")])], p_toPointer_toPointer)?;
                if (kind_is(&v_r_12, "error")) {
                    return Ok(v_r_12.clone());
                } else {
                    v_r_13 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                    if (kind_is(&v_r_13, "error")) {
                        return Ok(v_r_13.clone());
                    } else {
                        v_r_14 = traced("getValueType_getValueType", &[(*v_value).clone()], p_getValueType_getValueType)?;
                        v_called_10 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("wrong-type")), ("keywordLocation", v_r_12.clone()), ("instanceLocation", v_r_13.clone()), ("context", obj_lit(vec![("actual", v_r_14.clone())]))])], false, false, "params.output.addError")?;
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
    let mut v_not_: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_made_4: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    v_not_ = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("not")], "schema.get")?);
    if (!(truthy(&v_not_)) || truthy(&is_undefined(v_value))) {
        return Ok(V::Undef);
    } else {
        v_port_3 = adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
        v_made_4 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
        if (truthy(&member_lit(&((method_call(v_params, &crate::lit!("validate"), &[v_not_.clone(), (*v_value).clone(), merge_then(&[(*v_params).clone()], vec![("keywordLocation", concat_then(&[v_port_3.clone()], vec![crate::lit!("not")])), ("parentSchema", V::Undef), ("output", v_made_4.clone()), ("context", obj(vec![]))])?], false, false, "params.validate")?)), "valid")?)) {
            v_r_7 = traced("toPointer_toPointer", &[concat_then(&[(adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?)], vec![crate::lit!("not")])], p_toPointer_toPointer)?;
            if (kind_is(&v_r_7, "error")) {
                return Ok(v_r_7.clone());
            } else {
                v_r_8 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if (kind_is(&v_r_8, "error")) {
                    return Ok(v_r_8.clone());
                } else {
                    v_called_5 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("not-is-valid")), ("keywordLocation", v_r_7.clone()), ("instanceLocation", v_r_8.clone())])], false, false, "params.output.addError")?;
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
    let mut v_port_2: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::lib_method("immutable.has", &[(*v_schema).clone(), crate::lit!("pattern")], "schema.has")?)))))? {
        return Ok(V::Undef);
    } else {
        v_port_2 = adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("pattern")], "schema.get")?;
        if !(truthy(&(traced("PatternValidator_validatePattern", &[(*v_value).clone(), v_port_2.clone()], p_PatternValidator_validatePattern)?))) {
            v_r_6 = traced("toPointer_toPointer", &[concat_then(&[(adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?)], vec![crate::lit!("pattern")])], p_toPointer_toPointer)?;
            if (kind_is(&v_r_6, "error")) {
                return Ok(v_r_6.clone());
            } else {
                v_r_7 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if (kind_is(&v_r_7, "error")) {
                    return Ok(v_r_7.clone());
                } else {
                    v_port_8 = adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("pattern")], "schema.get")?;
                    v_port_9 = adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("patternError")], "schema.get")?;
                    v_called_4 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("pattern-not-matching")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj_lit(vec![("pattern", v_port_8.clone()), ("patternError", v_port_9.clone())]))])], false, false, "params.output.addError")?;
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
    let mut v_r_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::lib_method("immutable.has", &[(*v_schema).clone(), crate::lit!("const")], "schema.has")?)))))? {
        return Ok(V::Undef);
    } else {
        if !(truthy(&(traced("valueValidatorConst_validateConst", &[(adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("const")], "schema.get")?), (*v_value).clone()], p_valueValidatorConst_validateConst)?))) {
            v_r_6 = traced("toPointer_toPointer", &[concat_then(&[(adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?)], vec![crate::lit!("const")])], p_toPointer_toPointer)?;
            if (kind_is(&v_r_6, "error")) {
                return Ok(v_r_6.clone());
            } else {
                v_r_7 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if (kind_is(&v_r_7, "error")) {
                    return Ok(v_r_7.clone());
                } else {
                    v_port_8 = adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("const")], "schema.get")?;
                    v_called_4 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("const-mismatch")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj_lit(vec![("const", v_port_8.clone())]))])], false, false, "params.output.addError")?;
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
    let mut v_r_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::lib_method("immutable.has", &[(*v_schema).clone(), crate::lit!("enum")], "schema.has")?)))))? {
        return Ok(V::Undef);
    } else {
        if !(truthy(&(traced("valueValidatorEnum_validateEnum", &[(adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("enum")], "schema.get")?), (*v_value).clone()], p_valueValidatorEnum_validateEnum)?))) {
            v_r_6 = traced("toPointer_toPointer", &[concat_then(&[(adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?)], vec![crate::lit!("enum")])], p_toPointer_toPointer)?;
            if (kind_is(&v_r_6, "error")) {
                return Ok(v_r_6.clone());
            } else {
                v_r_7 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if (kind_is(&v_r_7, "error")) {
                    return Ok(v_r_7.clone());
                } else {
                    v_port_8 = adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("enum")], "schema.get")?;
                    v_called_4 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("enum-mismatch")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj_lit(vec![("enum", v_port_8.clone())]))])], false, false, "params.output.addError")?;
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
    let mut v_r_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::lib_method("immutable.has", &[(*v_schema).clone(), crate::lit!("multipleOf")], "schema.has")?)))))? {
        return Ok(V::Undef);
    } else {
        if !(truthy(&(traced("MultipleOfValidator_validateMultipleOf", &[(adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("multipleOf")], "schema.get")?), (*v_value).clone()], p_MultipleOfValidator_validateMultipleOf)?))) {
            v_r_6 = traced("toPointer_toPointer", &[concat_then(&[(adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?)], vec![crate::lit!("multipleOf")])], p_toPointer_toPointer)?;
            if (kind_is(&v_r_6, "error")) {
                return Ok(v_r_6.clone());
            } else {
                v_r_7 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if (kind_is(&v_r_7, "error")) {
                    return Ok(v_r_7.clone());
                } else {
                    v_port_8 = adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("multipleOf")], "schema.get")?;
                    v_called_4 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("multiple-of")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj_lit(vec![("multipleOf", v_port_8.clone())]))])], false, false, "params.output.addError")?;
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
    let mut v_r_2: V = V::Undef;
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::lib_method("immutable.some", &[arr(vec![crate::lit!("minLength"), crate::lit!("maxLength")]), proc_value(p_StandardValidators_standardValidators_value_lambda_11_lambda_54, vec![(*v_schema).clone()], "")], "")?)))))? {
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
    let mut v_r_2: V = V::Undef;
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::lib_method("immutable.some", &[arr(vec![crate::lit!("minimum"), crate::lit!("exclusiveMinimum"), crate::lit!("maximum"), crate::lit!("exclusiveMaximum")]), proc_value(p_StandardValidators_standardValidators_value_lambda_12_lambda_55, vec![(*v_schema).clone()], "")], "")?)))))? {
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
    let mut v_r_2: V = V::Undef;
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::lib_method("immutable.some", &[arr(vec![crate::lit!("minItems"), crate::lit!("maxItems")]), proc_value(p_StandardValidators_standardValidators_value_lambda_13_lambda_56, vec![(*v_schema).clone()], "")], "")?)))))? {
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
    let mut v_r_2: V = V::Undef;
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::lib_method("immutable.some", &[arr(vec![crate::lit!("minProperties"), crate::lit!("maxProperties")]), proc_value(p_StandardValidators_standardValidators_value_lambda_14_lambda_57, vec![(*v_schema).clone()], "")], "")?)))))? {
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
    let mut v_requiredList: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    if ((strict_eq(v_schema, &V::Null)) || truthy(&is_undefined(v_schema))) {
        v_opt_2 = V::Undef;
    } else {
        v_opt_2 = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("required")], "schema?.get")?);
    }
    v_requiredList = v_opt_2.clone();
    v_t_4 = not(&V::Bool(truthy(&v_requiredList)));
    if truthy(&not(&v_t_4)) {
        v_t_3 = member(v_params, &crate::lit!("recursive"))?;
        v_t_4 = (if (truthy(&v_t_3)) { not(&V::Bool(truthy(v_value))) } else { v_t_3.clone() });
    }
    if (truthy(&v_t_4)) {
        return Ok(V::Undef);
    } else {
        v_t_7 = (adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "Map.isMap")?);
        if !(truthy(&v_t_7)) {
            v_t_7 = (adapters::port("immutable.Record.isRecord", &[(*v_value).clone()], "Record.isRecord")?);
        }
        if (truthy(&v_t_7)) {
            v_port_8 = adapters::lib_method("immutable.forEach", &[v_requiredList.clone(), proc_value(p_StandardValidators_standardValidators_value_lambda_15_lambda_58, vec![(*v_value).clone(), (*v_params).clone()], "")], "requiredList.forEach")?;
        } else if ((type_is(v_value, "object")) && !(kind_is(v_value, "list"))) {
            v_port_9 = adapters::lib_method("immutable.forEach", &[v_requiredList.clone(), proc_value(p_StandardValidators_standardValidators_value_lambda_15_lambda_59, vec![(*v_value).clone(), (*v_params).clone()], "")], "requiredList.forEach")?;
        } else if (truthy(&is_undefined(v_value)) || (strict_eq(v_value, &V::Null))) {
            v_port_10 = adapters::lib_method("immutable.forEach", &[v_requiredList.clone(), proc_value(p_StandardValidators_standardValidators_value_lambda_15_lambda_60, vec![(*v_params).clone()], "")], "requiredList.forEach")?;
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
    let mut v_t_3: V = V::Undef;
    v_t_3 = V::Bool(strict_eq(&(adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("unevaluatedProperties")], "schema.get")?), &V::Bool(false)));
    if truthy(&v_t_3) {
        v_t_3 = (adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "Map.isMap")?);
    }
    if ((truthy(&v_t_3)) && (truthy(&member(v_value, &crate::lit!("size"))?))) {
        return Ok(obj_lit(vec![("afterAll", (proc_value(p_StandardValidators_standardValidators_value_lambda_16_lambda_61, vec![(*v_value).clone(), (*v_params).clone()], "afterAll")))]));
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
    let mut v_keyIf: V = V::Undef;
    let mut v_keyThen: V = V::Undef;
    let mut v_keyElse: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_made_6: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_result: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    v_keyIf = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("if")], "schema.get")?);
    if (!(truthy(&v_keyIf)) || truthy(&is_undefined(v_value))) {
        return Ok(V::Undef);
    } else {
        v_keyThen = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("then")], "schema.get")?);
        v_keyElse = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("else")], "schema.get")?);
        v_port_5 = adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
        v_made_6 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
        if (truthy(&member_lit(&((method_call(v_params, &crate::lit!("validate"), &[v_keyIf.clone(), (*v_value).clone(), merge_then(&[(*v_params).clone()], vec![("keywordLocation", concat_then(&[v_port_5.clone()], vec![crate::lit!("if")])), ("instanceLocation", arr(vec![])), ("instanceKey", V::Undef), ("parentSchema", V::Undef), ("recursive", V::Bool(true)), ("output", v_made_6.clone()), ("context", obj(vec![]))])?], false, false, "params.validate")?)), "valid")?)) {
            if (truthy(&v_keyThen)) {
                v_port_8 = adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
                v_result = (method_call(v_params, &crate::lit!("validate"), &[v_keyThen.clone(), (*v_value).clone(), merge_then(&[(*v_params).clone()], vec![("keywordLocation", concat_then(&[v_port_8.clone()], vec![crate::lit!("then")])), ("parentSchema", V::Undef)])?], false, false, "params.validate")?);
                v_t_9 = member_lit(&v_result, "applied")?;
                v_port_10 = adapters::loop_port("items", &[(if (truthy(&v_t_9)) { v_t_9.clone() } else { arr(vec![]) })], "")?;
                return Ok(obj_lit(vec![("applied", concatenate(&[arr(vec![v_keyThen.clone()]), v_port_10.clone()]))]));
            }
        } else if (truthy(&v_keyElse)) {
            v_port_12 = adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
            v_result = (method_call(v_params, &crate::lit!("validate"), &[v_keyElse.clone(), (*v_value).clone(), merge_then(&[(*v_params).clone()], vec![("keywordLocation", concat_then(&[v_port_12.clone()], vec![crate::lit!("else")])), ("parentSchema", V::Undef)])?], false, false, "params.validate")?);
            v_t_13 = member_lit(&v_result, "applied")?;
            v_port_14 = adapters::loop_port("items", &[(if (truthy(&v_t_13)) { v_t_13.clone() } else { arr(vec![]) })], "")?;
            return Ok(obj_lit(vec![("applied", concatenate(&[arr(vec![v_keyElse.clone()]), v_port_14.clone()]))]));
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
    let mut v_schemas: V = V::Undef;
    let mut v_applied: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_i_7: V = V::Undef;
    let mut v_schema_5: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    v_schemas = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("allOf")], "schema.get")?);
    if !(truthy(&v_schemas)) {
        return Ok(V::Undef);
    } else {
        v_applied = (adapters::loop_port("items", &[(or_not_iterable(adapters::lib_method("immutable.toArray", &[v_schemas.clone()], "schemas.toArray"))?)], "")?);
        if (truthy(&(adapters::port("immutable.List.isList", &[v_schemas.clone()], "List.isList")?))) {
            v_port_6 = adapters::port("immutable.items", &[v_schemas.clone()], "")?;
            v_i_7 = n(1.0_f64);
            while truthy(&compare("le", &v_i_7, &count(&v_port_6)?)?) {
                v_schema_5 = at(&v_port_6, &v_i_7)?;
                v_port_9 = adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
                v_t_10 = member_lit(&((method_call(v_params, &crate::lit!("validate"), &[v_schema_5.clone(), (*v_value).clone(), merge_then(&[(*v_params).clone()], vec![("keywordLocation", concat_then(&[v_port_9.clone()], vec![crate::lit!("allOf")])), ("parentSchema", V::Undef)])?], false, false, "params.validate")?)), "applied")?;
                v_port_11 = adapters::loop_port("items", &[(if (truthy(&v_t_10)) { v_t_10.clone() } else { arr(vec![]) })], "")?;
                v_port_12 = adapters::lib_method("immutable.push", &spread(&concatenate(&[arr(vec![v_applied.clone()]), v_port_11.clone()])), "applied.push")?;
                v_i_7 = add(&v_i_7, &n(1.0_f64))?;
            }
        }
        return Ok(obj_lit(vec![("applied", v_applied.clone())]));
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
    let mut v_schemas: V = V::Undef;
    let mut v_errorCount: V = V::Undef;
    let mut v_appliedSchema: V = V::Undef;
    let mut v_output: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_i_6: V = V::Undef;
    let mut v_schema_4: V = V::Undef;
    let mut v_context: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_made_9: V = V::Undef;
    let mut v_result: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_list_11: V = V::Undef;
    let mut v_acc_13: V = V::Undef;
    let mut v_i_12: V = V::Undef;
    let mut v_err: V = V::Undef;
    let mut v_called_15: V = V::Undef;
    v_schemas = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("anyOf")], "schema.get")?);
    if !(truthy(&v_schemas)) {
        return Ok(V::Undef);
    } else {
        v_errorCount = n(0.0_f64);
        v_appliedSchema = V::Undef;
        v_output = (class_new(class_ValidatorOutput_ValidatorOutput(), &[])?);
        if (truthy(&(adapters::port("immutable.List.isList", &[v_schemas.clone()], "List.isList")?))) {
            v_port_5 = adapters::port("immutable.items", &[v_schemas.clone()], "")?;
            v_i_6 = n(1.0_f64);
            while truthy(&compare("le", &v_i_6, &count(&v_port_5)?)?) {
                v_schema_4 = at(&v_port_5, &v_i_6)?;
                v_context = obj(vec![]);
                v_port_8 = adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?;
                v_made_9 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
                v_result = (method_call(v_params, &crate::lit!("validate"), &[v_schema_4.clone(), (*v_value).clone(), merge_then(&[(*v_params).clone()], vec![("keywordLocation", concat_then(&[v_port_8.clone()], vec![crate::lit!("anyOf")])), ("parentSchema", V::Undef), ("recursive", V::Bool(true)), ("output", v_made_9.clone()), ("context", v_context.clone())])?], false, false, "params.validate")?);
                if (truthy(&member_lit(&v_result, "valid")?)) {
                    v_errorCount = n(0.0_f64);
                    v_appliedSchema = v_schema_4.clone();
                } else {
                    v_errorCount = increment(&to_numeric(&v_errorCount)?)?;
                    v_port_10 = adapters::lib_method("immutable.forEach", &[member_lit(&v_result, "errors")?, proc_value(p_StandardValidators_standardValidators_value_lambda_19_lambda_62, vec![v_output.clone()], "")], "result.errors.forEach")?;
                    v_i_6 = add(&v_i_6, &n(1.0_f64))?;
                    continue;
                }
                break;
            }
        }
        if (truthy(&v_errorCount)) {
            v_list_11 = member_lit(&v_output, "errors")?;
            if (!(kind_is(&v_list_11, "list")) && !(kind_is(&property(&v_list_11, &crate::lit!("forEach"))?, "function"))) {
                return Err((adapters::port("js.new.TypeError", &[crate::lit!("output.errors.forEach is not a function")], "output.errors.forEach")?));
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
        return Ok(obj_lit(vec![("applied", arr(vec![v_appliedSchema.clone()]))]));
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
    let mut v_dependencies: V = V::Undef;
    let mut v_dependentSchemas: V = V::Undef;
    let mut v_dependentRequired: V = V::Undef;
    let mut v_applied: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    v_dependencies = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("dependencies")], "schema.get")?);
    v_dependentSchemas = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("dependentSchemas")], "schema.get")?);
    v_dependentRequired = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("dependentRequired")], "schema.get")?);
    if !(truthy(&(adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "Map.isMap")?))) {
        return Ok(V::Undef);
    } else if truthy(&{ let t = { let t = not(&V::Bool(truthy(&v_dependencies))); if truthy(&t) { not(&V::Bool(truthy(&v_dependentSchemas))) } else { t } }; if truthy(&t) { not(&V::Bool(truthy(&v_dependentRequired))) } else { t } }) {
        return Ok(V::Undef);
    } else {
        v_applied = arr(vec![]);
        v_port_6 = adapters::lib_method("immutable.forEach", &[(adapters::lib_method("immutable.keySeq", &[(*v_value).clone()], "value.keySeq")?), proc_value(p_StandardValidators_standardValidators_value_lambda_20_lambda_63, vec![v_dependencies.clone(), v_dependentSchemas.clone(), v_dependentRequired.clone(), (*v_value).clone(), v_applied.clone(), (*v_params).clone()], "")], "")?;
        return Ok(obj_lit(vec![("applied", v_applied.clone())]));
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
        let _ = put(&v_app, &crate::lit!("getValueType_jsonTypes_value"), obj_lit(vec![("string", crate::lit!("string")), ("number", crate::lit!("number")), ("boolean", crate::lit!("boolean"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("getValueType_jsonTypes_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// deduplicateByLast (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:65#deduplicateByLast
pub fn p_Validator_deduplicateByLast(bound: &[V], args: &[V]) -> R {
    let v_array = args.get(0).unwrap_or(&V::Undef);
    let mut v_map: V = V::Undef;
    let mut v_i_2: V = V::Undef;
    let mut v_item: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_map = (adapters::port("js.new.Map", &[], "")?);
    v_i_2 = n(1.0_f64);
    while truthy(&compare("le", &v_i_2, &count(v_array)?)?) {
        v_item = at(v_array, &v_i_2)?;
        v_t_4 = member_lit(&v_item, "id")?;
        if !(truthy(&v_t_4)) {
            v_t_4 = (adapters::port("js.Symbol", &[], "Symbol")?);
        }
        v_port_5 = adapters::port("js.set", &[v_map.clone(), v_t_4.clone(), v_item.clone()], "map.set")?;
        v_i_2 = add(&v_i_2, &n(1.0_f64))?;
    }
    return Ok((adapters::port("js.Array.from", &[(adapters::port("js.values", &[v_map.clone()], "map.values")?)], "Array.from")?));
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
    if (kind_is(&v_r_1, "error")) {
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
    let ao_undef = V::Undef;
    let v_type: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_register = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_validator = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_called_2: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if !(truthy(&(method_call(&member_lit(&v_register, "valueHandlers")?, &crate::lit!("has"), &[v_type.clone()], false, false, "register.valueHandlers.has")?))) {
        v_called_2 = method_call(&member_lit(&v_register, "valueHandlers")?, &crate::lit!("set"), &[v_type.clone(), arr(vec![])], false, false, "register.valueHandlers.set")?;
    }
    v_called_4 = method_call(&(method_call(&member_lit(&v_register, "valueHandlers")?, &crate::lit!("get"), &[v_type.clone()], false, false, "register.valueHandlers.get")?), &crate::lit!("push"), &[member_lit(&v_validator, "validate")?], false, false, "")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Validator_Validator_lambda_23 (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:132#Validator_Validator_lambda_23
pub fn p_Validator_Validator_lambda_23(bound: &[V], args: &[V]) -> R {
    crate::rt::reuse_call({ static SITE: u8 = 0; &SITE as *const u8 as usize }, bound, args, 2, "output", p_Validator_Validator_lambda_23_run)
}
fn p_Validator_Validator_lambda_23_run(bound: &[V], args: &[V]) -> R {
    let mut vl_afterAll: Vec<V> = Vec::new();
    let ao_undef = V::Undef;
    let v_schema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_value: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_params = if bound.is_empty() { arg(args, 2) } else { arg(args, 2) };
    let mut v_register = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 0) };
    let mut v_validators = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 1) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 2) };
    let mut v_t_2: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_scopedParams: V = V::Undef;
    let mut v_applied: V = V::Undef;
    let mut v_validator: V = V::Undef;
    let mut v_result: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_called_12: V = V::Undef;
    let mut v_valueType: V = V::Undef;
    let mut v_validators_14: V = V::Undef;
    let mut v_t_20: V = V::Undef;
    let mut v_called_19: V = V::Undef;
    let mut v_called_22: V = V::Undef;
    let mut v_acc_24: V = V::Undef;
    let mut v_i_23: V = V::Undef;
    let mut v_afterAllValidator: V = V::Undef;
    let mut v_ret_26: V = V::Undef;
    let mut v_called_27: V = V::Undef;
    if matches!(v_params, V::Undef) {
        v_params = (traced("Validator_makeParams", &[], p_Validator_makeParams)?);
    }
    v_t_2 = member_lit(&v_params, "context")?;
    v_t_4 = member_lit(&v_params, "output")?;
    if !(truthy(&v_t_4)) {
        v_t_4 = (class_new(class_ValidatorOutput_ValidatorOutput(), &[])?);
    }
    v_t_5 = member_lit(&v_params, "validate")?;
    v_scopedParams = merge_then(&[v_params.clone()], vec![("context", (if (truthy(&v_t_2)) { v_t_2.clone() } else { obj(vec![]) })), ("output", v_t_4.clone()), ("validate", (if (truthy(&v_t_5)) { v_t_5.clone() } else { member_lit(&v_scope_1, "validate")? }))])?;
    v_applied = arr(vec![]);
    let mut ao_it_port_6 = adapters::for_of(&[member_lit(&v_register, "handlers")?], "register.handlers")?;
    while let Some(ao_x) = ao_it_port_6.next_value()? {
        v_validator = ao_x;
        v_result = (call_text(&v_validator, &[v_schema.clone(), v_value.clone(), v_scopedParams.clone()], "validator")?);
        v_t_10 = (if ((strict_eq(&v_result, &V::Null)) || matches!(v_result, V::Undef)) { V::Undef } else { member_lit(&v_result, "applied")? });
        v_called_9 = crate::rt::push_items_or(&v_applied, &v_t_10, "applied.push")?;
        if (truthy(&(if ((strict_eq(&v_result, &V::Null)) || matches!(v_result, V::Undef)) { V::Undef } else { member_lit(&v_result, "afterAll")? }))) {
            vl_afterAll.push(member_lit(&v_result, "afterAll")?);
        }
        continue;
    }
    v_valueType = (traced("getValueType_getValueType", &[v_value.clone()], p_getValueType_getValueType)?);
    if (truthy(&v_valueType)) {
        v_validators_14 = (method_call(&member_lit(&v_register, "valueHandlers")?, &crate::lit!("get"), &[v_valueType.clone()], false, false, "register.valueHandlers.get")?);
        if (truthy(&v_validators_14)) {
            let mut ao_it_port_16 = adapters::for_of(&[v_validators_14.clone()], "validators")?;
            while let Some(ao_x) = ao_it_port_16.next_value()? {
                v_validator = ao_x;
                v_result = (call_text(&v_validator, &[v_schema.clone(), v_value.clone(), v_scopedParams.clone()], "validator")?);
                v_t_20 = (if ((strict_eq(&v_result, &V::Null)) || matches!(v_result, V::Undef)) { V::Undef } else { member_lit(&v_result, "applied")? });
                v_called_19 = crate::rt::push_items_or(&v_applied, &v_t_20, "applied.push")?;
                if (truthy(&(if ((strict_eq(&v_result, &V::Null)) || matches!(v_result, V::Undef)) { V::Undef } else { member_lit(&v_result, "afterAll")? }))) {
                    vl_afterAll.push(member_lit(&v_result, "afterAll")?);
                }
                continue;
            }
        }
    }
    if (!(true) && !(true)) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("afterAll.forEach is not a function")], "afterAll.forEach")?));
    } else {
        v_acc_24 = V::Null;
        for ao_e in vl_afterAll.iter() {
            v_afterAllValidator = ao_e.clone();
            v_ret_26 = V::Null;
            if (true) {
                v_called_27 = call_text(&v_afterAllValidator, &[obj_lit(vec![("context", member_lit(&v_scopedParams, "context")?), ("output", member_lit(&v_scopedParams, "output")?)])], "afterAllValidator")?;
            }
        }
        if (truthy(&member_lit(&member_lit(&v_scopedParams, "output")?, "errCount")?)) {
            return Ok(obj_lit(vec![("valid", V::Bool(false)), ("errors", member_lit(&member_lit(&v_scopedParams, "output")?, "errors")?), ("applied", v_applied.clone())]));
        } else {
            return Ok(obj_lit(vec![("valid", V::Bool(true)), ("value", v_value.clone()), ("applied", v_applied.clone())]));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Validator_Validator_lambda_24 (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:199#Validator_Validator_lambda_24
pub fn p_Validator_Validator_lambda_24(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_schema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_value: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let v_params: &V = (if bound.is_empty() { args.get(2) } else { args.get(2) }).unwrap_or(&ao_undef);
    let mut v_scope_1 = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 0) };
    let mut v_output: V = V::Undef;
    let mut v_obj_2: V = V::Undef;
    let mut v_obj_3: V = V::Undef;
    v_output = (class_new(class_ValidatorOutput_ValidatorOutput(), &[])?);
    v_obj_2 = member_lit(&v_scope_1, "validateValue")?;
    let _ = put(&v_obj_2, &crate::lit!("errors"), member_lit(&v_output, "errors")?).map(|_| V::Null)?;
    v_obj_3 = member_lit(&v_scope_1, "validateValue")?;
    let _ = put(&v_obj_3, &crate::lit!("annotations"), member_lit(&v_output, "annotations")?).map(|_| V::Null)?;
    return Ok(member_lit(&(call_text(&member_lit(&v_scope_1, "validate")?, &[v_schema.clone(), v_value.clone(), merge_then(&[obj_lit(vec![("instanceLocation", arr(vec![])), ("keywordLocation", arr(vec![]))]), (if (truthy(&v_params)) { v_params.clone() } else { obj(vec![]) })], vec![("output", v_output.clone())])?], "")?), "valid")?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isFiniteNumber (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:25#isFiniteNumber
pub fn p_ValidatorPlugin_isFiniteNumber(bound: &[V], args: &[V]) -> R {
    let v_n = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_2: V = V::Undef;
    v_t_2 = V::Bool(type_is(v_n, "number"));
    if truthy(&v_t_2) {
        v_t_2 = (adapters::port("js.Number.isFinite", &[(*v_n).clone()], "Number.isFinite")?);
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
    return Ok((if (truthy(&v_s)) { arith("pow", &n(10.0_f64), &member_lit(&v_s, "length")?)? } else { n(1.0_f64) }));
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
    if (kind_is(&v_r_1, "error")) {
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
    let ao_undef = V::Undef;
    let v_value: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_scope_1 = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_scope_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_baseRequired: V = V::Undef;
    let mut v_appliedRequired: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_baseEnum: V = V::Undef;
    let mut v_appliedEnum: V = V::Undef;
    let mut v_baseSet: V = V::Undef;
    let mut v_appliedSet: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_baseType: V = V::Undef;
    let mut v_appliedType: V = V::Undef;
    let mut v_t_20: V = V::Undef;
    let mut v_baseTypes: V = V::Undef;
    let mut v_t_24: V = V::Undef;
    let mut v_appliedTypes: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_r_35: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_r_38: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_baseMultipleOf: V = V::Undef;
    let mut v_r_41: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_port_44: V = V::Undef;
    let mut v_port_45: V = V::Undef;
    let mut v_port_46: V = V::Undef;
    let mut v_baseProperties: V = V::Undef;
    let mut v_appliedProperties: V = V::Undef;
    let mut v_port_48: V = V::Undef;
    let mut v_port_49: V = V::Undef;
    let mut v_port_50: V = V::Undef;
    let mut v_basePatterns: V = V::Undef;
    let mut v_appliedPatterns: V = V::Undef;
    let mut v_port_52: V = V::Undef;
    let mut v_port_53: V = V::Undef;
    let mut v_t_56: V = V::Undef;
    let mut v_isTuple: V = V::Undef;
    let mut v_base: V = V::Undef;
    let mut v_t_59: V = V::Undef;
    let mut v_merged: V = V::Undef;
    let mut v_port_61: V = V::Undef;
    let mut v_t_64: V = V::Undef;
    let mut v_port_66: V = V::Undef;
    let mut v_port_67: V = V::Undef;
    let mut v_port_68: V = V::Undef;
    let mut v_port_69: V = V::Undef;
    let mut v_t_72: V = V::Undef;
    let mut v_baseAddProps: V = V::Undef;
    let mut v_port_76: V = V::Undef;
    let mut v_port_77: V = V::Undef;
    let mut v_port_78: V = V::Undef;
    let mut v_port_80: V = V::Undef;
    let mut v_t_84: V = V::Undef;
    let mut v_port_85: V = V::Undef;
    let mut v_port_86: V = V::Undef;
    let mut v_port_87: V = V::Undef;
    let mut v_baseAnyOf: V = V::Undef;
    let mut v_t_90: V = V::Undef;
    let mut v_appliedAnyOf: V = V::Undef;
    let mut v_port_91: V = V::Undef;
    let mut v_port_92: V = V::Undef;
    let mut v_port_93: V = V::Undef;
    let mut v_port_94: V = V::Undef;
    let mut v_port_95: V = V::Undef;
    let mut v_port_96: V = V::Undef;
    let mut v_baseOneOf: V = V::Undef;
    let mut v_t_99: V = V::Undef;
    let mut v_appliedOneOf: V = V::Undef;
    let mut v_port_100: V = V::Undef;
    let mut v_port_101: V = V::Undef;
    let mut v_port_102: V = V::Undef;
    let mut v_port_103: V = V::Undef;
    let mut v_port_104: V = V::Undef;
    let mut v_t_108: V = V::Undef;
    let mut v_t_110: V = V::Undef;
    let mut v_port_112: V = V::Undef;
    let mut v_port_113: V = V::Undef;
    let mut v_port_114: V = V::Undef;
    v_scope_2 = obj(vec![]);
    if (true) {
        if (strict_eq(&v_key, &crate::lit!("required"))) {
            v_port_3 = adapters::port("immutable.List", &[], "List")?;
            v_baseRequired = (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("required"), v_port_3.clone()], "tmpSchema.get")?);
            v_appliedRequired = v_value.clone();
            v_port_5 = adapters::lib_method("immutable.toSet", &[v_baseRequired.clone()], "baseRequired.toSet")?;
            v_port_6 = adapters::lib_method("immutable.toSet", &[v_appliedRequired.clone()], "appliedRequired.toSet")?;
            v_port_8 = adapters::lib_method("immutable.toList", &[(adapters::lib_method("immutable.union", &[v_port_5.clone(), v_port_6.clone()], "")?)], "")?;
            v_port_9 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("required"), v_port_8.clone()], "tmpSchema.set")?;
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_9.clone()).map(|_| V::Null)?;
        } else if (strict_eq(&v_key, &crate::lit!("enum"))) {
            v_baseEnum = (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("enum")], "tmpSchema.get")?);
            v_appliedEnum = v_value.clone();
            if (truthy(&v_baseEnum)) {
                v_baseSet = (adapters::lib_method("immutable.toSet", &[v_baseEnum.clone()], "baseEnum.toSet")?);
                v_appliedSet = (adapters::lib_method("immutable.toSet", &[v_appliedEnum.clone()], "appliedEnum.toSet")?);
                v_port_14 = adapters::lib_method("immutable.toList", &[(adapters::lib_method("immutable.intersect", &[v_baseSet.clone(), v_appliedSet.clone()], "baseSet.intersect")?)], "")?;
                v_port_15 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("enum"), v_port_14.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_15.clone()).map(|_| V::Null)?;
            } else {
                v_port_16 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("enum"), v_appliedEnum.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_16.clone()).map(|_| V::Null)?;
            }
        } else if (strict_eq(&v_key, &crate::lit!("type"))) {
            if (truthy(&member_lit(&v_scope_1, "typeConflict")?)) {
            } else {
                v_baseType = (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("type")], "tmpSchema.get")?);
                v_appliedType = v_value.clone();
                if (truthy(&(adapters::port("immutable.List.isList", &[v_baseType.clone()], "List.isList")?))) {
                    v_t_20 = (adapters::lib_method("immutable.toArray", &[v_baseType.clone()], "baseType.toArray")?);
                } else {
                    v_t_20 = arr(vec![v_baseType.clone()]);
                }
                v_baseTypes = (adapters::port("immutable.Set", &[v_t_20.clone()], "Set")?);
                if (truthy(&(adapters::port("immutable.List.isList", &[v_appliedType.clone()], "List.isList")?))) {
                    v_t_24 = (adapters::lib_method("immutable.toArray", &[v_appliedType.clone()], "appliedType.toArray")?);
                } else {
                    v_t_24 = arr(vec![v_appliedType.clone()]);
                }
                v_appliedTypes = (adapters::port("immutable.Set", &[v_t_24.clone()], "Set")?);
                if (truthy(&(adapters::lib_method("immutable.has", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("type")], "tmpSchema.has")?))) {
                    v_baseTypes = (adapters::lib_method("immutable.intersect", &[v_baseTypes.clone(), v_appliedTypes.clone()], "baseTypes.intersect")?);
                } else {
                    v_baseTypes = v_appliedTypes.clone();
                }
                if (strict_eq(&(adapters::port("immutable.size", &[v_baseTypes.clone()], "")?), &n(1.0_f64))) {
                    v_port_29 = adapters::lib_method("immutable.first", &[v_baseTypes.clone()], "baseTypes.first")?;
                    v_port_30 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("type"), v_port_29.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_30.clone()).map(|_| V::Null)?;
                } else {
                    if (strict_eq(&(adapters::port("immutable.size", &[v_baseTypes.clone()], "")?), &n(0.0_f64))) {
                        let _ = put(&v_scope_1, &crate::lit!("typeConflict"), V::Bool(true)).map(|_| V::Null)?;
                    } else {
                        v_port_32 = adapters::lib_method("immutable.toList", &[v_baseTypes.clone()], "baseTypes.toList")?;
                        v_port_33 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("type"), v_port_32.clone()], "tmpSchema.set")?;
                        let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_33.clone()).map(|_| V::Null)?;
                    }
                }
            }
        } else if truthy(&{ let t = { let t = { let t = V::Bool(strict_eq(&v_key, &crate::lit!("minLength"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("minItems"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("minimum"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("exclusiveMinimum"))) } }) {
            v_r_35 = p_ValidatorPlugin_findMax(&[], &[(adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone()], "tmpSchema.get")?), v_value.clone()])?;
            v_port_36 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_r_35.clone()], "tmpSchema.set")?;
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_36.clone()).map(|_| V::Null)?;
        } else if truthy(&{ let t = { let t = { let t = V::Bool(strict_eq(&v_key, &crate::lit!("maxLength"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("maxItems"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("maximum"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("exclusiveMaximum"))) } }) {
            v_r_38 = p_ValidatorPlugin_findMin(&[], &[(adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone()], "tmpSchema.get")?), v_value.clone()])?;
            v_port_39 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_r_38.clone()], "tmpSchema.set")?;
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_39.clone()).map(|_| V::Null)?;
        } else if (strict_eq(&v_key, &crate::lit!("multipleOf"))) {
            v_baseMultipleOf = (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("multipleOf")], "tmpSchema.get")?);
            if ((type_is(&v_baseMultipleOf, "number")) && (type_is(&v_value, "number"))) {
                v_r_41 = traced("ValidatorPlugin_findLeastCommonMultiple", &[].into_iter().chain(spread(&arr(vec![v_baseMultipleOf.clone(), v_value.clone()]))).collect::<Vec<V>>(), p_ValidatorPlugin_findLeastCommonMultiple)?;
                if (kind_is(&v_r_41, "error")) {
                    return Ok(v_r_41.clone());
                } else {
                    v_port_42 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("multipleOf"), v_r_41.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_42.clone()).map(|_| V::Null)?;
                }
            } else {
                v_port_43 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("multipleOf"), v_value.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_43.clone()).map(|_| V::Null)?;
            }
        } else if (strict_eq(&v_key, &crate::lit!("uniqueItems"))) {
            v_port_44 = adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("uniqueItems"), V::Bool(false)], "tmpSchema.get")?;
            v_port_45 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("uniqueItems"), (if (truthy(&v_port_44)) { v_port_44.clone() } else { v_value.clone() })], "tmpSchema.set")?;
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_45.clone()).map(|_| V::Null)?;
        } else if (strict_eq(&v_key, &crate::lit!("properties"))) {
            v_port_46 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
            v_baseProperties = (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("properties"), v_port_46.clone()], "tmpSchema.get")?);
            v_appliedProperties = v_value.clone();
            let _ = put(&v_scope_2, &crate::lit!("newProperties"), v_baseProperties.clone()).map(|_| V::Null)?;
            v_port_48 = adapters::lib_method("immutable.forEach", &[v_appliedProperties.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_64, vec![v_scope_2.clone()], "")], "appliedProperties.forEach")?;
            v_port_49 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("properties"), member_lit(&v_scope_2, "newProperties")?], "tmpSchema.set")?;
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_49.clone()).map(|_| V::Null)?;
        } else if (strict_eq(&v_key, &crate::lit!("patternProperties"))) {
            v_port_50 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
            v_basePatterns = (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("patternProperties"), v_port_50.clone()], "tmpSchema.get")?);
            v_appliedPatterns = v_value.clone();
            let _ = put(&v_scope_2, &crate::lit!("newPatterns"), v_basePatterns.clone()).map(|_| V::Null)?;
            v_port_52 = adapters::lib_method("immutable.forEach", &[v_appliedPatterns.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_65, vec![v_scope_2.clone()], "")], "appliedPatterns.forEach")?;
            v_port_53 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("patternProperties"), member_lit(&v_scope_2, "newPatterns")?], "tmpSchema.set")?;
            let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_53.clone()).map(|_| V::Null)?;
        } else if ((strict_eq(&v_key, &crate::lit!("items"))) || (strict_eq(&v_key, &crate::lit!("prefixItems")))) {
            v_t_56 = (adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?);
            if (truthy(&v_t_56)) {
                v_t_56 = (adapters::lib_method("immutable.every", &[v_value.clone(), declared_value(export_value(p_CommonTypings_isSomeSchema, "isSomeSchema", "CommonTypings_isSomeSchema"), p_CommonTypings_isSomeSchema as ProcFn)], "value.every")?);
            }
            v_isTuple = v_t_56.clone();
            v_base = (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone()], "tmpSchema.get")?);
            v_t_59 = v_isTuple.clone();
            if (truthy(&v_t_59)) {
                v_t_59 = (adapters::port("immutable.List.isList", &[v_base.clone()], "List.isList")?);
            }
            if (truthy(&v_t_59)) {
                v_merged = (adapters::lib_method("immutable.map", &[v_base.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_66, vec![v_value.clone()], "")], "base.map")?);
                v_port_61 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_merged.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_61.clone()).map(|_| V::Null)?;
            } else {
                v_t_64 = (adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?);
                if (truthy(&v_t_64)) {
                    v_t_64 = (adapters::port("immutable.Map.isMap", &[v_base.clone()], "Map.isMap")?);
                }
                if (truthy(&v_t_64)) {
                    v_port_66 = adapters::port("immutable.OrderedMap", &[obj_lit(vec![("allOf", (adapters::port("immutable.List", &[arr(vec![v_base.clone(), v_value.clone()])], "List")?))])], "OrderedMap")?;
                    v_port_67 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_port_66.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_67.clone()).map(|_| V::Null)?;
                } else {
                    v_port_68 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_value.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_68.clone()).map(|_| V::Null)?;
                }
            }
        } else if (strict_eq(&v_key, &crate::lit!("additionalProperties"))) {
            if (strict_eq(&v_value, &V::Bool(false))) {
                v_port_69 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("additionalProperties"), V::Bool(false)], "tmpSchema.set")?;
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_69.clone()).map(|_| V::Null)?;
            } else {
                v_t_72 = (adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?);
                if (truthy(&v_t_72)) {
                    v_t_72 = V::Bool(!strict_eq(&(adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("additionalProperties")], "tmpSchema.get")?), &V::Bool(false)));
                }
                if (truthy(&v_t_72)) {
                    v_baseAddProps = (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("additionalProperties")], "tmpSchema.get")?);
                    if (truthy(&(adapters::port("immutable.Map.isMap", &[v_baseAddProps.clone()], "Map.isMap")?))) {
                        v_port_76 = adapters::port("immutable.OrderedMap", &[obj_lit(vec![("allOf", (adapters::port("immutable.List", &[arr(vec![v_baseAddProps.clone(), v_value.clone()])], "List")?))])], "OrderedMap")?;
                        v_port_77 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("additionalProperties"), v_port_76.clone()], "tmpSchema.set")?;
                        let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_77.clone()).map(|_| V::Null)?;
                    } else {
                        v_port_78 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("additionalProperties"), v_value.clone()], "tmpSchema.set")?;
                        let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_78.clone()).map(|_| V::Null)?;
                    }
                } else {
                    if !(truthy(&(adapters::lib_method("immutable.has", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("additionalProperties")], "tmpSchema.has")?))) {
                        v_port_80 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("additionalProperties"), v_value.clone()], "tmpSchema.set")?;
                        let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_80.clone()).map(|_| V::Null)?;
                    }
                }
            }
        } else if (strict_eq(&v_key, &crate::lit!("const"))) {
            v_t_84 = (adapters::lib_method("immutable.has", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("const")], "tmpSchema.has")?);
            if (truthy(&v_t_84)) {
                v_t_84 = not(&V::Bool(truthy(&(adapters::port("immutable.is", &[(adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("const")], "tmpSchema.get")?), v_value.clone()], "is")?))));
            }
            if (truthy(&v_t_84)) {
                v_port_85 = adapters::lib_method("immutable.update", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("allOf"), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_67, vec![v_value.clone()], "")], "tmpSchema.update")?;
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_85.clone()).map(|_| V::Null)?;
            } else {
                v_port_86 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("const"), v_value.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_86.clone()).map(|_| V::Null)?;
            }
        } else if truthy(&{ let t = { let t = { let t = { let t = { let t = { let t = { let t = V::Bool(strict_eq(&v_key, &crate::lit!("allOf"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("not"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("if"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("then"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("else"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("dependentSchemas"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("$defs"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key, &crate::lit!("definitions"))) } }) {
        } else if (strict_eq(&v_key, &crate::lit!("anyOf"))) {
            v_port_87 = adapters::port("immutable.List", &[], "List")?;
            v_baseAnyOf = (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("anyOf"), v_port_87.clone()], "tmpSchema.get")?);
            if (strict_eq(&v_key, &crate::lit!("anyOf"))) {
                v_t_90 = v_value.clone();
            } else {
                v_t_90 = (adapters::port("immutable.List", &[], "List")?);
            }
            v_appliedAnyOf = v_t_90.clone();
            if truthy(&compare("gt", &member_lit(&v_appliedAnyOf, "size")?, &n(0.0_f64))?) {
                if truthy(&compare("gt", &member_lit(&v_baseAnyOf, "size")?, &n(0.0_f64))?) {
                    v_port_91 = adapters::port("immutable.OrderedMap", &[obj_lit(vec![("anyOf", v_baseAnyOf.clone())])], "OrderedMap")?;
                    v_port_92 = adapters::port("immutable.OrderedMap", &[obj_lit(vec![("anyOf", v_appliedAnyOf.clone())])], "OrderedMap")?;
                    v_port_93 = adapters::port("immutable.List", &[arr(vec![v_port_91.clone(), v_port_92.clone()])], "List")?;
                    v_port_94 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("anyOf"), v_port_93.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_94.clone()).map(|_| V::Null)?;
                } else {
                    v_port_95 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("anyOf"), v_appliedAnyOf.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_95.clone()).map(|_| V::Null)?;
                }
            }
        } else if (strict_eq(&v_key, &crate::lit!("oneOf"))) {
            v_port_96 = adapters::port("immutable.List", &[], "List")?;
            v_baseOneOf = (adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("oneOf"), v_port_96.clone()], "tmpSchema.get")?);
            if (strict_eq(&v_key, &crate::lit!("oneOf"))) {
                v_t_99 = v_value.clone();
            } else {
                v_t_99 = (adapters::port("immutable.List", &[], "List")?);
            }
            v_appliedOneOf = v_t_99.clone();
            if truthy(&compare("gt", &member_lit(&v_appliedOneOf, "size")?, &n(0.0_f64))?) {
                if truthy(&compare("gt", &member_lit(&v_baseOneOf, "size")?, &n(0.0_f64))?) {
                    v_port_100 = adapters::port("immutable.OrderedMap", &[obj_lit(vec![("oneOf", v_baseOneOf.clone())])], "OrderedMap")?;
                    v_port_101 = adapters::port("immutable.OrderedMap", &[obj_lit(vec![("oneOf", v_appliedOneOf.clone())])], "OrderedMap")?;
                    v_port_102 = adapters::port("immutable.List", &[arr(vec![v_port_100.clone(), v_port_101.clone()])], "List")?;
                    v_port_103 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("oneOf"), v_port_102.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_103.clone()).map(|_| V::Null)?;
                } else {
                    v_port_104 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, crate::lit!("oneOf"), v_appliedOneOf.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_104.clone()).map(|_| V::Null)?;
                }
            }
        } else if (strict_eq(&v_key, &crate::lit!("$ref"))) {
        } else {
            v_t_108 = (adapters::lib_method("immutable.has", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone()], "tmpSchema.has")?);
            if (truthy(&v_t_108)) {
                v_t_108 = (adapters::port("immutable.Map.isMap", &[(adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone()], "tmpSchema.get")?)], "Map.isMap")?);
            }
            v_t_110 = v_t_108.clone();
            if (truthy(&v_t_110)) {
                v_t_110 = (adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?);
            }
            if (truthy(&v_t_110)) {
                v_port_112 = adapters::lib_method("immutable.mergeDeep", &[(adapters::lib_method("immutable.get", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone()], "tmpSchema.get")?), v_value.clone()], "")?;
                v_port_113 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_port_112.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1, &crate::lit!("tmpSchema"), v_port_113.clone()).map(|_| V::Null)?;
            } else {
                v_port_114 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_1, "tmpSchema")?, v_key.clone(), v_value.clone()], "tmpSchema.set")?;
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
    let mut v_ownKey: V = V::Undef;
    let mut v_opt_5: V = V::Undef;
    let mut v_result: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_applicableSchema: V = V::Undef;
    let mut v_errors: V = V::Undef;
    if !(truthy(&member(v_props, &crate::lit!("validate"))?)) {
        return Ok(obj(vec![]));
    } else {
        if ((strict_eq(&member(v_props, &crate::lit!("storeKeys"))?, &V::Null)) || matches!(member(v_props, &crate::lit!("storeKeys"))?, V::Undef)) {
            v_opt_2 = V::Undef;
        } else {
            v_opt_2 = (adapters::lib_method("immutable.last", &[member(v_props, &crate::lit!("storeKeys"))?], "props.storeKeys?.last")?);
        }
        v_ownKey = v_opt_2.clone();
        if ((strict_eq(&member(v_props, &crate::lit!("storeKeys"))?, &V::Null)) || matches!(member(v_props, &crate::lit!("storeKeys"))?, V::Undef)) {
            v_opt_5 = V::Undef;
        } else {
            v_opt_5 = (adapters::lib_method("immutable.toArray", &[member(v_props, &crate::lit!("storeKeys"))?], "props.storeKeys?.toArray")?);
        }
        v_result = (method_call(v_props, &crate::lit!("validate"), &[member(v_props, &crate::lit!("schema"))?, member(v_props, &crate::lit!("value"))?, obj_lit(vec![("instanceLocation", (if (truthy(&v_opt_5)) { v_opt_5.clone() } else { arr(vec![]) })), ("keywordLocation", arr(vec![])), ("instanceKey", v_ownKey.clone()), ("parentSchema", member(v_props, &crate::lit!("parentSchema"))?), ("resource", member(v_props, &crate::lit!("resource"))?)])], false, false, "props.validate")?);
        v_t_6 = member_lit(&v_result, "applied")?;
        v_port_7 = adapters::loop_port("items", &[(if (truthy(&v_t_6)) { v_t_6.clone() } else { arr(vec![]) })], "")?;
        v_applicableSchema = (traced("ValidatorPlugin_mergeSchemas", &[member(v_props, &crate::lit!("schema"))?].into_iter().chain(spread(&v_port_7)).collect::<Vec<V>>(), p_ValidatorPlugin_mergeSchemas)?);
        if (truthy(&member_lit(&v_result, "valid")?)) {
            return Ok(obj_lit(vec![("valid", V::Bool(true)), ("schema", v_applicableSchema.clone())]));
        } else {
            v_errors = (traced("createMap_createOrdered", &[member_lit(&v_result, "errors")?], p_createMap_createOrdered)?);
            return Ok(obj_lit(vec![("valid", V::Bool(false)), ("errors", v_errors.clone()), ("schema", v_applicableSchema.clone())]));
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
    let mut v_val: V = V::Undef;
    let mut v_acc_5: V = V::Undef;
    let mut v_i_4: V = V::Undef;
    let mut v_entry: V = V::Undef;
    let mut v_existing: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_acc_11: V = V::Undef;
    let mut v_i_10: V = V::Undef;
    v_scope_1 = obj(vec![]);
    v_arrInterop = (if (kind_is(v_arr, "list")) { obj_lit(vec![("size", length_of(v_arr)), ("get", proc_value(p_ArrayValidator_findDuplicates_lambda_68, vec![(*v_arr).clone()], "get"))]) } else { (*v_arr).clone() });
    v_seen = arr(vec![]);
    v_i_2 = n(0.0_f64);
    while (true) {
        if truthy(&not(&compare("lt", &v_i_2, &member_lit(&v_arrInterop, "size")?)?)) {
        } else {
            v_val = (adapters::lib_method("immutable.get", &[v_arrInterop.clone(), v_i_2.clone()], "arrInterop.get")?);
            if (!(kind_is(&v_seen, "list")) && !(kind_is(&property(&v_seen, &crate::lit!("find"))?, "function"))) {
            } else {
                v_acc_5 = V::Null;
                v_i_4 = n(1.0_f64);
                while truthy(&compare("le", &v_i_4, &count(&coalesce(&v_seen, &arr(vec![])))?)?) {
                    v_entry = at(&v_seen, &v_i_4)?;
                    if (truthy(&(call_text(v_isEqual, &[member_lit(&v_entry, "value")?, v_val.clone()], "isEqual")?))) {
                        v_acc_5 = v_entry.clone();
                    } else {
                        v_i_4 = add(&v_i_4, &n(1.0_f64))?;
                        continue;
                    }
                    break;
                }
                v_existing = v_acc_5.clone();
                if (truthy(&v_existing)) {
                    v_port_8 = adapters::lib_method("immutable.push", &[member_lit(&v_existing, "indexes")?, v_i_2.clone()], "existing.indexes.push")?;
                } else {
                    v_called_9 = method_call(&v_seen, &crate::lit!("push"), &[obj_lit(vec![("value", v_val.clone()), ("indexes", arr(vec![v_i_2.clone()]))])], false, false, "seen.push")?;
                }
                v_i_2 = increment(&to_numeric(&v_i_2)?)?;
                continue;
            }
            return Err((adapters::port("js.new.TypeError", &[crate::lit!("seen.find is not a function")], "seen.find")?));
        }
        break;
    }
    if (!(kind_is(&v_seen, "list")) && !(kind_is(&property(&v_seen, &crate::lit!("filter"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("seen.filter is not a function")], "seen.filter")?));
    } else {
        v_acc_11 = arr(vec![]);
        v_i_10 = n(1.0_f64);
        while truthy(&compare("le", &v_i_10, &count(&coalesce(&v_seen, &arr(vec![])))?)?) {
            v_entry = at(&v_seen, &v_i_10)?;
            if truthy(&compare("gt", &member_lit(&member_lit(&v_entry, "indexes")?, "length")?, &n(1.0_f64))?) {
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
    let mut v_itemsTmp: V = V::Undef;
    let mut v_prefixItemsTmp: V = V::Undef;
    let mut v_additionalItemsTmp: V = V::Undef;
    let mut v_prefixItems: V = V::Undef;
    let mut v_items: V = V::Undef;
    let mut v_additionalItemsAllowed: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    v_itemsTmp = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("items")], "schema.get")?);
    v_prefixItemsTmp = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("prefixItems")], "schema.get")?);
    v_additionalItemsTmp = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("additionalItems")], "schema.get")?);
    v_prefixItems = V::Undef;
    v_items = V::Undef;
    v_additionalItemsAllowed = V::Bool(true);
    v_t_5 = not(&is_undefined(&v_prefixItemsTmp));
    if truthy(&v_t_5) {
        v_t_5 = (adapters::port("immutable.List.isList", &[v_prefixItemsTmp.clone()], "List.isList")?);
    }
    if (truthy(&v_t_5)) {
        v_prefixItems = v_prefixItemsTmp.clone();
        if (strict_eq(&v_itemsTmp, &V::Bool(false))) {
            v_additionalItemsAllowed = V::Bool(false);
        } else if ((type_is(&v_itemsTmp, "object")) && (!strict_eq(&v_itemsTmp, &V::Null))) {
            v_items = v_itemsTmp.clone();
        }
    } else {
        if (truthy(&(adapters::port("immutable.List.isList", &[v_itemsTmp.clone()], "List.isList")?))) {
            v_prefixItems = v_itemsTmp.clone();
            if (strict_eq(&v_additionalItemsTmp, &V::Bool(false))) {
                v_additionalItemsAllowed = V::Bool(false);
            } else if ((type_is(&v_additionalItemsTmp, "object")) && (!strict_eq(&v_additionalItemsTmp, &V::Null))) {
                v_items = v_additionalItemsTmp.clone();
            }
        } else if ((type_is(&v_itemsTmp, "object")) && (!strict_eq(&v_itemsTmp, &V::Null))) {
            v_items = v_itemsTmp.clone();
        } else if (strict_eq(&v_itemsTmp, &V::Bool(false))) {
            v_additionalItemsAllowed = V::Bool(false);
        }
    }
    return Ok(obj_lit(vec![("prefixItems", v_prefixItems.clone()), ("items", v_items.clone()), ("additionalItemsAllowed", v_additionalItemsAllowed.clone())]));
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
    if !(truthy(&(if (truthy(&v_port_1)) { v_port_1.clone() } else { V::Bool(kind_is(v_value, "list")) }))) {
        return Ok(V::Undef);
    } else {
        if (truthy(&member(v_params, &crate::lit!("recursive"))?)) {
            v_r_2 = traced("ArrayValidator_validateItems", &[(*v_schema).clone(), (*v_value).clone(), (*v_params).clone()], p_ArrayValidator_validateItems)?;
            if (kind_is(&v_r_2, "error")) {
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
    let mut v_r_2: V = V::Undef;
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::lib_method("immutable.some", &[arr(vec![crate::lit!("contains"), crate::lit!("minContains"), crate::lit!("maxContains")]), proc_value(p_ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_69, vec![(*v_schema).clone()], "")], "")?)))))? {
        return Ok(V::Undef);
    } else {
        v_r_2 = traced("ArrayValidator_validateContains", &[(*v_schema).clone(), (*v_value).clone(), (*v_params).clone()], p_ArrayValidator_validateContains)?;
        if (kind_is(&v_r_2, "error")) {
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
    let mut v_r_2: V = V::Undef;
    if crate::rt::memo_test({ static SITE: u8 = 0; &SITE as *const u8 as usize }, v_schema, || Ok(!(truthy(&(adapters::lib_method("immutable.has", &[(*v_schema).clone(), crate::lit!("uniqueItems")], "schema.has")?)))))? {
        return Ok(V::Undef);
    } else {
        v_r_2 = traced("ArrayValidator_validateUniqueItems", &[(*v_schema).clone(), (*v_value).clone(), (*v_params).clone()], p_ArrayValidator_validateUniqueItems)?;
        if (kind_is(&v_r_2, "error")) {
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
    let mut v_r_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    if (!strict_eq(&(method_call(v_schema, &crate::lit!("get"), &[crate::lit!("format")], false, false, "schema.get")?), &crate::lit!("email"))) {
        return Ok(V::Undef);
    } else {
        if !(truthy(&(traced("EmailValidator_validateEmail", &[(*v_value).clone()], p_EmailValidator_validateEmail)?))) {
            v_r_5 = traced("toPointer_toPointer", &[concat_then(&[(adapters::loop_port("items", &[member(v_params, &crate::lit!("keywordLocation"))?], "params.keywordLocation")?)], vec![crate::lit!("format")])], p_toPointer_toPointer)?;
            if (kind_is(&v_r_5, "error")) {
                return Ok(v_r_5.clone());
            } else {
                v_r_6 = traced("toPointer_toPointer", &[member(v_params, &crate::lit!("instanceLocation"))?], p_toPointer_toPointer)?;
                if (kind_is(&v_r_6, "error")) {
                    return Ok(v_r_6.clone());
                } else {
                    v_called_3 = method_call(&member(v_params, &crate::lit!("output"))?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("email-invalid")), ("keywordLocation", v_r_5.clone()), ("instanceLocation", v_r_6.clone())])], false, false, "params.output.addError")?;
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
    return Ok((if (truthy(&v_s)) { arith("pow", &n(10.0_f64), &member_lit(&v_s, "length")?)? } else { n(1.0_f64) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ObjectValidator_validateObject_lambda_32 (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:22#ObjectValidator_validateObject_lambda_32
pub fn p_ObjectValidator_validateObject_lambda_32(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_key: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_schemaProperties = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_opt_2: V = V::Undef;
    if ((strict_eq(&v_schemaProperties, &V::Null)) || matches!(v_schemaProperties, V::Undef)) {
        v_opt_2 = V::Undef;
    } else {
        v_opt_2 = (adapters::lib_method("immutable.indexOf", &[v_schemaProperties.clone(), v_key.clone()], "schemaProperties?.indexOf")?);
    }
    if (strict_eq(&v_opt_2, &n(-1.0_f64))) {
        let _ = put(&v_scope_1, &crate::lit!("hasAdditional"), V::Bool(true)).map(|_| V::Null)?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ObjectValidator_validateObject_lambda_33 (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:38#ObjectValidator_validateObject_lambda_33
pub fn p_ObjectValidator_validateObject_lambda_33(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_key: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_params = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_propertyNames = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_port_2 = adapters::lib_method("immutable.set", &[v_propertyNames.clone(), crate::lit!("type"), crate::lit!("string")], "propertyNames.set")?;
    v_port_3 = adapters::loop_port("items", &[member_lit(&v_params, "keywordLocation")?], "params.keywordLocation")?;
    v_called_1 = method_call(&v_params, &crate::lit!("validate"), &[v_port_2.clone(), v_key.clone(), merge_then(&[v_params.clone()], vec![("keywordLocation", concat_then(&[v_port_3.clone()], vec![crate::lit!("propertyNames")]))])?], false, false, "params.validate")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ObjectValidator_validateObject_lambda_34 (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:51#ObjectValidator_validateObject_lambda_34
pub fn p_ObjectValidator_validateObject_lambda_34(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_subSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_isRealObject = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_params = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_schema = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_t_3: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_val: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_obj_10: V = V::Undef;
    let mut v_was_11: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    if (!(truthy(&v_subSchema)) || !(type_is(&v_key, "string"))) {
        return Ok(V::Undef);
    } else {
        if (truthy(&v_isRealObject)) {
            v_t_3 = (adapters::port("immutable.Map.isMap", &[v_value.clone()], "ImmutableMap.isMap")?);
            if !(truthy(&v_t_3)) {
                v_t_3 = (adapters::port("immutable.Record.isRecord", &[v_value.clone()], "Record.isRecord")?);
            }
            if (truthy(&v_t_3)) {
                v_t_5 = (adapters::lib_method("immutable.get", &[v_value.clone(), v_key.clone()], "value.get")?);
            } else {
                v_t_5 = member(&v_value, &v_key)?;
            }
            v_t_6 = v_t_5.clone();
        } else {
            v_t_6 = V::Undef;
        }
        v_val = v_t_6.clone();
        v_port_8 = adapters::loop_port("items", &[member_lit(&v_params, "keywordLocation")?], "params.keywordLocation")?;
        v_port_9 = adapters::loop_port("items", &[member_lit(&v_params, "instanceLocation")?], "params.instanceLocation")?;
        v_called_7 = method_call(&v_params, &crate::lit!("validate"), &[v_subSchema.clone(), v_val.clone(), merge_then(&[v_params.clone()], vec![("parentSchema", v_schema.clone()), ("keywordLocation", concat_then(&[v_port_8.clone()], vec![crate::lit!("properties"), v_key.clone()])), ("instanceLocation", concat_then(&[v_port_9.clone()], vec![v_key.clone()])), ("instanceKey", v_key.clone()), ("context", obj(vec![]))])?], false, false, "params.validate")?;
        v_obj_10 = member_lit(&v_params, "context")?;
        v_was_11 = member_lit(&v_obj_10, "evaluatedProperties")?;
        if !(truthy(&v_was_11)) {
            v_was_11 = (adapters::port("js.new.Map", &[], "")?);
            let _ = put(&v_obj_10, &crate::lit!("evaluatedProperties"), v_was_11.clone()).map(|_| V::Null)?;
        }
        if !(truthy(&(adapters::lib_method("immutable.has", &[member_lit(&member_lit(&v_params, "context")?, "evaluatedProperties")?, v_key.clone()], "params.context.evaluatedProperties.has")?))) {
            v_port_14 = adapters::lib_method("immutable.set", &[member_lit(&member_lit(&v_params, "context")?, "evaluatedProperties")?, v_key.clone(), arr(vec![])], "params.context.evaluatedProperties.set")?;
        }
        v_port_16 = adapters::lib_method("immutable.push", &[(adapters::lib_method("immutable.get", &[member_lit(&member_lit(&v_params, "context")?, "evaluatedProperties")?, v_key.clone()], "params.context.evaluatedProperties.get")?), v_subSchema.clone()], "")?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ObjectValidator_validateObject_lambda_35 (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:83#ObjectValidator_validateObject_lambda_35
pub fn p_ObjectValidator_validateObject_lambda_35(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_subSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_params = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_obj_1: V = V::Undef;
    let mut v_was_2: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    if !(type_is(&v_key, "string")) {
        return Ok(V::Undef);
    } else {
        v_obj_1 = member_lit(&v_params, "context")?;
        v_was_2 = member_lit(&v_obj_1, "evaluatedProperties")?;
        if !(truthy(&v_was_2)) {
            v_was_2 = (adapters::port("js.new.Map", &[], "")?);
            let _ = put(&v_obj_1, &crate::lit!("evaluatedProperties"), v_was_2.clone()).map(|_| V::Null)?;
        }
        if !(truthy(&(adapters::lib_method("immutable.has", &[member_lit(&member_lit(&v_params, "context")?, "evaluatedProperties")?, v_key.clone()], "params.context.evaluatedProperties.has")?))) {
            v_port_5 = adapters::lib_method("immutable.set", &[member_lit(&member_lit(&v_params, "context")?, "evaluatedProperties")?, v_key.clone(), arr(vec![])], "params.context.evaluatedProperties.set")?;
        }
        v_port_7 = adapters::lib_method("immutable.push", &[(adapters::lib_method("immutable.get", &[member_lit(&member_lit(&v_params, "context")?, "evaluatedProperties")?, v_key.clone()], "params.context.evaluatedProperties.get")?), v_subSchema.clone()], "")?;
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
    if !(truthy(v_schema)) {
        return Ok(V::Undef);
    } else {
        v_r_1 = traced("ObjectValidator_validateObject", &[(*v_schema).clone(), (*v_value).clone(), (*v_params).clone()], p_ObjectValidator_validateObject)?;
        if (kind_is(&v_r_1, "error")) {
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
    let ao_undef = V::Undef;
    let v_err: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_output = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    return Ok((method_call(&v_output, &crate::lit!("addError"), &[v_err.clone()], false, false, "output.addError")?));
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
    let mut v_oneOfSchemas: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    if ((strict_eq(v_schema, &V::Null)) || truthy(&is_undefined(v_schema))) {
        v_opt_2 = V::Undef;
    } else {
        v_opt_2 = (adapters::lib_method("immutable.get", &[(*v_schema).clone(), crate::lit!("oneOf")], "schema?.get")?);
    }
    v_oneOfSchemas = v_opt_2.clone();
    if !(truthy(&v_oneOfSchemas)) {
        return Ok(V::Undef);
    } else {
        v_r_3 = traced("OneOfValidator_validateOneOf", &[v_oneOfSchemas.clone(), (*v_value).clone(), merge_then(&[(*v_params).clone()], vec![("recursive", V::Bool(true))])?], p_OneOfValidator_validateOneOf)?;
        if (kind_is(&v_r_3, "error")) {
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
    let mut v_parentSchema: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_opt_9: V = V::Undef;
    let mut v_requiredList: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_ownKey: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("parentSchema"), &V::Null)?;
    v_parentSchema = (member(v_arg_0, &crate::lit!("parentSchema"))?);
    v_schema = (member(v_arg_0, &crate::lit!("schema"))?);
    v_storeKeys = (member(v_arg_0, &crate::lit!("storeKeys"))?);
    v_value = (member(v_arg_0, &crate::lit!("value"))?);
    v_errors = (member(v_arg_0, &crate::lit!("errors"))?);
    v_valid = (member(v_arg_0, &crate::lit!("valid"))?);
    if ((strict_eq(&v_parentSchema, &V::Null)) || matches!(v_parentSchema, V::Undef)) {
        v_opt_9 = V::Undef;
    } else {
        v_opt_9 = (adapters::lib_method("immutable.get", &[v_parentSchema.clone(), crate::lit!("required")], "parentSchema?.get")?);
    }
    v_requiredList = v_opt_9.clone();
    v_t_11 = { let t = not(&V::Bool(truthy(&v_schema))); if truthy(&t) { t } else { not(&V::Bool(truthy(&v_requiredList))) } };
    if truthy(&not(&v_t_11)) {
        v_t_11 = not(&V::Bool(truthy(&(adapters::port("immutable.List.isList", &[v_requiredList.clone()], "List.isList")?))));
    }
    if ((truthy(&v_t_11)) || !(truthy(&v_storeKeys))) {
        return Ok(obj_lit(vec![("required", V::Bool(false))]));
    } else {
        v_ownKey = (adapters::lib_method("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?);
        v_t_14 = not(&V::Bool(type_is(&v_ownKey, "string")));
        if truthy(&not(&v_t_14)) {
            v_t_14 = not(&V::Bool(truthy(&(adapters::lib_method("immutable.contains", &[v_requiredList.clone(), v_ownKey.clone()], "requiredList.contains")?))));
        }
        if (truthy(&v_t_14)) {
            return Ok(obj_lit(vec![("required", V::Bool(false))]));
        } else {
            if !(truthy(&(traced("RequiredValidator_checkValueExists", &[((adapters::lib_method("immutable.get", &[v_schema.clone(), crate::lit!("type")], "schema.get")?)), v_value.clone()], p_RequiredValidator_checkValueExists)?))) {
                v_valid = V::Bool(false);
                v_t_18 = v_errors.clone();
                if !(truthy(&v_t_18)) {
                    v_t_18 = (adapters::port("immutable.List", &[arr(vec![])], "List")?);
                }
                v_port_19 = adapters::port("immutable.Map", &[obj_lit(vec![("error", crate::lit!("required-not-set"))])], "Map")?;
                v_errors = (adapters::lib_method("immutable.push", &[v_t_18.clone(), v_port_19.clone()], "")?);
            }
            return Ok(obj_lit(vec![("errors", v_errors.clone()), ("valid", v_valid.clone()), ("required", V::Bool(true))]));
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
    let mut v_requiredList: V = V::Undef;
    let mut v_ownKey: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if ((strict_eq(&member(v_params, &crate::lit!("parentSchema"))?, &V::Null)) || matches!(member(v_params, &crate::lit!("parentSchema"))?, V::Undef)) {
        v_opt_2 = V::Undef;
    } else {
        v_opt_2 = (adapters::lib_method("immutable.get", &[member(v_params, &crate::lit!("parentSchema"))?, crate::lit!("required")], "params.parentSchema?.get")?);
    }
    v_requiredList = v_opt_2.clone();
    if (!(truthy(&v_requiredList)) || !(type_is(&member(v_params, &crate::lit!("instanceKey"))?, "string"))) {
        return Ok(V::Undef);
    } else {
        v_ownKey = member(v_params, &crate::lit!("instanceKey"))?;
        if !(truthy(&(adapters::lib_method("immutable.includes", &[v_requiredList.clone(), v_ownKey.clone()], "requiredList.includes")?))) {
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
    let ao_undef = V::Undef;
    let v_c: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_t: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_value = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_t_2: V = V::Undef;
    v_t_2 = v_c.clone();
    if !(truthy(&v_t_2)) {
        v_t_2 = (traced("TypeValidator_validateType", &[v_value.clone(), v_t.clone()], p_TypeValidator_validateType)?);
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
        let _ = put(&v_app, &crate::lit!("ValidatorState_mock_validate_value"), member_lit(&v_value_1, "validate")?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ValidatorState_mock_validate_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortPlugin_SortPlugin_value_lambda_3_lambda_51 (packages/json-schema/src/SortPlugin/SortPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/SortPlugin/SortPlugin.ts:11#SortPlugin_SortPlugin_value_lambda_3_lambda_51
pub fn p_SortPlugin_SortPlugin_value_lambda_3_lambda_51(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_k: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_sortOrder = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    return Ok(not(&V::Bool(truthy(&(adapters::lib_method("immutable.includes", &[v_sortOrder.clone(), v_k.clone()], "sortOrder.includes")?)))));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortPlugin_SortPlugin_value_lambda_3_lambda_52 (packages/json-schema/src/SortPlugin/SortPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/SortPlugin/SortPlugin.ts:15#SortPlugin_SortPlugin_value_lambda_3_lambda_52
pub fn p_SortPlugin_SortPlugin_value_lambda_3_lambda_52(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_key: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_keys = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    return Ok((adapters::lib_method("immutable.includes", &[v_keys.clone(), v_key.clone()], "keys.includes")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortPlugin_SortPlugin_value_lambda_3_lambda_53 (packages/json-schema/src/SortPlugin/SortPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/SortPlugin/SortPlugin.ts:18#SortPlugin_SortPlugin_value_lambda_3_lambda_53
pub fn p_SortPlugin_SortPlugin_value_lambda_3_lambda_53(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_properties: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_key: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("properties"), v_key.clone()])], "schema.getIn")?;
    return Ok((adapters::lib_method("immutable.set", &[v_properties.clone(), v_key.clone(), v_port_1.clone()], "properties.set")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_11_lambda_54 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:173#StandardValidators_standardValidators_value_lambda_11_lambda_54
pub fn p_StandardValidators_standardValidators_value_lambda_11_lambda_54(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_keyword: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    return Ok((adapters::lib_method("immutable.has", &[v_schema.clone(), v_keyword.clone()], "schema.has")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_12_lambda_55 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:183#StandardValidators_standardValidators_value_lambda_12_lambda_55
pub fn p_StandardValidators_standardValidators_value_lambda_12_lambda_55(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_keyword: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    return Ok((adapters::lib_method("immutable.has", &[v_schema.clone(), v_keyword.clone()], "schema.has")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_13_lambda_56 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:193#StandardValidators_standardValidators_value_lambda_13_lambda_56
pub fn p_StandardValidators_standardValidators_value_lambda_13_lambda_56(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_keyword: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    return Ok((adapters::lib_method("immutable.has", &[v_schema.clone(), v_keyword.clone()], "schema.has")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_14_lambda_57 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:203#StandardValidators_standardValidators_value_lambda_14_lambda_57
pub fn p_StandardValidators_standardValidators_value_lambda_14_lambda_57(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_keyword: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    return Ok((adapters::lib_method("immutable.has", &[v_schema.clone(), v_keyword.clone()], "schema.has")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_15_lambda_58 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:235#StandardValidators_standardValidators_value_lambda_15_lambda_58
pub fn p_StandardValidators_standardValidators_value_lambda_15_lambda_58(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_requiredKey: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_params = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_r_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    if !(truthy(&(adapters::lib_method("immutable.has", &[v_value.clone(), v_requiredKey.clone()], "value.has")?))) {
        v_r_4 = traced("toPointer_toPointer", &[concat_then(&[(adapters::loop_port("items", &[member_lit(&v_params, "keywordLocation")?], "params.keywordLocation")?)], vec![crate::lit!("required")])], p_toPointer_toPointer)?;
        if (kind_is(&v_r_4, "error")) {
            return Ok(v_r_4.clone());
        } else {
            v_r_5 = traced("toPointer_toPointer", &[member_lit(&v_params, "instanceLocation")?], p_toPointer_toPointer)?;
            if (kind_is(&v_r_5, "error")) {
                return Ok(v_r_5.clone());
            } else {
                v_called_2 = method_call(&member_lit(&v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("required-not-set")), ("keywordLocation", v_r_4.clone()), ("instanceLocation", v_r_5.clone()), ("context", obj_lit(vec![("requiredKey", v_requiredKey.clone())]))])], false, false, "params.output.addError")?;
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
    let ao_undef = V::Undef;
    let v_requiredKey: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_params = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_r_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    if truthy(&not(&has_own(&v_value, &v_requiredKey)?)) {
        v_r_3 = traced("toPointer_toPointer", &[concat_then(&[(adapters::loop_port("items", &[member_lit(&v_params, "keywordLocation")?], "params.keywordLocation")?)], vec![crate::lit!("required")])], p_toPointer_toPointer)?;
        if (kind_is(&v_r_3, "error")) {
            return Ok(v_r_3.clone());
        } else {
            v_r_4 = traced("toPointer_toPointer", &[member_lit(&v_params, "instanceLocation")?], p_toPointer_toPointer)?;
            if (kind_is(&v_r_4, "error")) {
                return Ok(v_r_4.clone());
            } else {
                v_called_1 = method_call(&member_lit(&v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("required-not-set")), ("keywordLocation", v_r_3.clone()), ("instanceLocation", v_r_4.clone()), ("context", obj_lit(vec![("requiredKey", v_requiredKey.clone())]))])], false, false, "params.output.addError")?;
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
    let ao_undef = V::Undef;
    let v_requiredKey: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_params = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_r_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_r_3 = traced("toPointer_toPointer", &[concat_then(&[(adapters::loop_port("items", &[member_lit(&v_params, "keywordLocation")?], "params.keywordLocation")?)], vec![crate::lit!("required")])], p_toPointer_toPointer)?;
    if (kind_is(&v_r_3, "error")) {
        return Ok(v_r_3.clone());
    } else {
        v_r_4 = traced("toPointer_toPointer", &[member_lit(&v_params, "instanceLocation")?], p_toPointer_toPointer)?;
        if (kind_is(&v_r_4, "error")) {
            return Ok(v_r_4.clone());
        } else {
            v_called_1 = method_call(&member_lit(&v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("required-not-set")), ("keywordLocation", v_r_3.clone()), ("instanceLocation", v_r_4.clone()), ("context", obj_lit(vec![("requiredKey", v_requiredKey.clone())]))])], false, false, "params.output.addError")?;
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_16_lambda_61 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:276#StandardValidators_standardValidators_value_lambda_16_lambda_61
pub fn p_StandardValidators_standardValidators_value_lambda_16_lambda_61(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_result: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_params = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_keys: V = V::Undef;
    let mut v_opt_2: V = V::Undef;
    let mut v_evaluatedProperties: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_key: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    v_keys = (adapters::lib_method("immutable.keys", &[v_value.clone()], "value.keys")?);
    v_opt_2 = member_lit(&v_result, "context")?;
    v_evaluatedProperties = (if ((strict_eq(&v_opt_2, &V::Null)) || matches!(v_opt_2, V::Undef)) { V::Undef } else { member_lit(&v_opt_2, "evaluatedProperties")? });
    if !(truthy(&v_evaluatedProperties)) {
        v_port_4 = adapters::port("js.Array.from", &[v_keys.clone()], "Array.from")?;
        v_called_3 = method_call(&member_lit(&v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("unevaluated-property")), ("context", obj_lit(vec![("keys", v_port_4.clone())]))])], false, false, "params.output.addError")?;
        return Ok(V::Undef);
    } else {
        let mut ao_it_port_5 = adapters::for_of(&[v_keys.clone()], "keys")?;
        while let Some(ao_x) = ao_it_port_5.next_value()? {
            v_key = ao_x;
            if !(truthy(&(adapters::lib_method("immutable.has", &[v_evaluatedProperties.clone(), v_key.clone()], "evaluatedProperties.has")?))) {
                v_called_8 = method_call(&member_lit(&v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("unevaluated-property")), ("context", obj_lit(vec![("key", v_key.clone())]))])], false, false, "params.output.addError")?;
            } else {
                continue;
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
    let ao_undef = V::Undef;
    let v_err: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_output = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    return Ok((method_call(&v_output, &crate::lit!("addError"), &[v_err.clone()], false, false, "output.addError")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_20_lambda_63 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:456#StandardValidators_standardValidators_value_lambda_20_lambda_63
pub fn p_StandardValidators_standardValidators_value_lambda_20_lambda_63(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_key: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_dependencies = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_dependentSchemas = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_dependentRequired = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_value = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_applied = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 4) };
    let mut v_params = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 5) };
    let mut v_t_2: V = V::Undef;
    let mut v_key_dependencies: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_key_dependentSchemas: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_key_dependentRequired: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    let mut v_called_16: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    if (truthy(&v_dependencies)) {
        v_t_2 = (adapters::lib_method("immutable.get", &[v_dependencies.clone(), v_key.clone()], "dependencies.get")?);
    } else {
        v_t_2 = V::Undef;
    }
    v_key_dependencies = v_t_2.clone();
    if (truthy(&v_dependentSchemas)) {
        v_t_5 = (adapters::lib_method("immutable.get", &[v_dependentSchemas.clone(), v_key.clone()], "dependentSchemas.get")?);
    } else {
        v_t_5 = (if (truthy(&(adapters::port("immutable.Map.isMap", &[v_key_dependencies.clone()], "Map.isMap")?))) { v_key_dependencies.clone() } else { V::Undef });
    }
    v_key_dependentSchemas = v_t_5.clone();
    if (truthy(&v_dependentRequired)) {
        v_t_8 = (adapters::lib_method("immutable.get", &[v_dependentRequired.clone(), v_key.clone()], "dependentRequired.get")?);
    } else {
        v_t_8 = (if (truthy(&(adapters::port("immutable.List.isList", &[v_key_dependencies.clone()], "List.isList")?))) { v_key_dependencies.clone() } else { V::Undef });
    }
    v_key_dependentRequired = v_t_8.clone();
    if truthy(&not(&is_undefined(&(adapters::lib_method("immutable.get", &[v_value.clone(), v_key.clone()], "value.get")?)))) {
        if (truthy(&v_key_dependentSchemas)) {
            v_called_10 = method_call(&v_applied, &crate::lit!("push"), &[v_key_dependentSchemas.clone()], false, false, "applied.push")?;
            v_port_12 = adapters::loop_port("items", &[member_lit(&v_params, "keywordLocation")?], "params.keywordLocation")?;
            v_t_14 = member_lit(&((method_call(&v_params, &crate::lit!("validate"), &[v_key_dependentSchemas.clone(), v_value.clone(), merge_then(&[v_params.clone()], vec![("keywordLocation", concat_then(&[v_port_12.clone()], vec![crate::lit!("dependentRequired")])), ("instanceLocation", arr(vec![])), ("instanceKey", V::Undef), ("parentSchema", V::Undef)])?], false, false, "params.validate")?)), "applied")?;
            v_called_13 = crate::rt::push_items_or(&v_applied, &v_t_14, "applied.push")?;
        }
        if (truthy(&v_key_dependentRequired)) {
            v_called_16 = method_call(&v_applied, &crate::lit!("push"), &[(adapters::port("immutable.Map", &[obj_lit(vec![("required", v_key_dependentRequired.clone())])], "Map")?)], false, false, "applied.push")?;
            v_port_18 = adapters::lib_method("immutable.forEach", &[v_key_dependentRequired.clone(), proc_value(p_StandardValidators_standardValidators_value_lambda_20_lambda_63_lambda_75, vec![v_value.clone(), v_params.clone(), v_key.clone()], "")], "key_dependentRequired.forEach")?;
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
    let mut v_acc_2: V = V::Undef;
    let mut v_i_1: V = V::Undef;
    let mut v_validatorFns: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    if (!(kind_is(v_validators, "list")) && !(kind_is(&property(v_validators, &crate::lit!("map"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("validators.map is not a function")], "validators.map")?));
    } else {
        v_acc_2 = arr(vec![]);
        v_i_1 = n(1.0_f64);
        while truthy(&compare("le", &v_i_1, &count(&coalesce(v_validators, &arr(vec![])))?)?) {
            v_acc_2 = append(&v_acc_2, &[member_lit(&(at(v_validators, &v_i_1)?), "validate")?])?;
            v_i_1 = add(&v_i_1, &n(1.0_f64))?;
        }
        v_validatorFns = v_acc_2.clone();
        v_r_4 = p_Validator_serializeValidatorsArray(&[], &[v_validatorFns.clone()])?;
        v_r_5 = p_Validator_mapToObject(&[], &[member(v_register, &crate::lit!("valueHandlers"))?, v_r_4.clone()])?;
        v_called_7 = call_text(&(p_Validator_serializeValidatorsArray(&[], &[v_validatorFns.clone()])?), &[member(v_register, &crate::lit!("handlers"))?], "r_6")?;
        return Ok(obj_lit(vec![("valueHandlers", v_r_5.clone()), ("handlers", v_called_7.clone())]));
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
    if (kind_is(&v_r_1, "error")) {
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
    let mut v_t_2: V = V::Undef;
    if (type_is(v_newVal, "number")) {
        if (type_is(v_currentVal, "number")) {
            v_t_2 = (adapters::port("js.Math.max", &[(*v_currentVal).clone(), (*v_newVal).clone()], "Math.max")?);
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
    let mut v_t_2: V = V::Undef;
    if (type_is(v_newVal, "number")) {
        if (type_is(v_currentVal, "number")) {
            v_t_2 = (adapters::port("js.Math.min", &[(*v_currentVal).clone(), (*v_newVal).clone()], "Math.min")?);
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
    let ao_undef = V::Undef;
    let v_subSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_propKey: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_scope_2 = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    if (truthy(&(adapters::lib_method("immutable.has", &[member_lit(&v_scope_2, "newProperties")?, v_propKey.clone()], "newProperties.has")?))) {
        v_port_2 = adapters::lib_method("immutable.updateIn", &[member_lit(&v_scope_2, "newProperties")?, arr(vec![v_propKey.clone(), crate::lit!("allOf")]), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_64_lambda_76, vec![v_subSchema.clone()], "")], "newProperties.updateIn")?;
        let _ = put(&v_scope_2, &crate::lit!("newProperties"), v_port_2.clone()).map(|_| V::Null)?;
    } else {
        v_port_3 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "newProperties")?, v_propKey.clone(), v_subSchema.clone()], "newProperties.set")?;
        let _ = put(&v_scope_2, &crate::lit!("newProperties"), v_port_3.clone()).map(|_| V::Null)?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidatorPlugin_mergeSchemas_lambda_26_lambda_65 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:217#ValidatorPlugin_mergeSchemas_lambda_26_lambda_65
pub fn p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_65(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_subSchema: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_pattern: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_scope_2 = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    if (truthy(&(adapters::lib_method("immutable.has", &[member_lit(&v_scope_2, "newPatterns")?, v_pattern.clone()], "newPatterns.has")?))) {
        v_port_2 = adapters::lib_method("immutable.updateIn", &[member_lit(&v_scope_2, "newPatterns")?, arr(vec![v_pattern.clone(), crate::lit!("allOf")]), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_65_lambda_77, vec![v_subSchema.clone()], "")], "newPatterns.updateIn")?;
        let _ = put(&v_scope_2, &crate::lit!("newPatterns"), v_port_2.clone()).map(|_| V::Null)?;
    } else {
        v_port_3 = adapters::lib_method("immutable.set", &[member_lit(&v_scope_2, "newPatterns")?, v_pattern.clone(), v_subSchema.clone()], "newPatterns.set")?;
        let _ = put(&v_scope_2, &crate::lit!("newPatterns"), v_port_3.clone()).map(|_| V::Null)?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidatorPlugin_mergeSchemas_lambda_26_lambda_66 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:238#ValidatorPlugin_mergeSchemas_lambda_26_lambda_66
pub fn p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_66(bound: &[V], args: &[V]) -> R {
    crate::rt::reuse_call({ static SITE: u8 = 0; &SITE as *const u8 as usize }, bound, args, usize::MAX, "", p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_66_run)
}
fn p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_66_run(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_baseItem: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_idx: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut v_value = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_appliedItem: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    v_appliedItem = (adapters::lib_method("immutable.get", &[v_value.clone(), v_idx.clone()], "value.get")?);
    if (truthy(&v_appliedItem)) {
        v_t_4 = (adapters::port("immutable.OrderedMap", &[obj_lit(vec![("allOf", (adapters::port("immutable.List", &[arr(vec![v_baseItem.clone(), v_appliedItem.clone()])], "List")?))])], "OrderedMap")?);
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
    let mut v_port_2: V = V::Undef;
    if matches!(v_allOf, V::Undef) {
        v_allOf = (adapters::port("immutable.List", &[], "List")?);
    }
    v_port_2 = adapters::port("immutable.OrderedMap", &[obj_lit(vec![("const", v_value.clone())])], "OrderedMap")?;
    return Ok((adapters::lib_method("immutable.push", &[v_allOf.clone(), v_port_2.clone()], "allOf.push")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ArrayValidator_findDuplicates_lambda_68 (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:26#ArrayValidator_findDuplicates_lambda_68
pub fn p_ArrayValidator_findDuplicates_lambda_68(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_i: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_arr = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    return Ok(member(&v_arr, &v_i)?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_69 (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:289#ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_69
pub fn p_ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_69(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_keyword: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    return Ok((adapters::lib_method("immutable.has", &[v_schema.clone(), v_keyword.clone()], "schema.has")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/tests/mocks/ValidatorState.mock.ts:5#validator (made once)
pub fn p_ValidatorState_mock_validator_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ValidatorState_mock_validator_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ValidatorState_mock_validator_value"))?);
    } else {
        v_r_2 = traced("Validator_Validator", &[(p_StandardValidators_standardValidators_value(&[], &[])?)], p_Validator_Validator)?;
        let _ = put(&v_app, &crate::lit!("ValidatorState_mock_validator_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ValidatorState_mock_validator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_20_lambda_63_lambda_75 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:491#StandardValidators_standardValidators_value_lambda_20_lambda_63_lambda_75
pub fn p_StandardValidators_standardValidators_value_lambda_20_lambda_63_lambda_75(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_req: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_params = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_key = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_port_1: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    v_port_1 = adapters::lib_method("immutable.get", &[v_value.clone(), v_req.clone()], "value.get")?;
    if matches!(v_port_1, V::Undef) {
        v_r_4 = traced("toPointer_toPointer", &[concat_then(&[(adapters::loop_port("items", &[member_lit(&v_params, "keywordLocation")?], "params.keywordLocation")?)], vec![crate::lit!("dependentRequired"), v_key.clone()])], p_toPointer_toPointer)?;
        if (kind_is(&v_r_4, "error")) {
            return Ok(v_r_4.clone());
        } else {
            v_r_5 = traced("toPointer_toPointer", &[member_lit(&v_params, "instanceLocation")?], p_toPointer_toPointer)?;
            if (kind_is(&v_r_5, "error")) {
                return Ok(v_r_5.clone());
            } else {
                v_called_2 = method_call(&member_lit(&v_params, "output")?, &crate::lit!("addError"), &[obj_lit(vec![("error", crate::lit!("required-not-set")), ("keywordLocation", v_r_4.clone()), ("instanceLocation", v_r_5.clone())])], false, false, "params.output.addError")?;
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
    let mut ao_it_port_2 = adapters::for_of(&[(method_call(v_map, &crate::lit!("entries"), &[], false, false, "map.entries")?)], "map.entries")?;
    while let Some(ao_x) = ao_it_port_2.next_value()? {
        v_port_5 = adapters::loop_port("iterator", &[(ao_x)], "")?;
        v_done_6 = V::Bool(false);
        v_part_7 = V::Undef;
        if truthy(&not(&v_done_6)) {
            v_port_8 = adapters::loop_port("next", &[v_port_5.clone()], "")?;
            if truthy(&member_lit(&v_port_8, "done")?) {
                v_done_6 = V::Bool(true);
            } else {
                v_part_7 = member_lit(&v_port_8, "value")?;
            }
        }
        v_key = v_part_7.clone();
        v_part_9 = V::Undef;
        if truthy(&not(&v_done_6)) {
            v_port_10 = adapters::loop_port("next", &[v_port_5.clone()], "")?;
            if truthy(&member_lit(&v_port_10, "done")?) {
                v_done_6 = V::Bool(true);
            } else {
                v_part_9 = member_lit(&v_port_10, "value")?;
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
    let mut v_t_4: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    if (strict_eq(&((*v_b).clone()), &(adapters::port("js.BigInt", &[crate::lit!("0")], "")?))) {
        v_t_4 = (*v_a).clone();
    } else {
        v_r_3 = p_ValidatorPlugin_getGCD(&[], &[(*v_b).clone(), remainder(v_a, v_b)?])?;
        if (kind_is(&v_r_3, "error")) {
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
    if matches!(v_allOf, V::Undef) {
        v_allOf = (adapters::port("immutable.List", &[], "List")?);
    }
    return Ok((adapters::lib_method("immutable.push", &[v_allOf.clone(), v_subSchema.clone()], "allOf.push")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidatorPlugin_mergeSchemas_lambda_26_lambda_65_lambda_77 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:222#ValidatorPlugin_mergeSchemas_lambda_26_lambda_65_lambda_77
pub fn p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_65_lambda_77(bound: &[V], args: &[V]) -> R {
    let mut v_allOf = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_subSchema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    if matches!(v_allOf, V::Undef) {
        v_allOf = (adapters::port("immutable.List", &[], "List")?);
    }
    return Ok((adapters::lib_method("immutable.push", &[v_allOf.clone(), v_subSchema.clone()], "allOf.push")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Validator_serializeValidatorsArray_lambda_79 (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:241#Validator_serializeValidatorsArray_lambda_79
pub fn p_Validator_serializeValidatorsArray_lambda_79(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_validators: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut v_validatorFns = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_acc_2: V = V::Undef;
    let mut v_i_1: V = V::Undef;
    if (!(kind_is(&v_validators, "list")) && !(kind_is(&property(&v_validators, &crate::lit!("map"))?, "function"))) {
        return Err((adapters::port("js.new.TypeError", &[crate::lit!("validators.map is not a function")], "validators.map")?));
    } else {
        v_acc_2 = arr(vec![]);
        v_i_1 = n(1.0_f64);
        while truthy(&compare("le", &v_i_1, &count(&coalesce(&v_validators, &arr(vec![])))?)?) {
            v_acc_2 = append(&v_acc_2, &[add(&add(&crate::lit!("[Validator Function "), &string_of(&(method_call(&v_validatorFns, &crate::lit!("indexOf"), &[(at(&v_validators, &v_i_1)?)], false, false, "validatorFns.indexOf")?))?)?, &crate::lit!("]"))?])?;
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
