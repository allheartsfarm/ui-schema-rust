// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/json-pointer@0.5.0-alpha.2 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;

/// escapePointer (packages/json-pointer/src/escapePointer/escapePointer.ts)
/// @origin @ui-schema/json-pointer@0.5.0-alpha.2/escapePointer/escapePointer.ts:1#escapePointer
pub fn p_escapePointer_escapePointer(bound: &[V], args: &[V]) -> R {
    let mut v_pointer = arg(args, 0);
    return Ok(regex_replace(&regex_replace(&v_pointer.clone(), &s("~"), &s("~0"))?, &s("\\/"), &s("~1"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// pointerToKeySeq (packages/json-pointer/src/pointerToKeySeq/pointerToKeySeq.ts)
/// @origin @ui-schema/json-pointer@0.5.0-alpha.2/pointerToKeySeq/pointerToKeySeq.ts:4#pointerToKeySeq
pub fn p_pointerToKeySeq_pointerToKeySeq(bound: &[V], args: &[V]) -> R {
    let mut v_pointer = arg(args, 0);
    let mut v_pointerContent: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_pointerPoints: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_pointerContent = (if truthy(&V::Bool(truthy(&starts_with(&v_pointer.clone(), &s("/"))?))) { substring(&v_pointer.clone(), &n(2.0_f64), &V::Undef)? } else { (if truthy(&V::Bool(truthy(&starts_with(&v_pointer.clone(), &s("#/"))?))) { substring(&v_pointer.clone(), &n(3.0_f64), &V::Undef)? } else { (if truthy(&V::Bool(strict_eq(&v_pointer.clone(), &s("#")))) { s("") } else { v_pointer.clone() }) }) });
    if truthy(&not(&V::Bool(truthy(&v_pointerContent.clone())))) {
        v_port_1 = adapters::port("immutable.List", &[], "List")?;
        return Ok(v_port_1.clone());
    } else {
        v_port_2 = adapters::port("immutable.map", &[split(&v_pointerContent.clone(), &s("/"))?, declared_value(export_value(p_unescapePointer_unescapePointer, "unescapePointer", "unescapePointer_unescapePointer"), p_unescapePointer_unescapePointer as ProcFn)], "")?;
        v_pointerPoints = v_port_2.clone();
        v_port_3 = adapters::port("immutable.List", &[v_pointerPoints.clone()], "List")?;
        return Ok(v_port_3.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// resolvePointer (packages/json-pointer/src/resolvePointer/resolvePointer.ts)
/// @origin @ui-schema/json-pointer@0.5.0-alpha.2/resolvePointer/resolvePointer.ts:7#resolvePointer
pub fn p_resolvePointer_resolvePointer(bound: &[V], args: &[V]) -> R {
    let mut v_pointer = arg(args, 0);
    let mut v_data = arg(args, 1);
    let mut v_r_1: V = V::Undef;
    v_r_1 = traced("walkPointer_walkPointer", &[v_pointer.clone(), v_data.clone(), proc_value(p_resolvePointer_resolvePointer_lambda_1, vec![], "")], p_walkPointer_walkPointer)?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// toPointer (packages/json-pointer/src/toPointer/toPointer.ts)
/// @origin @ui-schema/json-pointer@0.5.0-alpha.2/toPointer/toPointer.ts:8#toPointer
pub fn p_toPointer_toPointer(bound: &[V], args: &[V]) -> R {
    let mut v_keys = arg(args, 0);
    let mut v_port_5: V = V::Undef;
    let mut v_acc_2: V = V::Undef;
    let mut v_i_1: V = V::Undef;
    let mut v_item_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_keys.clone()), &s("list")))) {
        if truthy(&not(&V::Bool(truthy(&length_of(&v_keys.clone()))))) {
            return Ok(s(""));
        } else if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_keys.clone()), &s("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_keys.clone(), &s("map"))?), &s("function")))) } else { t } }) {
            v_port_5 = adapters::port("js.new.TypeError", &[s("keys.map is not a function")], "keys.map")?;
            return Err(v_port_5.clone());
        } else {
            v_acc_2 = arr(vec![]);
            v_i_1 = n(1.0_f64);
            while truthy(&compare("le", &v_i_1.clone(), &count(&coalesce(&v_keys.clone(), &arr(vec![])))?)?) {
                v_item_3 = at(&v_keys.clone(), &v_i_1.clone())?;
                v_r_4 = p_toPointer_transformKey(&[], &[v_item_3.clone()])?;
                v_acc_2 = append(&v_acc_2.clone(), &[v_r_4.clone()])?;
                v_i_1 = add(&v_i_1.clone(), &n(1.0_f64))?;
            }
            return Ok(add(&s("/"), &string_join(&v_acc_2.clone(), &s("/"))?)?);
        }
    } else {
        v_port_6 = adapters::port("immutable.size", &[v_keys.clone()], "")?;
        if truthy(&not(&V::Bool(truthy(&v_port_6.clone())))) {
            return Ok(s(""));
        } else {
            v_port_7 = adapters::port("immutable.map", &[v_keys.clone(), declared_value(proc_value(p_toPointer_transformKey, vec![], "transformKey"), p_toPointer_transformKey as ProcFn)], "keys.map")?;
            v_port_8 = adapters::port("immutable.join", &[v_port_7.clone(), s("/")], "")?;
            return Ok(add(&s("/"), &v_port_8.clone())?);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// unescapePointer (packages/json-pointer/src/unescapePointer/unescapePointer.ts)
/// @origin @ui-schema/json-pointer@0.5.0-alpha.2/unescapePointer/unescapePointer.ts:1#unescapePointer
pub fn p_unescapePointer_unescapePointer(bound: &[V], args: &[V]) -> R {
    let mut v_pointer = arg(args, 0);
    return Ok(regex_replace(&regex_replace(&v_pointer.clone(), &s("~1"), &s("/"))?, &s("~0"), &s("~"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkPointer (packages/json-pointer/src/walkPointer/walkPointer.ts)
/// @origin @ui-schema/json-pointer@0.5.0-alpha.2/walkPointer/walkPointer.ts:3#walkPointer
pub fn p_walkPointer_walkPointer(bound: &[V], args: &[V]) -> R {
    let mut v_pointer = arg(args, 0);
    let mut v_data = arg(args, 1);
    let mut v_pick = arg(args, 2);
    let mut v_r_1: V = V::Undef;
    let mut v_keySeq: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_current: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_i_4: V = V::Undef;
    let mut v_key: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    v_r_1 = traced("pointerToKeySeq_pointerToKeySeq", &[v_pointer.clone()], p_pointerToKeySeq_pointerToKeySeq)?;
    v_keySeq = v_r_1.clone();
    v_port_2 = adapters::port("immutable.size", &[v_keySeq.clone()], "")?;
    if truthy(&not(&V::Bool(truthy(&v_port_2.clone())))) {
        return Ok(v_data.clone());
    } else {
        v_current = v_data.clone();
        v_port_3 = adapters::port("immutable.items", &[v_keySeq.clone()], "")?;
        v_i_4 = n(1.0_f64);
        while truthy(&compare("le", &v_i_4.clone(), &count(&v_port_3.clone())?)?) {
            v_key = at(&v_port_3.clone(), &v_i_4.clone())?;
            if truthy(&is_undefined(&v_current.clone())) {
            } else {
                v_called_5 = call_text(&v_pick.clone(), &[v_current.clone(), v_key.clone()], "pick")?;
                v_current = v_called_5.clone();
                v_i_4 = add(&v_i_4.clone(), &n(1.0_f64))?;
                continue;
            }
            return Ok(V::Undef);
        }
        return Ok(v_current.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// resolvePointer_resolvePointer_lambda_1 (packages/json-pointer/src/resolvePointer/resolvePointer.ts)
/// @origin @ui-schema/json-pointer@0.5.0-alpha.2/resolvePointer/resolvePointer.ts:13#resolvePointer_resolvePointer_lambda_1
pub fn p_resolvePointer_resolvePointer_lambda_1(bound: &[V], args: &[V]) -> R {
    let mut v_current = arg(args, 0);
    let mut v_key = arg(args, 1);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_index: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    v_port_1 = adapters::port("immutable.List.isList", &[v_current.clone()], "List.isList")?;
    if truthy(&{ let t = V::Bool(truthy(&v_port_1.clone())); if truthy(&t) { t } else { V::Bool(strict_eq(&kind_of(&v_current.clone()), &s("list"))) } }) {
        v_port_2 = adapters::port("js.Number", &[v_key.clone()], "Number")?;
        v_index = v_port_2.clone();
        v_port_3 = adapters::port("js.Number.isNaN", &[v_index.clone()], "Number.isNaN")?;
        if truthy(&v_port_3.clone()) {
            return Ok(V::Undef);
        } else {
            if truthy(&V::Bool(strict_eq(&kind_of(&v_current.clone()), &s("list")))) {
                v_t_5 = member(&v_current.clone(), &v_index.clone())?;
            } else {
                v_port_4 = adapters::port("immutable.get", &[v_current.clone(), v_index.clone()], "current.get")?;
                v_t_5 = v_port_4.clone();
            }
            return Ok(v_t_5.clone());
        }
    } else {
        v_port_6 = adapters::port("immutable.Map.isMap", &[v_current.clone()], "Map.isMap")?;
        v_t_8 = v_port_6.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_8.clone())))) {
            v_port_7 = adapters::port("immutable.Record.isRecord", &[v_current.clone()], "Record.isRecord")?;
            v_t_8 = v_port_7.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_8.clone()))) {
            v_port_9 = adapters::port("immutable.get", &[v_current.clone(), v_key.clone()], "current.get")?;
            return Ok(v_port_9.clone());
        } else {
            v_t_10 = V::Bool(strict_eq(&type_of(&v_current.clone()), &s("object")));
            if truthy(&{ let t = v_t_10.clone(); if truthy(&t) { V::Bool(truthy(&v_current.clone())) } else { t } }) {
                return Ok(member(&v_current.clone(), &v_key.clone())?);
            } else {
                return Ok(V::Undef);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// transformKey (packages/json-pointer/src/toPointer/toPointer.ts)
/// @origin @ui-schema/json-pointer@0.5.0-alpha.2/toPointer/toPointer.ts:4#transformKey
pub fn p_toPointer_transformKey(bound: &[V], args: &[V]) -> R {
    let mut v_key = arg(args, 0);
    let mut v_r_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&type_of(&v_key.clone()), &s("string")))) {
        v_r_1 = traced("escapePointer_escapePointer", &[v_key.clone()], p_escapePointer_escapePointer)?;
        v_t_2 = v_r_1.clone();
    } else {
        v_t_2 = v_key.clone();
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isSomeSchema (packages/ui-schema/src/CommonTypings/CommonTypings.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/CommonTypings/CommonTypings.ts:23#isSomeSchema
pub fn p_CommonTypings_isSomeSchema(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.Map.isMap", &[v_schema.clone()], "Map.isMap")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// fromJSOrderedStrict (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:27#fromJSOrderedStrict
pub fn p_createMap_fromJSOrderedStrict(bound: &[V], args: &[V]) -> R {
    let mut v_js = arg(args, 0);
    let mut v_r_1: V = V::Undef;
    v_r_1 = traced("createMap_fromJSOrdered", &[v_js.clone()], p_createMap_fromJSOrdered)?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createOrderedStrict (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:39#createOrderedStrict
pub fn p_createMap_createOrderedStrict(bound: &[V], args: &[V]) -> R {
    let mut v_data = arg(args, 0);
    let mut v_r_1: V = V::Undef;
    v_r_1 = traced("createMap_createOrdered", &[v_data.clone()], p_createMap_createOrdered)?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createOrderedMapStrict (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:45#createOrderedMapStrict
pub fn p_createMap_createOrderedMapStrict(bound: &[V], args: &[V]) -> R {
    let mut v_data = arg(args, 0);
    let mut v_r_1: V = V::Undef;
    v_r_1 = traced("createMap_createOrderedMap", &[v_data.clone()], p_createMap_createOrderedMap)?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createMapStrict (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:51#createMapStrict
pub fn p_createMap_createMapStrict(bound: &[V], args: &[V]) -> R {
    let mut v_data = arg(args, 0);
    let mut v_r_1: V = V::Undef;
    v_r_1 = traced("createMap_createMap", &[v_data.clone()], p_createMap_createMap)?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// fromJSOrdered (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:58#fromJSOrdered
pub fn p_createMap_fromJSOrdered(bound: &[V], args: &[V]) -> R {
    let mut v_js = arg(args, 0);
    let mut v_t_8: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_7: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    if truthy(&{ let t = not(&V::Bool(strict_eq(&type_of(&v_js.clone()), &s("object")))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_js.clone(), &V::Null)) } }) {
        v_t_8 = v_js.clone();
    } else {
        if truthy(&V::Bool(strict_eq(&kind_of(&v_js.clone()), &s("list")))) {
            v_port_1 = adapters::port("immutable.Seq", &[v_js.clone()], "Seq")?;
            v_port_2 = adapters::port("immutable.map", &[v_port_1.clone(), declared_value(export_value(p_createMap_fromJSOrdered, "fromJSOrdered", "createMap_fromJSOrdered"), p_createMap_fromJSOrdered as ProcFn)], "")?;
            v_port_3 = adapters::port("immutable.toList", &[v_port_2.clone()], "")?;
            v_t_7 = v_port_3.clone();
        } else {
            v_port_4 = adapters::port("immutable.Seq", &[v_js.clone()], "Seq")?;
            v_port_5 = adapters::port("immutable.map", &[v_port_4.clone(), declared_value(export_value(p_createMap_fromJSOrdered, "fromJSOrdered", "createMap_fromJSOrdered"), p_createMap_fromJSOrdered as ProcFn)], "")?;
            v_port_6 = adapters::port("immutable.toOrderedMap", &[v_port_5.clone()], "")?;
            v_t_7 = v_port_6.clone();
        }
        v_t_8 = v_t_7.clone();
    }
    return Ok(v_t_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createOrdered (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:67#createOrdered
pub fn p_createMap_createOrdered(bound: &[V], args: &[V]) -> R {
    let mut v_data = arg(args, 0);
    let mut v_r_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_data.clone()), &s("list")))) {
        v_r_1 = traced("createMap_fromJSOrdered", &[v_data.clone()], p_createMap_fromJSOrdered)?;
        v_port_2 = adapters::port("immutable.List", &[v_r_1.clone()], "List")?;
        v_t_5 = v_port_2.clone();
    } else {
        v_r_3 = traced("createMap_fromJSOrdered", &[v_data.clone()], p_createMap_fromJSOrdered)?;
        v_port_4 = adapters::port("immutable.OrderedMap", &[v_r_3.clone()], "OrderedMap")?;
        v_t_5 = v_port_4.clone();
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createOrderedMap (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:73#createOrderedMap
pub fn p_createMap_createOrderedMap(bound: &[V], args: &[V]) -> R {
    let mut v_data = arg(args, 0);
    let mut v_r_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_r_1 = traced("createMap_fromJSOrdered", &[v_data.clone()], p_createMap_fromJSOrdered)?;
    v_port_2 = adapters::port("immutable.OrderedMap", &[v_r_1.clone()], "OrderedMap")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createMap (packages/ui-schema/src/createMap/createMap.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/createMap/createMap.ts:76#createMap
pub fn p_createMap_createMap(bound: &[V], args: &[V]) -> R {
    let mut v_data = arg(args, 0);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.fromJS", &[v_data.clone()], "fromJS")?;
    v_port_2 = adapters::port("immutable.Map", &[v_port_1.clone()], "Map")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getTranslatableEnum (packages/ui-schema/src/getTranslatableEnum/getTranslatableEnum.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getTranslatableEnum/getTranslatableEnum.ts:9#getTranslatableEnum
pub fn p_getTranslatableEnum_getTranslatableEnum(bound: &[V], args: &[V]) -> R {
    let mut v_value = arg(args, 0);
    return Ok((if truthy(&V::Bool(strict_eq(&type_of(&v_value.clone()), &s("boolean")))) { (if truthy(&V::Bool(truthy(&v_value.clone()))) { s("yes") } else { s("no") }) } else { (if truthy(&V::Bool(strict_eq(&v_value.clone(), &V::Null))) { s("null") } else { v_value.clone() }) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// matchWidget (packages/ui-schema/src/matchWidget/matchWidget.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/matchWidget/matchWidget.ts:12#matchWidget
pub fn p_matchWidget_matchWidget(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_widgetName: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schemaType: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_widgets: V = V::Undef;
    let mut v_widgetMatch: V = V::Undef;
    let mut v_made_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_distinctInputType: V = V::Undef;
    let mut v_made_7: V = V::Undef;
    v_check_1 = destructure(&v_arg_0.clone(), &s("widgetName"), &V::Null)?;
    v_part_2 = member(&v_arg_0.clone(), &s("widgetName"))?;
    v_widgetName = v_part_2.clone();
    v_part_3 = member(&v_arg_0.clone(), &s("schemaType"))?;
    v_schemaType = v_part_3.clone();
    v_part_4 = member(&v_arg_0.clone(), &s("widgets"))?;
    v_widgets = v_part_4.clone();
    v_widgetMatch = V::Null;
    if truthy(&V::Bool(truthy(&v_widgetName.clone()))) {
        if truthy(&{ let t = V::Bool(truthy(&v_widgets.clone())); if truthy(&t) { V::Bool(truthy(&member(&v_widgets.clone(), &v_widgetName.clone())?)) } else { t } }) {
            v_widgetMatch = obj(vec![("Widget", member(&v_widgets.clone(), &v_widgetName.clone())?), ("id", v_widgetName.clone()), ("scope", s("custom"))]);
        } else {
            v_made_5 = class_new(class_ErrorNoWidgetMatches_ErrorNoWidgetMatches(), &[s("custom"), v_widgetName.clone()])?;
            return Err(v_made_5.clone());
        }
    } else if truthy(&V::Bool(truthy(&v_schemaType.clone()))) {
        v_r_6 = traced("schemaTypeToDistinct_schemaTypeToDistinct", &[v_schemaType.clone(), V::Undef], p_schemaTypeToDistinct_schemaTypeToDistinct)?;
        v_distinctInputType = v_r_6.clone();
        if truthy(&V::Bool(truthy(&v_distinctInputType.clone()))) {
            if truthy(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_widgets.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_widgets.clone()) } }) { V::Undef } else { member(&v_widgets.clone(), &v_distinctInputType.clone())? })))) {
                v_widgetMatch = obj(vec![("Widget", member(&v_widgets.clone(), &v_distinctInputType.clone())?), ("id", v_distinctInputType.clone()), ("scope", s("type"))]);
            } else if truthy(&V::Bool(strict_eq(&v_distinctInputType.clone(), &s("null")))) {
                v_widgetMatch = obj(vec![("Widget", V::Null), ("scope", s("type")), ("id", v_distinctInputType.clone())]);
            } else {
                v_made_7 = class_new(class_ErrorNoWidgetMatches_ErrorNoWidgetMatches(), &[s("type"), v_distinctInputType.clone()])?;
                return Err(v_made_7.clone());
            }
        }
    }
    return Ok(v_widgetMatch.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ErrorNoWidgetMatches (its base's arguments)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/matchWidget/ErrorNoWidgetMatches.ts:5#ErrorNoWidgetMatches (its base's arguments)
pub fn p_ErrorNoWidgetMatches_ErrorNoWidgetMatches_super(bound: &[V], args: &[V]) -> R {
    let mut v_scope = arg(args, 0);
    let mut v_widgetId = arg(args, 1);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("js.JSON.stringify", &[v_scope.clone()], "JSON.stringify")?;
    v_port_2 = adapters::port("js.JSON.stringify", &[v_widgetId.clone()], "JSON.stringify")?;
    return Ok(arr(vec![add(&add(&add(&s("No widget matches for scope: "), &string_of(&v_port_1.clone())?)?, &s(" and id: "))?, &string_of(&v_port_2.clone())?)?]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ErrorNoWidgetMatches (a new one)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/matchWidget/ErrorNoWidgetMatches.ts:5#ErrorNoWidgetMatches (a new one)
pub fn p_ErrorNoWidgetMatches_ErrorNoWidgetMatches_init(bound: &[V], args: &[V]) -> R {
    let mut v_this = arg(args, 0);
    let mut v_scope = arg(args, 1);
    let mut v_widgetId = arg(args, 2);
    let _ = put(&v_this.clone(), &s("scope"), V::Undef).map(|_| V::Null)?;
    let _ = put(&v_this.clone(), &s("widgetId"), V::Undef).map(|_| V::Null)?;
    let _ = put(&v_this.clone(), &s("scope"), v_scope.clone()).map(|_| V::Null)?;
    let _ = put(&v_this.clone(), &s("widgetId"), v_widgetId.clone()).map(|_| V::Null)?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaPluginStack (packages/ui-schema/src/SchemaPluginStack/SchemaPluginStack.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaPluginStack/SchemaPluginStack.ts:3#SchemaPluginStack
pub fn p_SchemaPluginStack_SchemaPluginStack(bound: &[V], args: &[V]) -> R {
    let mut v_props = arg(args, 0);
    let mut v_schemaPlugins = arg(args, 1);
    let mut v_scope_1: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_acc_3: V = V::Undef;
    let mut v_i_2: V = V::Undef;
    let mut v_propsPlugin: V = V::Undef;
    let mut v_ret_5: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_partialProps: V = V::Undef;
    v_scope_1 = obj(vec![]);
    let _ = put(&v_scope_1.clone(), &s("props"), v_props.clone()).map(|_| V::Null)?;
    if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_schemaPlugins.clone()), &s("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_schemaPlugins.clone(), &s("forEach"))?), &s("function")))) } else { t } }) {
        v_port_4 = adapters::port("js.new.TypeError", &[s("schemaPlugins.forEach is not a function")], "schemaPlugins.forEach")?;
        return Err(v_port_4.clone());
    } else {
        v_acc_3 = V::Null;
        v_i_2 = n(1.0_f64);
        while truthy(&compare("le", &v_i_2.clone(), &count(&coalesce(&v_schemaPlugins.clone(), &arr(vec![])))?)?) {
            v_propsPlugin = at(&v_schemaPlugins.clone(), &v_i_2.clone())?;
            v_ret_5 = V::Null;
            if truthy(&V::Bool(true)) {
                if truthy(&not(&V::Bool(strict_eq(&type_of(&member(&v_propsPlugin.clone(), &s("handle"))?), &s("function"))))) {
                    v_ret_5 = V::Undef;
                } else if truthy(&V::Bool(strict_eq(&type_of(&member(&v_propsPlugin.clone(), &s("should"))?), &s("function")))) {
                    v_called_6 = method_call(&v_propsPlugin.clone(), &s("should"), &[member(&v_scope_1.clone(), &s("props"))?], false, false, "propsPlugin.should")?;
                    if truthy(&not(&V::Bool(truthy(&v_called_6.clone())))) {
                        if truthy(&V::Bool(strict_eq(&type_of(&member(&v_propsPlugin.clone(), &s("noHandle"))?), &s("function")))) {
                            v_called_7 = method_call(&v_propsPlugin.clone(), &s("noHandle"), &[member(&v_scope_1.clone(), &s("props"))?], false, false, "propsPlugin.noHandle")?;
                            let _ = put(&v_scope_1.clone(), &s("props"), merge_maps(&arr(vec![member(&v_scope_1.clone(), &s("props"))?, v_called_7.clone()]))?).map(|_| V::Null)?;
                        }
                        v_ret_5 = V::Undef;
                    } else {
                        v_called_8 = method_call(&v_propsPlugin.clone(), &s("handle"), &[member(&v_scope_1.clone(), &s("props"))?], false, false, "propsPlugin.handle")?;
                        v_partialProps = v_called_8.clone();
                        if truthy(&V::Bool(truthy(&v_partialProps.clone()))) {
                            let _ = put(&v_scope_1.clone(), &s("props"), merge_maps(&arr(vec![member(&v_scope_1.clone(), &s("props"))?, v_partialProps.clone()]))?).map(|_| V::Null)?;
                        }
                    }
                } else {
                    v_called_8 = method_call(&v_propsPlugin.clone(), &s("handle"), &[member(&v_scope_1.clone(), &s("props"))?], false, false, "propsPlugin.handle")?;
                    v_partialProps = v_called_8.clone();
                    if truthy(&V::Bool(truthy(&v_partialProps.clone()))) {
                        let _ = put(&v_scope_1.clone(), &s("props"), merge_maps(&arr(vec![member(&v_scope_1.clone(), &s("props"))?, v_partialProps.clone()]))?).map(|_| V::Null)?;
                    }
                }
            }
            v_i_2 = add(&v_i_2.clone(), &n(1.0_f64))?;
        }
        return Ok(member(&v_scope_1.clone(), &s("props"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// findBranch (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:46#findBranch
pub fn p_SchemaResource_findBranch(bound: &[V], args: &[V]) -> R {
    let mut v_schemaLocationPointer = arg(args, 0);
    let mut v_branch = arg(args, 1);
    let mut v_r_1: V = V::Undef;
    v_r_1 = traced("walkPointer_walkPointer", &[v_schemaLocationPointer.clone(), v_branch.clone(), proc_value(p_SchemaResource_findBranch_lambda_1, vec![], "")], p_walkPointer_walkPointer)?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// resourceFromSchema (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:79#resourceFromSchema
pub fn p_SchemaResource_resourceFromSchema(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_context = arg(args, 1);
    let mut v_scope_1: V = V::Undef;
    let mut v_refs: V = V::Undef;
    let mut v_rootSchema: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_getSchema: V = V::Undef;
    let mut v_open: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_currentBranch: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_obj_7: V = V::Undef;
    let mut v_key_8: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_keys_9: V = V::Undef;
    let mut v_i_10: V = V::Undef;
    let mut v_canonicalRef: V = V::Undef;
    let mut v_called_11: V = V::Undef;
    let mut v_obj_12: V = V::Undef;
    let mut v_was_13: V = V::Undef;
    let mut v_called_14: V = V::Undef;
    let mut v_obj_15: V = V::Undef;
    let mut v_was_16: V = V::Undef;
    let mut v_obj_17: V = V::Undef;
    if truthy(&is_undefined(&v_context.clone())) {
        v_context = obj(vec![]);
    }
    v_scope_1 = obj(vec![]);
    v_refs = obj(vec![]);
    v_rootSchema = v_schema.clone();
    v_called_2 = method_call(&v_rootSchema.clone(), &s("get"), &[s("$schema")], false, false, "rootSchema.get")?;
    v_r_3 = traced("Canonical_makeCanonical", &[obj(vec![("schema", v_rootSchema.clone()), ("location", arr(vec![])), ("ancestorCanonical", V::Undef), ("ancestorLocation", V::Undef), ("retrievalUri", (if truthy(&{ let t = V::Bool(strict_eq(&v_context.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_context.clone()) } }) { V::Undef } else { member(&v_context.clone(), &s("retrievalUri"))? }))])], p_Canonical_makeCanonical)?;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_3.clone()), &s("error")))) {
        return Ok(v_r_3.clone());
    } else {
        let _ = put(&v_scope_1.clone(), &s("schemaBranch"), obj(vec![("type", s("schema")), ("value", proc_value(p_SchemaResource_resourceFromSchema_lambda_2, vec![v_rootSchema.clone()], "value")), ("ancestor", V::Undef), ("dialect", (if truthy(&V::Bool(truthy(&v_called_2.clone()))) { v_called_2.clone() } else { (if truthy(&{ let t = V::Bool(strict_eq(&v_context.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_context.clone()) } }) { V::Undef } else { member(&v_context.clone(), &s("dialect"))? }) })), ("location", arr(vec![])), ("instanceLocation", arr(vec![])), ("root", proc_value(p_SchemaResource_resourceFromSchema_lambda_3, vec![v_scope_1.clone()], "root")), ("canonical", v_r_3.clone())])).map(|_| V::Null)?;
        v_getSchema = proc_value(p_SchemaResource_resourceFromSchema_lambda_4, vec![v_context.clone(), v_scope_1.clone()], "getSchema");
        let _ = put(&v_scope_1.clone(), &s("resource"), obj(vec![("branch", member(&v_scope_1.clone(), &s("schemaBranch"))?), ("schemas", obj(vec![])), ("refs", obj(vec![])), ("findRef", proc_value(p_SchemaResource_resourceFromSchema_lambda_5, vec![v_getSchema.clone(), v_scope_1.clone()], "findRef"))])).map(|_| V::Null)?;
        v_open = arr(vec![member(&v_scope_1.clone(), &s("schemaBranch"))?]);
        while truthy(&V::Bool(true)) {
            if truthy(&not(&V::Bool(truthy(&length_of(&v_open.clone()))))) {
            } else {
                v_called_4 = method_call(&v_open.clone(), &s("pop"), &[], false, false, "open.pop")?;
                v_currentBranch = v_called_4.clone();
                v_r_5 = traced("walkBranch_walkBranch", &[v_currentBranch.clone(), merge_maps(&arr(vec![v_context.clone(), obj(vec![("dialect", member(&v_currentBranch.clone(), &s("dialect"))?)])]))?, obj(vec![("onSchema", proc_value(p_SchemaResource_resourceFromSchema_lambda_6, vec![v_open.clone()], "onSchema")), ("onRef", proc_value(p_SchemaResource_resourceFromSchema_lambda_7, vec![v_currentBranch.clone(), v_refs.clone()], "onRef"))])], p_walkBranch_walkBranch)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_5.clone()), &s("error")))) {
                } else {
                    if truthy(&V::Bool(truthy(&member(&member(&member(&v_scope_1.clone(), &s("resource"))?, &s("schemas"))?, &member(&member(&v_currentBranch.clone(), &s("canonical"))?, &s("canonical"))?)?))) {
                    } else {
                        v_obj_7 = member(&member(&v_scope_1.clone(), &s("resource"))?, &s("schemas"))?;
                        v_key_8 = member(&member(&v_currentBranch.clone(), &s("canonical"))?, &s("canonical"))?;
                        let _ = put(&v_obj_7.clone(), &v_key_8.clone(), v_currentBranch.clone()).map(|_| V::Null)?;
                        continue;
                    }
                    v_port_6 = adapters::port("js.new.Error", &[add(&add(&add(&add(&add(&s("Duplicate schema resource with canonical: "), &string_of(&member(&member(&v_currentBranch.clone(), &s("canonical"))?, &s("canonical"))?)?)?, &s("\nfound in: "))?, &string_of(&member(&member(&v_currentBranch.clone(), &s("canonical"))?, &s("canonicalLocation"))?)?)?, &s("\nalready found in: "))?, &string_of(&member(&member(&member(&member(&member(&v_scope_1.clone(), &s("resource"))?, &s("schemas"))?, &member(&member(&v_currentBranch.clone(), &s("canonical"))?, &s("canonical"))?)?, &s("canonical"))?, &s("canonicalLocation"))?)?)?], "")?;
                    return Err(v_port_6.clone());
                }
                return Ok(v_r_5.clone());
            }
            break;
        }
        v_keys_9 = keys_in(&v_refs.clone())?;
        v_i_10 = n(1.0_f64);
        while truthy(&compare("le", &v_i_10.clone(), &count(&v_keys_9.clone())?)?) {
            v_canonicalRef = at(&v_keys_9.clone(), &v_i_10.clone())?;
            v_called_11 = method_call(&member(&v_scope_1.clone(), &s("resource"))?, &s("findRef"), &[v_canonicalRef.clone()], false, false, "resource.findRef")?;
            let _ = put(&v_scope_1.clone(), &s("refBranch"), v_called_11.clone()).map(|_| V::Null)?;
            if truthy(&V::Bool(truthy(&member(&v_scope_1.clone(), &s("refBranch"))?))) {
                v_obj_12 = member(&member(&v_scope_1.clone(), &s("resource"))?, &s("refs"))?;
                v_was_13 = member(&v_obj_12.clone(), &v_canonicalRef.clone())?;
                if truthy(&not(&V::Bool(truthy(&v_was_13.clone())))) {
                    v_was_13 = arr(vec![]);
                    let _ = put(&v_obj_12.clone(), &v_canonicalRef.clone(), v_was_13.clone()).map(|_| V::Null)?;
                }
                v_called_14 = method_call(&member(&v_refs.clone(), &v_canonicalRef.clone())?, &s("forEach"), &[proc_value(p_SchemaResource_resourceFromSchema_lambda_8, vec![v_canonicalRef.clone(), v_scope_1.clone()], "")], false, false, "")?;
            } else {
                v_obj_15 = member(&v_scope_1.clone(), &s("resource"))?;
                v_was_16 = member(&v_obj_15.clone(), &s("unresolved"))?;
                if truthy(&not(&V::Bool(truthy(&v_was_16.clone())))) {
                    v_was_16 = obj(vec![]);
                    let _ = put(&v_obj_15.clone(), &s("unresolved"), v_was_16.clone()).map(|_| V::Null)?;
                }
                v_obj_17 = member(&member(&v_scope_1.clone(), &s("resource"))?, &s("unresolved"))?;
                let _ = put(&v_obj_17.clone(), &v_canonicalRef.clone(), member(&v_refs.clone(), &v_canonicalRef.clone())?).map(|_| V::Null)?;
            }
            v_i_10 = add(&v_i_10.clone(), &n(1.0_f64))?;
        }
        return Ok(member(&v_scope_1.clone(), &s("resource"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getBaseUrl (packages/ui-schema/src/SchemaResource/Canonical.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/Canonical.ts:53#getBaseUrl
pub fn p_Canonical_getBaseUrl(bound: &[V], args: &[V]) -> R {
    let mut v_url = arg(args, 0);
    let mut v_t_1: V = V::Undef;
    let mut v_caught_2: V = V::Undef;
    let mut v_exit_3: V = V::Undef;
    let mut v_returned_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_currentRootUrl: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_e: V = V::Undef;
    v_t_1 = V::Bool(strict_eq(&v_url.clone(), &s("")));
    if truthy(&{ let t = v_t_1.clone(); if truthy(&t) { t } else { V::Bool(truthy(&starts_with(&v_url.clone(), &s("#"))?)) } }) {
        return Ok(s(""));
    } else {
        v_caught_2 = V::Null;
        v_exit_3 = V::Null;
        v_returned_4 = V::Undef;
        if truthy(&V::Bool(true)) {
            match adapters::port("js.new.URL", &[v_url.clone()], "") { Ok(x) => { v_port_5 = x; } Err(e) => { v_caught_2 = e; } }
            if truthy(&V::Bool(!strict_eq(&v_caught_2.clone(), &V::Null))) {
            } else {
                v_currentRootUrl = v_port_5.clone();
                match adapters::port("js.origin", &[v_currentRootUrl.clone()], "") { Ok(x) => { v_port_6 = x; } Err(e) => { v_caught_2 = e; } }
                if truthy(&V::Bool(!strict_eq(&v_caught_2.clone(), &V::Null))) {
                } else {
                    match adapters::port("js.pathname", &[v_currentRootUrl.clone()], "") { Ok(x) => { v_port_7 = x; } Err(e) => { v_caught_2 = e; } }
                    if truthy(&V::Bool(!strict_eq(&v_caught_2.clone(), &V::Null))) {
                    } else {
                        v_exit_3 = s("return");
                        v_returned_4 = add(&v_port_6.clone(), &v_port_7.clone())?;
                    }
                }
            }
        }
        if truthy(&V::Bool(!strict_eq(&v_caught_2.clone(), &V::Null))) {
            v_e = (if truthy(&V::Bool(strict_eq(&kind_of(&v_caught_2.clone()), &s("error")))) { get(&v_caught_2.clone(), "value")? } else { v_caught_2.clone() });
            return Ok(add(&(if truthy(&V::Bool(truthy(&starts_with(&v_url.clone(), &s("/"))?))) { s("") } else { s("/") }), &member(&split(&v_url.clone(), &s("[?#]"))?, &n(0.0_f64))?)?);
        } else if truthy(&V::Bool(strict_eq(&v_exit_3.clone(), &s("return")))) {
            return Ok(v_returned_4.clone());
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// resolveCanonicalId (packages/ui-schema/src/SchemaResource/Canonical.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/Canonical.ts:104#resolveCanonicalId
pub fn p_Canonical_resolveCanonicalId(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_id: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_parent: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_retrievalUri: V = V::Undef;
    let mut v_canonical: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_protoPos: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_left_7: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_r_10: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    v_check_1 = destructure(&v_arg_0.clone(), &s("id"), &V::Null)?;
    v_part_2 = member(&v_arg_0.clone(), &s("id"))?;
    v_id = v_part_2.clone();
    v_part_3 = member(&v_arg_0.clone(), &s("parent"))?;
    v_parent = v_part_3.clone();
    v_part_4 = member(&v_arg_0.clone(), &s("retrievalUri"))?;
    v_retrievalUri = v_part_4.clone();
    v_canonical = V::Undef;
    v_called_5 = method_call(&v_id.clone(), &s("indexOf"), &[s("://")], false, false, "id.indexOf")?;
    v_protoPos = v_called_5.clone();
    v_t_8 = V::Bool(!strict_eq(&v_protoPos.clone(), &n(-1.0_f64)));
    if truthy(&v_t_8.clone()) {
        v_left_7 = v_protoPos.clone();
        v_called_6 = method_call(&v_id.clone(), &s("indexOf"), &[s("/")], false, false, "id.indexOf")?;
        v_t_8 = compare("lt", &v_left_7.clone(), &v_called_6.clone())?;
    }
    if truthy(&V::Bool(truthy(&v_t_8.clone()))) {
        v_canonical = v_id.clone();
    } else {
        if truthy(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_parent.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_parent.clone()) } }) { V::Undef } else { member(&v_parent.clone(), &s("canonical"))? })))) {
            v_r_9 = p_Canonical_resolveUri(&[], &[member(&v_parent.clone(), &s("canonical"))?, v_id.clone()])?;
            v_t_12 = v_r_9.clone();
        } else {
            if truthy(&V::Bool(truthy(&v_retrievalUri.clone()))) {
                v_r_10 = p_Canonical_resolveUri(&[], &[v_retrievalUri.clone(), v_id.clone()])?;
                v_t_11 = v_r_10.clone();
            } else {
                v_t_11 = v_id.clone();
            }
            v_t_12 = v_t_11.clone();
        }
        v_canonical = v_t_12.clone();
    }
    return Ok(v_canonical.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// makeCanonical (packages/ui-schema/src/SchemaResource/Canonical.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/Canonical.ts:131#makeCanonical
pub fn p_Canonical_makeCanonical(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_ancestorCanonical: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_ancestorLocation: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_location: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_retrievalUri: V = V::Undef;
    let mut v_canonical: V = V::Undef;
    let mut v_canonicalLocation: V = V::Undef;
    let mut v_anchor: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    let mut v_r_10: V = V::Undef;
    let mut v_relId: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_r_13: V = V::Undef;
    let mut v_called_14: V = V::Undef;
    let mut v_called_15: V = V::Undef;
    let mut v_called_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_called_18: V = V::Undef;
    let mut v_r_19: V = V::Undef;
    let mut v_called_20: V = V::Undef;
    let mut v_isRoot: V = V::Undef;
    let mut v_t_24: V = V::Undef;
    let mut v_r_21: V = V::Undef;
    let mut v_r_22: V = V::Undef;
    let mut v_r_23: V = V::Undef;
    let mut v_r_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_r_28: V = V::Undef;
    let mut v_r_29: V = V::Undef;
    v_check_1 = destructure(&v_arg_0.clone(), &s("schema"), &V::Null)?;
    v_part_2 = member(&v_arg_0.clone(), &s("schema"))?;
    v_schema = v_part_2.clone();
    v_part_3 = member(&v_arg_0.clone(), &s("ancestorCanonical"))?;
    v_ancestorCanonical = v_part_3.clone();
    v_part_4 = member(&v_arg_0.clone(), &s("ancestorLocation"))?;
    if truthy(&is_undefined(&v_part_4.clone())) {
        v_part_4 = arr(vec![]);
    }
    v_ancestorLocation = v_part_4.clone();
    v_part_5 = member(&v_arg_0.clone(), &s("location"))?;
    v_location = v_part_5.clone();
    v_part_6 = member(&v_arg_0.clone(), &s("retrievalUri"))?;
    v_retrievalUri = v_part_6.clone();
    v_canonical = V::Undef;
    v_canonicalLocation = V::Undef;
    v_anchor = V::Undef;
    v_called_7 = method_call(&v_schema.clone(), &s("get"), &[s("$id")], false, false, "schema.get")?;
    if truthy(&V::Bool(truthy(&v_called_7.clone()))) {
        v_called_8 = method_call(&v_schema.clone(), &s("get"), &[s("$id")], false, false, "schema.get")?;
        v_r_9 = traced("Canonical_resolveCanonicalId", &[obj(vec![("id", v_called_8.clone()), ("parent", v_ancestorCanonical.clone()), ("retrievalUri", v_retrievalUri.clone())])], p_Canonical_resolveCanonicalId)?;
        v_canonical = v_r_9.clone();
        v_r_10 = p_Canonical_getHashPortion(&[], &[v_canonical.clone()])?;
        v_relId = v_r_10.clone();
        if truthy(&V::Bool(truthy(&v_relId.clone()))) {
            v_anchor = v_relId.clone();
        }
    } else {
        v_port_11 = adapters::port("js.items", &[v_ancestorLocation.clone()], "ancestorLocation")?;
        v_port_12 = adapters::port("js.items", &[v_location.clone()], "location")?;
        v_r_13 = p_Canonical_resolveCanonicalLocation(&[], &[obj(vec![("parent", v_ancestorCanonical.clone()), ("location", concatenate(&[v_port_11.clone(), v_port_12.clone()])), ("retrievalUri", v_retrievalUri.clone())])])?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_13.clone()), &s("error")))) {
            return Ok(v_r_13.clone());
        } else {
            v_canonicalLocation = v_r_13.clone();
            v_canonical = v_canonicalLocation.clone();
        }
    }
    v_called_14 = method_call(&v_schema.clone(), &s("get"), &[s("$anchor")], false, false, "schema.get")?;
    if truthy(&V::Bool(truthy(&v_called_14.clone()))) {
        v_called_15 = method_call(&v_schema.clone(), &s("get"), &[s("$anchor")], false, false, "schema.get")?;
        if truthy(&V::Bool(truthy(&starts_with(&v_called_15.clone(), &s("#"))?))) {
            v_called_16 = method_call(&v_schema.clone(), &s("get"), &[s("$anchor")], false, false, "schema.get")?;
            v_port_17 = adapters::port("js.new.Error", &[add(&s("Invalid $anchor, must not start with hashtag: "), &string_of(&v_called_16.clone())?)?], "")?;
            return Err(v_port_17.clone());
        } else {
            v_called_18 = method_call(&v_schema.clone(), &s("get"), &[s("$anchor")], false, false, "schema.get")?;
            v_r_19 = traced("Canonical_resolveCanonicalId", &[obj(vec![("id", add(&s("#"), &v_called_18.clone())?), ("parent", obj(vec![("canonical", v_canonical.clone())])), ("retrievalUri", v_retrievalUri.clone())])], p_Canonical_resolveCanonicalId)?;
            v_canonical = v_r_19.clone();
            v_called_20 = method_call(&v_schema.clone(), &s("get"), &[s("$anchor")], false, false, "schema.get")?;
            v_anchor = v_called_20.clone();
        }
    }
    v_isRoot = V::Undef;
    if truthy(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_ancestorCanonical.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_ancestorCanonical.clone()) } }) { V::Undef } else { member(&v_ancestorCanonical.clone(), &s("canonical"))? })))) {
        v_t_24 = V::Bool(strict_eq(&v_canonical.clone(), &member(&v_ancestorCanonical.clone(), &s("canonical"))?));
        if truthy(&not(&v_t_24.clone())) {
            v_r_21 = traced("Canonical_getBaseUrl", &[member(&v_ancestorCanonical.clone(), &s("canonical"))?], p_Canonical_getBaseUrl)?;
            v_r_22 = traced("Canonical_getBaseUrl", &[v_canonical.clone()], p_Canonical_getBaseUrl)?;
            v_r_23 = p_Canonical_areSameBase(&[], &[v_r_21.clone(), v_r_22.clone()])?;
            v_t_24 = not(&V::Bool(truthy(&v_r_23.clone())));
        }
        if truthy(&V::Bool(truthy(&v_t_24.clone()))) {
            v_isRoot = V::Bool(true);
            v_r_25 = p_Canonical_resolveCanonicalLocation(&[], &[obj(vec![("parent", obj(vec![("canonical", v_canonical.clone())])), ("location", arr(vec![])), ("retrievalUri", v_retrievalUri.clone())])])?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_25.clone()), &s("error")))) {
                return Ok(v_r_25.clone());
            } else {
                v_canonicalLocation = v_r_25.clone();
            }
        } else {
            v_port_26 = adapters::port("js.items", &[v_ancestorLocation.clone()], "ancestorLocation")?;
            v_port_27 = adapters::port("js.items", &[v_location.clone()], "location")?;
            v_r_28 = p_Canonical_resolveCanonicalLocation(&[], &[obj(vec![("parent", v_ancestorCanonical.clone()), ("location", concatenate(&[v_port_26.clone(), v_port_27.clone()])), ("retrievalUri", v_retrievalUri.clone())])])?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_28.clone()), &s("error")))) {
                return Ok(v_r_28.clone());
            } else {
                v_canonicalLocation = v_r_28.clone();
            }
        }
    } else {
        v_isRoot = V::Bool(true);
        v_r_29 = p_Canonical_resolveCanonicalLocation(&[], &[obj(vec![("parent", obj(vec![("canonical", v_canonical.clone())])), ("location", arr(vec![])), ("retrievalUri", v_retrievalUri.clone())])])?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_29.clone()), &s("error")))) {
            return Ok(v_r_29.clone());
        } else {
            v_canonicalLocation = v_r_29.clone();
        }
    }
    return Ok(obj(vec![("canonical", v_canonical.clone()), ("canonicalLocation", v_canonicalLocation.clone()), ("anchor", v_anchor.clone()), ("isRoot", v_isRoot.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaTypeIs (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaTypeIs/schemaTypeIs.ts:13#schemaTypeIs
pub fn p_schemaTypeIs_schemaTypeIs(bound: &[V], args: &[V]) -> R {
    let mut v_isType = arg(args, 0);
    let mut v_expectedType = arg(args, 1);
    let mut v_t_3: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    v_t_3 = not(&is_undefined(&v_isType.clone()));
    if truthy(&v_t_3.clone()) {
        if truthy(&V::Bool(strict_eq(&type_of(&v_isType.clone()), &s("string")))) {
            v_t_2 = V::Bool(strict_eq(&v_isType.clone(), &v_expectedType.clone()));
        } else {
            v_port_1 = adapters::port("immutable.includes", &[v_isType.clone(), v_expectedType.clone()], "isType.includes")?;
            v_t_2 = v_port_1.clone();
        }
        v_t_3 = v_t_2.clone();
    }
    return Ok(V::Bool(truthy(&v_t_3.clone())));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaTypeIsNumeric (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaTypeIs/schemaTypeIs.ts:24#schemaTypeIsNumeric
pub fn p_schemaTypeIs_schemaTypeIsNumeric(bound: &[V], args: &[V]) -> R {
    let mut v_type = arg(args, 0);
    let mut v_r_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_r_1 = traced("schemaTypeIs_schemaTypeIs", &[v_type.clone(), s("number")], p_schemaTypeIs_schemaTypeIs)?;
    v_t_3 = v_r_1.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_3.clone())))) {
        v_r_2 = traced("schemaTypeIs_schemaTypeIs", &[v_type.clone(), s("integer")], p_schemaTypeIs_schemaTypeIs)?;
        v_t_3 = v_r_2.clone();
    }
    return Ok(v_t_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaTypeIsAny (packages/ui-schema/src/schemaTypeIs/schemaTypeIs.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaTypeIs/schemaTypeIs.ts:36#schemaTypeIsAny
pub fn p_schemaTypeIs_schemaTypeIsAny(bound: &[V], args: &[V]) -> R {
    let mut v_isType = arg(args, 0);
    let mut v_expectedTypes = arg(args, 1);
    let mut v_called_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_c: V = V::Undef;
    let mut v_i_4: V = V::Undef;
    let mut v_v: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    if truthy(&is_undefined(&v_isType.clone())) {
        return Ok(V::Bool(false));
    } else if truthy(&V::Bool(strict_eq(&type_of(&v_isType.clone()), &s("string")))) {
        v_called_1 = method_call(&v_expectedTypes.clone(), &s("includes"), &[v_isType.clone()], false, false, "expectedTypes.includes")?;
        return Ok(v_called_1.clone());
    } else {
        v_t_3 = V::Bool(strict_eq(&kind_of(&v_isType.clone()), &s("list")));
        if truthy(&not(&v_t_3.clone())) {
            v_port_2 = adapters::port("immutable.List.isList", &[v_isType.clone()], "List.isList")?;
            v_t_3 = v_port_2.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_3.clone()))) {
            v_c = V::Bool(false);
            v_i_4 = n(1.0_f64);
            while truthy(&compare("le", &v_i_4.clone(), &count(&coalesce(&v_expectedTypes.clone(), &arr(vec![])))?)?) {
                v_v = at(&v_expectedTypes.clone(), &v_i_4.clone())?;
                v_t_6 = v_c.clone();
                if truthy(&not(&V::Bool(truthy(&v_t_6.clone())))) {
                    v_port_5 = adapters::port("immutable.includes", &[v_isType.clone(), v_v.clone()], "")?;
                    v_t_6 = v_port_5.clone();
                }
                v_c = v_t_6.clone();
                v_i_4 = add(&v_i_4.clone(), &n(1.0_f64))?;
            }
            return Ok(v_c.clone());
        } else {
            return Ok(V::Bool(false));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaTypeIsDistinct (packages/ui-schema/src/schemaTypeIsDistinct/schemaTypeIsDistinct.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaTypeIsDistinct/schemaTypeIsDistinct.ts:17#schemaTypeIsDistinct
pub fn p_schemaTypeIsDistinct_schemaTypeIsDistinct(bound: &[V], args: &[V]) -> R {
    let mut v_isType = arg(args, 0);
    let mut v_expectedType = arg(args, 1);
    let mut v_ignoreTypes = arg(args, 2);
    let mut v_value_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_foundExpectedType: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_opt_7: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    if truthy(&is_undefined(&v_ignoreTypes.clone())) {
        v_value_1 = p_schemaTypeIsDistinct_ignoreTypesDefault_value(&[], &[])?;
        v_ignoreTypes = v_value_1.clone();
    }
    if truthy(&V::Bool(strict_eq(&type_of(&v_isType.clone()), &s("string")))) {
        return Ok(V::Bool(strict_eq(&v_isType.clone(), &v_expectedType.clone())));
    } else {
        v_t_3 = V::Bool(strict_eq(&kind_of(&v_isType.clone()), &s("list")));
        if truthy(&not(&v_t_3.clone())) {
            v_port_2 = adapters::port("immutable.List.isList", &[v_isType.clone()], "List.isList")?;
            v_t_3 = v_port_2.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_3.clone()))) {
            v_foundExpectedType = V::Bool(false);
            v_port_4 = adapters::port("js.iterator", &[v_isType.clone()], "isType")?;
            while truthy(&V::Bool(true)) {
                v_port_5 = adapters::port("js.next", &[v_port_4.clone()], "")?;
                if truthy(&member(&v_port_5.clone(), &s("done"))?) {
                } else {
                    v_type = member(&v_port_5.clone(), &s("value"))?;
                    if truthy(&V::Bool(strict_eq(&v_type.clone(), &v_expectedType.clone()))) {
                        v_foundExpectedType = V::Bool(true);
                        continue;
                    }
                    if truthy(&{ let t = V::Bool(strict_eq(&v_ignoreTypes.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_ignoreTypes.clone()) } }) {
                        v_opt_7 = V::Undef;
                    } else {
                        v_port_6 = adapters::port("immutable.has", &[v_ignoreTypes.clone(), v_type.clone()], "ignoreTypes?.has")?;
                        v_opt_7 = v_port_6.clone();
                    }
                    if truthy(&not(&V::Bool(truthy(&v_opt_7.clone())))) {
                    } else {
                        continue;
                    }
                    return Ok(V::Bool(false));
                }
                break;
            }
            return Ok(v_foundExpectedType.clone());
        } else {
            return Ok(V::Bool(false));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaTypeToDistinct (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaTypeToDistinct/schemaTypeToDistinct.ts:44#schemaTypeToDistinct
pub fn p_schemaTypeToDistinct_schemaTypeToDistinct(bound: &[V], args: &[V]) -> R {
    let mut v_schemaType = arg(args, 0);
    let mut v_noInputTypes = arg(args, 1);
    let mut v_distinctInputType: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_reducedTypes: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    if truthy(&is_undefined(&v_noInputTypes.clone())) {
        v_noInputTypes = arr(vec![s("null")]);
    }
    v_distinctInputType = V::Undef;
    if truthy(&not(&V::Bool(truthy(&v_schemaType.clone())))) {
        return Ok(v_distinctInputType.clone());
    } else {
        if truthy(&V::Bool(strict_eq(&type_of(&v_schemaType.clone()), &s("string")))) {
            v_distinctInputType = v_schemaType.clone();
        } else if truthy(&{ let t = V::Bool(strict_eq(&kind_of(&v_schemaType.clone()), &s("list"))); if truthy(&t) { V::Bool(strict_eq(&member(&v_schemaType.clone(), &s("length"))?, &n(1.0_f64))) } else { t } }) {
            v_distinctInputType = member(&v_schemaType.clone(), &n(0.0_f64))?;
        } else {
            v_port_1 = adapters::port("immutable.List.isList", &[v_schemaType.clone()], "List.isList")?;
            if truthy(&{ let t = V::Bool(truthy(&v_port_1.clone())); if truthy(&t) { V::Bool(strict_eq(&member(&v_schemaType.clone(), &s("size"))?, &n(1.0_f64))) } else { t } }) {
                v_port_2 = adapters::port("immutable.get", &[v_schemaType.clone(), n(0.0_f64)], "")?;
                v_distinctInputType = v_port_2.clone();
            } else {
                v_t_3 = V::Bool(strict_eq(&kind_of(&v_schemaType.clone()), &s("list")));
                v_t_5 = (if truthy(&v_t_3.clone()) { member(&v_schemaType.clone(), &s("length"))? } else { v_t_3.clone() });
                if truthy(&not(&V::Bool(truthy(&v_t_5.clone())))) {
                    v_port_4 = adapters::port("immutable.List.isList", &[v_schemaType.clone()], "List.isList")?;
                    v_t_5 = (if truthy(&V::Bool(truthy(&v_port_4.clone()))) { member(&v_schemaType.clone(), &s("size"))? } else { v_port_4.clone() });
                }
                if truthy(&V::Bool(truthy(&v_t_5.clone()))) {
                    v_port_6 = adapters::port("immutable.reduce", &[v_schemaType.clone(), proc_value(p_schemaTypeToDistinct_schemaTypeToDistinct_lambda_9, vec![v_noInputTypes.clone()], ""), arr(vec![])], "")?;
                    v_reducedTypes = v_port_6.clone();
                    v_port_7 = adapters::port("immutable.sort", &[v_reducedTypes.clone()], "reducedTypes.sort")?;
                    v_port_8 = adapters::port("immutable.join", &[v_port_7.clone(), s("+")], "")?;
                    v_distinctInputType = v_port_8.clone();
                }
            }
        }
        return Ok(v_distinctInputType.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// makeTranslator (packages/ui-schema/src/Translator/makeTranslator.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Translator/makeTranslator.ts:15#makeTranslator
pub fn p_makeTranslator_makeTranslator(bound: &[V], args: &[V]) -> R {
    let mut v_dictionary = arg(args, 0);
    let mut v_locale = arg(args, 1);
    if truthy(&is_undefined(&v_locale.clone())) {
        v_locale = s("");
    }
    return Ok(proc_value(p_makeTranslator_makeTranslator_lambda_10, vec![v_locale.clone(), v_dictionary.clone()], ""));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getSchemaTranslationRelative (packages/ui-schema/src/TranslatorRelative/TranslatorRelative.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/TranslatorRelative/TranslatorRelative.ts:4#getSchemaTranslationRelative
pub fn p_TranslatorRelative_getSchemaTranslationRelative(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_context = arg(args, 1);
    let mut v_locale = arg(args, 2);
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_relSchema: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_schemaT: V = V::Undef;
    v_port_1 = adapters::port("immutable.Map.isMap", &[v_schema.clone()], "Map.isMap")?;
    v_t_3 = (if truthy(&V::Bool(truthy(&v_port_1.clone()))) { v_context.clone() } else { v_port_1.clone() });
    if truthy(&V::Bool(truthy(&v_t_3.clone()))) {
        v_port_2 = adapters::port("immutable.get", &[v_context.clone(), s("relative")], "context.get")?;
        v_t_3 = v_port_2.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_3.clone()))) {
        if truthy(&V::Bool(truthy(&v_locale.clone()))) {
            v_port_4 = adapters::port("immutable.get", &[v_schema.clone(), v_locale.clone()], "schema.get")?;
            v_t_5 = v_port_4.clone();
        } else {
            v_t_5 = v_schema.clone();
        }
        v_relSchema = v_t_5.clone();
        v_port_6 = adapters::port("immutable.Map.isMap", &[v_relSchema.clone()], "Map.isMap")?;
        if truthy(&V::Bool(truthy(&v_port_6.clone()))) {
            v_port_7 = adapters::port("immutable.get", &[v_context.clone(), s("relative")], "context.get")?;
            v_port_8 = adapters::port("immutable.getIn", &[v_relSchema.clone(), v_port_7.clone()], "relSchema.getIn")?;
            v_schemaT = v_port_8.clone();
            if truthy(&{ let t = not(&is_undefined(&v_schemaT.clone())); if truthy(&t) { V::Bool(!strict_eq(&v_schemaT.clone(), &V::Null)) } else { t } }) {
                return Ok(v_schemaT.clone());
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// translatorRelative (packages/ui-schema/src/TranslatorRelative/TranslatorRelative.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/TranslatorRelative/TranslatorRelative.ts:20#translatorRelative
pub fn p_TranslatorRelative_translatorRelative(bound: &[V], args: &[V]) -> R {
    let mut v__text = arg(args, 0);
    let mut v_context = arg(args, 1);
    let mut v_schema = arg(args, 2);
    let mut v_r_1: V = V::Undef;
    if truthy(&is_undefined(&v_schema.clone())) {
        v_schema = V::Undef;
    }
    v_r_1 = traced("TranslatorRelative_getSchemaTranslationRelative", &[v_schema.clone(), v_context.clone(), V::Undef], p_TranslatorRelative_getSchemaTranslationRelative)?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// beautifyKey (packages/ui-schema/src/Utils/beautify/beautify.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/beautify/beautify.ts:62#beautifyKey
pub fn p_beautify_beautifyKey(bound: &[V], args: &[V]) -> R {
    let mut v_name = arg(args, 0);
    let mut v_tt = arg(args, 1);
    let mut v_port_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    if truthy(&is_undefined(&v_tt.clone())) {
        v_tt = V::Bool(true);
    }
    if truthy(&not(&V::Bool(truthy(&v_tt.clone())))) {
        if truthy(&V::Bool(strict_eq(&type_of(&v_name.clone()), &s("number")))) {
            v_port_1 = adapters::port("js.String", &[v_name.clone()], "String")?;
            v_t_2 = v_port_1.clone();
        } else {
            v_t_2 = v_name.clone();
        }
        return Ok(v_t_2.clone());
    } else if truthy(&V::Bool(strict_eq(&type_of(&v_tt.clone()), &s("string")))) {
        v_r_3 = p_beautify_textTransform(&[], &[v_name.clone(), v_tt.clone()])?;
        return Ok(v_r_3.clone());
    } else {
        v_r_4 = p_beautify_beauty(&[], &[v_name.clone(), V::Undef])?;
        return Ok(v_r_4.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getSchemaId (packages/ui-schema/src/Utils/getSchema/getSchema.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/getSchema/getSchema.ts:3#getSchemaId
pub fn p_getSchema_getSchemaId(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_opt_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_opt_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_id: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema.clone()) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), s("$id")], "schema?.get")?;
        v_opt_2 = v_port_1.clone();
    }
    v_t_5 = v_opt_2.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_5.clone())))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_schema.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema.clone()) } }) {
            v_opt_4 = V::Undef;
        } else {
            v_port_3 = adapters::port("immutable.get", &[v_schema.clone(), s("id")], "schema?.get")?;
            v_opt_4 = v_port_3.clone();
        }
        v_t_5 = v_opt_4.clone();
    }
    v_id = v_t_5.clone();
    return Ok((if truthy(&V::Bool(strict_eq(&type_of(&v_id.clone()), &s("string")))) { v_id.clone() } else { V::Undef }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isEqual (packages/ui-schema/src/Utils/isEqual/isEqual.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isEqual/isEqual.ts:6#isEqual
pub fn p_isEqual_isEqual(bound: &[V], args: &[V]) -> R {
    let mut v_a = arg(args, 0);
    let mut v_b = arg(args, 1);
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_port_1 = adapters::port("immutable.isImmutable", &[v_b.clone()], "isImmutable")?;
    v_t_3 = v_port_1.clone();
    if truthy(&not(&V::Bool(truthy(&v_t_3.clone())))) {
        v_port_2 = adapters::port("immutable.Record.isRecord", &[v_b.clone()], "Record.isRecord")?;
        v_t_3 = v_port_2.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_3.clone()))) {
        v_port_4 = adapters::port("immutable.equals", &[v_b.clone(), v_a.clone()], "b.equals")?;
        return Ok(v_port_4.clone());
    } else if truthy(&V::Bool(strict_eq(&kind_of(&v_b.clone()), &s("list")))) {
        return Ok(V::Bool(strict_eq(&v_a.clone(), &v_b.clone())));
    } else if truthy(&V::Bool(strict_eq(&type_of(&v_b.clone()), &s("object")))) {
        return Ok(V::Bool(same_value(&v_a.clone(), &v_b.clone())));
    } else {
        return Ok(V::Bool(strict_eq(&v_a.clone(), &v_b.clone())));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isEqualObject (packages/ui-schema/src/Utils/isEqualObject/isEqualObject.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isEqualObject/isEqualObject.ts:6#isEqualObject
pub fn p_isEqualObject_isEqualObject(bound: &[V], args: &[V]) -> R {
    let mut v_a = arg(args, 0);
    let mut v_b = arg(args, 1);
    let mut v_prevKeys: V = V::Undef;
    let mut v_nextKeys: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_holds_2: V = V::Undef;
    let mut v_i_1: V = V::Undef;
    let mut v_v: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_keys_6: V = V::Undef;
    let mut v_i_7: V = V::Undef;
    let mut v_next: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    v_prevKeys = keys_of(&v_a.clone())?;
    v_nextKeys = keys_of(&v_b.clone())?;
    v_t_5 = V::Bool(!strict_eq(&length_of(&v_prevKeys.clone()), &length_of(&v_nextKeys.clone())));
    if truthy(&not(&v_t_5.clone())) {
        if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_prevKeys.clone()), &s("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_prevKeys.clone(), &s("every"))?), &s("function")))) } else { t } }) {
            v_port_3 = adapters::port("js.new.TypeError", &[s("prevKeys.every is not a function")], "prevKeys.every")?;
            return Err(v_port_3.clone());
        } else {
            v_holds_2 = V::Bool(true);
            v_i_1 = n(1.0_f64);
            while truthy(&compare("le", &v_i_1.clone(), &count(&coalesce(&v_prevKeys.clone(), &arr(vec![])))?)?) {
                v_v = at(&v_prevKeys.clone(), &v_i_1.clone())?;
                v_called_4 = method_call(&v_nextKeys.clone(), &s("includes"), &[v_v.clone()], false, false, "nextKeys.includes")?;
                if truthy(&not(&V::Bool(truthy(&v_called_4.clone())))) {
                    v_holds_2 = V::Bool(false);
                } else {
                    v_i_1 = add(&v_i_1.clone(), &n(1.0_f64))?;
                    continue;
                }
                break;
            }
            v_t_5 = not(&v_holds_2.clone());
        }
    }
    if truthy(&V::Bool(truthy(&v_t_5.clone()))) {
        return Ok(V::Bool(false));
    } else {
        v_keys_6 = keys_in(&v_b.clone())?;
        v_i_7 = n(1.0_f64);
        while truthy(&compare("le", &v_i_7.clone(), &count(&v_keys_6.clone())?)?) {
            v_next = at(&v_keys_6.clone(), &v_i_7.clone())?;
            v_r_8 = traced("isEqual_isEqual", &[member(&v_a.clone(), &v_next.clone())?, member(&v_b.clone(), &v_next.clone())?], p_isEqual_isEqual)?;
            if truthy(&not(&V::Bool(truthy(&v_r_8.clone())))) {
            } else {
                v_i_7 = add(&v_i_7.clone(), &n(1.0_f64))?;
                continue;
            }
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(true));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isImmutableDeep (packages/ui-schema/src/Utils/isImmutableDeep/isImmutableDeep.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isImmutableDeep/isImmutableDeep.ts:3#isImmutableDeep
pub fn p_isImmutableDeep_isImmutableDeep(bound: &[V], args: &[V]) -> R {
    let mut v_maybeImmutable = arg(args, 0);
    let mut v_curr = arg(args, 1);
    let mut v_scope_1: V = V::Undef;
    let mut v_setting_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_setting_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    if truthy(&is_undefined(&v_curr.clone())) {
        v_curr = V::Bool(true);
    }
    v_scope_1 = obj(vec![]);
    let _ = put(&v_scope_1.clone(), &s("curr"), v_curr.clone()).map(|_| V::Null)?;
    if truthy(&{ let t = not(&V::Bool(strict_eq(&type_of(&v_maybeImmutable.clone()), &s("object")))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_maybeImmutable.clone(), &V::Null)) } }) {
        if truthy(&{ let t = { let t = not(&V::Bool(strict_eq(&type_of(&v_maybeImmutable.clone()), &s("string")))); if truthy(&t) { not(&V::Bool(strict_eq(&type_of(&v_maybeImmutable.clone()), &s("boolean")))) } else { t } }; if truthy(&t) { not(&V::Bool(strict_eq(&type_of(&v_maybeImmutable.clone()), &s("number")))) } else { t } }) {
            v_setting_2 = crate::bridge::host_global("process.env", &[s("NODE_ENV")])?;
            if truthy(&V::Bool(strict_eq(&v_setting_2.clone(), &s("development")))) {
                v_port_3 = adapters::port("js.console.warn", &[s("is immutable, non convertible found"), v_maybeImmutable.clone()], "console.warn")?;
            }
            let _ = put(&v_scope_1.clone(), &s("curr"), V::Bool(false)).map(|_| V::Null)?;
        }
    } else {
        v_port_4 = adapters::port("immutable.List.isList", &[v_maybeImmutable.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_4.clone()))) {
            v_port_5 = adapters::port("immutable.Seq", &[v_maybeImmutable.clone()], "Seq")?;
            v_port_6 = adapters::port("immutable.forEach", &[v_port_5.clone(), proc_value(p_isImmutableDeep_isImmutableDeep_lambda_11, vec![v_scope_1.clone()], "")], "")?;
        } else {
            v_port_7 = adapters::port("immutable.Map.isMap", &[v_maybeImmutable.clone()], "Map.isMap")?;
            if truthy(&V::Bool(truthy(&v_port_7.clone()))) {
                v_port_8 = adapters::port("immutable.Seq", &[v_maybeImmutable.clone()], "Seq")?;
                v_port_9 = adapters::port("immutable.forEach", &[v_port_8.clone(), proc_value(p_isImmutableDeep_isImmutableDeep_lambda_12, vec![v_scope_1.clone()], "")], "")?;
            } else {
                v_port_10 = adapters::port("immutable.Record.isRecord", &[v_maybeImmutable.clone()], "Record.isRecord")?;
                if truthy(&V::Bool(truthy(&v_port_10.clone()))) {
                    v_port_11 = adapters::port("immutable.Seq", &[v_maybeImmutable.clone()], "Seq")?;
                    v_port_12 = adapters::port("immutable.forEach", &[v_port_11.clone(), proc_value(p_isImmutableDeep_isImmutableDeep_lambda_13, vec![v_scope_1.clone()], "")], "")?;
                } else {
                    v_setting_13 = crate::bridge::host_global("process.env", &[s("NODE_ENV")])?;
                    if truthy(&V::Bool(strict_eq(&v_setting_13.clone(), &s("development")))) {
                        v_port_14 = adapters::port("js.console.warn", &[s("is immutable, not converted found"), v_maybeImmutable.clone()], "console.warn")?;
                    }
                    let _ = put(&v_scope_1.clone(), &s("curr"), V::Bool(false)).map(|_| V::Null)?;
                }
            }
        }
    }
    return Ok(member(&v_scope_1.clone(), &s("curr"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// keysToName (packages/ui-schema/src/Utils/keysToName/keysToName.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/keysToName/keysToName.ts:8#keysToName
pub fn p_keysToName_keysToName(bound: &[V], args: &[V]) -> R {
    let mut v_keys = arg(args, 0);
    let mut v_rootName = arg(args, 1);
    let mut v_t_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_name: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_k: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_encoded: V = V::Undef;
    if truthy(&is_undefined(&v_rootName.clone())) {
        v_rootName = s("__root");
    }
    if truthy(&V::Bool(strict_eq(&kind_of(&v_keys.clone()), &s("list")))) {
        v_t_2 = not(&V::Bool(truthy(&length_of(&v_keys.clone()))));
    } else {
        v_port_1 = adapters::port("immutable.size", &[v_keys.clone()], "")?;
        v_t_2 = not(&V::Bool(truthy(&v_port_1.clone())));
    }
    if truthy(&V::Bool(truthy(&v_t_2.clone()))) {
        return Ok(v_rootName.clone());
    } else {
        v_name = s("");
        v_port_3 = adapters::port("js.iterator", &[v_keys.clone()], "keys")?;
        while truthy(&V::Bool(true)) {
            v_port_4 = adapters::port("js.next", &[v_port_3.clone()], "")?;
            if truthy(&member(&v_port_4.clone(), &s("done"))?) {
            } else {
                v_k = member(&v_port_4.clone(), &s("value"))?;
                if truthy(&V::Bool(strict_eq(&type_of(&v_k.clone()), &s("string")))) {
                    v_t_6 = encode_uri_component(&v_k.clone())?;
                } else {
                    v_port_5 = adapters::port("js.String", &[v_k.clone()], "String")?;
                    v_t_6 = v_port_5.clone();
                }
                v_encoded = v_t_6.clone();
                if truthy(&V::Bool(truthy(&v_name.clone()))) {
                    v_name = add(&v_name.clone(), &add(&add(&s("["), &string_of(&v_encoded.clone())?)?, &s("]"))?)?;
                } else {
                    v_name = add(&v_name.clone(), &v_encoded.clone())?;
                }
                continue;
            }
            break;
        }
        return Ok(v_name.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// mergeSchema (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/mergeSchema/mergeSchema.ts:6#mergeSchema
pub fn p_mergeSchema_mergeSchema(bound: &[V], args: &[V]) -> R {
    let mut v_aSchema = arg(args, 0);
    let mut v_bSchema = arg(args, 1);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_r_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_r_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_aOneOf: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_bOneOf: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_opt_25: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_t_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_bSchemaTmp: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    if truthy(&is_undefined(&v_bSchema.clone())) {
        v_port_1 = adapters::port("immutable.Map", &[], "Map")?;
        v_bSchema = v_port_1.clone();
    }
    v_port_2 = adapters::port("immutable.get", &[v_bSchema.clone(), s("properties")], "bSchema.get")?;
    if truthy(&V::Bool(truthy(&v_port_2.clone()))) {
        v_port_3 = adapters::port("immutable.get", &[v_aSchema.clone(), s("properties")], "aSchema.get")?;
        if truthy(&V::Bool(truthy(&v_port_3.clone()))) {
            v_port_4 = adapters::port("immutable.update", &[v_aSchema.clone(), s("properties"), proc_value(p_mergeSchema_mergeSchema_lambda_14, vec![v_bSchema.clone()], "")], "aSchema.update")?;
            v_aSchema = v_port_4.clone();
        } else {
            v_port_5 = adapters::port("immutable.get", &[v_bSchema.clone(), s("properties")], "bSchema.get")?;
            v_port_6 = adapters::port("immutable.set", &[v_aSchema.clone(), s("properties"), v_port_5.clone()], "aSchema.set")?;
            v_aSchema = v_port_6.clone();
        }
    }
    v_port_7 = adapters::port("immutable.get", &[v_bSchema.clone(), s("required")], "bSchema.get")?;
    if truthy(&V::Bool(truthy(&v_port_7.clone()))) {
        v_port_8 = adapters::port("immutable.get", &[v_aSchema.clone(), s("required")], "aSchema.get")?;
        if truthy(&V::Bool(truthy(&v_port_8.clone()))) {
            v_port_9 = adapters::port("immutable.get", &[v_aSchema.clone(), s("required")], "aSchema.get")?;
            v_port_10 = adapters::port("immutable.get", &[v_bSchema.clone(), s("required")], "bSchema.get")?;
            v_r_11 = p_mergeSchema_mergeListUnique(&[], &[v_port_9.clone(), v_port_10.clone()])?;
            v_port_12 = adapters::port("immutable.set", &[v_aSchema.clone(), s("required"), v_r_11.clone()], "aSchema.set")?;
            v_aSchema = v_port_12.clone();
        } else {
            v_port_13 = adapters::port("immutable.get", &[v_bSchema.clone(), s("required")], "bSchema.get")?;
            v_port_14 = adapters::port("immutable.set", &[v_aSchema.clone(), s("required"), v_port_13.clone()], "aSchema.set")?;
            v_aSchema = v_port_14.clone();
        }
    }
    v_port_15 = adapters::port("immutable.get", &[v_bSchema.clone(), s("enum")], "bSchema.get")?;
    if truthy(&V::Bool(truthy(&v_port_15.clone()))) {
        v_port_16 = adapters::port("immutable.get", &[v_aSchema.clone(), s("enum")], "aSchema.get")?;
        v_port_17 = adapters::port("immutable.get", &[v_bSchema.clone(), s("enum")], "bSchema.get")?;
        v_r_18 = p_mergeSchema_mergeListUnique(&[], &[v_port_16.clone(), v_port_17.clone()])?;
        v_port_19 = adapters::port("immutable.set", &[v_aSchema.clone(), s("enum"), v_r_18.clone()], "aSchema.set")?;
        v_aSchema = v_port_19.clone();
    }
    v_port_20 = adapters::port("immutable.get", &[v_bSchema.clone(), s("oneOf")], "bSchema.get")?;
    if truthy(&V::Bool(truthy(&v_port_20.clone()))) {
        v_port_21 = adapters::port("immutable.get", &[v_aSchema.clone(), s("oneOf")], "aSchema.get")?;
        v_aOneOf = v_port_21.clone();
        v_port_22 = adapters::port("immutable.get", &[v_bSchema.clone(), s("oneOf")], "bSchema.get")?;
        v_bOneOf = v_port_22.clone();
        v_port_23 = adapters::port("immutable.List.isList", &[v_aOneOf.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_23.clone()))) {
            if truthy(&{ let t = V::Bool(strict_eq(&v_aOneOf.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_aOneOf.clone()) } }) {
                v_opt_25 = V::Undef;
            } else {
                v_port_24 = adapters::port("immutable.concat", &[v_aOneOf.clone(), v_bOneOf.clone()], "aOneOf?.concat")?;
                v_opt_25 = v_port_24.clone();
            }
            v_t_26 = v_opt_25.clone();
        } else {
            v_t_26 = v_bOneOf.clone();
        }
        v_port_27 = adapters::port("immutable.set", &[v_aSchema.clone(), s("oneOf"), v_t_26.clone()], "aSchema.set")?;
        v_aSchema = v_port_27.clone();
    }
    v_bSchemaTmp = v_bSchema.clone();
    v_port_28 = adapters::port("immutable.deleteAll", &[v_bSchemaTmp.clone(), arr(vec![s("properties"), s("required"), s("enum"), s("oneOf")])], "bSchemaTmp.deleteAll")?;
    v_bSchemaTmp = v_port_28.clone();
    v_port_29 = adapters::port("immutable.mergeDeep", &[v_aSchema.clone(), v_bSchemaTmp.clone()], "aSchema.mergeDeep")?;
    v_aSchema = v_port_29.clone();
    return Ok(v_aSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// moveItem (packages/ui-schema/src/Utils/moveItem/moveItem.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/moveItem/moveItem.ts:6#moveItem
pub fn p_moveItem_moveItem(bound: &[V], args: &[V]) -> R {
    let mut v_value = arg(args, 0);
    let mut v_oldI = arg(args, 1);
    let mut v_newI = arg(args, 2);
    let mut v_t_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_srcItem: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_t_2 = { let t = not(&V::Bool(truthy(&v_value.clone()))); if truthy(&t) { t } else { compare("lt", &v_newI.clone(), &n(0.0_f64))? } };
    if truthy(&not(&v_t_2.clone())) {
        v_port_1 = adapters::port("immutable.size", &[v_value.clone()], "")?;
        v_t_2 = compare("le", &v_port_1.clone(), &v_newI.clone())?;
    }
    v_t_4 = (if truthy(&V::Bool(truthy(&v_t_2.clone()))) { v_t_2.clone() } else { compare("lt", &v_oldI.clone(), &n(0.0_f64))? });
    if truthy(&not(&V::Bool(truthy(&v_t_4.clone())))) {
        v_port_3 = adapters::port("immutable.size", &[v_value.clone()], "")?;
        v_t_4 = compare("le", &v_port_3.clone(), &v_oldI.clone())?;
    }
    if truthy(&V::Bool(truthy(&v_t_4.clone()))) {
        return Ok(v_value.clone());
    } else {
        v_port_5 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_5.clone()))) {
            v_port_6 = adapters::port("immutable.get", &[v_value.clone(), v_oldI.clone()], "value.get")?;
            v_srcItem = v_port_6.clone();
            v_port_7 = adapters::port("immutable.splice", &[v_value.clone(), v_oldI.clone(), n(1.0_f64)], "value.splice")?;
            v_port_8 = adapters::port("immutable.splice", &[v_port_7.clone(), v_newI.clone(), n(0.0_f64), v_srcItem.clone()], "")?;
            return Ok(v_port_8.clone());
        } else {
            return Ok(v_value.clone());
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// sortScalarList (packages/ui-schema/src/Utils/sortScalarList/sortScalarList.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/sortScalarList/sortScalarList.ts:3#sortScalarList
pub fn p_sortScalarList_sortScalarList(bound: &[V], args: &[V]) -> R {
    let mut v_list = arg(args, 0);
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.sort", &[v_list.clone(), proc_value(p_sortScalarList_sortScalarList_lambda_15, vec![], "")], "list.sort")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidatorOutput.addError (packages/ui-schema/src/ValidatorOutput/ValidatorOutput.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/ValidatorOutput/ValidatorOutput.ts:62#ValidatorOutput.addError
pub fn p_ValidatorOutput_ValidatorOutput_addError(bound: &[V], args: &[V]) -> R {
    let mut v_this = arg(args, 0);
    let mut v_error_ = arg(args, 1);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&member(&v_this.clone(), &s("errors"))?, &s("push"), &[(if truthy(&V::Bool(strict_eq(&type_of(&v_error_.clone()), &s("string")))) { obj(vec![("error", v_error_.clone())]) } else { v_error_.clone() })], false, false, "this.errors.push")?;
    let _ = put(&v_this.clone(), &s("errCount"), increment(&to_numeric(&member(&v_this.clone(), &s("errCount"))?)?)?).map(|_| V::Null)?;
    return Ok(v_this.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidatorOutput (a new one)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/ValidatorOutput/ValidatorOutput.ts:57#ValidatorOutput (a new one)
pub fn p_ValidatorOutput_ValidatorOutput_init(bound: &[V], args: &[V]) -> R {
    let mut v_this = arg(args, 0);
    let _ = put(&v_this.clone(), &s("errCount"), n(0.0_f64)).map(|_| V::Null)?;
    let _ = put(&v_this.clone(), &s("errors"), arr(vec![])).map(|_| V::Null)?;
    let _ = put(&v_this.clone(), &s("annotations"), arr(vec![])).map(|_| V::Null)?;
    return Ok(v_this.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:83#walkBranch
pub fn p_walkBranch_walkBranch(bound: &[V], args: &[V]) -> R {
    let mut v_branch = arg(args, 0);
    let mut v_context = arg(args, 1);
    let mut v_arg_2 = arg(args, 2);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_onSchema: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_onRef: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_collectionBranch: V = V::Undef;
    let mut v_was_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_item_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_done_14: V = V::Undef;
    let mut v_part_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_nestedKey: V = V::Undef;
    let mut v_part_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_nestedSchema: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_r_20: V = V::Undef;
    let mut v_childBranch: V = V::Undef;
    let mut v_called_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_r_23: V = V::Undef;
    let mut v_was_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_item_29: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_done_31: V = V::Undef;
    let mut v_part_32: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_part_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_r_37: V = V::Undef;
    let mut v_called_38: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_r_41: V = V::Undef;
    let mut v_canonicalRef: V = V::Undef;
    let mut v_called_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_r_44: V = V::Undef;
    let mut v_was_45: V = V::Undef;
    let mut v_port_46: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    let mut v_port_48: V = V::Undef;
    let mut v_port_49: V = V::Undef;
    let mut v_item_50: V = V::Undef;
    let mut v_port_51: V = V::Undef;
    let mut v_done_52: V = V::Undef;
    let mut v_part_53: V = V::Undef;
    let mut v_port_54: V = V::Undef;
    let mut v_part_55: V = V::Undef;
    let mut v_port_56: V = V::Undef;
    let mut v_port_57: V = V::Undef;
    let mut v_r_58: V = V::Undef;
    let mut v_called_59: V = V::Undef;
    let mut v_port_60: V = V::Undef;
    let mut v_r_61: V = V::Undef;
    let mut v_was_62: V = V::Undef;
    let mut v_port_63: V = V::Undef;
    let mut v_port_64: V = V::Undef;
    let mut v_port_65: V = V::Undef;
    let mut v_port_66: V = V::Undef;
    let mut v_item_67: V = V::Undef;
    let mut v_port_68: V = V::Undef;
    let mut v_done_69: V = V::Undef;
    let mut v_part_70: V = V::Undef;
    let mut v_port_71: V = V::Undef;
    let mut v_part_72: V = V::Undef;
    let mut v_port_73: V = V::Undef;
    let mut v_port_74: V = V::Undef;
    let mut v_r_75: V = V::Undef;
    let mut v_called_76: V = V::Undef;
    let mut v_port_77: V = V::Undef;
    let mut v_port_78: V = V::Undef;
    let mut v_port_79: V = V::Undef;
    let mut v_r_80: V = V::Undef;
    let mut v_was_81: V = V::Undef;
    let mut v_port_82: V = V::Undef;
    let mut v_port_83: V = V::Undef;
    let mut v_port_84: V = V::Undef;
    let mut v_port_85: V = V::Undef;
    let mut v_port_86: V = V::Undef;
    let mut v_item_87: V = V::Undef;
    let mut v_port_88: V = V::Undef;
    let mut v_done_89: V = V::Undef;
    let mut v_part_90: V = V::Undef;
    let mut v_port_91: V = V::Undef;
    let mut v_part_92: V = V::Undef;
    let mut v_port_93: V = V::Undef;
    let mut v_port_94: V = V::Undef;
    let mut v_r_95: V = V::Undef;
    let mut v_called_96: V = V::Undef;
    let mut v_was_97: V = V::Undef;
    let mut v_port_98: V = V::Undef;
    let mut v_port_99: V = V::Undef;
    let mut v_r_100: V = V::Undef;
    let mut v_called_101: V = V::Undef;
    let mut v_port_102: V = V::Undef;
    let mut v_r_103: V = V::Undef;
    let mut v_was_104: V = V::Undef;
    let mut v_port_105: V = V::Undef;
    let mut v_port_106: V = V::Undef;
    let mut v_port_107: V = V::Undef;
    let mut v_port_108: V = V::Undef;
    let mut v_port_109: V = V::Undef;
    let mut v_item_110: V = V::Undef;
    let mut v_port_111: V = V::Undef;
    let mut v_done_112: V = V::Undef;
    let mut v_part_113: V = V::Undef;
    let mut v_port_114: V = V::Undef;
    let mut v_part_115: V = V::Undef;
    let mut v_port_116: V = V::Undef;
    let mut v_port_117: V = V::Undef;
    let mut v_r_118: V = V::Undef;
    let mut v_called_119: V = V::Undef;
    let mut v_compositionKeywords: V = V::Undef;
    let mut v_port_120: V = V::Undef;
    let mut v_nestedSchemaKeyword: V = V::Undef;
    let mut v_port_121: V = V::Undef;
    v_check_1 = destructure(&v_arg_2.clone(), &s("onSchema"), &V::Null)?;
    v_part_2 = member(&v_arg_2.clone(), &s("onSchema"))?;
    v_onSchema = v_part_2.clone();
    v_part_3 = member(&v_arg_2.clone(), &s("onRef"))?;
    v_onRef = v_part_3.clone();
    v_called_4 = method_call(&v_branch.clone(), &s("value"), &[], false, false, "branch.value")?;
    v_schema = v_called_4.clone();
    v_port_5 = adapters::port("immutable.get", &[v_schema.clone(), s("$defs")], "schema.get")?;
    if truthy(&V::Bool(truthy(&v_port_5.clone()))) {
        v_r_6 = p_walkBranch_addBranch(&[], &[v_branch.clone(), s("$defs"), arr(vec![])])?;
        v_collectionBranch = v_r_6.clone();
        v_was_7 = member(&v_collectionBranch.clone(), &s("children"))?;
        if truthy(&not(&V::Bool(truthy(&v_was_7.clone())))) {
            v_port_8 = adapters::port("js.new.Map", &[], "")?;
            v_was_7 = v_port_8.clone();
            let _ = put(&v_collectionBranch.clone(), &s("children"), v_was_7.clone()).map(|_| V::Null)?;
        }
        v_port_9 = adapters::port("immutable.get", &[v_schema.clone(), s("$defs")], "schema.get")?;
        v_port_10 = adapters::port("js.iterator", &[v_port_9.clone()], "schema.get")?;
        while truthy(&V::Bool(true)) {
            v_port_11 = adapters::port("js.next", &[v_port_10.clone()], "schema.get")?;
            if truthy(&member(&v_port_11.clone(), &s("done"))?) {
            } else {
                v_item_12 = member(&v_port_11.clone(), &s("value"))?;
                v_port_13 = adapters::port("js.iterator", &[v_item_12.clone()], "")?;
                v_done_14 = V::Bool(false);
                v_part_15 = V::Undef;
                if truthy(&not(&v_done_14.clone())) {
                    v_port_16 = adapters::port("js.next", &[v_port_13.clone()], "")?;
                    if truthy(&member(&v_port_16.clone(), &s("done"))?) {
                        v_done_14 = V::Bool(true);
                    } else {
                        v_part_15 = member(&v_port_16.clone(), &s("value"))?;
                    }
                }
                v_nestedKey = v_part_15.clone();
                v_part_17 = V::Undef;
                if truthy(&not(&v_done_14.clone())) {
                    v_port_18 = adapters::port("js.next", &[v_port_13.clone()], "")?;
                    if truthy(&member(&v_port_18.clone(), &s("done"))?) {
                        v_done_14 = V::Bool(true);
                    } else {
                        v_part_17 = member(&v_port_18.clone(), &s("value"))?;
                    }
                }
                v_nestedSchema = v_part_17.clone();
                if truthy(&not(&v_done_14.clone())) {
                    v_port_19 = adapters::port("js.iteratorClose", &[v_port_13.clone()], "")?;
                }
                v_r_20 = p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member(&v_branch.clone(), &s("canonical"))?, v_nestedKey.clone(), arr(vec![]), v_nestedSchema.clone(), v_context.clone()])?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_20.clone()), &s("error")))) {
                } else {
                    v_childBranch = v_r_20.clone();
                    v_called_21 = call_text(&v_onSchema.clone(), &[v_childBranch.clone()], "onSchema")?;
                    continue;
                }
                return Ok(v_r_20.clone());
            }
            break;
        }
    }
    v_port_22 = adapters::port("immutable.get", &[v_schema.clone(), s("definitions")], "schema.get")?;
    if truthy(&V::Bool(truthy(&v_port_22.clone()))) {
        v_r_23 = p_walkBranch_addBranch(&[], &[v_branch.clone(), s("definitions"), arr(vec![])])?;
        v_collectionBranch = v_r_23.clone();
        v_was_24 = member(&v_collectionBranch.clone(), &s("children"))?;
        if truthy(&not(&V::Bool(truthy(&v_was_24.clone())))) {
            v_port_25 = adapters::port("js.new.Map", &[], "")?;
            v_was_24 = v_port_25.clone();
            let _ = put(&v_collectionBranch.clone(), &s("children"), v_was_24.clone()).map(|_| V::Null)?;
        }
        v_port_26 = adapters::port("immutable.get", &[v_schema.clone(), s("definitions")], "schema.get")?;
        v_port_27 = adapters::port("js.iterator", &[v_port_26.clone()], "schema.get")?;
        while truthy(&V::Bool(true)) {
            v_port_28 = adapters::port("js.next", &[v_port_27.clone()], "schema.get")?;
            if truthy(&member(&v_port_28.clone(), &s("done"))?) {
            } else {
                v_item_29 = member(&v_port_28.clone(), &s("value"))?;
                v_port_30 = adapters::port("js.iterator", &[v_item_29.clone()], "")?;
                v_done_31 = V::Bool(false);
                v_part_32 = V::Undef;
                if truthy(&not(&v_done_31.clone())) {
                    v_port_33 = adapters::port("js.next", &[v_port_30.clone()], "")?;
                    if truthy(&member(&v_port_33.clone(), &s("done"))?) {
                        v_done_31 = V::Bool(true);
                    } else {
                        v_part_32 = member(&v_port_33.clone(), &s("value"))?;
                    }
                }
                v_nestedKey = v_part_32.clone();
                v_part_34 = V::Undef;
                if truthy(&not(&v_done_31.clone())) {
                    v_port_35 = adapters::port("js.next", &[v_port_30.clone()], "")?;
                    if truthy(&member(&v_port_35.clone(), &s("done"))?) {
                        v_done_31 = V::Bool(true);
                    } else {
                        v_part_34 = member(&v_port_35.clone(), &s("value"))?;
                    }
                }
                v_nestedSchema = v_part_34.clone();
                if truthy(&not(&v_done_31.clone())) {
                    v_port_36 = adapters::port("js.iteratorClose", &[v_port_30.clone()], "")?;
                }
                v_r_37 = p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member(&v_branch.clone(), &s("canonical"))?, v_nestedKey.clone(), arr(vec![]), v_nestedSchema.clone(), v_context.clone()])?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_37.clone()), &s("error")))) {
                } else {
                    v_childBranch = v_r_37.clone();
                    v_called_38 = call_text(&v_onSchema.clone(), &[v_childBranch.clone()], "onSchema")?;
                    continue;
                }
                return Ok(v_r_37.clone());
            }
            break;
        }
    }
    v_port_39 = adapters::port("immutable.get", &[v_schema.clone(), s("$ref")], "schema.get")?;
    if truthy(&V::Bool(truthy(&v_port_39.clone()))) {
        v_port_40 = adapters::port("immutable.get", &[v_schema.clone(), s("$ref")], "schema.get")?;
        v_r_41 = traced("Canonical_resolveCanonicalId", &[obj(vec![("id", v_port_40.clone()), ("parent", member(&v_branch.clone(), &s("canonical"))?), ("retrievalUri", (if truthy(&{ let t = V::Bool(strict_eq(&v_context.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_context.clone()) } }) { V::Undef } else { member(&v_context.clone(), &s("retrievalUri"))? }))])], p_Canonical_resolveCanonicalId)?;
        v_canonicalRef = v_r_41.clone();
        v_called_42 = call_text(&v_onRef.clone(), &[v_canonicalRef.clone()], "onRef")?;
        let _ = put(&v_branch.clone(), &s("value"), proc_value(p_walkBranch_walkBranch_lambda_16, vec![v_schema.clone(), v_canonicalRef.clone()], "")).map(|_| V::Null)?;
    }
    v_port_43 = adapters::port("immutable.get", &[v_schema.clone(), s("properties")], "schema.get")?;
    if truthy(&V::Bool(truthy(&v_port_43.clone()))) {
        v_r_44 = p_walkBranch_addBranch(&[], &[v_branch.clone(), s("properties"), arr(vec![])])?;
        v_collectionBranch = v_r_44.clone();
        v_was_45 = member(&v_collectionBranch.clone(), &s("children"))?;
        if truthy(&not(&V::Bool(truthy(&v_was_45.clone())))) {
            v_port_46 = adapters::port("js.new.Map", &[], "")?;
            v_was_45 = v_port_46.clone();
            let _ = put(&v_collectionBranch.clone(), &s("children"), v_was_45.clone()).map(|_| V::Null)?;
        }
        v_port_47 = adapters::port("immutable.get", &[v_schema.clone(), s("properties")], "schema.get")?;
        v_port_48 = adapters::port("js.iterator", &[v_port_47.clone()], "schema.get")?;
        while truthy(&V::Bool(true)) {
            v_port_49 = adapters::port("js.next", &[v_port_48.clone()], "schema.get")?;
            if truthy(&member(&v_port_49.clone(), &s("done"))?) {
            } else {
                v_item_50 = member(&v_port_49.clone(), &s("value"))?;
                v_port_51 = adapters::port("js.iterator", &[v_item_50.clone()], "")?;
                v_done_52 = V::Bool(false);
                v_part_53 = V::Undef;
                if truthy(&not(&v_done_52.clone())) {
                    v_port_54 = adapters::port("js.next", &[v_port_51.clone()], "")?;
                    if truthy(&member(&v_port_54.clone(), &s("done"))?) {
                        v_done_52 = V::Bool(true);
                    } else {
                        v_part_53 = member(&v_port_54.clone(), &s("value"))?;
                    }
                }
                v_nestedKey = v_part_53.clone();
                v_part_55 = V::Undef;
                if truthy(&not(&v_done_52.clone())) {
                    v_port_56 = adapters::port("js.next", &[v_port_51.clone()], "")?;
                    if truthy(&member(&v_port_56.clone(), &s("done"))?) {
                        v_done_52 = V::Bool(true);
                    } else {
                        v_part_55 = member(&v_port_56.clone(), &s("value"))?;
                    }
                }
                v_nestedSchema = v_part_55.clone();
                if truthy(&not(&v_done_52.clone())) {
                    v_port_57 = adapters::port("js.iteratorClose", &[v_port_51.clone()], "")?;
                }
                v_r_58 = p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member(&v_branch.clone(), &s("canonical"))?, v_nestedKey.clone(), arr(vec![obj(vec![("type", s("property")), ("key", v_nestedKey.clone())])]), v_nestedSchema.clone(), v_context.clone()])?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_58.clone()), &s("error")))) {
                } else {
                    v_childBranch = v_r_58.clone();
                    v_called_59 = call_text(&v_onSchema.clone(), &[v_childBranch.clone()], "onSchema")?;
                    continue;
                }
                return Ok(v_r_58.clone());
            }
            break;
        }
    }
    v_port_60 = adapters::port("immutable.get", &[v_schema.clone(), s("patternProperties")], "schema.get")?;
    if truthy(&V::Bool(truthy(&v_port_60.clone()))) {
        v_r_61 = p_walkBranch_addBranch(&[], &[v_branch.clone(), s("patternProperties"), arr(vec![])])?;
        v_collectionBranch = v_r_61.clone();
        v_was_62 = member(&v_collectionBranch.clone(), &s("children"))?;
        if truthy(&not(&V::Bool(truthy(&v_was_62.clone())))) {
            v_port_63 = adapters::port("js.new.Map", &[], "")?;
            v_was_62 = v_port_63.clone();
            let _ = put(&v_collectionBranch.clone(), &s("children"), v_was_62.clone()).map(|_| V::Null)?;
        }
        v_port_64 = adapters::port("immutable.get", &[v_schema.clone(), s("patternProperties")], "schema.get")?;
        v_port_65 = adapters::port("js.iterator", &[v_port_64.clone()], "schema.get")?;
        while truthy(&V::Bool(true)) {
            v_port_66 = adapters::port("js.next", &[v_port_65.clone()], "schema.get")?;
            if truthy(&member(&v_port_66.clone(), &s("done"))?) {
            } else {
                v_item_67 = member(&v_port_66.clone(), &s("value"))?;
                v_port_68 = adapters::port("js.iterator", &[v_item_67.clone()], "")?;
                v_done_69 = V::Bool(false);
                v_part_70 = V::Undef;
                if truthy(&not(&v_done_69.clone())) {
                    v_port_71 = adapters::port("js.next", &[v_port_68.clone()], "")?;
                    if truthy(&member(&v_port_71.clone(), &s("done"))?) {
                        v_done_69 = V::Bool(true);
                    } else {
                        v_part_70 = member(&v_port_71.clone(), &s("value"))?;
                    }
                }
                v_nestedKey = v_part_70.clone();
                v_part_72 = V::Undef;
                if truthy(&not(&v_done_69.clone())) {
                    v_port_73 = adapters::port("js.next", &[v_port_68.clone()], "")?;
                    if truthy(&member(&v_port_73.clone(), &s("done"))?) {
                        v_done_69 = V::Bool(true);
                    } else {
                        v_part_72 = member(&v_port_73.clone(), &s("value"))?;
                    }
                }
                v_nestedSchema = v_part_72.clone();
                if truthy(&not(&v_done_69.clone())) {
                    v_port_74 = adapters::port("js.iteratorClose", &[v_port_68.clone()], "")?;
                }
                v_r_75 = p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member(&v_branch.clone(), &s("canonical"))?, v_nestedKey.clone(), arr(vec![obj(vec![("type", s("patternProperty")), ("key", v_nestedKey.clone())])]), v_nestedSchema.clone(), v_context.clone()])?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_75.clone()), &s("error")))) {
                } else {
                    v_childBranch = v_r_75.clone();
                    v_called_76 = call_text(&v_onSchema.clone(), &[v_childBranch.clone()], "onSchema")?;
                    continue;
                }
                return Ok(v_r_75.clone());
            }
            break;
        }
    }
    v_port_77 = adapters::port("immutable.get", &[v_schema.clone(), s("items")], "schema.get")?;
    if truthy(&V::Bool(truthy(&v_port_77.clone()))) {
        v_port_78 = adapters::port("immutable.get", &[v_schema.clone(), s("items")], "schema.get")?;
        v_port_79 = adapters::port("immutable.List.isList", &[v_port_78.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_79.clone()))) {
            v_r_80 = p_walkBranch_addBranch(&[], &[v_branch.clone(), s("items"), arr(vec![])])?;
            v_collectionBranch = v_r_80.clone();
            v_was_81 = member(&v_collectionBranch.clone(), &s("children"))?;
            if truthy(&not(&V::Bool(truthy(&v_was_81.clone())))) {
                v_port_82 = adapters::port("js.new.Map", &[], "")?;
                v_was_81 = v_port_82.clone();
                let _ = put(&v_collectionBranch.clone(), &s("children"), v_was_81.clone()).map(|_| V::Null)?;
            }
            v_port_83 = adapters::port("immutable.get", &[v_schema.clone(), s("items")], "schema.get")?;
            v_port_84 = or_not_iterable(adapters::port("immutable.entries", &[v_port_83.clone()], ""))?;
            v_port_85 = adapters::port("js.iterator", &[v_port_84.clone()], "")?;
            while truthy(&V::Bool(true)) {
                v_port_86 = adapters::port("js.next", &[v_port_85.clone()], "")?;
                if truthy(&member(&v_port_86.clone(), &s("done"))?) {
                } else {
                    v_item_87 = member(&v_port_86.clone(), &s("value"))?;
                    v_port_88 = adapters::port("js.iterator", &[v_item_87.clone()], "")?;
                    v_done_89 = V::Bool(false);
                    v_part_90 = V::Undef;
                    if truthy(&not(&v_done_89.clone())) {
                        v_port_91 = adapters::port("js.next", &[v_port_88.clone()], "")?;
                        if truthy(&member(&v_port_91.clone(), &s("done"))?) {
                            v_done_89 = V::Bool(true);
                        } else {
                            v_part_90 = member(&v_port_91.clone(), &s("value"))?;
                        }
                    }
                    v_nestedKey = v_part_90.clone();
                    v_part_92 = V::Undef;
                    if truthy(&not(&v_done_89.clone())) {
                        v_port_93 = adapters::port("js.next", &[v_port_88.clone()], "")?;
                        if truthy(&member(&v_port_93.clone(), &s("done"))?) {
                            v_done_89 = V::Bool(true);
                        } else {
                            v_part_92 = member(&v_port_93.clone(), &s("value"))?;
                        }
                    }
                    v_nestedSchema = v_part_92.clone();
                    if truthy(&not(&v_done_89.clone())) {
                        v_port_94 = adapters::port("js.iteratorClose", &[v_port_88.clone()], "")?;
                    }
                    v_r_95 = p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member(&v_branch.clone(), &s("canonical"))?, v_nestedKey.clone(), arr(vec![obj(vec![("type", s("prefixItem")), ("key", v_nestedKey.clone())])]), v_nestedSchema.clone(), v_context.clone()])?;
                    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_95.clone()), &s("error")))) {
                    } else {
                        v_childBranch = v_r_95.clone();
                        v_called_96 = call_text(&v_onSchema.clone(), &[v_childBranch.clone()], "onSchema")?;
                        continue;
                    }
                    return Ok(v_r_95.clone());
                }
                break;
            }
        } else {
            v_was_97 = member(&v_branch.clone(), &s("children"))?;
            if truthy(&not(&V::Bool(truthy(&v_was_97.clone())))) {
                v_port_98 = adapters::port("js.new.Map", &[], "")?;
                v_was_97 = v_port_98.clone();
                let _ = put(&v_branch.clone(), &s("children"), v_was_97.clone()).map(|_| V::Null)?;
            }
            v_port_99 = adapters::port("immutable.get", &[v_schema.clone(), s("items")], "schema.get")?;
            v_r_100 = p_walkBranch_addSchemaBranch(&[], &[v_branch.clone(), member(&v_branch.clone(), &s("canonical"))?, s("items"), arr(vec![obj(vec![("type", s("item"))])]), v_port_99.clone(), v_context.clone()])?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_100.clone()), &s("error")))) {
                return Ok(v_r_100.clone());
            } else {
                v_childBranch = v_r_100.clone();
                v_called_101 = call_text(&v_onSchema.clone(), &[v_childBranch.clone()], "onSchema")?;
            }
        }
    }
    v_port_102 = adapters::port("immutable.get", &[v_schema.clone(), s("prefixItems")], "schema.get")?;
    if truthy(&V::Bool(truthy(&v_port_102.clone()))) {
        v_r_103 = p_walkBranch_addBranch(&[], &[v_branch.clone(), s("prefixItems"), arr(vec![])])?;
        v_collectionBranch = v_r_103.clone();
        v_was_104 = member(&v_collectionBranch.clone(), &s("children"))?;
        if truthy(&not(&V::Bool(truthy(&v_was_104.clone())))) {
            v_port_105 = adapters::port("js.new.Map", &[], "")?;
            v_was_104 = v_port_105.clone();
            let _ = put(&v_collectionBranch.clone(), &s("children"), v_was_104.clone()).map(|_| V::Null)?;
        }
        v_port_106 = adapters::port("immutable.get", &[v_schema.clone(), s("prefixItems")], "schema.get")?;
        v_port_107 = or_not_iterable(adapters::port("immutable.entries", &[v_port_106.clone()], ""))?;
        v_port_108 = adapters::port("js.iterator", &[v_port_107.clone()], "")?;
        while truthy(&V::Bool(true)) {
            v_port_109 = adapters::port("js.next", &[v_port_108.clone()], "")?;
            if truthy(&member(&v_port_109.clone(), &s("done"))?) {
            } else {
                v_item_110 = member(&v_port_109.clone(), &s("value"))?;
                v_port_111 = adapters::port("js.iterator", &[v_item_110.clone()], "")?;
                v_done_112 = V::Bool(false);
                v_part_113 = V::Undef;
                if truthy(&not(&v_done_112.clone())) {
                    v_port_114 = adapters::port("js.next", &[v_port_111.clone()], "")?;
                    if truthy(&member(&v_port_114.clone(), &s("done"))?) {
                        v_done_112 = V::Bool(true);
                    } else {
                        v_part_113 = member(&v_port_114.clone(), &s("value"))?;
                    }
                }
                v_nestedKey = v_part_113.clone();
                v_part_115 = V::Undef;
                if truthy(&not(&v_done_112.clone())) {
                    v_port_116 = adapters::port("js.next", &[v_port_111.clone()], "")?;
                    if truthy(&member(&v_port_116.clone(), &s("done"))?) {
                        v_done_112 = V::Bool(true);
                    } else {
                        v_part_115 = member(&v_port_116.clone(), &s("value"))?;
                    }
                }
                v_nestedSchema = v_part_115.clone();
                if truthy(&not(&v_done_112.clone())) {
                    v_port_117 = adapters::port("js.iteratorClose", &[v_port_111.clone()], "")?;
                }
                v_r_118 = p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member(&v_branch.clone(), &s("canonical"))?, v_nestedKey.clone(), arr(vec![obj(vec![("type", s("prefixItem")), ("key", v_nestedKey.clone())])]), v_nestedSchema.clone(), v_context.clone()])?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_118.clone()), &s("error")))) {
                } else {
                    v_childBranch = v_r_118.clone();
                    v_called_119 = call_text(&v_onSchema.clone(), &[v_childBranch.clone()], "onSchema")?;
                    continue;
                }
                return Ok(v_r_118.clone());
            }
            break;
        }
    }
    v_compositionKeywords = arr(vec![s("oneOf"), s("anyOf"), s("allOf")]);
    v_port_120 = adapters::port("immutable.forEach", &[v_compositionKeywords.clone(), proc_value(p_walkBranch_walkBranch_lambda_17, vec![v_schema.clone(), v_branch.clone(), v_context.clone(), v_onSchema.clone()], "")], "compositionKeywords.forEach")?;
    v_nestedSchemaKeyword = arr(vec![s("if"), s("then"), s("else"), s("not"), s("propertyNames"), s("additionalProperties"), s("additionalItems")]);
    v_port_121 = adapters::port("immutable.forEach", &[v_nestedSchemaKeyword.clone(), proc_value(p_walkBranch_walkBranch_lambda_18, vec![v_schema.clone(), v_branch.clone(), v_context.clone(), v_onSchema.clone()], "")], "nestedSchemaKeyword.forEach")?;
    return Ok(v_branch.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isEqualObjectContents (packages/ui-schema/src/Utils/isEqualObjectContents/isEqualObjectContents.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isEqualObjectContents/isEqualObjectContents.ts:4#isEqualObjectContents
pub fn p_isEqualObjectContents_isEqualObjectContents(bound: &[V], args: &[V]) -> R {
    let mut v_lastObject = arg(args, 0);
    let mut v_currentObject = arg(args, 1);
    let mut v_isEqual = arg(args, 2);
    let mut v_keys_1: V = V::Undef;
    let mut v_i_2: V = V::Undef;
    let mut v_key: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_keys_4: V = V::Undef;
    let mut v_i_5: V = V::Undef;
    if truthy(&is_undefined(&v_isEqual.clone())) {
        v_isEqual = proc_value(p_isEqualObjectContents_isEqualObjectContents_lambda_19, vec![], "");
    }
    v_keys_1 = keys_in(&v_currentObject.clone())?;
    v_i_2 = n(1.0_f64);
    while truthy(&compare("le", &v_i_2.clone(), &count(&v_keys_1.clone())?)?) {
        v_key = at(&v_keys_1.clone(), &v_i_2.clone())?;
        v_called_3 = call_text(&v_isEqual.clone(), &[member(&v_currentObject.clone(), &v_key.clone())?, member(&v_lastObject.clone(), &v_key.clone())?], "isEqual")?;
        if truthy(&not(&V::Bool(truthy(&v_called_3.clone())))) {
        } else {
            v_i_2 = add(&v_i_2.clone(), &n(1.0_f64))?;
            continue;
        }
        return Ok(V::Bool(false));
    }
    v_keys_4 = keys_in(&v_lastObject.clone())?;
    v_i_5 = n(1.0_f64);
    while truthy(&compare("le", &v_i_5.clone(), &count(&v_keys_4.clone())?)?) {
        v_key = at(&v_keys_4.clone(), &v_i_5.clone())?;
        if truthy(&not(&has_own(&v_currentObject.clone(), &v_key.clone())?)) {
        } else {
            v_i_5 = add(&v_i_5.clone(), &n(1.0_f64))?;
            continue;
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:9#getFields
pub fn p_getFields_getFields(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_options = arg(args, 1);
    let mut v_scope_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_itemsTmp: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_prefixItemsTmp: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_additionalItemsTmp: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_propertiesTmp: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_patternPropertiesTmp: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_additionalPropertiesTmp: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_propertyNamesTmp: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_field_17: V = V::Undef;
    v_scope_1 = obj(vec![]);
    v_port_2 = adapters::port("immutable.get", &[v_schema.clone(), s("items")], "schema.get")?;
    v_itemsTmp = v_port_2.clone();
    v_port_3 = adapters::port("immutable.get", &[v_schema.clone(), s("prefixItems")], "schema.get")?;
    v_prefixItemsTmp = v_port_3.clone();
    v_port_4 = adapters::port("immutable.get", &[v_schema.clone(), s("additionalItems")], "schema.get")?;
    v_additionalItemsTmp = v_port_4.clone();
    v_port_5 = adapters::port("immutable.get", &[v_schema.clone(), s("properties")], "schema.get")?;
    v_propertiesTmp = v_port_5.clone();
    v_port_6 = adapters::port("immutable.get", &[v_schema.clone(), s("patternProperties")], "schema.get")?;
    v_patternPropertiesTmp = v_port_6.clone();
    v_port_7 = adapters::port("immutable.get", &[v_schema.clone(), s("additionalProperties")], "schema.get")?;
    v_additionalPropertiesTmp = v_port_7.clone();
    v_port_8 = adapters::port("immutable.get", &[v_schema.clone(), s("propertyNames")], "schema.get")?;
    v_propertyNamesTmp = v_port_8.clone();
    let _ = put(&v_scope_1.clone(), &s("prefixItems"), V::Undef).map(|_| V::Null)?;
    let _ = put(&v_scope_1.clone(), &s("items"), V::Undef).map(|_| V::Null)?;
    let _ = put(&v_scope_1.clone(), &s("additionalItems"), V::Bool(true)).map(|_| V::Null)?;
    if truthy(&not(&is_undefined(&v_prefixItemsTmp.clone()))) {
        let _ = put(&v_scope_1.clone(), &s("prefixItems"), v_prefixItemsTmp.clone()).map(|_| V::Null)?;
        if truthy(&V::Bool(strict_eq(&v_itemsTmp.clone(), &V::Bool(false)))) {
            let _ = put(&v_scope_1.clone(), &s("additionalItems"), V::Bool(false)).map(|_| V::Null)?;
        } else {
            v_port_9 = adapters::port("immutable.Map.isMap", &[v_itemsTmp.clone()], "Map.isMap")?;
            if truthy(&V::Bool(truthy(&v_port_9.clone()))) {
                let _ = put(&v_scope_1.clone(), &s("items"), v_itemsTmp.clone()).map(|_| V::Null)?;
            }
        }
    } else {
        v_port_10 = adapters::port("immutable.List.isList", &[v_itemsTmp.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_10.clone()))) {
            let _ = put(&v_scope_1.clone(), &s("prefixItems"), v_itemsTmp.clone()).map(|_| V::Null)?;
            if truthy(&V::Bool(strict_eq(&v_additionalItemsTmp.clone(), &V::Bool(false)))) {
                let _ = put(&v_scope_1.clone(), &s("additionalItems"), V::Bool(false)).map(|_| V::Null)?;
            } else {
                v_port_11 = adapters::port("immutable.Map.isMap", &[v_additionalItemsTmp.clone()], "Map.isMap")?;
                if truthy(&V::Bool(truthy(&v_port_11.clone()))) {
                    let _ = put(&v_scope_1.clone(), &s("items"), v_additionalItemsTmp.clone()).map(|_| V::Null)?;
                }
            }
        } else if truthy(&V::Bool(strict_eq(&v_itemsTmp.clone(), &V::Bool(false)))) {
            let _ = put(&v_scope_1.clone(), &s("additionalItems"), V::Bool(false)).map(|_| V::Null)?;
        } else {
            v_port_12 = adapters::port("immutable.Map.isMap", &[v_itemsTmp.clone()], "Map.isMap")?;
            if truthy(&V::Bool(truthy(&v_port_12.clone()))) {
                let _ = put(&v_scope_1.clone(), &s("items"), v_itemsTmp.clone()).map(|_| V::Null)?;
            }
        }
    }
    let _ = put(&v_scope_1.clone(), &s("properties"), V::Undef).map(|_| V::Null)?;
    let _ = put(&v_scope_1.clone(), &s("patternProperties"), V::Undef).map(|_| V::Null)?;
    let _ = put(&v_scope_1.clone(), &s("propertyNames"), V::Undef).map(|_| V::Null)?;
    let _ = put(&v_scope_1.clone(), &s("additionalProperties"), V::Bool(true)).map(|_| V::Null)?;
    let _ = put(&v_scope_1.clone(), &s("additionalPropertiesSchema"), V::Undef).map(|_| V::Null)?;
    v_port_13 = adapters::port("immutable.Map.isMap", &[v_propertiesTmp.clone()], "Map.isMap")?;
    if truthy(&V::Bool(truthy(&v_port_13.clone()))) {
        let _ = put(&v_scope_1.clone(), &s("properties"), v_propertiesTmp.clone()).map(|_| V::Null)?;
    }
    if truthy(&V::Bool(strict_eq(&v_additionalPropertiesTmp.clone(), &V::Bool(false)))) {
        let _ = put(&v_scope_1.clone(), &s("additionalProperties"), V::Bool(false)).map(|_| V::Null)?;
    } else {
        v_port_14 = adapters::port("immutable.Map.isMap", &[v_additionalPropertiesTmp.clone()], "Map.isMap")?;
        if truthy(&V::Bool(truthy(&v_port_14.clone()))) {
            let _ = put(&v_scope_1.clone(), &s("additionalPropertiesSchema"), v_additionalPropertiesTmp.clone()).map(|_| V::Null)?;
        }
    }
    v_port_15 = adapters::port("immutable.Map.isMap", &[v_patternPropertiesTmp.clone()], "Map.isMap")?;
    if truthy(&V::Bool(truthy(&v_port_15.clone()))) {
        let _ = put(&v_scope_1.clone(), &s("patternProperties"), v_patternPropertiesTmp.clone()).map(|_| V::Null)?;
    }
    v_port_16 = adapters::port("immutable.Map.isMap", &[v_propertyNamesTmp.clone()], "Map.isMap")?;
    if truthy(&V::Bool(truthy(&v_port_16.clone()))) {
        let _ = put(&v_scope_1.clone(), &s("propertyNames"), v_propertyNamesTmp.clone()).map(|_| V::Null)?;
    }
    v_field_17 = proc_value(p_getFields_getFields_lambda_21, vec![v_options.clone(), v_schema.clone(), v_scope_1.clone()], "getStaticChildren");
    return Ok(obj(vec![("items", member(&v_scope_1.clone(), &s("items"))?), ("prefixItems", member(&v_scope_1.clone(), &s("prefixItems"))?), ("additionalItems", member(&v_scope_1.clone(), &s("additionalItems"))?), ("properties", member(&v_scope_1.clone(), &s("properties"))?), ("patternProperties", member(&v_scope_1.clone(), &s("patternProperties"))?), ("additionalProperties", member(&v_scope_1.clone(), &s("additionalProperties"))?), ("additionalPropertiesSchema", member(&v_scope_1.clone(), &s("additionalPropertiesSchema"))?), ("propertyNames", member(&v_scope_1.clone(), &s("propertyNames"))?), ("getStaticSchema", proc_value(p_getFields_getFields_lambda_20, vec![v_schema.clone(), v_options.clone(), v_scope_1.clone()], "getStaticSchema")), ("getStaticChildren", v_field_17.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// resolveSchema (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:252#resolveSchema
pub fn p_getFields_resolveSchema(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_options = arg(args, 1);
    let mut v_scope_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_allOfSchemas: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_opt_10: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_refSchema: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_called_12: V = V::Undef;
    let mut v_r_13: V = V::Undef;
    let mut v_resolvedRefSchema: V = V::Undef;
    let mut v_r_14: V = V::Undef;
    v_scope_1 = obj(vec![]);
    let _ = put(&v_scope_1.clone(), &s("schema"), v_schema.clone()).map(|_| V::Null)?;
    v_port_2 = adapters::port("immutable.has", &[member(&v_scope_1.clone(), &s("schema"))?, s("allOf")], "schema.has")?;
    if truthy(&V::Bool(truthy(&v_port_2.clone()))) {
        v_port_3 = adapters::port("immutable.get", &[member(&v_scope_1.clone(), &s("schema"))?, s("allOf")], "schema.get")?;
        v_allOfSchemas = v_port_3.clone();
        v_port_4 = adapters::port("immutable.delete", &[member(&v_scope_1.clone(), &s("schema"))?, s("allOf")], "schema.delete")?;
        let _ = put(&v_scope_1.clone(), &s("schema"), v_port_4.clone()).map(|_| V::Null)?;
        v_port_5 = adapters::port("immutable.List.isList", &[v_allOfSchemas.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_5.clone()))) {
            v_port_6 = adapters::port("immutable.forEach", &[v_allOfSchemas.clone(), proc_value(p_getFields_resolveSchema_lambda_22, vec![v_options.clone(), v_scope_1.clone()], "")], "allOfSchemas.forEach")?;
        }
    }
    v_port_7 = adapters::port("immutable.has", &[member(&v_scope_1.clone(), &s("schema"))?, s("$ref")], "schema.has")?;
    if truthy(&V::Bool(truthy(&v_port_7.clone()))) {
        if truthy(&{ let t = V::Bool(strict_eq(&v_options.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_options.clone()) } }) {
            v_opt_10 = V::Undef;
        } else if truthy(&{ let t = V::Bool(strict_eq(&member(&v_options.clone(), &s("resource"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_options.clone(), &s("resource"))?) } }) {
            v_opt_10 = V::Undef;
        } else {
            v_port_9 = adapters::port("immutable.get", &[member(&v_scope_1.clone(), &s("schema"))?, s("$ref")], "schema.get")?;
            v_called_8 = method_call(&member(&v_options.clone(), &s("resource"))?, &s("findRef"), &[v_port_9.clone()], true, false, "options?.resource?.findRef")?;
            v_opt_10 = v_called_8.clone();
        }
        v_refSchema = v_opt_10.clone();
        v_port_11 = adapters::port("immutable.delete", &[member(&v_scope_1.clone(), &s("schema"))?, s("$ref")], "schema.delete")?;
        let _ = put(&v_scope_1.clone(), &s("schema"), v_port_11.clone()).map(|_| V::Null)?;
        if truthy(&V::Bool(truthy(&v_refSchema.clone()))) {
            v_called_12 = method_call(&v_refSchema.clone(), &s("value"), &[], false, false, "refSchema.value")?;
            v_r_13 = traced("getFields_resolveSchema", &[v_called_12.clone(), v_options.clone()], p_getFields_resolveSchema)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_13.clone()), &s("error")))) {
                return Ok(v_r_13.clone());
            } else {
                v_resolvedRefSchema = v_r_13.clone();
                v_r_14 = traced("getFields_combineSchema", &[member(&v_scope_1.clone(), &s("schema"))?, v_resolvedRefSchema.clone(), V::Undef, V::Bool(true)], p_getFields_combineSchema)?;
                let _ = put(&v_scope_1.clone(), &s("schema"), v_r_14.clone()).map(|_| V::Null)?;
            }
        }
    }
    return Ok(member(&v_scope_1.clone(), &s("schema"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// combineSchema (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:308#combineSchema
pub fn p_getFields_combineSchema(bound: &[V], args: &[V]) -> R {
    let mut v_baseSchema = arg(args, 0);
    let mut v_subSchema = arg(args, 1);
    let mut v_hoistKeywords = arg(args, 2);
    let mut v_fallback = arg(args, 3);
    let mut v_value_1: V = V::Undef;
    let mut v_scope_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_allOfPart: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    if truthy(&is_undefined(&v_hoistKeywords.clone())) {
        v_value_1 = p_getFields_defaultHoistKeywords_value(&[], &[])?;
        v_hoistKeywords = v_value_1.clone();
    }
    if truthy(&is_undefined(&v_fallback.clone())) {
        v_fallback = V::Bool(false);
    }
    v_scope_2 = obj(vec![]);
    let _ = put(&v_scope_2.clone(), &s("mergedSchema"), v_baseSchema.clone()).map(|_| V::Null)?;
    v_port_3 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
    v_port_4 = adapters::port("immutable.asMutable", &[v_port_3.clone()], "")?;
    v_allOfPart = v_port_4.clone();
    v_port_5 = adapters::port("immutable.forEach", &[v_subSchema.clone(), proc_value(p_getFields_combineSchema_lambda_23, vec![v_allOfPart.clone(), v_hoistKeywords.clone(), v_fallback.clone(), v_scope_2.clone()], "")], "subSchema.forEach")?;
    v_port_6 = adapters::port("immutable.size", &[v_allOfPart.clone()], "")?;
    if truthy(&V::Bool(truthy(&v_port_6.clone()))) {
        v_port_7 = adapters::port("immutable.update", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, s("allOf"), proc_value(p_getFields_combineSchema_lambda_24, vec![v_allOfPart.clone()], "")], "mergedSchema.update")?;
        let _ = put(&v_scope_2.clone(), &s("mergedSchema"), v_port_7.clone()).map(|_| V::Null)?;
    }
    return Ok(member(&v_scope_2.clone(), &s("mergedSchema"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaRulesToNative (packages/ui-schema/src/schemaRulesToNative/schemaRulesToNative.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaRulesToNative/schemaRulesToNative.ts:20#schemaRulesToNative
pub fn p_schemaRulesToNative_schemaRulesToNative(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_inputProps: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_key_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_key_5: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_key_11: V = V::Undef;
    let mut v_called_12: V = V::Undef;
    let mut v_key_13: V = V::Undef;
    let mut v_called_14: V = V::Undef;
    let mut v_called_15: V = V::Undef;
    let mut v_key_16: V = V::Undef;
    let mut v_called_17: V = V::Undef;
    let mut v_called_18: V = V::Undef;
    let mut v_called_19: V = V::Undef;
    let mut v_t_21: V = V::Undef;
    let mut v_called_20: V = V::Undef;
    let mut v_key_22: V = V::Undef;
    let mut v_called_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_key_25: V = V::Undef;
    let mut v_called_26: V = V::Undef;
    let mut v_called_27: V = V::Undef;
    let mut v_key_28: V = V::Undef;
    let mut v_called_29: V = V::Undef;
    let mut v_called_30: V = V::Undef;
    let mut v_key_31: V = V::Undef;
    let mut v_called_32: V = V::Undef;
    let mut v_called_33: V = V::Undef;
    let mut v_key_34: V = V::Undef;
    let mut v_called_35: V = V::Undef;
    v_inputProps = obj(vec![]);
    v_called_1 = method_call(&v_schema.clone(), &s("get"), &[s("minLength")], false, false, "schema.get")?;
    if truthy(&V::Bool(strict_eq(&type_of(&v_called_1.clone()), &s("number")))) {
        v_key_2 = s("minLength");
        v_called_3 = method_call(&v_schema.clone(), &s("get"), &[s("minLength")], false, false, "schema.get")?;
        let _ = put(&v_inputProps.clone(), &v_key_2.clone(), v_called_3.clone()).map(|_| V::Null)?;
    }
    v_called_4 = method_call(&v_schema.clone(), &s("get"), &[s("maxLength")], false, false, "schema.get")?;
    if truthy(&V::Bool(strict_eq(&type_of(&v_called_4.clone()), &s("number")))) {
        v_key_5 = s("maxLength");
        v_called_6 = method_call(&v_schema.clone(), &s("get"), &[s("maxLength")], false, false, "schema.get")?;
        let _ = put(&v_inputProps.clone(), &v_key_5.clone(), v_called_6.clone()).map(|_| V::Null)?;
    }
    v_called_7 = method_call(&v_schema.clone(), &s("get"), &[s("minimum")], false, false, "schema.get")?;
    if truthy(&V::Bool(strict_eq(&type_of(&v_called_7.clone()), &s("number")))) {
        v_called_8 = method_call(&v_schema.clone(), &s("get"), &[s("exclusiveMinimum")], false, false, "schema.get")?;
        v_t_10 = V::Bool(strict_eq(&type_of(&v_called_8.clone()), &s("boolean")));
        if truthy(&v_t_10.clone()) {
            v_called_9 = method_call(&v_schema.clone(), &s("get"), &[s("exclusiveMinimum")], false, false, "schema.get")?;
            v_t_10 = v_called_9.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_10.clone()))) {
            v_key_11 = s("min");
            v_called_12 = method_call(&v_schema.clone(), &s("get"), &[s("minimum")], false, false, "schema.get")?;
            let _ = put(&v_inputProps.clone(), &v_key_11.clone(), add(&v_called_12.clone(), &n(1.0_f64))?).map(|_| V::Null)?;
        } else {
            v_key_13 = s("min");
            v_called_14 = method_call(&v_schema.clone(), &s("get"), &[s("minimum")], false, false, "schema.get")?;
            let _ = put(&v_inputProps.clone(), &v_key_13.clone(), v_called_14.clone()).map(|_| V::Null)?;
        }
    } else {
        v_called_15 = method_call(&v_schema.clone(), &s("get"), &[s("exclusiveMinimum")], false, false, "schema.get")?;
        if truthy(&V::Bool(strict_eq(&type_of(&v_called_15.clone()), &s("number")))) {
            v_key_16 = s("min");
            v_called_17 = method_call(&v_schema.clone(), &s("get"), &[s("exclusiveMinimum")], false, false, "schema.get")?;
            let _ = put(&v_inputProps.clone(), &v_key_16.clone(), add(&v_called_17.clone(), &n(1.0_f64))?).map(|_| V::Null)?;
        }
    }
    v_called_18 = method_call(&v_schema.clone(), &s("get"), &[s("maximum")], false, false, "schema.get")?;
    if truthy(&V::Bool(strict_eq(&type_of(&v_called_18.clone()), &s("number")))) {
        v_called_19 = method_call(&v_schema.clone(), &s("get"), &[s("exclusiveMaximum")], false, false, "schema.get")?;
        v_t_21 = V::Bool(strict_eq(&type_of(&v_called_19.clone()), &s("boolean")));
        if truthy(&v_t_21.clone()) {
            v_called_20 = method_call(&v_schema.clone(), &s("get"), &[s("exclusiveMaximum")], false, false, "schema.get")?;
            v_t_21 = v_called_20.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_21.clone()))) {
            v_key_22 = s("max");
            v_called_23 = method_call(&v_schema.clone(), &s("get"), &[s("maximum")], false, false, "schema.get")?;
            v_port_24 = adapters::port("js.String", &[arith("sub", &v_called_23.clone(), &n(1.0_f64))?], "String")?;
            let _ = put(&v_inputProps.clone(), &v_key_22.clone(), v_port_24.clone()).map(|_| V::Null)?;
        } else {
            v_key_25 = s("max");
            v_called_26 = method_call(&v_schema.clone(), &s("get"), &[s("maximum")], false, false, "schema.get")?;
            let _ = put(&v_inputProps.clone(), &v_key_25.clone(), v_called_26.clone()).map(|_| V::Null)?;
        }
    } else {
        v_called_27 = method_call(&v_schema.clone(), &s("get"), &[s("exclusiveMaximum")], false, false, "schema.get")?;
        if truthy(&V::Bool(strict_eq(&type_of(&v_called_27.clone()), &s("number")))) {
            v_key_28 = s("max");
            v_called_29 = method_call(&v_schema.clone(), &s("get"), &[s("exclusiveMaximum")], false, false, "schema.get")?;
            let _ = put(&v_inputProps.clone(), &v_key_28.clone(), arith("sub", &v_called_29.clone(), &n(1.0_f64))?).map(|_| V::Null)?;
        }
    }
    v_called_30 = method_call(&v_schema.clone(), &s("get"), &[s("multipleOf")], false, false, "schema.get")?;
    if truthy(&V::Bool(strict_eq(&type_of(&v_called_30.clone()), &s("number")))) {
        v_key_31 = s("step");
        v_called_32 = method_call(&v_schema.clone(), &s("get"), &[s("multipleOf")], false, false, "schema.get")?;
        let _ = put(&v_inputProps.clone(), &v_key_31.clone(), v_called_32.clone()).map(|_| V::Null)?;
    }
    v_called_33 = method_call(&v_schema.clone(), &s("get"), &[s("pattern")], false, false, "schema.get")?;
    if truthy(&V::Bool(truthy(&v_called_33.clone()))) {
        v_key_34 = s("pattern");
        v_called_35 = method_call(&v_schema.clone(), &s("get"), &[s("pattern")], false, false, "schema.get")?;
        let _ = put(&v_inputProps.clone(), &v_key_34.clone(), v_called_35.clone()).map(|_| V::Null)?;
    }
    return Ok(v_inputProps.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_findBranch_lambda_1 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:52#SchemaResource_findBranch_lambda_1
pub fn p_SchemaResource_findBranch_lambda_1(bound: &[V], args: &[V]) -> R {
    let mut v_branch = arg(args, 0);
    let mut v_key = arg(args, 1);
    let mut v_b: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_b = v_branch.clone();
    if truthy(&{ let t = not(&V::Bool(strict_eq(&type_of(&v_b.clone()), &s("object")))); if truthy(&t) { t } else { not(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_b.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_b.clone()) } }) { V::Undef } else { member(&v_b.clone(), &s("children"))? })))) } }) {
        return Ok(V::Undef);
    } else {
        v_called_1 = method_call(&member(&v_b.clone(), &s("children"))?, &s("get"), &[v_key.clone()], false, false, "b.children.get")?;
        return Ok(v_called_1.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_2 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:92#SchemaResource_resourceFromSchema_lambda_2
pub fn p_SchemaResource_resourceFromSchema_lambda_2(bound: &[V], args: &[V]) -> R {
    let mut v_rootSchema = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok(v_rootSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_3 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:97#SchemaResource_resourceFromSchema_lambda_3
pub fn p_SchemaResource_resourceFromSchema_lambda_3(bound: &[V], args: &[V]) -> R {
    let mut v_scope_1 = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok(member(&v_scope_1.clone(), &s("schemaBranch"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_4 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:107#SchemaResource_resourceFromSchema_lambda_4
pub fn p_SchemaResource_resourceFromSchema_lambda_4(bound: &[V], args: &[V]) -> R {
    let mut v_canonical = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_context = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_t_1: V = V::Undef;
    let mut v_opt_2: V = V::Undef;
    if truthy(&has_property(&member(&member(&v_scope_1.clone(), &s("resource"))?, &s("schemas"))?, &v_canonical.clone())?) {
        return Ok(member(&member(&member(&v_scope_1.clone(), &s("resource"))?, &s("schemas"))?, &v_canonical.clone())?);
    } else {
        v_t_1 = member(&v_context.clone(), &s("resources"))?;
        if truthy(&{ let t = V::Bool(truthy(&v_t_1.clone())); if truthy(&t) { has_property(&member(&v_context.clone(), &s("resources"))?, &v_canonical.clone())? } else { t } }) {
            v_opt_2 = member(&member(&v_context.clone(), &s("resources"))?, &v_canonical.clone())?;
            return Ok((if truthy(&{ let t = V::Bool(strict_eq(&v_opt_2.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_2.clone()) } }) { V::Undef } else { member(&v_opt_2.clone(), &s("branch"))? }));
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_5 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:121#SchemaResource_resourceFromSchema_lambda_5
pub fn p_SchemaResource_resourceFromSchema_lambda_5(bound: &[V], args: &[V]) -> R {
    let mut v_canonicalRef = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_getSchema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_called_2: V = V::Undef;
    let mut v_refBranch_1: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_baseUrl: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_baseBranch: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_refPointer: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    v_called_2 = call_text(&v_getSchema.clone(), &[v_canonicalRef.clone()], "getSchema")?;
    v_refBranch_1 = v_called_2.clone();
    if truthy(&not(&V::Bool(truthy(&v_refBranch_1.clone())))) {
        v_r_3 = traced("Canonical_getBaseUrl", &[v_canonicalRef.clone()], p_Canonical_getBaseUrl)?;
        v_baseUrl = (if truthy(&V::Bool(truthy(&v_r_3.clone()))) { v_r_3.clone() } else { s("#") });
        v_called_4 = call_text(&v_getSchema.clone(), &[v_baseUrl.clone()], "getSchema")?;
        v_baseBranch = v_called_4.clone();
        if truthy(&V::Bool(truthy(&v_baseBranch.clone()))) {
            v_t_5 = (if truthy(&{ let t = V::Bool(strict_eq(&split(&v_canonicalRef.clone(), &s("#"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&split(&v_canonicalRef.clone(), &s("#"))?) } }) { V::Undef } else { (if truthy(&{ let t = V::Bool(strict_eq(&member(&split(&v_canonicalRef.clone(), &s("#"))?, &n(1.0_f64))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&split(&v_canonicalRef.clone(), &s("#"))?, &n(1.0_f64))?) } }) { V::Undef } else { member(&split(&member(&split(&v_canonicalRef.clone(), &s("#"))?, &n(1.0_f64))?, &s("\\?"))?, &n(0.0_f64))? }) });
            v_refPointer = (if truthy(&V::Bool(truthy(&v_t_5.clone()))) { v_t_5.clone() } else { s("") });
            v_r_6 = traced("SchemaResource_findBranch", &[v_refPointer.clone(), v_baseBranch.clone()], p_SchemaResource_findBranch)?;
            v_refBranch_1 = v_r_6.clone();
        }
    }
    return Ok(v_refBranch_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_6 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:149#SchemaResource_resourceFromSchema_lambda_6
pub fn p_SchemaResource_resourceFromSchema_lambda_6(bound: &[V], args: &[V]) -> R {
    let mut v_locBranch = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_open = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_open.clone(), &s("push"), &[v_locBranch.clone()], false, false, "open.push")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_7 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:152#SchemaResource_resourceFromSchema_lambda_7
pub fn p_SchemaResource_resourceFromSchema_lambda_7(bound: &[V], args: &[V]) -> R {
    let mut v_canonicalRef = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_currentBranch = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_refs = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_called_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_reverseKeys: V = V::Undef;
    let mut v_keys: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_selfBranch: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_key: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_opt_12: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_ancestorSchema: V = V::Undef;
    let mut v_opt_14: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    let mut v_was_15: V = V::Undef;
    let mut v_called_16: V = V::Undef;
    v_called_1 = method_call(&member(&v_currentBranch.clone(), &s("location"))?, &s("slice"), &[], false, false, "currentBranch.location.slice")?;
    v_called_2 = method_call(&v_called_1.clone(), &s("reverse"), &[], false, false, "")?;
    v_reverseKeys = v_called_2.clone();
    v_keys = arr(vec![]);
    if truthy(&{ let t = V::Bool(strict_eq(&member(&v_currentBranch.clone(), &s("ancestor"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_currentBranch.clone(), &s("ancestor"))?) } }) {
        v_called_3 = V::Undef;
    } else {
        v_called_3 = method_call(&v_currentBranch.clone(), &s("ancestor"), &[], false, true, "currentBranch.ancestor")?;
    }
    v_selfBranch = v_called_3.clone();
    v_port_4 = adapters::port("js.iterator", &[v_reverseKeys.clone()], "reverseKeys")?;
    while truthy(&V::Bool(true)) {
        v_port_5 = adapters::port("js.next", &[v_port_4.clone()], "")?;
        if truthy(&member(&v_port_5.clone(), &s("done"))?) {
        } else {
            v_key = member(&v_port_5.clone(), &s("value"))?;
            v_called_6 = method_call(&v_keys.clone(), &s("push"), &[v_key.clone()], false, false, "keys.push")?;
            if truthy(&V::Bool(strict_eq(&(if truthy(&{ let t = V::Bool(strict_eq(&v_selfBranch.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_selfBranch.clone()) } }) { V::Undef } else { member(&v_selfBranch.clone(), &s("type"))? }), &s("schema")))) {
                if truthy(&{ let t = V::Bool(strict_eq(&member(&v_selfBranch.clone(), &s("value"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_selfBranch.clone(), &s("value"))?) } }) {
                    v_called_7 = V::Undef;
                } else {
                    v_called_7 = method_call(&v_selfBranch.clone(), &s("value"), &[], false, true, "selfBranch.value")?;
                }
                if truthy(&{ let t = V::Bool(strict_eq(&v_called_7.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_called_7.clone()) } }) {
                    v_opt_12 = V::Undef;
                } else {
                    v_called_9 = method_call(&v_keys.clone(), &s("slice"), &[], false, false, "keys.slice")?;
                    v_called_10 = or_not_iterable(method_call(&v_called_9.clone(), &s("reverse"), &[], false, false, ""))?;
                    v_port_11 = adapters::port("js.items", &[v_called_10.clone()], "")?;
                    v_called_8 = method_call(&v_called_7.clone(), &s("setIn"), &[concatenate(&[v_port_11.clone(), arr(vec![s("$ref")])]), v_canonicalRef.clone()], true, false, "")?;
                    v_opt_12 = v_called_8.clone();
                }
                v_ancestorSchema = v_opt_12.clone();
                if truthy(&V::Bool(truthy(&v_ancestorSchema.clone()))) {
                    let _ = put(&v_selfBranch.clone(), &s("value"), proc_value(p_SchemaResource_resourceFromSchema_lambda_7_lambda_25, vec![v_ancestorSchema.clone()], "")).map(|_| V::Null)?;
                }
            }
            if truthy(&{ let t = V::Bool(strict_eq(&v_selfBranch.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_selfBranch.clone()) } }) {
                v_opt_14 = V::Undef;
            } else {
                if truthy(&{ let t = V::Bool(strict_eq(&member(&v_selfBranch.clone(), &s("ancestor"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_selfBranch.clone(), &s("ancestor"))?) } }) {
                    v_called_13 = V::Undef;
                } else {
                    v_called_13 = method_call(&v_selfBranch.clone(), &s("ancestor"), &[], true, true, "selfBranch?.ancestor")?;
                }
                v_opt_14 = v_called_13.clone();
            }
            v_selfBranch = v_opt_14.clone();
            continue;
        }
        break;
    }
    v_was_15 = member(&v_refs.clone(), &v_canonicalRef.clone())?;
    if truthy(&not(&V::Bool(truthy(&v_was_15.clone())))) {
        v_was_15 = arr(vec![]);
        let _ = put(&v_refs.clone(), &v_canonicalRef.clone(), v_was_15.clone()).map(|_| V::Null)?;
    }
    v_called_16 = method_call(&member(&v_refs.clone(), &v_canonicalRef.clone())?, &s("push"), &[v_currentBranch.clone()], false, false, "")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_8 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:193#SchemaResource_resourceFromSchema_lambda_8
pub fn p_SchemaResource_resourceFromSchema_lambda_8(bound: &[V], args: &[V]) -> R {
    let mut v_dependentBranch = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_canonicalRef = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_called_1: V = V::Undef;
    let _ = put(&v_dependentBranch.clone(), &s("reference"), proc_value(p_SchemaResource_resourceFromSchema_lambda_8_lambda_26, vec![v_scope_1.clone()], "")).map(|_| V::Null)?;
    v_called_1 = method_call(&member(&member(&member(&v_scope_1.clone(), &s("resource"))?, &s("refs"))?, &v_canonicalRef.clone())?, &s("push"), &[v_dependentBranch.clone()], false, false, "")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// resolveUri (packages/ui-schema/src/SchemaResource/Canonical.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/Canonical.ts:8#resolveUri
pub fn p_Canonical_resolveUri(bound: &[V], args: &[V]) -> R {
    let mut v_base = arg(args, 0);
    let mut v_relative = arg(args, 1);
    let mut v_called_1: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_pathPos: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_hashPos: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_origin: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_path: V = V::Undef;
    let mut v_relativeParts: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_nextPath: V = V::Undef;
    if truthy(&V::Bool(truthy(&ends_with(&v_base.clone(), &s("/"))?))) {
        v_called_1 = method_call(&v_base.clone(), &s("slice"), &[n(0.0_f64), n(-1.0_f64)], false, false, "base.slice")?;
        v_base = v_called_1.clone();
    }
    if truthy(&matches_re(&v_relative.clone(), &s("^[a-zA-Z][a-zA-Z\\d+\\-.]*:"), &V::Undef)?) {
        return Ok(v_relative.clone());
    } else if truthy(&V::Bool(truthy(&starts_with(&v_base.clone(), &s("#"))?))) {
        return Ok(v_relative.clone());
    } else {
        v_called_3 = method_call(&v_base.clone(), &s("indexOf"), &[s("://")], false, false, "base.indexOf")?;
        v_called_2 = method_call(&v_base.clone(), &s("indexOf"), &[s("/"), add(&v_called_3.clone(), &n(3.0_f64))?], false, false, "base.indexOf")?;
        v_pathPos = v_called_2.clone();
        v_called_4 = method_call(&v_base.clone(), &s("indexOf"), &[s("#"), (if truthy(&V::Bool(strict_eq(&v_pathPos.clone(), &n(-1.0_f64)))) { V::Undef } else { v_pathPos.clone() })], false, false, "base.indexOf")?;
        v_hashPos = v_called_4.clone();
        v_called_5 = method_call(&v_base.clone(), &s("slice"), &[n(0.0_f64), (if truthy(&V::Bool(strict_eq(&v_pathPos.clone(), &n(-1.0_f64)))) { (if truthy(&V::Bool(strict_eq(&v_hashPos.clone(), &n(-1.0_f64)))) { V::Undef } else { v_hashPos.clone() }) } else { v_pathPos.clone() })], false, false, "base.slice")?;
        v_origin = v_called_5.clone();
        v_called_6 = method_call(&v_base.clone(), &s("slice"), &[(if truthy(&V::Bool(strict_eq(&v_pathPos.clone(), &n(-1.0_f64)))) { member(&v_origin.clone(), &s("length"))? } else { v_pathPos.clone() }), (if truthy(&V::Bool(strict_eq(&v_hashPos.clone(), &n(-1.0_f64)))) { V::Undef } else { v_hashPos.clone() })], false, false, "base.slice")?;
        v_path = v_called_6.clone();
        if truthy(&V::Bool(truthy(&starts_with(&v_relative.clone(), &s("#"))?))) {
            return Ok(add(&add(&string_of(&v_origin.clone())?, &string_of(&v_path.clone())?)?, &string_of(&(if truthy(&V::Bool(strict_eq(&v_relative.clone(), &s("#")))) { s("") } else { v_relative.clone() }))?)?);
        } else {
            v_relativeParts = split(&(if truthy(&V::Bool(truthy(&starts_with(&v_relative.clone(), &s("/"))?))) { substring(&v_relative.clone(), &n(2.0_f64), &V::Undef)? } else { v_relative.clone() }), &s("/"))?;
            while truthy(&V::Bool(true)) {
                if truthy(&not(&V::Bool(strict_eq(&member(&v_relativeParts.clone(), &n(0.0_f64))?, &s(".."))))) {
                } else {
                    v_called_7 = method_call(&v_relativeParts.clone(), &s("shift"), &[], false, false, "relativeParts.shift")?;
                    continue;
                }
                break;
            }
            while truthy(&V::Bool(true)) {
                if truthy(&not(&V::Bool(strict_eq(&member(&v_relativeParts.clone(), &n(0.0_f64))?, &s("."))))) {
                } else {
                    v_called_8 = method_call(&v_relativeParts.clone(), &s("shift"), &[], false, false, "relativeParts.shift")?;
                    continue;
                }
                break;
            }
            v_nextPath = string_join(&v_relativeParts.clone(), &s("/"))?;
            return Ok(add(&string_of(&v_origin.clone())?, &string_of(&(if truthy(&V::Bool(truthy(&starts_with(&v_nextPath.clone(), &s("/"))?))) { v_nextPath.clone() } else { add(&s("/"), &v_nextPath.clone())? }))?)?);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getHashPortion (packages/ui-schema/src/SchemaResource/Canonical.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/Canonical.ts:95#getHashPortion
pub fn p_Canonical_getHashPortion(bound: &[V], args: &[V]) -> R {
    let mut v_testUri = arg(args, 0);
    let mut v_called_1: V = V::Undef;
    let mut v_hashIndex: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_hashPart: V = V::Undef;
    v_called_1 = method_call(&v_testUri.clone(), &s("indexOf"), &[s("#")], false, false, "testUri.indexOf")?;
    v_hashIndex = v_called_1.clone();
    if truthy(&V::Bool(strict_eq(&v_hashIndex.clone(), &n(-1.0_f64)))) {
        return Ok(V::Null);
    } else {
        v_called_2 = method_call(&v_testUri.clone(), &s("substring"), &[add(&v_hashIndex.clone(), &n(1.0_f64))?], false, false, "testUri.substring")?;
        v_hashPart = v_called_2.clone();
        return Ok((if truthy(&V::Bool(truthy(&v_hashPart.clone()))) { v_hashPart.clone() } else { s("") }));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// resolveCanonicalLocation (packages/ui-schema/src/SchemaResource/Canonical.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/Canonical.ts:74#resolveCanonicalLocation
pub fn p_Canonical_resolveCanonicalLocation(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_parent: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_location: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_retrievalUri: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_r_9: V = V::Undef;
    v_check_1 = destructure(&v_arg_0.clone(), &s("parent"), &V::Null)?;
    v_part_2 = member(&v_arg_0.clone(), &s("parent"))?;
    v_parent = v_part_2.clone();
    v_part_3 = member(&v_arg_0.clone(), &s("location"))?;
    v_location = v_part_3.clone();
    v_part_4 = member(&v_arg_0.clone(), &s("retrievalUri"))?;
    v_retrievalUri = v_part_4.clone();
    if truthy(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_parent.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_parent.clone()) } }) { V::Undef } else { member(&v_parent.clone(), &s("canonical"))? })))) {
        v_r_5 = traced("toPointer_toPointer", &[v_location.clone()], p_toPointer_toPointer)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_5.clone()), &s("error")))) {
            return Ok(v_r_5.clone());
        } else {
            v_r_6 = p_Canonical_resolveUri(&[], &[member(&v_parent.clone(), &s("canonical"))?, add(&s("#"), &v_r_5.clone())?])?;
            v_t_11 = v_r_6.clone();
        }
    } else {
        if truthy(&V::Bool(truthy(&v_retrievalUri.clone()))) {
            v_r_7 = traced("toPointer_toPointer", &[v_location.clone()], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_7.clone()), &s("error")))) {
                return Ok(v_r_7.clone());
            } else {
                v_r_8 = p_Canonical_resolveUri(&[], &[v_retrievalUri.clone(), add(&s("#"), &v_r_7.clone())?])?;
                v_t_10 = v_r_8.clone();
            }
        } else {
            v_r_9 = traced("toPointer_toPointer", &[v_location.clone()], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_9.clone()), &s("error")))) {
                return Ok(v_r_9.clone());
            } else {
                v_t_10 = add(&s("#"), &v_r_9.clone())?;
            }
        }
        v_t_11 = v_t_10.clone();
    }
    return Ok(v_t_11.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// areSameBase (packages/ui-schema/src/SchemaResource/Canonical.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/Canonical.ts:68#areSameBase
pub fn p_Canonical_areSameBase(bound: &[V], args: &[V]) -> R {
    let mut v_branchUri = arg(args, 0);
    let mut v_testUri = arg(args, 1);
    let mut v_r_1: V = V::Undef;
    let mut v_currentRoot: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_nextRoot: V = V::Undef;
    v_r_1 = traced("Canonical_getBaseUrl", &[v_branchUri.clone()], p_Canonical_getBaseUrl)?;
    v_currentRoot = v_r_1.clone();
    v_r_2 = traced("Canonical_getBaseUrl", &[v_testUri.clone()], p_Canonical_getBaseUrl)?;
    v_nextRoot = v_r_2.clone();
    return Ok(V::Bool(strict_eq(&v_currentRoot.clone(), &v_nextRoot.clone())));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ignoreTypesDefault (made once)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaTypeIsDistinct/schemaTypeIsDistinct.ts:43#ignoreTypesDefault (made once)
pub fn p_schemaTypeIsDistinct_ignoreTypesDefault_value(bound: &[V], args: &[V]) -> R {
    let mut v_port_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("schemaTypeIsDistinct_ignoreTypesDefault_value"))?) {
        return Ok(property(&v_app.clone(), &s("schemaTypeIsDistinct_ignoreTypesDefault_value"))?);
    } else {
        v_port_1 = adapters::port("js.new.Set", &[arr(vec![s("null")])], "")?;
        let _ = put(&v_app.clone(), &s("schemaTypeIsDistinct_ignoreTypesDefault_value"), v_port_1.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("schemaTypeIsDistinct_ignoreTypesDefault_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// schemaTypeToDistinct_schemaTypeToDistinct_lambda_9 (packages/ui-schema/src/schemaTypeToDistinct/schemaTypeToDistinct.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/schemaTypeToDistinct/schemaTypeToDistinct.ts:62#schemaTypeToDistinct_schemaTypeToDistinct_lambda_9
pub fn p_schemaTypeToDistinct_schemaTypeToDistinct_lambda_9(bound: &[V], args: &[V]) -> R {
    let mut v_c = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_v = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_noInputTypes = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_called_1 = method_call(&v_noInputTypes.clone(), &s("includes"), &[v_v.clone()], false, false, "noInputTypes.includes")?;
    if truthy(&V::Bool(truthy(&v_called_1.clone()))) {
        return Ok(v_c.clone());
    } else {
        v_port_2 = adapters::port("immutable.push", &[v_c.clone(), v_v.clone()], "c.push")?;
        return Ok(v_c.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// makeTranslator_makeTranslator_lambda_10 (packages/ui-schema/src/Translator/makeTranslator.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Translator/makeTranslator.ts:22#makeTranslator_makeTranslator_lambda_10
pub fn p_makeTranslator_makeTranslator_lambda_10(bound: &[V], args: &[V]) -> R {
    let mut v_text = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_context = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { arg(args, 2) };
    let mut v_locale = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 0) };
    let mut v_dictionary = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_schemaT: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_translation: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if truthy(&is_undefined(&v_context.clone())) {
        v_port_1 = adapters::port("immutable.Map", &[], "Map")?;
        v_context = v_port_1.clone();
    }
    if truthy(&is_undefined(&v_schema.clone())) {
        v_schema = V::Undef;
    }
    v_r_2 = traced("TranslatorRelative_getSchemaTranslationRelative", &[v_schema.clone(), v_context.clone(), v_locale.clone()], p_TranslatorRelative_getSchemaTranslationRelative)?;
    v_schemaT = v_r_2.clone();
    if truthy(&{ let t = not(&is_undefined(&v_schemaT.clone())); if truthy(&t) { V::Bool(!strict_eq(&v_schemaT.clone(), &V::Null)) } else { t } }) {
        return Ok(v_schemaT.clone());
    } else if truthy(&not(&V::Bool(strict_eq(&type_of(&v_text.clone()), &s("string"))))) {
        return Ok(V::Undef);
    } else {
        v_port_3 = adapters::port("immutable.getIn", &[v_dictionary.clone(), split(&v_text.clone(), &s("\\."))?], "dictionary.getIn")?;
        v_translation = v_port_3.clone();
        if truthy(&V::Bool(strict_eq(&type_of(&v_translation.clone()), &s("function")))) {
            v_called_4 = call_text(&v_translation.clone(), &[v_context.clone(), v_locale.clone()], "translation")?;
            return Ok(v_called_4.clone());
        } else {
            return Ok(v_translation.clone());
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// textTransform (packages/ui-schema/src/Utils/beautify/beautify.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/beautify/beautify.ts:3#textTransform
pub fn p_beautify_textTransform(bound: &[V], args: &[V]) -> R {
    let mut v_name = arg(args, 0);
    let mut v_tt = arg(args, 1);
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_lastIndex: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_called_11: V = V::Undef;
    let mut v_r_12: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&v_tt.clone(), &s("ol")))) {
        if truthy(&V::Bool(strict_eq(&type_of(&v_name.clone()), &s("number")))) {
            return Ok(add(&add(&v_name.clone(), &n(1.0_f64))?, &s("."))?);
        }
    } else if truthy(&V::Bool(strict_eq(&v_tt.clone(), &s("upper")))) {
        if truthy(&V::Bool(strict_eq(&type_of(&v_name.clone()), &s("string")))) {
            return Ok(upper(&v_name.clone())?);
        }
    } else if truthy(&V::Bool(strict_eq(&v_tt.clone(), &s("lower")))) {
        if truthy(&V::Bool(strict_eq(&type_of(&v_name.clone()), &s("string")))) {
            return Ok(lower(&v_name.clone())?);
        }
    } else if truthy(&V::Bool(strict_eq(&v_tt.clone(), &s("upper-beauty")))) {
        if truthy(&V::Bool(strict_eq(&type_of(&v_name.clone()), &s("string")))) {
            v_r_1 = p_beautify_beauty(&[], &[v_name.clone(), V::Undef])?;
            return Ok(upper(&v_r_1.clone())?);
        }
    } else if truthy(&V::Bool(strict_eq(&v_tt.clone(), &s("lower-beauty")))) {
        if truthy(&V::Bool(strict_eq(&type_of(&v_name.clone()), &s("string")))) {
            v_r_2 = p_beautify_beauty(&[], &[v_name.clone(), V::Undef])?;
            return Ok(lower(&v_r_2.clone())?);
        }
    } else if truthy(&V::Bool(strict_eq(&v_tt.clone(), &s("beauty-text")))) {
        v_t_5 = V::Bool(strict_eq(&type_of(&v_name.clone()), &s("string")));
        if truthy(&v_t_5.clone()) {
            v_port_3 = adapters::port("js.Number", &[v_name.clone()], "Number")?;
            v_port_4 = adapters::port("js.isNaN", &[v_port_3.clone()], "isNaN")?;
            v_t_5 = v_port_4.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_5.clone()))) {
            v_r_6 = p_beautify_beauty(&[], &[v_name.clone(), V::Undef])?;
            return Ok(v_r_6.clone());
        }
    } else if truthy(&V::Bool(strict_eq(&v_tt.clone(), &s("beauty-igno-lead")))) {
        if truthy(&V::Bool(strict_eq(&type_of(&v_name.clone()), &s("string")))) {
            v_lastIndex = n(0.0_f64);
            while truthy(&V::Bool(true)) {
                v_port_7 = adapters::port("js.new.RegExp", &[s("[.\\-_]"), s("g")], "")?;
                v_port_8 = adapters::port("js.new.RegExp", &[v_port_7.clone()], "")?;
                v_port_9 = adapters::port("js.exec", &[v_port_8.clone(), member(&v_name.clone(), &v_lastIndex.clone())?], "")?;
                if truthy(&V::Bool(strict_eq(&v_port_9.clone(), &V::Null))) {
                } else {
                    v_lastIndex = increment(&to_numeric(&v_lastIndex.clone())?)?;
                    if truthy(&not(&compare("lt", &v_lastIndex.clone(), &member(&v_name.clone(), &s("length"))?)?)) {
                    } else {
                        continue;
                    }
                }
                break;
            }
            v_called_10 = method_call(&v_name.clone(), &s("slice"), &[n(0.0_f64), v_lastIndex.clone()], false, false, "name.slice")?;
            v_called_11 = method_call(&v_name.clone(), &s("slice"), &[v_lastIndex.clone()], false, false, "name.slice")?;
            v_r_12 = p_beautify_beauty(&[], &[v_called_11.clone(), V::Undef])?;
            return Ok(add(&v_called_10.clone(), &v_r_12.clone())?);
        }
    }
    return Ok(v_name.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// beauty (packages/ui-schema/src/Utils/beautify/beautify.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/beautify/beautify.ts:40#beauty
pub fn p_beautify_beauty(bound: &[V], args: &[V]) -> R {
    let mut v_name = arg(args, 0);
    let mut v_beautified = arg(args, 1);
    let mut v_opt_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_tmp: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_beauty: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if truthy(&not(&V::Bool(strict_eq(&type_of(&v_name.clone()), &s("string"))))) {
        return Ok(v_name.clone());
    } else {
        if truthy(&{ let t = V::Bool(strict_eq(&v_beautified.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_beautified.clone()) } }) {
            v_opt_2 = V::Undef;
        } else {
            v_called_1 = method_call(&v_beautified.clone(), &s("get"), &[v_name.clone()], true, false, "beautified?.get")?;
            v_opt_2 = v_called_1.clone();
        }
        v_tmp = v_opt_2.clone();
        if truthy(&not(&is_undefined(&v_tmp.clone()))) {
            return Ok(v_tmp.clone());
        } else {
            v_called_3 = method_call(&split(&regex_replace(&v_name.clone(), &s("[_.\\-\\s]+"), &s(" "))?, &s(" "))?, &s("map"), &[proc_value(p_beautify_beauty_lambda_27, vec![], "")], false, false, "")?;
            v_beauty = string_join(&v_called_3.clone(), &s(" "))?;
            if truthy(&V::Bool(truthy(&v_beautified.clone()))) {
                v_called_4 = method_call(&v_beautified.clone(), &s("set"), &[v_name.clone(), v_beauty.clone()], false, false, "beautified.set")?;
            }
            return Ok(v_beauty.clone());
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isImmutableDeep_isImmutableDeep_lambda_11 (packages/ui-schema/src/Utils/isImmutableDeep/isImmutableDeep.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isImmutableDeep/isImmutableDeep.ts:13#isImmutableDeep_isImmutableDeep_lambda_11
pub fn p_isImmutableDeep_isImmutableDeep_lambda_11(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = traced("isImmutableDeep_isImmutableDeep", &[v_e.clone(), member(&v_scope_1.clone(), &s("curr"))?], p_isImmutableDeep_isImmutableDeep)?;
    let _ = put(&v_scope_1.clone(), &s("curr"), v_r_1.clone()).map(|_| V::Null)?;
    return Ok(property(&v_scope_1.clone(), &s("curr"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isImmutableDeep_isImmutableDeep_lambda_12 (packages/ui-schema/src/Utils/isImmutableDeep/isImmutableDeep.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isImmutableDeep/isImmutableDeep.ts:15#isImmutableDeep_isImmutableDeep_lambda_12
pub fn p_isImmutableDeep_isImmutableDeep_lambda_12(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = traced("isImmutableDeep_isImmutableDeep", &[v_e.clone(), member(&v_scope_1.clone(), &s("curr"))?], p_isImmutableDeep_isImmutableDeep)?;
    let _ = put(&v_scope_1.clone(), &s("curr"), v_r_1.clone()).map(|_| V::Null)?;
    return Ok(property(&v_scope_1.clone(), &s("curr"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isImmutableDeep_isImmutableDeep_lambda_13 (packages/ui-schema/src/Utils/isImmutableDeep/isImmutableDeep.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isImmutableDeep/isImmutableDeep.ts:17#isImmutableDeep_isImmutableDeep_lambda_13
pub fn p_isImmutableDeep_isImmutableDeep_lambda_13(bound: &[V], args: &[V]) -> R {
    let mut v_e = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = traced("isImmutableDeep_isImmutableDeep", &[v_e.clone(), member(&v_scope_1.clone(), &s("curr"))?], p_isImmutableDeep_isImmutableDeep)?;
    let _ = put(&v_scope_1.clone(), &s("curr"), v_r_1.clone()).map(|_| V::Null)?;
    return Ok(property(&v_scope_1.clone(), &s("curr"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// mergeSchema_mergeSchema_lambda_14 (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/mergeSchema/mergeSchema.ts:13#mergeSchema_mergeSchema_lambda_14
pub fn p_mergeSchema_mergeSchema_lambda_14(bound: &[V], args: &[V]) -> R {
    let mut v_properties = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_bSchema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_bProperties: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_aProperties: V = V::Undef;
    let mut v_opt_6: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_bSchema.clone(), s("properties")], "bSchema.get")?;
    v_bProperties = v_port_1.clone();
    v_port_2 = adapters::port("immutable.Map.isMap", &[v_properties.clone()], "Map.isMap")?;
    v_t_4 = not(&V::Bool(truthy(&v_port_2.clone())));
    if truthy(&not(&v_t_4.clone())) {
        v_port_3 = adapters::port("immutable.Map.isMap", &[v_bProperties.clone()], "Map.isMap")?;
        v_t_4 = not(&V::Bool(truthy(&v_port_3.clone())));
    }
    if truthy(&V::Bool(truthy(&v_t_4.clone()))) {
        return Ok(v_properties.clone());
    } else {
        v_aProperties = v_properties.clone();
        if truthy(&{ let t = V::Bool(strict_eq(&v_bProperties.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_bProperties.clone()) } }) {
            v_opt_6 = V::Undef;
        } else {
            v_port_5 = adapters::port("immutable.map", &[v_bProperties.clone(), proc_value(p_mergeSchema_mergeSchema_lambda_14_lambda_28, vec![v_aProperties.clone()], "")], "bProperties?.map")?;
            v_opt_6 = v_port_5.clone();
        }
        v_port_7 = adapters::port("immutable.merge", &[v_aProperties.clone(), v_opt_6.clone()], "aProperties.merge")?;
        return Ok(v_port_7.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// mergeListUnique (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/mergeSchema/mergeSchema.ts:70#mergeListUnique
pub fn p_mergeSchema_mergeListUnique(bound: &[V], args: &[V]) -> R {
    let mut v_a = arg(args, 0);
    let mut v_b = arg(args, 1);
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    v_port_1 = adapters::port("immutable.List.isList", &[v_a.clone()], "List.isList")?;
    v_t_3 = not(&V::Bool(truthy(&v_port_1.clone())));
    if truthy(&not(&v_t_3.clone())) {
        v_port_2 = adapters::port("immutable.List.isList", &[v_b.clone()], "List.isList")?;
        v_t_3 = not(&V::Bool(truthy(&v_port_2.clone())));
    }
    if truthy(&V::Bool(truthy(&v_t_3.clone()))) {
        return Ok(v_b.clone());
    } else {
        v_port_4 = adapters::port("immutable.concat", &[v_a.clone(), v_b.clone()], "a.concat")?;
        v_port_5 = adapters::port("immutable.toSet", &[v_port_4.clone()], "")?;
        v_port_6 = adapters::port("immutable.toList", &[v_port_5.clone()], "")?;
        return Ok(v_port_6.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// sortScalarList_sortScalarList_lambda_15 (packages/ui-schema/src/Utils/sortScalarList/sortScalarList.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/sortScalarList/sortScalarList.ts:5#sortScalarList_sortScalarList_lambda_15
pub fn p_sortScalarList_sortScalarList_lambda_15(bound: &[V], args: &[V]) -> R {
    let mut v_a = arg(args, 0);
    let mut v_b = arg(args, 1);
    let mut v_called_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    if truthy(&is_undefined(&v_b.clone())) {
        v_b = s("");
    }
    if truthy(&V::Bool(strict_eq(&type_of(&v_a.clone()), &s("string")))) {
        v_called_1 = method_call(&v_a.clone(), &s("localeCompare"), &[v_b.clone()], false, false, "a.localeCompare")?;
        v_t_2 = v_called_1.clone();
    } else {
        v_t_2 = (if truthy(&V::Bool(strict_eq(&type_of(&v_a.clone()), &s("number")))) { (if truthy(&compare("gt", &v_a.clone(), &v_b.clone())?) { n(1.0_f64) } else { (if truthy(&compare("lt", &v_a.clone(), &v_b.clone())?) { n(-1.0_f64) } else { n(0.0_f64) }) }) } else { n(1.0_f64) });
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// addBranch (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:28#addBranch
pub fn p_walkBranch_addBranch(bound: &[V], args: &[V]) -> R {
    let mut v_ancestor = arg(args, 0);
    let mut v_nestedKey = arg(args, 1);
    let mut v_instanceLocation = arg(args, 2);
    let mut v_r_1: V = V::Undef;
    let mut v_childBranch: V = V::Undef;
    let mut v_was_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_r_1 = p_walkBranch_makeBranch(&[], &[v_ancestor.clone(), v_nestedKey.clone(), v_instanceLocation.clone()])?;
    v_childBranch = v_r_1.clone();
    v_was_2 = member(&v_ancestor.clone(), &s("children"))?;
    if truthy(&not(&V::Bool(truthy(&v_was_2.clone())))) {
        v_port_3 = adapters::port("js.new.Map", &[], "")?;
        v_was_2 = v_port_3.clone();
        let _ = put(&v_ancestor.clone(), &s("children"), v_was_2.clone()).map(|_| V::Null)?;
    }
    v_port_4 = adapters::port("immutable.set", &[member(&v_ancestor.clone(), &s("children"))?, v_nestedKey.clone(), v_childBranch.clone()], "ancestor.children.set")?;
    return Ok(v_childBranch.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// addSchemaBranch (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:39#addSchemaBranch
pub fn p_walkBranch_addSchemaBranch(bound: &[V], args: &[V]) -> R {
    let mut v_ancestor = arg(args, 0);
    let mut v_ancestorCanonical = arg(args, 1);
    let mut v_nestedKey = arg(args, 2);
    let mut v_instanceLocation = arg(args, 3);
    let mut v_schema = arg(args, 4);
    let mut v_context = arg(args, 5);
    let mut v_r_1: V = V::Undef;
    let mut v_childBranch: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_r_1 = p_walkBranch_makeBranch(&[], &[v_ancestor.clone(), v_nestedKey.clone(), v_instanceLocation.clone()])?;
    v_childBranch = v_r_1.clone();
    let _ = put(&v_childBranch.clone(), &s("type"), s("schema")).map(|_| V::Null)?;
    let _ = put(&v_childBranch.clone(), &s("value"), proc_value(p_walkBranch_addSchemaBranch_lambda_29, vec![v_schema.clone()], "")).map(|_| V::Null)?;
    v_r_2 = traced("Canonical_makeCanonical", &[obj(vec![("schema", v_schema.clone()), ("location", arr(vec![v_nestedKey.clone()])), ("ancestorLocation", member(&v_ancestor.clone(), &s("location"))?), ("ancestorCanonical", v_ancestorCanonical.clone()), ("retrievalUri", (if truthy(&{ let t = V::Bool(strict_eq(&v_context.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_context.clone()) } }) { V::Undef } else { member(&v_context.clone(), &s("retrievalUri"))? }))])], p_Canonical_makeCanonical)?;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_2.clone()), &s("error")))) {
        return Ok(v_r_2.clone());
    } else {
        let _ = put(&v_childBranch.clone(), &s("canonical"), v_r_2.clone()).map(|_| V::Null)?;
        v_port_3 = adapters::port("immutable.get", &[v_schema.clone(), s("$schema"), (if truthy(&{ let t = V::Bool(strict_eq(&v_context.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_context.clone()) } }) { V::Undef } else { member(&v_context.clone(), &s("dialect"))? })], "schema.get")?;
        let _ = put(&v_childBranch.clone(), &s("dialect"), v_port_3.clone()).map(|_| V::Null)?;
        if truthy(&V::Bool(truthy(&member(&member(&v_childBranch.clone(), &s("canonical"))?, &s("isRoot"))?))) {
            let _ = put(&v_childBranch.clone(), &s("location"), arr(vec![])).map(|_| V::Null)?;
        }
        v_port_4 = adapters::port("immutable.set", &[member(&v_ancestor.clone(), &s("children"))?, v_nestedKey.clone(), v_childBranch.clone()], "")?;
        return Ok(v_childBranch.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_walkBranch_lambda_16 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:140#walkBranch_walkBranch_lambda_16
pub fn p_walkBranch_walkBranch_lambda_16(bound: &[V], args: &[V]) -> R {
    let mut v_schema = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_canonicalRef = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.set", &[v_schema.clone(), s("$ref"), v_canonicalRef.clone()], "schema.set")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_walkBranch_lambda_17 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:222#walkBranch_walkBranch_lambda_17
pub fn p_walkBranch_walkBranch_lambda_17(bound: &[V], args: &[V]) -> R {
    let mut v_keyword = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_branch = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_context = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_onSchema = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_collectionBranch: V = V::Undef;
    let mut v_was_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_item_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_done_11: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_nestedKey: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_nestedSchema: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_r_17: V = V::Undef;
    let mut v_childBranch: V = V::Undef;
    let mut v_called_18: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), v_keyword.clone()], "schema.get")?;
    if truthy(&V::Bool(truthy(&v_port_1.clone()))) {
        v_r_2 = p_walkBranch_addBranch(&[], &[v_branch.clone(), v_keyword.clone(), arr(vec![])])?;
        v_collectionBranch = v_r_2.clone();
        v_was_3 = member(&v_collectionBranch.clone(), &s("children"))?;
        if truthy(&not(&V::Bool(truthy(&v_was_3.clone())))) {
            v_port_4 = adapters::port("js.new.Map", &[], "")?;
            v_was_3 = v_port_4.clone();
            let _ = put(&v_collectionBranch.clone(), &s("children"), v_was_3.clone()).map(|_| V::Null)?;
        }
        v_port_5 = adapters::port("immutable.get", &[v_schema.clone(), v_keyword.clone()], "schema.get")?;
        v_port_6 = or_not_iterable(adapters::port("immutable.entries", &[v_port_5.clone()], ""))?;
        v_port_7 = adapters::port("js.iterator", &[v_port_6.clone()], "")?;
        while truthy(&V::Bool(true)) {
            v_port_8 = adapters::port("js.next", &[v_port_7.clone()], "")?;
            if truthy(&member(&v_port_8.clone(), &s("done"))?) {
            } else {
                v_item_9 = member(&v_port_8.clone(), &s("value"))?;
                v_port_10 = adapters::port("js.iterator", &[v_item_9.clone()], "")?;
                v_done_11 = V::Bool(false);
                v_part_12 = V::Undef;
                if truthy(&not(&v_done_11.clone())) {
                    v_port_13 = adapters::port("js.next", &[v_port_10.clone()], "")?;
                    if truthy(&member(&v_port_13.clone(), &s("done"))?) {
                        v_done_11 = V::Bool(true);
                    } else {
                        v_part_12 = member(&v_port_13.clone(), &s("value"))?;
                    }
                }
                v_nestedKey = v_part_12.clone();
                v_part_14 = V::Undef;
                if truthy(&not(&v_done_11.clone())) {
                    v_port_15 = adapters::port("js.next", &[v_port_10.clone()], "")?;
                    if truthy(&member(&v_port_15.clone(), &s("done"))?) {
                        v_done_11 = V::Bool(true);
                    } else {
                        v_part_14 = member(&v_port_15.clone(), &s("value"))?;
                    }
                }
                v_nestedSchema = v_part_14.clone();
                if truthy(&not(&v_done_11.clone())) {
                    v_port_16 = adapters::port("js.iteratorClose", &[v_port_10.clone()], "")?;
                }
                v_r_17 = p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member(&v_branch.clone(), &s("canonical"))?, v_nestedKey.clone(), arr(vec![]), v_nestedSchema.clone(), v_context.clone()])?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_17.clone()), &s("error")))) {
                } else {
                    v_childBranch = v_r_17.clone();
                    v_called_18 = call_text(&v_onSchema.clone(), &[v_childBranch.clone()], "onSchema")?;
                    continue;
                }
                return Ok(v_r_17.clone());
            }
            break;
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_walkBranch_lambda_18 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:247#walkBranch_walkBranch_lambda_18
pub fn p_walkBranch_walkBranch_lambda_18(bound: &[V], args: &[V]) -> R {
    let mut v_keyword = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_branch = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_context = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_onSchema = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_port_1: V = V::Undef;
    let mut v_keywordSchema: V = V::Undef;
    let mut v_was_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_childBranch: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), v_keyword.clone()], "schema.get")?;
    v_keywordSchema = v_port_1.clone();
    if truthy(&{ let t = V::Bool(truthy(&v_keywordSchema.clone())); if truthy(&t) { V::Bool(strict_eq(&type_of(&v_keywordSchema.clone()), &s("object"))) } else { t } }) {
        v_was_2 = member(&v_branch.clone(), &s("children"))?;
        if truthy(&not(&V::Bool(truthy(&v_was_2.clone())))) {
            v_port_3 = adapters::port("js.new.Map", &[], "")?;
            v_was_2 = v_port_3.clone();
            let _ = put(&v_branch.clone(), &s("children"), v_was_2.clone()).map(|_| V::Null)?;
        }
        v_r_4 = p_walkBranch_addSchemaBranch(&[], &[v_branch.clone(), member(&v_branch.clone(), &s("canonical"))?, v_keyword.clone(), arr(vec![]), v_keywordSchema.clone(), v_context.clone()])?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_4.clone()), &s("error")))) {
            return Ok(v_r_4.clone());
        } else {
            v_childBranch = v_r_4.clone();
            v_called_5 = call_text(&v_onSchema.clone(), &[v_childBranch.clone()], "onSchema")?;
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isEqualObjectContents_isEqualObjectContents_lambda_19 (packages/ui-schema/src/Utils/isEqualObjectContents/isEqualObjectContents.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/isEqualObjectContents/isEqualObjectContents.ts:7#isEqualObjectContents_isEqualObjectContents_lambda_19
pub fn p_isEqualObjectContents_isEqualObjectContents_lambda_19(bound: &[V], args: &[V]) -> R {
    let mut v_a = arg(args, 0);
    let mut v_b = arg(args, 1);
    return Ok(V::Bool(strict_eq(&v_a.clone(), &v_b.clone())));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_getFields_lambda_20 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:101#getFields_getFields_lambda_20
pub fn p_getFields_getFields_lambda_20(bound: &[V], args: &[V]) -> R {
    let mut v_schema = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_options = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_newSchema: V = V::Undef;
    let mut v_opt_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_opt_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_r_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_opt_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_r_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    v_newSchema = v_schema.clone();
    v_opt_1 = member(&v_scope_1.clone(), &s("prefixItems"))?;
    if truthy(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_opt_1.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_1.clone()) } }) { V::Undef } else { member(&v_opt_1.clone(), &s("size"))? })))) {
        v_port_2 = adapters::port("immutable.List", &[], "List")?;
        v_port_3 = adapters::port("immutable.reduce", &[member(&v_scope_1.clone(), &s("prefixItems"))?, proc_value(p_getFields_getFields_lambda_20_lambda_30, vec![v_options.clone()], ""), v_port_2.clone()], "prefixItems.reduce")?;
        v_port_4 = adapters::port("immutable.set", &[v_newSchema.clone(), s("prefixItems"), v_port_3.clone()], "newSchema.set")?;
        v_newSchema = v_port_4.clone();
    } else {
        v_port_5 = adapters::port("immutable.delete", &[v_newSchema.clone(), s("prefixItems")], "newSchema.delete")?;
        v_newSchema = v_port_5.clone();
    }
    if truthy(&V::Bool(truthy(&member(&v_scope_1.clone(), &s("items"))?))) {
        v_r_6 = traced("getFields_resolveSchema", &[member(&v_scope_1.clone(), &s("items"))?, v_options.clone()], p_getFields_resolveSchema)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_6.clone()), &s("error")))) {
            return Ok(v_r_6.clone());
        } else {
            v_port_7 = adapters::port("immutable.set", &[v_newSchema.clone(), s("items"), v_r_6.clone()], "newSchema.set")?;
            v_newSchema = v_port_7.clone();
        }
    } else if truthy(&not(&V::Bool(truthy(&member(&v_scope_1.clone(), &s("additionalItems"))?)))) {
        v_port_8 = adapters::port("immutable.set", &[v_newSchema.clone(), s("items"), V::Bool(false)], "newSchema.set")?;
        v_newSchema = v_port_8.clone();
    } else {
        v_port_9 = adapters::port("immutable.delete", &[v_newSchema.clone(), s("items")], "newSchema.delete")?;
        v_newSchema = v_port_9.clone();
    }
    v_port_10 = adapters::port("immutable.has", &[v_newSchema.clone(), s("additionalItems")], "newSchema.has")?;
    if truthy(&V::Bool(truthy(&v_port_10.clone()))) {
        v_port_11 = adapters::port("immutable.delete", &[v_newSchema.clone(), s("additionalItems")], "newSchema.delete")?;
        v_newSchema = v_port_11.clone();
    }
    v_opt_12 = member(&v_scope_1.clone(), &s("properties"))?;
    if truthy(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_opt_12.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_12.clone()) } }) { V::Undef } else { member(&v_opt_12.clone(), &s("size"))? })))) {
        v_port_13 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
        v_port_14 = adapters::port("immutable.reduce", &[member(&v_scope_1.clone(), &s("properties"))?, proc_value(p_getFields_getFields_lambda_20_lambda_31, vec![v_options.clone()], ""), v_port_13.clone()], "properties.reduce")?;
        v_port_15 = adapters::port("immutable.set", &[v_newSchema.clone(), s("properties"), v_port_14.clone()], "newSchema.set")?;
        v_newSchema = v_port_15.clone();
    } else {
        v_port_16 = adapters::port("immutable.delete", &[v_newSchema.clone(), s("properties")], "newSchema.delete")?;
        v_newSchema = v_port_16.clone();
    }
    if truthy(&V::Bool(truthy(&member(&v_scope_1.clone(), &s("additionalPropertiesSchema"))?))) {
        v_r_17 = traced("getFields_resolveSchema", &[member(&v_scope_1.clone(), &s("additionalPropertiesSchema"))?, v_options.clone()], p_getFields_resolveSchema)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_17.clone()), &s("error")))) {
            return Ok(v_r_17.clone());
        } else {
            v_port_18 = adapters::port("immutable.set", &[v_newSchema.clone(), s("additionalProperties"), v_r_17.clone()], "newSchema.set")?;
            v_newSchema = v_port_18.clone();
        }
    } else if truthy(&not(&V::Bool(truthy(&member(&v_scope_1.clone(), &s("additionalProperties"))?)))) {
        v_port_19 = adapters::port("immutable.set", &[v_newSchema.clone(), s("additionalProperties"), V::Bool(false)], "newSchema.set")?;
        v_newSchema = v_port_19.clone();
    } else {
        v_port_20 = adapters::port("immutable.delete", &[v_newSchema.clone(), s("additionalProperties")], "newSchema.delete")?;
        v_newSchema = v_port_20.clone();
    }
    v_opt_21 = member(&v_scope_1.clone(), &s("patternProperties"))?;
    if truthy(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_opt_21.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_21.clone()) } }) { V::Undef } else { member(&v_opt_21.clone(), &s("size"))? })))) {
        v_port_22 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
        v_port_23 = adapters::port("immutable.reduce", &[member(&v_scope_1.clone(), &s("patternProperties"))?, proc_value(p_getFields_getFields_lambda_20_lambda_32, vec![v_options.clone()], ""), v_port_22.clone()], "patternProperties.reduce")?;
        v_port_24 = adapters::port("immutable.set", &[v_newSchema.clone(), s("patternProperties"), v_port_23.clone()], "newSchema.set")?;
        v_newSchema = v_port_24.clone();
    } else {
        v_port_25 = adapters::port("immutable.delete", &[v_newSchema.clone(), s("patternProperties")], "newSchema.delete")?;
        v_newSchema = v_port_25.clone();
    }
    if truthy(&V::Bool(truthy(&member(&v_scope_1.clone(), &s("propertyNames"))?))) {
        v_r_26 = traced("getFields_resolveSchema", &[member(&v_scope_1.clone(), &s("propertyNames"))?, v_options.clone()], p_getFields_resolveSchema)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_26.clone()), &s("error")))) {
            return Ok(v_r_26.clone());
        } else {
            v_port_27 = adapters::port("immutable.set", &[v_newSchema.clone(), s("propertyNames"), v_r_26.clone()], "newSchema.set")?;
            v_newSchema = v_port_27.clone();
        }
    } else {
        v_port_28 = adapters::port("immutable.delete", &[v_newSchema.clone(), s("propertyNames")], "newSchema.delete")?;
        v_newSchema = v_port_28.clone();
    }
    return Ok(v_newSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_getFields_lambda_21 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:187#getFields_getFields_lambda_21
pub fn p_getFields_getFields_lambda_21(bound: &[V], args: &[V]) -> R {
    let mut v_prefer = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_options = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_t_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_opt_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_t_8: V = V::Undef;
    let mut v_t_9: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_r_11: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_opt_13: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_t_16: V = V::Undef;
    if truthy(&is_undefined(&v_prefer.clone())) {
        v_prefer = s("properties");
    }
    v_t_1 = member(&v_scope_1.clone(), &s("items"))?;
    v_t_2 = (if truthy(&V::Bool(truthy(&v_t_1.clone()))) { v_t_1.clone() } else { member(&v_scope_1.clone(), &s("prefixItems"))? });
    if truthy(&{ let t = V::Bool(truthy(&v_t_2.clone())); if truthy(&t) { { let t = V::Bool(strict_eq(&v_prefer.clone(), &s("items"))); if truthy(&t) { t } else { not(&V::Bool(truthy(&member(&v_scope_1.clone(), &s("properties"))?))) } } } else { t } }) {
        if truthy(&V::Bool(truthy(&member(&v_scope_1.clone(), &s("items"))?))) {
            v_r_3 = traced("getFields_resolveSchema", &[member(&v_scope_1.clone(), &s("items"))?, v_options.clone()], p_getFields_resolveSchema)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_3.clone()), &s("error")))) {
                return Ok(v_r_3.clone());
            } else {
                v_t_4 = v_r_3.clone();
            }
        } else {
            v_t_4 = V::Null;
        }
        v_opt_5 = member(&v_scope_1.clone(), &s("prefixItems"))?;
        if truthy(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_opt_5.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_5.clone()) } }) { V::Undef } else { member(&v_opt_5.clone(), &s("size"))? })))) {
            v_port_6 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
            v_port_7 = adapters::port("immutable.reduce", &[member(&v_scope_1.clone(), &s("prefixItems"))?, proc_value(p_getFields_getFields_lambda_21_lambda_33, vec![v_options.clone()], ""), v_port_6.clone()], "prefixItems.reduce")?;
            v_t_8 = v_port_7.clone();
        } else {
            v_t_8 = V::Null;
        }
        return Ok(obj(vec![("kind", s("items")), ("additional", member(&v_scope_1.clone(), &s("additionalItems"))?), ("schema", v_t_4.clone()), ("children", v_t_8.clone())]));
    } else {
        v_t_9 = member(&v_scope_1.clone(), &s("properties"))?;
        v_t_10 = (if truthy(&V::Bool(truthy(&v_t_9.clone()))) { v_t_9.clone() } else { member(&v_scope_1.clone(), &s("additionalPropertiesSchema"))? });
        if truthy(&{ let t = V::Bool(truthy(&v_t_10.clone())); if truthy(&t) { { let t = V::Bool(strict_eq(&v_prefer.clone(), &s("properties"))); if truthy(&t) { t } else { not(&V::Bool(truthy(&member(&v_scope_1.clone(), &s("items"))?))) } } } else { t } }) {
            if truthy(&V::Bool(truthy(&member(&v_scope_1.clone(), &s("additionalPropertiesSchema"))?))) {
                v_r_11 = traced("getFields_resolveSchema", &[member(&v_scope_1.clone(), &s("additionalPropertiesSchema"))?, v_options.clone()], p_getFields_resolveSchema)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_11.clone()), &s("error")))) {
                    return Ok(v_r_11.clone());
                } else {
                    v_t_12 = v_r_11.clone();
                }
            } else {
                v_t_12 = V::Null;
            }
            v_opt_13 = member(&v_scope_1.clone(), &s("properties"))?;
            if truthy(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_opt_13.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_13.clone()) } }) { V::Undef } else { member(&v_opt_13.clone(), &s("size"))? })))) {
                v_port_14 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
                v_port_15 = adapters::port("immutable.reduce", &[member(&v_scope_1.clone(), &s("properties"))?, proc_value(p_getFields_getFields_lambda_21_lambda_34, vec![v_options.clone()], ""), v_port_14.clone()], "properties.reduce")?;
                v_t_16 = v_port_15.clone();
            } else {
                v_t_16 = V::Null;
            }
            return Ok(obj(vec![("kind", s("properties")), ("additional", member(&v_scope_1.clone(), &s("additionalProperties"))?), ("schema", v_t_12.clone()), ("children", v_t_16.clone())]));
        } else {
            return Ok(V::Null);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_resolveSchema_lambda_22 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:267#getFields_resolveSchema_lambda_22
pub fn p_getFields_resolveSchema_lambda_22(bound: &[V], args: &[V]) -> R {
    let mut v_subSchema = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_options = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_scope_1 = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_resolvedSubSchema: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    v_r_1 = traced("CommonTypings_isSomeSchema", &[v_subSchema.clone()], p_CommonTypings_isSomeSchema)?;
    if truthy(&not(&V::Bool(truthy(&v_r_1.clone())))) {
        return Ok(V::Undef);
    } else {
        v_r_2 = traced("getFields_resolveSchema", &[v_subSchema.clone(), v_options.clone()], p_getFields_resolveSchema)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_2.clone()), &s("error")))) {
            return Ok(v_r_2.clone());
        } else {
            v_resolvedSubSchema = v_r_2.clone();
            v_r_3 = traced("getFields_combineSchema", &[member(&v_scope_1.clone(), &s("schema"))?, v_resolvedSubSchema.clone(), V::Undef, V::Undef], p_getFields_combineSchema)?;
            let _ = put(&v_scope_1.clone(), &s("schema"), v_r_3.clone()).map(|_| V::Null)?;
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// defaultHoistKeywords (made once)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:291#defaultHoistKeywords (made once)
pub fn p_getFields_defaultHoistKeywords_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("getFields_defaultHoistKeywords_value"))?) {
        return Ok(property(&v_app.clone(), &s("getFields_defaultHoistKeywords_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("getFields_defaultHoistKeywords_value"), arr(vec![s("type"), s("title"), s("description"), s("view"), s("t")])).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("getFields_defaultHoistKeywords_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_combineSchema_lambda_23 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:318#getFields_combineSchema_lambda_23
pub fn p_getFields_combineSchema_lambda_23(bound: &[V], args: &[V]) -> R {
    let mut v_value = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_key = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_allOfPart = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_hoistKeywords = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_fallback = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_scope_2 = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_port_1: V = V::Undef;
    let mut v_baseProperties: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_mergedProperties: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_baseItems: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_allOfPartItems: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_port_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_baseType: V = V::Undef;
    let mut v_subType: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_t_29: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_t_28: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_baseTypes: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_t_35: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_t_34: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_subTypes: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_intersectedTypes: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_port_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_t_45: V = V::Undef;
    let mut v_port_44: V = V::Undef;
    let mut v_port_46: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    let mut v_t_49: V = V::Undef;
    let mut v_port_48: V = V::Undef;
    let mut v_port_50: V = V::Undef;
    let mut v_t_52: V = V::Undef;
    let mut v_port_51: V = V::Undef;
    let mut v_port_53: V = V::Undef;
    let mut v_port_54: V = V::Undef;
    let mut v_port_55: V = V::Undef;
    let mut v_existingValue: V = V::Undef;
    let mut v_port_56: V = V::Undef;
    let mut v_t_60: V = V::Undef;
    let mut v_port_57: V = V::Undef;
    let mut v_port_58: V = V::Undef;
    let mut v_t_59: V = V::Undef;
    let mut v_port_61: V = V::Undef;
    let mut v_port_62: V = V::Undef;
    let mut v_port_63: V = V::Undef;
    let mut v_port_64: V = V::Undef;
    let mut v_port_65: V = V::Undef;
    let mut v_port_66: V = V::Undef;
    let mut v_t_67: V = V::Undef;
    let mut v_port_68: V = V::Undef;
    let mut v_port_69: V = V::Undef;
    let mut v_t_71: V = V::Undef;
    let mut v_port_70: V = V::Undef;
    let mut v_port_72: V = V::Undef;
    let mut v_port_73: V = V::Undef;
    let mut v_port_74: V = V::Undef;
    let mut v_port_75: V = V::Undef;
    let mut v_port_76: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&v_key.clone(), &s("properties")))) {
        v_port_1 = adapters::port("immutable.get", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, s("properties")], "mergedSchema.get")?;
        v_baseProperties = v_port_1.clone();
        v_port_2 = adapters::port("immutable.Map.isMap", &[v_baseProperties.clone()], "Map.isMap")?;
        v_t_4 = v_port_2.clone();
        if truthy(&V::Bool(truthy(&v_t_4.clone()))) {
            v_port_3 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
            v_t_4 = v_port_3.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_4.clone()))) {
            v_port_5 = adapters::port("immutable.withMutations", &[v_baseProperties.clone(), proc_value(p_getFields_combineSchema_lambda_23_lambda_35, vec![v_value.clone(), v_key.clone(), v_allOfPart.clone()], "")], "baseProperties.withMutations")?;
            v_mergedProperties = v_port_5.clone();
            v_port_6 = adapters::port("immutable.set", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, s("properties"), v_mergedProperties.clone()], "mergedSchema.set")?;
            let _ = put(&v_scope_2.clone(), &s("mergedSchema"), v_port_6.clone()).map(|_| V::Null)?;
        } else {
            v_port_7 = adapters::port("immutable.has", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, v_key.clone()], "mergedSchema.has")?;
            if truthy(&not(&V::Bool(truthy(&v_port_7.clone())))) {
                v_port_8 = adapters::port("immutable.set", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, v_key.clone(), v_value.clone()], "mergedSchema.set")?;
                let _ = put(&v_scope_2.clone(), &s("mergedSchema"), v_port_8.clone()).map(|_| V::Null)?;
            } else {
                v_port_9 = adapters::port("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?;
            }
        }
    } else if truthy(&V::Bool(strict_eq(&v_key.clone(), &s("items")))) {
        v_port_10 = adapters::port("immutable.get", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, s("items")], "mergedSchema.get")?;
        v_baseItems = v_port_10.clone();
        v_port_11 = adapters::port("immutable.Map.isMap", &[v_baseItems.clone()], "Map.isMap")?;
        v_t_13 = v_port_11.clone();
        if truthy(&V::Bool(truthy(&v_t_13.clone()))) {
            v_port_12 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
            v_t_13 = v_port_12.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_13.clone()))) {
            v_port_14 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
            v_port_15 = adapters::port("immutable.asMutable", &[v_port_14.clone()], "")?;
            v_allOfPartItems = v_port_15.clone();
            v_port_16 = adapters::port("immutable.forEach", &[v_value.clone(), proc_value(p_getFields_combineSchema_lambda_23_lambda_36, vec![v_baseItems.clone(), v_allOfPartItems.clone(), v_scope_2.clone()], "")], "value.forEach")?;
            v_port_17 = adapters::port("immutable.size", &[v_allOfPartItems.clone()], "")?;
            if truthy(&V::Bool(truthy(&v_port_17.clone()))) {
                v_port_18 = adapters::port("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_allOfPartItems.clone()], "allOfPart.set")?;
            }
        } else {
            v_port_19 = adapters::port("immutable.has", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, v_key.clone()], "mergedSchema.has")?;
            if truthy(&not(&V::Bool(truthy(&v_port_19.clone())))) {
                v_port_20 = adapters::port("immutable.set", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, v_key.clone(), v_value.clone()], "mergedSchema.set")?;
                let _ = put(&v_scope_2.clone(), &s("mergedSchema"), v_port_20.clone()).map(|_| V::Null)?;
            } else {
                v_port_21 = adapters::port("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?;
            }
        }
    } else {
        v_port_22 = adapters::port("immutable.includes", &[v_hoistKeywords.clone(), v_key.clone()], "hoistKeywords.includes")?;
        if truthy(&V::Bool(truthy(&v_port_22.clone()))) {
            if truthy(&V::Bool(strict_eq(&v_key.clone(), &s("type")))) {
                v_port_23 = adapters::port("immutable.get", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, s("type")], "mergedSchema.get")?;
                v_baseType = v_port_23.clone();
                v_subType = v_value.clone();
                v_port_24 = adapters::port("immutable.List.isList", &[v_baseType.clone()], "List.isList")?;
                if truthy(&V::Bool(truthy(&v_port_24.clone()))) {
                    v_port_25 = adapters::port("immutable.toSet", &[v_baseType.clone()], "baseType.toSet")?;
                    v_t_29 = v_port_25.clone();
                } else {
                    if truthy(&V::Bool(truthy(&v_baseType.clone()))) {
                        v_port_26 = adapters::port("immutable.Set", &[arr(vec![v_baseType.clone()])], "Set")?;
                        v_t_28 = v_port_26.clone();
                    } else {
                        v_port_27 = adapters::port("immutable.Set", &[], "Set")?;
                        v_t_28 = v_port_27.clone();
                    }
                    v_t_29 = v_t_28.clone();
                }
                v_baseTypes = v_t_29.clone();
                v_port_30 = adapters::port("immutable.List.isList", &[v_subType.clone()], "List.isList")?;
                if truthy(&V::Bool(truthy(&v_port_30.clone()))) {
                    v_port_31 = adapters::port("immutable.toSet", &[v_subType.clone()], "subType.toSet")?;
                    v_t_35 = v_port_31.clone();
                } else {
                    if truthy(&V::Bool(truthy(&v_subType.clone()))) {
                        v_port_32 = adapters::port("immutable.Set", &[arr(vec![v_subType.clone()])], "Set")?;
                        v_t_34 = v_port_32.clone();
                    } else {
                        v_port_33 = adapters::port("immutable.Set", &[], "Set")?;
                        v_t_34 = v_port_33.clone();
                    }
                    v_t_35 = v_t_34.clone();
                }
                v_subTypes = v_t_35.clone();
                v_port_36 = adapters::port("immutable.intersect", &[v_baseTypes.clone(), v_subTypes.clone()], "baseTypes.intersect")?;
                v_intersectedTypes = v_port_36.clone();
                v_port_37 = adapters::port("immutable.size", &[v_intersectedTypes.clone()], "")?;
                if truthy(&V::Bool(strict_eq(&v_port_37.clone(), &n(1.0_f64)))) {
                    v_port_38 = adapters::port("immutable.first", &[v_intersectedTypes.clone()], "intersectedTypes.first")?;
                    v_port_39 = adapters::port("immutable.set", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, s("type"), v_port_38.clone()], "mergedSchema.set")?;
                    let _ = put(&v_scope_2.clone(), &s("mergedSchema"), v_port_39.clone()).map(|_| V::Null)?;
                } else {
                    v_port_40 = adapters::port("immutable.size", &[v_intersectedTypes.clone()], "")?;
                    if truthy(&compare("gt", &v_port_40.clone(), &n(1.0_f64))?) {
                        v_port_41 = adapters::port("immutable.toList", &[v_intersectedTypes.clone()], "intersectedTypes.toList")?;
                        v_port_42 = adapters::port("immutable.set", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, s("type"), v_port_41.clone()], "mergedSchema.set")?;
                        let _ = put(&v_scope_2.clone(), &s("mergedSchema"), v_port_42.clone()).map(|_| V::Null)?;
                    } else {
                        v_port_43 = adapters::port("immutable.isEmpty", &[v_baseTypes.clone()], "baseTypes.isEmpty")?;
                        v_t_45 = v_port_43.clone();
                        if truthy(&V::Bool(truthy(&v_t_45.clone()))) {
                            v_port_44 = adapters::port("immutable.isEmpty", &[v_subTypes.clone()], "subTypes.isEmpty")?;
                            v_t_45 = not(&V::Bool(truthy(&v_port_44.clone())));
                        }
                        if truthy(&V::Bool(truthy(&v_t_45.clone()))) {
                            v_port_46 = adapters::port("immutable.set", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, s("type"), v_subType.clone()], "mergedSchema.set")?;
                            let _ = put(&v_scope_2.clone(), &s("mergedSchema"), v_port_46.clone()).map(|_| V::Null)?;
                        } else {
                            v_port_47 = adapters::port("immutable.isEmpty", &[v_baseTypes.clone()], "baseTypes.isEmpty")?;
                            v_t_49 = not(&V::Bool(truthy(&v_port_47.clone())));
                            if truthy(&v_t_49.clone()) {
                                v_port_48 = adapters::port("immutable.isEmpty", &[v_subTypes.clone()], "subTypes.isEmpty")?;
                                v_t_49 = v_port_48.clone();
                            }
                            if truthy(&V::Bool(truthy(&v_t_49.clone()))) {
                            } else {
                                v_port_50 = adapters::port("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?;
                            }
                        }
                    }
                }
            } else if truthy(&{ let t = V::Bool(strict_eq(&v_key.clone(), &s("title"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key.clone(), &s("description"))) } }) {
                v_t_52 = not(&V::Bool(truthy(&v_fallback.clone())));
                if truthy(&not(&v_t_52.clone())) {
                    v_port_51 = adapters::port("immutable.has", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, v_key.clone()], "mergedSchema.has")?;
                    v_t_52 = not(&V::Bool(truthy(&v_port_51.clone())));
                }
                if truthy(&V::Bool(truthy(&v_t_52.clone()))) {
                    v_port_53 = adapters::port("immutable.set", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, v_key.clone(), v_value.clone()], "mergedSchema.set")?;
                    let _ = put(&v_scope_2.clone(), &s("mergedSchema"), v_port_53.clone()).map(|_| V::Null)?;
                } else {
                    v_port_54 = adapters::port("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?;
                }
            } else if truthy(&{ let t = V::Bool(strict_eq(&v_key.clone(), &s("t"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key.clone(), &s("view"))) } }) {
                v_port_55 = adapters::port("immutable.get", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, v_key.clone()], "mergedSchema.get")?;
                v_existingValue = v_port_55.clone();
                if truthy(&V::Bool(truthy(&v_fallback.clone()))) {
                    v_port_56 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
                    if truthy(&V::Bool(truthy(&v_port_56.clone()))) {
                        if truthy(&is_undefined(&v_existingValue.clone())) {
                            v_t_60 = v_value.clone();
                        } else {
                            v_port_57 = adapters::port("immutable.Map.isMap", &[v_existingValue.clone()], "Map.isMap")?;
                            if truthy(&V::Bool(truthy(&v_port_57.clone()))) {
                                v_port_58 = adapters::port("immutable.mergeDeep", &[v_value.clone(), v_existingValue.clone()], "value.mergeDeep")?;
                                v_t_59 = v_port_58.clone();
                            } else {
                                v_t_59 = v_existingValue.clone();
                            }
                            v_t_60 = v_t_59.clone();
                        }
                        v_port_61 = adapters::port("immutable.set", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, v_key.clone(), v_t_60.clone()], "mergedSchema.set")?;
                        let _ = put(&v_scope_2.clone(), &s("mergedSchema"), v_port_61.clone()).map(|_| V::Null)?;
                    } else {
                        v_port_62 = adapters::port("immutable.has", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, v_key.clone()], "mergedSchema.has")?;
                        if truthy(&not(&V::Bool(truthy(&v_port_62.clone())))) {
                            v_port_63 = adapters::port("immutable.set", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, v_key.clone(), v_value.clone()], "mergedSchema.set")?;
                            let _ = put(&v_scope_2.clone(), &s("mergedSchema"), v_port_63.clone()).map(|_| V::Null)?;
                        }
                    }
                } else {
                    v_port_64 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
                    if truthy(&V::Bool(truthy(&v_port_64.clone()))) {
                        v_port_65 = adapters::port("immutable.Map.isMap", &[v_existingValue.clone()], "Map.isMap")?;
                        if truthy(&V::Bool(truthy(&v_port_65.clone()))) {
                            v_port_66 = adapters::port("immutable.mergeDeep", &[v_existingValue.clone(), v_value.clone()], "existingValue.mergeDeep")?;
                            v_t_67 = v_port_66.clone();
                        } else {
                            v_t_67 = v_value.clone();
                        }
                        v_port_68 = adapters::port("immutable.set", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, v_key.clone(), v_t_67.clone()], "mergedSchema.set")?;
                        let _ = put(&v_scope_2.clone(), &s("mergedSchema"), v_port_68.clone()).map(|_| V::Null)?;
                    } else {
                        v_port_69 = adapters::port("immutable.set", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, v_key.clone(), v_value.clone()], "mergedSchema.set")?;
                        let _ = put(&v_scope_2.clone(), &s("mergedSchema"), v_port_69.clone()).map(|_| V::Null)?;
                    }
                }
            } else {
                v_t_71 = not(&V::Bool(truthy(&v_fallback.clone())));
                if truthy(&not(&v_t_71.clone())) {
                    v_port_70 = adapters::port("immutable.has", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, v_key.clone()], "mergedSchema.has")?;
                    v_t_71 = not(&V::Bool(truthy(&v_port_70.clone())));
                }
                if truthy(&V::Bool(truthy(&v_t_71.clone()))) {
                    v_port_72 = adapters::port("immutable.set", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, v_key.clone(), v_value.clone()], "mergedSchema.set")?;
                    let _ = put(&v_scope_2.clone(), &s("mergedSchema"), v_port_72.clone()).map(|_| V::Null)?;
                } else {
                    v_port_73 = adapters::port("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?;
                }
            }
        } else {
            v_port_74 = adapters::port("immutable.has", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, v_key.clone()], "mergedSchema.has")?;
            if truthy(&not(&V::Bool(truthy(&v_port_74.clone())))) {
                v_port_75 = adapters::port("immutable.set", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, v_key.clone(), v_value.clone()], "mergedSchema.set")?;
                let _ = put(&v_scope_2.clone(), &s("mergedSchema"), v_port_75.clone()).map(|_| V::Null)?;
            } else {
                v_port_76 = adapters::port("immutable.set", &[v_allOfPart.clone(), v_key.clone(), v_value.clone()], "allOfPart.set")?;
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_combineSchema_lambda_24 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:458#getFields_combineSchema_lambda_24
pub fn p_getFields_combineSchema_lambda_24(bound: &[V], args: &[V]) -> R {
    let mut v_allOf = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_allOfPart = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    if truthy(&is_undefined(&v_allOf.clone())) {
        v_port_1 = adapters::port("immutable.List", &[], "List")?;
        v_allOf = v_port_1.clone();
    }
    v_port_2 = adapters::port("immutable.asImmutable", &[v_allOfPart.clone()], "allOfPart.asImmutable")?;
    v_port_3 = adapters::port("immutable.push", &[v_allOf.clone(), v_port_2.clone()], "allOf.push")?;
    return Ok(v_port_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_7_lambda_25 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:165#SchemaResource_resourceFromSchema_lambda_7_lambda_25
pub fn p_SchemaResource_resourceFromSchema_lambda_7_lambda_25(bound: &[V], args: &[V]) -> R {
    let mut v_ancestorSchema = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok(v_ancestorSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_8_lambda_26 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:194#SchemaResource_resourceFromSchema_lambda_8_lambda_26
pub fn p_SchemaResource_resourceFromSchema_lambda_8_lambda_26(bound: &[V], args: &[V]) -> R {
    let mut v_scope_1 = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok(member(&v_scope_1.clone(), &s("refBranch"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// beautify_beauty_lambda_27 (packages/ui-schema/src/Utils/beautify/beautify.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/beautify/beautify.ts:52#beautify_beauty_lambda_27
pub fn p_beautify_beauty_lambda_27(bound: &[V], args: &[V]) -> R {
    let mut v_s = arg(args, 0);
    let mut v_left_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_left_2 = upper(&substring(&v_s.clone(), &add(&n(0.0_f64), &n(1.0_f64))?, &n(1.0_f64))?)?;
    v_called_1 = method_call(&v_s.clone(), &s("slice"), &[n(1.0_f64)], false, false, "s.slice")?;
    return Ok(add(&v_left_2.clone(), &v_called_1.clone())?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// mergeSchema_mergeSchema_lambda_14_lambda_28 (packages/ui-schema/src/Utils/mergeSchema/mergeSchema.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/Utils/mergeSchema/mergeSchema.ts:22#mergeSchema_mergeSchema_lambda_14_lambda_28
pub fn p_mergeSchema_mergeSchema_lambda_14_lambda_28(bound: &[V], args: &[V]) -> R {
    let mut v_prop = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_key = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_aProperties = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    let mut v_aProperty: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_aProperties.clone(), v_key.clone()], "aProperties.get")?;
    v_aProperty = v_port_1.clone();
    v_port_2 = adapters::port("immutable.Map.isMap", &[v_aProperty.clone()], "Map.isMap")?;
    v_t_4 = v_port_2.clone();
    if truthy(&V::Bool(truthy(&v_t_4.clone()))) {
        v_port_3 = adapters::port("immutable.Map.isMap", &[v_prop.clone()], "Map.isMap")?;
        v_t_4 = v_port_3.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_4.clone()))) {
        v_r_5 = traced("mergeSchema_mergeSchema", &[v_aProperty.clone(), v_prop.clone()], p_mergeSchema_mergeSchema)?;
        return Ok(v_r_5.clone());
    } else {
        return Ok(v_prop.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// makeBranch (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:14#makeBranch
pub fn p_walkBranch_makeBranch(bound: &[V], args: &[V]) -> R {
    let mut v_ancestor = arg(args, 0);
    let mut v_nestedLocKey = arg(args, 1);
    let mut v_nestedInstanceLocation = arg(args, 2);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_port_1 = adapters::port("js.items", &[member(&v_ancestor.clone(), &s("location"))?], "ancestor.location")?;
    v_port_2 = adapters::port("js.items", &[member(&v_ancestor.clone(), &s("instanceLocation"))?], "ancestor.instanceLocation")?;
    v_port_3 = adapters::port("js.items", &[v_nestedInstanceLocation.clone()], "nestedInstanceLocation")?;
    return Ok(obj(vec![("ancestor", proc_value(p_walkBranch_makeBranch_lambda_37, vec![v_ancestor.clone()], "ancestor")), ("dialect", member(&v_ancestor.clone(), &s("dialect"))?), ("location", concatenate(&[v_port_1.clone(), arr(vec![v_nestedLocKey.clone()])])), ("instanceLocation", concatenate(&[v_port_2.clone(), v_port_3.clone()])), ("root", member(&v_ancestor.clone(), &s("root"))?)]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_addSchemaBranch_lambda_29 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:49#walkBranch_addSchemaBranch_lambda_29
pub fn p_walkBranch_addSchemaBranch_lambda_29(bound: &[V], args: &[V]) -> R {
    let mut v_schema = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok(v_schema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_getFields_lambda_20_lambda_30 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:107#getFields_getFields_lambda_20_lambda_30
pub fn p_getFields_getFields_lambda_20_lambda_30(bound: &[V], args: &[V]) -> R {
    let mut v_acc = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_i = if bound.is_empty() { arg(args, 2) } else { arg(args, 2) };
    let mut v_options = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_r_1 = traced("getFields_resolveSchema", &[v_schema.clone(), v_options.clone()], p_getFields_resolveSchema)?;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_1.clone()), &s("error")))) {
        return Ok(v_r_1.clone());
    } else {
        v_port_2 = adapters::port("immutable.set", &[v_acc.clone(), v_i.clone(), v_r_1.clone()], "acc.set")?;
        return Ok(v_port_2.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_getFields_lambda_20_lambda_31 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:132#getFields_getFields_lambda_20_lambda_31
pub fn p_getFields_getFields_lambda_20_lambda_31(bound: &[V], args: &[V]) -> R {
    let mut v_acc = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_key = if bound.is_empty() { arg(args, 2) } else { arg(args, 2) };
    let mut v_options = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_r_1 = traced("getFields_resolveSchema", &[v_schema.clone(), v_options.clone()], p_getFields_resolveSchema)?;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_1.clone()), &s("error")))) {
        return Ok(v_r_1.clone());
    } else {
        v_port_2 = adapters::port("immutable.set", &[v_acc.clone(), v_key.clone(), v_r_1.clone()], "acc.set")?;
        return Ok(v_port_2.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_getFields_lambda_20_lambda_32 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:151#getFields_getFields_lambda_20_lambda_32
pub fn p_getFields_getFields_lambda_20_lambda_32(bound: &[V], args: &[V]) -> R {
    let mut v_acc = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_key = if bound.is_empty() { arg(args, 2) } else { arg(args, 2) };
    let mut v_options = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_r_1 = traced("getFields_resolveSchema", &[v_schema.clone(), v_options.clone()], p_getFields_resolveSchema)?;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_1.clone()), &s("error")))) {
        return Ok(v_r_1.clone());
    } else {
        v_port_2 = adapters::port("immutable.set", &[v_acc.clone(), v_key.clone(), v_r_1.clone()], "acc.set")?;
        return Ok(v_port_2.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_getFields_lambda_21_lambda_33 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:207#getFields_getFields_lambda_21_lambda_33
pub fn p_getFields_getFields_lambda_21_lambda_33(bound: &[V], args: &[V]) -> R {
    let mut v_acc = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_i = if bound.is_empty() { arg(args, 2) } else { arg(args, 2) };
    let mut v_options = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_r_1 = traced("getFields_resolveSchema", &[v_schema.clone(), v_options.clone()], p_getFields_resolveSchema)?;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_1.clone()), &s("error")))) {
        return Ok(v_r_1.clone());
    } else {
        v_port_2 = adapters::port("immutable.set", &[v_acc.clone(), v_i.clone(), v_r_1.clone()], "acc.set")?;
        return Ok(v_port_2.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_getFields_lambda_21_lambda_34 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:222#getFields_getFields_lambda_21_lambda_34
pub fn p_getFields_getFields_lambda_21_lambda_34(bound: &[V], args: &[V]) -> R {
    let mut v_acc = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_schema = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_key = if bound.is_empty() { arg(args, 2) } else { arg(args, 2) };
    let mut v_options = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_r_1 = traced("getFields_resolveSchema", &[v_schema.clone(), v_options.clone()], p_getFields_resolveSchema)?;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_1.clone()), &s("error")))) {
        return Ok(v_r_1.clone());
    } else {
        v_port_2 = adapters::port("immutable.set", &[v_acc.clone(), v_key.clone(), v_r_1.clone()], "acc.set")?;
        return Ok(v_port_2.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_combineSchema_lambda_23_lambda_35 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:327#getFields_combineSchema_lambda_23_lambda_35
pub fn p_getFields_combineSchema_lambda_23_lambda_35(bound: &[V], args: &[V]) -> R {
    let mut v_mutableProperties = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_value = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_key = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_allOfPart = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.forEach", &[v_value.clone(), proc_value(p_getFields_combineSchema_lambda_23_lambda_35_lambda_38, vec![v_mutableProperties.clone(), v_key.clone(), v_allOfPart.clone()], "")], "value.forEach")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_combineSchema_lambda_23_lambda_36 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:364#getFields_combineSchema_lambda_23_lambda_36
pub fn p_getFields_combineSchema_lambda_23_lambda_36(bound: &[V], args: &[V]) -> R {
    let mut v_subValue = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_subKeyword = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_baseItems = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_allOfPartItems = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_scope_2 = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[v_baseItems.clone(), v_subKeyword.clone()], "baseItems.has")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1.clone())))) {
        v_port_2 = adapters::port("immutable.setIn", &[member(&v_scope_2.clone(), &s("mergedSchema"))?, arr(vec![s("items"), v_subKeyword.clone()]), v_subValue.clone()], "mergedSchema.setIn")?;
        let _ = put(&v_scope_2.clone(), &s("mergedSchema"), v_port_2.clone()).map(|_| V::Null)?;
    } else {
        v_port_3 = adapters::port("immutable.set", &[v_allOfPartItems.clone(), v_subKeyword.clone(), v_subValue.clone()], "allOfPartItems.set")?;
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_makeBranch_lambda_37 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:20#walkBranch_makeBranch_lambda_37
pub fn p_walkBranch_makeBranch_lambda_37(bound: &[V], args: &[V]) -> R {
    let mut v_ancestor = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok(v_ancestor.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_combineSchema_lambda_23_lambda_35_lambda_38 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:328#getFields_combineSchema_lambda_23_lambda_35_lambda_38
pub fn p_getFields_combineSchema_lambda_23_lambda_35_lambda_38(bound: &[V], args: &[V]) -> R {
    let mut v_propValue = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_propKey = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_mutableProperties = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_key = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_allOfPart = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_existingProp: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    v_port_1 = adapters::port("immutable.Map.isMap", &[v_propValue.clone()], "Map.isMap")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1.clone())))) {
        return Ok(V::Undef);
    } else {
        v_port_2 = adapters::port("immutable.get", &[v_mutableProperties.clone(), v_propKey.clone()], "mutableProperties.get")?;
        v_existingProp = v_port_2.clone();
        v_t_4 = not(&V::Bool(truthy(&v_existingProp.clone())));
        if truthy(&not(&v_t_4.clone())) {
            v_port_3 = adapters::port("immutable.Map.isMap", &[v_existingProp.clone()], "Map.isMap")?;
            v_t_4 = not(&V::Bool(truthy(&v_port_3.clone())));
        }
        if truthy(&V::Bool(truthy(&v_t_4.clone()))) {
            v_port_5 = adapters::port("immutable.set", &[v_mutableProperties.clone(), v_propKey.clone(), v_propValue.clone()], "mutableProperties.set")?;
        } else {
            v_port_6 = adapters::port("immutable.keySeq", &[v_propValue.clone()], "propValue.keySeq")?;
            v_port_7 = adapters::port("immutable.some", &[v_port_6.clone(), proc_value(p_getFields_combineSchema_lambda_23_lambda_35_lambda_38_lambda_39, vec![v_existingProp.clone()], "")], "")?;
            if truthy(&not(&V::Bool(truthy(&v_port_7.clone())))) {
                v_port_8 = adapters::port("immutable.merge", &[v_existingProp.clone(), v_propValue.clone()], "existingProp.merge")?;
                v_port_9 = adapters::port("immutable.set", &[v_mutableProperties.clone(), v_propKey.clone(), v_port_8.clone()], "mutableProperties.set")?;
            } else {
                v_port_10 = adapters::port("immutable.update", &[v_allOfPart.clone(), s("properties"), proc_value(p_getFields_combineSchema_lambda_23_lambda_35_lambda_38_lambda_40, vec![v_propKey.clone(), v_propValue.clone()], "")], "allOfPart.update")?;
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_combineSchema_lambda_23_lambda_35_lambda_38_lambda_39 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:338#getFields_combineSchema_lambda_23_lambda_35_lambda_38_lambda_39
pub fn p_getFields_combineSchema_lambda_23_lambda_35_lambda_38_lambda_39(bound: &[V], args: &[V]) -> R {
    let mut v_key = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_existingProp = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[v_existingProp.clone(), v_key.clone()], "existingProp.has")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getFields_combineSchema_lambda_23_lambda_35_lambda_38_lambda_40 (packages/ui-schema/src/getFields/getFields.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/getFields/getFields.ts:345#getFields_combineSchema_lambda_23_lambda_35_lambda_38_lambda_40
pub fn p_getFields_combineSchema_lambda_23_lambda_35_lambda_38_lambda_40(bound: &[V], args: &[V]) -> R {
    let mut v_properties = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_propKey = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_propValue = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_port_1 = adapters::port("immutable.Map.isMap", &[v_properties.clone()], "Map.isMap")?;
    if truthy(&V::Bool(truthy(&v_port_1.clone()))) {
        v_t_3 = v_properties.clone();
    } else {
        v_port_2 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
        v_t_3 = v_port_2.clone();
    }
    v_port_4 = adapters::port("immutable.set", &[v_t_3.clone(), v_propKey.clone(), v_propValue.clone()], "")?;
    return Ok(v_port_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// InheritKeywords (packages/json-schema/src/InheritKeywords/InheritKeywords.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/InheritKeywords/InheritKeywords.ts:5#InheritKeywords
pub fn p_InheritKeywords_InheritKeywords(bound: &[V], args: &[V]) -> R {
    let mut v_keywords = arg(args, 0);
    let mut v_should = arg(args, 1);
    return Ok(obj(vec![("handle", proc_value(p_InheritKeywords_InheritKeywords_lambda_1, vec![v_should.clone(), v_keywords.clone()], "handle"))]));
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
    if truthy(&V::Bool(truthy(&v_t_3.clone()))) {
        v_called_2 = call_text(&v_should.clone(), &[v_props.clone()], "should")?;
        v_t_3 = not(&V::Bool(truthy(&v_called_2.clone())));
    }
    if truthy(&V::Bool(truthy(&v_t_3.clone()))) {
        return Ok(V::Null);
    } else {
        v_check_4 = destructure(&v_props.clone(), &s("parentSchema"), &s("props"))?;
        v_part_5 = member(&v_props.clone(), &s("parentSchema"))?;
        v_parentSchema = v_part_5.clone();
        v_part_6 = member(&v_props.clone(), &s("schema"))?;
        v_schema = v_part_6.clone();
        let _ = put(&v_scope_1.clone(), &s("newSchema"), v_schema.clone()).map(|_| V::Null)?;
        if truthy(&V::Bool(truthy(&v_parentSchema.clone()))) {
            if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_keywords.clone()), &s("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_keywords.clone(), &s("forEach"))?), &s("function")))) } else { t } }) {
                v_port_9 = adapters::port("js.new.TypeError", &[s("keywords.forEach is not a function")], "keywords.forEach")?;
                return Err(v_port_9.clone());
            } else {
                v_acc_8 = V::Null;
                v_i_7 = n(1.0_f64);
                while truthy(&compare("le", &v_i_7.clone(), &count(&coalesce(&v_keywords.clone(), &arr(vec![])))?)?) {
                    v_keyword = at(&v_keywords.clone(), &v_i_7.clone())?;
                    v_ret_10 = V::Null;
                    if truthy(&V::Bool(true)) {
                        if truthy(&V::Bool(strict_eq(&kind_of(&v_keyword.clone()), &s("list")))) {
                            v_port_11 = adapters::port("immutable.getIn", &[v_parentSchema.clone(), v_keyword.clone()], "parentSchema.getIn")?;
                            v_t_13 = v_port_11.clone();
                        } else {
                            v_port_12 = adapters::port("immutable.get", &[v_parentSchema.clone(), v_keyword.clone()], "parentSchema.get")?;
                            v_t_13 = v_port_12.clone();
                        }
                        v_foundKeyword = v_t_13.clone();
                        if truthy(&not(&is_undefined(&v_foundKeyword.clone()))) {
                            v_was_14 = member(&v_scope_1.clone(), &s("newSchema"))?;
                            if truthy(&not(&V::Bool(truthy(&v_was_14.clone())))) {
                                v_port_15 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
                                v_was_14 = v_port_15.clone();
                                let _ = put(&v_scope_1.clone(), &s("newSchema"), v_was_14.clone()).map(|_| V::Null)?;
                            }
                            if truthy(&V::Bool(strict_eq(&kind_of(&v_keyword.clone()), &s("list")))) {
                                v_port_16 = adapters::port("immutable.setIn", &[member(&v_scope_1.clone(), &s("newSchema"))?, v_keyword.clone(), v_foundKeyword.clone()], "newSchema.setIn")?;
                                v_t_18 = v_port_16.clone();
                            } else {
                                v_port_17 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("newSchema"))?, v_keyword.clone(), v_foundKeyword.clone()], "newSchema.set")?;
                                v_t_18 = v_port_17.clone();
                            }
                            let _ = put(&v_scope_1.clone(), &s("newSchema"), v_t_18.clone()).map(|_| V::Null)?;
                        }
                    }
                    v_i_7 = add(&v_i_7.clone(), &n(1.0_f64))?;
                }
            }
        }
        return Ok(obj(vec![("schema", member(&v_scope_1.clone(), &s("newSchema"))?)]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// requiredPlugin (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/RequiredPlugin/RequiredPlugin.ts:11#requiredPlugin (made once)
pub fn p_RequiredPlugin_requiredPlugin_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("RequiredPlugin_requiredPlugin_value"))?) {
        return Ok(property(&v_app.clone(), &s("RequiredPlugin_requiredPlugin_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("RequiredPlugin_requiredPlugin_value"), obj(vec![("handle", export_value(p_RequiredPlugin_requiredPlugin_value_lambda_2, "handle", "RequiredPlugin_requiredPlugin_value_lambda_2"))])).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("RequiredPlugin_requiredPlugin_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// RequiredPlugin_requiredPlugin_value_lambda_2 (packages/json-schema/src/RequiredPlugin/RequiredPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/RequiredPlugin/RequiredPlugin.ts:12#RequiredPlugin_requiredPlugin_value_lambda_2
pub fn p_RequiredPlugin_requiredPlugin_value_lambda_2(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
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
    v_check_1 = destructure(&v_arg_0.clone(), &s("parentSchema"), &V::Null)?;
    v_part_2 = member(&v_arg_0.clone(), &s("parentSchema"))?;
    v_parentSchema = v_part_2.clone();
    v_part_3 = member(&v_arg_0.clone(), &s("storeKeys"))?;
    v_storeKeys = v_part_3.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_parentSchema.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_parentSchema.clone()) } }) {
        v_opt_5 = V::Undef;
    } else {
        v_port_4 = adapters::port("immutable.get", &[v_parentSchema.clone(), s("required")], "parentSchema?.get")?;
        v_opt_5 = v_port_4.clone();
    }
    v_requiredList = v_opt_5.clone();
    v_t_7 = not(&V::Bool(truthy(&v_requiredList.clone())));
    if truthy(&not(&v_t_7.clone())) {
        v_port_6 = adapters::port("immutable.List.isList", &[v_requiredList.clone()], "List.isList")?;
        v_t_7 = not(&V::Bool(truthy(&v_port_6.clone())));
    }
    if truthy(&{ let t = V::Bool(truthy(&v_t_7.clone())); if truthy(&t) { t } else { not(&V::Bool(truthy(&v_storeKeys.clone()))) } }) {
        return Ok(obj(vec![("required", V::Bool(false))]));
    } else {
        v_port_8 = adapters::port("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?;
        v_ownKey = v_port_8.clone();
        v_t_10 = V::Bool(strict_eq(&type_of(&v_ownKey.clone()), &s("string")));
        if truthy(&v_t_10.clone()) {
            v_port_9 = adapters::port("immutable.contains", &[v_requiredList.clone(), v_ownKey.clone()], "requiredList.contains")?;
            v_t_10 = v_port_9.clone();
        }
        return Ok(obj(vec![("required", v_t_10.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortPlugin (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/SortPlugin/SortPlugin.ts:5#SortPlugin (made once)
pub fn p_SortPlugin_SortPlugin_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("SortPlugin_SortPlugin_value"))?) {
        return Ok(property(&v_app.clone(), &s("SortPlugin_SortPlugin_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("SortPlugin_SortPlugin_value"), obj(vec![("handle", export_value(p_SortPlugin_SortPlugin_value_lambda_3, "handle", "SortPlugin_SortPlugin_value_lambda_3"))])).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("SortPlugin_SortPlugin_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SortPlugin_SortPlugin_value_lambda_3 (packages/json-schema/src/SortPlugin/SortPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/SortPlugin/SortPlugin.ts:6#SortPlugin_SortPlugin_value_lambda_3
pub fn p_SortPlugin_SortPlugin_value_lambda_3(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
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
    v_check_1 = destructure(&v_arg_0.clone(), &s("schema"), &V::Null)?;
    v_part_2 = member(&v_arg_0.clone(), &s("schema"))?;
    v_schema = v_part_2.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema.clone()) } }) {
        v_opt_4 = V::Undef;
    } else {
        v_port_3 = adapters::port("immutable.get", &[v_schema.clone(), s("sortOrder")], "schema?.get")?;
        v_opt_4 = v_port_3.clone();
    }
    v_sortOrder = v_opt_4.clone();
    if truthy(&not(&V::Bool(truthy(&v_sortOrder.clone())))) {
        return Ok(obj(vec![]));
    } else {
        v_port_5 = adapters::port("immutable.get", &[v_schema.clone(), s("properties")], "schema.get")?;
        if truthy(&{ let t = V::Bool(strict_eq(&v_port_5.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_5.clone()) } }) {
            v_opt_7 = V::Undef;
        } else {
            v_port_6 = adapters::port("immutable.keySeq", &[v_port_5.clone()], "")?;
            v_opt_7 = v_port_6.clone();
        }
        v_keys = v_opt_7.clone();
        if truthy(&not(&V::Bool(truthy(&v_keys.clone())))) {
            return Ok(obj(vec![]));
        } else {
            v_port_8 = adapters::port("immutable.filter", &[v_keys.clone(), proc_value(p_SortPlugin_SortPlugin_value_lambda_3_lambda_51, vec![v_sortOrder.clone()], "")], "keys.filter")?;
            v_nonSortedProps = v_port_8.clone();
            v_port_9 = adapters::port("immutable.filter", &[v_sortOrder.clone(), proc_value(p_SortPlugin_SortPlugin_value_lambda_3_lambda_52, vec![v_keys.clone()], "")], "sortOrder.filter")?;
            v_port_10 = adapters::port("immutable.concat", &[v_port_9.clone(), v_nonSortedProps.clone()], "")?;
            v_port_11 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
            v_port_12 = adapters::port("immutable.reduce", &[v_port_10.clone(), proc_value(p_SortPlugin_SortPlugin_value_lambda_3_lambda_53, vec![v_schema.clone()], ""), v_port_11.clone()], "")?;
            v_port_13 = adapters::port("immutable.set", &[v_schema.clone(), s("properties"), v_port_12.clone()], "schema.set")?;
            return Ok(obj(vec![("schema", v_port_13.clone())]));
        }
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
    return Ok(not(&V::Bool(truthy(&v_port_1.clone()))));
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
    v_port_1 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![s("properties"), v_key.clone()])], "schema.getIn")?;
    v_port_2 = adapters::port("immutable.set", &[v_properties.clone(), v_key.clone(), v_port_1.clone()], "properties.set")?;
    return Ok(v_port_2.clone());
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
    if truthy(&has_own(&v_app.clone(), &s("StandardValidators_standardValidators_value"))?) {
        return Ok(property(&v_app.clone(), &s("StandardValidators_standardValidators_value"))?);
    } else {
        v_value_1 = p_ObjectValidator_objectValidator_value(&[], &[])?;
        v_value_2 = p_ArrayValidator_arrayItemsValidator_value(&[], &[])?;
        v_value_3 = p_ArrayValidator_arrayContainsValidator_value(&[], &[])?;
        v_value_4 = p_ArrayValidator_arrayUniqueValidator_value(&[], &[])?;
        v_value_5 = p_OneOfValidator_oneOfValidator_value(&[], &[])?;
        v_item_6 = obj(vec![("id", s("ref")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_4, "validate", "StandardValidators_standardValidators_value_lambda_4"))]);
        v_item_7 = obj(vec![("id", s("type")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_5, "validate", "StandardValidators_standardValidators_value_lambda_5"))]);
        v_item_8 = obj(vec![("validate", export_value(p_StandardValidators_standardValidators_value_lambda_6, "validate", "StandardValidators_standardValidators_value_lambda_6"))]);
        v_item_9 = obj(vec![("types", arr(vec![s("string")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_7, "validate", "StandardValidators_standardValidators_value_lambda_7"))]);
        v_item_10 = obj(vec![("validate", export_value(p_StandardValidators_standardValidators_value_lambda_8, "validate", "StandardValidators_standardValidators_value_lambda_8"))]);
        v_item_11 = obj(vec![("validate", export_value(p_StandardValidators_standardValidators_value_lambda_9, "validate", "StandardValidators_standardValidators_value_lambda_9"))]);
        v_item_12 = obj(vec![("types", arr(vec![s("number")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_10, "validate", "StandardValidators_standardValidators_value_lambda_10"))]);
        v_item_13 = obj(vec![("types", arr(vec![s("string")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_11, "validate", "StandardValidators_standardValidators_value_lambda_11"))]);
        v_item_14 = obj(vec![("types", arr(vec![s("number")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_12, "validate", "StandardValidators_standardValidators_value_lambda_12"))]);
        v_item_15 = obj(vec![("types", arr(vec![s("array")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_13, "validate", "StandardValidators_standardValidators_value_lambda_13"))]);
        v_item_16 = obj(vec![("types", arr(vec![s("object")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_14, "validate", "StandardValidators_standardValidators_value_lambda_14"))]);
        v_item_17 = obj(vec![("id", s("required")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_15, "validate", "StandardValidators_standardValidators_value_lambda_15"))]);
        v_item_18 = obj(vec![("id", s("unevaluatedProperties")), ("types", arr(vec![s("object")])), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_16, "validate", "StandardValidators_standardValidators_value_lambda_16"))]);
        v_item_19 = obj(vec![("id", s("if")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_17, "validate", "StandardValidators_standardValidators_value_lambda_17"))]);
        v_item_20 = obj(vec![("id", s("allOf")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_18, "validate", "StandardValidators_standardValidators_value_lambda_18"))]);
        v_item_21 = obj(vec![("id", s("anyOf")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_19, "validate", "StandardValidators_standardValidators_value_lambda_19"))]);
        v_item_22 = obj(vec![("id", s("dependent")), ("validate", export_value(p_StandardValidators_standardValidators_value_lambda_20, "validate", "StandardValidators_standardValidators_value_lambda_20"))]);
        let _ = put(&v_app.clone(), &s("StandardValidators_standardValidators_value"), arr(vec![v_item_6.clone(), v_item_7.clone(), v_item_8.clone(), v_item_9.clone(), v_item_10.clone(), v_item_11.clone(), v_item_12.clone(), v_item_13.clone(), v_item_14.clone(), v_item_15.clone(), v_item_16.clone(), v_item_17.clone(), v_value_1.clone(), v_item_18.clone(), v_value_2.clone(), v_value_3.clone(), v_value_4.clone(), v_item_19.clone(), v_value_5.clone(), v_item_20.clone(), v_item_21.clone(), v_item_22.clone()])).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("StandardValidators_standardValidators_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_4 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:26#StandardValidators_standardValidators_value_lambda_4
pub fn p_StandardValidators_standardValidators_value_lambda_4(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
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
    v_port_1 = adapters::port("immutable.has", &[v_schema.clone(), s("$ref")], "schema.has")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1.clone())))) {
        return Ok(V::Undef);
    } else {
        if truthy(&{ let t = V::Bool(strict_eq(&member(&v_params.clone(), &s("resource"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_params.clone(), &s("resource"))?) } }) {
            v_opt_4 = V::Undef;
        } else {
            v_port_3 = adapters::port("immutable.get", &[v_schema.clone(), s("$ref")], "schema.get")?;
            v_called_2 = method_call(&member(&v_params.clone(), &s("resource"))?, &s("findRef"), &[v_port_3.clone()], true, false, "params.resource?.findRef")?;
            v_opt_4 = v_called_2.clone();
        }
        v_refSchema = v_opt_4.clone();
        v_applied = arr(vec![]);
        if truthy(&V::Bool(truthy(&v_refSchema.clone()))) {
            v_called_6 = method_call(&v_refSchema.clone(), &s("value"), &[], false, false, "refSchema.value")?;
            v_port_7 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
            v_called_5 = method_call(&v_params.clone(), &s("validate"), &[v_called_6.clone(), v_value.clone(), merge_maps(&arr(vec![v_params.clone(), obj(vec![("keywordLocation", concatenate(&[v_port_7.clone(), arr(vec![s("$ref")])])), ("parentSchema", V::Undef)])]))?], false, false, "params.validate")?;
            v_result = v_called_5.clone();
            v_called_9 = method_call(&v_refSchema.clone(), &s("value"), &[], false, false, "refSchema.value")?;
            v_called_8 = method_call(&v_applied.clone(), &s("push"), &[v_called_9.clone()], false, false, "applied.push")?;
            v_t_11 = member(&v_result.clone(), &s("applied"))?;
            v_port_12 = adapters::port("js.items", &[(if truthy(&V::Bool(truthy(&v_t_11.clone()))) { v_t_11.clone() } else { arr(vec![]) })], "")?;
            v_called_10 = method_call(&v_applied.clone(), &s("push"), &spread(&v_port_12.clone()), false, false, "applied.push")?;
        }
        return Ok(obj(vec![("applied", v_applied.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_5 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:51#StandardValidators_standardValidators_value_lambda_5
pub fn p_StandardValidators_standardValidators_value_lambda_5(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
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
    v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), s("type")], "schema.get")?;
    v_type = v_port_1.clone();
    if truthy(&not(&V::Bool(truthy(&v_type.clone())))) {
        return Ok(V::Undef);
    } else {
        v_t_2 = is_undefined(&v_value.clone());
        v_t_3 = (if truthy(&v_t_2.clone()) { v_type.clone() } else { v_t_2.clone() });
        if truthy(&{ let t = V::Bool(truthy(&v_t_3.clone())); if truthy(&t) { V::Bool(strict_eq(&member(&member(&v_params.clone(), &s("instanceLocation"))?, &s("length"))?, &n(0.0_f64))) } else { t } }) {
            v_port_5 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
            v_r_6 = traced("toPointer_toPointer", &[concatenate(&[v_port_5.clone(), arr(vec![s("type")])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_6.clone()), &s("error")))) {
                return Ok(v_r_6.clone());
            } else {
                v_r_7 = traced("toPointer_toPointer", &[member(&v_params.clone(), &s("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_7.clone()), &s("error")))) {
                    return Ok(v_r_7.clone());
                } else {
                    v_called_4 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[obj(vec![("error", s("wrong-type")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj(vec![("actual", s("undefined"))]))])], false, false, "params.output.addError")?;
                    return Ok(V::Undef);
                }
            }
        } else {
            v_t_9 = not(&is_undefined(&v_type.clone()));
            if truthy(&v_t_9.clone()) {
                v_r_8 = traced("TypeValidator_validateTypes", &[v_value.clone(), v_type.clone()], p_TypeValidator_validateTypes)?;
                v_t_9 = not(&V::Bool(truthy(&v_r_8.clone())));
            }
            if truthy(&V::Bool(truthy(&v_t_9.clone()))) {
                v_port_11 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
                v_r_12 = traced("toPointer_toPointer", &[concatenate(&[v_port_11.clone(), arr(vec![s("type")])])], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_12.clone()), &s("error")))) {
                    return Ok(v_r_12.clone());
                } else {
                    v_r_13 = traced("toPointer_toPointer", &[member(&v_params.clone(), &s("instanceLocation"))?], p_toPointer_toPointer)?;
                    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_13.clone()), &s("error")))) {
                        return Ok(v_r_13.clone());
                    } else {
                        v_r_14 = traced("getValueType_getValueType", &[v_value.clone()], p_getValueType_getValueType)?;
                        v_called_10 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[obj(vec![("error", s("wrong-type")), ("keywordLocation", v_r_12.clone()), ("instanceLocation", v_r_13.clone()), ("context", obj(vec![("actual", v_r_14.clone())]))])], false, false, "params.output.addError")?;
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
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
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
    v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), s("not")], "schema.get")?;
    v_not_ = v_port_1.clone();
    if truthy(&{ let t = not(&V::Bool(truthy(&v_not_.clone()))); if truthy(&t) { t } else { is_undefined(&v_value.clone()) } }) {
        return Ok(V::Undef);
    } else {
        v_port_3 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
        v_made_4 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
        v_called_2 = method_call(&v_params.clone(), &s("validate"), &[v_not_.clone(), v_value.clone(), merge_maps(&arr(vec![v_params.clone(), obj(vec![("keywordLocation", concatenate(&[v_port_3.clone(), arr(vec![s("not")])])), ("parentSchema", V::Undef), ("output", v_made_4.clone()), ("context", obj(vec![]))])]))?], false, false, "params.validate")?;
        v_tmpNot = v_called_2.clone();
        if truthy(&V::Bool(truthy(&member(&v_tmpNot.clone(), &s("valid"))?))) {
            v_port_6 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
            v_r_7 = traced("toPointer_toPointer", &[concatenate(&[v_port_6.clone(), arr(vec![s("not")])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_7.clone()), &s("error")))) {
                return Ok(v_r_7.clone());
            } else {
                v_r_8 = traced("toPointer_toPointer", &[member(&v_params.clone(), &s("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_8.clone()), &s("error")))) {
                    return Ok(v_r_8.clone());
                } else {
                    v_called_5 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[obj(vec![("error", s("not-is-valid")), ("keywordLocation", v_r_7.clone()), ("instanceLocation", v_r_8.clone())])], false, false, "params.output.addError")?;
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
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[v_schema.clone(), s("pattern")], "schema.has")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1.clone())))) {
        return Ok(V::Undef);
    } else {
        v_port_2 = adapters::port("immutable.get", &[v_schema.clone(), s("pattern")], "schema.get")?;
        v_r_3 = traced("PatternValidator_validatePattern", &[v_value.clone(), v_port_2.clone()], p_PatternValidator_validatePattern)?;
        if truthy(&not(&V::Bool(truthy(&v_r_3.clone())))) {
            v_port_5 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
            v_r_6 = traced("toPointer_toPointer", &[concatenate(&[v_port_5.clone(), arr(vec![s("pattern")])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_6.clone()), &s("error")))) {
                return Ok(v_r_6.clone());
            } else {
                v_r_7 = traced("toPointer_toPointer", &[member(&v_params.clone(), &s("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_7.clone()), &s("error")))) {
                    return Ok(v_r_7.clone());
                } else {
                    v_port_8 = adapters::port("immutable.get", &[v_schema.clone(), s("pattern")], "schema.get")?;
                    v_port_9 = adapters::port("immutable.get", &[v_schema.clone(), s("patternError")], "schema.get")?;
                    v_called_4 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[obj(vec![("error", s("pattern-not-matching")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj(vec![("pattern", v_port_8.clone()), ("patternError", v_port_9.clone())]))])], false, false, "params.output.addError")?;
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
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[v_schema.clone(), s("const")], "schema.has")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1.clone())))) {
        return Ok(V::Undef);
    } else {
        v_port_2 = adapters::port("immutable.get", &[v_schema.clone(), s("const")], "schema.get")?;
        v_r_3 = traced("valueValidatorConst_validateConst", &[v_port_2.clone(), v_value.clone()], p_valueValidatorConst_validateConst)?;
        if truthy(&not(&V::Bool(truthy(&v_r_3.clone())))) {
            v_port_5 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
            v_r_6 = traced("toPointer_toPointer", &[concatenate(&[v_port_5.clone(), arr(vec![s("const")])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_6.clone()), &s("error")))) {
                return Ok(v_r_6.clone());
            } else {
                v_r_7 = traced("toPointer_toPointer", &[member(&v_params.clone(), &s("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_7.clone()), &s("error")))) {
                    return Ok(v_r_7.clone());
                } else {
                    v_port_8 = adapters::port("immutable.get", &[v_schema.clone(), s("const")], "schema.get")?;
                    v_called_4 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[obj(vec![("error", s("const-mismatch")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj(vec![("const", v_port_8.clone())]))])], false, false, "params.output.addError")?;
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
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[v_schema.clone(), s("enum")], "schema.has")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1.clone())))) {
        return Ok(V::Undef);
    } else {
        v_port_2 = adapters::port("immutable.get", &[v_schema.clone(), s("enum")], "schema.get")?;
        v_r_3 = traced("valueValidatorEnum_validateEnum", &[v_port_2.clone(), v_value.clone()], p_valueValidatorEnum_validateEnum)?;
        if truthy(&not(&V::Bool(truthy(&v_r_3.clone())))) {
            v_port_5 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
            v_r_6 = traced("toPointer_toPointer", &[concatenate(&[v_port_5.clone(), arr(vec![s("enum")])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_6.clone()), &s("error")))) {
                return Ok(v_r_6.clone());
            } else {
                v_r_7 = traced("toPointer_toPointer", &[member(&v_params.clone(), &s("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_7.clone()), &s("error")))) {
                    return Ok(v_r_7.clone());
                } else {
                    v_port_8 = adapters::port("immutable.get", &[v_schema.clone(), s("enum")], "schema.get")?;
                    v_called_4 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[obj(vec![("error", s("enum-mismatch")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj(vec![("enum", v_port_8.clone())]))])], false, false, "params.output.addError")?;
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
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[v_schema.clone(), s("multipleOf")], "schema.has")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1.clone())))) {
        return Ok(V::Undef);
    } else {
        v_port_2 = adapters::port("immutable.get", &[v_schema.clone(), s("multipleOf")], "schema.get")?;
        v_r_3 = traced("MultipleOfValidator_validateMultipleOf", &[v_port_2.clone(), v_value.clone()], p_MultipleOfValidator_validateMultipleOf)?;
        if truthy(&not(&V::Bool(truthy(&v_r_3.clone())))) {
            v_port_5 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
            v_r_6 = traced("toPointer_toPointer", &[concatenate(&[v_port_5.clone(), arr(vec![s("multipleOf")])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_6.clone()), &s("error")))) {
                return Ok(v_r_6.clone());
            } else {
                v_r_7 = traced("toPointer_toPointer", &[member(&v_params.clone(), &s("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_7.clone()), &s("error")))) {
                    return Ok(v_r_7.clone());
                } else {
                    v_port_8 = adapters::port("immutable.get", &[v_schema.clone(), s("multipleOf")], "schema.get")?;
                    v_called_4 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[obj(vec![("error", s("multiple-of")), ("keywordLocation", v_r_6.clone()), ("instanceLocation", v_r_7.clone()), ("context", obj(vec![("multipleOf", v_port_8.clone())]))])], false, false, "params.output.addError")?;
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
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.some", &[arr(vec![s("minLength"), s("maxLength")]), proc_value(p_StandardValidators_standardValidators_value_lambda_11_lambda_54, vec![v_schema.clone()], "")], "")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1.clone())))) {
        return Ok(V::Undef);
    } else {
        v_r_2 = traced("MinMaxValidatorString_validateMinMaxString", &[v_schema.clone(), v_value.clone(), member(&v_params.clone(), &s("output"))?], p_MinMaxValidatorString_validateMinMaxString)?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_12 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:180#StandardValidators_standardValidators_value_lambda_12
pub fn p_StandardValidators_standardValidators_value_lambda_12(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.some", &[arr(vec![s("minimum"), s("exclusiveMinimum"), s("maximum"), s("exclusiveMaximum")]), proc_value(p_StandardValidators_standardValidators_value_lambda_12_lambda_55, vec![v_schema.clone()], "")], "")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1.clone())))) {
        return Ok(V::Undef);
    } else {
        v_r_2 = traced("MinMaxValidatorNumber_validateMinMaxNumber", &[v_schema.clone(), v_value.clone(), member(&v_params.clone(), &s("output"))?], p_MinMaxValidatorNumber_validateMinMaxNumber)?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_13 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:190#StandardValidators_standardValidators_value_lambda_13
pub fn p_StandardValidators_standardValidators_value_lambda_13(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.some", &[arr(vec![s("minItems"), s("maxItems")]), proc_value(p_StandardValidators_standardValidators_value_lambda_13_lambda_56, vec![v_schema.clone()], "")], "")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1.clone())))) {
        return Ok(V::Undef);
    } else {
        v_r_2 = traced("MinMaxValidatorArray_validateMinMaxArray", &[v_schema.clone(), v_value.clone(), member(&v_params.clone(), &s("output"))?], p_MinMaxValidatorArray_validateMinMaxArray)?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_14 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:200#StandardValidators_standardValidators_value_lambda_14
pub fn p_StandardValidators_standardValidators_value_lambda_14(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.some", &[arr(vec![s("minProperties"), s("maxProperties")]), proc_value(p_StandardValidators_standardValidators_value_lambda_14_lambda_57, vec![v_schema.clone()], "")], "")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1.clone())))) {
        return Ok(V::Undef);
    } else {
        v_r_2 = traced("MinMaxValidatorObject_validateMinMaxObject", &[v_schema.clone(), v_value.clone(), member(&v_params.clone(), &s("output"))?], p_MinMaxValidatorObject_validateMinMaxObject)?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_15 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:226#StandardValidators_standardValidators_value_lambda_15
pub fn p_StandardValidators_standardValidators_value_lambda_15(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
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
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema.clone()) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), s("required")], "schema?.get")?;
        v_opt_2 = v_port_1.clone();
    }
    v_requiredList = v_opt_2.clone();
    v_t_4 = not(&V::Bool(truthy(&v_requiredList.clone())));
    if truthy(&not(&v_t_4.clone())) {
        v_t_3 = member(&v_params.clone(), &s("recursive"))?;
        v_t_4 = (if truthy(&V::Bool(truthy(&v_t_3.clone()))) { not(&V::Bool(truthy(&v_value.clone()))) } else { v_t_3.clone() });
    }
    if truthy(&V::Bool(truthy(&v_t_4.clone()))) {
        return Ok(V::Undef);
    } else {
        v_port_5 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
        v_t_7 = v_port_5.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_7.clone())))) {
            v_port_6 = adapters::port("immutable.Record.isRecord", &[v_value.clone()], "Record.isRecord")?;
            v_t_7 = v_port_6.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_7.clone()))) {
            v_port_8 = adapters::port("immutable.forEach", &[v_requiredList.clone(), proc_value(p_StandardValidators_standardValidators_value_lambda_15_lambda_58, vec![v_value.clone(), v_params.clone()], "")], "requiredList.forEach")?;
        } else if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_value.clone()), &s("object"))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&v_value.clone()), &s("list")))) } else { t } }) {
            v_port_9 = adapters::port("immutable.forEach", &[v_requiredList.clone(), proc_value(p_StandardValidators_standardValidators_value_lambda_15_lambda_59, vec![v_value.clone(), v_params.clone()], "")], "requiredList.forEach")?;
        } else if truthy(&{ let t = is_undefined(&v_value.clone()); if truthy(&t) { t } else { V::Bool(strict_eq(&v_value.clone(), &V::Null)) } }) {
            v_port_10 = adapters::port("immutable.forEach", &[v_requiredList.clone(), proc_value(p_StandardValidators_standardValidators_value_lambda_15_lambda_60, vec![v_params.clone()], "")], "requiredList.forEach")?;
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// StandardValidators_standardValidators_value_lambda_16 (packages/json-schema/src/StandardValidators/StandardValidators.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/StandardValidators/StandardValidators.ts:272#StandardValidators_standardValidators_value_lambda_16
pub fn p_StandardValidators_standardValidators_value_lambda_16(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
    let mut v_port_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_field_4: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), s("unevaluatedProperties")], "schema.get")?;
    v_t_3 = V::Bool(strict_eq(&v_port_1.clone(), &V::Bool(false)));
    if truthy(&v_t_3.clone()) {
        v_port_2 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
        v_t_3 = v_port_2.clone();
    }
    if truthy(&{ let t = V::Bool(truthy(&v_t_3.clone())); if truthy(&t) { V::Bool(truthy(&member(&v_value.clone(), &s("size"))?)) } else { t } }) {
        v_field_4 = proc_value(p_StandardValidators_standardValidators_value_lambda_16_lambda_61, vec![v_value.clone(), v_params.clone()], "afterAll");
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
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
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
    v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), s("if")], "schema.get")?;
    v_keyIf = v_port_1.clone();
    if truthy(&{ let t = not(&V::Bool(truthy(&v_keyIf.clone()))); if truthy(&t) { t } else { is_undefined(&v_value.clone()) } }) {
        return Ok(V::Undef);
    } else {
        v_port_2 = adapters::port("immutable.get", &[v_schema.clone(), s("then")], "schema.get")?;
        v_keyThen = v_port_2.clone();
        v_port_3 = adapters::port("immutable.get", &[v_schema.clone(), s("else")], "schema.get")?;
        v_keyElse = v_port_3.clone();
        v_port_5 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
        v_made_6 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
        v_called_4 = method_call(&v_params.clone(), &s("validate"), &[v_keyIf.clone(), v_value.clone(), merge_maps(&arr(vec![v_params.clone(), obj(vec![("keywordLocation", concatenate(&[v_port_5.clone(), arr(vec![s("if")])])), ("instanceLocation", arr(vec![])), ("instanceKey", V::Undef), ("parentSchema", V::Undef), ("recursive", V::Bool(true)), ("output", v_made_6.clone()), ("context", obj(vec![]))])]))?], false, false, "params.validate")?;
        v_tmpIf = v_called_4.clone();
        if truthy(&V::Bool(truthy(&member(&v_tmpIf.clone(), &s("valid"))?))) {
            if truthy(&V::Bool(truthy(&v_keyThen.clone()))) {
                v_port_8 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
                v_called_7 = method_call(&v_params.clone(), &s("validate"), &[v_keyThen.clone(), v_value.clone(), merge_maps(&arr(vec![v_params.clone(), obj(vec![("keywordLocation", concatenate(&[v_port_8.clone(), arr(vec![s("then")])])), ("parentSchema", V::Undef)])]))?], false, false, "params.validate")?;
                v_result = v_called_7.clone();
                v_t_9 = member(&v_result.clone(), &s("applied"))?;
                v_port_10 = adapters::port("js.items", &[(if truthy(&V::Bool(truthy(&v_t_9.clone()))) { v_t_9.clone() } else { arr(vec![]) })], "")?;
                return Ok(obj(vec![("applied", concatenate(&[arr(vec![v_keyThen.clone()]), v_port_10.clone()]))]));
            }
        } else if truthy(&V::Bool(truthy(&v_keyElse.clone()))) {
            v_port_12 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
            v_called_11 = method_call(&v_params.clone(), &s("validate"), &[v_keyElse.clone(), v_value.clone(), merge_maps(&arr(vec![v_params.clone(), obj(vec![("keywordLocation", concatenate(&[v_port_12.clone(), arr(vec![s("else")])])), ("parentSchema", V::Undef)])]))?], false, false, "params.validate")?;
            v_result = v_called_11.clone();
            v_t_13 = member(&v_result.clone(), &s("applied"))?;
            v_port_14 = adapters::port("js.items", &[(if truthy(&V::Bool(truthy(&v_t_13.clone()))) { v_t_13.clone() } else { arr(vec![]) })], "")?;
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
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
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
    v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), s("allOf")], "schema.get")?;
    v_schemas = v_port_1.clone();
    if truthy(&not(&V::Bool(truthy(&v_schemas.clone())))) {
        return Ok(V::Undef);
    } else {
        v_port_2 = or_not_iterable(adapters::port("immutable.toArray", &[v_schemas.clone()], "schemas.toArray"))?;
        v_port_3 = adapters::port("js.items", &[v_port_2.clone()], "")?;
        v_applied = v_port_3.clone();
        v_port_4 = adapters::port("immutable.List.isList", &[v_schemas.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_4.clone()))) {
            v_port_6 = adapters::port("immutable.items", &[v_schemas.clone()], "")?;
            v_i_7 = n(1.0_f64);
            while truthy(&compare("le", &v_i_7.clone(), &count(&v_port_6.clone())?)?) {
                v_schema_5 = at(&v_port_6.clone(), &v_i_7.clone())?;
                v_port_9 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
                v_called_8 = method_call(&v_params.clone(), &s("validate"), &[v_schema_5.clone(), v_value.clone(), merge_maps(&arr(vec![v_params.clone(), obj(vec![("keywordLocation", concatenate(&[v_port_9.clone(), arr(vec![s("allOf")])])), ("parentSchema", V::Undef)])]))?], false, false, "params.validate")?;
                v_result = v_called_8.clone();
                v_t_10 = member(&v_result.clone(), &s("applied"))?;
                v_port_11 = adapters::port("js.items", &[(if truthy(&V::Bool(truthy(&v_t_10.clone()))) { v_t_10.clone() } else { arr(vec![]) })], "")?;
                v_port_12 = adapters::port("immutable.push", &spread(&concatenate(&[arr(vec![v_applied.clone()]), v_port_11.clone()])), "applied.push")?;
                v_i_7 = add(&v_i_7.clone(), &n(1.0_f64))?;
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
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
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
    v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), s("anyOf")], "schema.get")?;
    v_schemas = v_port_1.clone();
    if truthy(&not(&V::Bool(truthy(&v_schemas.clone())))) {
        return Ok(V::Undef);
    } else {
        v_errorCount = n(0.0_f64);
        v_appliedSchema = V::Undef;
        v_made_2 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
        v_output = v_made_2.clone();
        v_port_3 = adapters::port("immutable.List.isList", &[v_schemas.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_3.clone()))) {
            v_port_5 = adapters::port("immutable.items", &[v_schemas.clone()], "")?;
            v_i_6 = n(1.0_f64);
            while truthy(&compare("le", &v_i_6.clone(), &count(&v_port_5.clone())?)?) {
                v_schema_4 = at(&v_port_5.clone(), &v_i_6.clone())?;
                v_context = obj(vec![]);
                v_port_8 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
                v_made_9 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
                v_called_7 = method_call(&v_params.clone(), &s("validate"), &[v_schema_4.clone(), v_value.clone(), merge_maps(&arr(vec![v_params.clone(), obj(vec![("keywordLocation", concatenate(&[v_port_8.clone(), arr(vec![s("anyOf")])])), ("parentSchema", V::Undef), ("recursive", V::Bool(true)), ("output", v_made_9.clone()), ("context", v_context.clone())])]))?], false, false, "params.validate")?;
                v_result = v_called_7.clone();
                if truthy(&V::Bool(truthy(&member(&v_result.clone(), &s("valid"))?))) {
                    v_errorCount = n(0.0_f64);
                    v_appliedSchema = v_schema_4.clone();
                } else {
                    v_errorCount = increment(&to_numeric(&v_errorCount.clone())?)?;
                    v_port_10 = adapters::port("immutable.forEach", &[member(&v_result.clone(), &s("errors"))?, proc_value(p_StandardValidators_standardValidators_value_lambda_19_lambda_62, vec![v_output.clone()], "")], "result.errors.forEach")?;
                    v_i_6 = add(&v_i_6.clone(), &n(1.0_f64))?;
                    continue;
                }
                break;
            }
        }
        if truthy(&V::Bool(truthy(&v_errorCount.clone()))) {
            v_list_11 = member(&v_output.clone(), &s("errors"))?;
            if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_list_11.clone()), &s("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_list_11.clone(), &s("forEach"))?), &s("function")))) } else { t } }) {
                v_port_14 = adapters::port("js.new.TypeError", &[s("output.errors.forEach is not a function")], "output.errors.forEach")?;
                return Err(v_port_14.clone());
            } else {
                v_acc_13 = V::Null;
                v_i_12 = n(1.0_f64);
                while truthy(&compare("le", &v_i_12.clone(), &count(&coalesce(&v_list_11.clone(), &arr(vec![])))?)?) {
                    v_err = at(&v_list_11.clone(), &v_i_12.clone())?;
                    v_called_15 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[v_err.clone()], false, false, "params.output.addError")?;
                    v_i_12 = add(&v_i_12.clone(), &n(1.0_f64))?;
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
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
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
    v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), s("dependencies")], "schema.get")?;
    v_dependencies = v_port_1.clone();
    v_port_2 = adapters::port("immutable.get", &[v_schema.clone(), s("dependentSchemas")], "schema.get")?;
    v_dependentSchemas = v_port_2.clone();
    v_port_3 = adapters::port("immutable.get", &[v_schema.clone(), s("dependentRequired")], "schema.get")?;
    v_dependentRequired = v_port_3.clone();
    v_port_4 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
    if truthy(&not(&V::Bool(truthy(&v_port_4.clone())))) {
        return Ok(V::Undef);
    } else if truthy(&{ let t = { let t = not(&V::Bool(truthy(&v_dependencies.clone()))); if truthy(&t) { not(&V::Bool(truthy(&v_dependentSchemas.clone()))) } else { t } }; if truthy(&t) { not(&V::Bool(truthy(&v_dependentRequired.clone()))) } else { t } }) {
        return Ok(V::Undef);
    } else {
        v_applied = arr(vec![]);
        v_port_5 = adapters::port("immutable.keySeq", &[v_value.clone()], "value.keySeq")?;
        v_port_6 = adapters::port("immutable.forEach", &[v_port_5.clone(), proc_value(p_StandardValidators_standardValidators_value_lambda_20_lambda_63, vec![v_dependencies.clone(), v_dependentSchemas.clone(), v_dependentRequired.clone(), v_value.clone(), v_applied.clone(), v_params.clone()], "")], "")?;
        return Ok(obj(vec![("applied", v_applied.clone())]));
    }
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
    if truthy(&not(&V::Bool(truthy(&v_port_1.clone())))) {
        v_port_3 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
        v_r_4 = traced("toPointer_toPointer", &[concatenate(&[v_port_3.clone(), arr(vec![s("required")])])], p_toPointer_toPointer)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_4.clone()), &s("error")))) {
            return Ok(v_r_4.clone());
        } else {
            v_r_5 = traced("toPointer_toPointer", &[member(&v_params.clone(), &s("instanceLocation"))?], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_5.clone()), &s("error")))) {
                return Ok(v_r_5.clone());
            } else {
                v_called_2 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[obj(vec![("error", s("required-not-set")), ("keywordLocation", v_r_4.clone()), ("instanceLocation", v_r_5.clone()), ("context", obj(vec![("requiredKey", v_requiredKey.clone())]))])], false, false, "params.output.addError")?;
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
    if truthy(&not(&has_own(&v_value.clone(), &v_requiredKey.clone())?)) {
        v_port_2 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
        v_r_3 = traced("toPointer_toPointer", &[concatenate(&[v_port_2.clone(), arr(vec![s("required")])])], p_toPointer_toPointer)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_3.clone()), &s("error")))) {
            return Ok(v_r_3.clone());
        } else {
            v_r_4 = traced("toPointer_toPointer", &[member(&v_params.clone(), &s("instanceLocation"))?], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_4.clone()), &s("error")))) {
                return Ok(v_r_4.clone());
            } else {
                v_called_1 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[obj(vec![("error", s("required-not-set")), ("keywordLocation", v_r_3.clone()), ("instanceLocation", v_r_4.clone()), ("context", obj(vec![("requiredKey", v_requiredKey.clone())]))])], false, false, "params.output.addError")?;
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
    v_port_2 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
    v_r_3 = traced("toPointer_toPointer", &[concatenate(&[v_port_2.clone(), arr(vec![s("required")])])], p_toPointer_toPointer)?;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_3.clone()), &s("error")))) {
        return Ok(v_r_3.clone());
    } else {
        v_r_4 = traced("toPointer_toPointer", &[member(&v_params.clone(), &s("instanceLocation"))?], p_toPointer_toPointer)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_4.clone()), &s("error")))) {
            return Ok(v_r_4.clone());
        } else {
            v_called_1 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[obj(vec![("error", s("required-not-set")), ("keywordLocation", v_r_3.clone()), ("instanceLocation", v_r_4.clone()), ("context", obj(vec![("requiredKey", v_requiredKey.clone())]))])], false, false, "params.output.addError")?;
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
    v_opt_2 = member(&v_result.clone(), &s("context"))?;
    v_evaluatedProperties = (if truthy(&{ let t = V::Bool(strict_eq(&v_opt_2.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_2.clone()) } }) { V::Undef } else { member(&v_opt_2.clone(), &s("evaluatedProperties"))? });
    if truthy(&not(&V::Bool(truthy(&v_evaluatedProperties.clone())))) {
        v_port_4 = adapters::port("js.Array.from", &[v_keys.clone()], "Array.from")?;
        v_called_3 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[obj(vec![("error", s("unevaluated-property")), ("context", obj(vec![("keys", v_port_4.clone())]))])], false, false, "params.output.addError")?;
        return Ok(V::Undef);
    } else {
        v_port_5 = adapters::port("js.iterator", &[v_keys.clone()], "keys")?;
        while truthy(&V::Bool(true)) {
            v_port_6 = adapters::port("js.next", &[v_port_5.clone()], "")?;
            if truthy(&member(&v_port_6.clone(), &s("done"))?) {
            } else {
                v_key = member(&v_port_6.clone(), &s("value"))?;
                v_port_7 = adapters::port("immutable.has", &[v_evaluatedProperties.clone(), v_key.clone()], "evaluatedProperties.has")?;
                if truthy(&not(&V::Bool(truthy(&v_port_7.clone())))) {
                    v_called_8 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[obj(vec![("error", s("unevaluated-property")), ("context", obj(vec![("key", v_key.clone())]))])], false, false, "params.output.addError")?;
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
    v_called_1 = method_call(&v_output.clone(), &s("addError"), &[v_err.clone()], false, false, "output.addError")?;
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
    if truthy(&V::Bool(truthy(&v_dependencies.clone()))) {
        v_port_1 = adapters::port("immutable.get", &[v_dependencies.clone(), v_key.clone()], "dependencies.get")?;
        v_t_2 = v_port_1.clone();
    } else {
        v_t_2 = V::Undef;
    }
    v_key_dependencies = v_t_2.clone();
    if truthy(&V::Bool(truthy(&v_dependentSchemas.clone()))) {
        v_port_3 = adapters::port("immutable.get", &[v_dependentSchemas.clone(), v_key.clone()], "dependentSchemas.get")?;
        v_t_5 = v_port_3.clone();
    } else {
        v_port_4 = adapters::port("immutable.Map.isMap", &[v_key_dependencies.clone()], "Map.isMap")?;
        v_t_5 = (if truthy(&V::Bool(truthy(&v_port_4.clone()))) { v_key_dependencies.clone() } else { V::Undef });
    }
    v_key_dependentSchemas = v_t_5.clone();
    if truthy(&V::Bool(truthy(&v_dependentRequired.clone()))) {
        v_port_6 = adapters::port("immutable.get", &[v_dependentRequired.clone(), v_key.clone()], "dependentRequired.get")?;
        v_t_8 = v_port_6.clone();
    } else {
        v_port_7 = adapters::port("immutable.List.isList", &[v_key_dependencies.clone()], "List.isList")?;
        v_t_8 = (if truthy(&V::Bool(truthy(&v_port_7.clone()))) { v_key_dependencies.clone() } else { V::Undef });
    }
    v_key_dependentRequired = v_t_8.clone();
    v_port_9 = adapters::port("immutable.get", &[v_value.clone(), v_key.clone()], "value.get")?;
    if truthy(&not(&is_undefined(&v_port_9.clone()))) {
        if truthy(&V::Bool(truthy(&v_key_dependentSchemas.clone()))) {
            v_called_10 = method_call(&v_applied.clone(), &s("push"), &[v_key_dependentSchemas.clone()], false, false, "applied.push")?;
            v_port_12 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
            v_called_11 = method_call(&v_params.clone(), &s("validate"), &[v_key_dependentSchemas.clone(), v_value.clone(), merge_maps(&arr(vec![v_params.clone(), obj(vec![("keywordLocation", concatenate(&[v_port_12.clone(), arr(vec![s("dependentRequired")])])), ("instanceLocation", arr(vec![])), ("instanceKey", V::Undef), ("parentSchema", V::Undef)])]))?], false, false, "params.validate")?;
            v_result = v_called_11.clone();
            v_t_14 = member(&v_result.clone(), &s("applied"))?;
            v_port_15 = adapters::port("js.items", &[(if truthy(&V::Bool(truthy(&v_t_14.clone()))) { v_t_14.clone() } else { arr(vec![]) })], "")?;
            v_called_13 = method_call(&v_applied.clone(), &s("push"), &spread(&v_port_15.clone()), false, false, "applied.push")?;
        }
        if truthy(&V::Bool(truthy(&v_key_dependentRequired.clone()))) {
            v_port_17 = adapters::port("immutable.Map", &[obj(vec![("required", v_key_dependentRequired.clone())])], "Map")?;
            v_called_16 = method_call(&v_applied.clone(), &s("push"), &[v_port_17.clone()], false, false, "applied.push")?;
            v_port_18 = adapters::port("immutable.forEach", &[v_key_dependentRequired.clone(), proc_value(p_StandardValidators_standardValidators_value_lambda_20_lambda_63_lambda_75, vec![v_value.clone(), v_params.clone(), v_key.clone()], "")], "key_dependentRequired.forEach")?;
        }
    }
    return Ok(V::Undef);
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
    if truthy(&is_undefined(&v_port_1.clone())) {
        v_port_3 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
        v_r_4 = traced("toPointer_toPointer", &[concatenate(&[v_port_3.clone(), arr(vec![s("dependentRequired"), v_key.clone()])])], p_toPointer_toPointer)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_4.clone()), &s("error")))) {
            return Ok(v_r_4.clone());
        } else {
            v_r_5 = traced("toPointer_toPointer", &[member(&v_params.clone(), &s("instanceLocation"))?], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_5.clone()), &s("error")))) {
                return Ok(v_r_5.clone());
            } else {
                v_called_2 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[obj(vec![("error", s("required-not-set")), ("keywordLocation", v_r_4.clone()), ("instanceLocation", v_r_5.clone())])], false, false, "params.output.addError")?;
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getValueType (packages/json-schema/src/Validator/getValueType.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/getValueType.ts:10#getValueType
pub fn p_getValueType_getValueType(bound: &[V], args: &[V]) -> R {
    let mut v_value = arg(args, 0);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_type: V = V::Undef;
    let mut v_left_6: V = V::Undef;
    let mut v_value_5: V = V::Undef;
    let mut v_value_7: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&v_value.clone(), &V::Null))) {
        return Ok(s("null"));
    } else {
        v_port_1 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_1.clone()))) {
            return Ok(s("array"));
        } else {
            v_port_2 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
            v_t_4 = v_port_2.clone();
            if truthy(&not(&V::Bool(truthy(&v_t_4.clone())))) {
                v_port_3 = adapters::port("immutable.Record.isRecord", &[v_value.clone()], "Record.isRecord")?;
                v_t_4 = v_port_3.clone();
            }
            if truthy(&V::Bool(truthy(&v_t_4.clone()))) {
                return Ok(s("object"));
            } else if truthy(&V::Bool(strict_eq(&type_of(&v_value.clone()), &s("object")))) {
                return Ok((if truthy(&V::Bool(strict_eq(&kind_of(&v_value.clone()), &s("list")))) { s("array") } else { s("object") }));
            } else {
                v_type = type_of(&v_value.clone());
                v_left_6 = v_type.clone();
                v_value_5 = p_getValueType_jsonTypes_value(&[], &[])?;
                if truthy(&has_property(&v_value_5.clone(), &v_left_6.clone())?) {
                    v_value_7 = p_getValueType_jsonTypes_value(&[], &[])?;
                    return Ok(member(&v_value_7.clone(), &v_type.clone())?);
                } else {
                    return Ok(V::Undef);
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// jsonTypes (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/getValueType.ts:4#jsonTypes (made once)
pub fn p_getValueType_jsonTypes_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("getValueType_jsonTypes_value"))?) {
        return Ok(property(&v_app.clone(), &s("getValueType_jsonTypes_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("getValueType_jsonTypes_value"), obj(vec![("string", s("string")), ("number", s("number")), ("boolean", s("boolean"))])).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("getValueType_jsonTypes_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// createRegister (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:75#createRegister
pub fn p_Validator_createRegister(bound: &[V], args: &[V]) -> R {
    let mut v_validators = arg(args, 0);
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
    v_r_2 = p_Validator_deduplicateByLast(&[], &[v_validators.clone()])?;
    v_port_4 = adapters::port("js.new.Map", &[], "")?;
    v_method_5 = proc_value(p_Validator_createRegister_lambda_21, vec![late_cap(&v_register, &late_v_register), v_validators.clone()], "toJSON");
    v_register = obj(vec![("valueHandlers", v_port_4.clone()), ("handlers", arr(vec![])), ("toJSON", v_method_5.clone())]);
    late_set(&late_v_register, &v_register);
    v_i_3 = n(1.0_f64);
    while truthy(&compare("le", &v_i_3.clone(), &count(&coalesce(&v_r_2.clone(), &arr(vec![])))?)?) {
        v_validator = at(&v_r_2.clone(), &v_i_3.clone())?;
        v_ret_6 = V::Null;
        if truthy(&V::Bool(true)) {
            if truthy(&V::Bool(truthy(&member(&v_validator.clone(), &s("types"))?))) {
                if truthy(&{ let t = V::Bool(strict_eq(&member(&v_validator.clone(), &s("types"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_validator.clone(), &s("types"))?) } }) {
                    v_opt_8 = V::Undef;
                } else {
                    v_called_7 = method_call(&member(&v_validator.clone(), &s("types"))?, &s("forEach"), &[proc_value(p_Validator_createRegister_lambda_22, vec![v_register.clone(), v_validator.clone()], "")], true, false, "validator.types?.forEach")?;
                    v_opt_8 = v_called_7.clone();
                }
            } else {
                v_called_9 = method_call(&member(&v_register.clone(), &s("handlers"))?, &s("push"), &[member(&v_validator.clone(), &s("validate"))?], false, false, "register.handlers.push")?;
            }
            v_ret_6 = v_register.clone();
        }
        v_register = v_ret_6.clone();
        late_set(&late_v_register, &v_register);
        v_i_3 = add(&v_i_3.clone(), &n(1.0_f64))?;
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
    let mut v_validators = arg(args, 0);
    let mut v_scope_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_register: V = V::Undef;
    let mut v_obj_3: V = V::Undef;
    let mut v_obj_4: V = V::Undef;
    v_scope_1 = obj(vec![]);
    v_r_2 = traced("Validator_createRegister", &[v_validators.clone()], p_Validator_createRegister)?;
    v_register = v_r_2.clone();
    let _ = put(&v_scope_1.clone(), &s("validate"), proc_value(p_Validator_Validator_lambda_23, vec![v_register.clone(), v_validators.clone(), v_scope_1.clone()], "validate")).map(|_| V::Null)?;
    let _ = put(&v_scope_1.clone(), &s("validateValue"), proc_value(p_Validator_Validator_lambda_24, vec![v_scope_1.clone()], "validateValue")).map(|_| V::Null)?;
    v_obj_3 = member(&v_scope_1.clone(), &s("validateValue"))?;
    let _ = put(&v_obj_3.clone(), &s("errors"), arr(vec![])).map(|_| V::Null)?;
    v_obj_4 = member(&v_scope_1.clone(), &s("validateValue"))?;
    let _ = put(&v_obj_4.clone(), &s("annotations"), arr(vec![])).map(|_| V::Null)?;
    return Ok(obj(vec![("validateValue", member(&v_scope_1.clone(), &s("validateValue"))?), ("validate", member(&v_scope_1.clone(), &s("validate"))?)]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// deduplicateByLast (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:65#deduplicateByLast
pub fn p_Validator_deduplicateByLast(bound: &[V], args: &[V]) -> R {
    let mut v_array = arg(args, 0);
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
    while truthy(&compare("le", &v_i_2.clone(), &count(&v_array.clone())?)?) {
        v_item = at(&v_array.clone(), &v_i_2.clone())?;
        v_t_4 = member(&v_item.clone(), &s("id"))?;
        if truthy(&not(&V::Bool(truthy(&v_t_4.clone())))) {
            v_port_3 = adapters::port("js.Symbol", &[], "Symbol")?;
            v_t_4 = v_port_3.clone();
        }
        v_port_5 = adapters::port("js.set", &[v_map.clone(), v_t_4.clone(), v_item.clone()], "map.set")?;
        v_i_2 = add(&v_i_2.clone(), &n(1.0_f64))?;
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
    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_1.clone()), &s("error")))) {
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
    v_called_1 = method_call(&member(&v_register.clone(), &s("valueHandlers"))?, &s("has"), &[v_type.clone()], false, false, "register.valueHandlers.has")?;
    if truthy(&not(&V::Bool(truthy(&v_called_1.clone())))) {
        v_called_2 = method_call(&member(&v_register.clone(), &s("valueHandlers"))?, &s("set"), &[v_type.clone(), arr(vec![])], false, false, "register.valueHandlers.set")?;
    }
    v_called_3 = method_call(&member(&v_register.clone(), &s("valueHandlers"))?, &s("get"), &[v_type.clone()], false, false, "register.valueHandlers.get")?;
    v_called_4 = method_call(&v_called_3.clone(), &s("push"), &[member(&v_validator.clone(), &s("validate"))?], false, false, "")?;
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
    if truthy(&is_undefined(&v_params.clone())) {
        v_r_1 = traced("Validator_makeParams", &[], p_Validator_makeParams)?;
        v_params = v_r_1.clone();
    }
    v_t_2 = member(&v_params.clone(), &s("context"))?;
    v_t_4 = member(&v_params.clone(), &s("output"))?;
    if truthy(&not(&V::Bool(truthy(&v_t_4.clone())))) {
        v_made_3 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
        v_t_4 = v_made_3.clone();
    }
    v_t_5 = member(&v_params.clone(), &s("validate"))?;
    v_scopedParams = merge_maps(&arr(vec![v_params.clone(), obj(vec![("context", (if truthy(&V::Bool(truthy(&v_t_2.clone()))) { v_t_2.clone() } else { obj(vec![]) })), ("output", v_t_4.clone()), ("validate", (if truthy(&V::Bool(truthy(&v_t_5.clone()))) { v_t_5.clone() } else { member(&v_scope_1.clone(), &s("validate"))? }))])]))?;
    v_applied = arr(vec![]);
    v_afterAll = arr(vec![]);
    v_port_6 = adapters::port("js.iterator", &[member(&v_register.clone(), &s("handlers"))?], "register.handlers")?;
    while truthy(&V::Bool(true)) {
        v_port_7 = adapters::port("js.next", &[v_port_6.clone()], "")?;
        if truthy(&member(&v_port_7.clone(), &s("done"))?) {
        } else {
            v_validator = member(&v_port_7.clone(), &s("value"))?;
            v_called_8 = call_text(&v_validator.clone(), &[v_schema.clone(), v_value.clone(), v_scopedParams.clone()], "validator")?;
            v_result = v_called_8.clone();
            v_t_10 = (if truthy(&{ let t = V::Bool(strict_eq(&v_result.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_result.clone()) } }) { V::Undef } else { member(&v_result.clone(), &s("applied"))? });
            v_port_11 = adapters::port("js.items", &[(if truthy(&V::Bool(truthy(&v_t_10.clone()))) { v_t_10.clone() } else { arr(vec![]) })], "")?;
            v_called_9 = method_call(&v_applied.clone(), &s("push"), &spread(&v_port_11.clone()), false, false, "applied.push")?;
            if truthy(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_result.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_result.clone()) } }) { V::Undef } else { member(&v_result.clone(), &s("afterAll"))? })))) {
                v_called_12 = method_call(&v_afterAll.clone(), &s("push"), &[member(&v_result.clone(), &s("afterAll"))?], false, false, "afterAll.push")?;
            }
            continue;
        }
        break;
    }
    v_r_13 = traced("getValueType_getValueType", &[v_value.clone()], p_getValueType_getValueType)?;
    v_valueType = v_r_13.clone();
    if truthy(&V::Bool(truthy(&v_valueType.clone()))) {
        v_called_15 = method_call(&member(&v_register.clone(), &s("valueHandlers"))?, &s("get"), &[v_valueType.clone()], false, false, "register.valueHandlers.get")?;
        v_validators_14 = v_called_15.clone();
        if truthy(&V::Bool(truthy(&v_validators_14.clone()))) {
            v_port_16 = adapters::port("js.iterator", &[v_validators_14.clone()], "validators")?;
            while truthy(&V::Bool(true)) {
                v_port_17 = adapters::port("js.next", &[v_port_16.clone()], "")?;
                if truthy(&member(&v_port_17.clone(), &s("done"))?) {
                } else {
                    v_validator = member(&v_port_17.clone(), &s("value"))?;
                    v_called_18 = call_text(&v_validator.clone(), &[v_schema.clone(), v_value.clone(), v_scopedParams.clone()], "validator")?;
                    v_result = v_called_18.clone();
                    v_t_20 = (if truthy(&{ let t = V::Bool(strict_eq(&v_result.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_result.clone()) } }) { V::Undef } else { member(&v_result.clone(), &s("applied"))? });
                    v_port_21 = adapters::port("js.items", &[(if truthy(&V::Bool(truthy(&v_t_20.clone()))) { v_t_20.clone() } else { arr(vec![]) })], "")?;
                    v_called_19 = method_call(&v_applied.clone(), &s("push"), &spread(&v_port_21.clone()), false, false, "applied.push")?;
                    if truthy(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_result.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_result.clone()) } }) { V::Undef } else { member(&v_result.clone(), &s("afterAll"))? })))) {
                        v_called_22 = method_call(&v_afterAll.clone(), &s("push"), &[member(&v_result.clone(), &s("afterAll"))?], false, false, "afterAll.push")?;
                    }
                    continue;
                }
                break;
            }
        }
    }
    if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_afterAll.clone()), &s("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_afterAll.clone(), &s("forEach"))?), &s("function")))) } else { t } }) {
        v_port_25 = adapters::port("js.new.TypeError", &[s("afterAll.forEach is not a function")], "afterAll.forEach")?;
        return Err(v_port_25.clone());
    } else {
        v_acc_24 = V::Null;
        v_i_23 = n(1.0_f64);
        while truthy(&compare("le", &v_i_23.clone(), &count(&coalesce(&v_afterAll.clone(), &arr(vec![])))?)?) {
            v_afterAllValidator = at(&v_afterAll.clone(), &v_i_23.clone())?;
            v_ret_26 = V::Null;
            if truthy(&V::Bool(true)) {
                v_called_27 = call_text(&v_afterAllValidator.clone(), &[obj(vec![("context", member(&v_scopedParams.clone(), &s("context"))?), ("output", member(&v_scopedParams.clone(), &s("output"))?)])], "afterAllValidator")?;
            }
            v_i_23 = add(&v_i_23.clone(), &n(1.0_f64))?;
        }
        if truthy(&V::Bool(truthy(&member(&member(&v_scopedParams.clone(), &s("output"))?, &s("errCount"))?))) {
            return Ok(obj(vec![("valid", V::Bool(false)), ("errors", member(&member(&v_scopedParams.clone(), &s("output"))?, &s("errors"))?), ("applied", v_applied.clone())]));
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
    v_obj_2 = member(&v_scope_1.clone(), &s("validateValue"))?;
    let _ = put(&v_obj_2.clone(), &s("errors"), member(&v_output.clone(), &s("errors"))?).map(|_| V::Null)?;
    v_obj_3 = member(&v_scope_1.clone(), &s("validateValue"))?;
    let _ = put(&v_obj_3.clone(), &s("annotations"), member(&v_output.clone(), &s("annotations"))?).map(|_| V::Null)?;
    v_called_4 = call_text(&member(&v_scope_1.clone(), &s("validate"))?, &[v_schema.clone(), v_value.clone(), merge_maps(&arr(vec![obj(vec![("instanceLocation", arr(vec![])), ("keywordLocation", arr(vec![]))]), (if truthy(&V::Bool(truthy(&v_params.clone()))) { v_params.clone() } else { obj(vec![]) }), obj(vec![("output", v_output.clone())])]))?], "")?;
    return Ok(member(&v_called_4.clone(), &s("valid"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// registerToJSON (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:246#registerToJSON
pub fn p_Validator_registerToJSON(bound: &[V], args: &[V]) -> R {
    let mut v_register = arg(args, 0);
    let mut v_validators = arg(args, 1);
    let mut v_port_3: V = V::Undef;
    let mut v_acc_2: V = V::Undef;
    let mut v_i_1: V = V::Undef;
    let mut v_v: V = V::Undef;
    let mut v_validatorFns: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_validators.clone()), &s("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_validators.clone(), &s("map"))?), &s("function")))) } else { t } }) {
        v_port_3 = adapters::port("js.new.TypeError", &[s("validators.map is not a function")], "validators.map")?;
        return Err(v_port_3.clone());
    } else {
        v_acc_2 = arr(vec![]);
        v_i_1 = n(1.0_f64);
        while truthy(&compare("le", &v_i_1.clone(), &count(&coalesce(&v_validators.clone(), &arr(vec![])))?)?) {
            v_v = at(&v_validators.clone(), &v_i_1.clone())?;
            v_acc_2 = append(&v_acc_2.clone(), &[member(&v_v.clone(), &s("validate"))?])?;
            v_i_1 = add(&v_i_1.clone(), &n(1.0_f64))?;
        }
        v_validatorFns = v_acc_2.clone();
        v_r_4 = p_Validator_serializeValidatorsArray(&[], &[v_validatorFns.clone()])?;
        v_r_5 = p_Validator_mapToObject(&[], &[member(&v_register.clone(), &s("valueHandlers"))?, v_r_4.clone()])?;
        v_r_6 = p_Validator_serializeValidatorsArray(&[], &[v_validatorFns.clone()])?;
        v_called_7 = call_text(&v_r_6.clone(), &[member(&v_register.clone(), &s("handlers"))?], "r_6")?;
        return Ok(obj(vec![("valueHandlers", v_r_5.clone()), ("handlers", v_called_7.clone())]));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// mapToObject (packages/json-schema/src/Validator/Validator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validator/Validator.ts:229#mapToObject
pub fn p_Validator_mapToObject(bound: &[V], args: &[V]) -> R {
    let mut v_map = arg(args, 0);
    let mut v_valueConverter = arg(args, 1);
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
    v_called_1 = method_call(&v_map.clone(), &s("entries"), &[], false, false, "map.entries")?;
    v_port_2 = adapters::port("js.iterator", &[v_called_1.clone()], "map.entries")?;
    while truthy(&V::Bool(true)) {
        v_port_3 = adapters::port("js.next", &[v_port_2.clone()], "map.entries")?;
        if truthy(&member(&v_port_3.clone(), &s("done"))?) {
        } else {
            v_item_4 = member(&v_port_3.clone(), &s("value"))?;
            v_port_5 = adapters::port("js.iterator", &[v_item_4.clone()], "")?;
            v_done_6 = V::Bool(false);
            v_part_7 = V::Undef;
            if truthy(&not(&v_done_6.clone())) {
                v_port_8 = adapters::port("js.next", &[v_port_5.clone()], "")?;
                if truthy(&member(&v_port_8.clone(), &s("done"))?) {
                    v_done_6 = V::Bool(true);
                } else {
                    v_part_7 = member(&v_port_8.clone(), &s("value"))?;
                }
            }
            v_key = v_part_7.clone();
            v_part_9 = V::Undef;
            if truthy(&not(&v_done_6.clone())) {
                v_port_10 = adapters::port("js.next", &[v_port_5.clone()], "")?;
                if truthy(&member(&v_port_10.clone(), &s("done"))?) {
                    v_done_6 = V::Bool(true);
                } else {
                    v_part_9 = member(&v_port_10.clone(), &s("value"))?;
                }
            }
            v_value = v_part_9.clone();
            if truthy(&not(&v_done_6.clone())) {
                v_port_11 = adapters::port("js.iteratorClose", &[v_port_5.clone()], "")?;
            }
            v_port_12 = adapters::port("js.String", &[v_key.clone()], "String")?;
            v_called_13 = call_text(&v_valueConverter.clone(), &[v_value.clone()], "valueConverter")?;
            let _ = put(&v_obj.clone(), &v_port_12.clone(), v_called_13.clone()).map(|_| V::Null)?;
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
    let mut v_validatorFns = arg(args, 0);
    return Ok(proc_value(p_Validator_serializeValidatorsArray_lambda_79, vec![v_validatorFns.clone()], "serializeValidatorsArray2"));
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
    if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_validators.clone()), &s("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_validators.clone(), &s("map"))?), &s("function")))) } else { t } }) {
        v_port_3 = adapters::port("js.new.TypeError", &[s("validators.map is not a function")], "validators.map")?;
        return Err(v_port_3.clone());
    } else {
        v_acc_2 = arr(vec![]);
        v_i_1 = n(1.0_f64);
        while truthy(&compare("le", &v_i_1.clone(), &count(&coalesce(&v_validators.clone(), &arr(vec![])))?)?) {
            v_v = at(&v_validators.clone(), &v_i_1.clone())?;
            v_called_4 = method_call(&v_validatorFns.clone(), &s("indexOf"), &[v_v.clone()], false, false, "validatorFns.indexOf")?;
            v_acc_2 = append(&v_acc_2.clone(), &[add(&add(&s("[Validator Function "), &string_of(&v_called_4.clone())?)?, &s("]"))?])?;
            v_i_1 = add(&v_i_1.clone(), &n(1.0_f64))?;
        }
        return Ok(v_acc_2.clone());
    }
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
    if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_values.clone()), &s("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_values.clone(), &s("every"))?), &s("function")))) } else { t } }) {
        v_port_5 = adapters::port("js.new.TypeError", &[s("values.every is not a function")], "values.every")?;
        return Err(v_port_5.clone());
    } else {
        v_holds_2 = V::Bool(true);
        v_i_1 = n(1.0_f64);
        while truthy(&compare("le", &v_i_1.clone(), &count(&coalesce(&v_values.clone(), &arr(vec![])))?)?) {
            v_item_3 = at(&v_values.clone(), &v_i_1.clone())?;
            v_r_4 = p_ValidatorPlugin_isFiniteNumber(&[], &[v_item_3.clone()])?;
            if truthy(&not(&V::Bool(truthy(&v_r_4.clone())))) {
                v_holds_2 = V::Bool(false);
            } else {
                v_i_1 = add(&v_i_1.clone(), &n(1.0_f64))?;
                continue;
            }
            break;
        }
        if truthy(&not(&v_holds_2.clone())) {
            v_port_6 = adapters::port("js.new.Error", &[s("Non-finite input")], "")?;
            return Err(v_port_6.clone());
        } else {
            v_called_7 = method_call(&v_values.clone(), &s("includes"), &[n(0.0_f64)], false, false, "values.includes")?;
            if truthy(&V::Bool(truthy(&v_called_7.clone()))) {
                return Ok(n(0.0_f64));
            } else if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_values.clone()), &s("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_values.clone(), &s("map"))?), &s("function")))) } else { t } }) {
                v_port_12 = adapters::port("js.new.TypeError", &[s("values.map is not a function")], "values.map")?;
                return Err(v_port_12.clone());
            } else {
                v_acc_9 = arr(vec![]);
                v_i_8 = n(1.0_f64);
                while truthy(&compare("le", &v_i_8.clone(), &count(&coalesce(&v_values.clone(), &arr(vec![])))?)?) {
                    v_item_10 = at(&v_values.clone(), &v_i_8.clone())?;
                    v_r_11 = p_ValidatorPlugin_getScale(&[], &[v_item_10.clone()])?;
                    v_acc_9 = append(&v_acc_9.clone(), &[v_r_11.clone()])?;
                    v_i_8 = add(&v_i_8.clone(), &n(1.0_f64))?;
                }
                v_scaleFactors = v_acc_9.clone();
                v_a = n(1.0_f64);
                v_i_13 = n(1.0_f64);
                while truthy(&compare("le", &v_i_13.clone(), &count(&coalesce(&v_scaleFactors.clone(), &arr(vec![])))?)?) {
                    v_b = at(&v_scaleFactors.clone(), &v_i_13.clone())?;
                    v_a = arith("mul", &v_a.clone(), &v_b.clone())?;
                    v_i_13 = add(&v_i_13.clone(), &n(1.0_f64))?;
                }
                v_overallScale = v_a.clone();
                if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_values.clone()), &s("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_values.clone(), &s("map"))?), &s("function")))) } else { t } }) {
                    v_port_16 = adapters::port("js.new.TypeError", &[s("values.map is not a function")], "values.map")?;
                    return Err(v_port_16.clone());
                } else {
                    v_acc_15 = arr(vec![]);
                    v_i_14 = n(1.0_f64);
                    while truthy(&compare("le", &v_i_14.clone(), &count(&coalesce(&v_values.clone(), &arr(vec![])))?)?) {
                        v_v = at(&v_values.clone(), &v_i_14.clone())?;
                        v_port_17 = adapters::port("js.Math.round", &[arith("mul", &v_v.clone(), &v_overallScale.clone())?], "Math.round")?;
                        v_port_18 = adapters::port("js.BigInt", &[v_port_17.clone()], "BigInt")?;
                        v_acc_15 = append(&v_acc_15.clone(), &[v_port_18.clone()])?;
                        v_i_14 = add(&v_i_14.clone(), &n(1.0_f64))?;
                    }
                    v_intValues = v_acc_15.clone();
                    v_port_19 = adapters::port("immutable.reduce", &[v_intValues.clone(), proc_value(p_ValidatorPlugin_findLeastCommonMultiple_lambda_25, vec![], "")], "intValues.reduce")?;
                    v_port_20 = adapters::port("js.Number", &[v_port_19.clone()], "Number")?;
                    return Ok(arith("div", &v_port_20.clone(), &v_overallScale.clone())?);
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
    let mut v_baseSchema = arg(args, 0);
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
    v_port_2 = adapters::port("immutable.instanceof.Map", &[v_baseSchema.clone()], "")?;
    if truthy(&v_port_2.clone()) {
        v_mergedSchema = v_baseSchema.clone();
    } else {
        if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_baseSchema.clone()))) { V::Bool(strict_eq(&type_of(&v_baseSchema.clone()), &s("object"))) } else { v_baseSchema.clone() })))) {
            v_r_3 = traced("createMap_fromJSOrdered", &[v_baseSchema.clone()], p_createMap_fromJSOrdered)?;
            v_t_4 = v_r_3.clone();
        } else {
            v_t_4 = V::Undef;
        }
        v_mergedSchema = v_t_4.clone();
    }
    v_port_5 = adapters::port("immutable.has", &[v_mergedSchema.clone(), s("allOf")], "mergedSchema.has")?;
    if truthy(&V::Bool(truthy(&v_port_5.clone()))) {
        v_port_6 = adapters::port("immutable.remove", &[v_mergedSchema.clone(), s("allOf")], "mergedSchema.remove")?;
        v_mergedSchema = v_port_6.clone();
    }
    let _ = put(&v_scope_1.clone(), &s("typeConflict"), V::Bool(false)).map(|_| V::Null)?;
    v_i_7 = n(1.0_f64);
    while truthy(&compare("le", &v_i_7.clone(), &count(&v_appliedSchemas.clone())?)?) {
        v_appliedSchema = at(&v_appliedSchemas.clone(), &v_i_7.clone())?;
        v_t_9 = not(&V::Bool(truthy(&v_appliedSchema.clone())));
        if truthy(&not(&v_t_9.clone())) {
            v_r_8 = traced("CommonTypings_isSomeSchema", &[v_appliedSchema.clone()], p_CommonTypings_isSomeSchema)?;
            v_t_9 = not(&V::Bool(truthy(&v_r_8.clone())));
        }
        if truthy(&V::Bool(truthy(&v_t_9.clone()))) {
        } else {
            let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_mergedSchema.clone()).map(|_| V::Null)?;
            v_port_10 = adapters::port("immutable.forEach", &[v_appliedSchema.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26, vec![v_scope_1.clone()], "")], "appliedSchema.forEach")?;
            v_mergedSchema = member(&v_scope_1.clone(), &s("tmpSchema"))?;
        }
        v_i_7 = add(&v_i_7.clone(), &n(1.0_f64))?;
    }
    return Ok(v_mergedSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validatorPlugin (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:379#validatorPlugin (made once)
pub fn p_ValidatorPlugin_validatorPlugin_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("ValidatorPlugin_validatorPlugin_value"))?) {
        return Ok(property(&v_app.clone(), &s("ValidatorPlugin_validatorPlugin_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("ValidatorPlugin_validatorPlugin_value"), obj(vec![("handle", export_value(p_ValidatorPlugin_validatorPlugin_value_lambda_27, "handle", "ValidatorPlugin_validatorPlugin_value_lambda_27"))])).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("ValidatorPlugin_validatorPlugin_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// isFiniteNumber (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:25#isFiniteNumber
pub fn p_ValidatorPlugin_isFiniteNumber(bound: &[V], args: &[V]) -> R {
    let mut v_n = arg(args, 0);
    let mut v_t_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    v_t_2 = V::Bool(strict_eq(&type_of(&v_n.clone()), &s("number")));
    if truthy(&v_t_2.clone()) {
        v_port_1 = adapters::port("js.Number.isFinite", &[v_n.clone()], "Number.isFinite")?;
        v_t_2 = v_port_1.clone();
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getScale (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:27#getScale
pub fn p_ValidatorPlugin_getScale(bound: &[V], args: &[V]) -> R {
    let mut v_n = arg(args, 0);
    let mut v_s: V = V::Undef;
    v_s = member(&split(&to_text(&v_n.clone())?, &s("\\."))?, &n(1.0_f64))?;
    return Ok((if truthy(&V::Bool(truthy(&v_s.clone()))) { arith("pow", &n(10.0_f64), &member(&v_s.clone(), &s("length"))?)? } else { n(1.0_f64) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ValidatorPlugin_findLeastCommonMultiple_lambda_25 (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:49#ValidatorPlugin_findLeastCommonMultiple_lambda_25
pub fn p_ValidatorPlugin_findLeastCommonMultiple_lambda_25(bound: &[V], args: &[V]) -> R {
    let mut v_a = arg(args, 0);
    let mut v_b = arg(args, 1);
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_ValidatorPlugin_getLCM(&[], &[v_a.clone(), v_b.clone()])?;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_1.clone()), &s("error")))) {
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
        if truthy(&V::Bool(strict_eq(&v_key.clone(), &s("required")))) {
            v_port_3 = adapters::port("immutable.List", &[], "List")?;
            v_port_4 = adapters::port("immutable.get", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("required"), v_port_3.clone()], "tmpSchema.get")?;
            v_baseRequired = v_port_4.clone();
            v_appliedRequired = v_value.clone();
            v_port_5 = adapters::port("immutable.toSet", &[v_baseRequired.clone()], "baseRequired.toSet")?;
            v_port_6 = adapters::port("immutable.toSet", &[v_appliedRequired.clone()], "appliedRequired.toSet")?;
            v_port_7 = adapters::port("immutable.union", &[v_port_5.clone(), v_port_6.clone()], "")?;
            v_port_8 = adapters::port("immutable.toList", &[v_port_7.clone()], "")?;
            v_port_9 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("required"), v_port_8.clone()], "tmpSchema.set")?;
            let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_9.clone()).map(|_| V::Null)?;
        } else if truthy(&V::Bool(strict_eq(&v_key.clone(), &s("enum")))) {
            v_port_10 = adapters::port("immutable.get", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("enum")], "tmpSchema.get")?;
            v_baseEnum = v_port_10.clone();
            v_appliedEnum = v_value.clone();
            if truthy(&V::Bool(truthy(&v_baseEnum.clone()))) {
                v_port_11 = adapters::port("immutable.toSet", &[v_baseEnum.clone()], "baseEnum.toSet")?;
                v_baseSet = v_port_11.clone();
                v_port_12 = adapters::port("immutable.toSet", &[v_appliedEnum.clone()], "appliedEnum.toSet")?;
                v_appliedSet = v_port_12.clone();
                v_port_13 = adapters::port("immutable.intersect", &[v_baseSet.clone(), v_appliedSet.clone()], "baseSet.intersect")?;
                v_port_14 = adapters::port("immutable.toList", &[v_port_13.clone()], "")?;
                v_port_15 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("enum"), v_port_14.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_15.clone()).map(|_| V::Null)?;
            } else {
                v_port_16 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("enum"), v_appliedEnum.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_16.clone()).map(|_| V::Null)?;
            }
        } else if truthy(&V::Bool(strict_eq(&v_key.clone(), &s("type")))) {
            if truthy(&V::Bool(truthy(&member(&v_scope_1.clone(), &s("typeConflict"))?))) {
            } else {
                v_port_17 = adapters::port("immutable.get", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("type")], "tmpSchema.get")?;
                v_baseType = v_port_17.clone();
                v_appliedType = v_value.clone();
                v_port_18 = adapters::port("immutable.List.isList", &[v_baseType.clone()], "List.isList")?;
                if truthy(&V::Bool(truthy(&v_port_18.clone()))) {
                    v_port_19 = adapters::port("immutable.toArray", &[v_baseType.clone()], "baseType.toArray")?;
                    v_t_20 = v_port_19.clone();
                } else {
                    v_t_20 = arr(vec![v_baseType.clone()]);
                }
                v_port_21 = adapters::port("immutable.Set", &[v_t_20.clone()], "Set")?;
                v_baseTypes = v_port_21.clone();
                v_port_22 = adapters::port("immutable.List.isList", &[v_appliedType.clone()], "List.isList")?;
                if truthy(&V::Bool(truthy(&v_port_22.clone()))) {
                    v_port_23 = adapters::port("immutable.toArray", &[v_appliedType.clone()], "appliedType.toArray")?;
                    v_t_24 = v_port_23.clone();
                } else {
                    v_t_24 = arr(vec![v_appliedType.clone()]);
                }
                v_port_25 = adapters::port("immutable.Set", &[v_t_24.clone()], "Set")?;
                v_appliedTypes = v_port_25.clone();
                v_port_26 = adapters::port("immutable.has", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("type")], "tmpSchema.has")?;
                if truthy(&V::Bool(truthy(&v_port_26.clone()))) {
                    v_port_27 = adapters::port("immutable.intersect", &[v_baseTypes.clone(), v_appliedTypes.clone()], "baseTypes.intersect")?;
                    v_baseTypes = v_port_27.clone();
                } else {
                    v_baseTypes = v_appliedTypes.clone();
                }
                v_port_28 = adapters::port("immutable.size", &[v_baseTypes.clone()], "")?;
                if truthy(&V::Bool(strict_eq(&v_port_28.clone(), &n(1.0_f64)))) {
                    v_port_29 = adapters::port("immutable.first", &[v_baseTypes.clone()], "baseTypes.first")?;
                    v_port_30 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("type"), v_port_29.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_30.clone()).map(|_| V::Null)?;
                } else {
                    v_port_31 = adapters::port("immutable.size", &[v_baseTypes.clone()], "")?;
                    if truthy(&V::Bool(strict_eq(&v_port_31.clone(), &n(0.0_f64)))) {
                        let _ = put(&v_scope_1.clone(), &s("typeConflict"), V::Bool(true)).map(|_| V::Null)?;
                    } else {
                        v_port_32 = adapters::port("immutable.toList", &[v_baseTypes.clone()], "baseTypes.toList")?;
                        v_port_33 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("type"), v_port_32.clone()], "tmpSchema.set")?;
                        let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_33.clone()).map(|_| V::Null)?;
                    }
                }
            }
        } else if truthy(&{ let t = { let t = { let t = V::Bool(strict_eq(&v_key.clone(), &s("minLength"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key.clone(), &s("minItems"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key.clone(), &s("minimum"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key.clone(), &s("exclusiveMinimum"))) } }) {
            v_port_34 = adapters::port("immutable.get", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, v_key.clone()], "tmpSchema.get")?;
            v_r_35 = p_ValidatorPlugin_findMax(&[], &[v_port_34.clone(), v_value.clone()])?;
            v_port_36 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, v_key.clone(), v_r_35.clone()], "tmpSchema.set")?;
            let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_36.clone()).map(|_| V::Null)?;
        } else if truthy(&{ let t = { let t = { let t = V::Bool(strict_eq(&v_key.clone(), &s("maxLength"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key.clone(), &s("maxItems"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key.clone(), &s("maximum"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key.clone(), &s("exclusiveMaximum"))) } }) {
            v_port_37 = adapters::port("immutable.get", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, v_key.clone()], "tmpSchema.get")?;
            v_r_38 = p_ValidatorPlugin_findMin(&[], &[v_port_37.clone(), v_value.clone()])?;
            v_port_39 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, v_key.clone(), v_r_38.clone()], "tmpSchema.set")?;
            let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_39.clone()).map(|_| V::Null)?;
        } else if truthy(&V::Bool(strict_eq(&v_key.clone(), &s("multipleOf")))) {
            v_port_40 = adapters::port("immutable.get", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("multipleOf")], "tmpSchema.get")?;
            v_baseMultipleOf = v_port_40.clone();
            if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_baseMultipleOf.clone()), &s("number"))); if truthy(&t) { V::Bool(strict_eq(&type_of(&v_value.clone()), &s("number"))) } else { t } }) {
                v_r_41 = traced("ValidatorPlugin_findLeastCommonMultiple", &[].into_iter().chain(spread(&arr(vec![v_baseMultipleOf.clone(), v_value.clone()]))).collect::<Vec<V>>(), p_ValidatorPlugin_findLeastCommonMultiple)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_41.clone()), &s("error")))) {
                    return Ok(v_r_41.clone());
                } else {
                    v_port_42 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("multipleOf"), v_r_41.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_42.clone()).map(|_| V::Null)?;
                }
            } else {
                v_port_43 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("multipleOf"), v_value.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_43.clone()).map(|_| V::Null)?;
            }
        } else if truthy(&V::Bool(strict_eq(&v_key.clone(), &s("uniqueItems")))) {
            v_port_44 = adapters::port("immutable.get", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("uniqueItems"), V::Bool(false)], "tmpSchema.get")?;
            v_port_45 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("uniqueItems"), (if truthy(&V::Bool(truthy(&v_port_44.clone()))) { v_port_44.clone() } else { v_value.clone() })], "tmpSchema.set")?;
            let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_45.clone()).map(|_| V::Null)?;
        } else if truthy(&V::Bool(strict_eq(&v_key.clone(), &s("properties")))) {
            v_port_46 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
            v_port_47 = adapters::port("immutable.get", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("properties"), v_port_46.clone()], "tmpSchema.get")?;
            v_baseProperties = v_port_47.clone();
            v_appliedProperties = v_value.clone();
            let _ = put(&v_scope_2.clone(), &s("newProperties"), v_baseProperties.clone()).map(|_| V::Null)?;
            v_port_48 = adapters::port("immutable.forEach", &[v_appliedProperties.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_64, vec![v_scope_2.clone()], "")], "appliedProperties.forEach")?;
            v_port_49 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("properties"), member(&v_scope_2.clone(), &s("newProperties"))?], "tmpSchema.set")?;
            let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_49.clone()).map(|_| V::Null)?;
        } else if truthy(&V::Bool(strict_eq(&v_key.clone(), &s("patternProperties")))) {
            v_port_50 = adapters::port("immutable.OrderedMap", &[], "OrderedMap")?;
            v_port_51 = adapters::port("immutable.get", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("patternProperties"), v_port_50.clone()], "tmpSchema.get")?;
            v_basePatterns = v_port_51.clone();
            v_appliedPatterns = v_value.clone();
            let _ = put(&v_scope_2.clone(), &s("newPatterns"), v_basePatterns.clone()).map(|_| V::Null)?;
            v_port_52 = adapters::port("immutable.forEach", &[v_appliedPatterns.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_65, vec![v_scope_2.clone()], "")], "appliedPatterns.forEach")?;
            v_port_53 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("patternProperties"), member(&v_scope_2.clone(), &s("newPatterns"))?], "tmpSchema.set")?;
            let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_53.clone()).map(|_| V::Null)?;
        } else if truthy(&{ let t = V::Bool(strict_eq(&v_key.clone(), &s("items"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key.clone(), &s("prefixItems"))) } }) {
            v_port_54 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
            v_t_56 = v_port_54.clone();
            if truthy(&V::Bool(truthy(&v_t_56.clone()))) {
                v_port_55 = adapters::port("immutable.every", &[v_value.clone(), declared_value(export_value(p_CommonTypings_isSomeSchema, "isSomeSchema", "CommonTypings_isSomeSchema"), p_CommonTypings_isSomeSchema as ProcFn)], "value.every")?;
                v_t_56 = v_port_55.clone();
            }
            v_isTuple = v_t_56.clone();
            v_port_57 = adapters::port("immutable.get", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, v_key.clone()], "tmpSchema.get")?;
            v_base = v_port_57.clone();
            v_t_59 = v_isTuple.clone();
            if truthy(&V::Bool(truthy(&v_t_59.clone()))) {
                v_port_58 = adapters::port("immutable.List.isList", &[v_base.clone()], "List.isList")?;
                v_t_59 = v_port_58.clone();
            }
            if truthy(&V::Bool(truthy(&v_t_59.clone()))) {
                v_port_60 = adapters::port("immutable.map", &[v_base.clone(), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_66, vec![v_value.clone()], "")], "base.map")?;
                v_merged = v_port_60.clone();
                v_port_61 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, v_key.clone(), v_merged.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_61.clone()).map(|_| V::Null)?;
            } else {
                v_port_62 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
                v_t_64 = v_port_62.clone();
                if truthy(&V::Bool(truthy(&v_t_64.clone()))) {
                    v_port_63 = adapters::port("immutable.Map.isMap", &[v_base.clone()], "Map.isMap")?;
                    v_t_64 = v_port_63.clone();
                }
                if truthy(&V::Bool(truthy(&v_t_64.clone()))) {
                    v_port_65 = adapters::port("immutable.List", &[arr(vec![v_base.clone(), v_value.clone()])], "List")?;
                    v_port_66 = adapters::port("immutable.OrderedMap", &[obj(vec![("allOf", v_port_65.clone())])], "OrderedMap")?;
                    v_port_67 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, v_key.clone(), v_port_66.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_67.clone()).map(|_| V::Null)?;
                } else {
                    v_port_68 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, v_key.clone(), v_value.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_68.clone()).map(|_| V::Null)?;
                }
            }
        } else if truthy(&V::Bool(strict_eq(&v_key.clone(), &s("additionalProperties")))) {
            if truthy(&V::Bool(strict_eq(&v_value.clone(), &V::Bool(false)))) {
                v_port_69 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("additionalProperties"), V::Bool(false)], "tmpSchema.set")?;
                let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_69.clone()).map(|_| V::Null)?;
            } else {
                v_port_70 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
                v_t_72 = v_port_70.clone();
                if truthy(&V::Bool(truthy(&v_t_72.clone()))) {
                    v_port_71 = adapters::port("immutable.get", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("additionalProperties")], "tmpSchema.get")?;
                    v_t_72 = V::Bool(!strict_eq(&v_port_71.clone(), &V::Bool(false)));
                }
                if truthy(&V::Bool(truthy(&v_t_72.clone()))) {
                    v_port_73 = adapters::port("immutable.get", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("additionalProperties")], "tmpSchema.get")?;
                    v_baseAddProps = v_port_73.clone();
                    v_port_74 = adapters::port("immutable.Map.isMap", &[v_baseAddProps.clone()], "Map.isMap")?;
                    if truthy(&V::Bool(truthy(&v_port_74.clone()))) {
                        v_port_75 = adapters::port("immutable.List", &[arr(vec![v_baseAddProps.clone(), v_value.clone()])], "List")?;
                        v_port_76 = adapters::port("immutable.OrderedMap", &[obj(vec![("allOf", v_port_75.clone())])], "OrderedMap")?;
                        v_port_77 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("additionalProperties"), v_port_76.clone()], "tmpSchema.set")?;
                        let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_77.clone()).map(|_| V::Null)?;
                    } else {
                        v_port_78 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("additionalProperties"), v_value.clone()], "tmpSchema.set")?;
                        let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_78.clone()).map(|_| V::Null)?;
                    }
                } else {
                    v_port_79 = adapters::port("immutable.has", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("additionalProperties")], "tmpSchema.has")?;
                    if truthy(&not(&V::Bool(truthy(&v_port_79.clone())))) {
                        v_port_80 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("additionalProperties"), v_value.clone()], "tmpSchema.set")?;
                        let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_80.clone()).map(|_| V::Null)?;
                    }
                }
            }
        } else if truthy(&V::Bool(strict_eq(&v_key.clone(), &s("const")))) {
            v_port_81 = adapters::port("immutable.has", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("const")], "tmpSchema.has")?;
            v_t_84 = v_port_81.clone();
            if truthy(&V::Bool(truthy(&v_t_84.clone()))) {
                v_port_82 = adapters::port("immutable.get", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("const")], "tmpSchema.get")?;
                v_port_83 = adapters::port("immutable.is", &[v_port_82.clone(), v_value.clone()], "is")?;
                v_t_84 = not(&V::Bool(truthy(&v_port_83.clone())));
            }
            if truthy(&V::Bool(truthy(&v_t_84.clone()))) {
                v_port_85 = adapters::port("immutable.update", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("allOf"), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_67, vec![v_value.clone()], "")], "tmpSchema.update")?;
                let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_85.clone()).map(|_| V::Null)?;
            } else {
                v_port_86 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("const"), v_value.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_86.clone()).map(|_| V::Null)?;
            }
        } else if truthy(&{ let t = { let t = { let t = { let t = { let t = { let t = { let t = V::Bool(strict_eq(&v_key.clone(), &s("allOf"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_key.clone(), &s("not"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key.clone(), &s("if"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key.clone(), &s("then"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key.clone(), &s("else"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key.clone(), &s("dependentSchemas"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key.clone(), &s("$defs"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_key.clone(), &s("definitions"))) } }) {
        } else if truthy(&V::Bool(strict_eq(&v_key.clone(), &s("anyOf")))) {
            v_port_87 = adapters::port("immutable.List", &[], "List")?;
            v_port_88 = adapters::port("immutable.get", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("anyOf"), v_port_87.clone()], "tmpSchema.get")?;
            v_baseAnyOf = v_port_88.clone();
            if truthy(&V::Bool(strict_eq(&v_key.clone(), &s("anyOf")))) {
                v_t_90 = v_value.clone();
            } else {
                v_port_89 = adapters::port("immutable.List", &[], "List")?;
                v_t_90 = v_port_89.clone();
            }
            v_appliedAnyOf = v_t_90.clone();
            if truthy(&compare("gt", &member(&v_appliedAnyOf.clone(), &s("size"))?, &n(0.0_f64))?) {
                if truthy(&compare("gt", &member(&v_baseAnyOf.clone(), &s("size"))?, &n(0.0_f64))?) {
                    v_port_91 = adapters::port("immutable.OrderedMap", &[obj(vec![("anyOf", v_baseAnyOf.clone())])], "OrderedMap")?;
                    v_port_92 = adapters::port("immutable.OrderedMap", &[obj(vec![("anyOf", v_appliedAnyOf.clone())])], "OrderedMap")?;
                    v_port_93 = adapters::port("immutable.List", &[arr(vec![v_port_91.clone(), v_port_92.clone()])], "List")?;
                    v_port_94 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("anyOf"), v_port_93.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_94.clone()).map(|_| V::Null)?;
                } else {
                    v_port_95 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("anyOf"), v_appliedAnyOf.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_95.clone()).map(|_| V::Null)?;
                }
            }
        } else if truthy(&V::Bool(strict_eq(&v_key.clone(), &s("oneOf")))) {
            v_port_96 = adapters::port("immutable.List", &[], "List")?;
            v_port_97 = adapters::port("immutable.get", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("oneOf"), v_port_96.clone()], "tmpSchema.get")?;
            v_baseOneOf = v_port_97.clone();
            if truthy(&V::Bool(strict_eq(&v_key.clone(), &s("oneOf")))) {
                v_t_99 = v_value.clone();
            } else {
                v_port_98 = adapters::port("immutable.List", &[], "List")?;
                v_t_99 = v_port_98.clone();
            }
            v_appliedOneOf = v_t_99.clone();
            if truthy(&compare("gt", &member(&v_appliedOneOf.clone(), &s("size"))?, &n(0.0_f64))?) {
                if truthy(&compare("gt", &member(&v_baseOneOf.clone(), &s("size"))?, &n(0.0_f64))?) {
                    v_port_100 = adapters::port("immutable.OrderedMap", &[obj(vec![("oneOf", v_baseOneOf.clone())])], "OrderedMap")?;
                    v_port_101 = adapters::port("immutable.OrderedMap", &[obj(vec![("oneOf", v_appliedOneOf.clone())])], "OrderedMap")?;
                    v_port_102 = adapters::port("immutable.List", &[arr(vec![v_port_100.clone(), v_port_101.clone()])], "List")?;
                    v_port_103 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("oneOf"), v_port_102.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_103.clone()).map(|_| V::Null)?;
                } else {
                    v_port_104 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, s("oneOf"), v_appliedOneOf.clone()], "tmpSchema.set")?;
                    let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_104.clone()).map(|_| V::Null)?;
                }
            }
        } else if truthy(&V::Bool(strict_eq(&v_key.clone(), &s("$ref")))) {
        } else {
            v_port_105 = adapters::port("immutable.has", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, v_key.clone()], "tmpSchema.has")?;
            v_t_108 = v_port_105.clone();
            if truthy(&V::Bool(truthy(&v_t_108.clone()))) {
                v_port_106 = adapters::port("immutable.get", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, v_key.clone()], "tmpSchema.get")?;
                v_port_107 = adapters::port("immutable.Map.isMap", &[v_port_106.clone()], "Map.isMap")?;
                v_t_108 = v_port_107.clone();
            }
            v_t_110 = v_t_108.clone();
            if truthy(&V::Bool(truthy(&v_t_110.clone()))) {
                v_port_109 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
                v_t_110 = v_port_109.clone();
            }
            if truthy(&V::Bool(truthy(&v_t_110.clone()))) {
                v_port_111 = adapters::port("immutable.get", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, v_key.clone()], "tmpSchema.get")?;
                v_port_112 = adapters::port("immutable.mergeDeep", &[v_port_111.clone(), v_value.clone()], "")?;
                v_port_113 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, v_key.clone(), v_port_112.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_113.clone()).map(|_| V::Null)?;
            } else {
                v_port_114 = adapters::port("immutable.set", &[member(&v_scope_1.clone(), &s("tmpSchema"))?, v_key.clone(), v_value.clone()], "tmpSchema.set")?;
                let _ = put(&v_scope_1.clone(), &s("tmpSchema"), v_port_114.clone()).map(|_| V::Null)?;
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
    let mut v_props = arg(args, 0);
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
    if truthy(&not(&V::Bool(truthy(&member(&v_props.clone(), &s("validate"))?)))) {
        return Ok(obj(vec![]));
    } else {
        if truthy(&{ let t = V::Bool(strict_eq(&member(&v_props.clone(), &s("storeKeys"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_props.clone(), &s("storeKeys"))?) } }) {
            v_opt_2 = V::Undef;
        } else {
            v_port_1 = adapters::port("immutable.last", &[member(&v_props.clone(), &s("storeKeys"))?], "props.storeKeys?.last")?;
            v_opt_2 = v_port_1.clone();
        }
        v_ownKey = v_opt_2.clone();
        if truthy(&{ let t = V::Bool(strict_eq(&member(&v_props.clone(), &s("storeKeys"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_props.clone(), &s("storeKeys"))?) } }) {
            v_opt_5 = V::Undef;
        } else {
            v_port_4 = adapters::port("immutable.toArray", &[member(&v_props.clone(), &s("storeKeys"))?], "props.storeKeys?.toArray")?;
            v_opt_5 = v_port_4.clone();
        }
        v_called_3 = method_call(&v_props.clone(), &s("validate"), &[member(&v_props.clone(), &s("schema"))?, member(&v_props.clone(), &s("value"))?, obj(vec![("instanceLocation", (if truthy(&V::Bool(truthy(&v_opt_5.clone()))) { v_opt_5.clone() } else { arr(vec![]) })), ("keywordLocation", arr(vec![])), ("instanceKey", v_ownKey.clone()), ("parentSchema", member(&v_props.clone(), &s("parentSchema"))?), ("resource", member(&v_props.clone(), &s("resource"))?)])], false, false, "props.validate")?;
        v_result = v_called_3.clone();
        v_t_6 = member(&v_result.clone(), &s("applied"))?;
        v_port_7 = adapters::port("js.items", &[(if truthy(&V::Bool(truthy(&v_t_6.clone()))) { v_t_6.clone() } else { arr(vec![]) })], "")?;
        v_r_8 = traced("ValidatorPlugin_mergeSchemas", &[member(&v_props.clone(), &s("schema"))?].into_iter().chain(spread(&v_port_7.clone())).collect::<Vec<V>>(), p_ValidatorPlugin_mergeSchemas)?;
        v_applicableSchema = v_r_8.clone();
        if truthy(&V::Bool(truthy(&member(&v_result.clone(), &s("valid"))?))) {
            return Ok(obj(vec![("valid", V::Bool(true)), ("schema", v_applicableSchema.clone())]));
        } else {
            v_r_9 = traced("createMap_createOrdered", &[member(&v_result.clone(), &s("errors"))?], p_createMap_createOrdered)?;
            v_errors = v_r_9.clone();
            return Ok(obj(vec![("valid", V::Bool(false)), ("errors", v_errors.clone()), ("schema", v_applicableSchema.clone())]));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getLCM (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:37#getLCM
pub fn p_ValidatorPlugin_getLCM(bound: &[V], args: &[V]) -> R {
    let mut v_a = arg(args, 0);
    let mut v_b = arg(args, 1);
    let mut v_left_2: V = V::Undef;
    let mut v_r_1: V = V::Undef;
    v_left_2 = arith("mul", &v_a.clone(), &v_b.clone())?;
    v_r_1 = p_ValidatorPlugin_getGCD(&[], &[v_a.clone(), v_b.clone()])?;
    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_1.clone()), &s("error")))) {
        return Ok(v_r_1.clone());
    } else {
        return Ok(arith("div", &v_left_2.clone(), &v_r_1.clone())?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// findMax (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:8#findMax
pub fn p_ValidatorPlugin_findMax(bound: &[V], args: &[V]) -> R {
    let mut v_currentVal = arg(args, 0);
    let mut v_newVal = arg(args, 1);
    let mut v_port_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&type_of(&v_newVal.clone()), &s("number")))) {
        if truthy(&V::Bool(strict_eq(&type_of(&v_currentVal.clone()), &s("number")))) {
            v_port_1 = adapters::port("js.Math.max", &[v_currentVal.clone(), v_newVal.clone()], "Math.max")?;
            v_t_2 = v_port_1.clone();
        } else {
            v_t_2 = v_newVal.clone();
        }
        return Ok(v_t_2.clone());
    } else {
        return Ok(v_currentVal.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// findMin (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:16#findMin
pub fn p_ValidatorPlugin_findMin(bound: &[V], args: &[V]) -> R {
    let mut v_currentVal = arg(args, 0);
    let mut v_newVal = arg(args, 1);
    let mut v_port_1: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&type_of(&v_newVal.clone()), &s("number")))) {
        if truthy(&V::Bool(strict_eq(&type_of(&v_currentVal.clone()), &s("number")))) {
            v_port_1 = adapters::port("js.Math.min", &[v_currentVal.clone(), v_newVal.clone()], "Math.min")?;
            v_t_2 = v_port_1.clone();
        } else {
            v_t_2 = v_newVal.clone();
        }
        return Ok(v_t_2.clone());
    } else {
        return Ok(v_currentVal.clone());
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
    v_port_1 = adapters::port("immutable.has", &[member(&v_scope_2.clone(), &s("newProperties"))?, v_propKey.clone()], "newProperties.has")?;
    if truthy(&V::Bool(truthy(&v_port_1.clone()))) {
        v_port_2 = adapters::port("immutable.updateIn", &[member(&v_scope_2.clone(), &s("newProperties"))?, arr(vec![v_propKey.clone(), s("allOf")]), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_64_lambda_76, vec![v_subSchema.clone()], "")], "newProperties.updateIn")?;
        let _ = put(&v_scope_2.clone(), &s("newProperties"), v_port_2.clone()).map(|_| V::Null)?;
    } else {
        v_port_3 = adapters::port("immutable.set", &[member(&v_scope_2.clone(), &s("newProperties"))?, v_propKey.clone(), v_subSchema.clone()], "newProperties.set")?;
        let _ = put(&v_scope_2.clone(), &s("newProperties"), v_port_3.clone()).map(|_| V::Null)?;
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
    v_port_1 = adapters::port("immutable.has", &[member(&v_scope_2.clone(), &s("newPatterns"))?, v_pattern.clone()], "newPatterns.has")?;
    if truthy(&V::Bool(truthy(&v_port_1.clone()))) {
        v_port_2 = adapters::port("immutable.updateIn", &[member(&v_scope_2.clone(), &s("newPatterns"))?, arr(vec![v_pattern.clone(), s("allOf")]), proc_value(p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_65_lambda_77, vec![v_subSchema.clone()], "")], "newPatterns.updateIn")?;
        let _ = put(&v_scope_2.clone(), &s("newPatterns"), v_port_2.clone()).map(|_| V::Null)?;
    } else {
        v_port_3 = adapters::port("immutable.set", &[member(&v_scope_2.clone(), &s("newPatterns"))?, v_pattern.clone(), v_subSchema.clone()], "newPatterns.set")?;
        let _ = put(&v_scope_2.clone(), &s("newPatterns"), v_port_3.clone()).map(|_| V::Null)?;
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
    if truthy(&V::Bool(truthy(&v_appliedItem.clone()))) {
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
    if truthy(&is_undefined(&v_allOf.clone())) {
        v_port_1 = adapters::port("immutable.List", &[], "List")?;
        v_allOf = v_port_1.clone();
    }
    v_port_2 = adapters::port("immutable.OrderedMap", &[obj(vec![("const", v_value.clone())])], "OrderedMap")?;
    v_port_3 = adapters::port("immutable.push", &[v_allOf.clone(), v_port_2.clone()], "allOf.push")?;
    return Ok(v_port_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getGCD (packages/json-schema/src/ValidatorPlugin/ValidatorPlugin.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/ValidatorPlugin/ValidatorPlugin.ts:33#getGCD
pub fn p_ValidatorPlugin_getGCD(bound: &[V], args: &[V]) -> R {
    let mut v_a = arg(args, 0);
    let mut v_b = arg(args, 1);
    let mut v_left_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    v_left_2 = v_b.clone();
    v_port_1 = adapters::port("js.BigInt", &[s("0")], "")?;
    if truthy(&V::Bool(strict_eq(&v_left_2.clone(), &v_port_1.clone()))) {
        v_t_4 = v_a.clone();
    } else {
        v_r_3 = p_ValidatorPlugin_getGCD(&[], &[v_b.clone(), remainder(&v_a.clone(), &v_b.clone())?])?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_3.clone()), &s("error")))) {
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
    if truthy(&is_undefined(&v_allOf.clone())) {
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
    if truthy(&is_undefined(&v_allOf.clone())) {
        v_port_1 = adapters::port("immutable.List", &[], "List")?;
        v_allOf = v_port_1.clone();
    }
    v_port_2 = adapters::port("immutable.push", &[v_allOf.clone(), v_subSchema.clone()], "allOf.push")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_DUPLICATE_ITEMS (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:7#ERROR_DUPLICATE_ITEMS (made once)
pub fn p_ArrayValidator_ERROR_DUPLICATE_ITEMS_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("ArrayValidator_ERROR_DUPLICATE_ITEMS_value"))?) {
        return Ok(property(&v_app.clone(), &s("ArrayValidator_ERROR_DUPLICATE_ITEMS_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("ArrayValidator_ERROR_DUPLICATE_ITEMS_value"), s("duplicate-items")).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("ArrayValidator_ERROR_DUPLICATE_ITEMS_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_NOT_FOUND_CONTAINS (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:8#ERROR_NOT_FOUND_CONTAINS (made once)
pub fn p_ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value"))?) {
        return Ok(property(&v_app.clone(), &s("ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value"), s("not-found-contains")).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("ArrayValidator_ERROR_NOT_FOUND_CONTAINS_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_MIN_CONTAINS (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:9#ERROR_MIN_CONTAINS (made once)
pub fn p_ArrayValidator_ERROR_MIN_CONTAINS_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("ArrayValidator_ERROR_MIN_CONTAINS_value"))?) {
        return Ok(property(&v_app.clone(), &s("ArrayValidator_ERROR_MIN_CONTAINS_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("ArrayValidator_ERROR_MIN_CONTAINS_value"), s("min-contains")).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("ArrayValidator_ERROR_MIN_CONTAINS_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_MAX_CONTAINS (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:10#ERROR_MAX_CONTAINS (made once)
pub fn p_ArrayValidator_ERROR_MAX_CONTAINS_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("ArrayValidator_ERROR_MAX_CONTAINS_value"))?) {
        return Ok(property(&v_app.clone(), &s("ArrayValidator_ERROR_MAX_CONTAINS_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("ArrayValidator_ERROR_MAX_CONTAINS_value"), s("max-contains")).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("ArrayValidator_ERROR_MAX_CONTAINS_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_ADDITIONAL_ITEMS (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:11#ERROR_ADDITIONAL_ITEMS (made once)
pub fn p_ArrayValidator_ERROR_ADDITIONAL_ITEMS_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("ArrayValidator_ERROR_ADDITIONAL_ITEMS_value"))?) {
        return Ok(property(&v_app.clone(), &s("ArrayValidator_ERROR_ADDITIONAL_ITEMS_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("ArrayValidator_ERROR_ADDITIONAL_ITEMS_value"), s("additional-items")).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("ArrayValidator_ERROR_ADDITIONAL_ITEMS_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateUniqueItems (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:52#validateUniqueItems
pub fn p_ArrayValidator_validateUniqueItems(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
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
    v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), s("uniqueItems")], "schema.get")?;
    v_uniqueItems = v_port_1.clone();
    if truthy(&not(&V::Bool(truthy(&v_uniqueItems.clone())))) {
        return Ok(V::Bool(true));
    } else {
        v_port_2 = adapters::port("immutable.value.is", &[], "")?;
        v_r_3 = p_ArrayValidator_findDuplicates(&[], &[v_value.clone(), v_port_2.clone()])?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_3.clone()), &s("error")))) {
            return Ok(v_r_3.clone());
        } else {
            v_duplicates = v_r_3.clone();
            v_t_4 = compare("gt", &length_of(&v_duplicates.clone()), &n(0.0_f64))?;
            if truthy(&{ let t = v_t_4.clone(); if truthy(&t) { V::Bool(truthy(&v_params.clone())) } else { t } }) {
                v_port_6 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
                v_r_7 = traced("toPointer_toPointer", &[concatenate(&[v_port_6.clone(), arr(vec![s("uniqueItems")])])], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_7.clone()), &s("error")))) {
                    return Ok(v_r_7.clone());
                } else {
                    v_r_8 = traced("toPointer_toPointer", &[member(&v_params.clone(), &s("instanceLocation"))?], p_toPointer_toPointer)?;
                    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_8.clone()), &s("error")))) {
                        return Ok(v_r_8.clone());
                    } else if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_duplicates.clone()), &s("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_duplicates.clone(), &s("map"))?), &s("function")))) } else { t } }) {
                        v_port_11 = adapters::port("js.new.TypeError", &[s("duplicates.map is not a function")], "duplicates.map")?;
                        return Err(v_port_11.clone());
                    } else {
                        v_acc_10 = arr(vec![]);
                        v_i_9 = n(1.0_f64);
                        while truthy(&compare("le", &v_i_9.clone(), &count(&coalesce(&v_duplicates.clone(), &arr(vec![])))?)?) {
                            v_d = at(&v_duplicates.clone(), &v_i_9.clone())?;
                            v_acc_10 = append(&v_acc_10.clone(), &[obj(vec![("value", member(&v_d.clone(), &s("value"))?), ("indexes", member(&v_d.clone(), &s("indexes"))?)])])?;
                            v_i_9 = add(&v_i_9.clone(), &n(1.0_f64))?;
                        }
                        v_called_5 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[obj(vec![("error", s("duplicate-items")), ("keywordLocation", v_r_7.clone()), ("instanceLocation", v_r_8.clone()), ("context", obj(vec![("duplicates", v_acc_10.clone())]))])], false, false, "params.output.addError")?;
                    }
                }
            }
            return Ok(V::Bool(strict_eq(&length_of(&v_duplicates.clone()), &n(0.0_f64))));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateItemsAgainstSchema (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:86#validateItemsAgainstSchema
pub fn p_ArrayValidator_validateItemsAgainstSchema(bound: &[V], args: &[V]) -> R {
    let mut v_itemsToValidate = arg(args, 0);
    let mut v_schemaToValidate = arg(args, 1);
    let mut v_params = arg(args, 2);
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
    v_port_1 = adapters::port("js.iterator", &[v_itemsToValidate.clone()], "itemsToValidate")?;
    while truthy(&V::Bool(true)) {
        v_port_2 = adapters::port("js.next", &[v_port_1.clone()], "")?;
        if truthy(&member(&v_port_2.clone(), &s("done"))?) {
        } else {
            v_val = member(&v_port_2.clone(), &s("value"))?;
            v_port_4 = adapters::port("js.items", &[member(&v_params.clone(), &s("instanceLocation"))?], "params.instanceLocation")?;
            v_made_5 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
            v_called_3 = method_call(&v_params.clone(), &s("validate"), &[v_schemaToValidate.clone(), v_val.clone(), merge_maps(&arr(vec![v_params.clone(), obj(vec![("instanceLocation", concatenate(&[v_port_4.clone(), arr(vec![v_i.clone()])])), ("instanceKey", v_i.clone()), ("output", v_made_5.clone()), ("context", obj(vec![]))])]))?], false, false, "params.validate")?;
            v_result = v_called_3.clone();
            if truthy(&V::Bool(truthy(&member(&v_result.clone(), &s("valid"))?))) {
                v_found = increment(&to_numeric(&v_found.clone())?)?;
            }
            v_i = increment(&to_numeric(&v_i.clone())?)?;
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
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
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
    v_r_1 = p_ArrayValidator_normalizeArraySchema(&[], &[v_schema.clone()])?;
    v_check_2 = destructure(&v_r_1.clone(), &s("prefixItems"), &V::Null)?;
    v_part_3 = member(&v_r_1.clone(), &s("prefixItems"))?;
    v_prefixItems = v_part_3.clone();
    v_part_4 = member(&v_r_1.clone(), &s("items"))?;
    v_items = v_part_4.clone();
    v_part_5 = member(&v_r_1.clone(), &s("additionalItemsAllowed"))?;
    v_additionalItemsAllowed = v_part_5.clone();
    v_t_6 = (if truthy(&{ let t = V::Bool(strict_eq(&v_prefixItems.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_prefixItems.clone()) } }) { V::Undef } else { member(&v_prefixItems.clone(), &s("size"))? });
    v_prefixItemsCount = (if truthy(&V::Bool(truthy(&v_t_6.clone()))) { v_t_6.clone() } else { n(0.0_f64) });
    v_i = n(0.0_f64);
    v_port_7 = adapters::port("js.iterator", &[v_value.clone()], "value")?;
    while truthy(&V::Bool(true)) {
        v_port_8 = adapters::port("js.next", &[v_port_7.clone()], "")?;
        if truthy(&member(&v_port_8.clone(), &s("done"))?) {
        } else {
            v_val = member(&v_port_8.clone(), &s("value"))?;
            v_itemSchema = V::Undef;
            v_keyword = V::Undef;
            if truthy(&compare("lt", &v_i.clone(), &v_prefixItemsCount.clone())?) {
                v_port_9 = adapters::port("immutable.get", &[v_prefixItems.clone(), v_i.clone()], "")?;
                v_itemSchema = v_port_9.clone();
                v_port_10 = adapters::port("immutable.has", &[v_schema.clone(), s("prefixItems")], "schema.has")?;
                v_keyword = (if truthy(&V::Bool(truthy(&v_port_10.clone()))) { s("prefixItems") } else { s("items") });
                if truthy(&V::Bool(truthy(&v_itemSchema.clone()))) {
                    if truthy(&{ let t = V::Bool(strict_eq(&v_prefixItems.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_prefixItems.clone()) } }) {
                        v_opt_19 = V::Undef;
                    } else {
                        v_port_18 = adapters::port("immutable.has", &[v_prefixItems.clone(), v_i.clone()], "prefixItems?.has")?;
                        v_opt_19 = v_port_18.clone();
                    }
                    if truthy(&V::Bool(truthy(&v_opt_19.clone()))) {
                        v_port_20 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
                        v_t_22 = concatenate(&[v_port_20.clone(), arr(vec![v_keyword.clone(), v_i.clone()])]);
                    } else {
                        v_port_21 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
                        v_t_22 = concatenate(&[v_port_21.clone(), arr(vec![v_keyword.clone()])]);
                    }
                    v_port_23 = adapters::port("js.items", &[member(&v_params.clone(), &s("instanceLocation"))?], "params.instanceLocation")?;
                    v_called_17 = method_call(&v_params.clone(), &s("validate"), &[v_itemSchema.clone(), v_val.clone(), merge_maps(&arr(vec![v_params.clone(), obj(vec![("keywordLocation", v_t_22.clone()), ("instanceLocation", concatenate(&[v_port_23.clone(), arr(vec![v_i.clone()])])), ("instanceKey", v_i.clone())])]))?], false, false, "params.validate")?;
                }
                v_i = increment(&to_numeric(&v_i.clone())?)?;
                continue;
            }
            if truthy(&not(&V::Bool(truthy(&v_additionalItemsAllowed.clone())))) {
                v_port_12 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
                v_port_13 = adapters::port("immutable.get", &[v_schema.clone(), s("items")], "schema.get")?;
                v_r_14 = traced("toPointer_toPointer", &[concatenate(&[v_port_12.clone(), arr(vec![(if truthy(&V::Bool(strict_eq(&v_port_13.clone(), &V::Bool(false)))) { s("items") } else { s("additionalItems") })])])], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_14.clone()), &s("error")))) {
                } else {
                    v_port_15 = adapters::port("js.items", &[member(&v_params.clone(), &s("instanceLocation"))?], "params.instanceLocation")?;
                    v_r_16 = traced("toPointer_toPointer", &[concatenate(&[v_port_15.clone(), arr(vec![v_i.clone()])])], p_toPointer_toPointer)?;
                    if truthy(&V::Bool(strict_eq(&kind_of(&v_r_16.clone()), &s("error")))) {
                    } else {
                        v_called_11 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[obj(vec![("error", s("additional-items")), ("keywordLocation", v_r_14.clone()), ("instanceLocation", v_r_16.clone())])], false, false, "params.output.addError")?;
                        v_i = increment(&to_numeric(&v_i.clone())?)?;
                        continue;
                    }
                    return Ok(v_r_16.clone());
                }
                return Ok(v_r_14.clone());
            }
            v_itemSchema = v_items.clone();
            v_keyword = s("items");
            if truthy(&V::Bool(truthy(&v_itemSchema.clone()))) {
                if truthy(&{ let t = V::Bool(strict_eq(&v_prefixItems.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_prefixItems.clone()) } }) {
                    v_opt_19 = V::Undef;
                } else {
                    v_port_18 = adapters::port("immutable.has", &[v_prefixItems.clone(), v_i.clone()], "prefixItems?.has")?;
                    v_opt_19 = v_port_18.clone();
                }
                if truthy(&V::Bool(truthy(&v_opt_19.clone()))) {
                    v_port_20 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
                    v_t_22 = concatenate(&[v_port_20.clone(), arr(vec![v_keyword.clone(), v_i.clone()])]);
                } else {
                    v_port_21 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
                    v_t_22 = concatenate(&[v_port_21.clone(), arr(vec![v_keyword.clone()])]);
                }
                v_port_23 = adapters::port("js.items", &[member(&v_params.clone(), &s("instanceLocation"))?], "params.instanceLocation")?;
                v_called_17 = method_call(&v_params.clone(), &s("validate"), &[v_itemSchema.clone(), v_val.clone(), merge_maps(&arr(vec![v_params.clone(), obj(vec![("keywordLocation", v_t_22.clone()), ("instanceLocation", concatenate(&[v_port_23.clone(), arr(vec![v_i.clone()])])), ("instanceKey", v_i.clone())])]))?], false, false, "params.validate")?;
            }
            v_i = increment(&to_numeric(&v_i.clone())?)?;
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
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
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
    v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), s("contains")], "schema.get")?;
    v_containsSchema = v_port_1.clone();
    if truthy(&{ let t = not(&V::Bool(strict_eq(&type_of(&v_containsSchema.clone()), &s("object")))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_containsSchema.clone(), &V::Null)) } }) {
        return Ok(V::Undef);
    } else {
        v_port_2 = adapters::port("immutable.get", &[v_schema.clone(), s("minContains")], "schema.get")?;
        v_minContains = (if truthy(&{ let t = V::Bool(strict_eq(&v_port_2.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_port_2.clone()) } }) { n(1.0_f64) } else { v_port_2.clone() });
        v_port_3 = adapters::port("immutable.get", &[v_schema.clone(), s("maxContains")], "schema.get")?;
        v_maxContains = v_port_3.clone();
        v_r_4 = traced("ArrayValidator_validateItemsAgainstSchema", &[v_value.clone(), v_containsSchema.clone(), v_params.clone()], p_ArrayValidator_validateItemsAgainstSchema)?;
        v_check_5 = destructure(&v_r_4.clone(), &s("found"), &V::Null)?;
        v_part_6 = member(&v_r_4.clone(), &s("found"))?;
        v_found = v_part_6.clone();
        if truthy(&compare("lt", &v_found.clone(), &v_minContains.clone())?) {
            v_t_8 = V::Bool(strict_eq(&v_minContains.clone(), &n(1.0_f64)));
            if truthy(&v_t_8.clone()) {
                v_port_7 = adapters::port("immutable.has", &[v_schema.clone(), s("minContains")], "schema.has")?;
                v_t_8 = not(&V::Bool(truthy(&v_port_7.clone())));
            }
            v_isDefaultMinContains = v_t_8.clone();
            v_port_10 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
            v_r_11 = traced("toPointer_toPointer", &[concatenate(&[v_port_10.clone(), arr(vec![(if truthy(&V::Bool(truthy(&v_isDefaultMinContains.clone()))) { s("contains") } else { s("minContains") })])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_11.clone()), &s("error")))) {
                return Ok(v_r_11.clone());
            } else {
                v_r_12 = traced("toPointer_toPointer", &[member(&v_params.clone(), &s("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_12.clone()), &s("error")))) {
                    return Ok(v_r_12.clone());
                } else {
                    v_called_9 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[obj(vec![("error", (if truthy(&V::Bool(truthy(&v_isDefaultMinContains.clone()))) { s("not-found-contains") } else { s("min-contains") })), ("keywordLocation", v_r_11.clone()), ("instanceLocation", v_r_12.clone()), ("context", obj(vec![("minContains", v_minContains.clone()), ("found", v_found.clone())]))])], false, false, "params.output.addError")?;
                }
            }
        }
        if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_maxContains.clone()), &s("number"))); if truthy(&t) { compare("gt", &v_found.clone(), &v_maxContains.clone())? } else { t } }) {
            v_port_14 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
            v_r_15 = traced("toPointer_toPointer", &[concatenate(&[v_port_14.clone(), arr(vec![s("maxContains")])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_15.clone()), &s("error")))) {
                return Ok(v_r_15.clone());
            } else {
                v_r_16 = traced("toPointer_toPointer", &[member(&v_params.clone(), &s("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_16.clone()), &s("error")))) {
                    return Ok(v_r_16.clone());
                } else {
                    v_called_13 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[obj(vec![("error", s("max-contains")), ("keywordLocation", v_r_15.clone()), ("instanceLocation", v_r_16.clone()), ("context", obj(vec![("maxContains", v_maxContains.clone()), ("found", v_found.clone())]))])], false, false, "params.output.addError")?;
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
    if truthy(&has_own(&v_app.clone(), &s("ArrayValidator_arrayItemsValidator_value"))?) {
        return Ok(property(&v_app.clone(), &s("ArrayValidator_arrayItemsValidator_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("ArrayValidator_arrayItemsValidator_value"), obj(vec![("id", s("arrayItems")), ("types", arr(vec![s("array")])), ("validate", export_value(p_ArrayValidator_arrayItemsValidator_value_lambda_28, "validate", "ArrayValidator_arrayItemsValidator_value_lambda_28"))])).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("ArrayValidator_arrayItemsValidator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// arrayContainsValidator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:283#arrayContainsValidator (made once)
pub fn p_ArrayValidator_arrayContainsValidator_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("ArrayValidator_arrayContainsValidator_value"))?) {
        return Ok(property(&v_app.clone(), &s("ArrayValidator_arrayContainsValidator_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("ArrayValidator_arrayContainsValidator_value"), obj(vec![("id", s("arrayContains")), ("types", arr(vec![s("array")])), ("validate", export_value(p_ArrayValidator_arrayContainsValidator_value_lambda_29, "validate", "ArrayValidator_arrayContainsValidator_value_lambda_29"))])).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("ArrayValidator_arrayContainsValidator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// arrayUniqueValidator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:295#arrayUniqueValidator (made once)
pub fn p_ArrayValidator_arrayUniqueValidator_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("ArrayValidator_arrayUniqueValidator_value"))?) {
        return Ok(property(&v_app.clone(), &s("ArrayValidator_arrayUniqueValidator_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("ArrayValidator_arrayUniqueValidator_value"), obj(vec![("id", s("arrayUnique")), ("types", arr(vec![s("array")])), ("validate", export_value(p_ArrayValidator_arrayUniqueValidator_value_lambda_30, "validate", "ArrayValidator_arrayUniqueValidator_value_lambda_30"))])).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("ArrayValidator_arrayUniqueValidator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// findDuplicates (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:18#findDuplicates
pub fn p_ArrayValidator_findDuplicates(bound: &[V], args: &[V]) -> R {
    let mut v_arr = arg(args, 0);
    let mut v_isEqual = arg(args, 1);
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
    v_arrInterop = (if truthy(&V::Bool(strict_eq(&kind_of(&v_arr.clone()), &s("list")))) { obj(vec![("size", length_of(&v_arr.clone())), ("get", proc_value(p_ArrayValidator_findDuplicates_lambda_68, vec![v_arr.clone()], "get"))]) } else { v_arr.clone() });
    v_seen = arr(vec![]);
    v_i_2 = n(0.0_f64);
    while truthy(&V::Bool(true)) {
        if truthy(&not(&compare("lt", &v_i_2.clone(), &member(&v_arrInterop.clone(), &s("size"))?)?)) {
        } else {
            v_port_3 = adapters::port("immutable.get", &[v_arrInterop.clone(), v_i_2.clone()], "arrInterop.get")?;
            v_val = v_port_3.clone();
            if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_seen.clone()), &s("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_seen.clone(), &s("find"))?), &s("function")))) } else { t } }) {
            } else {
                v_acc_5 = V::Null;
                v_i_4 = n(1.0_f64);
                while truthy(&compare("le", &v_i_4.clone(), &count(&coalesce(&v_seen.clone(), &arr(vec![])))?)?) {
                    v_entry = at(&v_seen.clone(), &v_i_4.clone())?;
                    v_called_7 = call_text(&v_isEqual.clone(), &[member(&v_entry.clone(), &s("value"))?, v_val.clone()], "isEqual")?;
                    if truthy(&V::Bool(truthy(&v_called_7.clone()))) {
                        v_acc_5 = v_entry.clone();
                    } else {
                        v_i_4 = add(&v_i_4.clone(), &n(1.0_f64))?;
                        continue;
                    }
                    break;
                }
                v_existing = v_acc_5.clone();
                if truthy(&V::Bool(truthy(&v_existing.clone()))) {
                    v_port_8 = adapters::port("immutable.push", &[member(&v_existing.clone(), &s("indexes"))?, v_i_2.clone()], "existing.indexes.push")?;
                } else {
                    v_called_9 = method_call(&v_seen.clone(), &s("push"), &[obj(vec![("value", v_val.clone()), ("indexes", arr(vec![v_i_2.clone()]))])], false, false, "seen.push")?;
                }
                v_i_2 = increment(&to_numeric(&v_i_2.clone())?)?;
                continue;
            }
            v_port_6 = adapters::port("js.new.TypeError", &[s("seen.find is not a function")], "seen.find")?;
            return Err(v_port_6.clone());
        }
        break;
    }
    if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_seen.clone()), &s("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_seen.clone(), &s("filter"))?), &s("function")))) } else { t } }) {
        v_port_12 = adapters::port("js.new.TypeError", &[s("seen.filter is not a function")], "seen.filter")?;
        return Err(v_port_12.clone());
    } else {
        v_acc_11 = arr(vec![]);
        v_i_10 = n(1.0_f64);
        while truthy(&compare("le", &v_i_10.clone(), &count(&coalesce(&v_seen.clone(), &arr(vec![])))?)?) {
            v_entry = at(&v_seen.clone(), &v_i_10.clone())?;
            if truthy(&compare("gt", &member(&member(&v_entry.clone(), &s("indexes"))?, &s("length"))?, &n(1.0_f64))?) {
                v_acc_11 = append(&v_acc_11.clone(), &[v_entry.clone()])?;
            }
            v_i_10 = add(&v_i_10.clone(), &n(1.0_f64))?;
        }
        return Ok(v_acc_11.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// normalizeArraySchema (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:120#normalizeArraySchema
pub fn p_ArrayValidator_normalizeArraySchema(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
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
    v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), s("items")], "schema.get")?;
    v_itemsTmp = v_port_1.clone();
    v_port_2 = adapters::port("immutable.get", &[v_schema.clone(), s("prefixItems")], "schema.get")?;
    v_prefixItemsTmp = v_port_2.clone();
    v_port_3 = adapters::port("immutable.get", &[v_schema.clone(), s("additionalItems")], "schema.get")?;
    v_additionalItemsTmp = v_port_3.clone();
    v_prefixItems = V::Undef;
    v_items = V::Undef;
    v_additionalItemsAllowed = V::Bool(true);
    v_t_5 = not(&is_undefined(&v_prefixItemsTmp.clone()));
    if truthy(&v_t_5.clone()) {
        v_port_4 = adapters::port("immutable.List.isList", &[v_prefixItemsTmp.clone()], "List.isList")?;
        v_t_5 = v_port_4.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_5.clone()))) {
        v_prefixItems = v_prefixItemsTmp.clone();
        if truthy(&V::Bool(strict_eq(&v_itemsTmp.clone(), &V::Bool(false)))) {
            v_additionalItemsAllowed = V::Bool(false);
        } else if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_itemsTmp.clone()), &s("object"))); if truthy(&t) { V::Bool(!strict_eq(&v_itemsTmp.clone(), &V::Null)) } else { t } }) {
            v_items = v_itemsTmp.clone();
        }
    } else {
        v_port_6 = adapters::port("immutable.List.isList", &[v_itemsTmp.clone()], "List.isList")?;
        if truthy(&V::Bool(truthy(&v_port_6.clone()))) {
            v_prefixItems = v_itemsTmp.clone();
            if truthy(&V::Bool(strict_eq(&v_additionalItemsTmp.clone(), &V::Bool(false)))) {
                v_additionalItemsAllowed = V::Bool(false);
            } else if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_additionalItemsTmp.clone()), &s("object"))); if truthy(&t) { V::Bool(!strict_eq(&v_additionalItemsTmp.clone(), &V::Null)) } else { t } }) {
                v_items = v_additionalItemsTmp.clone();
            }
        } else if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_itemsTmp.clone()), &s("object"))); if truthy(&t) { V::Bool(!strict_eq(&v_itemsTmp.clone(), &V::Null)) } else { t } }) {
            v_items = v_itemsTmp.clone();
        } else if truthy(&V::Bool(strict_eq(&v_itemsTmp.clone(), &V::Bool(false)))) {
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
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
    if truthy(&not(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_port_1.clone()))) { v_port_1.clone() } else { V::Bool(strict_eq(&kind_of(&v_value.clone()), &s("list"))) }))))) {
        return Ok(V::Undef);
    } else {
        if truthy(&V::Bool(truthy(&member(&v_params.clone(), &s("recursive"))?))) {
            v_r_2 = traced("ArrayValidator_validateItems", &[v_schema.clone(), v_value.clone(), v_params.clone()], p_ArrayValidator_validateItems)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_2.clone()), &s("error")))) {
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
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.some", &[arr(vec![s("contains"), s("minContains"), s("maxContains")]), proc_value(p_ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_69, vec![v_schema.clone()], "")], "")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1.clone())))) {
        return Ok(V::Undef);
    } else {
        v_r_2 = traced("ArrayValidator_validateContains", &[v_schema.clone(), v_value.clone(), v_params.clone()], p_ArrayValidator_validateContains)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_2.clone()), &s("error")))) {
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
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_port_1 = adapters::port("immutable.has", &[v_schema.clone(), s("uniqueItems")], "schema.has")?;
    if truthy(&not(&V::Bool(truthy(&v_port_1.clone())))) {
        return Ok(V::Undef);
    } else {
        v_r_2 = traced("ArrayValidator_validateUniqueItems", &[v_schema.clone(), v_value.clone(), v_params.clone()], p_ArrayValidator_validateUniqueItems)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_2.clone()), &s("error")))) {
            return Ok(v_r_2.clone());
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ArrayValidator_findDuplicates_lambda_68 (packages/json-schema/src/Validators/ArrayValidator/ArrayValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ArrayValidator/ArrayValidator.ts:26#ArrayValidator_findDuplicates_lambda_68
pub fn p_ArrayValidator_findDuplicates_lambda_68(bound: &[V], args: &[V]) -> R {
    let mut v_i = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_arr = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    return Ok(member(&v_arr.clone(), &v_i.clone())?);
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

/// ERROR_EMAIL_INVALID (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/EmailValidator/EmailValidator.ts:3#ERROR_EMAIL_INVALID (made once)
pub fn p_EmailValidator_ERROR_EMAIL_INVALID_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("EmailValidator_ERROR_EMAIL_INVALID_value"))?) {
        return Ok(property(&v_app.clone(), &s("EmailValidator_ERROR_EMAIL_INVALID_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("EmailValidator_ERROR_EMAIL_INVALID_value"), s("email-invalid")).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("EmailValidator_ERROR_EMAIL_INVALID_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateEmail (packages/json-schema/src/Validators/EmailValidator/EmailValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/EmailValidator/EmailValidator.ts:5#validateEmail
pub fn p_EmailValidator_validateEmail(bound: &[V], args: &[V]) -> R {
    let mut v_value = arg(args, 0);
    let mut v_t_3: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_t_3 = V::Bool(strict_eq(&type_of(&v_value.clone()), &s("string")));
    if truthy(&v_t_3.clone()) {
        v_port_1 = adapters::port("js.new.RegExp", &[s("^(([^<>()[\\]\\\\.,;:\\s@\"]+(\\.[^<>()[\\]\\\\.,;:\\s@\"]+)*)|(\".+\"))@((\\[[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}])|(([a-zA-Z\\-0-9]+\\.)+[a-zA-Z]{2,}))$"), s("")], "")?;
        v_port_2 = adapters::port("js.test", &[v_port_1.clone(), v_value.clone()], "")?;
        v_t_3 = not(&V::Bool(truthy(&v_port_2.clone())));
    }
    if truthy(&V::Bool(truthy(&v_t_3.clone()))) {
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
    if truthy(&has_own(&v_app.clone(), &s("EmailValidator_emailValidator_value"))?) {
        return Ok(property(&v_app.clone(), &s("EmailValidator_emailValidator_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("EmailValidator_emailValidator_value"), obj(vec![("id", s("format:email")), ("types", arr(vec![s("string")])), ("validate", export_value(p_EmailValidator_emailValidator_value_lambda_31, "validate", "EmailValidator_emailValidator_value_lambda_31"))])).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("EmailValidator_emailValidator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// EmailValidator_emailValidator_value_lambda_31 (packages/json-schema/src/Validators/EmailValidator/EmailValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/EmailValidator/EmailValidator.ts:22#EmailValidator_emailValidator_value_lambda_31
pub fn p_EmailValidator_emailValidator_value_lambda_31(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
    let mut v_called_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    v_called_1 = method_call(&v_schema.clone(), &s("get"), &[s("format")], false, false, "schema.get")?;
    if truthy(&V::Bool(!strict_eq(&v_called_1.clone(), &s("email")))) {
        return Ok(V::Undef);
    } else {
        v_r_2 = traced("EmailValidator_validateEmail", &[v_value.clone()], p_EmailValidator_validateEmail)?;
        if truthy(&not(&V::Bool(truthy(&v_r_2.clone())))) {
            v_port_4 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
            v_r_5 = traced("toPointer_toPointer", &[concatenate(&[v_port_4.clone(), arr(vec![s("format")])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_5.clone()), &s("error")))) {
                return Ok(v_r_5.clone());
            } else {
                v_r_6 = traced("toPointer_toPointer", &[member(&v_params.clone(), &s("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_6.clone()), &s("error")))) {
                    return Ok(v_r_6.clone());
                } else {
                    v_called_3 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[obj(vec![("error", s("email-invalid")), ("keywordLocation", v_r_5.clone()), ("instanceLocation", v_r_6.clone())])], false, false, "params.output.addError")?;
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_MIN_LENGTH (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MinMaxValidator/MinMaxValidatorErrorCodes.ts:1#ERROR_MIN_LENGTH (made once)
pub fn p_MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value"))?) {
        return Ok(property(&v_app.clone(), &s("MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value"), s("min-length")).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_MAX_LENGTH (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MinMaxValidator/MinMaxValidatorErrorCodes.ts:2#ERROR_MAX_LENGTH (made once)
pub fn p_MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value"))?) {
        return Ok(property(&v_app.clone(), &s("MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value"), s("max-length")).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateMinMaxArray (packages/json-schema/src/Validators/MinMaxValidator/MinMaxValidatorArray.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MinMaxValidator/MinMaxValidatorArray.ts:6#validateMinMaxArray
pub fn p_MinMaxValidatorArray_validateMinMaxArray(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_output = arg(args, 2);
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
    if truthy(&is_undefined(&v_value.clone())) {
        return Ok(V::Undef);
    } else {
        v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), s("minItems")], "schema.get")?;
        v_minItems = v_port_1.clone();
        v_port_2 = adapters::port("immutable.get", &[v_schema.clone(), s("maxItems")], "schema.get")?;
        v_maxItems = v_port_2.clone();
        if truthy(&V::Bool(truthy(&v_minItems.clone()))) {
            v_port_3 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
            if truthy(&V::Bool(truthy(&v_port_3.clone()))) {
                v_port_4 = adapters::port("immutable.size", &[v_value.clone()], "")?;
                if truthy(&compare("lt", &v_port_4.clone(), &v_minItems.clone())?) {
                    v_called_5 = method_call(&v_output.clone(), &s("addError"), &[obj(vec![("error", s("min-length")), ("context", obj(vec![("min", v_minItems.clone())]))])], false, false, "output.addError")?;
                }
            } else if truthy(&V::Bool(strict_eq(&kind_of(&v_value.clone()), &s("list")))) {
                if truthy(&compare("lt", &length_of(&v_value.clone()), &v_minItems.clone())?) {
                    v_called_6 = method_call(&v_output.clone(), &s("addError"), &[obj(vec![("error", s("min-length")), ("context", obj(vec![("min", v_minItems.clone())]))])], false, false, "output.addError")?;
                }
            }
        }
        if truthy(&V::Bool(truthy(&v_maxItems.clone()))) {
            v_port_7 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
            if truthy(&V::Bool(truthy(&v_port_7.clone()))) {
                v_port_8 = adapters::port("immutable.size", &[v_value.clone()], "")?;
                if truthy(&compare("gt", &v_port_8.clone(), &v_maxItems.clone())?) {
                    v_called_9 = method_call(&v_output.clone(), &s("addError"), &[obj(vec![("error", s("max-length")), ("context", obj(vec![("max", v_maxItems.clone())]))])], false, false, "output.addError")?;
                }
            } else if truthy(&V::Bool(strict_eq(&kind_of(&v_value.clone()), &s("list")))) {
                if truthy(&compare("gt", &length_of(&v_value.clone()), &v_maxItems.clone())?) {
                    v_called_10 = method_call(&v_output.clone(), &s("addError"), &[obj(vec![("error", s("max-length")), ("context", obj(vec![("max", v_maxItems.clone())]))])], false, false, "output.addError")?;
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
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_output = arg(args, 2);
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
    if truthy(&is_undefined(&v_value.clone())) {
        return Ok(V::Undef);
    } else {
        v_called_1 = method_call(&v_schema.clone(), &s("get"), &[s("minimum")], false, false, "schema.get")?;
        v_minimum = v_called_1.clone();
        v_called_2 = method_call(&v_schema.clone(), &s("get"), &[s("exclusiveMinimum")], false, false, "schema.get")?;
        v_exclusiveMinimum = v_called_2.clone();
        v_called_3 = method_call(&v_schema.clone(), &s("get"), &[s("maximum")], false, false, "schema.get")?;
        v_maximum = v_called_3.clone();
        v_called_4 = method_call(&v_schema.clone(), &s("get"), &[s("exclusiveMaximum")], false, false, "schema.get")?;
        v_exclusiveMaximum = v_called_4.clone();
        if truthy(&V::Bool(strict_eq(&type_of(&v_value.clone()), &s("number")))) {
            if truthy(&V::Bool(strict_eq(&type_of(&v_minimum.clone()), &s("number")))) {
                if truthy(&V::Bool(strict_eq(&type_of(&v_exclusiveMinimum.clone()), &s("boolean")))) {
                    if truthy(&{ let t = V::Bool(truthy(&v_exclusiveMinimum.clone())); if truthy(&t) { compare("le", &v_value.clone(), &v_minimum.clone())? } else { t } }) {
                        v_called_5 = method_call(&v_output.clone(), &s("addError"), &[obj(vec![("error", s("min-length")), ("context", obj(vec![("exclMin", v_minimum.clone())]))])], false, false, "output.addError")?;
                    } else if truthy(&{ let t = not(&V::Bool(truthy(&v_exclusiveMinimum.clone()))); if truthy(&t) { compare("lt", &v_value.clone(), &v_minimum.clone())? } else { t } }) {
                        v_called_6 = method_call(&v_output.clone(), &s("addError"), &[obj(vec![("error", s("min-length")), ("context", obj(vec![("min", v_minimum.clone())]))])], false, false, "output.addError")?;
                    }
                } else if truthy(&compare("lt", &v_value.clone(), &v_minimum.clone())?) {
                    v_called_7 = method_call(&v_output.clone(), &s("addError"), &[obj(vec![("error", s("min-length")), ("context", obj(vec![("min", v_minimum.clone())]))])], false, false, "output.addError")?;
                }
            }
            if truthy(&V::Bool(strict_eq(&type_of(&v_exclusiveMinimum.clone()), &s("number")))) {
                if truthy(&compare("le", &v_value.clone(), &v_exclusiveMinimum.clone())?) {
                    v_called_8 = method_call(&v_output.clone(), &s("addError"), &[obj(vec![("error", s("min-length")), ("context", obj(vec![("exclMin", v_exclusiveMinimum.clone())]))])], false, false, "output.addError")?;
                }
            }
            if truthy(&V::Bool(strict_eq(&type_of(&v_maximum.clone()), &s("number")))) {
                if truthy(&V::Bool(strict_eq(&type_of(&v_exclusiveMaximum.clone()), &s("boolean")))) {
                    if truthy(&{ let t = V::Bool(truthy(&v_exclusiveMaximum.clone())); if truthy(&t) { compare("ge", &v_value.clone(), &v_maximum.clone())? } else { t } }) {
                        v_called_9 = method_call(&v_output.clone(), &s("addError"), &[obj(vec![("error", s("max-length")), ("context", obj(vec![("exclMax", v_maximum.clone())]))])], false, false, "output.addError")?;
                    } else if truthy(&{ let t = not(&V::Bool(truthy(&v_exclusiveMaximum.clone()))); if truthy(&t) { compare("gt", &v_value.clone(), &v_maximum.clone())? } else { t } }) {
                        v_called_10 = method_call(&v_output.clone(), &s("addError"), &[obj(vec![("error", s("max-length")), ("context", obj(vec![("max", v_maximum.clone())]))])], false, false, "output.addError")?;
                    }
                } else if truthy(&compare("gt", &v_value.clone(), &v_maximum.clone())?) {
                    v_called_11 = method_call(&v_output.clone(), &s("addError"), &[obj(vec![("error", s("max-length")), ("context", obj(vec![("max", v_maximum.clone())]))])], false, false, "output.addError")?;
                }
            }
            if truthy(&V::Bool(strict_eq(&type_of(&v_exclusiveMaximum.clone()), &s("number")))) {
                if truthy(&compare("ge", &v_value.clone(), &v_exclusiveMaximum.clone())?) {
                    v_called_12 = method_call(&v_output.clone(), &s("addError"), &[obj(vec![("error", s("max-length")), ("context", obj(vec![("exclMax", v_exclusiveMaximum.clone())]))])], false, false, "output.addError")?;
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
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_output = arg(args, 2);
    let mut v_called_1: V = V::Undef;
    let mut v_minLength: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_maxLength: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if truthy(&is_undefined(&v_value.clone())) {
        return Ok(V::Undef);
    } else {
        if truthy(&V::Bool(strict_eq(&type_of(&v_value.clone()), &s("string")))) {
            v_called_1 = method_call(&v_schema.clone(), &s("get"), &[s("minLength")], false, false, "schema.get")?;
            v_minLength = v_called_1.clone();
            v_called_2 = method_call(&v_schema.clone(), &s("get"), &[s("maxLength")], false, false, "schema.get")?;
            v_maxLength = v_called_2.clone();
            if truthy(&{ let t = V::Bool(truthy(&v_minLength.clone())); if truthy(&t) { compare("gt", &v_minLength.clone(), &n(0.0_f64))? } else { t } }) {
                if truthy(&compare("lt", &member(&v_value.clone(), &s("length"))?, &v_minLength.clone())?) {
                    v_called_3 = method_call(&v_output.clone(), &s("addError"), &[obj(vec![("error", s("min-length")), ("context", obj(vec![("min", v_minLength.clone())]))])], false, false, "output.addError")?;
                }
            }
            if truthy(&{ let t = V::Bool(truthy(&v_maxLength.clone())); if truthy(&t) { compare("gt", &v_maxLength.clone(), &n(0.0_f64))? } else { t } }) {
                if truthy(&compare("gt", &member(&v_value.clone(), &s("length"))?, &v_maxLength.clone())?) {
                    v_called_4 = method_call(&v_output.clone(), &s("addError"), &[obj(vec![("error", s("max-length")), ("context", obj(vec![("max", v_maxLength.clone())]))])], false, false, "output.addError")?;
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
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_output = arg(args, 2);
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
    if truthy(&is_undefined(&v_value.clone())) {
        return Ok(V::Undef);
    } else {
        v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), s("minProperties")], "schema.get")?;
        v_minProperties = v_port_1.clone();
        v_port_2 = adapters::port("immutable.get", &[v_schema.clone(), s("maxProperties")], "schema.get")?;
        v_maxProperties = v_port_2.clone();
        if truthy(&V::Bool(truthy(&v_minProperties.clone()))) {
            v_port_3 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
            v_t_5 = v_port_3.clone();
            if truthy(&not(&V::Bool(truthy(&v_t_5.clone())))) {
                v_port_4 = adapters::port("immutable.Record.isRecord", &[v_value.clone()], "Record.isRecord")?;
                v_t_5 = v_port_4.clone();
            }
            if truthy(&V::Bool(truthy(&v_t_5.clone()))) {
                v_port_6 = adapters::port("immutable.toSeq", &[v_value.clone()], "value.toSeq")?;
                v_port_7 = adapters::port("immutable.keySeq", &[v_port_6.clone()], "")?;
                v_port_8 = adapters::port("immutable.size", &[v_port_7.clone()], "")?;
                if truthy(&compare("lt", &(if truthy(&V::Bool(truthy(&v_port_8.clone()))) { v_port_8.clone() } else { n(0.0_f64) }), &v_minProperties.clone())?) {
                    v_called_9 = method_call(&v_output.clone(), &s("addError"), &[obj(vec![("error", s("min-length")), ("context", obj(vec![("min", v_minProperties.clone())]))])], false, false, "output.addError")?;
                }
            } else if truthy(&V::Bool(strict_eq(&type_of(&v_value.clone()), &s("object")))) {
                if truthy(&compare("lt", &length_of(&keys_of(&v_value.clone())?), &v_minProperties.clone())?) {
                    v_called_10 = method_call(&v_output.clone(), &s("addError"), &[obj(vec![("error", s("min-length")), ("context", obj(vec![("min", v_minProperties.clone())]))])], false, false, "output.addError")?;
                }
            }
        }
        if truthy(&V::Bool(truthy(&v_maxProperties.clone()))) {
            v_port_11 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
            v_t_13 = v_port_11.clone();
            if truthy(&not(&V::Bool(truthy(&v_t_13.clone())))) {
                v_port_12 = adapters::port("immutable.Record.isRecord", &[v_value.clone()], "Record.isRecord")?;
                v_t_13 = v_port_12.clone();
            }
            if truthy(&V::Bool(truthy(&v_t_13.clone()))) {
                v_port_14 = adapters::port("immutable.toSeq", &[v_value.clone()], "value.toSeq")?;
                v_port_15 = adapters::port("immutable.keySeq", &[v_port_14.clone()], "")?;
                v_port_16 = adapters::port("immutable.size", &[v_port_15.clone()], "")?;
                if truthy(&compare("gt", &(if truthy(&V::Bool(truthy(&v_port_16.clone()))) { v_port_16.clone() } else { n(0.0_f64) }), &v_maxProperties.clone())?) {
                    v_called_17 = method_call(&v_output.clone(), &s("addError"), &[obj(vec![("error", s("max-length")), ("context", obj(vec![("max", v_maxProperties.clone())]))])], false, false, "output.addError")?;
                }
            } else if truthy(&V::Bool(strict_eq(&type_of(&v_value.clone()), &s("object")))) {
                if truthy(&compare("gt", &length_of(&keys_of(&v_value.clone())?), &v_maxProperties.clone())?) {
                    v_called_18 = method_call(&v_output.clone(), &s("addError"), &[obj(vec![("error", s("max-length")), ("context", obj(vec![("max", v_maxProperties.clone())]))])], false, false, "output.addError")?;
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
    if truthy(&has_own(&v_app.clone(), &s("MultipleOfValidator_ERROR_MULTIPLE_OF_value"))?) {
        return Ok(property(&v_app.clone(), &s("MultipleOfValidator_ERROR_MULTIPLE_OF_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("MultipleOfValidator_ERROR_MULTIPLE_OF_value"), s("multiple-of")).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("MultipleOfValidator_ERROR_MULTIPLE_OF_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateMultipleOf (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MultipleOfValidator/MultipleOfValidator.ts:8#validateMultipleOf
pub fn p_MultipleOfValidator_validateMultipleOf(bound: &[V], args: &[V]) -> R {
    let mut v_multipleOf = arg(args, 0);
    let mut v_value = arg(args, 1);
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
    if truthy(&{ let t = V::Bool(strict_eq(&type_of(&v_value.clone()), &s("number"))); if truthy(&t) { V::Bool(strict_eq(&type_of(&v_multipleOf.clone()), &s("number"))) } else { t } }) {
        v_port_1 = adapters::port("js.Number.isFinite", &[v_value.clone()], "Number.isFinite")?;
        v_t_3 = not(&V::Bool(truthy(&v_port_1.clone())));
        if truthy(&not(&v_t_3.clone())) {
            v_port_2 = adapters::port("js.Number.isFinite", &[v_multipleOf.clone()], "Number.isFinite")?;
            v_t_3 = not(&V::Bool(truthy(&v_port_2.clone())));
        }
        if truthy(&{ let t = V::Bool(truthy(&v_t_3.clone())); if truthy(&t) { t } else { V::Bool(strict_eq(&v_multipleOf.clone(), &n(0.0_f64))) } }) {
            return Ok(V::Bool(false));
        } else {
            v_r_4 = p_MultipleOfValidator_getScale(&[], &[v_value.clone()])?;
            v_r_5 = p_MultipleOfValidator_getScale(&[], &[v_multipleOf.clone()])?;
            v_port_6 = adapters::port("js.Math.max", &[v_r_4.clone(), v_r_5.clone()], "Math.max")?;
            v_scale = v_port_6.clone();
            v_port_7 = adapters::port("js.Math.round", &[arith("mul", &v_value.clone(), &v_scale.clone())?], "Math.round")?;
            v_port_8 = adapters::port("js.BigInt", &[v_port_7.clone()], "BigInt")?;
            v_scaledValue = v_port_8.clone();
            v_port_9 = adapters::port("js.Math.round", &[arith("mul", &v_multipleOf.clone(), &v_scale.clone())?], "Math.round")?;
            v_port_10 = adapters::port("js.BigInt", &[v_port_9.clone()], "BigInt")?;
            v_scaledMultipleOf = v_port_10.clone();
            v_left_12 = remainder(&v_scaledValue.clone(), &v_scaledMultipleOf.clone())?;
            v_port_11 = adapters::port("js.BigInt", &[s("0")], "")?;
            return Ok(V::Bool(strict_eq(&v_left_12.clone(), &v_port_11.clone())));
        }
    } else {
        return Ok(V::Bool(true));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getScale (packages/json-schema/src/Validators/MultipleOfValidator/MultipleOfValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/MultipleOfValidator/MultipleOfValidator.ts:3#getScale
pub fn p_MultipleOfValidator_getScale(bound: &[V], args: &[V]) -> R {
    let mut v_n = arg(args, 0);
    let mut v_s: V = V::Undef;
    v_s = member(&split(&to_text(&v_n.clone())?, &s("\\."))?, &n(1.0_f64))?;
    return Ok((if truthy(&V::Bool(truthy(&v_s.clone()))) { arith("pow", &n(10.0_f64), &member(&v_s.clone(), &s("length"))?)? } else { n(1.0_f64) }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_ADDITIONAL_PROPERTIES (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:6#ERROR_ADDITIONAL_PROPERTIES (made once)
pub fn p_ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value"))?) {
        return Ok(property(&v_app.clone(), &s("ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value"), s("additional-properties")).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateObject (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:8#validateObject
pub fn p_ObjectValidator_validateObject(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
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
    v_t_6 = not(&is_undefined(&v_value.clone()));
    if truthy(&v_t_6.clone()) {
        v_t_3 = { let t = V::Bool(strict_eq(&type_of(&v_value.clone()), &s("object"))); if truthy(&t) { V::Bool(!strict_eq(&v_value.clone(), &V::Null)) } else { t } };
        if truthy(&not(&v_t_3.clone())) {
            v_port_2 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "ImmutableMap.isMap")?;
            v_t_3 = v_port_2.clone();
        }
        v_t_5 = v_t_3.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_5.clone())))) {
            v_port_4 = adapters::port("immutable.Record.isRecord", &[v_value.clone()], "Record.isRecord")?;
            v_t_5 = v_port_4.clone();
        }
        v_t_6 = v_t_5.clone();
    }
    v_t_8 = v_t_6.clone();
    if truthy(&V::Bool(truthy(&v_t_8.clone()))) {
        v_port_7 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
        v_t_8 = not(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_port_7.clone()))) { v_port_7.clone() } else { V::Bool(strict_eq(&kind_of(&v_value.clone()), &s("list"))) }))));
    }
    v_isRealObject = v_t_8.clone();
    v_port_9 = adapters::port("immutable.get", &[v_schema.clone(), s("properties")], "schema.get")?;
    v_properties = v_port_9.clone();
    v_port_10 = adapters::port("immutable.get", &[v_schema.clone(), s("additionalProperties")], "schema.get")?;
    v_t_11 = V::Bool(strict_eq(&v_port_10.clone(), &V::Bool(false)));
    v_t_12 = (if truthy(&v_t_11.clone()) { v_properties.clone() } else { v_t_11.clone() });
    if truthy(&{ let t = V::Bool(truthy(&v_t_12.clone())); if truthy(&t) { V::Bool(truthy(&v_isRealObject.clone())) } else { t } }) {
        let _ = put(&v_scope_1.clone(), &s("hasAdditional"), V::Bool(false)).map(|_| V::Null)?;
        v_port_13 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "ImmutableMap.isMap")?;
        v_t_15 = v_port_13.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_15.clone())))) {
            v_port_14 = adapters::port("immutable.Record.isRecord", &[v_value.clone()], "Record.isRecord")?;
            v_t_15 = v_port_14.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_15.clone()))) {
            v_port_16 = adapters::port("immutable.toSeq", &[v_value.clone()], "value.toSeq")?;
            v_port_17 = adapters::port("immutable.keySeq", &[v_port_16.clone()], "")?;
            v_t_18 = v_port_17.clone();
        } else {
            v_t_18 = keys_of(&v_value.clone())?;
        }
        v_valueProperties = v_t_18.clone();
        v_port_19 = adapters::port("immutable.keySeq", &[v_properties.clone()], "properties.keySeq")?;
        v_schemaProperties = v_port_19.clone();
        v_port_20 = adapters::port("immutable.forEach", &[v_valueProperties.clone(), proc_value(p_ObjectValidator_validateObject_lambda_32, vec![v_schemaProperties.clone(), v_scope_1.clone()], "")], "valueProperties.forEach")?;
        if truthy(&V::Bool(truthy(&member(&v_scope_1.clone(), &s("hasAdditional"))?))) {
            v_port_22 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
            v_r_23 = traced("toPointer_toPointer", &[concatenate(&[v_port_22.clone(), arr(vec![s("additionalProperties")])])], p_toPointer_toPointer)?;
            if truthy(&V::Bool(strict_eq(&kind_of(&v_r_23.clone()), &s("error")))) {
                return Ok(v_r_23.clone());
            } else {
                v_r_24 = traced("toPointer_toPointer", &[member(&v_params.clone(), &s("instanceLocation"))?], p_toPointer_toPointer)?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_24.clone()), &s("error")))) {
                    return Ok(v_r_24.clone());
                } else {
                    v_called_21 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[obj(vec![("error", s("additional-properties")), ("keywordLocation", v_r_23.clone()), ("instanceLocation", v_r_24.clone())])], false, false, "params.output.addError")?;
                }
            }
        }
    }
    v_port_25 = adapters::port("immutable.get", &[v_schema.clone(), s("propertyNames")], "schema.get")?;
    v_propertyNames = v_port_25.clone();
    if truthy(&{ let t = V::Bool(truthy(&v_propertyNames.clone())); if truthy(&t) { V::Bool(truthy(&v_isRealObject.clone())) } else { t } }) {
        v_port_26 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "ImmutableMap.isMap")?;
        v_t_28 = v_port_26.clone();
        if truthy(&not(&V::Bool(truthy(&v_t_28.clone())))) {
            v_port_27 = adapters::port("immutable.Record.isRecord", &[v_value.clone()], "Record.isRecord")?;
            v_t_28 = v_port_27.clone();
        }
        if truthy(&V::Bool(truthy(&v_t_28.clone()))) {
            v_port_29 = adapters::port("immutable.toSeq", &[v_value.clone()], "value.toSeq")?;
            v_port_30 = adapters::port("immutable.keySeq", &[v_port_29.clone()], "")?;
            v_t_31 = v_port_30.clone();
        } else {
            v_t_31 = keys_of(&v_value.clone())?;
        }
        v_keys = v_t_31.clone();
        v_port_32 = adapters::port("immutable.forEach", &[v_keys.clone(), proc_value(p_ObjectValidator_validateObject_lambda_33, vec![v_params.clone(), v_propertyNames.clone()], "")], "keys.forEach")?;
    }
    v_t_33 = member(&v_params.clone(), &s("recursive"))?;
    if truthy(&{ let t = V::Bool(truthy(&v_t_33.clone())); if truthy(&t) { V::Bool(truthy(&v_properties.clone())) } else { t } }) {
        v_port_34 = adapters::port("immutable.forEach", &[v_properties.clone(), proc_value(p_ObjectValidator_validateObject_lambda_34, vec![v_isRealObject.clone(), v_value.clone(), v_params.clone(), v_schema.clone()], "")], "properties.forEach")?;
    } else if truthy(&{ let t = V::Bool(strict_eq(&v_properties.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_properties.clone()) } }) {
        v_opt_36 = V::Undef;
    } else {
        v_port_35 = adapters::port("immutable.forEach", &[v_properties.clone(), proc_value(p_ObjectValidator_validateObject_lambda_35, vec![v_params.clone()], "")], "properties?.forEach")?;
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
    if truthy(&has_own(&v_app.clone(), &s("ObjectValidator_objectValidator_value"))?) {
        return Ok(property(&v_app.clone(), &s("ObjectValidator_objectValidator_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("ObjectValidator_objectValidator_value"), obj(vec![("types", arr(vec![s("object")])), ("validate", export_value(p_ObjectValidator_objectValidator_value_lambda_36, "validate", "ObjectValidator_objectValidator_value_lambda_36"))])).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("ObjectValidator_objectValidator_value"))?);
    }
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
    if truthy(&{ let t = V::Bool(strict_eq(&v_schemaProperties.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schemaProperties.clone()) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_port_1 = adapters::port("immutable.indexOf", &[v_schemaProperties.clone(), v_key.clone()], "schemaProperties?.indexOf")?;
        v_opt_2 = v_port_1.clone();
    }
    if truthy(&V::Bool(strict_eq(&v_opt_2.clone(), &n(-1.0_f64)))) {
        let _ = put(&v_scope_1.clone(), &s("hasAdditional"), V::Bool(true)).map(|_| V::Null)?;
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
    v_port_2 = adapters::port("immutable.set", &[v_propertyNames.clone(), s("type"), s("string")], "propertyNames.set")?;
    v_port_3 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
    v_called_1 = method_call(&v_params.clone(), &s("validate"), &[v_port_2.clone(), v_key.clone(), merge_maps(&arr(vec![v_params.clone(), obj(vec![("keywordLocation", concatenate(&[v_port_3.clone(), arr(vec![s("propertyNames")])]))])]))?], false, false, "params.validate")?;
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
    if truthy(&{ let t = not(&V::Bool(truthy(&v_subSchema.clone()))); if truthy(&t) { t } else { not(&V::Bool(strict_eq(&type_of(&v_key.clone()), &s("string")))) } }) {
        return Ok(V::Undef);
    } else {
        if truthy(&V::Bool(truthy(&v_isRealObject.clone()))) {
            v_port_1 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "ImmutableMap.isMap")?;
            v_t_3 = v_port_1.clone();
            if truthy(&not(&V::Bool(truthy(&v_t_3.clone())))) {
                v_port_2 = adapters::port("immutable.Record.isRecord", &[v_value.clone()], "Record.isRecord")?;
                v_t_3 = v_port_2.clone();
            }
            if truthy(&V::Bool(truthy(&v_t_3.clone()))) {
                v_port_4 = adapters::port("immutable.get", &[v_value.clone(), v_key.clone()], "value.get")?;
                v_t_5 = v_port_4.clone();
            } else {
                v_t_5 = member(&v_value.clone(), &v_key.clone())?;
            }
            v_t_6 = v_t_5.clone();
        } else {
            v_t_6 = V::Undef;
        }
        v_val = v_t_6.clone();
        v_port_8 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
        v_port_9 = adapters::port("js.items", &[member(&v_params.clone(), &s("instanceLocation"))?], "params.instanceLocation")?;
        v_called_7 = method_call(&v_params.clone(), &s("validate"), &[v_subSchema.clone(), v_val.clone(), merge_maps(&arr(vec![v_params.clone(), obj(vec![("parentSchema", v_schema.clone()), ("keywordLocation", concatenate(&[v_port_8.clone(), arr(vec![s("properties"), v_key.clone()])])), ("instanceLocation", concatenate(&[v_port_9.clone(), arr(vec![v_key.clone()])])), ("instanceKey", v_key.clone()), ("context", obj(vec![]))])]))?], false, false, "params.validate")?;
        v_obj_10 = member(&v_params.clone(), &s("context"))?;
        v_was_11 = member(&v_obj_10.clone(), &s("evaluatedProperties"))?;
        if truthy(&not(&V::Bool(truthy(&v_was_11.clone())))) {
            v_port_12 = adapters::port("js.new.Map", &[], "")?;
            v_was_11 = v_port_12.clone();
            let _ = put(&v_obj_10.clone(), &s("evaluatedProperties"), v_was_11.clone()).map(|_| V::Null)?;
        }
        v_port_13 = adapters::port("immutable.has", &[member(&member(&v_params.clone(), &s("context"))?, &s("evaluatedProperties"))?, v_key.clone()], "params.context.evaluatedProperties.has")?;
        if truthy(&not(&V::Bool(truthy(&v_port_13.clone())))) {
            v_port_14 = adapters::port("immutable.set", &[member(&member(&v_params.clone(), &s("context"))?, &s("evaluatedProperties"))?, v_key.clone(), arr(vec![])], "params.context.evaluatedProperties.set")?;
        }
        v_port_15 = adapters::port("immutable.get", &[member(&member(&v_params.clone(), &s("context"))?, &s("evaluatedProperties"))?, v_key.clone()], "params.context.evaluatedProperties.get")?;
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
    if truthy(&not(&V::Bool(strict_eq(&type_of(&v_key.clone()), &s("string"))))) {
        return Ok(V::Undef);
    } else {
        v_obj_1 = member(&v_params.clone(), &s("context"))?;
        v_was_2 = member(&v_obj_1.clone(), &s("evaluatedProperties"))?;
        if truthy(&not(&V::Bool(truthy(&v_was_2.clone())))) {
            v_port_3 = adapters::port("js.new.Map", &[], "")?;
            v_was_2 = v_port_3.clone();
            let _ = put(&v_obj_1.clone(), &s("evaluatedProperties"), v_was_2.clone()).map(|_| V::Null)?;
        }
        v_port_4 = adapters::port("immutable.has", &[member(&member(&v_params.clone(), &s("context"))?, &s("evaluatedProperties"))?, v_key.clone()], "params.context.evaluatedProperties.has")?;
        if truthy(&not(&V::Bool(truthy(&v_port_4.clone())))) {
            v_port_5 = adapters::port("immutable.set", &[member(&member(&v_params.clone(), &s("context"))?, &s("evaluatedProperties"))?, v_key.clone(), arr(vec![])], "params.context.evaluatedProperties.set")?;
        }
        v_port_6 = adapters::port("immutable.get", &[member(&member(&v_params.clone(), &s("context"))?, &s("evaluatedProperties"))?, v_key.clone()], "params.context.evaluatedProperties.get")?;
        v_port_7 = adapters::port("immutable.push", &[v_port_6.clone(), v_subSchema.clone()], "")?;
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ObjectValidator_objectValidator_value_lambda_36 (packages/json-schema/src/Validators/ObjectValidator/ObjectValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ObjectValidator/ObjectValidator.ts:97#ObjectValidator_objectValidator_value_lambda_36
pub fn p_ObjectValidator_objectValidator_value_lambda_36(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
    let mut v_r_1: V = V::Undef;
    if truthy(&not(&V::Bool(truthy(&v_schema.clone())))) {
        return Ok(V::Undef);
    } else {
        v_r_1 = traced("ObjectValidator_validateObject", &[v_schema.clone(), v_value.clone(), v_params.clone()], p_ObjectValidator_validateObject)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_1.clone()), &s("error")))) {
            return Ok(v_r_1.clone());
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_ONE_OF_INVALID (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/OneOfValidator/OneOfValidator.ts:6#ERROR_ONE_OF_INVALID (made once)
pub fn p_OneOfValidator_ERROR_ONE_OF_INVALID_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("OneOfValidator_ERROR_ONE_OF_INVALID_value"))?) {
        return Ok(property(&v_app.clone(), &s("OneOfValidator_ERROR_ONE_OF_INVALID_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("OneOfValidator_ERROR_ONE_OF_INVALID_value"), s("one-of-is-invalid")).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("OneOfValidator_ERROR_ONE_OF_INVALID_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateOneOf (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/OneOfValidator/OneOfValidator.ts:8#validateOneOf
pub fn p_OneOfValidator_validateOneOf(bound: &[V], args: &[V]) -> R {
    let mut v_oneOfSchemas = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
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
    v_port_2 = adapters::port("immutable.List.isList", &[v_oneOfSchemas.clone()], "List.isList")?;
    if truthy(&V::Bool(truthy(&v_port_2.clone()))) {
        v_port_3 = adapters::port("immutable.items", &[v_oneOfSchemas.clone()], "")?;
        v_i_4 = n(1.0_f64);
        while truthy(&compare("le", &v_i_4.clone(), &count(&v_port_3.clone())?)?) {
            v_schema = at(&v_port_3.clone(), &v_i_4.clone())?;
            v_port_6 = adapters::port("js.items", &[member(&v_params.clone(), &s("keywordLocation"))?], "params.keywordLocation")?;
            v_made_7 = class_new(class_ValidatorOutput_ValidatorOutput(), &[])?;
            v_called_5 = method_call(&v_params.clone(), &s("validate"), &[v_schema.clone(), v_value.clone(), merge_maps(&arr(vec![v_params.clone(), obj(vec![("keywordLocation", concatenate(&[v_port_6.clone(), arr(vec![s("oneOf")])])), ("output", v_made_7.clone()), ("context", obj(vec![]))])]))?], false, false, "params.validate")?;
            v_result = v_called_5.clone();
            if truthy(&V::Bool(truthy(&member(&v_result.clone(), &s("valid"))?))) {
                v_errorCount = n(0.0_f64);
            } else {
                v_errorCount = increment(&to_numeric(&v_errorCount.clone())?)?;
                v_port_8 = adapters::port("immutable.forEach", &[member(&v_result.clone(), &s("errors"))?, proc_value(p_OneOfValidator_validateOneOf_lambda_37, vec![v_output.clone()], "")], "result.errors.forEach")?;
                v_i_4 = add(&v_i_4.clone(), &n(1.0_f64))?;
                continue;
            }
            break;
        }
    }
    if truthy(&V::Bool(truthy(&v_errorCount.clone()))) {
        v_list_9 = member(&v_output.clone(), &s("errors"))?;
        if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_list_9.clone()), &s("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_list_9.clone(), &s("forEach"))?), &s("function")))) } else { t } }) {
            v_port_12 = adapters::port("js.new.TypeError", &[s("output.errors.forEach is not a function")], "output.errors.forEach")?;
            return Err(v_port_12.clone());
        } else {
            v_acc_11 = V::Null;
            v_i_10 = n(1.0_f64);
            while truthy(&compare("le", &v_i_10.clone(), &count(&coalesce(&v_list_9.clone(), &arr(vec![])))?)?) {
                v_err = at(&v_list_9.clone(), &v_i_10.clone())?;
                v_called_13 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[v_err.clone()], false, false, "params.output.addError")?;
                v_i_10 = add(&v_i_10.clone(), &n(1.0_f64))?;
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
    if truthy(&has_own(&v_app.clone(), &s("OneOfValidator_oneOfValidator_value"))?) {
        return Ok(property(&v_app.clone(), &s("OneOfValidator_oneOfValidator_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("OneOfValidator_oneOfValidator_value"), obj(vec![("validate", export_value(p_OneOfValidator_oneOfValidator_value_lambda_38, "validate", "OneOfValidator_oneOfValidator_value_lambda_38"))])).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("OneOfValidator_oneOfValidator_value"))?);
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
    v_called_1 = method_call(&v_output.clone(), &s("addError"), &[v_err.clone()], false, false, "output.addError")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// OneOfValidator_oneOfValidator_value_lambda_38 (packages/json-schema/src/Validators/OneOfValidator/OneOfValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/OneOfValidator/OneOfValidator.ts:51#OneOfValidator_oneOfValidator_value_lambda_38
pub fn p_OneOfValidator_oneOfValidator_value_lambda_38(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
    let mut v_opt_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_oneOfSchemas: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema.clone()) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), s("oneOf")], "schema?.get")?;
        v_opt_2 = v_port_1.clone();
    }
    v_oneOfSchemas = v_opt_2.clone();
    if truthy(&not(&V::Bool(truthy(&v_oneOfSchemas.clone())))) {
        return Ok(V::Undef);
    } else {
        v_r_3 = traced("OneOfValidator_validateOneOf", &[v_oneOfSchemas.clone(), v_value.clone(), merge_maps(&arr(vec![v_params.clone(), obj(vec![("recursive", V::Bool(true))])]))?], p_OneOfValidator_validateOneOf)?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_3.clone()), &s("error")))) {
            return Ok(v_r_3.clone());
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_PATTERN (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/PatternValidator/PatternValidator.ts:1#ERROR_PATTERN (made once)
pub fn p_PatternValidator_ERROR_PATTERN_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("PatternValidator_ERROR_PATTERN_value"))?) {
        return Ok(property(&v_app.clone(), &s("PatternValidator_ERROR_PATTERN_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("PatternValidator_ERROR_PATTERN_value"), s("pattern-not-matching")).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("PatternValidator_ERROR_PATTERN_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validatePattern (packages/json-schema/src/Validators/PatternValidator/PatternValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/PatternValidator/PatternValidator.ts:3#validatePattern
pub fn p_PatternValidator_validatePattern(bound: &[V], args: &[V]) -> R {
    let mut v_value = arg(args, 0);
    let mut v_pattern = arg(args, 1);
    let mut v_t_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    v_t_1 = V::Bool(strict_eq(&type_of(&v_value.clone()), &s("string")));
    if truthy(&{ let t = v_t_1.clone(); if truthy(&t) { V::Bool(truthy(&v_pattern.clone())) } else { t } }) {
        v_called_2 = method_call(&v_value.clone(), &s("match"), &[v_pattern.clone()], false, false, "value.match")?;
        return Ok(V::Bool(!strict_eq(&V::Null, &v_called_2.clone())));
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
    if truthy(&has_own(&v_app.clone(), &s("RequiredValidator_ERROR_NOT_SET_value"))?) {
        return Ok(property(&v_app.clone(), &s("RequiredValidator_ERROR_NOT_SET_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("RequiredValidator_ERROR_NOT_SET_value"), s("required-not-set")).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("RequiredValidator_ERROR_NOT_SET_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// checkValueExists (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/RequiredValidator/RequiredValidator.ts:8#checkValueExists
pub fn p_RequiredValidator_checkValueExists(bound: &[V], args: &[V]) -> R {
    let mut v_type = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_valType: V = V::Undef;
    let mut v_r_1: V = V::Undef;
    let mut v_t_3: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_valType = type_of(&v_value.clone());
    if truthy(&V::Bool(strict_eq(&v_valType.clone(), &s("undefined")))) {
        return Ok(V::Bool(false));
    } else {
        v_r_1 = traced("schemaTypeIs_schemaTypeIs", &[v_type.clone(), s("string")], p_schemaTypeIs_schemaTypeIs)?;
        if truthy(&{ let t = V::Bool(truthy(&v_r_1.clone())); if truthy(&t) { V::Bool(strict_eq(&v_valType.clone(), &s("string"))) } else { t } }) {
            return Ok(V::Bool(!strict_eq(&v_value.clone(), &s(""))));
        } else {
            v_t_3 = V::Bool(strict_eq(&v_valType.clone(), &s("string")));
            if truthy(&v_t_3.clone()) {
                v_r_2 = traced("schemaTypeIs_schemaTypeIsNumeric", &[v_type.clone()], p_schemaTypeIs_schemaTypeIsNumeric)?;
                v_t_3 = v_r_2.clone();
            }
            if truthy(&V::Bool(truthy(&v_t_3.clone()))) {
                return Ok(V::Bool(!strict_eq(&v_value.clone(), &s(""))));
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
    if truthy(&has_own(&v_app.clone(), &s("RequiredValidator_requiredValidator_value"))?) {
        return Ok(property(&v_app.clone(), &s("RequiredValidator_requiredValidator_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("RequiredValidator_requiredValidator_value"), obj(vec![("handle", export_value(p_RequiredValidator_requiredValidator_value_lambda_39, "handle", "RequiredValidator_requiredValidator_value_lambda_39"))])).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("RequiredValidator_requiredValidator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// RequiredValidator_requiredValidator_value_lambda_39 (packages/json-schema/src/Validators/RequiredValidator/RequiredValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/RequiredValidator/RequiredValidator.ts:30#RequiredValidator_requiredValidator_value_lambda_39
pub fn p_RequiredValidator_requiredValidator_value_lambda_39(bound: &[V], args: &[V]) -> R {
    let mut v_arg_0 = arg(args, 0);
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
    v_check_1 = destructure(&v_arg_0.clone(), &s("parentSchema"), &V::Null)?;
    v_part_2 = member(&v_arg_0.clone(), &s("parentSchema"))?;
    v_parentSchema = v_part_2.clone();
    v_part_3 = member(&v_arg_0.clone(), &s("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(&v_arg_0.clone(), &s("storeKeys"))?;
    v_storeKeys = v_part_4.clone();
    v_part_5 = member(&v_arg_0.clone(), &s("value"))?;
    v_value = v_part_5.clone();
    v_part_6 = member(&v_arg_0.clone(), &s("errors"))?;
    v_errors = v_part_6.clone();
    v_part_7 = member(&v_arg_0.clone(), &s("valid"))?;
    v_valid = v_part_7.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_parentSchema.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_parentSchema.clone()) } }) {
        v_opt_9 = V::Undef;
    } else {
        v_port_8 = adapters::port("immutable.get", &[v_parentSchema.clone(), s("required")], "parentSchema?.get")?;
        v_opt_9 = v_port_8.clone();
    }
    v_requiredList = v_opt_9.clone();
    v_t_11 = { let t = not(&V::Bool(truthy(&v_schema.clone()))); if truthy(&t) { t } else { not(&V::Bool(truthy(&v_requiredList.clone()))) } };
    if truthy(&not(&v_t_11.clone())) {
        v_port_10 = adapters::port("immutable.List.isList", &[v_requiredList.clone()], "List.isList")?;
        v_t_11 = not(&V::Bool(truthy(&v_port_10.clone())));
    }
    if truthy(&{ let t = V::Bool(truthy(&v_t_11.clone())); if truthy(&t) { t } else { not(&V::Bool(truthy(&v_storeKeys.clone()))) } }) {
        return Ok(obj(vec![("required", V::Bool(false))]));
    } else {
        v_port_12 = adapters::port("immutable.last", &[v_storeKeys.clone()], "storeKeys.last")?;
        v_ownKey = v_port_12.clone();
        v_t_14 = not(&V::Bool(strict_eq(&type_of(&v_ownKey.clone()), &s("string"))));
        if truthy(&not(&v_t_14.clone())) {
            v_port_13 = adapters::port("immutable.contains", &[v_requiredList.clone(), v_ownKey.clone()], "requiredList.contains")?;
            v_t_14 = not(&V::Bool(truthy(&v_port_13.clone())));
        }
        if truthy(&V::Bool(truthy(&v_t_14.clone()))) {
            return Ok(obj(vec![("required", V::Bool(false))]));
        } else {
            v_port_15 = adapters::port("immutable.get", &[v_schema.clone(), s("type")], "schema.get")?;
            v_type = v_port_15.clone();
            v_r_16 = traced("RequiredValidator_checkValueExists", &[v_type.clone(), v_value.clone()], p_RequiredValidator_checkValueExists)?;
            if truthy(&not(&V::Bool(truthy(&v_r_16.clone())))) {
                v_valid = V::Bool(false);
                v_t_18 = v_errors.clone();
                if truthy(&not(&V::Bool(truthy(&v_t_18.clone())))) {
                    v_port_17 = adapters::port("immutable.List", &[arr(vec![])], "List")?;
                    v_t_18 = v_port_17.clone();
                }
                v_port_19 = adapters::port("immutable.Map", &[obj(vec![("error", s("required-not-set"))])], "Map")?;
                v_port_20 = adapters::port("immutable.push", &[v_t_18.clone(), v_port_19.clone()], "")?;
                v_errors = v_port_20.clone();
            }
            return Ok(obj(vec![("errors", v_errors.clone()), ("valid", v_valid.clone()), ("required", V::Bool(true))]));
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// requiredValidatorLegacy (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/RequiredValidatorLegacy/RequiredValidatorLegacy.ts:8#requiredValidatorLegacy (made once)
pub fn p_RequiredValidatorLegacy_requiredValidatorLegacy_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("RequiredValidatorLegacy_requiredValidatorLegacy_value"))?) {
        return Ok(property(&v_app.clone(), &s("RequiredValidatorLegacy_requiredValidatorLegacy_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("RequiredValidatorLegacy_requiredValidatorLegacy_value"), obj(vec![("id", s("required")), ("validate", export_value(p_RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40, "validate", "RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40"))])).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("RequiredValidatorLegacy_requiredValidatorLegacy_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40 (packages/json-schema/src/Validators/RequiredValidatorLegacy/RequiredValidatorLegacy.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/RequiredValidatorLegacy/RequiredValidatorLegacy.ts:10#RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40
pub fn p_RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40(bound: &[V], args: &[V]) -> R {
    let mut v__schema = arg(args, 0);
    let mut v_value = arg(args, 1);
    let mut v_params = arg(args, 2);
    let mut v_opt_2: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    let mut v_requiredList: V = V::Undef;
    let mut v_ownKey: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if truthy(&{ let t = V::Bool(strict_eq(&member(&v_params.clone(), &s("parentSchema"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_params.clone(), &s("parentSchema"))?) } }) {
        v_opt_2 = V::Undef;
    } else {
        v_port_1 = adapters::port("immutable.get", &[member(&v_params.clone(), &s("parentSchema"))?, s("required")], "params.parentSchema?.get")?;
        v_opt_2 = v_port_1.clone();
    }
    v_requiredList = v_opt_2.clone();
    if truthy(&{ let t = not(&V::Bool(truthy(&v_requiredList.clone()))); if truthy(&t) { t } else { not(&V::Bool(strict_eq(&type_of(&member(&v_params.clone(), &s("instanceKey"))?), &s("string")))) } }) {
        return Ok(V::Undef);
    } else {
        v_ownKey = member(&v_params.clone(), &s("instanceKey"))?;
        v_port_3 = adapters::port("immutable.includes", &[v_requiredList.clone(), v_ownKey.clone()], "requiredList.includes")?;
        if truthy(&not(&V::Bool(truthy(&v_port_3.clone())))) {
            return Ok(V::Undef);
        } else {
            if truthy(&{ let t = { let t = is_undefined(&v_value.clone()); if truthy(&t) { t } else { V::Bool(strict_eq(&v_value.clone(), &s(""))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_value.clone(), &V::Bool(false))) } }) {
                v_called_4 = method_call(&member(&v_params.clone(), &s("output"))?, &s("addError"), &[s("required-not-set")], false, false, "params.output.addError")?;
            }
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_WRONG_TYPE (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/TypeValidator/TypeValidator.ts:4#ERROR_WRONG_TYPE (made once)
pub fn p_TypeValidator_ERROR_WRONG_TYPE_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("TypeValidator_ERROR_WRONG_TYPE_value"))?) {
        return Ok(property(&v_app.clone(), &s("TypeValidator_ERROR_WRONG_TYPE_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("TypeValidator_ERROR_WRONG_TYPE_value"), s("wrong-type")).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("TypeValidator_ERROR_WRONG_TYPE_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateType (packages/json-schema/src/Validators/TypeValidator/TypeValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/TypeValidator/TypeValidator.ts:6#validateType
pub fn p_TypeValidator_validateType(bound: &[V], args: &[V]) -> R {
    let mut v_value = arg(args, 0);
    let mut v_type = arg(args, 1);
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
    if truthy(&{ let t = is_undefined(&v_value.clone()); if truthy(&t) { t } else { is_undefined(&v_type.clone()) } }) {
        return Ok(V::Bool(true));
    } else {
        v_isValidType = proc_value(p_TypeValidator_validateType_lambda_41, vec![], "isValidType");
        if truthy(&V::Bool(strict_eq(&v_type.clone(), &s("string")))) {
            v_called_1 = call_text(&v_isValidType.clone(), &[v_value.clone(), s("string")], "isValidType")?;
            return Ok(v_called_1.clone());
        } else if truthy(&V::Bool(strict_eq(&v_type.clone(), &s("number")))) {
            v_called_2 = call_text(&v_isValidType.clone(), &[v_value.clone(), s("number")], "isValidType")?;
            return Ok(v_called_2.clone());
        } else if truthy(&V::Bool(strict_eq(&v_type.clone(), &s("integer")))) {
            v_port_3 = adapters::port("js.Number", &[v_value.clone()], "Number")?;
            v_port_4 = adapters::port("js.isNaN", &[v_port_3.clone()], "isNaN")?;
            v_t_6 = not(&V::Bool(truthy(&v_port_4.clone())));
            if truthy(&v_t_6.clone()) {
                v_port_5 = adapters::port("js.Number.isInteger", &[v_value.clone()], "Number.isInteger")?;
                v_t_6 = v_port_5.clone();
            }
            return Ok(v_t_6.clone());
        } else if truthy(&V::Bool(strict_eq(&v_type.clone(), &s("boolean")))) {
            v_called_7 = call_text(&v_isValidType.clone(), &[v_value.clone(), s("boolean")], "isValidType")?;
            return Ok(v_called_7.clone());
        } else if truthy(&V::Bool(strict_eq(&v_type.clone(), &s("array")))) {
            v_t_9 = V::Bool(strict_eq(&kind_of(&v_value.clone()), &s("list")));
            if truthy(&not(&v_t_9.clone())) {
                v_port_8 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
                v_t_9 = v_port_8.clone();
            }
            return Ok(v_t_9.clone());
        } else if truthy(&V::Bool(strict_eq(&v_type.clone(), &s("object")))) {
            v_t_17 = V::Bool(!strict_eq(&V::Null, &v_value.clone()));
            if truthy(&v_t_17.clone()) {
                v_t_11 = V::Bool(strict_eq(&kind_of(&v_value.clone()), &s("list")));
                if truthy(&not(&v_t_11.clone())) {
                    v_port_10 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
                    v_t_11 = v_port_10.clone();
                }
                v_t_16 = not(&V::Bool(truthy(&v_t_11.clone())));
                if truthy(&v_t_16.clone()) {
                    v_t_13 = V::Bool(strict_eq(&type_of(&v_value.clone()), &s("object")));
                    if truthy(&not(&v_t_13.clone())) {
                        v_port_12 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
                        v_t_13 = v_port_12.clone();
                    }
                    v_t_15 = v_t_13.clone();
                    if truthy(&not(&V::Bool(truthy(&v_t_15.clone())))) {
                        v_port_14 = adapters::port("immutable.Record.isRecord", &[v_value.clone()], "Record.isRecord")?;
                        v_t_15 = v_port_14.clone();
                    }
                    v_t_16 = v_t_15.clone();
                }
                v_t_17 = v_t_16.clone();
            }
            return Ok(v_t_17.clone());
        } else if truthy(&V::Bool(strict_eq(&v_type.clone(), &s("null")))) {
            return Ok(V::Bool(strict_eq(&V::Null, &v_value.clone())));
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
    let mut v_value = arg(args, 0);
    let mut v_type = arg(args, 1);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    if truthy(&is_undefined(&v_value.clone())) {
        return Ok(V::Bool(true));
    } else {
        if truthy(&V::Bool(strict_eq(&type_of(&v_type.clone()), &s("string")))) {
            v_port_1 = adapters::port("immutable.List", &[arr(vec![v_type.clone()])], "List")?;
            v_type = v_port_1.clone();
        }
        v_port_2 = adapters::port("immutable.reduce", &[v_type.clone(), proc_value(p_TypeValidator_validateTypes_lambda_42, vec![v_value.clone()], ""), V::Bool(false)], "")?;
        return Ok(v_port_2.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// TypeValidator_validateType_lambda_41 (packages/json-schema/src/Validators/TypeValidator/TypeValidator.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/TypeValidator/TypeValidator.ts:12#TypeValidator_validateType_lambda_41
pub fn p_TypeValidator_validateType_lambda_41(bound: &[V], args: &[V]) -> R {
    let mut v_value = arg(args, 0);
    let mut v_type = arg(args, 1);
    return Ok(V::Bool(strict_eq(&type_of(&v_value.clone()), &v_type.clone())));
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
    if truthy(&not(&V::Bool(truthy(&v_t_2.clone())))) {
        v_r_1 = traced("TypeValidator_validateType", &[v_value.clone(), v_t.clone()], p_TypeValidator_validateType)?;
        v_t_2 = v_r_1.clone();
    }
    return Ok(v_t_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ERROR_CONST_MISMATCH (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ValueValidator/valueValidatorConst.ts:4#ERROR_CONST_MISMATCH (made once)
pub fn p_valueValidatorConst_ERROR_CONST_MISMATCH_value(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("valueValidatorConst_ERROR_CONST_MISMATCH_value"))?) {
        return Ok(property(&v_app.clone(), &s("valueValidatorConst_ERROR_CONST_MISMATCH_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("valueValidatorConst_ERROR_CONST_MISMATCH_value"), s("const-mismatch")).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("valueValidatorConst_ERROR_CONST_MISMATCH_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validateConst (packages/json-schema/src/Validators/ValueValidator/valueValidatorConst.ts)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/Validators/ValueValidator/valueValidatorConst.ts:6#validateConst
pub fn p_valueValidatorConst_validateConst(bound: &[V], args: &[V]) -> R {
    let mut v__const = arg(args, 0);
    let mut v_value = arg(args, 1);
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
    if truthy(&{ let t = is_undefined(&v__const.clone()); if truthy(&t) { t } else { is_undefined(&v_value.clone()) } }) {
        return Ok(V::Bool(true));
    } else {
        v_tValue = v_value.clone();
        if truthy(&V::Bool(strict_eq(&kind_of(&v_value.clone()), &s("list")))) {
            v_port_1 = adapters::port("immutable.fromJS", &[v_value.clone()], "fromJS")?;
            v_port_2 = adapters::port("immutable.List", &[v_port_1.clone()], "List")?;
            v_tValue = v_port_2.clone();
        } else {
            v_t_4 = { let t = V::Bool(strict_eq(&type_of(&v_value.clone()), &s("object"))); if truthy(&t) { V::Bool(!strict_eq(&v_value.clone(), &V::Null)) } else { t } };
            if truthy(&v_t_4.clone()) {
                v_port_3 = adapters::port("immutable.isImmutable", &[v_value.clone()], "isImmutable")?;
                v_t_4 = not(&V::Bool(truthy(&v_port_3.clone())));
            }
            v_t_6 = v_t_4.clone();
            if truthy(&V::Bool(truthy(&v_t_6.clone()))) {
                v_port_5 = adapters::port("immutable.Record.isRecord", &[v_value.clone()], "Record.isRecord")?;
                v_t_6 = not(&V::Bool(truthy(&v_port_5.clone())));
            }
            if truthy(&V::Bool(truthy(&v_t_6.clone()))) {
                v_port_7 = adapters::port("immutable.fromJS", &[v_value.clone()], "fromJS")?;
                v_port_8 = adapters::port("immutable.Map", &[v_port_7.clone()], "Map")?;
                v_tValue = v_port_8.clone();
            }
        }
        v_t_9 = V::Bool(strict_eq(&type_of(&v__const.clone()), &s("object")));
        v_t_11 = (if truthy(&v_t_9.clone()) { v__const.clone() } else { v_t_9.clone() });
        if truthy(&V::Bool(truthy(&v_t_11.clone()))) {
            v_port_10 = adapters::port("immutable.isImmutable", &[v__const.clone()], "isImmutable")?;
            v_t_11 = not(&V::Bool(truthy(&v_port_10.clone())));
        }
        v_t_13 = v_t_11.clone();
        if truthy(&V::Bool(truthy(&v_t_13.clone()))) {
            v_port_12 = adapters::port("immutable.Record.isRecord", &[v__const.clone()], "Record.isRecord")?;
            v_t_13 = not(&V::Bool(truthy(&v_port_12.clone())));
        }
        if truthy(&V::Bool(truthy(&v_t_13.clone()))) {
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
    if truthy(&has_own(&v_app.clone(), &s("valueValidatorEnum_ERROR_ENUM_MISMATCH_value"))?) {
        return Ok(property(&v_app.clone(), &s("valueValidatorEnum_ERROR_ENUM_MISMATCH_value"))?);
    } else {
        let _ = put(&v_app.clone(), &s("valueValidatorEnum_ERROR_ENUM_MISMATCH_value"), s("enum-mismatch")).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("valueValidatorEnum_ERROR_ENUM_MISMATCH_value"))?);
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
    if truthy(&{ let t = is_undefined(&v__enum.clone()); if truthy(&t) { t } else { is_undefined(&v_value.clone()) } }) {
        return Ok(V::Bool(true));
    } else {
        if truthy(&V::Bool(strict_eq(&kind_of(&v__enum.clone()), &s("list")))) {
            v_port_1 = adapters::port("immutable.fromJS", &[v__enum.clone()], "fromJS")?;
            v_port_2 = adapters::port("immutable.List", &[v_port_1.clone()], "List")?;
            v__enum = v_port_2.clone();
        }
        if truthy(&{ let t = V::Bool(!strict_eq(&v_value.clone(), &V::Null)); if truthy(&t) { V::Bool(strict_eq(&type_of(&v_value.clone()), &s("object"))) } else { t } }) {
            if truthy(&V::Bool(strict_eq(&kind_of(&v_value.clone()), &s("list")))) {
                v_port_3 = adapters::port("immutable.fromJS", &[v_value.clone()], "fromJS")?;
                v_port_4 = adapters::port("immutable.List", &[v_port_3.clone()], "List")?;
                v_value = v_port_4.clone();
            } else {
                v_port_5 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
                v_t_7 = not(&V::Bool(truthy(&v_port_5.clone())));
                if truthy(&v_t_7.clone()) {
                    v_port_6 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
                    v_t_7 = not(&V::Bool(truthy(&v_port_6.clone())));
                }
                if truthy(&V::Bool(truthy(&v_t_7.clone()))) {
                    v_port_8 = adapters::port("immutable.fromJS", &[v_value.clone()], "fromJS")?;
                    v_port_9 = adapters::port("immutable.Map", &[v_port_8.clone()], "Map")?;
                    v_value = v_port_9.clone();
                }
            }
            v_port_10 = adapters::port("immutable.List.isList", &[v_value.clone()], "List.isList")?;
            v_t_12 = v_port_10.clone();
            if truthy(&not(&V::Bool(truthy(&v_t_12.clone())))) {
                v_port_11 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
                v_t_12 = v_port_11.clone();
            }
            if truthy(&V::Bool(truthy(&v_t_12.clone()))) {
                v_port_13 = adapters::port("js.iterator", &[v__enum.clone()], "_enum")?;
                while truthy(&V::Bool(true)) {
                    v_port_14 = adapters::port("js.next", &[v_port_13.clone()], "")?;
                    if truthy(&member(&v_port_14.clone(), &s("done"))?) {
                    } else {
                        v_enm = member(&v_port_14.clone(), &s("value"))?;
                        v_port_15 = adapters::port("immutable.equals", &[v_value.clone(), v_enm.clone()], "value.equals")?;
                        if truthy(&V::Bool(truthy(&v_port_15.clone()))) {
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
        if truthy(&V::Bool(truthy(&v_port_16.clone()))) {
            v_port_17 = adapters::port("immutable.contains", &[v__enum.clone(), v_value.clone()], "_enum.contains")?;
            if truthy(&not(&V::Bool(truthy(&v_port_17.clone())))) {
                return Ok(V::Bool(false));
            }
        }
        return Ok(V::Bool(true));
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_findBranch_lambda_43 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:52#SchemaResource_findBranch_lambda_43
pub fn p_SchemaResource_findBranch_lambda_43(bound: &[V], args: &[V]) -> R {
    let mut v_branch = arg(args, 0);
    let mut v_key = arg(args, 1);
    let mut v_b: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_b = v_branch.clone();
    if truthy(&{ let t = not(&V::Bool(strict_eq(&type_of(&v_b.clone()), &s("object")))); if truthy(&t) { t } else { not(&V::Bool(truthy(&(if truthy(&{ let t = V::Bool(strict_eq(&v_b.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_b.clone()) } }) { V::Undef } else { member(&v_b.clone(), &s("children"))? })))) } }) {
        return Ok(V::Undef);
    } else {
        v_called_1 = method_call(&member(&v_b.clone(), &s("children"))?, &s("get"), &[v_key.clone()], false, false, "b.children.get")?;
        return Ok(v_called_1.clone());
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_44 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:92#SchemaResource_resourceFromSchema_lambda_44
pub fn p_SchemaResource_resourceFromSchema_lambda_44(bound: &[V], args: &[V]) -> R {
    let mut v_rootSchema = arg(args, 0);
    return Ok(v_rootSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_45 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:97#SchemaResource_resourceFromSchema_lambda_45
pub fn p_SchemaResource_resourceFromSchema_lambda_45(bound: &[V], args: &[V]) -> R {
    let mut v_scope_1 = arg(args, 0);
    return Ok(member(&v_scope_1.clone(), &s("schemaBranch"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_46 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:107#SchemaResource_resourceFromSchema_lambda_46
pub fn p_SchemaResource_resourceFromSchema_lambda_46(bound: &[V], args: &[V]) -> R {
    let mut v_canonical = arg(args, 0);
    let mut v_context = arg(args, 1);
    let mut v_scope_1 = arg(args, 2);
    let mut v_t_1: V = V::Undef;
    let mut v_opt_2: V = V::Undef;
    if truthy(&has_property(&member(&member(&v_scope_1.clone(), &s("resource"))?, &s("schemas"))?, &v_canonical.clone())?) {
        return Ok(member(&member(&member(&v_scope_1.clone(), &s("resource"))?, &s("schemas"))?, &v_canonical.clone())?);
    } else {
        v_t_1 = member(&v_context.clone(), &s("resources"))?;
        if truthy(&{ let t = V::Bool(truthy(&v_t_1.clone())); if truthy(&t) { has_property(&member(&v_context.clone(), &s("resources"))?, &v_canonical.clone())? } else { t } }) {
            v_opt_2 = member(&member(&v_context.clone(), &s("resources"))?, &v_canonical.clone())?;
            return Ok((if truthy(&{ let t = V::Bool(strict_eq(&v_opt_2.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_opt_2.clone()) } }) { V::Undef } else { member(&v_opt_2.clone(), &s("branch"))? }));
        } else {
            return Ok(V::Undef);
        }
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_47 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:121#SchemaResource_resourceFromSchema_lambda_47
pub fn p_SchemaResource_resourceFromSchema_lambda_47(bound: &[V], args: &[V]) -> R {
    let mut v_canonicalRef = arg(args, 0);
    let mut v_getSchema = arg(args, 1);
    let mut v_scope_1 = arg(args, 2);
    let mut v_called_2: V = V::Undef;
    let mut v_refBranch_1: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_baseUrl: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_baseBranch: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_refPointer: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    v_called_2 = call_text(&v_getSchema.clone(), &[v_canonicalRef.clone()], "getSchema")?;
    v_refBranch_1 = v_called_2.clone();
    if truthy(&not(&V::Bool(truthy(&v_refBranch_1.clone())))) {
        v_r_3 = traced("Canonical_getBaseUrl", &[v_canonicalRef.clone()], p_Canonical_getBaseUrl)?;
        v_baseUrl = (if truthy(&V::Bool(truthy(&v_r_3.clone()))) { v_r_3.clone() } else { s("#") });
        v_called_4 = call_text(&v_getSchema.clone(), &[v_baseUrl.clone()], "getSchema")?;
        v_baseBranch = v_called_4.clone();
        if truthy(&V::Bool(truthy(&v_baseBranch.clone()))) {
            v_t_5 = (if truthy(&{ let t = V::Bool(strict_eq(&split(&v_canonicalRef.clone(), &s("#"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&split(&v_canonicalRef.clone(), &s("#"))?) } }) { V::Undef } else { (if truthy(&{ let t = V::Bool(strict_eq(&member(&split(&v_canonicalRef.clone(), &s("#"))?, &n(1.0_f64))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&split(&v_canonicalRef.clone(), &s("#"))?, &n(1.0_f64))?) } }) { V::Undef } else { member(&split(&member(&split(&v_canonicalRef.clone(), &s("#"))?, &n(1.0_f64))?, &s("\\?"))?, &n(0.0_f64))? }) });
            v_refPointer = (if truthy(&V::Bool(truthy(&v_t_5.clone()))) { v_t_5.clone() } else { s("") });
            v_r_6 = traced("SchemaResource_findBranch", &[v_refPointer.clone(), v_baseBranch.clone()], p_SchemaResource_findBranch)?;
            v_refBranch_1 = v_r_6.clone();
        }
    }
    return Ok(v_refBranch_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_48 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:149#SchemaResource_resourceFromSchema_lambda_48
pub fn p_SchemaResource_resourceFromSchema_lambda_48(bound: &[V], args: &[V]) -> R {
    let mut v_locBranch = arg(args, 0);
    let mut v_open = arg(args, 1);
    let mut v_called_1: V = V::Undef;
    v_called_1 = method_call(&v_open.clone(), &s("push"), &[v_locBranch.clone()], false, false, "open.push")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_49 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:152#SchemaResource_resourceFromSchema_lambda_49
pub fn p_SchemaResource_resourceFromSchema_lambda_49(bound: &[V], args: &[V]) -> R {
    let mut v_canonicalRef = arg(args, 0);
    let mut v_currentBranch = arg(args, 1);
    let mut v_refs = arg(args, 2);
    let mut v_called_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_reverseKeys: V = V::Undef;
    let mut v_keys: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    let mut v_selfBranch: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_key: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_called_7: V = V::Undef;
    let mut v_opt_12: V = V::Undef;
    let mut v_called_9: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_ancestorSchema: V = V::Undef;
    let mut v_opt_14: V = V::Undef;
    let mut v_called_13: V = V::Undef;
    let mut v_was_15: V = V::Undef;
    let mut v_called_16: V = V::Undef;
    v_called_1 = method_call(&member(&v_currentBranch.clone(), &s("location"))?, &s("slice"), &[], false, false, "currentBranch.location.slice")?;
    v_called_2 = method_call(&v_called_1.clone(), &s("reverse"), &[], false, false, "")?;
    v_reverseKeys = v_called_2.clone();
    v_keys = arr(vec![]);
    if truthy(&{ let t = V::Bool(strict_eq(&member(&v_currentBranch.clone(), &s("ancestor"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_currentBranch.clone(), &s("ancestor"))?) } }) {
        v_called_3 = V::Undef;
    } else {
        v_called_3 = method_call(&v_currentBranch.clone(), &s("ancestor"), &[], false, true, "currentBranch.ancestor")?;
    }
    v_selfBranch = v_called_3.clone();
    v_port_4 = adapters::port("js.iterator", &[v_reverseKeys.clone()], "reverseKeys")?;
    while truthy(&V::Bool(true)) {
        v_port_5 = adapters::port("js.next", &[v_port_4.clone()], "")?;
        if truthy(&member(&v_port_5.clone(), &s("done"))?) {
        } else {
            v_key = member(&v_port_5.clone(), &s("value"))?;
            v_called_6 = method_call(&v_keys.clone(), &s("push"), &[v_key.clone()], false, false, "keys.push")?;
            if truthy(&V::Bool(strict_eq(&(if truthy(&{ let t = V::Bool(strict_eq(&v_selfBranch.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_selfBranch.clone()) } }) { V::Undef } else { member(&v_selfBranch.clone(), &s("type"))? }), &s("schema")))) {
                if truthy(&{ let t = V::Bool(strict_eq(&member(&v_selfBranch.clone(), &s("value"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_selfBranch.clone(), &s("value"))?) } }) {
                    v_called_7 = V::Undef;
                } else {
                    v_called_7 = method_call(&v_selfBranch.clone(), &s("value"), &[], false, true, "selfBranch.value")?;
                }
                if truthy(&{ let t = V::Bool(strict_eq(&v_called_7.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_called_7.clone()) } }) {
                    v_opt_12 = V::Undef;
                } else {
                    v_called_9 = method_call(&v_keys.clone(), &s("slice"), &[], false, false, "keys.slice")?;
                    v_called_10 = or_not_iterable(method_call(&v_called_9.clone(), &s("reverse"), &[], false, false, ""))?;
                    v_port_11 = adapters::port("js.items", &[v_called_10.clone()], "")?;
                    v_called_8 = method_call(&v_called_7.clone(), &s("setIn"), &[concatenate(&[v_port_11.clone(), arr(vec![s("$ref")])]), v_canonicalRef.clone()], true, false, "")?;
                    v_opt_12 = v_called_8.clone();
                }
                v_ancestorSchema = v_opt_12.clone();
                if truthy(&V::Bool(truthy(&v_ancestorSchema.clone()))) {
                    let _ = put(&v_selfBranch.clone(), &s("value"), proc_value(p_SchemaResource_resourceFromSchema_lambda_49_lambda_73, vec![v_ancestorSchema.clone()], "")).map(|_| V::Null)?;
                }
            }
            if truthy(&{ let t = V::Bool(strict_eq(&v_selfBranch.clone(), &V::Null)); if truthy(&t) { t } else { is_undefined(&v_selfBranch.clone()) } }) {
                v_opt_14 = V::Undef;
            } else {
                if truthy(&{ let t = V::Bool(strict_eq(&member(&v_selfBranch.clone(), &s("ancestor"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(&v_selfBranch.clone(), &s("ancestor"))?) } }) {
                    v_called_13 = V::Undef;
                } else {
                    v_called_13 = method_call(&v_selfBranch.clone(), &s("ancestor"), &[], true, true, "selfBranch?.ancestor")?;
                }
                v_opt_14 = v_called_13.clone();
            }
            v_selfBranch = v_opt_14.clone();
            continue;
        }
        break;
    }
    v_was_15 = member(&v_refs.clone(), &v_canonicalRef.clone())?;
    if truthy(&not(&V::Bool(truthy(&v_was_15.clone())))) {
        v_was_15 = arr(vec![]);
        let _ = put(&v_refs.clone(), &v_canonicalRef.clone(), v_was_15.clone()).map(|_| V::Null)?;
    }
    v_called_16 = method_call(&member(&v_refs.clone(), &v_canonicalRef.clone())?, &s("push"), &[v_currentBranch.clone()], false, false, "")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_50 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:193#SchemaResource_resourceFromSchema_lambda_50
pub fn p_SchemaResource_resourceFromSchema_lambda_50(bound: &[V], args: &[V]) -> R {
    let mut v_dependentBranch = arg(args, 0);
    let mut v_canonicalRef = arg(args, 1);
    let mut v_scope_1 = arg(args, 2);
    let mut v_called_1: V = V::Undef;
    let _ = put(&v_dependentBranch.clone(), &s("reference"), proc_value(p_SchemaResource_resourceFromSchema_lambda_50_lambda_74, vec![v_scope_1.clone()], "")).map(|_| V::Null)?;
    v_called_1 = method_call(&member(&member(&member(&v_scope_1.clone(), &s("resource"))?, &s("refs"))?, &v_canonicalRef.clone())?, &s("push"), &[v_dependentBranch.clone()], false, false, "")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_49_lambda_73 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:165#SchemaResource_resourceFromSchema_lambda_49_lambda_73
pub fn p_SchemaResource_resourceFromSchema_lambda_49_lambda_73(bound: &[V], args: &[V]) -> R {
    let mut v_ancestorSchema = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok(v_ancestorSchema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// SchemaResource_resourceFromSchema_lambda_50_lambda_74 (packages/ui-schema/src/SchemaResource/SchemaResource.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/SchemaResource.ts:194#SchemaResource_resourceFromSchema_lambda_50_lambda_74
pub fn p_SchemaResource_resourceFromSchema_lambda_50_lambda_74(bound: &[V], args: &[V]) -> R {
    let mut v_scope_1 = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    return Ok(member(&v_scope_1.clone(), &s("refBranch"))?);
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

/// validate (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/tests/mocks/ValidatorState.mock.ts:6#validate (made once)
pub fn p_ValidatorState_mock_validate_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("ValidatorState_mock_validate_value"))?) {
        return Ok(property(&v_app.clone(), &s("ValidatorState_mock_validate_value"))?);
    } else {
        v_value_1 = p_ValidatorState_mock_validator_value(&[], &[])?;
        let _ = put(&v_app.clone(), &s("ValidatorState_mock_validate_value"), member(&v_value_1.clone(), &s("validate"))?).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("ValidatorState_mock_validate_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validator (made once)
/// @origin @ui-schema/json-schema@0.5.0-alpha.3/tests/mocks/ValidatorState.mock.ts:5#validator (made once)
pub fn p_ValidatorState_mock_validator_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app.clone(), &s("ValidatorState_mock_validator_value"))?) {
        return Ok(property(&v_app.clone(), &s("ValidatorState_mock_validator_value"))?);
    } else {
        v_value_1 = p_StandardValidators_standardValidators_value(&[], &[])?;
        v_r_2 = traced("Validator_Validator", &[v_value_1.clone()], p_Validator_Validator)?;
        let _ = put(&v_app.clone(), &s("ValidatorState_mock_validator_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app.clone(), &s("ValidatorState_mock_validator_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_walkBranch_lambda_70 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:140#walkBranch_walkBranch_lambda_70
pub fn p_walkBranch_walkBranch_lambda_70(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    let mut v_canonicalRef = arg(args, 1);
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("immutable.set", &[v_schema.clone(), s("$ref"), v_canonicalRef.clone()], "schema.set")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_walkBranch_lambda_71 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:222#walkBranch_walkBranch_lambda_71
pub fn p_walkBranch_walkBranch_lambda_71(bound: &[V], args: &[V]) -> R {
    let mut v_keyword = arg(args, 0);
    let mut v_schema = arg(args, 1);
    let mut v_branch = arg(args, 2);
    let mut v_context = arg(args, 3);
    let mut v_onSchema = arg(args, 4);
    let mut v_port_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_collectionBranch: V = V::Undef;
    let mut v_was_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_item_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_done_11: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_nestedKey: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_nestedSchema: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_r_17: V = V::Undef;
    let mut v_childBranch: V = V::Undef;
    let mut v_called_18: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), v_keyword.clone()], "schema.get")?;
    if truthy(&V::Bool(truthy(&v_port_1.clone()))) {
        v_r_2 = p_walkBranch_addBranch(&[], &[v_branch.clone(), v_keyword.clone(), arr(vec![])])?;
        v_collectionBranch = v_r_2.clone();
        v_was_3 = member(&v_collectionBranch.clone(), &s("children"))?;
        if truthy(&not(&V::Bool(truthy(&v_was_3.clone())))) {
            v_port_4 = adapters::port("js.new.Map", &[], "")?;
            v_was_3 = v_port_4.clone();
            let _ = put(&v_collectionBranch.clone(), &s("children"), v_was_3.clone()).map(|_| V::Null)?;
        }
        v_port_5 = adapters::port("immutable.get", &[v_schema.clone(), v_keyword.clone()], "schema.get")?;
        v_port_6 = or_not_iterable(adapters::port("immutable.entries", &[v_port_5.clone()], ""))?;
        v_port_7 = adapters::port("js.iterator", &[v_port_6.clone()], "")?;
        while truthy(&V::Bool(true)) {
            v_port_8 = adapters::port("js.next", &[v_port_7.clone()], "")?;
            if truthy(&member(&v_port_8.clone(), &s("done"))?) {
            } else {
                v_item_9 = member(&v_port_8.clone(), &s("value"))?;
                v_port_10 = adapters::port("js.iterator", &[v_item_9.clone()], "")?;
                v_done_11 = V::Bool(false);
                v_part_12 = V::Undef;
                if truthy(&not(&v_done_11.clone())) {
                    v_port_13 = adapters::port("js.next", &[v_port_10.clone()], "")?;
                    if truthy(&member(&v_port_13.clone(), &s("done"))?) {
                        v_done_11 = V::Bool(true);
                    } else {
                        v_part_12 = member(&v_port_13.clone(), &s("value"))?;
                    }
                }
                v_nestedKey = v_part_12.clone();
                v_part_14 = V::Undef;
                if truthy(&not(&v_done_11.clone())) {
                    v_port_15 = adapters::port("js.next", &[v_port_10.clone()], "")?;
                    if truthy(&member(&v_port_15.clone(), &s("done"))?) {
                        v_done_11 = V::Bool(true);
                    } else {
                        v_part_14 = member(&v_port_15.clone(), &s("value"))?;
                    }
                }
                v_nestedSchema = v_part_14.clone();
                if truthy(&not(&v_done_11.clone())) {
                    v_port_16 = adapters::port("js.iteratorClose", &[v_port_10.clone()], "")?;
                }
                v_r_17 = p_walkBranch_addSchemaBranch(&[], &[v_collectionBranch.clone(), member(&v_branch.clone(), &s("canonical"))?, v_nestedKey.clone(), arr(vec![]), v_nestedSchema.clone(), v_context.clone()])?;
                if truthy(&V::Bool(strict_eq(&kind_of(&v_r_17.clone()), &s("error")))) {
                } else {
                    v_childBranch = v_r_17.clone();
                    v_called_18 = call_text(&v_onSchema.clone(), &[v_childBranch.clone()], "onSchema")?;
                    continue;
                }
                return Ok(v_r_17.clone());
            }
            break;
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_walkBranch_lambda_72 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:247#walkBranch_walkBranch_lambda_72
pub fn p_walkBranch_walkBranch_lambda_72(bound: &[V], args: &[V]) -> R {
    let mut v_keyword = arg(args, 0);
    let mut v_schema = arg(args, 1);
    let mut v_branch = arg(args, 2);
    let mut v_context = arg(args, 3);
    let mut v_onSchema = arg(args, 4);
    let mut v_port_1: V = V::Undef;
    let mut v_keywordSchema: V = V::Undef;
    let mut v_was_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_childBranch: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[v_schema.clone(), v_keyword.clone()], "schema.get")?;
    v_keywordSchema = v_port_1.clone();
    if truthy(&{ let t = V::Bool(truthy(&v_keywordSchema.clone())); if truthy(&t) { V::Bool(strict_eq(&type_of(&v_keywordSchema.clone()), &s("object"))) } else { t } }) {
        v_was_2 = member(&v_branch.clone(), &s("children"))?;
        if truthy(&not(&V::Bool(truthy(&v_was_2.clone())))) {
            v_port_3 = adapters::port("js.new.Map", &[], "")?;
            v_was_2 = v_port_3.clone();
            let _ = put(&v_branch.clone(), &s("children"), v_was_2.clone()).map(|_| V::Null)?;
        }
        v_r_4 = p_walkBranch_addSchemaBranch(&[], &[v_branch.clone(), member(&v_branch.clone(), &s("canonical"))?, v_keyword.clone(), arr(vec![]), v_keywordSchema.clone(), v_context.clone()])?;
        if truthy(&V::Bool(strict_eq(&kind_of(&v_r_4.clone()), &s("error")))) {
            return Ok(v_r_4.clone());
        } else {
            v_childBranch = v_r_4.clone();
            v_called_5 = call_text(&v_onSchema.clone(), &[v_childBranch.clone()], "onSchema")?;
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_addSchemaBranch_lambda_78 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:49#walkBranch_addSchemaBranch_lambda_78
pub fn p_walkBranch_addSchemaBranch_lambda_78(bound: &[V], args: &[V]) -> R {
    let mut v_schema = arg(args, 0);
    return Ok(v_schema.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// walkBranch_makeBranch_lambda_80 (packages/ui-schema/src/SchemaResource/walkBranch.ts)
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/SchemaResource/walkBranch.ts:20#walkBranch_makeBranch_lambda_80
pub fn p_walkBranch_makeBranch_lambda_80(bound: &[V], args: &[V]) -> R {
    let mut v_ancestor = arg(args, 0);
    return Ok(v_ancestor.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "escapePointer_escapePointer" => Some((p_escapePointer_escapePointer as ProcFn, &["pointer"])),
        "pointerToKeySeq_pointerToKeySeq" => Some((p_pointerToKeySeq_pointerToKeySeq as ProcFn, &["pointer"])),
        "resolvePointer_resolvePointer" => Some((p_resolvePointer_resolvePointer as ProcFn, &["pointer", "data"])),
        "toPointer_toPointer" => Some((p_toPointer_toPointer as ProcFn, &["keys"])),
        "unescapePointer_unescapePointer" => Some((p_unescapePointer_unescapePointer as ProcFn, &["pointer"])),
        "walkPointer_walkPointer" => Some((p_walkPointer_walkPointer as ProcFn, &["pointer", "data", "pick"])),
        "resolvePointer_resolvePointer_lambda_1" => Some((p_resolvePointer_resolvePointer_lambda_1 as ProcFn, &["current", "key"])),
        "toPointer_transformKey" => Some((p_toPointer_transformKey as ProcFn, &["key"])),
        "CommonTypings_isSomeSchema" => Some((p_CommonTypings_isSomeSchema as ProcFn, &["schema"])),
        "createMap_fromJSOrderedStrict" => Some((p_createMap_fromJSOrderedStrict as ProcFn, &["js"])),
        "createMap_createOrderedStrict" => Some((p_createMap_createOrderedStrict as ProcFn, &["data"])),
        "createMap_createOrderedMapStrict" => Some((p_createMap_createOrderedMapStrict as ProcFn, &["data"])),
        "createMap_createMapStrict" => Some((p_createMap_createMapStrict as ProcFn, &["data"])),
        "createMap_fromJSOrdered" => Some((p_createMap_fromJSOrdered as ProcFn, &["js"])),
        "createMap_createOrdered" => Some((p_createMap_createOrdered as ProcFn, &["data"])),
        "createMap_createOrderedMap" => Some((p_createMap_createOrderedMap as ProcFn, &["data"])),
        "createMap_createMap" => Some((p_createMap_createMap as ProcFn, &["data"])),
        "getTranslatableEnum_getTranslatableEnum" => Some((p_getTranslatableEnum_getTranslatableEnum as ProcFn, &["value"])),
        "matchWidget_matchWidget" => Some((p_matchWidget_matchWidget as ProcFn, &["arg_0"])),
        "ErrorNoWidgetMatches_ErrorNoWidgetMatches_super" => Some((p_ErrorNoWidgetMatches_ErrorNoWidgetMatches_super as ProcFn, &["scope", "widgetId"])),
        "ErrorNoWidgetMatches_ErrorNoWidgetMatches_init" => Some((p_ErrorNoWidgetMatches_ErrorNoWidgetMatches_init as ProcFn, &["this", "scope", "widgetId"])),
        "SchemaPluginStack_SchemaPluginStack" => Some((p_SchemaPluginStack_SchemaPluginStack as ProcFn, &["props", "schemaPlugins"])),
        "SchemaResource_findBranch" => Some((p_SchemaResource_findBranch as ProcFn, &["schemaLocationPointer", "branch"])),
        "SchemaResource_resourceFromSchema" => Some((p_SchemaResource_resourceFromSchema as ProcFn, &["schema", "context"])),
        "Canonical_getBaseUrl" => Some((p_Canonical_getBaseUrl as ProcFn, &["url"])),
        "Canonical_resolveCanonicalId" => Some((p_Canonical_resolveCanonicalId as ProcFn, &["arg_0"])),
        "Canonical_makeCanonical" => Some((p_Canonical_makeCanonical as ProcFn, &["arg_0"])),
        "schemaTypeIs_schemaTypeIs" => Some((p_schemaTypeIs_schemaTypeIs as ProcFn, &["isType", "expectedType"])),
        "schemaTypeIs_schemaTypeIsNumeric" => Some((p_schemaTypeIs_schemaTypeIsNumeric as ProcFn, &["type"])),
        "schemaTypeIs_schemaTypeIsAny" => Some((p_schemaTypeIs_schemaTypeIsAny as ProcFn, &["isType", "expectedTypes"])),
        "schemaTypeIsDistinct_schemaTypeIsDistinct" => Some((p_schemaTypeIsDistinct_schemaTypeIsDistinct as ProcFn, &["isType", "expectedType", "ignoreTypes"])),
        "schemaTypeToDistinct_schemaTypeToDistinct" => Some((p_schemaTypeToDistinct_schemaTypeToDistinct as ProcFn, &["schemaType", "noInputTypes"])),
        "makeTranslator_makeTranslator" => Some((p_makeTranslator_makeTranslator as ProcFn, &["dictionary", "locale"])),
        "TranslatorRelative_getSchemaTranslationRelative" => Some((p_TranslatorRelative_getSchemaTranslationRelative as ProcFn, &["schema", "context", "locale"])),
        "TranslatorRelative_translatorRelative" => Some((p_TranslatorRelative_translatorRelative as ProcFn, &["_text", "context", "schema"])),
        "beautify_beautifyKey" => Some((p_beautify_beautifyKey as ProcFn, &["name", "tt"])),
        "getSchema_getSchemaId" => Some((p_getSchema_getSchemaId as ProcFn, &["schema"])),
        "isEqual_isEqual" => Some((p_isEqual_isEqual as ProcFn, &["a", "b"])),
        "isEqualObject_isEqualObject" => Some((p_isEqualObject_isEqualObject as ProcFn, &["a", "b"])),
        "isImmutableDeep_isImmutableDeep" => Some((p_isImmutableDeep_isImmutableDeep as ProcFn, &["maybeImmutable", "curr"])),
        "keysToName_keysToName" => Some((p_keysToName_keysToName as ProcFn, &["keys", "rootName"])),
        "mergeSchema_mergeSchema" => Some((p_mergeSchema_mergeSchema as ProcFn, &["aSchema", "bSchema"])),
        "moveItem_moveItem" => Some((p_moveItem_moveItem as ProcFn, &["value", "oldI", "newI"])),
        "sortScalarList_sortScalarList" => Some((p_sortScalarList_sortScalarList as ProcFn, &["list"])),
        "ValidatorOutput_ValidatorOutput_addError" => Some((p_ValidatorOutput_ValidatorOutput_addError as ProcFn, &["this", "error_"])),
        "ValidatorOutput_ValidatorOutput_init" => Some((p_ValidatorOutput_ValidatorOutput_init as ProcFn, &["this"])),
        "walkBranch_walkBranch" => Some((p_walkBranch_walkBranch as ProcFn, &["branch", "context", "arg_2"])),
        "isEqualObjectContents_isEqualObjectContents" => Some((p_isEqualObjectContents_isEqualObjectContents as ProcFn, &["lastObject", "currentObject", "isEqual"])),
        "getFields_getFields" => Some((p_getFields_getFields as ProcFn, &["schema", "options"])),
        "getFields_resolveSchema" => Some((p_getFields_resolveSchema as ProcFn, &["schema", "options"])),
        "getFields_combineSchema" => Some((p_getFields_combineSchema as ProcFn, &["baseSchema", "subSchema", "hoistKeywords", "fallback"])),
        "schemaRulesToNative_schemaRulesToNative" => Some((p_schemaRulesToNative_schemaRulesToNative as ProcFn, &["schema"])),
        "SchemaResource_findBranch_lambda_1" => Some((p_SchemaResource_findBranch_lambda_1 as ProcFn, &["branch", "key"])),
        "SchemaResource_resourceFromSchema_lambda_2" => Some((p_SchemaResource_resourceFromSchema_lambda_2 as ProcFn, &["rootSchema"])),
        "SchemaResource_resourceFromSchema_lambda_3" => Some((p_SchemaResource_resourceFromSchema_lambda_3 as ProcFn, &["scope_1"])),
        "SchemaResource_resourceFromSchema_lambda_4" => Some((p_SchemaResource_resourceFromSchema_lambda_4 as ProcFn, &["canonical", "context", "scope_1"])),
        "SchemaResource_resourceFromSchema_lambda_5" => Some((p_SchemaResource_resourceFromSchema_lambda_5 as ProcFn, &["canonicalRef", "getSchema", "scope_1"])),
        "SchemaResource_resourceFromSchema_lambda_6" => Some((p_SchemaResource_resourceFromSchema_lambda_6 as ProcFn, &["locBranch", "open"])),
        "SchemaResource_resourceFromSchema_lambda_7" => Some((p_SchemaResource_resourceFromSchema_lambda_7 as ProcFn, &["canonicalRef", "currentBranch", "refs"])),
        "SchemaResource_resourceFromSchema_lambda_8" => Some((p_SchemaResource_resourceFromSchema_lambda_8 as ProcFn, &["dependentBranch", "canonicalRef", "scope_1"])),
        "Canonical_resolveUri" => Some((p_Canonical_resolveUri as ProcFn, &["base", "relative"])),
        "Canonical_getHashPortion" => Some((p_Canonical_getHashPortion as ProcFn, &["testUri"])),
        "Canonical_resolveCanonicalLocation" => Some((p_Canonical_resolveCanonicalLocation as ProcFn, &["arg_0"])),
        "Canonical_areSameBase" => Some((p_Canonical_areSameBase as ProcFn, &["branchUri", "testUri"])),
        "schemaTypeIsDistinct_ignoreTypesDefault_value" => Some((p_schemaTypeIsDistinct_ignoreTypesDefault_value as ProcFn, &[])),
        "schemaTypeToDistinct_schemaTypeToDistinct_lambda_9" => Some((p_schemaTypeToDistinct_schemaTypeToDistinct_lambda_9 as ProcFn, &["c", "v", "noInputTypes"])),
        "makeTranslator_makeTranslator_lambda_10" => Some((p_makeTranslator_makeTranslator_lambda_10 as ProcFn, &["text", "context", "schema", "locale", "dictionary"])),
        "beautify_textTransform" => Some((p_beautify_textTransform as ProcFn, &["name", "tt"])),
        "beautify_beauty" => Some((p_beautify_beauty as ProcFn, &["name", "beautified"])),
        "isImmutableDeep_isImmutableDeep_lambda_11" => Some((p_isImmutableDeep_isImmutableDeep_lambda_11 as ProcFn, &["e", "scope_1"])),
        "isImmutableDeep_isImmutableDeep_lambda_12" => Some((p_isImmutableDeep_isImmutableDeep_lambda_12 as ProcFn, &["e", "scope_1"])),
        "isImmutableDeep_isImmutableDeep_lambda_13" => Some((p_isImmutableDeep_isImmutableDeep_lambda_13 as ProcFn, &["e", "scope_1"])),
        "mergeSchema_mergeSchema_lambda_14" => Some((p_mergeSchema_mergeSchema_lambda_14 as ProcFn, &["properties", "bSchema"])),
        "mergeSchema_mergeListUnique" => Some((p_mergeSchema_mergeListUnique as ProcFn, &["a", "b"])),
        "sortScalarList_sortScalarList_lambda_15" => Some((p_sortScalarList_sortScalarList_lambda_15 as ProcFn, &["a", "b"])),
        "walkBranch_addBranch" => Some((p_walkBranch_addBranch as ProcFn, &["ancestor", "nestedKey", "instanceLocation"])),
        "walkBranch_addSchemaBranch" => Some((p_walkBranch_addSchemaBranch as ProcFn, &["ancestor", "ancestorCanonical", "nestedKey", "instanceLocation", "schema", "context"])),
        "walkBranch_walkBranch_lambda_16" => Some((p_walkBranch_walkBranch_lambda_16 as ProcFn, &["schema", "canonicalRef"])),
        "walkBranch_walkBranch_lambda_17" => Some((p_walkBranch_walkBranch_lambda_17 as ProcFn, &["keyword", "schema", "branch", "context", "onSchema"])),
        "walkBranch_walkBranch_lambda_18" => Some((p_walkBranch_walkBranch_lambda_18 as ProcFn, &["keyword", "schema", "branch", "context", "onSchema"])),
        "isEqualObjectContents_isEqualObjectContents_lambda_19" => Some((p_isEqualObjectContents_isEqualObjectContents_lambda_19 as ProcFn, &["a", "b"])),
        "getFields_getFields_lambda_20" => Some((p_getFields_getFields_lambda_20 as ProcFn, &["schema", "options", "scope_1"])),
        "getFields_getFields_lambda_21" => Some((p_getFields_getFields_lambda_21 as ProcFn, &["prefer", "options", "schema", "scope_1"])),
        "getFields_resolveSchema_lambda_22" => Some((p_getFields_resolveSchema_lambda_22 as ProcFn, &["subSchema", "options", "scope_1"])),
        "getFields_defaultHoistKeywords_value" => Some((p_getFields_defaultHoistKeywords_value as ProcFn, &[])),
        "getFields_combineSchema_lambda_23" => Some((p_getFields_combineSchema_lambda_23 as ProcFn, &["value", "key", "allOfPart", "hoistKeywords", "fallback", "scope_2"])),
        "getFields_combineSchema_lambda_24" => Some((p_getFields_combineSchema_lambda_24 as ProcFn, &["allOf", "allOfPart"])),
        "SchemaResource_resourceFromSchema_lambda_7_lambda_25" => Some((p_SchemaResource_resourceFromSchema_lambda_7_lambda_25 as ProcFn, &["ancestorSchema"])),
        "SchemaResource_resourceFromSchema_lambda_8_lambda_26" => Some((p_SchemaResource_resourceFromSchema_lambda_8_lambda_26 as ProcFn, &["scope_1"])),
        "beautify_beauty_lambda_27" => Some((p_beautify_beauty_lambda_27 as ProcFn, &["s"])),
        "mergeSchema_mergeSchema_lambda_14_lambda_28" => Some((p_mergeSchema_mergeSchema_lambda_14_lambda_28 as ProcFn, &["prop", "key", "aProperties"])),
        "walkBranch_makeBranch" => Some((p_walkBranch_makeBranch as ProcFn, &["ancestor", "nestedLocKey", "nestedInstanceLocation"])),
        "walkBranch_addSchemaBranch_lambda_29" => Some((p_walkBranch_addSchemaBranch_lambda_29 as ProcFn, &["schema"])),
        "getFields_getFields_lambda_20_lambda_30" => Some((p_getFields_getFields_lambda_20_lambda_30 as ProcFn, &["acc", "schema", "i", "options"])),
        "getFields_getFields_lambda_20_lambda_31" => Some((p_getFields_getFields_lambda_20_lambda_31 as ProcFn, &["acc", "schema", "key", "options"])),
        "getFields_getFields_lambda_20_lambda_32" => Some((p_getFields_getFields_lambda_20_lambda_32 as ProcFn, &["acc", "schema", "key", "options"])),
        "getFields_getFields_lambda_21_lambda_33" => Some((p_getFields_getFields_lambda_21_lambda_33 as ProcFn, &["acc", "schema", "i", "options"])),
        "getFields_getFields_lambda_21_lambda_34" => Some((p_getFields_getFields_lambda_21_lambda_34 as ProcFn, &["acc", "schema", "key", "options"])),
        "getFields_combineSchema_lambda_23_lambda_35" => Some((p_getFields_combineSchema_lambda_23_lambda_35 as ProcFn, &["mutableProperties", "value", "key", "allOfPart"])),
        "getFields_combineSchema_lambda_23_lambda_36" => Some((p_getFields_combineSchema_lambda_23_lambda_36 as ProcFn, &["subValue", "subKeyword", "baseItems", "allOfPartItems", "scope_2"])),
        "walkBranch_makeBranch_lambda_37" => Some((p_walkBranch_makeBranch_lambda_37 as ProcFn, &["ancestor"])),
        "getFields_combineSchema_lambda_23_lambda_35_lambda_38" => Some((p_getFields_combineSchema_lambda_23_lambda_35_lambda_38 as ProcFn, &["propValue", "propKey", "mutableProperties", "key", "allOfPart"])),
        "getFields_combineSchema_lambda_23_lambda_35_lambda_38_lambda_39" => Some((p_getFields_combineSchema_lambda_23_lambda_35_lambda_38_lambda_39 as ProcFn, &["key", "existingProp"])),
        "getFields_combineSchema_lambda_23_lambda_35_lambda_38_lambda_40" => Some((p_getFields_combineSchema_lambda_23_lambda_35_lambda_38_lambda_40 as ProcFn, &["properties", "propKey", "propValue"])),
        "InheritKeywords_InheritKeywords" => Some((p_InheritKeywords_InheritKeywords as ProcFn, &["keywords", "should"])),
        "InheritKeywords_InheritKeywords_lambda_1" => Some((p_InheritKeywords_InheritKeywords_lambda_1 as ProcFn, &["props", "should", "keywords"])),
        "RequiredPlugin_requiredPlugin_value" => Some((p_RequiredPlugin_requiredPlugin_value as ProcFn, &[])),
        "RequiredPlugin_requiredPlugin_value_lambda_2" => Some((p_RequiredPlugin_requiredPlugin_value_lambda_2 as ProcFn, &["arg_0"])),
        "SortPlugin_SortPlugin_value" => Some((p_SortPlugin_SortPlugin_value as ProcFn, &[])),
        "SortPlugin_SortPlugin_value_lambda_3" => Some((p_SortPlugin_SortPlugin_value_lambda_3 as ProcFn, &["arg_0"])),
        "SortPlugin_SortPlugin_value_lambda_3_lambda_51" => Some((p_SortPlugin_SortPlugin_value_lambda_3_lambda_51 as ProcFn, &["k", "sortOrder"])),
        "SortPlugin_SortPlugin_value_lambda_3_lambda_52" => Some((p_SortPlugin_SortPlugin_value_lambda_3_lambda_52 as ProcFn, &["key", "keys"])),
        "SortPlugin_SortPlugin_value_lambda_3_lambda_53" => Some((p_SortPlugin_SortPlugin_value_lambda_3_lambda_53 as ProcFn, &["properties", "key", "schema"])),
        "StandardValidators_standardValidators_value" => Some((p_StandardValidators_standardValidators_value as ProcFn, &[])),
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
        "StandardValidators_standardValidators_value_lambda_20_lambda_63_lambda_75" => Some((p_StandardValidators_standardValidators_value_lambda_20_lambda_63_lambda_75 as ProcFn, &["req", "value", "params", "key"])),
        "getValueType_getValueType" => Some((p_getValueType_getValueType as ProcFn, &["value"])),
        "getValueType_jsonTypes_value" => Some((p_getValueType_jsonTypes_value as ProcFn, &[])),
        "Validator_createRegister" => Some((p_Validator_createRegister as ProcFn, &["validators"])),
        "Validator_makeParams" => Some((p_Validator_makeParams as ProcFn, &[])),
        "Validator_Validator" => Some((p_Validator_Validator as ProcFn, &["validators"])),
        "Validator_deduplicateByLast" => Some((p_Validator_deduplicateByLast as ProcFn, &["array"])),
        "Validator_createRegister_lambda_21" => Some((p_Validator_createRegister_lambda_21 as ProcFn, &["register", "validators"])),
        "Validator_createRegister_lambda_22" => Some((p_Validator_createRegister_lambda_22 as ProcFn, &["type", "register", "validator"])),
        "Validator_Validator_lambda_23" => Some((p_Validator_Validator_lambda_23 as ProcFn, &["schema", "value", "params", "register", "validators", "scope_1"])),
        "Validator_Validator_lambda_24" => Some((p_Validator_Validator_lambda_24 as ProcFn, &["schema", "value", "params", "scope_1"])),
        "Validator_registerToJSON" => Some((p_Validator_registerToJSON as ProcFn, &["register", "validators"])),
        "Validator_mapToObject" => Some((p_Validator_mapToObject as ProcFn, &["map", "valueConverter"])),
        "Validator_serializeValidatorsArray" => Some((p_Validator_serializeValidatorsArray as ProcFn, &["validatorFns"])),
        "Validator_serializeValidatorsArray_lambda_79" => Some((p_Validator_serializeValidatorsArray_lambda_79 as ProcFn, &["validators", "validatorFns"])),
        "ValidatorPlugin_findLeastCommonMultiple" => Some((p_ValidatorPlugin_findLeastCommonMultiple as ProcFn, &["values"])),
        "ValidatorPlugin_mergeSchemas" => Some((p_ValidatorPlugin_mergeSchemas as ProcFn, &["baseSchema", "appliedSchemas"])),
        "ValidatorPlugin_validatorPlugin_value" => Some((p_ValidatorPlugin_validatorPlugin_value as ProcFn, &[])),
        "ValidatorPlugin_isFiniteNumber" => Some((p_ValidatorPlugin_isFiniteNumber as ProcFn, &["n"])),
        "ValidatorPlugin_getScale" => Some((p_ValidatorPlugin_getScale as ProcFn, &["n"])),
        "ValidatorPlugin_findLeastCommonMultiple_lambda_25" => Some((p_ValidatorPlugin_findLeastCommonMultiple_lambda_25 as ProcFn, &["a", "b"])),
        "ValidatorPlugin_mergeSchemas_lambda_26" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26 as ProcFn, &["value", "key", "scope_1"])),
        "ValidatorPlugin_validatorPlugin_value_lambda_27" => Some((p_ValidatorPlugin_validatorPlugin_value_lambda_27 as ProcFn, &["props"])),
        "ValidatorPlugin_getLCM" => Some((p_ValidatorPlugin_getLCM as ProcFn, &["a", "b"])),
        "ValidatorPlugin_findMax" => Some((p_ValidatorPlugin_findMax as ProcFn, &["currentVal", "newVal"])),
        "ValidatorPlugin_findMin" => Some((p_ValidatorPlugin_findMin as ProcFn, &["currentVal", "newVal"])),
        "ValidatorPlugin_mergeSchemas_lambda_26_lambda_64" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_64 as ProcFn, &["subSchema", "propKey", "scope_2"])),
        "ValidatorPlugin_mergeSchemas_lambda_26_lambda_65" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_65 as ProcFn, &["subSchema", "pattern", "scope_2"])),
        "ValidatorPlugin_mergeSchemas_lambda_26_lambda_66" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_66 as ProcFn, &["baseItem", "idx", "value"])),
        "ValidatorPlugin_mergeSchemas_lambda_26_lambda_67" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_67 as ProcFn, &["allOf", "value"])),
        "ValidatorPlugin_getGCD" => Some((p_ValidatorPlugin_getGCD as ProcFn, &["a", "b"])),
        "ValidatorPlugin_mergeSchemas_lambda_26_lambda_64_lambda_76" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_64_lambda_76 as ProcFn, &["allOf", "subSchema"])),
        "ValidatorPlugin_mergeSchemas_lambda_26_lambda_65_lambda_77" => Some((p_ValidatorPlugin_mergeSchemas_lambda_26_lambda_65_lambda_77 as ProcFn, &["allOf", "subSchema"])),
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
        "ArrayValidator_findDuplicates" => Some((p_ArrayValidator_findDuplicates as ProcFn, &["arr", "isEqual"])),
        "ArrayValidator_normalizeArraySchema" => Some((p_ArrayValidator_normalizeArraySchema as ProcFn, &["schema"])),
        "ArrayValidator_arrayItemsValidator_value_lambda_28" => Some((p_ArrayValidator_arrayItemsValidator_value_lambda_28 as ProcFn, &["schema", "value", "params"])),
        "ArrayValidator_arrayContainsValidator_value_lambda_29" => Some((p_ArrayValidator_arrayContainsValidator_value_lambda_29 as ProcFn, &["schema", "value", "params"])),
        "ArrayValidator_arrayUniqueValidator_value_lambda_30" => Some((p_ArrayValidator_arrayUniqueValidator_value_lambda_30 as ProcFn, &["schema", "value", "params"])),
        "ArrayValidator_findDuplicates_lambda_68" => Some((p_ArrayValidator_findDuplicates_lambda_68 as ProcFn, &["i", "arr"])),
        "ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_69" => Some((p_ArrayValidator_arrayContainsValidator_value_lambda_29_lambda_69 as ProcFn, &["keyword", "schema"])),
        "EmailValidator_ERROR_EMAIL_INVALID_value" => Some((p_EmailValidator_ERROR_EMAIL_INVALID_value as ProcFn, &[])),
        "EmailValidator_validateEmail" => Some((p_EmailValidator_validateEmail as ProcFn, &["value"])),
        "EmailValidator_emailValidator_value" => Some((p_EmailValidator_emailValidator_value as ProcFn, &[])),
        "EmailValidator_emailValidator_value_lambda_31" => Some((p_EmailValidator_emailValidator_value_lambda_31 as ProcFn, &["schema", "value", "params"])),
        "MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value" => Some((p_MinMaxValidatorErrorCodes_ERROR_MIN_LENGTH_value as ProcFn, &[])),
        "MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value" => Some((p_MinMaxValidatorErrorCodes_ERROR_MAX_LENGTH_value as ProcFn, &[])),
        "MinMaxValidatorArray_validateMinMaxArray" => Some((p_MinMaxValidatorArray_validateMinMaxArray as ProcFn, &["schema", "value", "output"])),
        "MinMaxValidatorNumber_validateMinMaxNumber" => Some((p_MinMaxValidatorNumber_validateMinMaxNumber as ProcFn, &["schema", "value", "output"])),
        "MinMaxValidatorString_validateMinMaxString" => Some((p_MinMaxValidatorString_validateMinMaxString as ProcFn, &["schema", "value", "output"])),
        "MinMaxValidatorObject_validateMinMaxObject" => Some((p_MinMaxValidatorObject_validateMinMaxObject as ProcFn, &["schema", "value", "output"])),
        "MultipleOfValidator_ERROR_MULTIPLE_OF_value" => Some((p_MultipleOfValidator_ERROR_MULTIPLE_OF_value as ProcFn, &[])),
        "MultipleOfValidator_validateMultipleOf" => Some((p_MultipleOfValidator_validateMultipleOf as ProcFn, &["multipleOf", "value"])),
        "MultipleOfValidator_getScale" => Some((p_MultipleOfValidator_getScale as ProcFn, &["n"])),
        "ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value" => Some((p_ObjectValidator_ERROR_ADDITIONAL_PROPERTIES_value as ProcFn, &[])),
        "ObjectValidator_validateObject" => Some((p_ObjectValidator_validateObject as ProcFn, &["schema", "value", "params"])),
        "ObjectValidator_objectValidator_value" => Some((p_ObjectValidator_objectValidator_value as ProcFn, &[])),
        "ObjectValidator_validateObject_lambda_32" => Some((p_ObjectValidator_validateObject_lambda_32 as ProcFn, &["key", "schemaProperties", "scope_1"])),
        "ObjectValidator_validateObject_lambda_33" => Some((p_ObjectValidator_validateObject_lambda_33 as ProcFn, &["key", "params", "propertyNames"])),
        "ObjectValidator_validateObject_lambda_34" => Some((p_ObjectValidator_validateObject_lambda_34 as ProcFn, &["subSchema", "key", "isRealObject", "value", "params", "schema"])),
        "ObjectValidator_validateObject_lambda_35" => Some((p_ObjectValidator_validateObject_lambda_35 as ProcFn, &["subSchema", "key", "params"])),
        "ObjectValidator_objectValidator_value_lambda_36" => Some((p_ObjectValidator_objectValidator_value_lambda_36 as ProcFn, &["schema", "value", "params"])),
        "OneOfValidator_ERROR_ONE_OF_INVALID_value" => Some((p_OneOfValidator_ERROR_ONE_OF_INVALID_value as ProcFn, &[])),
        "OneOfValidator_validateOneOf" => Some((p_OneOfValidator_validateOneOf as ProcFn, &["oneOfSchemas", "value", "params"])),
        "OneOfValidator_oneOfValidator_value" => Some((p_OneOfValidator_oneOfValidator_value as ProcFn, &[])),
        "OneOfValidator_validateOneOf_lambda_37" => Some((p_OneOfValidator_validateOneOf_lambda_37 as ProcFn, &["err", "output"])),
        "OneOfValidator_oneOfValidator_value_lambda_38" => Some((p_OneOfValidator_oneOfValidator_value_lambda_38 as ProcFn, &["schema", "value", "params"])),
        "PatternValidator_ERROR_PATTERN_value" => Some((p_PatternValidator_ERROR_PATTERN_value as ProcFn, &[])),
        "PatternValidator_validatePattern" => Some((p_PatternValidator_validatePattern as ProcFn, &["value", "pattern"])),
        "RequiredValidator_ERROR_NOT_SET_value" => Some((p_RequiredValidator_ERROR_NOT_SET_value as ProcFn, &[])),
        "RequiredValidator_checkValueExists" => Some((p_RequiredValidator_checkValueExists as ProcFn, &["type", "value"])),
        "RequiredValidator_requiredValidator_value" => Some((p_RequiredValidator_requiredValidator_value as ProcFn, &[])),
        "RequiredValidator_requiredValidator_value_lambda_39" => Some((p_RequiredValidator_requiredValidator_value_lambda_39 as ProcFn, &["arg_0"])),
        "RequiredValidatorLegacy_requiredValidatorLegacy_value" => Some((p_RequiredValidatorLegacy_requiredValidatorLegacy_value as ProcFn, &[])),
        "RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40" => Some((p_RequiredValidatorLegacy_requiredValidatorLegacy_value_lambda_40 as ProcFn, &["_schema", "value", "params"])),
        "TypeValidator_ERROR_WRONG_TYPE_value" => Some((p_TypeValidator_ERROR_WRONG_TYPE_value as ProcFn, &[])),
        "TypeValidator_validateType" => Some((p_TypeValidator_validateType as ProcFn, &["value", "type"])),
        "TypeValidator_validateTypes" => Some((p_TypeValidator_validateTypes as ProcFn, &["value", "type"])),
        "TypeValidator_validateType_lambda_41" => Some((p_TypeValidator_validateType_lambda_41 as ProcFn, &["value", "type"])),
        "TypeValidator_validateTypes_lambda_42" => Some((p_TypeValidator_validateTypes_lambda_42 as ProcFn, &["c", "t", "value"])),
        "valueValidatorConst_ERROR_CONST_MISMATCH_value" => Some((p_valueValidatorConst_ERROR_CONST_MISMATCH_value as ProcFn, &[])),
        "valueValidatorConst_validateConst" => Some((p_valueValidatorConst_validateConst as ProcFn, &["_const", "value"])),
        "valueValidatorEnum_ERROR_ENUM_MISMATCH_value" => Some((p_valueValidatorEnum_ERROR_ENUM_MISMATCH_value as ProcFn, &[])),
        "valueValidatorEnum_validateEnum" => Some((p_valueValidatorEnum_validateEnum as ProcFn, &["_enum", "value"])),
        "SchemaResource_findBranch_lambda_43" => Some((p_SchemaResource_findBranch_lambda_43 as ProcFn, &["branch", "key"])),
        "SchemaResource_resourceFromSchema_lambda_44" => Some((p_SchemaResource_resourceFromSchema_lambda_44 as ProcFn, &["rootSchema"])),
        "SchemaResource_resourceFromSchema_lambda_45" => Some((p_SchemaResource_resourceFromSchema_lambda_45 as ProcFn, &["scope_1"])),
        "SchemaResource_resourceFromSchema_lambda_46" => Some((p_SchemaResource_resourceFromSchema_lambda_46 as ProcFn, &["canonical", "context", "scope_1"])),
        "SchemaResource_resourceFromSchema_lambda_47" => Some((p_SchemaResource_resourceFromSchema_lambda_47 as ProcFn, &["canonicalRef", "getSchema", "scope_1"])),
        "SchemaResource_resourceFromSchema_lambda_48" => Some((p_SchemaResource_resourceFromSchema_lambda_48 as ProcFn, &["locBranch", "open"])),
        "SchemaResource_resourceFromSchema_lambda_49" => Some((p_SchemaResource_resourceFromSchema_lambda_49 as ProcFn, &["canonicalRef", "currentBranch", "refs"])),
        "SchemaResource_resourceFromSchema_lambda_50" => Some((p_SchemaResource_resourceFromSchema_lambda_50 as ProcFn, &["dependentBranch", "canonicalRef", "scope_1"])),
        "SchemaResource_resourceFromSchema_lambda_49_lambda_73" => Some((p_SchemaResource_resourceFromSchema_lambda_49_lambda_73 as ProcFn, &["ancestorSchema"])),
        "SchemaResource_resourceFromSchema_lambda_50_lambda_74" => Some((p_SchemaResource_resourceFromSchema_lambda_50_lambda_74 as ProcFn, &["scope_1"])),
        "ValidatorState_mock_newMockStateNested" => Some((p_ValidatorState_mock_newMockStateNested as ProcFn, &[])),
        "ValidatorState_mock_newMockState" => Some((p_ValidatorState_mock_newMockState as ProcFn, &[])),
        "ValidatorState_mock_validate_value" => Some((p_ValidatorState_mock_validate_value as ProcFn, &[])),
        "ValidatorState_mock_validator_value" => Some((p_ValidatorState_mock_validator_value as ProcFn, &[])),
        "walkBranch_walkBranch_lambda_70" => Some((p_walkBranch_walkBranch_lambda_70 as ProcFn, &["schema", "canonicalRef"])),
        "walkBranch_walkBranch_lambda_71" => Some((p_walkBranch_walkBranch_lambda_71 as ProcFn, &["keyword", "schema", "branch", "context", "onSchema"])),
        "walkBranch_walkBranch_lambda_72" => Some((p_walkBranch_walkBranch_lambda_72 as ProcFn, &["keyword", "schema", "branch", "context", "onSchema"])),
        "walkBranch_addSchemaBranch_lambda_78" => Some((p_walkBranch_addSchemaBranch_lambda_78 as ProcFn, &["schema"])),
        "walkBranch_makeBranch_lambda_80" => Some((p_walkBranch_makeBranch_lambda_80 as ProcFn, &["ancestor"])),
        _ => None,
    }
}

/// class ErrorNoWidgetMatches
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/matchWidget/ErrorNoWidgetMatches.ts:1#ErrorNoWidgetMatches
pub fn class_ErrorNoWidgetMatches_ErrorNoWidgetMatches() -> std::rc::Rc<Class> {
    thread_local! { static C: std::rc::Rc<Class> = std::rc::Rc::new(Class { id: "ErrorNoWidgetMatches_ErrorNoWidgetMatches", name: "ErrorNoWidgetMatches", extends: Some("js.Error"), parent: None, super_args: Some(p_ErrorNoWidgetMatches_ErrorNoWidgetMatches_super as ProcFn), init: Some(p_ErrorNoWidgetMatches_ErrorNoWidgetMatches_init as ProcFn), methods: &[], callable: false, no_super: false, statics: &[] }); }
    C.with(|c| c.clone())
}

/// class ValidatorOutput
/// @origin @ui-schema/ui-schema@0.5.0-alpha.3/ValidatorOutput/ValidatorOutput.ts:57#ValidatorOutput
pub fn class_ValidatorOutput_ValidatorOutput() -> std::rc::Rc<Class> {
    thread_local! { static C: std::rc::Rc<Class> = std::rc::Rc::new(Class { id: "ValidatorOutput_ValidatorOutput", name: "ValidatorOutput", extends: None, parent: None, super_args: None, init: Some(p_ValidatorOutput_ValidatorOutput_init as ProcFn), methods: &[("addError", p_ValidatorOutput_ValidatorOutput_addError as ProcFn)], callable: false, no_super: false, statics: &[] }); }
    C.with(|c| c.clone())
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
        "ErrorNoWidgetMatches_ErrorNoWidgetMatches" => Some(class_ErrorNoWidgetMatches_ErrorNoWidgetMatches()),
        "ValidatorOutput_ValidatorOutput" => Some(class_ValidatorOutput_ValidatorOutput()),
        _ => None,
    }
}
